#[cfg(not(target_os = "windows"))]
use crate::auth_discovery::home_dir;
use crate::model::{NumberMode, ProviderId, QuotaKind};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
    System,
}

impl ThemeMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Dark => "Dark",
            Self::Light => "Light",
            Self::System => "System",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum NotchPlacement {
    #[default]
    NotchTopCenter,
    BelowBarCenter,
    TopRight,
    TopLeft,
}

impl NotchPlacement {
    pub const ALL: [NotchPlacement; 4] = [
        NotchPlacement::NotchTopCenter,
        NotchPlacement::BelowBarCenter,
        NotchPlacement::TopRight,
        NotchPlacement::TopLeft,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::NotchTopCenter => "Notch",
            Self::BelowBarCenter => "Below bar",
            Self::TopRight => "Top right",
            Self::TopLeft => "Top left",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderPref {
    pub id: ProviderId,
    pub enabled: bool,
    pub show_in_notch: bool,
    pub pinned_windows: Vec<QuotaKind>,
}

impl ProviderPref {
    pub fn default_for(id: ProviderId) -> Self {
        match id {
            ProviderId::Antigravity => Self {
                id,
                enabled: true,
                show_in_notch: true,
                pinned_windows: vec![QuotaKind::Session5h, QuotaKind::Weekly7d],
            },
            ProviderId::ClaudeCode | ProviderId::Codex | ProviderId::GitHubCopilot => Self {
                id,
                enabled: true,
                show_in_notch: matches!(id, ProviderId::ClaudeCode | ProviderId::Codex),
                pinned_windows: id.supported_windows().iter().copied().take(2).collect(),
            },
            _ => Self {
                id,
                enabled: false,
                show_in_notch: false,
                pinned_windows: id.supported_windows().iter().copied().take(2).collect(),
            },
        }
    }
}

fn default_nine_router_url() -> String {
    "http://127.0.0.1:20128".to_string()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub number_mode: NumberMode,
    pub theme: ThemeMode,
    pub placement: NotchPlacement,
    pub offset_x: i32,
    pub offset_y: i32,
    pub refresh_minutes: u32,
    pub hover_to_expand: bool,
    pub hide_in_fullscreen: bool,
    pub launch_at_login: bool,
    pub nine_router_url: String,
    pub providers: Vec<ProviderPref>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            number_mode: NumberMode::Left,
            theme: ThemeMode::Dark,
            placement: NotchPlacement::NotchTopCenter,
            offset_x: 0,
            offset_y: 0,
            refresh_minutes: 5,
            hover_to_expand: true,
            hide_in_fullscreen: true,
            launch_at_login: false,
            nine_router_url: default_nine_router_url(),
            providers: ProviderId::ALL
                .iter()
                .copied()
                .map(ProviderPref::default_for)
                .collect(),
        }
    }
}

impl AppConfig {
    pub fn normalize(&mut self) {
        if !matches!(self.refresh_minutes, 1 | 5 | 15 | 30 | 60) {
            self.refresh_minutes = 5;
        }
        if self.nine_router_url.trim().is_empty() {
            self.nine_router_url = default_nine_router_url();
        }
        let mut normalized = Vec::with_capacity(ProviderId::ALL.len());
        for id in ProviderId::ALL {
            if let Some(existing) = self.providers.iter().find(|p| p.id == id) {
                normalized.push(existing.clone());
            } else {
                normalized.push(ProviderPref::default_for(id));
            }
        }
        self.providers = normalized;
    }

    pub fn provider_pref(&self, id: ProviderId) -> &ProviderPref {
        self.providers
            .iter()
            .find(|p| p.id == id)
            .expect("normalized config contains all providers")
    }

    pub fn provider_pref_mut(&mut self, id: ProviderId) -> &mut ProviderPref {
        self.providers
            .iter_mut()
            .find(|p| p.id == id)
            .expect("normalized config contains all providers")
    }

    pub fn app_data_dir() -> Option<PathBuf> {
        if let Some(override_dir) = std::env::var_os("BRIM_DATA_DIR") {
            let p = PathBuf::from(override_dir);
            if !p.as_os_str().is_empty() {
                return Some(p);
            }
        }
        #[cfg(target_os = "windows")]
        {
            std::env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("Brim"))
        }
        #[cfg(target_os = "macos")]
        {
            home_dir().map(|h| h.join("Library").join("Application Support").join("Brim"))
        }
        #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
        {
            std::env::var_os("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .or_else(|| home_dir().map(|h| h.join(".config")))
                .map(|p| p.join("brim"))
        }
    }

    pub fn legacy_app_data_dir() -> Option<PathBuf> {
        #[cfg(target_os = "windows")]
        {
            std::env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("AIUsageIsland"))
        }
        #[cfg(not(target_os = "windows"))]
        {
            None
        }
    }

    pub fn load_default() -> Self {
        let Some(dir) = Self::app_data_dir() else {
            return Self::default();
        };
        let primary = dir.join("config.json");
        if primary.exists() {
            return Self::load_from(&primary);
        }
        if let Some(legacy_dir) = Self::legacy_app_data_dir() {
            let legacy = legacy_dir.join("config.json");
            if legacy.exists() {
                let cfg = Self::load_from(&legacy);
                let _ = cfg.save_to(&primary);
                return cfg;
            }
        }
        Self::default()
    }

    pub fn load_from(path: &Path) -> Self {
        let Ok(bytes) = fs::read(path) else {
            return Self::default();
        };
        match serde_json::from_slice::<AppConfig>(&bytes) {
            Ok(mut cfg) => {
                cfg.normalize();
                cfg
            }
            Err(_) => Self::default(),
        }
    }

    pub fn save_default(&self) -> Result<(), String> {
        let dir = Self::app_data_dir().ok_or_else(|| "Brim data directory unavailable".to_string())?;
        self.save_to(&dir.join("config.json"))
    }

    pub fn save_to(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("create config dir: {e}"))?;
        }
        let json = serde_json::to_vec_pretty(self).map_err(|e| format!("serialize config: {e}"))?;
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, &json).map_err(|e| format!("write temp config: {e}"))?;
        fs::rename(&tmp, path).map_err(|e| format!("replace config: {e}"))?;
        Ok(())
    }
}

#[cfg(target_os = "windows")]
pub fn sync_launch_at_login(enabled: bool) -> Result<(), String> {
    use windows::core::{PCWSTR, PWSTR};
    use windows::Win32::System::Registry::{
        RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
        KEY_SET_VALUE, REG_SZ,
    };

    const SUBKEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
    const VALUE_NAME: &str = "Brim";
    const LEGACY_VALUE_NAME: &str = "AIUsageIsland";

    let subkey_w: Vec<u16> = SUBKEY.encode_utf16().chain(Some(0)).collect();
    let val_w: Vec<u16> = VALUE_NAME.encode_utf16().chain(Some(0)).collect();
    let legacy_w: Vec<u16> = LEGACY_VALUE_NAME.encode_utf16().chain(Some(0)).collect();

    unsafe {
        let mut hkey = HKEY::default();
        let st = RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey_w.as_ptr()),
            Some(0),
            KEY_SET_VALUE,
            &mut hkey,
        );
        if st.is_err() {
            return Err(format!("open Run key failed: {:?}", st));
        }

        let _ = RegDeleteValueW(hkey, PCWSTR(legacy_w.as_ptr()));

        let res = if enabled {
            let exe = std::env::current_exe().map_err(|e| format!("current_exe: {e}"))?;
            let cmd = format!("\"{}\"", exe.display());
            let cmd_w: Vec<u16> = cmd.encode_utf16().chain(Some(0)).collect();
            let byte_len = cmd_w.len() * 2;
            let bytes = std::slice::from_raw_parts(cmd_w.as_ptr() as *const u8, byte_len);
            let set_st = RegSetValueExW(hkey, PCWSTR(val_w.as_ptr()), Some(0), REG_SZ, Some(bytes));
            if set_st.is_err() {
                Err(format!("set Run value failed: {:?}", set_st))
            } else {
                Ok(())
            }
        } else {
            let _ = RegDeleteValueW(hkey, PCWSTR(val_w.as_ptr()));
            Ok(())
        };
        let _ = RegCloseKey(hkey);
        let _ = PWSTR::null();
        res
    }
}

#[cfg(target_os = "macos")]
pub fn sync_launch_at_login(enabled: bool) -> Result<(), String> {
    let home = home_dir().ok_or_else(|| "HOME directory unavailable".to_string())?;
    let agents_dir = home.join("Library").join("LaunchAgents");
    let plist_path = agents_dir.join("dev.gariqz.brim.plist");
    if !enabled {
        if plist_path.exists() {
            fs::remove_file(&plist_path).map_err(|e| format!("remove LaunchAgent: {e}"))?;
        }
        return Ok(());
    }
    fs::create_dir_all(&agents_dir).map_err(|e| format!("create LaunchAgents dir: {e}"))?;
    let exe = std::env::current_exe().map_err(|e| format!("current_exe: {e}"))?;
    let plist = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key>
  <string>dev.gariqz.brim</string>
  <key>ProgramArguments</key>
  <array>
    <string>{}</string>
  </array>
  <key>RunAtLoad</key>
  <true/>
</dict>
</plist>
"#,
        exe.display()
    );
    fs::write(&plist_path, plist).map_err(|e| format!("write LaunchAgent: {e}"))
}

#[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
pub fn sync_launch_at_login(_enabled: bool) -> Result<(), String> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_includes_all_15_providers() {
        let cfg = AppConfig::default();
        assert_eq!(cfg.providers.len(), 15);
        let ag = cfg.provider_pref(ProviderId::Antigravity);
        assert!(ag.enabled);
        assert!(ag.show_in_notch);
        assert_eq!(ag.pinned_windows, vec![QuotaKind::Session5h, QuotaKind::Weekly7d]);

        let or = cfg.provider_pref(ProviderId::OpenRouter);
        assert!(!or.enabled);
        assert!(!or.show_in_notch);
    }

    #[test]
    fn config_roundtrip_preserves_custom_selection() {
        let tmp = std::env::temp_dir().join("brim_cfg_roundtrip_test.json");
        let _ = fs::remove_file(&tmp);

        let mut cfg = AppConfig::default();
        cfg.number_mode = NumberMode::Used;
        cfg.placement = NotchPlacement::TopRight;
        cfg.offset_x = -12;
        cfg.refresh_minutes = 15;
        cfg.provider_pref_mut(ProviderId::Antigravity).pinned_windows =
            vec![QuotaKind::Session5h, QuotaKind::ArgonWeekly, QuotaKind::ClaudePool5h];
        cfg.provider_pref_mut(ProviderId::OpenRouter).enabled = true;

        cfg.save_to(&tmp).unwrap();
        let loaded = AppConfig::load_from(&tmp);
        assert_eq!(loaded, cfg);

        let _ = fs::remove_file(&tmp);
    }
}
