use crate::auth_discovery::{
    home_dir, http_agent, parse_flexible_timestamp, read_json_file, read_macos_keychain_secret,
    roaming_config_dir,
};
use crate::config::AppConfig;
use crate::model::{
    AccountSnapshot, FreshnessState, ProviderId, ProviderSnapshot, QuotaKind, QuotaWindow,
};
use crate::providers::{parse_retry_after, RefreshManager, UsageProvider};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use chrono::{DateTime, Utc};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

const USAGE_URL: &str = "https://api2.cursor.sh/aiserver.v1.DashboardService/GetCurrentPeriodUsage";
const PLAN_URL: &str = "https://api2.cursor.sh/aiserver.v1.DashboardService/GetPlanInfo";
const KEYCHAIN_ACCESS_SERVICE: &str = "cursor-access-token";
const KEYCHAIN_REFRESH_SERVICE: &str = "cursor-refresh-token";
const SEALED_PREFIX: &str = "cursor-safe-storage:v1:";
const USER_AGENT: &str = "Brim/0.3.0";

const KEY_ACCESS_TOKEN: &str = "cursorAuth/accessToken";
const KEY_REFRESH_TOKEN: &str = "cursorAuth/refreshToken";
const KEY_CACHED_EMAIL: &str = "cursorAuth/cachedEmail";
const KEY_MEMBERSHIP: &str = "cursorAuth/stripeMembershipType";

pub struct Provider;

impl UsageProvider for Provider {
    fn id(&self) -> ProviderId {
        ProviderId::Cursor
    }

    fn detect_auth(&self, _cfg: &AppConfig) -> bool {
        !matches!(discover_auth(), CursorAuth::Missing)
    }

    fn refresh(
        &self,
        _cfg: &AppConfig,
        mgr: &mut RefreshManager,
        now: DateTime<Utc>,
    ) -> ProviderSnapshot {
        let cred = match discover_auth() {
            CursorAuth::Ready(c) => c,
            CursorAuth::Sealed => {
                let snap = mgr.record_auth_failure(
                    self.id(),
                    "default",
                    "Cursor",
                    "Cursor IDE token is sealed (`cursor-safe-storage:v1:`) — run `agent login` to authenticate Cursor CLI".to_string(),
                );
                return snapshot_single(self.id(), snap);
            }
            CursorAuth::Missing => {
                return RefreshManager::not_configured_snapshot(
                    self.id(),
                    "Sign in to Cursor or run `agent login` to connect Cursor",
                );
            }
        };

        let account_id = cred
            .email
            .clone()
            .unwrap_or_else(|| "default".to_string());
        let account_label = cred
            .email
            .clone()
            .unwrap_or_else(|| "Cursor".to_string());

        if let Some(until) = mgr.is_in_cooldown(self.id(), &account_id, now) {
            return snapshot_single(
                self.id(),
                cooldown_snapshot(mgr, self.id(), &account_id, &account_label, until),
            );
        }

        let usage_outcome = call_connect_rpc(USAGE_URL, &cred.access_token, now);
        let account_snap = match usage_outcome {
            RpcOutcome::Ok(usage_body) => {
                let plan_body = match call_connect_rpc(PLAN_URL, &cred.access_token, now) {
                    RpcOutcome::Ok(v) => Some(v),
                    _ => None,
                };
                let snap = build_account_snapshot(
                    &account_id,
                    &account_label,
                    cred.plan_hint.as_deref(),
                    &usage_body,
                    plan_body.as_ref(),
                    now,
                );
                mgr.record_success(self.id(), snap)
            }
            RpcOutcome::RateLimited { retry_after } => mgr.record_rate_limited(
                self.id(),
                &account_id,
                &account_label,
                retry_after,
                now,
            ),
            RpcOutcome::Auth(msg) => {
                mgr.record_auth_failure(self.id(), &account_id, &account_label, msg)
            }
            RpcOutcome::Transient(reason) => mgr.record_transient_failure(
                self.id(),
                &account_id,
                &account_label,
                reason,
            ),
        };

        snapshot_single(self.id(), account_snap)
    }
}

#[derive(Debug, Clone)]
struct CursorCredential {
    access_token: String,
    _refresh_token: Option<String>,
    email: Option<String>,
    plan_hint: Option<String>,
}

#[derive(Debug)]
enum CursorAuth {
    Ready(CursorCredential),
    Sealed,
    Missing,
}

#[derive(Debug)]
enum RpcOutcome {
    Ok(Value),
    RateLimited { retry_after: Option<i64> },
    Auth(String),
    Transient(String),
}

fn candidate_cli_json_files(home: Option<&PathBuf>) -> Vec<PathBuf> {
    let Some(h) = home else {
        return Vec::new();
    };
    let dir = h.join(".cursor");
    vec![dir.join("cli-config.json"), dir.join("auth.json")]
}

fn candidate_vscdb_files(roaming: Option<&PathBuf>, home: Option<&PathBuf>) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Some(r) = roaming {
        paths.push(r.join("Cursor").join("User").join("globalStorage").join("state.vscdb"));
    }
    #[cfg(target_os = "macos")]
    if let Some(h) = home {
        let p = h
            .join("Library")
            .join("Application Support")
            .join("Cursor")
            .join("User")
            .join("globalStorage")
            .join("state.vscdb");
        if !paths.contains(&p) {
            paths.push(p);
        }
    }
    #[cfg(not(target_os = "macos"))]
    let _ = home;
    paths
}

fn discover_auth() -> CursorAuth {
    let home = home_dir();
    let roaming = roaming_config_dir();
    discover_auth_from_sources(
        read_macos_keychain_secret(KEYCHAIN_ACCESS_SERVICE, None).as_deref(),
        read_macos_keychain_secret(KEYCHAIN_REFRESH_SERVICE, None).as_deref(),
        &candidate_cli_json_files(home.as_ref()),
        &candidate_vscdb_files(roaming.as_ref(), home.as_ref()),
    )
}

fn discover_auth_from_sources(
    keychain_access: Option<&str>,
    keychain_refresh: Option<&str>,
    cli_files: &[PathBuf],
    vscdb_files: &[PathBuf],
) -> CursorAuth {
    let mut saw_sealed = false;
    let mut email_hint: Option<String> = None;
    let mut plan_hint: Option<String> = None;

    // 1. Cursor CLI Keychain items
    if let Some(raw_tok) = keychain_access.map(str::trim).filter(|s| !s.is_empty()) {
        if is_sealed_token(raw_tok) {
            saw_sealed = true;
        } else {
            let clean_tok = extract_token_or_json(raw_tok);
            if let Some(tok) = clean_tok {
                if is_sealed_token(&tok) {
                    saw_sealed = true;
                } else {
                    return CursorAuth::Ready(CursorCredential {
                        email: email_from_jwt(&tok),
                        access_token: tok,
                        _refresh_token: keychain_refresh.map(str::trim).map(str::to_string),
                        plan_hint: None,
                    });
                }
            }
        }
    }

    // 2. ~/.cursor/cli-config.json & ~/.cursor/auth.json
    for path in cli_files {
        if let Some(val) = read_json_file(path) {
            match parse_cli_auth_json(&val) {
                CursorAuth::Ready(mut cred) => {
                    if cred.email.is_none() {
                        cred.email = email_from_jwt(&cred.access_token);
                    }
                    return CursorAuth::Ready(cred);
                }
                CursorAuth::Sealed => saw_sealed = true,
                CursorAuth::Missing => {}
            }
        }
    }

    // 3. Cursor IDE state.vscdb
    for path in vscdb_files {
        if let Some(kv) = read_cursor_vscdb_items(path) {
            if email_hint.is_none() {
                email_hint = kv.get(KEY_CACHED_EMAIL).cloned();
            }
            if plan_hint.is_none() {
                plan_hint = kv.get(KEY_MEMBERSHIP).cloned();
            }
            if let Some(raw_access) = kv.get(KEY_ACCESS_TOKEN) {
                let tok = unwrap_json_quoted_string(raw_access);
                if is_sealed_token(&tok) {
                    saw_sealed = true;
                } else if !tok.is_empty() {
                    let refresh = kv
                        .get(KEY_REFRESH_TOKEN)
                        .map(|s| unwrap_json_quoted_string(s))
                        .filter(|s| !s.is_empty() && !is_sealed_token(s));
                    let email = email_hint.or_else(|| email_from_jwt(&tok));
                    return CursorAuth::Ready(CursorCredential {
                        access_token: tok,
                        _refresh_token: refresh,
                        email,
                        plan_hint,
                    });
                }
            }
        }
    }

    if saw_sealed {
        CursorAuth::Sealed
    } else {
        CursorAuth::Missing
    }
}

fn is_sealed_token(tok: &str) -> bool {
    tok.trim().starts_with(SEALED_PREFIX)
}

fn unwrap_json_quoted_string(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.starts_with('"') && trimmed.ends_with('"') && trimmed.len() >= 2 {
        if let Ok(unquoted) = serde_json::from_str::<String>(trimmed) {
            return unquoted.trim().to_string();
        }
    }
    trimmed.to_string()
}

fn extract_token_or_json(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.starts_with('{') {
        if let Ok(val) = serde_json::from_str::<Value>(trimmed) {
            return match parse_cli_auth_json(&val) {
                CursorAuth::Ready(c) => Some(c.access_token),
                CursorAuth::Sealed => Some(SEALED_PREFIX.to_string()),
                CursorAuth::Missing => None,
            };
        }
    }
    Some(unwrap_json_quoted_string(trimmed))
}

fn parse_cli_auth_json(val: &Value) -> CursorAuth {
    let Some(root) = val.as_object() else {
        return CursorAuth::Missing;
    };
    let auth_obj = root
        .get("authInfo")
        .or_else(|| root.get("auth"))
        .and_then(Value::as_object)
        .unwrap_or(root);

    let access = auth_obj
        .get("accessToken")
        .or_else(|| auth_obj.get("access_token"))
        .or_else(|| auth_obj.get("token"))
        .or_else(|| root.get("accessToken"))
        .or_else(|| root.get("access_token"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let Some(tok) = access else {
        return CursorAuth::Missing;
    };
    if is_sealed_token(tok) {
        return CursorAuth::Sealed;
    }

    let refresh = auth_obj
        .get("refreshToken")
        .or_else(|| auth_obj.get("refresh_token"))
        .or_else(|| root.get("refreshToken"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty() && !is_sealed_token(s))
        .map(str::to_string);

    let email = auth_obj
        .get("email")
        .or_else(|| root.get("email"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    CursorAuth::Ready(CursorCredential {
        access_token: tok.to_string(),
        _refresh_token: refresh,
        email,
        plan_hint: None,
    })
}

fn email_from_jwt(token: &str) -> Option<String> {
    let payload_b64 = token.split('.').nth(1)?.trim().trim_end_matches('=');
    if payload_b64.is_empty() {
        return None;
    }
    let bytes = URL_SAFE_NO_PAD.decode(payload_b64).ok()?;
    let val: Value = serde_json::from_slice(&bytes).ok()?;
    val.get("email")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn call_connect_rpc(url: &str, access_token: &str, now: DateTime<Utc>) -> RpcOutcome {
    let agent = http_agent();
    match agent
        .post(url)
        .set("Authorization", &format!("Bearer {access_token}"))
        .set("Content-Type", "application/json")
        .set("Connect-Protocol-Version", "1")
        .set("Accept", "application/json")
        .set("User-Agent", USER_AGENT)
        .send_json(json!({}))
    {
        Ok(resp) => match resp.into_json::<Value>() {
            Ok(v) => RpcOutcome::Ok(v),
            Err(e) => RpcOutcome::Transient(format!("invalid Cursor response JSON: {e}")),
        },
        Err(ureq::Error::Status(429, resp)) => {
            let retry_after = parse_retry_after(resp.header("retry-after"), now);
            RpcOutcome::RateLimited { retry_after }
        }
        Err(ureq::Error::Status(code @ (401 | 403), _)) => RpcOutcome::Auth(format!(
            "Cursor session unauthorized (HTTP {code}) — run `agent login`"
        )),
        Err(ureq::Error::Status(code, resp)) => {
            let body = resp.into_string().unwrap_or_default();
            RpcOutcome::Transient(format!(
                "Cursor API HTTP {code}: {}",
                summarize_err_text(&body)
            ))
        }
        Err(ureq::Error::Transport(e)) => {
            RpcOutcome::Transient(format!("Cursor API unreachable: {e}"))
        }
    }
}

fn build_account_snapshot(
    account_id: &str,
    account_label: &str,
    plan_hint: Option<&str>,
    usage_body: &Value,
    plan_body: Option<&Value>,
    now: DateTime<Utc>,
) -> AccountSnapshot {
    let mut windows = Vec::new();
    let resets_at = usage_body
        .get("billingCycleEnd")
        .or_else(|| usage_body.get("billing_cycle_end"))
        .and_then(parse_flexible_timestamp);

    if let Some(plan_usage) = usage_body
        .get("planUsage")
        .or_else(|| usage_body.get("plan_usage"))
    {
        if let Some(w) = parse_plan_usage_window(plan_usage, resets_at) {
            windows.push(w);
        }
    }

    if let Some(spend_usage) = usage_body
        .get("spendLimitUsage")
        .or_else(|| usage_body.get("spend_limit_usage"))
    {
        if let Some(w) = parse_spend_limit_window(spend_usage, resets_at) {
            windows.push(w);
        }
    }

    let plan_name = extract_plan_name(plan_body, plan_hint);

    AccountSnapshot {
        account_id: account_id.to_string(),
        account_label: account_label.to_string(),
        plan_name,
        windows,
        fetched_at: Some(now),
        freshness: FreshnessState::Current,
    }
}

fn parse_plan_usage_window(
    plan_usage: &Value,
    resets_at: Option<DateTime<Utc>>,
) -> Option<QuotaWindow> {
    let obj = plan_usage.as_object()?;
    let total_pct = obj
        .get("totalPercentUsed")
        .or_else(|| obj.get("total_percent_used"))
        .and_then(parse_json_f64);

    let limit = obj.get("limit").and_then(parse_json_f64);
    let total_spend = obj
        .get("totalSpend")
        .or_else(|| obj.get("total_spend"))
        .or_else(|| obj.get("includedSpend"))
        .and_then(parse_json_f64);
    let remaining = obj.get("remaining").and_then(parse_json_f64);

    let used_pct = if let Some(p) = total_pct.filter(|v| v.is_finite()) {
        p
    } else if let Some(lim) = limit.filter(|v| v.is_finite() && *v > 0.0) {
        if let Some(spent) = total_spend.filter(|v| v.is_finite()) {
            (spent / lim) * 100.0
        } else if let Some(rem) = remaining.filter(|v| v.is_finite()) {
            ((lim - rem) / lim) * 100.0
        } else {
            return None;
        }
    } else {
        return None;
    };

    let auto_pct = obj
        .get("autoPercentUsed")
        .or_else(|| obj.get("auto_percent_used"))
        .and_then(parse_json_f64)
        .filter(|v| v.is_finite());
    let api_pct = obj
        .get("apiPercentUsed")
        .or_else(|| obj.get("api_percent_used"))
        .and_then(parse_json_f64)
        .filter(|v| v.is_finite());

    let mut win = QuotaWindow::new(QuotaKind::Weekly7d, used_pct, resets_at).with_label("Total");
    if let (Some(auto_v), Some(api_v)) = (auto_pct, api_pct) {
        win = win.with_detail(format!("Auto {auto_v:.0}% · API {api_v:.0}%"));
    } else if let (Some(spent), Some(lim)) = (total_spend, limit) {
        if spent.is_finite() && lim.is_finite() && lim > 0.0 {
            win = win.with_detail(format!("${:.2} / ${:.2}", spent / 100.0, lim / 100.0));
        }
    }
    Some(win)
}

fn parse_spend_limit_window(
    spend_usage: &Value,
    resets_at: Option<DateTime<Utc>>,
) -> Option<QuotaWindow> {
    let obj = spend_usage.as_object()?;
    let limit_type = obj
        .get("limitType")
        .or_else(|| obj.get("limit_type"))
        .and_then(Value::as_str)
        .unwrap_or("user");

    let ind_limit = obj
        .get("individualLimit")
        .or_else(|| obj.get("individual_limit"))
        .and_then(parse_json_f64)
        .filter(|v| v.is_finite() && *v > 0.0);

    let limit = ind_limit.or_else(|| {
        if !limit_type.eq_ignore_ascii_case("team") {
            obj.get("limit")
                .and_then(parse_json_f64)
                .filter(|v| v.is_finite() && *v > 0.0)
        } else {
            None
        }
    })?;

    let ind_remaining = obj
        .get("individualRemaining")
        .or_else(|| obj.get("individual_remaining"))
        .and_then(parse_json_f64)
        .filter(|v| v.is_finite());

    let total_spend = obj
        .get("totalSpend")
        .or_else(|| obj.get("total_spend"))
        .or_else(|| obj.get("individualUsed"))
        .and_then(parse_json_f64)
        .filter(|v| v.is_finite());

    let used = if let Some(rem) = ind_remaining {
        (limit - rem).max(0.0)
    } else if let Some(spent) = total_spend {
        spent.max(0.0)
    } else {
        0.0
    };

    let used_pct = (used / limit) * 100.0;
    let detail = format!("${:.2} / ${:.2}", used / 100.0, limit / 100.0);
    Some(
        QuotaWindow::new(QuotaKind::ExtraUsage, used_pct, resets_at)
            .with_label("On-demand")
            .with_detail(detail),
    )
}

fn extract_plan_name(plan_body: Option<&Value>, plan_hint: Option<&str>) -> Option<String> {
    if let Some(body) = plan_body {
        let from_api = body
            .get("planInfo")
            .or_else(|| body.get("plan_info"))
            .and_then(|p| p.get("planName").or_else(|| p.get("plan_name")))
            .or_else(|| body.get("planName").or_else(|| body.get("plan_name")))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string);
        if from_api.is_some() {
            return from_api;
        }
    }

    let hint = plan_hint.map(unwrap_json_quoted_string)?;
    if hint.is_empty() {
        return None;
    }
    let mut chars = hint.chars();
    let first = chars.next()?;
    Some(format!(
        "{}{}",
        first.to_uppercase(),
        chars.as_str().to_ascii_lowercase()
    ))
}

fn parse_json_f64(val: &Value) -> Option<f64> {
    if let Some(f) = val.as_f64() {
        Some(f)
    } else if let Some(s) = val.as_str() {
        s.trim().parse::<f64>().ok()
    } else {
        None
    }
}

// =============================================================================
// Minimal read-only SQLite3 (+ WAL) reader for VS Code / Cursor `ItemTable`
// =============================================================================

const SQLITE_MAGIC: &[u8; 16] = b"SQLite format 3\0";
const WAL_MAGIC_LE: u32 = 0x377f_0682;
const WAL_MAGIC_BE: u32 = 0x377f_0683;

fn read_cursor_vscdb_items(db_path: &Path) -> Option<HashMap<String, String>> {
    let db_bytes = fs::read(db_path).ok()?;
    let wal_path = PathBuf::from(format!("{}-wal", db_path.display()));
    let wal_bytes = fs::read(&wal_path).ok();
    parse_sqlite_item_table(&db_bytes, wal_bytes.as_deref())
}

fn parse_sqlite_item_table(db: &[u8], wal: Option<&[u8]>) -> Option<HashMap<String, String>> {
    if db.len() < 100 || &db[0..16] != SQLITE_MAGIC {
        return None;
    }
    let raw_ps = u16::from_be_bytes([db[16], db[17]]) as usize;
    let page_size = if raw_ps == 1 { 65536 } else { raw_ps };
    if page_size < 512 || page_size > 65536 || !page_size.is_power_of_two() {
        return None;
    }
    let reserved = db[20] as usize;
    let usable_size = page_size.checked_sub(reserved)?;
    if usable_size < 480 {
        return None;
    }

    let wal_pages = wal
        .map(|w| parse_wal_overlay(w, page_size))
        .unwrap_or_default();

    let pager = SqlitePager {
        db,
        wal_pages,
        page_size,
        usable_size,
    };

    let item_table_root = find_item_table_root(&pager)?;
    let wanted: HashSet<&str> = [
        KEY_ACCESS_TOKEN,
        KEY_REFRESH_TOKEN,
        KEY_CACHED_EMAIL,
        KEY_MEMBERSHIP,
    ]
    .into_iter()
    .collect();

    let mut out = HashMap::new();
    let mut visited = HashSet::new();
    collect_item_table_rows(&pager, item_table_root, &wanted, &mut visited, &mut out);
    Some(out)
}

struct SqlitePager<'a> {
    db: &'a [u8],
    wal_pages: HashMap<u32, &'a [u8]>,
    page_size: usize,
    usable_size: usize,
}

impl<'a> SqlitePager<'a> {
    fn page(&self, pgno: u32) -> Option<&'a [u8]> {
        if pgno == 0 {
            return None;
        }
        if let Some(p) = self.wal_pages.get(&pgno) {
            return Some(p);
        }
        let idx = (pgno as usize).checked_sub(1)?;
        let start = idx.checked_mul(self.page_size)?;
        let end = start.checked_add(self.page_size)?;
        self.db.get(start..end)
    }
}

fn parse_wal_overlay(wal: &[u8], page_size: usize) -> HashMap<u32, &[u8]> {
    let mut committed = HashMap::new();
    if wal.len() < 32 {
        return committed;
    }
    let magic = u32::from_be_bytes([wal[0], wal[1], wal[2], wal[3]]);
    if magic != WAL_MAGIC_LE && magic != WAL_MAGIC_BE {
        return committed;
    }
    let wal_ps = u32::from_be_bytes([wal[8], wal[9], wal[10], wal[11]]) as usize;
    if wal_ps != page_size {
        return committed;
    }
    let salt = &wal[16..24];
    let frame_size = 24 + page_size;
    let mut pending: Vec<(u32, &[u8])> = Vec::new();
    let mut offset = 32;

    while offset + frame_size <= wal.len() {
        let frame = &wal[offset..offset + frame_size];
        if &frame[8..16] != salt {
            break;
        }
        let pgno = u32::from_be_bytes([frame[0], frame[1], frame[2], frame[3]]);
        let commit_pages = u32::from_be_bytes([frame[4], frame[5], frame[6], frame[7]]);
        if pgno > 0 {
            pending.push((pgno, &frame[24..24 + page_size]));
        }
        if commit_pages > 0 {
            for (p, data) in pending.drain(..) {
                committed.insert(p, data);
            }
        }
        offset += frame_size;
    }
    committed
}

fn find_item_table_root(pager: &SqlitePager<'_>) -> Option<u32> {
    let mut visited = HashSet::new();
    find_item_table_root_in_page(pager, 1, &mut visited)
}

fn find_item_table_root_in_page(
    pager: &SqlitePager<'_>,
    pgno: u32,
    visited: &mut HashSet<u32>,
) -> Option<u32> {
    if !visited.insert(pgno) || visited.len() > 10_000 {
        return None;
    }
    let page = pager.page(pgno)?;
    let hdr = if pgno == 1 { 100 } else { 0 };
    let page_type = *page.get(hdr)?;
    let cell_count = u16::from_be_bytes([*page.get(hdr + 3)?, *page.get(hdr + 4)?]) as usize;

    match page_type {
        0x05 => {
            let ptr_base = hdr + 12;
            for i in 0..cell_count {
                let ptr_off = ptr_base + i * 2;
                let cell_off =
                    u16::from_be_bytes([*page.get(ptr_off)?, *page.get(ptr_off + 1)?]) as usize;
                let left_child = u32::from_be_bytes([
                    *page.get(cell_off)?,
                    *page.get(cell_off + 1)?,
                    *page.get(cell_off + 2)?,
                    *page.get(cell_off + 3)?,
                ]);
                if let Some(found) = find_item_table_root_in_page(pager, left_child, visited) {
                    return Some(found);
                }
            }
            let right_child = u32::from_be_bytes([
                *page.get(hdr + 8)?,
                *page.get(hdr + 9)?,
                *page.get(hdr + 10)?,
                *page.get(hdr + 11)?,
            ]);
            find_item_table_root_in_page(pager, right_child, visited)
        }
        0x0D => {
            let ptr_base = hdr + 8;
            for i in 0..cell_count {
                let ptr_off = ptr_base + i * 2;
                let cell_off =
                    u16::from_be_bytes([*page.get(ptr_off)?, *page.get(ptr_off + 1)?]) as usize;
                let Some(payload) = read_leaf_cell_payload(pager, page, cell_off) else {
                    continue;
                };
                if let Some(cols) = decode_record_columns(&payload, 4) {
                    let obj_type = cols.first().and_then(|c| c.as_text());
                    let obj_name = cols.get(1).and_then(|c| c.as_text());
                    let root_pg = cols.get(3).and_then(|c| c.as_int());
                    if obj_type.as_deref() == Some("table")
                        && obj_name
                            .as_deref()
                            .map(|n| n.eq_ignore_ascii_case("ItemTable"))
                            .unwrap_or(false)
                    {
                        if let Some(r) = root_pg.filter(|&r| r > 0) {
                            return Some(r as u32);
                        }
                    }
                }
            }
            None
        }
        _ => None,
    }
}

fn collect_item_table_rows(
    pager: &SqlitePager<'_>,
    pgno: u32,
    wanted: &HashSet<&str>,
    visited: &mut HashSet<u32>,
    out: &mut HashMap<String, String>,
) {
    if out.len() == wanted.len() || !visited.insert(pgno) || visited.len() > 20_000 {
        return;
    }
    let Some(page) = pager.page(pgno) else {
        return;
    };
    let hdr = if pgno == 1 { 100 } else { 0 };
    let Some(&page_type) = page.get(hdr) else {
        return;
    };
    let (Some(&c_hi), Some(&c_lo)) = (page.get(hdr + 3), page.get(hdr + 4)) else {
        return;
    };
    let cell_count = u16::from_be_bytes([c_hi, c_lo]) as usize;

    match page_type {
        0x05 => {
            let ptr_base = hdr + 12;
            for i in 0..cell_count {
                let ptr_off = ptr_base + i * 2;
                let (Some(&hi), Some(&lo)) = (page.get(ptr_off), page.get(ptr_off + 1)) else {
                    break;
                };
                let cell_off = u16::from_be_bytes([hi, lo]) as usize;
                let Some(child_slice) = page.get(cell_off..cell_off + 4) else {
                    continue;
                };
                let left_child = u32::from_be_bytes([
                    child_slice[0],
                    child_slice[1],
                    child_slice[2],
                    child_slice[3],
                ]);
                collect_item_table_rows(pager, left_child, wanted, visited, out);
                if out.len() == wanted.len() {
                    return;
                }
            }
            if let Some(rc) = page.get(hdr + 8..hdr + 12) {
                let right_child = u32::from_be_bytes([rc[0], rc[1], rc[2], rc[3]]);
                collect_item_table_rows(pager, right_child, wanted, visited, out);
            }
        }
        0x0D => {
            let ptr_base = hdr + 8;
            for i in 0..cell_count {
                let ptr_off = ptr_base + i * 2;
                let (Some(&hi), Some(&lo)) = (page.get(ptr_off), page.get(ptr_off + 1)) else {
                    break;
                };
                let cell_off = u16::from_be_bytes([hi, lo]) as usize;
                let Some(payload) = read_leaf_cell_payload(pager, page, cell_off) else {
                    continue;
                };
                let Some(cols) = decode_record_columns(&payload, 2) else {
                    continue;
                };
                let Some(key) = cols.first().and_then(|c| c.as_text()) else {
                    continue;
                };
                if wanted.contains(key.as_str()) {
                    if let Some(val) = cols.get(1).and_then(|c| c.as_text()) {
                        out.insert(key, val);
                        if out.len() == wanted.len() {
                            return;
                        }
                    }
                }
            }
        }
        _ => {}
    }
}

fn read_leaf_cell_payload(
    pager: &SqlitePager<'_>,
    page: &[u8],
    cell_off: usize,
) -> Option<Vec<u8>> {
    let mut pos = cell_off;
    let payload_len = read_varint(page, &mut pos)? as usize;
    let _rowid = read_varint(page, &mut pos)?;
    if payload_len > 1_048_576 {
        return None;
    }

    let u = pager.usable_size;
    let x = u.checked_sub(35)?;
    if payload_len <= x {
        return Some(page.get(pos..pos + payload_len)?.to_vec());
    }

    let m = ((u - 12) * 32 / 255).saturating_sub(23);
    let k = m + ((payload_len - m) % (u - 4));
    let inline_len = if k <= x { k } else { m };

    let mut buf = Vec::with_capacity(payload_len);
    buf.extend_from_slice(page.get(pos..pos + inline_len)?);
    let ov_slice = page.get(pos + inline_len..pos + inline_len + 4)?;
    let mut ov_pgno = u32::from_be_bytes([ov_slice[0], ov_slice[1], ov_slice[2], ov_slice[3]]);
    let mut visited_ov = HashSet::new();

    while buf.len() < payload_len && ov_pgno != 0 {
        if !visited_ov.insert(ov_pgno) || visited_ov.len() > 512 {
            return None;
        }
        let ov_page = pager.page(ov_pgno)?;
        let next = u32::from_be_bytes([ov_page[0], ov_page[1], ov_page[2], ov_page[3]]);
        let chunk_max = (u - 4).min(payload_len - buf.len());
        buf.extend_from_slice(ov_page.get(4..4 + chunk_max)?);
        ov_pgno = next;
    }

    if buf.len() == payload_len {
        Some(buf)
    } else {
        None
    }
}

fn read_varint(buf: &[u8], pos: &mut usize) -> Option<u64> {
    let mut val: u64 = 0;
    for i in 0..9 {
        let b = *buf.get(*pos)?;
        *pos += 1;
        if i == 8 {
            val = (val << 8) | (b as u64);
            return Some(val);
        }
        val = (val << 7) | ((b & 0x7f) as u64);
        if b & 0x80 == 0 {
            return Some(val);
        }
    }
    Some(val)
}

enum SqliteVal<'a> {
    Null,
    Int(i64),
    Bytes(&'a [u8]),
}

impl<'a> SqliteVal<'a> {
    fn as_text(&self) -> Option<String> {
        match self {
            SqliteVal::Bytes(b) => Some(String::from_utf8_lossy(b).into_owned()),
            _ => None,
        }
    }

    fn as_int(&self) -> Option<i64> {
        match self {
            SqliteVal::Int(n) => Some(*n),
            _ => None,
        }
    }
}

fn decode_record_columns<'a>(payload: &'a [u8], max_cols: usize) -> Option<Vec<SqliteVal<'a>>> {
    let mut hdr_pos = 0;
    let hdr_size = read_varint(payload, &mut hdr_pos)? as usize;
    if hdr_size < hdr_pos || hdr_size > payload.len() {
        return None;
    }

    let mut serial_types = Vec::new();
    while hdr_pos < hdr_size && serial_types.len() < max_cols {
        serial_types.push(read_varint(payload, &mut hdr_pos)?);
    }

    let mut data_pos = hdr_size;
    let mut out = Vec::with_capacity(serial_types.len());
    for st in serial_types {
        match st {
            0 => out.push(SqliteVal::Null),
            1 => {
                let b = *payload.get(data_pos)? as i8;
                data_pos += 1;
                out.push(SqliteVal::Int(b as i64));
            }
            2 => {
                let s = payload.get(data_pos..data_pos + 2)?;
                data_pos += 2;
                out.push(SqliteVal::Int(i16::from_be_bytes([s[0], s[1]]) as i64));
            }
            3 => {
                let s = payload.get(data_pos..data_pos + 3)?;
                data_pos += 3;
                let sign = if s[0] & 0x80 != 0 { 0xff } else { 0x00 };
                out.push(SqliteVal::Int(
                    i32::from_be_bytes([sign, s[0], s[1], s[2]]) as i64
                ));
            }
            4 => {
                let s = payload.get(data_pos..data_pos + 4)?;
                data_pos += 4;
                out.push(SqliteVal::Int(
                    i32::from_be_bytes([s[0], s[1], s[2], s[3]]) as i64
                ));
            }
            5 => {
                let s = payload.get(data_pos..data_pos + 6)?;
                data_pos += 6;
                let sign = if s[0] & 0x80 != 0 { 0xff } else { 0x00 };
                out.push(SqliteVal::Int(i64::from_be_bytes([
                    sign, sign, s[0], s[1], s[2], s[3], s[4], s[5],
                ])));
            }
            6 => {
                let s = payload.get(data_pos..data_pos + 8)?;
                data_pos += 8;
                out.push(SqliteVal::Int(i64::from_be_bytes([
                    s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7],
                ])));
            }
            7 => {
                data_pos += 8;
                out.push(SqliteVal::Null);
            }
            8 => out.push(SqliteVal::Int(0)),
            9 => out.push(SqliteVal::Int(1)),
            n if n >= 12 => {
                let len = ((n - 12) / 2) as usize;
                let bytes = payload.get(data_pos..data_pos + len)?;
                data_pos += len;
                out.push(SqliteVal::Bytes(bytes));
            }
            _ => return None,
        }
    }
    Some(out)
}

fn summarize_err_text(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        "empty error body".to_string()
    } else if trimmed.len() > 140 {
        format!("{}...", &trimmed[..140])
    } else {
        trimmed.to_string()
    }
}

fn cooldown_snapshot(
    mgr: &RefreshManager,
    provider: ProviderId,
    account_id: &str,
    account_label: &str,
    until: DateTime<Utc>,
) -> AccountSnapshot {
    if let Some(mut prior) = mgr.last_good_for(provider, account_id).cloned() {
        prior.freshness = FreshnessState::RateLimited {
            retry_at: Some(until),
        };
        return prior;
    }
    AccountSnapshot {
        account_id: account_id.to_string(),
        account_label: account_label.to_string(),
        plan_name: None,
        windows: Vec::new(),
        fetched_at: None,
        freshness: FreshnessState::RateLimited {
            retry_at: Some(until),
        },
    }
}

fn snapshot_single(provider: ProviderId, account: AccountSnapshot) -> ProviderSnapshot {
    ProviderSnapshot {
        provider,
        accounts: vec![account],
        active_account_idx: 0,
        refreshing: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth_discovery::write_json_atomic;

    fn encode_varint(mut v: u64) -> Vec<u8> {
        if v == 0 {
            return vec![0];
        }
        let mut chunks = Vec::new();
        chunks.push((v & 0x7f) as u8);
        v >>= 7;
        while v > 0 {
            chunks.push(((v & 0x7f) as u8) | 0x80);
            v >>= 7;
        }
        chunks.reverse();
        chunks
    }

    fn build_record(cols: &[SqliteFixtureCol<'_>]) -> Vec<u8> {
        let mut hdr = Vec::new();
        let mut body = Vec::new();
        for col in cols {
            match col {
                SqliteFixtureCol::Text(s) => {
                    let st = (s.len() as u64) * 2 + 13;
                    hdr.extend(encode_varint(st));
                    body.extend_from_slice(s.as_bytes());
                }
                SqliteFixtureCol::Int8(n) => {
                    hdr.extend(encode_varint(1));
                    body.push(*n as u8);
                }
            }
        }
        let total_hdr = hdr.len() + encode_varint((hdr.len() + 1) as u64).len();
        let mut rec = encode_varint(total_hdr as u64);
        rec.extend(hdr);
        rec.extend(body);
        rec
    }

    enum SqliteFixtureCol<'a> {
        Text(&'a str),
        Int8(i8),
    }

    fn write_leaf_page(page: &mut [u8], hdr_off: usize, rows: &[(u64, Vec<u8>)]) {
        let mut content_pos = page.len();
        let mut ptrs = Vec::with_capacity(rows.len());
        for (rowid, rec) in rows {
            let mut cell = encode_varint(rec.len() as u64);
            cell.extend(encode_varint(*rowid));
            cell.extend_from_slice(rec);
            content_pos -= cell.len();
            page[content_pos..content_pos + cell.len()].copy_from_slice(&cell);
            ptrs.push(content_pos as u16);
        }
        page[hdr_off] = 0x0D;
        let count_bytes = (rows.len() as u16).to_be_bytes();
        page[hdr_off + 3] = count_bytes[0];
        page[hdr_off + 4] = count_bytes[1];
        let start_bytes = (content_pos as u16).to_be_bytes();
        page[hdr_off + 5] = start_bytes[0];
        page[hdr_off + 6] = start_bytes[1];
        for (i, ptr) in ptrs.iter().enumerate() {
            let b = ptr.to_be_bytes();
            page[hdr_off + 8 + i * 2] = b[0];
            page[hdr_off + 8 + i * 2 + 1] = b[1];
        }
    }

    fn build_synthetic_vscdb(rows: &[(&str, &str)]) -> Vec<u8> {
        let page_size = 4096usize;
        let mut db = vec![0u8; page_size * 2];
        db[0..16].copy_from_slice(SQLITE_MAGIC);
        let ps = (page_size as u16).to_be_bytes();
        db[16] = ps[0];
        db[17] = ps[1];
        db[21] = 64;
        db[22] = 32;
        db[23] = 32;

        let schema_rec = build_record(&[
            SqliteFixtureCol::Text("table"),
            SqliteFixtureCol::Text("ItemTable"),
            SqliteFixtureCol::Text("ItemTable"),
            SqliteFixtureCol::Int8(2),
            SqliteFixtureCol::Text("CREATE TABLE ItemTable (key TEXT, value BLOB)"),
        ]);
        write_leaf_page(&mut db[0..page_size], 100, &[(1, schema_rec)]);

        let item_rows: Vec<(u64, Vec<u8>)> = rows
            .iter()
            .enumerate()
            .map(|(idx, (k, v))| {
                (
                    (idx + 1) as u64,
                    build_record(&[SqliteFixtureCol::Text(k), SqliteFixtureCol::Text(v)]),
                )
            })
            .collect();
        write_leaf_page(&mut db[page_size..page_size * 2], 0, &item_rows);
        db
    }

    #[test]
    fn reads_cursor_auth_items_from_synthetic_vscdb_and_detects_sealed() {
        let db_sealed = build_synthetic_vscdb(&[
            (KEY_ACCESS_TOKEN, "cursor-safe-storage:v1:encrypted_blob_here"),
            (KEY_CACHED_EMAIL, "dev@example.com"),
        ]);
        let parsed = parse_sqlite_item_table(&db_sealed, None).unwrap();
        assert_eq!(
            parsed.get(KEY_ACCESS_TOKEN).map(String::as_str),
            Some("cursor-safe-storage:v1:encrypted_blob_here")
        );

        let vscdb_path = std::env::temp_dir().join("brim_cursor_sealed_test.vscdb");
        fs::write(&vscdb_path, &db_sealed).unwrap();

        let auth = discover_auth_from_sources(None, None, &[], &[vscdb_path.clone()]);
        assert!(matches!(auth, CursorAuth::Sealed));

        let _ = fs::remove_file(&vscdb_path);
    }

    #[test]
    fn unsealed_cli_auth_overrides_sealed_vscdb() {
        let db_sealed = build_synthetic_vscdb(&[
            (KEY_ACCESS_TOKEN, "cursor-safe-storage:v1:sealed_blob"),
        ]);
        let vscdb_path = std::env::temp_dir().join("brim_cursor_override_test.vscdb");
        let cli_path = std::env::temp_dir().join("brim_cursor_cli_config_test.json");
        fs::write(&vscdb_path, &db_sealed).unwrap();
        write_json_atomic(
            &cli_path,
            &json!({
                "authInfo": {
                    "accessToken": "test-cli-unsealed-jwt",
                    "refreshToken": "test-cli-refresh",
                    "email": "cli@example.com"
                }
            }),
        )
        .unwrap();

        let auth = discover_auth_from_sources(None, None, &[cli_path.clone()], &[vscdb_path.clone()]);
        match auth {
            CursorAuth::Ready(c) => {
                assert_eq!(c.access_token, "test-cli-unsealed-jwt");
                assert_eq!(c.email.as_deref(), Some("cli@example.com"));
            }
            other => panic!("expected Ready, got {other:?}"),
        }

        let _ = fs::remove_file(&vscdb_path);
        let _ = fs::remove_file(&cli_path);
    }

    #[test]
    fn parses_connect_rpc_current_period_usage_and_plan_info() {
        let now = Utc::now();
        let usage = json!({
            "billingCycleEnd": "1767225600000",
            "planUsage": {
                "totalPercentUsed": 58.4,
                "autoPercentUsed": 30.0,
                "apiPercentUsed": 28.4,
                "totalSpend": 1168,
                "limit": 2000
            },
            "spendLimitUsage": {
                "individualLimit": 5000,
                "individualRemaining": 3750,
                "limitType": "user"
            }
        });
        let plan = json!({
            "planInfo": {
                "planName": "Pro",
                "includedAmountCents": 2000
            }
        });

        let snap = build_account_snapshot("dev@example.com", "dev@example.com", None, &usage, Some(&plan), now);
        assert_eq!(snap.plan_name.as_deref(), Some("Pro"));
        assert_eq!(snap.windows.len(), 2);
        assert_eq!(snap.windows[0].kind, QuotaKind::Weekly7d);
        assert_eq!(snap.windows[0].label, "Total");
        assert!((snap.windows[0].used_percent - 58.4).abs() < 0.01);
        assert_eq!(snap.windows[0].extra_detail.as_deref(), Some("Auto 30% · API 28%"));

        assert_eq!(snap.windows[1].kind, QuotaKind::ExtraUsage);
        assert!((snap.windows[1].used_percent - 25.0).abs() < 0.01);
        assert_eq!(snap.windows[1].extra_detail.as_deref(), Some("$12.50 / $50.00"));
    }

    #[test]
    fn detects_sealed_keychain_and_sealed_cli_config_safely() {
        let auth_kc = discover_auth_from_sources(
            Some("cursor-safe-storage:v1:abc123"),
            None,
            &[],
            &[],
        );
        assert!(matches!(auth_kc, CursorAuth::Sealed));

        let cli_json = json!({ "accessToken": "cursor-safe-storage:v1:xyz" });
        assert!(matches!(parse_cli_auth_json(&cli_json), CursorAuth::Sealed));
    }
}
