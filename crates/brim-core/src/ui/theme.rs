use crate::config::ThemeMode;
use crate::model::QuotaHealth;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorRgba {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl ColorRgba {
    pub const fn from_hex(hex: u32, alpha: f32) -> Self {
        Self {
            r: ((hex >> 16) & 0xFF) as f32 / 255.0,
            g: ((hex >> 8) & 0xFF) as f32 / 255.0,
            b: (hex & 0xFF) as f32 / 255.0,
            a: alpha,
        }
    }

    pub const fn with_alpha(self, alpha: f32) -> Self {
        Self { a: alpha, ..self }
    }

    pub const fn mul_alpha(self, factor: f32) -> Self {
        Self {
            a: self.a * factor,
            ..self
        }
    }

    pub fn lerp(a: Self, b: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        Self {
            r: a.r + (b.r - a.r) * t,
            g: a.g + (b.g - a.g) * t,
            b: a.b + (b.b - a.b) * t,
            a: a.a + (b.a - a.a) * t,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ThemePalette {
    pub is_dark: bool,
    pub collapsed_shell: ColorRgba,
    pub shell_top: ColorRgba,
    pub shell_bottom: ColorRgba,
    pub shell_rim_top: ColorRgba,
    pub shell_rim_mid: ColorRgba,
    pub shell_rim_bottom: ColorRgba,
    pub card_top: ColorRgba,
    pub card_bottom: ColorRgba,
    pub card_rim_top: ColorRgba,
    pub card_rim_mid: ColorRgba,
    pub card_rim_bottom: ColorRgba,
    pub footer_fill: ColorRgba,
    pub capsule_fill: ColorRgba,
    pub control_bg: ColorRgba,
    pub control_hover: ColorRgba,
    pub control_pressed: ColorRgba,
    pub seg_thumb: ColorRgba,
    pub hairline: ColorRgba,
    pub track_bg: ColorRgba,
    pub pace_tick: ColorRgba,
    pub text_primary: ColorRgba,
    pub text_secondary: ColorRgba,
    pub text_muted: ColorRgba,
    pub accent: ColorRgba,
    pub primary_btn_bg: ColorRgba,
    pub primary_btn_fg: ColorRgba,
    pub healthy: ColorRgba,
    pub success: ColorRgba,
    pub caution: ColorRgba,
    pub critical: ColorRgba,
    pub switch_off: ColorRgba,
    pub switch_knob: ColorRgba,
}

impl ThemePalette {
    pub const DARK: Self = Self {
        is_dark: true,
        collapsed_shell: ColorRgba::from_hex(0x0B0D12, 0.98),
        shell_top: ColorRgba::from_hex(0x262B36, 0.80),
        shell_bottom: ColorRgba::from_hex(0x141822, 0.86),
        shell_rim_top: ColorRgba::from_hex(0xFFFFFF, 0.28),
        shell_rim_mid: ColorRgba::from_hex(0xFFFFFF, 0.09),
        shell_rim_bottom: ColorRgba::from_hex(0xFFFFFF, 0.16),
        card_top: ColorRgba::from_hex(0xFFFFFF, 0.085),
        card_bottom: ColorRgba::from_hex(0xFFFFFF, 0.042),
        card_rim_top: ColorRgba::from_hex(0xFFFFFF, 0.21),
        card_rim_mid: ColorRgba::from_hex(0xFFFFFF, 0.06),
        card_rim_bottom: ColorRgba::from_hex(0xFFFFFF, 0.11),
        footer_fill: ColorRgba::from_hex(0xFFFFFF, 0.075),
        capsule_fill: ColorRgba::from_hex(0xFFFFFF, 0.095),
        control_bg: ColorRgba::from_hex(0xFFFFFF, 0.09),
        control_hover: ColorRgba::from_hex(0xFFFFFF, 0.15),
        control_pressed: ColorRgba::from_hex(0xFFFFFF, 0.21),
        seg_thumb: ColorRgba::from_hex(0xFFFFFF, 0.20),
        hairline: ColorRgba::from_hex(0xFFFFFF, 0.10),
        track_bg: ColorRgba::from_hex(0xFFFFFF, 0.12),
        pace_tick: ColorRgba::from_hex(0xFFFFFF, 0.68),
        text_primary: ColorRgba::from_hex(0xF5F5F7, 1.0),
        text_secondary: ColorRgba::from_hex(0xA6ACB8, 1.0),
        text_muted: ColorRgba::from_hex(0x7D8494, 1.0),
        accent: ColorRgba::from_hex(0x0A84FF, 1.0),
        primary_btn_bg: ColorRgba::from_hex(0x0A84FF, 1.0),
        primary_btn_fg: ColorRgba::from_hex(0xFFFFFF, 1.0),
        healthy: ColorRgba::from_hex(0x2AC4D6, 1.0),
        success: ColorRgba::from_hex(0x30D158, 1.0),
        caution: ColorRgba::from_hex(0xFF9F0A, 1.0),
        critical: ColorRgba::from_hex(0xFF453A, 1.0),
        switch_off: ColorRgba::from_hex(0xFFFFFF, 0.18),
        switch_knob: ColorRgba::from_hex(0xFFFFFF, 1.0),
    };

    pub const LIGHT: Self = Self {
        is_dark: false,
        collapsed_shell: ColorRgba::from_hex(0xF4F6FA, 0.95),
        shell_top: ColorRgba::from_hex(0xFCFDFF, 0.82),
        shell_bottom: ColorRgba::from_hex(0xEEF1F7, 0.87),
        shell_rim_top: ColorRgba::from_hex(0xFFFFFF, 0.92),
        shell_rim_mid: ColorRgba::from_hex(0x000000, 0.10),
        shell_rim_bottom: ColorRgba::from_hex(0x000000, 0.13),
        card_top: ColorRgba::from_hex(0xFFFFFF, 0.78),
        card_bottom: ColorRgba::from_hex(0xFFFFFF, 0.64),
        card_rim_top: ColorRgba::from_hex(0xFFFFFF, 0.95),
        card_rim_mid: ColorRgba::from_hex(0x000000, 0.08),
        card_rim_bottom: ColorRgba::from_hex(0x000000, 0.10),
        footer_fill: ColorRgba::from_hex(0xFFFFFF, 0.72),
        capsule_fill: ColorRgba::from_hex(0xFFFFFF, 0.86),
        control_bg: ColorRgba::from_hex(0x000000, 0.06),
        control_hover: ColorRgba::from_hex(0x000000, 0.10),
        control_pressed: ColorRgba::from_hex(0x000000, 0.14),
        seg_thumb: ColorRgba::from_hex(0xFFFFFF, 0.96),
        hairline: ColorRgba::from_hex(0x000000, 0.09),
        track_bg: ColorRgba::from_hex(0x000000, 0.09),
        pace_tick: ColorRgba::from_hex(0x1D1D1F, 0.55),
        text_primary: ColorRgba::from_hex(0x1D1D1F, 1.0),
        text_secondary: ColorRgba::from_hex(0x565C68, 1.0),
        text_muted: ColorRgba::from_hex(0x787E8C, 1.0),
        accent: ColorRgba::from_hex(0x007AFF, 1.0),
        primary_btn_bg: ColorRgba::from_hex(0x007AFF, 1.0),
        primary_btn_fg: ColorRgba::from_hex(0xFFFFFF, 1.0),
        healthy: ColorRgba::from_hex(0x00A8BA, 1.0),
        success: ColorRgba::from_hex(0x28B44A, 1.0),
        caution: ColorRgba::from_hex(0xE67E00, 1.0),
        critical: ColorRgba::from_hex(0xE03126, 1.0),
        switch_off: ColorRgba::from_hex(0x000000, 0.16),
        switch_knob: ColorRgba::from_hex(0xFFFFFF, 1.0),
    };

    pub fn resolve(mode: ThemeMode, system_dark: bool) -> &'static Self {
        match mode {
            ThemeMode::Dark => &Self::DARK,
            ThemeMode::Light => &Self::LIGHT,
            ThemeMode::System => {
                if system_dark {
                    &Self::DARK
                } else {
                    &Self::LIGHT
                }
            }
        }
    }

    pub fn health_color(&self, h: QuotaHealth) -> ColorRgba {
        match h {
            QuotaHealth::Healthy => self.healthy,
            QuotaHealth::Caution => self.caution,
            QuotaHealth::Critical => self.critical,
        }
    }

    /// Numeric figure tint: primary neutral until >= 60% used (warning) or >= 85% used (critical).
    pub fn value_text_color(&self, used_percent: f64) -> ColorRgba {
        if used_percent >= 85.0 {
            self.critical
        } else if used_percent >= 60.0 {
            self.caution
        } else {
            self.text_primary
        }
    }

    /// Progress capsule fill color: Teal until >= 60% used, then Orange / Red.
    pub fn progress_color(&self, used_percent: f64) -> ColorRgba {
        if used_percent >= 85.0 {
            self.critical
        } else if used_percent >= 60.0 {
            self.caution
        } else {
            self.healthy
        }
    }
}

pub fn system_is_dark() -> bool {
    #[cfg(target_os = "windows")]
    {
        use windows::core::PCWSTR;
        use windows::Win32::System::Registry::{
            RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ,
            REG_DWORD,
        };

        const SUBKEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize";
        const VALUE: &str = "AppsUseLightTheme";
        let sub_w: Vec<u16> = SUBKEY.encode_utf16().chain(Some(0)).collect();
        let val_w: Vec<u16> = VALUE.encode_utf16().chain(Some(0)).collect();

        unsafe {
            let mut hkey = HKEY::default();
            if RegOpenKeyExW(
                HKEY_CURRENT_USER,
                PCWSTR(sub_w.as_ptr()),
                Some(0),
                KEY_READ,
                &mut hkey,
            )
            .is_err()
            {
                return true;
            }
            let mut data: u32 = 0;
            let mut size = std::mem::size_of::<u32>() as u32;
            let mut reg_type = REG_DWORD;
            let ok = RegQueryValueExW(
                hkey,
                PCWSTR(val_w.as_ptr()),
                None,
                Some(&mut reg_type),
                Some(&mut data as *mut u32 as *mut u8),
                Some(&mut size),
            )
            .is_ok();
            let _ = RegCloseKey(hkey);
            if ok {
                data == 0
            } else {
                true
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        match std::process::Command::new("/usr/bin/defaults")
            .args(["read", "-g", "AppleInterfaceStyle"])
            .output()
        {
            Ok(out) => {
                out.status.success()
                    && String::from_utf8_lossy(&out.stdout)
                        .trim()
                        .eq_ignore_ascii_case("Dark")
            }
            Err(_) => true,
        }
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        true
    }
}

#[cfg(target_os = "windows")]
pub use system_is_dark as is_windows_dark_theme;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_rgba_helpers_work() {
        let c = ColorRgba::from_hex(0x2AC4D6, 0.8);
        assert!((c.a - 0.8).abs() < 1e-5);
        assert!((c.mul_alpha(0.5).a - 0.4).abs() < 1e-5);
        assert!((c.with_alpha(0.25).a - 0.25).abs() < 1e-5);
        let mid = ColorRgba::lerp(
            ColorRgba::from_hex(0x000000, 0.0),
            ColorRgba::from_hex(0xFFFFFF, 1.0),
            0.5,
        );
        assert!((mid.r - 0.5).abs() < 1e-3);
        assert!((mid.a - 0.5).abs() < 1e-3);
    }

    #[test]
    fn palette_resolves_system_dark_and_light() {
        assert!(ThemePalette::resolve(ThemeMode::Dark, false).is_dark);
        assert!(!ThemePalette::resolve(ThemeMode::Light, true).is_dark);
        assert!(ThemePalette::resolve(ThemeMode::System, true).is_dark);
        assert!(!ThemePalette::resolve(ThemeMode::System, false).is_dark);
        let _ = system_is_dark();
    }
}
