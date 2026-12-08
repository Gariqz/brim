use crate::auth_discovery::{
    home_dir, local_data_dir, nonempty_env, open_url_in_browser, parse_flexible_timestamp,
    read_json_file, roaming_config_dir,
};
#[cfg(target_os = "macos")]
use crate::auth_discovery::read_macos_keychain_secret;
use crate::config::AppConfig;
use crate::crypto_store::{AccountsStore, StoredAntigravityAccount};
use crate::model::{
    AccountSnapshot, FreshnessState, ProviderId, ProviderSnapshot, QuotaKind, QuotaWindow,
};
use crate::providers::{parse_retry_after, RefreshManager, UsageProvider};
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine;
use chrono::{DateTime, Duration, Utc};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration as StdDuration, Instant};

pub struct Provider;

impl UsageProvider for Provider {
    fn id(&self) -> ProviderId {
        ProviderId::Antigravity
    }

    fn detect_auth(&self, _cfg: &AppConfig) -> bool {
        if !AccountsStore::load_default().antigravity.is_empty() {
            return true;
        }
        !discover_local_accounts().is_empty()
            || !discover_language_server_processes().is_empty()
    }

    fn refresh(
        &self,
        _cfg: &AppConfig,
        mgr: &mut RefreshManager,
        now: DateTime<Utc>,
    ) -> ProviderSnapshot {
        refresh_all_accounts(mgr, now)
    }
}

pub(crate) const CLOUD_BASES: [&str; 2] = [
    "https://cloudcode-pa.googleapis.com",
    "https://daily-cloudcode-pa.googleapis.com",
];
pub(crate) const SUMMARY_BASES: [&str; 2] = [
    "https://daily-cloudcode-pa.googleapis.com",
    "https://cloudcode-pa.googleapis.com",
];
pub(crate) const PLAN_PATH: &str = "/v1internal:loadCodeAssist";
pub(crate) const SUMMARY_PATH: &str = "/v1internal:retrieveUserQuotaSummary";
const GOOGLE_OAUTH_AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const GOOGLE_OAUTH_TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const GOOGLE_USERINFO_URL: &str = "https://openidconnect.googleapis.com/v1/userinfo";
const DEFAULT_CLIENT_ID: &str =
    "1071006060591-tmhssin2h21lcre235vtolojh4g403ep.apps.googleusercontent.com";
const USER_AGENT: &str = "antigravity/hub/2.24.0 (aidev_client; os_type=darwin; arch=amd64)";
pub(crate) const CODE_ASSIST_BODY: &str =
    r#"{"metadata":{"ideType":"ANTIGRAVITY","platform":"PLATFORM_UNSPECIFIED","pluginType":"GEMINI"}}"#;
const ARGON_GROUP_NAME: &str = "Gemini 4 Argon";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct OAuthClientConfig {
    pub client_id: String,
    pub client_secret: Option<String>,
}

pub(crate) fn resolve_oauth_client_config() -> OAuthClientConfig {
    let dir = AppConfig::app_data_dir();
    resolve_oauth_client_config_from(
        nonempty_env("BRIM_ANTIGRAVITY_CLIENT_ID"),
        nonempty_env("BRIM_ANTIGRAVITY_CLIENT_SECRET"),
        dir.as_deref(),
    )
}

fn resolve_oauth_client_config_from(
    env_id: Option<String>,
    env_secret: Option<String>,
    app_data_dir: Option<&Path>,
) -> OAuthClientConfig {
    let mut file_id: Option<String> = None;
    let mut file_secret: Option<String> = None;

    if let Some(dir) = app_data_dir {
        let oauth_path = dir.join("antigravity-oauth.json");
        if let Some(val) = read_json_file(&oauth_path) {
            let obj = val
                .get("installed")
                .or_else(|| val.get("web"))
                .unwrap_or(&val);
            file_id = trimmed_str(obj.get("client_id")).map(str::to_string);
            file_secret = trimmed_str(obj.get("client_secret")).map(str::to_string);
        }
    }

    OAuthClientConfig {
        client_id: env_id
            .or(file_id)
            .unwrap_or_else(|| DEFAULT_CLIENT_ID.to_string()),
        client_secret: env_secret.or(file_secret),
    }
}

fn shared_pool_kind(bucket_id: &str) -> Option<QuotaKind> {
    match bucket_id {
        "gemini-5h" => Some(QuotaKind::Session5h),
        "gemini-weekly" => Some(QuotaKind::Weekly7d),
        "3p-5h" => Some(QuotaKind::ClaudePool5h),
        "3p-weekly" => Some(QuotaKind::ClaudePoolWeekly),
        _ => None,
    }
}

fn is_argon_bucket_id(bucket_id: &str) -> bool {
    matches!(bucket_id, "gemini-argon-wtu-weekly" | "gemini-argon-weekly")
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParsedCodeAssist {
    pub plan_name: Option<String>,
    pub project: Option<String>,
}

pub fn parse_code_assist(raw: &[u8]) -> Option<ParsedCodeAssist> {
    let root: Value = serde_json::from_slice(raw).ok()?;
    let obj = root.as_object()?;

    let plan_name = {
        let paid_tier = obj.get("paidTier").and_then(|v| v.as_object());
        if let Some(pt) = paid_tier {
            match pt.get("id").and_then(|v| v.as_str()) {
                Some("g1-pro-tier") => Some("Google AI Pro".to_string()),
                Some("g1-ultra-tier") => Some("Google AI Ultra".to_string()),
                Some("g1-ultra-lite-tier") => Some("Google AI Ultra Lite".to_string()),
                _ => trimmed_str(pt.get("name")).map(format_plan_name),
            }
        } else {
            let current_tier = obj.get("currentTier").and_then(|v| v.as_object());
            if current_tier.and_then(|t| t.get("id")).and_then(|v| v.as_str())
                == Some("free-tier")
            {
                Some("Free".to_string())
            } else {
                trimmed_str(current_tier.and_then(|t| t.get("name")))
                    .filter(|n| !n.eq_ignore_ascii_case("Antigravity"))
                    .map(format_plan_name)
            }
        }
    };

    let project = trimmed_str(obj.get("cloudaicompanionProject")).map(|s| s.to_string());
    Some(ParsedCodeAssist { plan_name, project })
}

fn trimmed_str(val: Option<&Value>) -> Option<&str> {
    let s = val?.as_str()?.trim();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

fn format_plan_name(name: &str) -> String {
    let lower = name.to_ascii_lowercase();
    for tier in ["Ultra Lite", "Ultra", "Pro"] {
        if lower.contains(&tier.to_ascii_lowercase()) {
            return format!("Google AI {tier}");
        }
    }
    name.split_whitespace()
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn parse_groups_owned(raw: &[u8]) -> Option<Vec<Value>> {
    let root: Value = serde_json::from_slice(raw).ok()?;
    let container = root
        .get("response")
        .and_then(|v| v.as_object())
        .or_else(|| root.as_object())?;
    Some(container.get("groups")?.as_array()?.clone())
}

/// Checks if a single summary body already contains all 4 shared pool buckets with usable fractions.
pub fn is_complete_summary(raw: &[u8]) -> bool {
    let Some(groups) = parse_groups_owned(raw) else {
        return false;
    };
    let mut usable: HashSet<String> = HashSet::new();
    for group in &groups {
        if group.get("displayName").and_then(|v| v.as_str()) == Some(ARGON_GROUP_NAME) {
            continue;
        }
        if let Some(buckets) = group.get("buckets").and_then(|v| v.as_array()) {
            for bucket in buckets {
                if bucket
                    .get("remainingFraction")
                    .and_then(|v| v.as_f64())
                    .is_some()
                {
                    if let Some(id) = bucket.get("bucketId").and_then(|v| v.as_str()) {
                        usable.insert(id.to_string());
                    }
                }
            }
        }
    }
    ["gemini-5h", "gemini-weekly", "3p-5h", "3p-weekly"]
        .iter()
        .all(|k| usable.contains(*k))
}

fn parse_bucket_window(kind: QuotaKind, bucket: &Value) -> Option<QuotaWindow> {
    let remaining = bucket.get("remainingFraction")?.as_f64()?;
    if !remaining.is_finite() {
        return None;
    }
    let clamped = remaining.clamp(0.0, 1.0);
    let used_percent = ((1.0 - clamped) * 100.0).round();
    let resets_at = bucket
        .get("resetTime")
        .and_then(|v| v.as_str())
        .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
        .map(|dt| dt.with_timezone(&Utc));

    Some(QuotaWindow::new(kind, used_percent, resets_at))
}

fn parse_argon_window(groups: &[Value]) -> Option<QuotaWindow> {
    let mut candidates: HashMap<String, &Value> = HashMap::new();
    for group in groups {
        let is_argon_group =
            group.get("displayName").and_then(|v| v.as_str()) == Some(ARGON_GROUP_NAME);
        let Some(buckets) = group.get("buckets").and_then(|v| v.as_array()) else {
            continue;
        };
        for bucket in buckets {
            let Some(id) = bucket.get("bucketId").and_then(|v| v.as_str()) else {
                continue;
            };
            if shared_pool_kind(id).is_some() {
                continue;
            }
            let is_weekly = bucket.get("window").and_then(|v| v.as_str()) == Some("weekly");
            if is_argon_bucket_id(id) || (is_argon_group && is_weekly) {
                candidates.insert(id.to_string(), bucket);
            }
        }
    }
    if candidates.len() != 1 {
        return None;
    }
    let bucket = candidates.values().next().copied()?;
    if let Some(disabled_val) = bucket.get("disabled") {
        if !disabled_val.is_null() && disabled_val.as_bool() != Some(false) {
            return None;
        }
    }
    parse_bucket_window(QuotaKind::ArgonWeekly, bucket)
}

fn kind_sort_rank(kind: QuotaKind) -> usize {
    match kind {
        QuotaKind::Session5h => 0,
        QuotaKind::Weekly7d => 1,
        QuotaKind::ArgonWeekly => 2,
        QuotaKind::ClaudePool5h => 3,
        QuotaKind::ClaudePoolWeekly => 4,
        _ => 99,
    }
}

/// Maps one or more `RetrieveUserQuotaSummary` responses (daily host first).
/// Buckets without a valid numeric `remainingFraction` are dropped rather than treated as 0% or 100%.
pub fn parse_quota_summary(bodies: &[&[u8]]) -> Option<Vec<QuotaWindow>> {
    let group_lists: Vec<Vec<Value>> = bodies
        .iter()
        .filter_map(|b| parse_groups_owned(b))
        .collect();
    if group_lists.is_empty() {
        return None;
    }

    let mut windows: Vec<QuotaWindow> = Vec::new();
    for groups in &group_lists {
        for group in groups {
            if group.get("displayName").and_then(|v| v.as_str()) == Some(ARGON_GROUP_NAME) {
                continue;
            }
            let Some(buckets) = group.get("buckets").and_then(|v| v.as_array()) else {
                continue;
            };
            for bucket in buckets {
                let Some(id) = bucket.get("bucketId").and_then(|v| v.as_str()) else {
                    continue;
                };
                let Some(kind) = shared_pool_kind(id) else {
                    continue;
                };
                if windows.iter().any(|w| w.kind == kind) {
                    continue;
                }
                if let Some(w) = parse_bucket_window(kind, bucket) {
                    windows.push(w);
                }
            }
        }
    }

    if let Some(argon) = group_lists.iter().find_map(|g| parse_argon_window(g)) {
        windows.push(argon);
    }

    windows.sort_by_key(|w| kind_sort_rank(w.kind));
    Some(windows)
}

pub(crate) enum CloudHttpResp {
    Ok(Vec<u8>),
    Status(u16, Option<String>),
    TransportErr,
}

pub(crate) fn post_cloudcode(
    agent: &ureq::Agent,
    url: &str,
    access_token: &str,
    body_str: &str,
) -> CloudHttpResp {
    let res = agent
        .post(url)
        .timeout(StdDuration::from_secs(12))
        .set("Accept", "application/json")
        .set("Authorization", &format!("Bearer {access_token}"))
        .set("Content-Type", "application/json")
        .set("User-Agent", USER_AGENT)
        .send_string(body_str);

    match res {
        Ok(resp) => {
            let mut buf = Vec::new();
            if resp.into_reader().take(1024 * 512).read_to_end(&mut buf).is_ok() {
                CloudHttpResp::Ok(buf)
            } else {
                CloudHttpResp::TransportErr
            }
        }
        Err(ureq::Error::Status(code, resp)) => {
            let retry = resp.header("Retry-After").map(|s| s.to_string());
            CloudHttpResp::Status(code, retry)
        }
        Err(_) => CloudHttpResp::TransportErr,
    }
}

pub(crate) enum RefreshOutcome {
    Refreshed { token: String, expires_in: i64 },
    MissingSecret,
    Rejected,
    Unavailable,
}

pub(crate) fn refresh_google_token_with_oauth(
    agent: &ureq::Agent,
    client_id: &str,
    client_secret: Option<&str>,
    refresh_token: &str,
) -> RefreshOutcome {
    if client_id == DEFAULT_CLIENT_ID && client_secret.is_none() {
        return RefreshOutcome::MissingSecret;
    }

    let mut form: Vec<(&str, &str)> = vec![
        ("client_id", client_id),
        ("refresh_token", refresh_token),
        ("grant_type", "refresh_token"),
    ];
    if let Some(secret) = client_secret {
        if !secret.is_empty() {
            form.push(("client_secret", secret));
        }
    }

    let res = agent
        .post(GOOGLE_OAUTH_TOKEN_URL)
        .timeout(StdDuration::from_secs(12))
        .send_form(&form);

    match res {
        Ok(resp) => {
            let Ok(val) = resp.into_json::<Value>() else {
                return RefreshOutcome::Unavailable;
            };
            let Some(tok) = val
                .get("access_token")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
            else {
                return RefreshOutcome::Unavailable;
            };
            let exp = val.get("expires_in").and_then(|v| v.as_i64()).unwrap_or(3600);
            RefreshOutcome::Refreshed {
                token: tok.to_string(),
                expires_in: exp,
            }
        }
        Err(ureq::Error::Status(408 | 429, _)) => RefreshOutcome::Unavailable,
        Err(ureq::Error::Status(400..=499, _)) => RefreshOutcome::Rejected,
        Err(_) => RefreshOutcome::Unavailable,
    }
}

pub(crate) enum QuotaReadResult {
    Success(Vec<QuotaWindow>),
    TokenRefused,
    Denied,
    RateLimited(Option<i64>),
    Unavailable(String),
}

pub(crate) fn read_quota_once(
    agent: &ureq::Agent,
    access_token: &str,
    project: Option<&str>,
    now: DateTime<Utc>,
) -> QuotaReadResult {
    let body_str = match project {
        Some(p) => json!({ "project": p }).to_string(),
        None => "{}".to_string(),
    };

    let mut ok_bodies: Vec<Vec<u8>> = Vec::new();
    let mut saw_401 = false;
    let mut denied_count = 0usize;
    let mut saw_429: Option<i64> = None;

    for (idx, base) in SUMMARY_BASES.iter().enumerate() {
        let url = format!("{base}{SUMMARY_PATH}");
        match post_cloudcode(agent, &url, access_token, &body_str) {
            CloudHttpResp::Ok(bytes) => {
                let complete = idx == 0 && is_complete_summary(&bytes);
                ok_bodies.push(bytes);
                if complete {
                    break;
                }
            }
            CloudHttpResp::Status(429, retry) => {
                let wait = parse_retry_after(retry.as_deref(), now);
                if idx == 0 {
                    return QuotaReadResult::RateLimited(wait);
                }
                saw_429 = wait;
            }
            CloudHttpResp::Status(408 | 500..=599, _) | CloudHttpResp::TransportErr => {
                if idx == 0 {
                    // Never fall back to production when daily host has a temporary outage
                    return QuotaReadResult::Unavailable(
                        "Daily quota host temporarily unreachable".to_string(),
                    );
                }
            }
            CloudHttpResp::Status(401, _) => saw_401 = true,
            CloudHttpResp::Status(403, _) => denied_count += 1,
            CloudHttpResp::Status(_, _) => {}
        }
    }

    if !ok_bodies.is_empty() {
        let refs: Vec<&[u8]> = ok_bodies.iter().map(|v| v.as_slice()).collect();
        if let Some(windows) = parse_quota_summary(&refs) {
            return QuotaReadResult::Success(windows);
        }
        return QuotaReadResult::Unavailable("Invalid quota response shape".to_string());
    }
    if saw_401 {
        return QuotaReadResult::TokenRefused;
    }
    if denied_count == SUMMARY_BASES.len() {
        return QuotaReadResult::Denied;
    }
    if let Some(wait) = saw_429 {
        return QuotaReadResult::RateLimited(Some(wait));
    }
    QuotaReadResult::Unavailable("Quota service unavailable".to_string())
}

pub(crate) fn fetch_code_assist(
    agent: &ureq::Agent,
    access_token: &str,
) -> Result<ParsedCodeAssist, u16> {
    let mut saw_401 = false;
    let mut saw_403 = false;
    for base in CLOUD_BASES {
        let url = format!("{base}{PLAN_PATH}");
        match post_cloudcode(agent, &url, access_token, CODE_ASSIST_BODY) {
            CloudHttpResp::Ok(bytes) => {
                if let Some(parsed) = parse_code_assist(&bytes) {
                    return Ok(parsed);
                }
            }
            CloudHttpResp::Status(401, _) => saw_401 = true,
            CloudHttpResp::Status(403, _) => saw_403 = true,
            _ => {}
        }
    }
    if saw_401 {
        Err(401)
    } else if saw_403 {
        Err(403)
    } else {
        Err(503)
    }
}

#[derive(Debug, Clone)]
struct DiscoveredLocalAccount {
    account: StoredAntigravityAccount,
    client_id: Option<String>,
    client_secret: Option<String>,
}

fn parse_local_antigravity_secret(raw: &str, fallback_id: &str) -> Option<DiscoveredLocalAccount> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }

    let decoded_json = if let Some(b64) = trimmed.strip_prefix("go-keyring-base64:") {
        let bytes = STANDARD
            .decode(b64.trim())
            .or_else(|_| URL_SAFE_NO_PAD.decode(b64.trim()))
            .ok()?;
        serde_json::from_slice::<Value>(&bytes).ok()?
    } else {
        serde_json::from_str::<Value>(trimmed).ok()?
    };

    let token_obj = decoded_json.get("token").unwrap_or(&decoded_json);
    let access_token = trimmed_str(token_obj.get("access_token"))
        .or_else(|| trimmed_str(decoded_json.get("access_token")))
        .map(str::to_string);
    let refresh_token = trimmed_str(token_obj.get("refresh_token"))
        .or_else(|| trimmed_str(decoded_json.get("refresh_token")))
        .map(str::to_string)
        .unwrap_or_default();

    if access_token.is_none() && refresh_token.is_empty() {
        return None;
    }

    let expiry = token_obj
        .get("expiry")
        .or_else(|| token_obj.get("expiry_date"))
        .or_else(|| decoded_json.get("expiry"))
        .or_else(|| decoded_json.get("expiry_date"))
        .and_then(parse_flexible_timestamp);

    let id_token = trimmed_str(token_obj.get("id_token"))
        .or_else(|| trimmed_str(decoded_json.get("id_token")));
    let (jwt_email, jwt_name) = id_token
        .map(decode_jwt_identity)
        .unwrap_or((None, None));

    let email = trimmed_str(decoded_json.get("email"))
        .or_else(|| trimmed_str(token_obj.get("email")))
        .map(str::to_string)
        .or(jwt_email);

    let client_id = trimmed_str(decoded_json.get("client_id"))
        .or_else(|| trimmed_str(token_obj.get("client_id")))
        .map(str::to_string);
    let client_secret = trimmed_str(decoded_json.get("client_secret"))
        .or_else(|| trimmed_str(token_obj.get("client_secret")))
        .map(str::to_string);
    let project = trimmed_str(decoded_json.get("project"))
        .or_else(|| trimmed_str(decoded_json.get("cloudaicompanionProject")))
        .map(str::to_string);

    let seed = email
        .as_deref()
        .or_else(|| (!refresh_token.is_empty()).then_some(refresh_token.as_str()))
        .unwrap_or(fallback_id);
    let id = format!("{:x}", Sha256::digest(seed.as_bytes()))[..12].to_string();
    let label = email
        .clone()
        .or(jwt_name)
        .unwrap_or_else(|| "Antigravity (Local)".to_string());

    Some(DiscoveredLocalAccount {
        account: StoredAntigravityAccount {
            id,
            label,
            email_display: email,
            refresh_token,
            cached_access_token: access_token,
            access_expires_at: expiry,
            cached_plan: None,
            cached_project: project,
            plan_fetched_at: None,
        },
        client_id,
        client_secret,
    })
}

fn discover_local_accounts() -> Vec<DiscoveredLocalAccount> {
    let mut found: Vec<DiscoveredLocalAccount> = Vec::new();

    #[cfg(target_os = "macos")]
    {
        if let Some(secret) = read_macos_keychain_secret("gemini", Some("antigravity")) {
            if let Some(acc) = parse_local_antigravity_secret(&secret, "macos-keychain") {
                found.push(acc);
            }
        }
    }

    let mut candidate_dirs: Vec<PathBuf> = Vec::new();
    if let Some(home) = home_dir() {
        candidate_dirs.push(home.join(".antigravity"));
    }
    if let Some(roaming) = roaming_config_dir() {
        candidate_dirs.push(roaming.join("Antigravity"));
    }
    if let Some(local) = local_data_dir() {
        candidate_dirs.push(local.join("Antigravity"));
    }

    let file_names = [
        "oauth_creds.json",
        "auth.json",
        "credentials.json",
        "accounts.json",
        "token.json",
    ];
    for dir in candidate_dirs {
        for name in file_names {
            let p = dir.join(name);
            if let Ok(raw) = fs::read_to_string(&p) {
                if let Some(acc) = parse_local_antigravity_secret(&raw, name) {
                    if !found.iter().any(|existing| existing.account.id == acc.account.id) {
                        found.push(acc);
                    }
                }
            }
        }
    }

    found
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct LanguageServerTarget {
    pid: Option<u32>,
    csrf_token: String,
    ports: Vec<u16>,
}

fn parse_language_server_cmdline(line: &str) -> Option<(String, Vec<u16>)> {
    let lower = line.to_ascii_lowercase();
    if !(lower.contains("language_server") || lower.contains("agy")) {
        return None;
    }
    let tokens = split_cmdline_tokens(line);
    let mut csrf: Option<String> = None;
    let mut ports: Vec<u16> = Vec::new();

    let mut i = 0;
    while i < tokens.len() {
        let tok = tokens[i].as_str();
        if let Some(val) = tok.strip_prefix("--csrf_token=").or_else(|| tok.strip_prefix("-csrf_token=")) {
            if !val.trim().is_empty() {
                csrf = Some(val.trim().to_string());
            }
        } else if tok == "--csrf_token" || tok == "-csrf_token" {
            if let Some(next) = tokens.get(i + 1) {
                if !next.trim().is_empty() {
                    csrf = Some(next.trim().to_string());
                    i += 1;
                }
            }
        } else if let Some(val) = tok
            .strip_prefix("--extension_server_port=")
            .or_else(|| tok.strip_prefix("--http_server_port="))
            .or_else(|| tok.strip_prefix("--https_server_port="))
            .or_else(|| tok.strip_prefix("--server_port="))
        {
            if let Ok(p) = val.parse::<u16>() {
                if p > 0 && !ports.contains(&p) {
                    ports.push(p);
                }
            }
        } else if matches!(
            tok,
            "--extension_server_port" | "--http_server_port" | "--https_server_port" | "--server_port"
        ) {
            if let Some(next) = tokens.get(i + 1) {
                if let Ok(p) = next.parse::<u16>() {
                    if p > 0 && !ports.contains(&p) {
                        ports.push(p);
                        i += 1;
                    }
                }
            }
        }
        i += 1;
    }

    csrf.map(|c| (c, ports))
}

fn split_cmdline_tokens(input: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut in_quotes: Option<char> = None;

    for ch in input.chars() {
        match in_quotes {
            Some(q) if ch == q => in_quotes = None,
            Some(_) => current.push(ch),
            None if ch == '"' || ch == '\'' => in_quotes = Some(ch),
            None if ch.is_whitespace() => {
                if !current.is_empty() {
                    out.push(std::mem::take(&mut current));
                }
            }
            None => current.push(ch),
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

#[cfg(target_os = "windows")]
fn discover_language_server_processes() -> Vec<LanguageServerTarget> {
    let out = Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "Get-CimInstance Win32_Process | Where-Object { $_.CommandLine -match 'language_server|agy' -and $_.CommandLine -match 'csrf_token' } | ForEach-Object { \"$($_.ProcessId)`t$($_.CommandLine)\" }",
        ])
        .output();
    let Ok(out) = out else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut targets = Vec::new();
    for line in text.lines() {
        let Some((pid_str, cmdline)) = line.split_once('\t') else {
            continue;
        };
        let pid = pid_str.trim().parse::<u32>().ok();
        if let Some((csrf, mut ports)) = parse_language_server_cmdline(cmdline) {
            if let Some(pid_num) = pid {
                for p in discover_listening_ports_for_pid(pid_num) {
                    if !ports.contains(&p) {
                        ports.push(p);
                    }
                }
            }
            if !ports.is_empty() {
                targets.push(LanguageServerTarget {
                    pid,
                    csrf_token: csrf,
                    ports,
                });
            }
        }
    }
    targets
}

#[cfg(not(target_os = "windows"))]
fn discover_language_server_processes() -> Vec<LanguageServerTarget> {
    let out = Command::new("ps").args(["-ax", "-o", "pid=,command="]).output();
    let Ok(out) = out else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut targets = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim_start();
        let Some((pid_str, cmdline)) = trimmed.split_once(char::is_whitespace) else {
            continue;
        };
        let pid = pid_str.trim().parse::<u32>().ok();
        if let Some((csrf, mut ports)) = parse_language_server_cmdline(cmdline) {
            if let Some(pid_num) = pid {
                for p in discover_listening_ports_for_pid(pid_num) {
                    if !ports.contains(&p) {
                        ports.push(p);
                    }
                }
            }
            if !ports.is_empty() {
                targets.push(LanguageServerTarget {
                    pid,
                    csrf_token: csrf,
                    ports,
                });
            }
        }
    }
    targets
}

#[cfg(target_os = "windows")]
fn discover_listening_ports_for_pid(pid: u32) -> Vec<u16> {
    let Ok(out) = Command::new("netstat").args(["-ano", "-p", "tcp"]).output() else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&out.stdout);
    parse_netstat_listening_ports(&text, pid)
}

#[cfg(not(target_os = "windows"))]
fn discover_listening_ports_for_pid(pid: u32) -> Vec<u16> {
    let pid_arg = pid.to_string();
    let Ok(out) = Command::new("lsof")
        .args(["-nP", "-a", "-p", &pid_arg, "-iTCP", "-sTCP:LISTEN"])
        .output()
    else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut ports = Vec::new();
    for line in text.lines() {
        if let Some(idx) = line.rfind(':') {
            let after = &line[idx + 1..];
            let port_str = after.split_whitespace().next().unwrap_or("");
            if let Ok(port) = port_str.parse::<u16>() {
                if port > 0 && !ports.contains(&port) {
                    ports.push(port);
                }
            }
        }
    }
    ports
}

fn parse_netstat_listening_ports(text: &str, target_pid: u32) -> Vec<u16> {
    let mut ports = Vec::new();
    for line in text.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 5 {
            continue;
        }
        if !parts[0].eq_ignore_ascii_case("TCP") {
            continue;
        }
        if !parts[3].eq_ignore_ascii_case("LISTENING") {
            continue;
        }
        let Ok(pid) = parts[4].parse::<u32>() else {
            continue;
        };
        if pid != target_pid {
            continue;
        }
        if let Some((_, port_str)) = parts[1].rsplit_once(':') {
            if let Ok(port) = port_str.parse::<u16>() {
                if port > 0 && !ports.contains(&port) {
                    ports.push(port);
                }
            }
        }
    }
    ports
}

fn parse_language_server_user_status(raw: &[u8]) -> Option<(Option<String>, Option<String>, Vec<QuotaWindow>)> {
    if let Some(windows) = parse_quota_summary(&[raw]) {
        if !windows.is_empty() {
            return Some((None, None, windows));
        }
    }

    let root: Value = serde_json::from_slice(raw).ok()?;
    let status = root.get("userStatus").unwrap_or(&root);
    let email = trimmed_str(status.get("email")).map(str::to_string);
    let plan_name = trimmed_str(
        status
            .get("planStatus")
            .and_then(|p| p.get("planInfo"))
            .and_then(|i| i.get("planName")),
    )
    .or_else(|| trimmed_str(status.get("userTier").and_then(|t| t.get("name"))))
    .map(format_plan_name);

    let configs = status
        .get("cascadeModelConfigData")
        .and_then(|c| c.get("clientModelConfigs"))
        .and_then(|c| c.as_array())?;

    let mut best: HashMap<QuotaKind, QuotaWindow> = HashMap::new();
    for cfg in configs {
        let Some(quota) = cfg.get("quotaInfo") else {
            continue;
        };
        let Some(rem) = quota.get("remainingFraction").and_then(|v| v.as_f64()) else {
            continue;
        };
        if !rem.is_finite() {
            continue;
        }
        let label = trimmed_str(cfg.get("label"))
            .or_else(|| trimmed_str(cfg.get("modelOrAlias").and_then(|m| m.get("model"))))
            .unwrap_or("")
            .to_ascii_lowercase();

        let kind = if label.contains("claude") || label.contains("opus") || label.contains("sonnet") {
            if label.contains("week") {
                QuotaKind::ClaudePoolWeekly
            } else {
                QuotaKind::ClaudePool5h
            }
        } else if label.contains("argon") {
            QuotaKind::ArgonWeekly
        } else if label.contains("week") {
            QuotaKind::Weekly7d
        } else {
            QuotaKind::Session5h
        };

        let used_percent = ((1.0 - rem.clamp(0.0, 1.0)) * 100.0).round();
        let resets_at = quota
            .get("resetTime")
            .and_then(parse_flexible_timestamp);

        let replace = match best.get(&kind) {
            Some(prev) => used_percent > prev.used_percent,
            None => true,
        };
        if replace {
            best.insert(kind, QuotaWindow::new(kind, used_percent, resets_at));
        }
    }

    if best.is_empty() {
        return None;
    }

    let mut windows: Vec<QuotaWindow> = best.into_values().collect();
    windows.sort_by_key(|w| kind_sort_rank(w.kind));
    Some((email, plan_name, windows))
}

fn probe_local_language_server(
    agent: &ureq::Agent,
) -> Option<(Option<String>, Option<String>, Vec<QuotaWindow>)> {
    let targets = discover_language_server_processes();
    let body = json!({
        "metadata": {
            "ideName": "antigravity",
            "extensionName": "antigravity",
            "locale": "en"
        }
    })
    .to_string();

    for target in targets {
        for port in target.ports.into_iter().take(8) {
            let url = format!(
                "http://127.0.0.1:{port}/exa.language_server_pb.LanguageServerService/GetUserStatus"
            );
            let res = agent
                .post(&url)
                .timeout(StdDuration::from_millis(1500))
                .set("Content-Type", "application/json")
                .set("Connect-Protocol-Version", "1")
                .set("X-Codeium-Csrf-Token", &target.csrf_token)
                .send_string(&body);

            if let Ok(resp) = res {
                let mut buf = Vec::new();
                if resp.into_reader().take(1024 * 512).read_to_end(&mut buf).is_ok() {
                    if let Some(parsed) = parse_language_server_user_status(&buf) {
                        return Some(parsed);
                    }
                }
            }
        }
    }
    None
}

pub fn refresh_all_accounts(mgr: &mut RefreshManager, now: DateTime<Utc>) -> ProviderSnapshot {
    let mut store = AccountsStore::load_default();
    let local_discovered = discover_local_accounts();
    let oauth_cfg = resolve_oauth_client_config();
    refresh_accounts_internal(&mut store, &local_discovered, oauth_cfg, mgr, now, true)
}

fn refresh_accounts_internal(
    store: &mut AccountsStore,
    local_discovered: &[DiscoveredLocalAccount],
    mut oauth_cfg: OAuthClientConfig,
    mgr: &mut RefreshManager,
    now: DateTime<Utc>,
    allow_local_probe: bool,
) -> ProviderSnapshot {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(StdDuration::from_secs(6))
        .timeout_read(StdDuration::from_secs(12))
        .timeout_write(StdDuration::from_secs(6))
        .build();

    let mut extra_local_creds: HashMap<String, (Option<String>, Option<String>)> = HashMap::new();
    for d in local_discovered {
        extra_local_creds.insert(
            d.account.id.clone(),
            (d.client_id.clone(), d.client_secret.clone()),
        );
        if oauth_cfg.client_secret.is_none() {
            if let Some(sec) = &d.client_secret {
                oauth_cfg.client_secret = Some(sec.clone());
                if let Some(cid) = &d.client_id {
                    oauth_cfg.client_id = cid.clone();
                }
            }
        }
    }

    let mut working_accounts: Vec<StoredAntigravityAccount> = store.antigravity.clone();
    for d in local_discovered {
        if !working_accounts.iter().any(|a| a.id == d.account.id) {
            working_accounts.push(d.account.clone());
        }
    }

    if working_accounts.is_empty() {
        if allow_local_probe {
            if let Some((email, plan_name, windows)) = probe_local_language_server(&agent) {
                let snap = mgr.record_success(
                    ProviderId::Antigravity,
                    AccountSnapshot {
                        account_id: "local-language-server".into(),
                        account_label: email.unwrap_or_else(|| "Antigravity (Local)".into()),
                        plan_name,
                        windows,
                        fetched_at: Some(now),
                        freshness: FreshnessState::Current,
                    },
                );
                return ProviderSnapshot {
                    provider: ProviderId::Antigravity,
                    accounts: vec![snap],
                    active_account_idx: 0,
                    refreshing: false,
                };
            }
        }

        if oauth_cfg.client_secret.is_none() {
            return ProviderSnapshot {
                provider: ProviderId::Antigravity,
                accounts: vec![AccountSnapshot {
                    account_id: "unconfigured".into(),
                    account_label: "Not signed in".into(),
                    plan_name: None,
                    windows: Vec::new(),
                    fetched_at: None,
                    freshness: FreshnessState::NotConfigured {
                        hint: "Set BRIM_ANTIGRAVITY_CLIENT_SECRET (or antigravity-oauth.json) or open Antigravity locally".into(),
                    },
                }],
                active_account_idx: 0,
                refreshing: false,
            };
        }

        return RefreshManager::not_configured_snapshot(
            ProviderId::Antigravity,
            "Sign in with Google or open Antigravity locally to track Gemini 5h, Weekly, Argon & Claude pools",
        );
    }

    let mut account_snaps = Vec::with_capacity(working_accounts.len());
    let mut store_dirty = false;

    for acc in &mut working_accounts {
        if let Some(until) = mgr.is_in_cooldown(ProviderId::Antigravity, &acc.id, now) {
            let mut prior = mgr.record_transient_failure(
                ProviderId::Antigravity,
                &acc.id,
                &acc.label,
                "Rate-limit cooldown active".into(),
            );
            prior.freshness = FreshnessState::RateLimited {
                retry_at: Some(until),
            };
            prior.plan_name = prior.plan_name.or_else(|| acc.cached_plan.clone());
            account_snaps.push(prior);
            continue;
        }

        let needs_refresh = match (&acc.cached_access_token, acc.access_expires_at) {
            (Some(t), Some(exp)) if !t.is_empty() => (exp - now).num_seconds() <= 60,
            (Some(t), None) if !t.is_empty() => false,
            _ => true,
        };

        let (cid_override, csec_override) = extra_local_creds
            .get(&acc.id)
            .cloned()
            .unwrap_or((None, None));
        let eff_client_id = cid_override
            .as_deref()
            .unwrap_or(oauth_cfg.client_id.as_str());
        let eff_client_secret = csec_override
            .as_deref()
            .or(oauth_cfg.client_secret.as_deref());

        if needs_refresh {
            if acc.refresh_token.is_empty() {
                if allow_local_probe {
                    if let Some((_email, plan_name, windows)) = probe_local_language_server(&agent)
                    {
                        let s = AccountSnapshot {
                            account_id: acc.id.clone(),
                            account_label: acc.label.clone(),
                            plan_name: plan_name.or_else(|| acc.cached_plan.clone()),
                            windows,
                            fetched_at: Some(now),
                            freshness: FreshnessState::Current,
                        };
                        account_snaps.push(mgr.record_success(ProviderId::Antigravity, s));
                        continue;
                    }
                }
                account_snaps.push(mgr.record_auth_failure(
                    ProviderId::Antigravity,
                    &acc.id,
                    &acc.label,
                    "No Antigravity refresh token or local language server session found".into(),
                ));
                continue;
            }

            match refresh_google_token_with_oauth(
                &agent,
                eff_client_id,
                eff_client_secret,
                &acc.refresh_token,
            ) {
                RefreshOutcome::Refreshed { token, expires_in } => {
                    acc.cached_access_token = Some(token);
                    acc.access_expires_at = Some(now + Duration::seconds(expires_in));
                    store_dirty = true;
                }
                RefreshOutcome::MissingSecret => {
                    if allow_local_probe {
                        if let Some((_email, plan_name, windows)) =
                            probe_local_language_server(&agent)
                        {
                            let s = AccountSnapshot {
                                account_id: acc.id.clone(),
                                account_label: acc.label.clone(),
                                plan_name: plan_name.or_else(|| acc.cached_plan.clone()),
                                windows,
                                fetched_at: Some(now),
                                freshness: FreshnessState::Current,
                            };
                            account_snaps.push(mgr.record_success(ProviderId::Antigravity, s));
                            continue;
                        }
                    }
                    account_snaps.push(mgr.record_auth_failure(
                        ProviderId::Antigravity,
                        &acc.id,
                        &acc.label,
                        "Set BRIM_ANTIGRAVITY_CLIENT_SECRET (or antigravity-oauth.json) or launch Antigravity locally".into(),
                    ));
                    continue;
                }
                RefreshOutcome::Rejected => {
                    account_snaps.push(mgr.record_auth_failure(
                        ProviderId::Antigravity,
                        &acc.id,
                        &acc.label,
                        "Google session expired — sign in again".into(),
                    ));
                    continue;
                }
                RefreshOutcome::Unavailable => {
                    account_snaps.push(mgr.record_transient_failure(
                        ProviderId::Antigravity,
                        &acc.id,
                        &acc.label,
                        "Token refresh unreachable".into(),
                    ));
                    continue;
                }
            }
        }

        let Some(mut access_token) = acc.cached_access_token.clone() else {
            continue;
        };

        let plan_stale = acc
            .plan_fetched_at
            .map(|t| (now - t).num_seconds() >= 3600)
            .unwrap_or(true);
        if plan_stale || acc.cached_project.is_none() {
            if let Ok(ca) = fetch_code_assist(&agent, &access_token) {
                if ca.plan_name.is_some() {
                    acc.cached_plan = ca.plan_name;
                }
                if ca.project.is_some() {
                    acc.cached_project = ca.project;
                }
                acc.plan_fetched_at = Some(now);
                store_dirty = true;
            }
        }

        let mut res = read_quota_once(&agent, &access_token, acc.cached_project.as_deref(), now);
        if matches!(res, QuotaReadResult::TokenRefused) && !acc.refresh_token.is_empty() {
            match refresh_google_token_with_oauth(
                &agent,
                eff_client_id,
                eff_client_secret,
                &acc.refresh_token,
            ) {
                RefreshOutcome::Refreshed { token, expires_in } => {
                    access_token = token.clone();
                    acc.cached_access_token = Some(token);
                    acc.access_expires_at = Some(now + Duration::seconds(expires_in));
                    store_dirty = true;
                    res =
                        read_quota_once(&agent, &access_token, acc.cached_project.as_deref(), now);
                }
                RefreshOutcome::MissingSecret => {
                    if allow_local_probe {
                        if let Some((_email, plan_name, windows)) =
                            probe_local_language_server(&agent)
                        {
                            res = QuotaReadResult::Success(windows);
                            if plan_name.is_some() {
                                acc.cached_plan = plan_name;
                            }
                        } else {
                            account_snaps.push(mgr.record_auth_failure(
                                ProviderId::Antigravity,
                                &acc.id,
                                &acc.label,
                                "Antigravity OAuth secret missing — configure BRIM_ANTIGRAVITY_CLIENT_SECRET or run Antigravity locally".into(),
                            ));
                            continue;
                        }
                    }
                }
                RefreshOutcome::Rejected => {
                    account_snaps.push(mgr.record_auth_failure(
                        ProviderId::Antigravity,
                        &acc.id,
                        &acc.label,
                        "Google session revoked — sign in again".into(),
                    ));
                    continue;
                }
                RefreshOutcome::Unavailable => {
                    res = QuotaReadResult::Unavailable("Auth refresh unreachable".into());
                }
            }
        }

        if matches!(res, QuotaReadResult::Denied) && allow_local_probe {
            if let Some((_email, plan_name, windows)) = probe_local_language_server(&agent) {
                if plan_name.is_some() {
                    acc.cached_plan = plan_name;
                }
                res = QuotaReadResult::Success(windows);
            }
        }

        let snap = match res {
            QuotaReadResult::Success(windows) => {
                let s = AccountSnapshot {
                    account_id: acc.id.clone(),
                    account_label: acc.label.clone(),
                    plan_name: acc.cached_plan.clone(),
                    windows,
                    fetched_at: Some(now),
                    freshness: FreshnessState::Current,
                };
                mgr.record_success(ProviderId::Antigravity, s)
            }
            QuotaReadResult::TokenRefused => mgr.record_auth_failure(
                ProviderId::Antigravity,
                &acc.id,
                &acc.label,
                "Sign in again to refresh Antigravity access".into(),
            ),
            QuotaReadResult::Denied => {
                if eff_client_secret.is_none() {
                    mgr.record_auth_failure(
                        ProviderId::Antigravity,
                        &acc.id,
                        &acc.label,
                        "Cloud Code returned 403 and no OAuth secret or local Antigravity server is available".into(),
                    )
                } else {
                    mgr.record_transient_failure(
                        ProviderId::Antigravity,
                        &acc.id,
                        &acc.label,
                        "Google does not expose quota summary for this account (403)".into(),
                    )
                }
            }
            QuotaReadResult::RateLimited(retry_secs) => {
                mgr.record_rate_limited(ProviderId::Antigravity, &acc.id, &acc.label, retry_secs, now)
            }
            QuotaReadResult::Unavailable(reason) => {
                mgr.record_transient_failure(ProviderId::Antigravity, &acc.id, &acc.label, reason)
            }
        };
        account_snaps.push(snap);
    }

    if store_dirty && !store.antigravity.is_empty() {
        for stored in &mut store.antigravity {
            if let Some(updated) = working_accounts.iter().find(|w| w.id == stored.id) {
                *stored = updated.clone();
            }
        }
        let _ = store.save_default();
    }

    ProviderSnapshot {
        provider: ProviderId::Antigravity,
        accounts: account_snaps,
        active_account_idx: 0,
        refreshing: false,
    }
}

fn generate_random_urlsafe(seed_tag: &str, bytes_len: usize) -> String {
    let t = Utc::now().timestamp_nanos_opt().unwrap_or(0);
    let pid = std::process::id();
    let mut h = Sha256::new();
    h.update(seed_tag.as_bytes());
    h.update(t.to_le_bytes());
    h.update(pid.to_le_bytes());
    let d1 = h.finalize();
    let mut h2 = Sha256::new();
    h2.update(d1);
    h2.update(Instant::now().elapsed().as_nanos().to_le_bytes());
    let d2 = h2.finalize();
    let combined = [d1.as_slice(), d2.as_slice()].concat();
    URL_SAFE_NO_PAD.encode(&combined[..bytes_len.min(combined.len())])
}

/// Interactive RFC 8252 loopback Google OAuth 2.0 + PKCE login flow.
/// Requires `BRIM_ANTIGRAVITY_CLIENT_SECRET` or `antigravity-oauth.json` in Brim's data directory
/// (unless a custom public PKCE `BRIM_ANTIGRAVITY_CLIENT_ID` is configured).
pub fn perform_oauth_login(cancel: Arc<AtomicBool>) -> Result<StoredAntigravityAccount, String> {
    let oauth_cfg = resolve_oauth_client_config();
    if oauth_cfg.client_id == DEFAULT_CLIENT_ID && oauth_cfg.client_secret.is_none() {
        return Err(
            "Antigravity OAuth client secret not configured. Set BRIM_ANTIGRAVITY_CLIENT_SECRET or create antigravity-oauth.json in Brim's app data directory."
                .to_string(),
        );
    }

    let listener = TcpListener::bind("127.0.0.1:0")
        .map_err(|e| format!("Failed to bind local OAuth callback port: {e}"))?;
    let port = listener
        .local_addr()
        .map_err(|e| format!("Local port read error: {e}"))?
        .port();
    listener
        .set_nonblocking(true)
        .map_err(|e| format!("Set nonblocking error: {e}"))?;

    let redirect_uri = format!("http://127.0.0.1:{port}");
    let state = generate_random_urlsafe("oauth-state", 24);
    let code_verifier = generate_random_urlsafe("pkce-verifier", 48);
    let challenge_digest = Sha256::digest(code_verifier.as_bytes());
    let code_challenge = URL_SAFE_NO_PAD.encode(challenge_digest);

    let auth_url = url::Url::parse_with_params(
        GOOGLE_OAUTH_AUTH_URL,
        &[
            ("client_id", oauth_cfg.client_id.as_str()),
            ("redirect_uri", redirect_uri.as_str()),
            ("response_type", "code"),
            (
                "scope",
                "openid email profile https://www.googleapis.com/auth/cloud-platform",
            ),
            ("access_type", "offline"),
            ("prompt", "consent"),
            ("state", state.as_str()),
            ("code_challenge", code_challenge.as_str()),
            ("code_challenge_method", "S256"),
        ],
    )
    .map_err(|e| format!("Build OAuth URL: {e}"))?;

    open_url_in_browser(auth_url.as_str())?;

    let deadline = Instant::now() + StdDuration::from_secs(120);
    let auth_code = loop {
        if cancel.load(Ordering::Relaxed) {
            return Err("Sign-in cancelled".to_string());
        }
        if Instant::now() >= deadline {
            return Err("Google sign-in timed out after 2 minutes".to_string());
        }
        match listener.accept() {
            Ok((mut stream, _)) => {
                let _ = stream.set_read_timeout(Some(StdDuration::from_secs(3)));
                let mut buf = [0u8; 4096];
                let n = stream.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                let first_line = req.lines().next().unwrap_or("");
                let path_part = first_line.split_whitespace().nth(1).unwrap_or("/");
                if path_part.starts_with("/favicon") {
                    let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
                    continue;
                }
                let full = format!("http://127.0.0.1{path_part}");
                let parsed = url::Url::parse(&full).ok();
                let mut got_code: Option<String> = None;
                let mut got_state: Option<String> = None;
                let mut got_err: Option<String> = None;
                if let Some(u) = parsed {
                    for (k, v) in u.query_pairs() {
                        match k.as_ref() {
                            "code" => got_code = Some(v.into_owned()),
                            "state" => got_state = Some(v.into_owned()),
                            "error" => got_err = Some(v.into_owned()),
                            _ => {}
                        }
                    }
                }

                if got_state.as_deref() != Some(state.as_str()) {
                    let html = "<!doctype html><html><body style='font-family:system-ui;background:#0f1218;color:#eef0f5;padding:40px'><h3>Sign-in state mismatch</h3><p>Close this tab and try again from Brim.</p></body></html>";
                    let resp = format!("HTTP/1.1 400 Bad Request\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", html.len(), html);
                    let _ = stream.write_all(resp.as_bytes());
                    continue;
                }

                if let Some(err) = got_err {
                    let html = format!("<!doctype html><html><body style='font-family:system-ui;background:#0f1218;color:#eef0f5;padding:40px'><h3>Sign-in declined</h3><p>Google returned: {err}</p></body></html>");
                    let resp = format!("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", html.len(), html);
                    let _ = stream.write_all(resp.as_bytes());
                    return Err(format!("Google sign-in denied: {err}"));
                }

                if let Some(code) = got_code {
                    let html = "<!doctype html><html><body style='font-family:system-ui;background:#0f1218;color:#eef0f5;padding:40px'><h3>Signed in to Brim</h3><p>You can close this browser tab and return to Brim.</p></body></html>";
                    let resp = format!("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", html.len(), html);
                    let _ = stream.write_all(resp.as_bytes());
                    break code;
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(StdDuration::from_millis(60));
            }
            Err(e) => return Err(format!("OAuth listener error: {e}")),
        }
    };

    let agent = ureq::Agent::new();
    let mut form: Vec<(&str, &str)> = vec![
        ("client_id", oauth_cfg.client_id.as_str()),
        ("code", auth_code.as_str()),
        ("code_verifier", code_verifier.as_str()),
        ("redirect_uri", redirect_uri.as_str()),
        ("grant_type", "authorization_code"),
    ];
    if let Some(secret) = oauth_cfg.client_secret.as_deref() {
        form.push(("client_secret", secret));
    }

    let token_res = agent
        .post(GOOGLE_OAUTH_TOKEN_URL)
        .timeout(StdDuration::from_secs(15))
        .send_form(&form)
        .map_err(|e| format!("Token exchange failed: {e}"))?;

    let token_json: Value = token_res
        .into_json()
        .map_err(|e| format!("Invalid token JSON: {e}"))?;
    let access_token = token_json
        .get("access_token")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "Missing access_token in OAuth response".to_string())?
        .to_string();
    let refresh_token = token_json
        .get("refresh_token")
        .and_then(|v| v.as_str())
        .ok_or_else(|| {
            "Missing refresh_token (revoke & re-consent if already authorized)".to_string()
        })?
        .to_string();
    let expires_in = token_json
        .get("expires_in")
        .and_then(|v| v.as_i64())
        .unwrap_or(3600);

    let (email, name) = fetch_account_identity(
        &agent,
        &access_token,
        token_json.get("id_token").and_then(|v| v.as_str()),
    );
    let id_seed = email.as_deref().unwrap_or(&refresh_token);
    let id = format!("{:x}", Sha256::digest(id_seed.as_bytes()))[..12].to_string();
    let label = email
        .clone()
        .or(name)
        .unwrap_or_else(|| format!("Account {}", &id[..6]));

    let now = Utc::now();
    let ca = fetch_code_assist(&agent, &access_token).ok();

    Ok(StoredAntigravityAccount {
        id,
        label,
        email_display: email,
        refresh_token,
        cached_access_token: Some(access_token),
        access_expires_at: Some(now + Duration::seconds(expires_in)),
        cached_plan: ca.as_ref().and_then(|c| c.plan_name.clone()),
        cached_project: ca.as_ref().and_then(|c| c.project.clone()),
        plan_fetched_at: ca.map(|_| now),
    })
}

pub(crate) fn decode_jwt_identity(jwt: &str) -> (Option<String>, Option<String>) {
    let mut parts = jwt.split('.');
    let _hdr = parts.next();
    if let Some(payload) = parts.next() {
        if let Ok(bytes) = URL_SAFE_NO_PAD
            .decode(payload)
            .or_else(|_| STANDARD.decode(payload))
        {
            if let Ok(v) = serde_json::from_slice::<Value>(&bytes) {
                let email = v
                    .get("email")
                    .and_then(|x| x.as_str())
                    .map(|s| s.to_string());
                let name = v
                    .get("name")
                    .and_then(|x| x.as_str())
                    .map(|s| s.to_string());
                return (email, name);
            }
        }
    }
    (None, None)
}

fn fetch_account_identity(
    agent: &ureq::Agent,
    access_token: &str,
    id_token: Option<&str>,
) -> (Option<String>, Option<String>) {
    if let Ok(resp) = agent
        .get(GOOGLE_USERINFO_URL)
        .timeout(StdDuration::from_secs(6))
        .set("Authorization", &format!("Bearer {access_token}"))
        .call()
    {
        if let Ok(v) = resp.into_json::<Value>() {
            let email = v
                .get("email")
                .and_then(|x| x.as_str())
                .map(|s| s.to_string());
            let name = v
                .get("name")
                .and_then(|x| x.as_str())
                .map(|s| s.to_string());
            if email.is_some() || name.is_some() {
                return (email, name);
            }
        }
    }
    if let Some(jwt) = id_token {
        return decode_jwt_identity(jwt);
    }
    (None, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_all_5_antigravity_pools_and_plan_tiers() {
        let ca_raw = br#"{
            "paidTier": { "id": "g1-pro-tier", "name": "Google AI Pro" },
            "cloudaicompanionProject": "projects/my-proj"
        }"#;
        let ca = parse_code_assist(ca_raw).unwrap();
        assert_eq!(ca.plan_name.as_deref(), Some("Google AI Pro"));
        assert_eq!(ca.project.as_deref(), Some("projects/my-proj"));

        let free_raw = br#"{"currentTier": {"id": "free-tier", "name": "Antigravity"}}"#;
        assert_eq!(
            parse_code_assist(free_raw).unwrap().plan_name.as_deref(),
            Some("Free")
        );

        let daily_raw = br#"{
          "groups": [
            {
              "displayName": "Gemini",
              "buckets": [
                {"bucketId": "gemini-5h", "remainingFraction": 0.68, "resetTime": "2026-12-03T08:30:00Z"},
                {"bucketId": "gemini-weekly", "remainingFraction": 0.42, "resetTime": "2026-12-08T06:00:00Z"}
              ]
            },
            {
              "displayName": "Gemini 4 Argon",
              "buckets": [
                {"bucketId": "gemini-argon-wtu-weekly", "window": "weekly", "remainingFraction": 0.84, "resetTime": "2026-12-07T00:00:00Z", "disabled": false}
              ]
            },
            {
              "displayName": "Claude Pool",
              "buckets": [
                {"bucketId": "3p-5h", "remainingFraction": 0.55, "resetTime": "2026-12-03T09:15:00Z"},
                {"bucketId": "3p-weekly", "remainingFraction": 0.91, "resetTime": "2026-12-09T00:00:00Z"}
              ]
            }
          ]
        }"#;

        assert!(is_complete_summary(daily_raw));
        let windows = parse_quota_summary(&[daily_raw]).unwrap();
        assert_eq!(windows.len(), 5);
        assert_eq!(windows[0].kind, QuotaKind::Session5h);
        assert_eq!(windows[0].used_percent, 32.0);
        assert_eq!(windows[1].kind, QuotaKind::Weekly7d);
        assert_eq!(windows[1].used_percent, 58.0);
        assert_eq!(windows[2].kind, QuotaKind::ArgonWeekly);
        assert_eq!(windows[2].used_percent, 16.0);
        assert_eq!(windows[3].kind, QuotaKind::ClaudePool5h);
        assert_eq!(windows[3].used_percent, 45.0);
        assert_eq!(windows[4].kind, QuotaKind::ClaudePoolWeekly);
        assert_eq!(windows[4].used_percent, 9.0);
    }

    #[test]
    fn merges_partial_daily_with_prod_without_overwriting_daily() {
        let daily_partial = br#"{
          "groups": [{
            "displayName": "Gemini",
            "buckets": [
              {"bucketId": "gemini-5h", "remainingFraction": 0.25},
              {"bucketId": "gemini-weekly", "remainingFraction": 0.50}
            ]
          }]
        }"#;
        let prod_full = br#"{
          "groups": [{
            "displayName": "All",
            "buckets": [
              {"bucketId": "gemini-5h", "remainingFraction": 1.0},
              {"bucketId": "gemini-weekly", "remainingFraction": 1.0},
              {"bucketId": "3p-5h", "remainingFraction": 0.70}
            ]
          }]
        }"#;

        assert!(!is_complete_summary(daily_partial));
        let windows = parse_quota_summary(&[daily_partial, prod_full]).unwrap();
        assert_eq!(windows.len(), 3);
        assert_eq!(windows[0].used_percent, 75.0);
        assert_eq!(windows[1].used_percent, 50.0);
        assert_eq!(windows[2].kind, QuotaKind::ClaudePool5h);
        assert_eq!(windows[2].used_percent, 30.0);
    }

    #[test]
    fn drops_missing_fraction_and_disabled_argon() {
        let raw = br#"{
          "groups": [
            {
              "displayName": "Gemini",
              "buckets": [
                {"bucketId": "gemini-5h", "resetTime": "2026-12-03T08:30:00Z"},
                {"bucketId": "gemini-weekly", "remainingFraction": 0.9}
              ]
            },
            {
              "displayName": "Gemini 4 Argon",
              "buckets": [
                {"bucketId": "gemini-argon-wtu-weekly", "window": "weekly", "remainingFraction": 0.5, "disabled": true}
              ]
            }
          ]
        }"#;
        let windows = parse_quota_summary(&[raw]).unwrap();
        assert_eq!(windows.len(), 1);
        assert_eq!(windows[0].kind, QuotaKind::Weekly7d);
    }

    #[test]
    fn resolves_oauth_config_from_json_and_env_without_hardcoded_secret() {
        let dir = std::env::temp_dir().join(format!("brim_ag_oauth_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("antigravity-oauth.json"),
            r#"{"client_id":"custom-id","client_secret":"custom-secret-val"}"#,
        )
        .unwrap();

        let cfg_file = resolve_oauth_client_config_from(None, None, Some(&dir));
        assert_eq!(cfg_file.client_id, "custom-id");
        assert_eq!(cfg_file.client_secret.as_deref(), Some("custom-secret-val"));

        let cfg_env = resolve_oauth_client_config_from(
            Some("env-id".into()),
            Some("env-secret".into()),
            Some(&dir),
        );
        assert_eq!(cfg_env.client_id, "env-id");
        assert_eq!(cfg_env.client_secret.as_deref(), Some("env-secret"));

        let cfg_none = resolve_oauth_client_config_from(None, None, None);
        assert_eq!(cfg_none.client_id, DEFAULT_CLIENT_ID);
        assert!(cfg_none.client_secret.is_none());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn parses_go_keyring_base64_and_language_server_cmdline_and_status() {
        let payload = br#"{"auth_method":"oauth","email":"dev@example.com","token":{"access_token":"ya29.abc","refresh_token":"1//ref","expiry":"2026-12-09T00:00:00Z"}}"#;
        let encoded = format!("go-keyring-base64:{}", STANDARD.encode(payload));
        let discovered = parse_local_antigravity_secret(&encoded, "keychain").unwrap();
        assert_eq!(
            discovered.account.email_display.as_deref(),
            Some("dev@example.com")
        );
        assert_eq!(
            discovered.account.cached_access_token.as_deref(),
            Some("ya29.abc")
        );
        assert_eq!(discovered.account.refresh_token, "1//ref");

        let cmd = r#""C:\Program Files\Antigravity\language_server_windows_x64.exe" --csrf_token=tok_123 --extension_server_port 44123 --https_server_port=44124"#;
        let (csrf, ports) = parse_language_server_cmdline(cmd).unwrap();
        assert_eq!(csrf, "tok_123");
        assert_eq!(ports, vec![44123, 44124]);

        let status_json = br#"{
          "userStatus": {
            "email": "dev@example.com",
            "planStatus": { "planInfo": { "planName": "Google AI Pro" } },
            "cascadeModelConfigData": {
              "clientModelConfigs": [
                { "label": "Gemini 3 Pro", "quotaInfo": { "remainingFraction": 0.72, "resetTime": "2026-12-08T18:00:00Z" } },
                { "label": "Claude 4.5 Sonnet", "quotaInfo": { "remainingFraction": 0.40, "resetTime": "2026-12-08T18:00:00Z" } }
              ]
            }
          }
        }"#;
        let (email, plan, windows) = parse_language_server_user_status(status_json).unwrap();
        assert_eq!(email.as_deref(), Some("dev@example.com"));
        assert_eq!(plan.as_deref(), Some("Google AI Pro"));
        assert_eq!(windows.len(), 2);
        assert_eq!(windows[0].kind, QuotaKind::Session5h);
        assert_eq!(windows[0].used_percent, 28.0);
        assert_eq!(windows[1].kind, QuotaKind::ClaudePool5h);
        assert_eq!(windows[1].used_percent, 60.0);
    }

    #[test]
    fn refresh_returns_auth_required_when_secret_and_local_server_absent() {
        let mut store = AccountsStore {
            antigravity: vec![StoredAntigravityAccount {
                id: "acc1".into(),
                label: "dev@example.com".into(),
                email_display: Some("dev@example.com".into()),
                refresh_token: "1//sample-refresh".into(),
                cached_access_token: None,
                access_expires_at: None,
                cached_plan: None,
                cached_project: None,
                plan_fetched_at: None,
            }],
        };
        let oauth_cfg = OAuthClientConfig {
            client_id: DEFAULT_CLIENT_ID.to_string(),
            client_secret: None,
        };
        let mut mgr = RefreshManager::default();
        let now = Utc::now();
        let snap = refresh_accounts_internal(&mut store, &[], oauth_cfg, &mut mgr, now, false);
        assert_eq!(snap.accounts.len(), 1);
        assert!(matches!(
            snap.accounts[0].freshness,
            FreshnessState::AuthRequired { .. }
        ));
    }
}
