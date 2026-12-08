use brim_core::config::{AppConfig, NotchPlacement, ThemeMode};
use brim_core::model::{
    format_duration_compact, format_relative_age, format_reset_line, FreshnessState, NumberMode,
    ProviderId, ProviderSnapshot, QuotaKind,
};
use brim_core::providers::registry::{detect_all_providers, refresh_all_enabled};
use brim_core::providers::RefreshManager;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::env;
use std::process::ExitCode;

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, PartialEq, Eq)]
enum Command {
    Snapshot {
        json: bool,
    },
    Providers {
        json: bool,
    },
    ConfigGet {
        key: Option<String>,
        json: bool,
    },
    ConfigSet {
        key: String,
        value: String,
    },
    ConfigToggleProvider {
        slug: String,
        field: ProviderToggleField,
        explicit_value: Option<bool>,
    },
    Doctor {
        json: bool,
    },
    Version {
        json: bool,
    },
    Help,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ProviderToggleField {
    Enabled,
    Notch,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SnapshotResponse {
    generated_at: DateTime<Utc>,
    config: AppConfig,
    snapshots: Vec<ProviderSnapshot>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct ProviderDescriptor {
    id: ProviderId,
    slug: String,
    display_name: String,
    short_code: String,
    subtitle_hint: String,
    enabled: bool,
    show_in_notch: bool,
    pinned_windows: Vec<QuotaKind>,
    auth_detected: bool,
    supported_windows: Vec<QuotaKind>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct DoctorProviderStatus {
    id: ProviderId,
    slug: String,
    display_name: String,
    enabled: bool,
    show_in_notch: bool,
    auth_detected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct DoctorReport {
    version: String,
    os: String,
    arch: String,
    app_data_dir: Option<String>,
    config_path: Option<String>,
    config_exists: bool,
    refresh_minutes: u32,
    detected_count: usize,
    enabled_count: usize,
    providers: Vec<DoctorProviderStatus>,
}

#[derive(Debug, Clone, Serialize)]
struct VersionOutput {
    name: &'static str,
    version: &'static str,
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run_with_args(&args) {
        Ok(output) => {
            if !output.is_empty() {
                println!("{output}");
            }
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run_with_args(args: &[String]) -> Result<String, String> {
    let cmd = parse_args(args)?;
    execute_command(cmd)
}

fn parse_args(args: &[String]) -> Result<Command, String> {
    if args.is_empty() {
        return Ok(Command::Help);
    }

    let head = args[0].as_str();
    let tail = &args[1..];

    match head {
        "-h" | "--help" | "help" => Ok(Command::Help),
        "-V" | "--version" | "version" => {
            let json = parse_optional_json_flag(tail, "version")?;
            Ok(Command::Version { json })
        }
        "snapshot" => {
            let json = parse_optional_json_flag(tail, "snapshot")?;
            Ok(Command::Snapshot { json })
        }
        "providers" => {
            let json = parse_optional_json_flag(tail, "providers")?;
            Ok(Command::Providers { json })
        }
        "doctor" => {
            let json = parse_optional_json_flag(tail, "doctor")?;
            Ok(Command::Doctor { json })
        }
        "config" => parse_config_args(tail),
        other => Err(format!(
            "unknown command '{other}'. Run 'brim-cli --help' for usage."
        )),
    }
}

fn parse_optional_json_flag(args: &[String], cmd_name: &str) -> Result<bool, String> {
    let mut json = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json = true,
            "-h" | "--help" => return Err(usage_text()),
            other => {
                return Err(format!(
                    "unexpected argument '{other}' for '{cmd_name}'. Run 'brim-cli --help' for usage."
                ))
            }
        }
    }
    Ok(json)
}

fn parse_config_args(args: &[String]) -> Result<Command, String> {
    let Some(sub) = args.first().map(String::as_str) else {
        return Err("missing config subcommand (expected 'get', 'set', or 'toggle-provider')".into());
    };
    let rest = &args[1..];

    match sub {
        "get" => {
            let mut json = true;
            let mut key: Option<String> = None;
            for arg in rest {
                if arg == "--json" {
                    json = true;
                } else if arg.starts_with('-') {
                    return Err(format!("unknown flag '{arg}' for 'config get'"));
                } else if key.is_none() {
                    key = Some(arg.clone());
                } else {
                    return Err(format!("unexpected argument '{arg}' for 'config get'"));
                }
            }
            Ok(Command::ConfigGet { key, json })
        }
        "set" => {
            if rest.len() != 2 {
                return Err("usage: brim-cli config set <key> <value>".into());
            }
            Ok(Command::ConfigSet {
                key: rest[0].clone(),
                value: rest[1].clone(),
            })
        }
        "toggle-provider" => {
            if rest.len() < 2 || rest.len() > 3 {
                return Err(
                    "usage: brim-cli config toggle-provider <slug> <enabled|notch> [true|false]"
                        .into(),
                );
            }
            let field = match rest[1].trim().to_ascii_lowercase().as_str() {
                "enabled" | "track" => ProviderToggleField::Enabled,
                "notch" | "show_in_notch" => ProviderToggleField::Notch,
                other => {
                    return Err(format!(
                        "invalid provider toggle field '{other}' (expected 'enabled' or 'notch')"
                    ))
                }
            };
            let explicit_value = match rest.get(2) {
                Some(raw) => Some(parse_bool(raw)?),
                None => None,
            };
            Ok(Command::ConfigToggleProvider {
                slug: rest[0].clone(),
                field,
                explicit_value,
            })
        }
        other => Err(format!(
            "unknown config subcommand '{other}' (expected 'get', 'set', or 'toggle-provider')"
        )),
    }
}

fn execute_command(cmd: Command) -> Result<String, String> {
    match cmd {
        Command::Help => Ok(usage_text()),
        Command::Version { json } => {
            if json {
                serde_json::to_string_pretty(&VersionOutput {
                    name: "brim-cli",
                    version: VERSION,
                })
                .map_err(|e| format!("serialize version: {e}"))
            } else {
                Ok(format!("brim-cli {VERSION}"))
            }
        }
        Command::Snapshot { json } => {
            let mut cfg = AppConfig::load_default();
            cfg.normalize();
            let mut mgr = RefreshManager::default();
            let now = Utc::now();
            let snapshots = refresh_all_enabled(&cfg, &mut mgr, now);
            let resp = SnapshotResponse {
                generated_at: now,
                config: cfg,
                snapshots,
            };
            if json {
                serde_json::to_string_pretty(&resp)
                    .map_err(|e| format!("serialize snapshot: {e}"))
            } else {
                Ok(format_snapshot_summary(&resp))
            }
        }
        Command::Providers { json } => {
            let mut cfg = AppConfig::load_default();
            cfg.normalize();
            let list = build_provider_list(&cfg);
            if json {
                serde_json::to_string_pretty(&list)
                    .map_err(|e| format!("serialize providers: {e}"))
            } else {
                Ok(format_providers_summary(&list))
            }
        }
        Command::ConfigGet { key, json } => {
            let mut cfg = AppConfig::load_default();
            cfg.normalize();
            if let Some(k) = key {
                get_config_key(&cfg, &k)
            } else if json {
                serde_json::to_string_pretty(&cfg).map_err(|e| format!("serialize config: {e}"))
            } else {
                serde_json::to_string_pretty(&cfg).map_err(|e| format!("serialize config: {e}"))
            }
        }
        Command::ConfigSet { key, value } => {
            let mut cfg = AppConfig::load_default();
            cfg.normalize();
            apply_config_set(&mut cfg, &key, &value)?;
            cfg.normalize();
            cfg.save_default()?;
            serde_json::to_string_pretty(&cfg).map_err(|e| format!("serialize config: {e}"))
        }
        Command::ConfigToggleProvider {
            slug,
            field,
            explicit_value,
        } => {
            let mut cfg = AppConfig::load_default();
            cfg.normalize();
            apply_toggle_provider(&mut cfg, &slug, field, explicit_value)?;
            cfg.normalize();
            cfg.save_default()?;
            serde_json::to_string_pretty(&cfg).map_err(|e| format!("serialize config: {e}"))
        }
        Command::Doctor { json } => {
            let mut cfg = AppConfig::load_default();
            cfg.normalize();
            let report = build_doctor_report(&cfg);
            if json {
                serde_json::to_string_pretty(&report)
                    .map_err(|e| format!("serialize doctor report: {e}"))
            } else {
                Ok(format_doctor_summary(&report))
            }
        }
    }
}

fn build_provider_list(cfg: &AppConfig) -> Vec<ProviderDescriptor> {
    let detected = detect_all_providers(cfg);
    ProviderId::ALL
        .into_iter()
        .map(|id| {
            let pref = cfg.provider_pref(id);
            let auth_detected = detected
                .iter()
                .find(|(pid, _)| *pid == id)
                .map(|(_, ok)| *ok)
                .unwrap_or(false);
            ProviderDescriptor {
                id,
                slug: id.slug().to_string(),
                display_name: id.display_name().to_string(),
                short_code: id.short_code().to_string(),
                subtitle_hint: id.subtitle_hint().to_string(),
                enabled: pref.enabled,
                show_in_notch: pref.show_in_notch,
                pinned_windows: pref.pinned_windows.clone(),
                auth_detected,
                supported_windows: id.supported_windows().to_vec(),
            }
        })
        .collect()
}

fn build_doctor_report(cfg: &AppConfig) -> DoctorReport {
    let data_dir = AppConfig::app_data_dir();
    let config_path = data_dir.as_ref().map(|d| d.join("config.json"));
    let config_exists = config_path.as_ref().map(|p| p.exists()).unwrap_or(false);
    let detected = detect_all_providers(cfg);

    let providers: Vec<DoctorProviderStatus> = ProviderId::ALL
        .into_iter()
        .map(|id| {
            let pref = cfg.provider_pref(id);
            let auth_detected = detected
                .iter()
                .find(|(pid, _)| *pid == id)
                .map(|(_, ok)| *ok)
                .unwrap_or(false);
            DoctorProviderStatus {
                id,
                slug: id.slug().to_string(),
                display_name: id.display_name().to_string(),
                enabled: pref.enabled,
                show_in_notch: pref.show_in_notch,
                auth_detected,
            }
        })
        .collect();

    let detected_count = providers.iter().filter(|p| p.auth_detected).count();
    let enabled_count = providers.iter().filter(|p| p.enabled).count();

    DoctorReport {
        version: VERSION.to_string(),
        os: env::consts::OS.to_string(),
        arch: env::consts::ARCH.to_string(),
        app_data_dir: data_dir.map(|p| p.display().to_string()),
        config_path: config_path.map(|p| p.display().to_string()),
        config_exists,
        refresh_minutes: cfg.refresh_minutes,
        detected_count,
        enabled_count,
        providers,
    }
}

fn parse_provider_identifier(raw: &str) -> Option<ProviderId> {
    let norm = raw.trim().to_ascii_lowercase().replace('-', "_");
    if let Some(id) = ProviderId::from_slug(&norm) {
        return Some(id);
    }
    match norm.as_str() {
        "git_hub_copilot" => Some(ProviderId::GitHubCopilot),
        "open_router" => Some(ProviderId::OpenRouter),
        "9router" => Some(ProviderId::NineRouter),
        _ => None,
    }
}

fn apply_toggle_provider(
    cfg: &mut AppConfig,
    slug: &str,
    field: ProviderToggleField,
    explicit_value: Option<bool>,
) -> Result<(), String> {
    let id = parse_provider_identifier(slug)
        .ok_or_else(|| format!("unknown provider slug '{slug}'"))?;
    let pref = cfg.provider_pref_mut(id);
    match field {
        ProviderToggleField::Enabled => {
            pref.enabled = explicit_value.unwrap_or(!pref.enabled);
        }
        ProviderToggleField::Notch => {
            pref.show_in_notch = explicit_value.unwrap_or(!pref.show_in_notch);
        }
    }
    Ok(())
}

fn apply_config_set(cfg: &mut AppConfig, key: &str, value: &str) -> Result<(), String> {
    let norm_key = key.trim().to_ascii_lowercase().replace('-', "_");
    let val = value.trim();
    match norm_key.as_str() {
        "theme" => {
            cfg.theme = match val.to_ascii_lowercase().as_str() {
                "dark" => ThemeMode::Dark,
                "light" => ThemeMode::Light,
                "system" => ThemeMode::System,
                other => {
                    return Err(format!(
                        "invalid theme '{other}' (expected 'dark', 'light', or 'system')"
                    ))
                }
            };
        }
        "number_mode" => {
            cfg.number_mode = match val.to_ascii_lowercase().as_str() {
                "left" => NumberMode::Left,
                "used" => NumberMode::Used,
                other => {
                    return Err(format!(
                        "invalid number_mode '{other}' (expected 'left' or 'used')"
                    ))
                }
            };
        }
        "placement" => {
            cfg.placement = match val.to_ascii_lowercase().replace('-', "_").as_str() {
                "notch_top_center" | "notch" => NotchPlacement::NotchTopCenter,
                "below_bar_center" | "below_bar" => NotchPlacement::BelowBarCenter,
                "top_right" => NotchPlacement::TopRight,
                "top_left" => NotchPlacement::TopLeft,
                other => {
                    return Err(format!(
                        "invalid placement '{other}' (expected 'notch_top_center', 'below_bar_center', 'top_right', or 'top_left')"
                    ))
                }
            };
        }
        "offset_x" => {
            cfg.offset_x = val
                .parse::<i32>()
                .map_err(|_| format!("invalid integer for offset_x: '{val}'"))?;
        }
        "offset_y" => {
            cfg.offset_y = val
                .parse::<i32>()
                .map_err(|_| format!("invalid integer for offset_y: '{val}'"))?;
        }
        "refresh_minutes" => {
            let mins = val
                .parse::<u32>()
                .map_err(|_| format!("invalid integer for refresh_minutes: '{val}'"))?;
            if !matches!(mins, 1 | 5 | 15 | 30 | 60) {
                return Err(format!(
                    "invalid refresh_minutes '{mins}' (expected 1, 5, 15, 30, or 60)"
                ));
            }
            cfg.refresh_minutes = mins;
        }
        "hover_to_expand" => {
            cfg.hover_to_expand = parse_bool(val)?;
        }
        "hide_in_fullscreen" => {
            cfg.hide_in_fullscreen = parse_bool(val)?;
        }
        "launch_at_login" => {
            cfg.launch_at_login = parse_bool(val)?;
        }
        "nine_router_url" => {
            if !(val.starts_with("http://") || val.starts_with("https://")) {
                return Err(format!(
                    "invalid nine_router_url '{val}' (must start with http:// or https://)"
                ));
            }
            cfg.nine_router_url = val.to_string();
        }
        other => {
            return Err(format!(
                "unknown config key '{other}' (supported: theme, number_mode, placement, refresh_minutes, hover_to_expand, hide_in_fullscreen, launch_at_login, nine_router_url, offset_x, offset_y)"
            ))
        }
    }
    Ok(())
}

fn get_config_key(cfg: &AppConfig, key: &str) -> Result<String, String> {
    let norm_key = key.trim().to_ascii_lowercase().replace('-', "_");
    match norm_key.as_str() {
        "theme" => serde_json::to_string(&cfg.theme).map_err(|e| e.to_string()),
        "number_mode" => serde_json::to_string(&cfg.number_mode).map_err(|e| e.to_string()),
        "placement" => serde_json::to_string(&cfg.placement).map_err(|e| e.to_string()),
        "offset_x" => Ok(cfg.offset_x.to_string()),
        "offset_y" => Ok(cfg.offset_y.to_string()),
        "refresh_minutes" => Ok(cfg.refresh_minutes.to_string()),
        "hover_to_expand" => Ok(cfg.hover_to_expand.to_string()),
        "hide_in_fullscreen" => Ok(cfg.hide_in_fullscreen.to_string()),
        "launch_at_login" => Ok(cfg.launch_at_login.to_string()),
        "nine_router_url" => Ok(cfg.nine_router_url.clone()),
        other => Err(format!("unknown config key '{other}'")),
    }
}

fn parse_bool(raw: &str) -> Result<bool, String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Ok(true),
        "false" | "0" | "no" | "off" => Ok(false),
        other => Err(format!(
            "invalid boolean '{other}' (expected true/false)"
        )),
    }
}

fn format_snapshot_summary(resp: &SnapshotResponse) -> String {
    let mut lines = Vec::new();
    let mode_label = match resp.config.number_mode {
        NumberMode::Left => "left",
        NumberMode::Used => "used",
    };
    lines.push(format!(
        "Brim snapshot ({}, mode: {mode_label}, {} active providers)",
        resp.generated_at.format("%Y-%m-%d %H:%M:%S UTC"),
        resp.snapshots.len()
    ));

    if resp.snapshots.is_empty() {
        lines.push("  No providers enabled. Enable one via: brim-cli config toggle-provider <slug> enabled".into());
        return lines.join("\n");
    }

    for snap in &resp.snapshots {
        let header = if let Some(acc) = snap.active_account() {
            let plan = acc
                .plan_name
                .as_deref()
                .map(|p| format!(" [{p}]"))
                .unwrap_or_default();
            let freshness = format_freshness(&acc.freshness);
            let age = format_relative_age(acc.fetched_at, resp.generated_at);
            format!(
                "- {} ({}){plan}: {freshness} ({age})",
                snap.provider.display_name(),
                snap.provider.short_code()
            )
        } else {
            format!(
                "- {} ({}): no accounts",
                snap.provider.display_name(),
                snap.provider.short_code()
            )
        };
        lines.push(header);

        if let Some(acc) = snap.active_account() {
            for win in &acc.windows {
                let pct = win.display_percent(resp.config.number_mode).round() as u32;
                let reset = format_reset_line(win.resets_at, resp.generated_at);
                let detail = win
                    .extra_detail
                    .as_deref()
                    .map(|d| format!(" · {d}"))
                    .unwrap_or_default();
                let pace = win
                    .pace_exhaustion(resp.generated_at)
                    .map(|d| format!(" · Pace: ~{} left", format_duration_compact(d)))
                    .unwrap_or_default();
                lines.push(format!(
                    "    {:14} {:>3}% {mode_label}{detail} ({reset}{pace})",
                    win.label, pct
                ));
            }
        }
    }

    lines.join("\n")
}

fn format_freshness(state: &FreshnessState) -> String {
    match state {
        FreshnessState::Current => "Current".to_string(),
        FreshnessState::Stale { reason } => format!("Stale ({reason})"),
        FreshnessState::RateLimited { retry_at } => match retry_at {
            Some(t) => format!("Rate limited until {}", t.format("%H:%M UTC")),
            None => "Rate limited".to_string(),
        },
        FreshnessState::AuthRequired { message } => format!("Auth required ({message})"),
        FreshnessState::Unavailable { reason } => format!("Unavailable ({reason})"),
        FreshnessState::NotConfigured { hint } => format!("Not configured ({hint})"),
    }
}

fn format_providers_summary(list: &[ProviderDescriptor]) -> String {
    let mut lines = vec![format!("Brim providers ({}):", list.len())];
    for item in list {
        let track = if item.enabled { "track" } else { "off" };
        let notch = if item.show_in_notch { "notch" } else { "-" };
        let auth = if item.auth_detected {
            "auth:detected"
        } else {
            "auth:none"
        };
        lines.push(format!(
            "  {:<15} [{:<2}] {:<15} {:<5} {:<5} {:<13} {}",
            item.slug,
            item.short_code,
            item.display_name,
            track,
            notch,
            auth,
            item.subtitle_hint
        ));
    }
    lines.join("\n")
}

fn format_doctor_summary(report: &DoctorReport) -> String {
    let mut lines = Vec::new();
    lines.push(format!(
        "Brim Doctor v{} ({}/{})",
        report.version, report.os, report.arch
    ));
    lines.push(format!(
        "  Data dir:     {}",
        report.app_data_dir.as_deref().unwrap_or("(unavailable)")
    ));
    lines.push(format!(
        "  Config file:  {} ({})",
        report.config_path.as_deref().unwrap_or("(unavailable)"),
        if report.config_exists { "present" } else { "defaults" }
    ));
    lines.push(format!(
        "  Refresh rate: {}m",
        report.refresh_minutes
    ));
    lines.push(format!(
        "  Providers:    {}/{} enabled, {}/{} auth detected",
        report.enabled_count,
        report.providers.len(),
        report.detected_count,
        report.providers.len()
    ));
    for p in &report.providers {
        let auth = if p.auth_detected { "detected" } else { "not found" };
        let state = if p.enabled { "enabled" } else { "disabled" };
        lines.push(format!(
            "    {:<15} {:<15} {:<8} auth: {}",
            p.slug, p.display_name, state, auth
        ));
    }
    lines.join("\n")
}

fn usage_text() -> String {
    [
        "brim-cli — Cross-platform Brim AI quota bridge",
        "",
        "USAGE:",
        "  brim-cli snapshot [--json]                        Refresh enabled providers and print quota snapshot",
        "  brim-cli providers [--json]                       List all 15 providers, config flags, and auth detection",
        "  brim-cli config get [key]                         Print active AppConfig (or single key)",
        "  brim-cli config set <key> <val>                   Update config key (theme, number_mode, placement,",
        "                                                    refresh_minutes, hover_to_expand, hide_in_fullscreen,",
        "                                                    launch_at_login, nine_router_url, offset_x, offset_y)",
        "  brim-cli config toggle-provider <slug> <enabled|notch> [true|false]",
        "                                                    Toggle or set provider tracking / notch pin",
        "  brim-cli doctor [--json]                          Safe environment & credential discovery check",
        "  brim-cli version [--json]                         Print brim-cli version",
    ]
    .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use brim_core::model::{AccountSnapshot, QuotaWindow};

    fn args(parts: &[&str]) -> Vec<String> {
        parts.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn parses_all_cli_commands() {
        assert_eq!(parse_args(&args(&[])).unwrap(), Command::Help);
        assert_eq!(
            parse_args(&args(&["snapshot"])).unwrap(),
            Command::Snapshot { json: false }
        );
        assert_eq!(
            parse_args(&args(&["snapshot", "--json"])).unwrap(),
            Command::Snapshot { json: true }
        );
        assert_eq!(
            parse_args(&args(&["providers", "--json"])).unwrap(),
            Command::Providers { json: true }
        );
        assert_eq!(
            parse_args(&args(&["config", "get"])).unwrap(),
            Command::ConfigGet {
                key: None,
                json: true
            }
        );
        assert_eq!(
            parse_args(&args(&["config", "set", "theme", "light"])).unwrap(),
            Command::ConfigSet {
                key: "theme".into(),
                value: "light".into()
            }
        );
        assert_eq!(
            parse_args(&args(&["config", "toggle-provider", "claude_code", "notch"])).unwrap(),
            Command::ConfigToggleProvider {
                slug: "claude_code".into(),
                field: ProviderToggleField::Notch,
                explicit_value: None
            }
        );
        assert_eq!(
            parse_args(&args(&[
                "config",
                "toggle-provider",
                "openrouter",
                "enabled",
                "true"
            ]))
            .unwrap(),
            Command::ConfigToggleProvider {
                slug: "openrouter".into(),
                field: ProviderToggleField::Enabled,
                explicit_value: Some(true)
            }
        );
        assert_eq!(
            parse_args(&args(&["doctor", "--json"])).unwrap(),
            Command::Doctor { json: true }
        );
        assert_eq!(
            parse_args(&args(&["version"])).unwrap(),
            Command::Version { json: false }
        );
        assert!(parse_args(&args(&["unknown_cmd"])).is_err());
        assert!(parse_args(&args(&["config", "set", "theme"])).is_err());
    }

    #[test]
    fn apply_config_set_validates_and_updates_keys() {
        let mut cfg = AppConfig::default();

        apply_config_set(&mut cfg, "theme", "light").unwrap();
        assert_eq!(cfg.theme, ThemeMode::Light);

        apply_config_set(&mut cfg, "number_mode", "used").unwrap();
        assert_eq!(cfg.number_mode, NumberMode::Used);

        apply_config_set(&mut cfg, "placement", "top_right").unwrap();
        assert_eq!(cfg.placement, NotchPlacement::TopRight);

        apply_config_set(&mut cfg, "refresh_minutes", "15").unwrap();
        assert_eq!(cfg.refresh_minutes, 15);

        apply_config_set(&mut cfg, "hover_to_expand", "false").unwrap();
        assert!(!cfg.hover_to_expand);

        apply_config_set(&mut cfg, "hide_in_fullscreen", "false").unwrap();
        assert!(!cfg.hide_in_fullscreen);

        apply_config_set(&mut cfg, "launch_at_login", "true").unwrap();
        assert!(cfg.launch_at_login);

        apply_config_set(&mut cfg, "nine_router_url", "http://127.0.0.1:21000").unwrap();
        assert_eq!(cfg.nine_router_url, "http://127.0.0.1:21000");

        assert!(apply_config_set(&mut cfg, "refresh_minutes", "7").is_err());
        assert!(apply_config_set(&mut cfg, "theme", "neon").is_err());
        assert!(apply_config_set(&mut cfg, "nine_router_url", "ftp://bad").is_err());
    }

    #[test]
    fn toggle_provider_flips_and_sets_explicit_flags() {
        let mut cfg = AppConfig::default();
        let initial = cfg.provider_pref(ProviderId::OpenRouter).enabled;
        apply_toggle_provider(&mut cfg, "openrouter", ProviderToggleField::Enabled, None).unwrap();
        assert_eq!(cfg.provider_pref(ProviderId::OpenRouter).enabled, !initial);

        apply_toggle_provider(
            &mut cfg,
            "git_hub_copilot",
            ProviderToggleField::Notch,
            Some(true),
        )
        .unwrap();
        assert!(cfg.provider_pref(ProviderId::GitHubCopilot).show_in_notch);

        assert!(apply_toggle_provider(&mut cfg, "nonexistent", ProviderToggleField::Enabled, None).is_err());
    }

    #[test]
    fn snapshot_response_serializes_expected_json_shape() {
        let now = Utc::now();
        let resp = SnapshotResponse {
            generated_at: now,
            config: AppConfig::default(),
            snapshots: vec![ProviderSnapshot {
                provider: ProviderId::Antigravity,
                accounts: vec![AccountSnapshot {
                    account_id: "default".into(),
                    account_label: "Personal".into(),
                    plan_name: Some("Google AI Pro".into()),
                    windows: vec![QuotaWindow::new(QuotaKind::Session5h, 24.0, None)],
                    fetched_at: Some(now),
                    freshness: FreshnessState::Current,
                }],
                active_account_idx: 0,
                refreshing: false,
            }],
        };

        let val = serde_json::to_value(&resp).unwrap();
        assert!(val.get("generated_at").and_then(|v| v.as_str()).is_some());
        assert!(val.get("config").and_then(|v| v.as_object()).is_some());
        let snaps = val.get("snapshots").and_then(|v| v.as_array()).unwrap();
        assert_eq!(snaps.len(), 1);
        assert_eq!(
            snaps[0]["accounts"][0]["freshness"]["state"].as_str(),
            Some("current")
        );
    }

    #[test]
    fn provider_list_has_all_15_entries() {
        let cfg = AppConfig::default();
        let list = build_provider_list(&cfg);
        assert_eq!(list.len(), 15);
        let ag = list.iter().find(|p| p.slug == "antigravity").unwrap();
        assert_eq!(ag.display_name, "Antigravity");
        assert_eq!(ag.short_code, "AG");
        assert!(ag.enabled);
        assert!(ag.show_in_notch);
        assert!(!ag.supported_windows.is_empty());
    }
}
