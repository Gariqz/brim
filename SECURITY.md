# Security Policy

## Supported Versions

Security fixes are applied to the `main` branch and the active `0.3.x` release line:

| Version | Supported |
| ------- | --------- |
| `0.3.x` | Yes       |
| `< 0.3` | No        |

## Security & Privacy Model

Brim is built to be **read-only, local-first, and zero-telemetry**:

1. **Zero Telemetry or External Relay:**
   Brim never sends usage telemetry, crash analytics, or local credentials to any Brim-operated server. Every quota request goes directly from your machine to the respective provider's official API (or to `127.0.0.1` for local proxies such as 9Router).
2. **Read-Only Credential Discovery:**
   Local credential discovery inspects existing CLI/IDE credential files (`~/.claude/.credentials.json`, `~/.codex/auth.json`, Cursor `state.vscdb`, `~/.gemini/oauth_creds.json`, etc.) without mutating third-party databases or requesting elevated privileges. (When Claude Code rotates an OAuth refresh token in a writable file, only that rotated credential entry is updated atomically.)
3. **Encrypted Account Storage:**
   - **Windows:** Signed-in Antigravity OAuth refresh tokens are sealed per-user with Windows DPAPI (`CryptProtectData` / `CRYPTPROTECT_UI_FORBIDDEN`) in `%LOCALAPPDATA%\Brim\accounts.dpapi`.
   - **macOS:** Stored in the user's Login Keychain under service `dev.gariqz.brim.accounts` (account `antigravity`).
   - **Fallback:** Non-Keychain Unix environments enforce `0600` file permissions via atomic temp-file replacement.
4. **Revocation Hygiene:**
   When a provider returns HTTP `401` / `403` or rejects a refresh token, `RefreshManager::record_auth_failure` immediately clears the cached `last_good` snapshot and cooldown state so revoked credentials never present stale data as current.
5. **Loopback PKCE OAuth:**
   Interactive Antigravity sign-in uses RFC 8252 loopback OAuth 2.0 on `127.0.0.1:0` (ephemeral port) with a cryptographic random `state` token and SHA-256 PKCE `S256` challenge.
6. **Non-Activating Window Surface:**
   Both the Windows layered popup (`WS_EX_NOACTIVATE`, `MA_NOACTIVATE`) and macOS `NSPanel` (`.nonactivatingPanel`) display quota metrics without stealing keyboard focus or reading keystrokes from other windows.

## Reporting a Vulnerability

Please **do not** open a public GitHub issue for security vulnerabilities, credential-handling bugs, or unsafe deserialization findings.

Instead, report vulnerabilities privately through GitHub Security Advisories:

- **Preferred channel:** [Open a private Security Advisory on GitHub](https://github.com/Gariqz/brim/security/advisories/new)

When submitting a report, please include:

- Affected component (`brim-core`, `brim-cli`, `brim-win`, `BrimMac`, or install/packaging scripts)
- OS and version (`Windows 10/11 x64` or `macOS 13+ arm64/x86_64`)
- Clear reproduction steps or a minimal proof-of-concept
- Potential impact (e.g., credential leakage, token exposure in logs, privilege/injection vector)

### Disclosure Timeline

- **Acknowledgement:** Within 72 hours of report receipt.
- **Triage & Fix Plan:** Within 7 days for confirmed issues.
- **Coordinated Disclosure:** Advisory and patched release published once the fix is verified across CI targets.
