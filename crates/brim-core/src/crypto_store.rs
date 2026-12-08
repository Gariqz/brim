use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredAntigravityAccount {
    pub id: String,
    pub label: String,
    pub email_display: Option<String>,
    pub refresh_token: String,
    pub cached_access_token: Option<String>,
    pub access_expires_at: Option<DateTime<Utc>>,
    pub cached_plan: Option<String>,
    pub cached_project: Option<String>,
    pub plan_fetched_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountsStore {
    pub antigravity: Vec<StoredAntigravityAccount>,
}

impl AccountsStore {
    pub fn store_path() -> Option<PathBuf> {
        #[cfg(target_os = "windows")]
        {
            crate::config::AppConfig::app_data_dir().map(|d| d.join("accounts.dpapi"))
        }
        #[cfg(not(target_os = "windows"))]
        {
            crate::config::AppConfig::app_data_dir().map(|d| d.join("accounts.json"))
        }
    }

    pub fn load_default() -> Self {
        #[cfg(target_os = "macos")]
        {
            if let Some(store) = macos_keychain_load() {
                return store;
            }
        }
        let Some(path) = Self::store_path() else {
            return Self::default();
        };
        if path.exists() {
            return Self::load_from(&path);
        }
        if let Some(legacy_dir) = crate::config::AppConfig::legacy_app_data_dir() {
            let legacy = legacy_dir.join("accounts.dpapi");
            if legacy.exists() {
                let store = Self::load_from(&legacy);
                if !store.antigravity.is_empty() {
                    let _ = store.save_to(&path);
                }
                return store;
            }
        }
        Self::default()
    }

    pub fn save_default(&self) -> Result<(), String> {
        #[cfg(target_os = "macos")]
        {
            if macos_keychain_save(self).is_ok() {
                return Ok(());
            }
        }
        let path = Self::store_path().ok_or_else(|| "Brim data dir unavailable".to_string())?;
        self.save_to(&path)
    }

    pub fn load_from(path: &Path) -> Self {
        let Ok(raw) = fs::read(path) else {
            return Self::default();
        };
        if raw.is_empty() {
            return Self::default();
        }
        #[cfg(target_os = "windows")]
        {
            let Ok(plain) = dpapi_unprotect(&raw) else {
                return Self::default();
            };
            serde_json::from_slice(&plain).unwrap_or_default()
        }
        #[cfg(not(target_os = "windows"))]
        {
            serde_json::from_slice(&raw).unwrap_or_default()
        }
    }

    pub fn save_to(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("create store dir: {e}"))?;
        }
        if self.antigravity.is_empty() {
            let _ = fs::remove_file(path);
            return Ok(());
        }
        let plain = serde_json::to_vec(self).map_err(|e| format!("serialize accounts: {e}"))?;
        #[cfg(target_os = "windows")]
        let payload = dpapi_protect(&plain)?;
        #[cfg(not(target_os = "windows"))]
        let payload = plain;

        let tmp = path.with_extension("store.tmp");
        fs::write(&tmp, &payload).map_err(|e| format!("write temp store: {e}"))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&tmp, fs::Permissions::from_mode(0o600));
        }
        fs::rename(&tmp, path).map_err(|e| format!("replace store: {e}"))?;
        Ok(())
    }

    pub fn upsert_antigravity(&mut self, account: StoredAntigravityAccount) {
        if let Some(existing) = self.antigravity.iter_mut().find(|a| a.id == account.id) {
            *existing = account;
        } else {
            self.antigravity.push(account);
        }
    }
}

#[cfg(target_os = "macos")]
const MACOS_KEYCHAIN_SERVICE: &str = "dev.gariqz.brim.accounts";
#[cfg(target_os = "macos")]
const MACOS_KEYCHAIN_ACCOUNT: &str = "antigravity";

#[cfg(target_os = "macos")]
fn macos_keychain_load() -> Option<AccountsStore> {
    let raw = crate::auth_discovery::read_macos_keychain_secret(
        MACOS_KEYCHAIN_SERVICE,
        Some(MACOS_KEYCHAIN_ACCOUNT),
    )?;
    serde_json::from_str(&raw).ok()
}

#[cfg(target_os = "macos")]
fn macos_keychain_save(store: &AccountsStore) -> Result<(), String> {
    use std::process::Command;
    if store.antigravity.is_empty() {
        let _ = Command::new("/usr/bin/security")
            .args([
                "delete-generic-password",
                "-s",
                MACOS_KEYCHAIN_SERVICE,
                "-a",
                MACOS_KEYCHAIN_ACCOUNT,
            ])
            .output();
        return Ok(());
    }
    let json = serde_json::to_string(store).map_err(|e| format!("serialize: {e}"))?;
    let out = Command::new("/usr/bin/security")
        .args([
            "add-generic-password",
            "-U",
            "-s",
            MACOS_KEYCHAIN_SERVICE,
            "-a",
            MACOS_KEYCHAIN_ACCOUNT,
            "-w",
            &json,
        ])
        .output()
        .map_err(|e| format!("security add-generic-password: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

#[cfg(target_os = "windows")]
pub fn dpapi_protect(plain: &[u8]) -> Result<Vec<u8>, String> {
    use windows::Win32::Foundation::LocalFree;
    use windows::Win32::Security::Cryptography::{
        CryptProtectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    };

    if plain.is_empty() {
        return Ok(Vec::new());
    }
    let in_blob = CRYPT_INTEGER_BLOB {
        cbData: plain.len() as u32,
        pbData: plain.as_ptr() as *mut u8,
    };
    let mut out_blob = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptProtectData(
            &in_blob,
            None,
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out_blob,
        )
        .map_err(|e| format!("CryptProtectData: {e}"))?;

        let slice = std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize);
        let vec = slice.to_vec();
        let _ = LocalFree(Some(windows::Win32::Foundation::HLOCAL(
            out_blob.pbData as *mut _,
        )));
        Ok(vec)
    }
}

#[cfg(target_os = "windows")]
pub fn dpapi_unprotect(cipher: &[u8]) -> Result<Vec<u8>, String> {
    use windows::Win32::Foundation::LocalFree;
    use windows::Win32::Security::Cryptography::{
        CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    };

    if cipher.is_empty() {
        return Ok(Vec::new());
    }
    let in_blob = CRYPT_INTEGER_BLOB {
        cbData: cipher.len() as u32,
        pbData: cipher.as_ptr() as *mut u8,
    };
    let mut out_blob = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptUnprotectData(
            &in_blob,
            None,
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out_blob,
        )
        .map_err(|e| format!("CryptUnprotectData: {e}"))?;

        let slice = std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize);
        let vec = slice.to_vec();
        let _ = LocalFree(Some(windows::Win32::Foundation::HLOCAL(
            out_blob.pbData as *mut _,
        )));
        Ok(vec)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "windows")]
    #[test]
    fn dpapi_roundtrip_works_on_windows() {
        let secret = b"refresh_token_sample_12345";
        let enc = dpapi_protect(secret).expect("dpapi protect");
        assert_ne!(enc.as_slice(), secret);
        let dec = dpapi_unprotect(&enc).expect("dpapi unprotect");
        assert_eq!(dec.as_slice(), secret);
    }

    #[test]
    fn accounts_store_roundtrip_file() {
        let tmp = std::env::temp_dir().join("brim_accounts_roundtrip_test.store");
        let _ = fs::remove_file(&tmp);

        let mut store = AccountsStore::default();
        store.upsert_antigravity(StoredAntigravityAccount {
            id: "acc-1".to_string(),
            label: "Personal".to_string(),
            email_display: Some("dev@example.com".to_string()),
            refresh_token: "1//test-refresh".to_string(),
            cached_access_token: Some("ya29.test".to_string()),
            access_expires_at: Some(Utc::now()),
            cached_plan: Some("Google AI Pro".to_string()),
            cached_project: Some("proj-123".to_string()),
            plan_fetched_at: Some(Utc::now()),
        });

        store.save_to(&tmp).unwrap();
        let loaded = AccountsStore::load_from(&tmp);
        assert_eq!(loaded, store);

        let _ = fs::remove_file(&tmp);
    }
}
