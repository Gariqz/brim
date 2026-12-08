# Brim Provider Contracts (15 Providers)

All 15 providers implement the `UsageProvider` trait in `crates/brim-core/src/providers/` and normalize into `ProviderSnapshot` / `AccountSnapshot` / `QuotaWindow` models consumed identically by `brim-win` (Direct2D), `brim-cli` (`--json`), and `BrimMac` (SwiftUI).

## Shared Refresh, Backoff & Freshness Policy

| Rule | Implementation (`crates/brim-core/src/providers/mod.rs`) |
| --- | --- |
| **Parallelism** | `registry::refresh_all_enabled` runs enabled providers concurrently via `std::thread::scope` with isolated per-provider `RefreshManager` state slices. |
| **HTTP Timeouts** | `http_agent()` enforces `6 s` connect, `10 s` read, and `6 s` write timeouts (`1.5 s` for localhost probes and `gh` CLI calls). |
| **HTTP `429` Rate Limit** | `RefreshManager::record_rate_limited` enters per-account cooldown starting at `300 s` (5 min), doubling per consecutive `429` up to `3600 s` (60 min). Honors `Retry-After` integer seconds or RFC 2822 timestamps clamped to `[60 s, 3600 s]`. Prior cached `windows` remain visible as `FreshnessState::RateLimited`. |
| **Transient Outage (`5xx` / Timeout)** | `RefreshManager::record_transient_failure` preserves last-known-good `windows` as `FreshnessState::Stale { reason }`, or yields `FreshnessState::Unavailable { reason }` when no prior snapshot exists. |
| **Auth Rejection (`401` / `403` / Revoked)** | `RefreshManager::record_auth_failure` immediately deletes `last_good` and cooldowns for `(ProviderId, account_id)` so expired or revoked credentials never render as current, returning `FreshnessState::AuthRequired { message }`. |
| **Unconfigured** | `RefreshManager::not_configured_snapshot` returns `FreshnessState::NotConfigured { hint }` with zero network requests. |

---

## Provider Inventory & Contracts

### 1. Antigravity (`antigravity` · `AG`)
- **Quota Windows:** `Session 5h` (`gemini-5h`), `Weekly` (`gemini-weekly`), `Argon Weekly` (`gemini-argon-weekly` / `gemini-argon-wtu-weekly`), `Claude 5h` (`3p-5h`), `Claude Weekly` (`3p-weekly`).
- **Windows Auth Sources:**
  - Encrypted multi-account store `%LOCALAPPDATA%\Brim\accounts.dpapi` (DPAPI `CryptProtectData`).
  - Local files under `~/.antigravity/`, `%APPDATA%\Antigravity\`, `%LOCALAPPDATA%\Antigravity\` (`oauth_creds.json`, `auth.json`, `credentials.json`, `accounts.json`, `token.json`).
  - Running local Antigravity language server (`language_server` / `agy` command line `--csrf_token` + listening loopback port via `netstat`).
  - Optional loopback PKCE OAuth client config via `BRIM_ANTIGRAVITY_CLIENT_ID` / `BRIM_ANTIGRAVITY_CLIENT_SECRET` or `%LOCALAPPDATA%\Brim\antigravity-oauth.json`.
- **macOS Auth Sources:**
  - Login Keychain service `dev.gariqz.brim.accounts` (account `antigravity`) and local CLI Keychain `gemini` (`antigravity`, supporting `go-keyring-base64:`).
  - Local files under `~/.antigravity/` and `~/Library/Application Support/Antigravity/`.
  - Running local language server (`ps -ax` + `lsof` port probe).
- **Endpoints & Fallback Rules:**
  - `POST https://daily-cloudcode-pa.googleapis.com/v1internal:retrieveUserQuotaSummary` (falls back to `https://cloudcode-pa.googleapis.com` only if daily response is incomplete; never bypasses a daily host `5xx`/timeout outage onto production).
  - `POST .../v1internal:loadCodeAssist` (plan tier & `cloudaicompanionProject`, cached hourly).
  - **403 / Missing OAuth Secret Fallback:** If Cloud Code returns HTTP `403` (`QuotaReadResult::Denied`) or no OAuth client secret is configured, Brim automatically probes the local language server over loopback `http://127.0.0.1:<port>/exa.language_server_pb.LanguageServerService/GetUserStatus` with `X-Codeium-Csrf-Token`.

### 2. Claude Code (`claude_code` · `CC`)
- **Quota Windows:** `Session 5h` (`five_hour`), `Weekly` (`seven_day`), `Sonnet Weekly` (`seven_day_sonnet`), `Fable Weekly` (`seven_day_fable` / `limits`), `Extra usage` (`extra_usage`).
- **Windows Auth Sources:**
  - `$CLAUDE_CONFIG_DIR/.credentials.json` or `%USERPROFILE%\.claude\.credentials.json`.
  - `CLAUDE_CODE_OAUTH_TOKEN` environment variable (raw token or JSON payload).
- **macOS Auth Sources:**
  - Login Keychain service `Claude Code-credentials` (plus hashed `$CLAUDE_CONFIG_DIR` suffix when set).
  - `$CLAUDE_CONFIG_DIR/.credentials.json`, `~/.claude/.credentials.json`, or `CLAUDE_CODE_OAUTH_TOKEN`.
- **Endpoints & Refresh Rules:**
  - `GET https://api.anthropic.com/api/oauth/usage` with header `anthropic-beta: oauth-2025-04-20`.
  - Requires `user:profile` scope when `scopes` array is non-empty.
  - Proactive OAuth rotation within `300 s` of expiry via `POST https://platform.claude.com/v1/oauth/token`; atomically updates file-backed credentials when rotated.

### 3. Codex (`codex` · `CX`)
- **Quota Windows:** `Session 5h`, `Weekly`, `Spark 5h`, `Spark Weekly`, `Credits` (mapped from `rate_limit` + `additional_rate_limits` / `x-codex-*` headers).
- **Windows Auth Sources:**
  - `$CODEX_HOME/auth.json`, `~/.config/codex/auth.json`, `%USERPROFILE%\.codex\auth.json` (ChatGPT OAuth `tokens`).
  - `OPENAI_API_KEY` env var detection.
- **macOS Auth Sources:**
  - `$CODEX_HOME/auth.json`, `~/.config/codex/auth.json`, `~/.codex/auth.json`.
  - Login Keychain service `Codex Auth`.
  - `OPENAI_API_KEY` env var detection.
- **Endpoints & Rules:**
  - `GET https://chatgpt.com/backend-api/wham/usage` (`ChatGPT-Account-Id` header when available).
  - Proactive OAuth refresh (`300 s` lead or `last_refresh > 8 days`) via `POST https://auth.openai.com/oauth/token`.
  - **API Key Policy:** If only `OPENAI_API_KEY` is present without ChatGPT OAuth tokens, Codex returns `AuthRequired("Usage not available for API key")` because subscription quota windows apply strictly to ChatGPT OAuth logins (`codex login`).

### 4. GitHub Copilot (`github_copilot` · `GH`)
- **Quota Windows:** `Credits` (Premium interactions), `Weekly` (Chat & completions allowance).
- **Windows Auth Sources:**
  - `COPILOT_GITHUB_TOKEN` env var.
  - `%LOCALAPPDATA%\github-copilot\{hosts.json,apps.json}`, `%APPDATA%\github-copilot\{hosts.json,apps.json}`, `~/.config/github-copilot/{hosts.json,apps.json}`.
  - `%APPDATA%\GitHub CLI\hosts.yml`, `%APPDATA%\gh\hosts.yml`, `~/.config/gh/hosts.yml`.
  - `gh auth token` CLI fallback (1.5 s timeout).
- **macOS Auth Sources:**
  - `COPILOT_GITHUB_TOKEN`, `~/.config/github-copilot/{hosts.json,apps.json}`, `~/.config/gh/hosts.yml`.
  - Login Keychain service `gh:github.com` (supports `go-keyring-base64:` prefix).
  - `gh auth token` CLI fallback.
- **Endpoints:**
  - `GET https://api.github.com/copilot_internal/user`.

### 5. Cursor (`cursor` · `CR`)
- **Quota Windows:** `Weekly` (Total / Auto / API usage pool), `Extra usage` (on-demand / personal spend).
- **Windows Auth Sources:**
  - `~/.cursor/cli-config.json` and `~/.cursor/auth.json` (from `agent login`).
  - Pure-Rust read-only SQLite + WAL inspection (`SqlitePager`) of `%APPDATA%\Cursor\User\globalStorage\state.vscdb` (`cursorAuth/accessToken`, `cursorAuth/refreshToken`, `cursorAuth/cachedEmail`, `cursorAuth/stripeMembershipType`).
- **macOS Auth Sources:**
  - Login Keychain services `cursor-access-token` and `cursor-refresh-token`.
  - `~/.cursor/cli-config.json` and `~/.cursor/auth.json`.
  - Read-only SQLite + WAL inspection of `~/Library/Application Support/Cursor/User/globalStorage/state.vscdb`.
- **Endpoints & Encrypted Storage Policy:**
  - Connect-RPC `POST https://api2.cursor.sh/aiserver.v1.DashboardService/GetCurrentPeriodUsage` and `GetPlanInfo` (`Connect-Protocol-Version: 1`).
  - If Cursor IDE stores an OS-encrypted token prefixed with `cursor-safe-storage:v1:`, Brim does not attempt OS keychain decryption or elevation; it reports `AuthRequired` guiding the user to `agent login`.

### 6. Kiro (`kiro` · `KR`)
- **Quota Windows:** `Credits`, `Extra usage` (free trial & overage spend).
- **Windows & macOS Auth Sources:**
  - `~/.aws/sso/cache/kiro-auth-token.json` and `~/.aws/sso/cache/kiro-auth-token-cli.json` (plus `<clientIdHash>.json` client registration in the same cache directory).
  - `KIRO_API_KEY` environment variable (with validated `KIRO_REGION` / `AWS_REGION`, defaulting to `us-east-1`).
- **Endpoints & Refresh Rules:**
  - `GET https://q.<region>.amazonaws.com/getUsageLimits?origin=AI_EDITOR&resourceType=AGENTIC_REQUEST`.
  - Proactive AWS SSO OIDC refresh (`300 s` lead) via `POST https://oidc.<region>.amazonaws.com/token` with strict AWS region format validation (`^[a-z]{2}(-[a-z]+)+-\d+$`).

### 7. Z.ai (`zai` · `ZA`)
- **Quota Windows:** `Session 5h`, `Daily`, `Weekly`, `Web searches`.
- **Windows & macOS Auth Sources:**
  - `ZAI_API_KEY` (and optional `ZAI_BASE_URL`) env vars.
  - `~/.claude/settings.json` when `ANTHROPIC_BASE_URL` points to `api.z.ai` or `open.bigmodel.cn`.
  - OpenCode `auth.json` (`~/.local/share/opencode/auth.json` and `%LOCALAPPDATA%\opencode\auth.json`) under keys `zai-coding-plan`, `zai`, `zhipuai-coding-plan`, or `zhipuai`.
- **Endpoints:**
  - `GET https://api.z.ai/api/monitor/usage/quota/limit` or `https://open.bigmodel.cn/api/monitor/usage/quota/limit` (automatically retries once without `Bearer ` prefix on legacy Zhipu keys).

### 8. Grok (`grok` · `GK`)
- **Quota Windows:** `Weekly`.
- **Windows & macOS Auth Sources:**
  - `~/.grok/auth.json` (with optional custom `baseUrl` / `billingUrl` in `~/.grok/config.json`).
  - `GROK_API_KEY` (and optional `GROK_BASE_URL`) env vars.
- **Endpoints:**
  - `https://cli-chat-proxy.grok.com/v1/billing?format=credits` and `https://api.x.ai/v1/billing` (handles HTTP `412` when no personal team quota is exposed).

### 9. Devin (`devin` · `DV`)
- **Quota Windows:** `Daily`, `Weekly` (ACU consumption).
- **Windows Auth Sources:**
  - `~/.local/share/devin/credentials.toml`, `%LOCALAPPDATA%\devin\credentials.toml`, or `DEVIN_API_KEY` env var.
- **macOS Auth Sources:**
  - `~/.local/share/devin/credentials.toml`, `~/Library/Application Support/devin/credentials.toml`, or `DEVIN_API_KEY` env var.
- **Endpoints:**
  - Connect-RPC `POST https://server.codeium.com/exa.seat_management_pb.SeatManagementService/GetUserStatus` (or custom `serverUrl` from `credentials.toml`).

### 10. Command Code (`command_code` · `CM`)
- **Quota Windows:** `Session 5h`, `Weekly`.
- **Windows & macOS Auth Sources:**
  - `COMMAND_CODE_API_KEY` env var or `~/.commandcode/auth.json`.
- **Endpoints:**
  - `GET https://api.commandcode.ai/alpha/whoami?limits=1` and `GET https://api.commandcode.ai/alpha/billing/credits`.

### 11. Token Harbor (`token_harbor` · `TH`)
- **Quota Windows:** `Weekly` (Weekly pass & free-tier models allowance).
- **Windows & macOS Auth Sources:**
  - `TOKENHARBOR_API_KEY` / `TOKEN_HARBOR_API_KEY` env vars, `~/.tokenharbor/config.json`, or `~/.claude/settings.json` when `ANTHROPIC_BASE_URL` targets `tokenharbor.ai`.
- **Endpoints:**
  - `GET https://tokenharbor.ai/api/cli/free-tier` (surfaces explicit email-verification hint when `403 email_verification_required` is returned).

### 12. OpenRouter (`openrouter` · `OR`)
- **Quota Windows:** `Credit balance`, `Daily`, `Weekly` API spend.
- **Windows & macOS Auth Sources:**
  - `OPENROUTER_API_KEY` (and optional `OPENROUTER_MANAGEMENT_KEY` for `/credits`) env vars.
  - OpenCode `auth.json` (`~/.local/share/opencode/auth.json` and `%LOCALAPPDATA%\opencode\auth.json`) under `openrouter`.
- **Endpoints:**
  - `GET https://openrouter.ai/api/v1/auth/key` and `GET https://openrouter.ai/api/v1/credits`.

### 13. Gemini CLI (`gemini_cli` · `GC`)
- **Quota Windows:** `Session 5h`, `Weekly`.
- **Windows & macOS Auth Sources:**
  - `~/.gemini/oauth_creds.json` (plus active email from `~/.gemini/google_accounts.json` or JWT `id_token`).
- **Endpoints:**
  - Shared Google OAuth token refresh (`https://oauth2.googleapis.com/token`) and Code Assist (`loadCodeAssist` + `retrieveUserQuotaSummary`), filtering to `Session 5h` and `Weekly` windows.

### 14. 9Router (`nine_router` · `9R`)
- **Quota Windows:** `Session 5h` (`Active Models`), `Weekly` (`Provider Pools`).
- **Windows & macOS Auth Sources:**
  - Configured `nine_router_url` in `config.json` (defaults to `http://127.0.0.1:20128`) and optional `NINE_ROUTER_API_KEY` env var.
  - Auth auto-detection performs a bounded `250 ms` TCP loopback handshake on `127.0.0.1` / `localhost` / `::1`.
- **Endpoints:**
  - `GET <nine_router_url>/v1/models` (`1.5 s` timeout; zero cloud transmission).

### 15. Local Activity (`local_activity` · `LA`)
- **Quota Windows:** `Daily` (`Local Activity` summary).
- **Windows & macOS Local Sources (100% Offline, Read-Only):**
  - Scans local data directories for Claude Code (`~/.claude`), Codex (`~/.codex`), OpenCode (`~/.local/share/opencode`, `%LOCALAPPDATA%\opencode`), Hermes (`~/.hermes`, `%LOCALAPPDATA%\hermes`), and T3 (`~/.t3`).
  - Performs bounded metadata traversal (max depth `3`, max `400` entries per root) counting files modified within the last 24 hours without uploading or reading transcript contents.
