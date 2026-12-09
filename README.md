<p align="center">
  <img src="./assets/brand/brim-app-icon.svg" width="88" height="88" alt="Brim logo" />
</p>

<h1 align="center">Brim</h1>

<p align="center">
  <strong>Lightweight native Windows &amp; macOS Liquid Glass AI coding quota monitor</strong>
</p>

<p align="center">
  <a href="https://github.com/Gariqz/brim/actions/workflows/ci.yml">
    <img src="https://img.shields.io/github/actions/workflow/status/Gariqz/brim/ci.yml?branch=main&label=CI&logo=github" alt="CI status" />
  </a>
  <a href="https://github.com/Gariqz/brim/releases">
    <img src="https://img.shields.io/github/v/release/Gariqz/brim?include_prereleases&label=Release&color=0A84FF" alt="Latest release" />
  </a>
  <a href="#easy-setup">
    <img src="https://img.shields.io/badge/Windows-x64%20Direct2D-0078D4?logo=windows" alt="Windows x64 Direct2D" />
  </a>
  <a href="#easy-setup">
    <img src="https://img.shields.io/badge/macOS-13%2B%20Universal-1D1D1F?logo=apple" alt="macOS 13+ Universal" />
  </a>
  <a href="#supported-providers">
    <img src="https://img.shields.io/badge/Providers-15%20Supported-2AC4D6" alt="15 Providers" />
  </a>
  <a href="./LICENSE">
    <img src="https://img.shields.io/badge/License-MIT-30D158" alt="MIT License" />
  </a>
</p>

<p align="center">
  <a href="#why-brim">Why Brim</a> ·
  <a href="#supported-providers">Supported Providers</a> ·
  <a href="#interface-showcase">Showcase</a> ·
  <a href="#architecture">Architecture</a> ·
  <a href="#easy-setup">Easy Setup</a> ·
  <a href="#privacy-faq">Privacy &amp; FAQ</a> ·
  <a href="#development">Development</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./.github/readme/02-hero-dark.png" />
    <img src="./.github/readme/03-hero-light.png" width="100%" alt="Brim Liquid Glass dynamic notch showing multi-provider AI coding quotas" />
  </picture>
</p>

**Brim** sits cleanly along the top edge of your screen—fusing into a compact Dynamic Notch on Windows or an `NSPanel` menu bar deck on macOS—and tracks remaining session limits, weekly pools, reset countdowns, and burn-rate pace across **15 AI coding providers** without stealing focus or burning idle CPU.

---

<a id="why-brim"></a>

## Why Brim?

Most usage widgets wrap an Electron browser, stall in the background, or force manual token copy-pasting. **Brim** is engineered as a quiet native instrument:

- **Native Direct2D (Windows) + Native AppKit/SwiftUI (macOS):**
  On Windows, `brim.exe` compiles to a `~2.5 MB` standalone Direct2D/DirectWrite binary using `WS_EX_LAYERED | WS_EX_NOACTIVATE`, dynamic DIB surface shrinking, click-through `HTTRANSPARENT` margins, and `0%` idle CPU when settled. On macOS, `BrimMac` runs as a notch-aware `.nonactivatingPanel` (`NSPanel`) with `NSVisualEffectView` Liquid Glass translucency and zero-CPU idle teardown.
- **Zero-Config Local Auto-Discovery (15 Providers):**
  Automatically detects existing OAuth sessions, CLI configs, Keychain items, SQLite stores, and localhost proxies across 15 tools—verify everything in one command with `brim-cli doctor`.
- **Elapsed-Time Pace & Burn-Rate ETA:**
  Session windows (`5h` / `Daily`) overlay an elapsed-time pace tick directly onto each capsule bar and surface a `Pace` warning when current burn speed will exhaust quota before reset.
- **Zero Telemetry & Read-Only Privacy:**
  Every request travels directly from your desktop to the provider's official API (or `127.0.0.1` for local proxies). Multi-account tokens are sealed locally with Windows DPAPI (`accounts.dpapi`) or macOS Login Keychain—never transmitted to any third-party relay.
- **Tactile Liquid Glass Craft:**
  Built on proportional system typography (`Segoe UI Variable` / `SF Pro`) with strict tabular numerals (`tnum`), `cubic-bezier(0.22, 1, 0.36, 1)` 180 ms notch morphing, and automatic Dark, Light, and System appearance matching.

---

<a id="supported-providers"></a>

## Supported Providers (15)

| Provider | Code | Metrics Tracked | Windows Local Auth Source | macOS Local Auth Source |
| --- | --- | --- | --- | --- |
| **Antigravity** | `AG` | Gemini `5h`, Weekly, Argon Weekly, Claude `5h` & Weekly | DPAPI `accounts.dpapi`, `~/.antigravity/`, `%APPDATA%\Antigravity\`, local language server | Keychain `dev.gariqz.brim.accounts` / `gemini`, `~/.antigravity/`, `~/Library/Application Support/Antigravity/`, local language server |
| **Claude Code** | `CC` | `5h` session, Weekly, Sonnet Weekly, Fable Weekly, Extra usage | `%USERPROFILE%\.claude\.credentials.json`, `$CLAUDE_CONFIG_DIR`, `CLAUDE_CODE_OAUTH_TOKEN` | Keychain `Claude Code-credentials`, `~/.claude/.credentials.json`, `CLAUDE_CODE_OAUTH_TOKEN` |
| **Codex** | `CX` | `5h` session, Weekly, Spark `5h` & Weekly, Credits | `$CODEX_HOME/auth.json`, `%USERPROFILE%\.codex\auth.json`, `~/.config/codex/auth.json` | Keychain `Codex Auth`, `$CODEX_HOME/auth.json`, `~/.codex/auth.json` |
| **GitHub Copilot** | `GH` | Premium credits, Chat & Completions allowance | `%LOCALAPPDATA%\github-copilot\{hosts,apps}.json`, `%APPDATA%\GitHub CLI\hosts.yml`, `gh auth token`, `COPILOT_GITHUB_TOKEN` | Keychain `gh:github.com`, `~/.config/github-copilot/{hosts,apps}.json`, `~/.config/gh/hosts.yml`, `gh auth token` |
| **Cursor** | `CR` | Weekly total / Auto / API usage, On-demand spend | `~/.cursor/{cli-config,auth}.json`, `%APPDATA%\Cursor\User\globalStorage\state.vscdb` (read-only) | Keychain `cursor-access-token`, `~/.cursor/{cli-config,auth}.json`, `~/Library/Application Support/Cursor/.../state.vscdb` |
| **Kiro** | `KR` | Credits, Free trial & overage spend | `~/.aws/sso/cache/kiro-auth-token*.json`, `KIRO_API_KEY` | `~/.aws/sso/cache/kiro-auth-token*.json`, `KIRO_API_KEY` |
| **Z.ai** | `ZA` | GLM `5h` session, Daily, Weekly, Web searches | `ZAI_API_KEY`, `~/.claude/settings.json`, `%LOCALAPPDATA%\opencode\auth.json` | `ZAI_API_KEY`, `~/.claude/settings.json`, `~/.local/share/opencode/auth.json` |
| **Grok** | `GK` | Weekly quota via Grok CLI / xAI billing | `~/.grok/{auth,config}.json`, `GROK_API_KEY` | `~/.grok/{auth,config}.json`, `GROK_API_KEY` |
| **Devin** | `DV` | Daily & Weekly ACU quota | `~/.local/share/devin/credentials.toml`, `%LOCALAPPDATA%\devin\credentials.toml`, `DEVIN_API_KEY` | `~/.local/share/devin/credentials.toml`, `~/Library/Application Support/devin/credentials.toml`, `DEVIN_API_KEY` |
| **Command Code** | `CM` | `5h` session & Weekly limits | `~/.commandcode/auth.json`, `COMMAND_CODE_API_KEY` | `~/.commandcode/auth.json`, `COMMAND_CODE_API_KEY` |
| **Token Harbor** | `TH` | Weekly pass & free-tier models allowance | `~/.tokenharbor/config.json`, `~/.claude/settings.json`, `TOKENHARBOR_API_KEY` | `~/.tokenharbor/config.json`, `~/.claude/settings.json`, `TOKENHARBOR_API_KEY` |
| **OpenRouter** | `OR` | Credit balance, Daily & Weekly API spend | `OPENROUTER_API_KEY`, `%LOCALAPPDATA%\opencode\auth.json` | `OPENROUTER_API_KEY`, `~/.local/share/opencode/auth.json` |
| **Gemini CLI** | `GC` | Gemini CLI OAuth `5h` & Weekly quota | `~/.gemini/oauth_creds.json`, `~/.gemini/google_accounts.json` | `~/.gemini/oauth_creds.json`, `~/.gemini/google_accounts.json` |
| **9Router** | `9R` | Active local model count & provider pools | `http://127.0.0.1:20128/v1/models` (`nine_router_url`), `NINE_ROUTER_API_KEY` | `http://127.0.0.1:20128/v1/models` (`nine_router_url`), `NINE_ROUTER_API_KEY` |
| **Local Activity** | `LA` | 24h local session file counts (offline) | `~/.claude`, `~/.codex`, `%LOCALAPPDATA%\opencode`, `%LOCALAPPDATA%\hermes`, `~/.t3` | `~/.claude`, `~/.codex`, `~/.local/share/opencode`, `~/.hermes`, `~/.t3` |

> Full endpoint schemas, backoff rules, and error-recovery semantics are documented in [`docs/provider-contracts.md`](./docs/provider-contracts.md).

---

<a id="interface-showcase"></a>

## Interface Showcase

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="./.github/readme/00-brim-splash-dark.png" width="100%" alt="Brim Dark Liquid Glass startup splash screen" />
      <p align="center"><strong>Dark Liquid Glass Startup Splash</strong><br /><code>312×196 px</code> smoked Liquid Glass sheet with Brim squircle mark and Apple Teal progress capsule (~1.15 s, click to skip).</p>
    </td>
    <td width="50%" valign="top">
      <img src="./.github/readme/00b-brim-splash-light.png" width="100%" alt="Brim Light Liquid Glass startup splash screen" />
      <p align="center"><strong>Light Liquid Glass Startup Splash</strong><br />Adaptive frosted daylight material automatically matched to OS appearance or explicit Light theme mode.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="./.github/readme/01-notch-collapsed-dark.png" width="100%" alt="Collapsed Dynamic Top-Bar Notch showing pinned quota percentages" />
      <p align="center"><strong>Collapsed Dynamic Top-Bar Notch</strong><br />Fuses seamlessly into the top edge at <code>28–30 px</code> height, displaying up to 3 pinned quota figures in tabular numerals.</p>
    </td>
    <td width="50%" valign="top">
      <img src="./.github/readme/06-states-stale-signedout.png" width="100%" alt="Brim rate-limited, stale, and signed-out state cards" />
      <p align="center"><strong>Rate-Limited, Stale &amp; Signed-Out States</strong><br />Retains last-known-good metrics on transient outages or <code>429</code> cooldowns while clearing revoked credentials immediately.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="./.github/readme/02-hero-dark.png" width="100%" alt="Brim expanded Dark Liquid Glass multi-provider deck" />
      <p align="center"><strong>Multi-Provider Dark Liquid Glass</strong><br />2-column quota bars with elapsed-time pace ticks, multi-account segmented tabs, and floating glass footer controls.</p>
    </td>
    <td width="50%" valign="top">
      <img src="./.github/readme/03-hero-light.png" width="100%" alt="Brim expanded Light Liquid Glass deck in Used mode" />
      <p align="center"><strong>Multi-Provider Light Liquid Glass</strong><br />High-contrast frosted sheet with instant <code>Left / Used</code> segmented toggle and pinned-panel lock.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="./.github/readme/04-settings-providers.png" width="100%" alt="Brim 15-provider settings matrix with Track and Notch switches" />
      <p align="center"><strong>15-Provider Settings Matrix</strong><br />Enable tracking, pin providers to the collapsed notch, and choose individual Antigravity quota buckets in one scrollable glass table.</p>
    </td>
    <td width="50%" valign="top">
      <img src="./.github/readme/05-settings-general.png" width="100%" alt="Brim general preferences for placement, cadence, theme, and behavior" />
      <p align="center"><strong>General &amp; Notch Preferences</strong><br />Configure <code>Left / Used</code> mode, 4 notch anchors, refresh cadence (<code>1m–60m</code>), appearance, hover expand, fullscreen hide, and launch at login.</p>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>

## Architecture

```mermaid
flowchart TB
    Core["brim-core (Rust) — 15 Providers, RefreshManager, Auth Discovery, DPAPI / Keychain, Layout & Motion"]
    Win["brim-win (Windows) — Direct2D / DirectWrite Layered Notch & --render-proof"]
    Cli["brim-cli (Cross-Platform) — Headless CLI & JSON Bridge"]
    Mac["BrimMac (macOS) — SwiftUI & AppKit Non-Activating NSPanel"]

    Core --> Win
    Core --> Cli
    Cli -->|"JSON over stdout"| Mac
```

| Package / Directory | Stack | Role |
| --- | --- | --- |
| [`crates/brim-core`](./crates/brim-core) | Rust | 15 `UsageProvider` implementations, scoped concurrent `RefreshManager`, DPAPI/Keychain store, atomic `config.json`, `ThemePalette`, `MotionState`, `HoverIntent` |
| [`crates/brim-win`](./crates/brim-win) | Rust + Win32 / Direct2D | Native Windows dynamic notch (`brim.exe`), tray menu, loopback OAuth helper, `--render-proof` PNG pipeline |
| [`crates/brim-installer`](./crates/brim-installer) | Rust + Win32 / Direct2D | Custom Liquid Glass Windows installer & uninstaller (`Brim-Setup-x64.exe`) with live provider pre-scan and SHA-256 verification |
| [`crates/brim-cli`](./crates/brim-cli) | Rust | Scriptable CLI & macOS JSON bridge (`snapshot`, `providers`, `config`, `doctor`, `version`) |
| [`macos`](./macos) | Swift 5.10 + SwiftUI / AppKit | Native macOS 13+ `NSStatusItem` & notch-aware `NSPanel` (`BrimMac`), `CoreBridge`, `LaunchAgentManager` |
| [`web`](./web) | Vite + TypeScript + Three.js + GSAP/Lenis | Interactive 3D Liquid Glass showcase, scroll-linked carousel, 15-provider explorer, and `/docs` reader for Cloudflare Pages |

> Deep dive into rendering, concurrency, and JSON schemas in [`docs/architecture.md`](./docs/architecture.md) and [`DESIGN.md`](./DESIGN.md).

---

<a id="easy-setup"></a>

## Easy Setup

### Option 1 — 1-Command Source / Release Install Scripts

#### Windows (PowerShell)

```powershell
# Clone and install brim.exe + brim-cli.exe to %LOCALAPPDATA%\Brim\bin (with Start Menu shortcut)
git clone https://github.com/Gariqz/brim.git
cd brim
.\scripts\install-windows.ps1 -Startup -Launch

# Or download the prebuilt GitHub Release directly without Rust installed:
.\scripts\install-windows.ps1 -Release -Launch
```

#### macOS 13+ (Apple Silicon & Intel)

```bash
git clone https://github.com/Gariqz/brim.git
cd brim
chmod +x ./scripts/install-macos.sh
./scripts/install-macos.sh
```

This builds `brim-cli` and `BrimMac`, assembles `~/Applications/Brim.app` with bundled provider logos, links `~/.local/bin/brim-cli`, ad-hoc signs the bundle, and opens Brim in your menu bar.

### Option 2 — Prebuilt GitHub Releases

Download from [**GitHub Releases**](https://github.com/Gariqz/brim/releases):

- **Windows Interactive Installer (`x64`):** `Brim-Setup-x64.exe` (custom Direct2D Liquid Glass setup with live tool detection, Start Menu shortcut, User PATH, Windows Installed Apps uninstaller, and SHA-256 verification)
- **Windows Portable Archive (`x64`):** `Brim-Windows-x64.zip` (`brim.exe`, `brim-cli.exe`, `README.md`, `LICENSE`, `NOTICE`)
- **macOS Universal (`arm64` + `x86_64`):** `Brim-macOS-Universal.dmg` (custom Liquid Glass drag-to-Applications DMG built by CI / `./scripts/package-macos-dmg.sh`)
- **Checksums:** Verify archive integrity against `SHA256SUMS.txt` (`sha256sum -c SHA256SUMS.txt` or `Get-FileHash`).

### Quick Verification (`brim-cli doctor`)

```bash
# Inspect data directory, config status, and auto-detected credentials across all 15 providers
brim-cli doctor

# List all 15 providers + auth detection state as JSON
brim-cli providers --json

# Refresh enabled providers and print live quota windows
brim-cli snapshot
```

---

<a id="privacy-faq"></a>

## Privacy &amp; FAQ

<details>
<summary><strong>1. Local Credential Discovery Paths (Windows vs macOS)</strong></summary>

Brim checks existing local tool credentials read-only in this order (never reading browser passwords or unrelated folders):

| Provider | Windows Paths / Env | macOS Paths / Keychain |
| --- | --- | --- |
| **Antigravity** | `%LOCALAPPDATA%\Brim\accounts.dpapi`, `~/.antigravity/`, `%APPDATA%\Antigravity\`, `%LOCALAPPDATA%\Antigravity\` | Keychain `dev.gariqz.brim.accounts`, Keychain `gemini` (`antigravity`), `~/.antigravity/`, `~/Library/Application Support/Antigravity/` |
| **Claude Code** | `$CLAUDE_CONFIG_DIR/.credentials.json`, `%USERPROFILE%\.claude\.credentials.json`, `CLAUDE_CODE_OAUTH_TOKEN` | Keychain `Claude Code-credentials`, `$CLAUDE_CONFIG_DIR/.credentials.json`, `~/.claude/.credentials.json`, `CLAUDE_CODE_OAUTH_TOKEN` |
| **Codex** | `$CODEX_HOME/auth.json`, `~/.config/codex/auth.json`, `%USERPROFILE%\.codex\auth.json` | Keychain `Codex Auth`, `$CODEX_HOME/auth.json`, `~/.config/codex/auth.json`, `~/.codex/auth.json` |
| **GitHub Copilot** | `COPILOT_GITHUB_TOKEN`, `%LOCALAPPDATA%\github-copilot\`, `%APPDATA%\GitHub CLI\hosts.yml`, `gh auth token` | `COPILOT_GITHUB_TOKEN`, Keychain `gh:github.com`, `~/.config/github-copilot/`, `~/.config/gh/hosts.yml`, `gh auth token` |
| **Cursor** | `~/.cursor/{cli-config,auth}.json`, `%APPDATA%\Cursor\User\globalStorage\state.vscdb` | Keychain `cursor-access-token`, `~/.cursor/{cli-config,auth}.json`, `~/Library/Application Support/Cursor/User/globalStorage/state.vscdb` |
| **Kiro** | `~/.aws/sso/cache/kiro-auth-token*.json`, `KIRO_API_KEY` | `~/.aws/sso/cache/kiro-auth-token*.json`, `KIRO_API_KEY` |
| **Z.ai** | `ZAI_API_KEY`, `~/.claude/settings.json`, `%LOCALAPPDATA%\opencode\auth.json` | `ZAI_API_KEY`, `~/.claude/settings.json`, `~/.local/share/opencode/auth.json` |
| **Grok** | `~/.grok/{auth,config}.json`, `GROK_API_KEY` | `~/.grok/{auth,config}.json`, `GROK_API_KEY` |
| **Devin** | `~/.local/share/devin/credentials.toml`, `%LOCALAPPDATA%\devin\credentials.toml`, `DEVIN_API_KEY` | `~/.local/share/devin/credentials.toml`, `~/Library/Application Support/devin/credentials.toml`, `DEVIN_API_KEY` |
| **Command Code** | `~/.commandcode/auth.json`, `COMMAND_CODE_API_KEY` | `~/.commandcode/auth.json`, `COMMAND_CODE_API_KEY` |
| **Token Harbor** | `~/.tokenharbor/config.json`, `~/.claude/settings.json`, `TOKENHARBOR_API_KEY` | `~/.tokenharbor/config.json`, `~/.claude/settings.json`, `TOKENHARBOR_API_KEY` |
| **OpenRouter** | `OPENROUTER_API_KEY`, `%LOCALAPPDATA%\opencode\auth.json` | `OPENROUTER_API_KEY`, `~/.local/share/opencode/auth.json` |
| **Gemini CLI** | `~/.gemini/oauth_creds.json`, `~/.gemini/google_accounts.json` | `~/.gemini/oauth_creds.json`, `~/.gemini/google_accounts.json` |
| **9Router** | `nine_router_url` (`http://127.0.0.1:20128`), `NINE_ROUTER_API_KEY` | `nine_router_url` (`http://127.0.0.1:20128`), `NINE_ROUTER_API_KEY` |
| **Local Activity** | `~/.claude`, `~/.codex`, `%LOCALAPPDATA%\opencode`, `%LOCALAPPDATA%\hermes`, `~/.t3` | `~/.claude`, `~/.codex`, `~/.local/share/opencode`, `~/.hermes`, `~/.t3` |

</details>

<details>
<summary><strong>2. Keyboard &amp; Mouse Controls</strong></summary>

- **Hover Intent:** Moving onto the collapsed notch expands after `160 ms` (`280 ms` on macOS menu bar item) and collapses smoothly after a `260 ms` leave grace period unless pinned, in Settings, or signing in.
- **`Alt + Drag` Notch Positioning (Windows):** Hold `Alt` and drag the collapsed or expanded shell horizontally to nudge `offset_x` (`±800 px`, automatically snapping to `0` within `±4 px`).
- **`Esc` Collapse:** Pressing `Escape` collapses the expanded deck immediately (and unpins it on Windows).
- **`R` Refresh:** Pressing `R` inside the Windows deck triggers an immediate background refresh across enabled providers.
- **`Left / Used` Toggle:** Click the header pill (`Left | Used`) to switch between remaining percentage and consumed percentage across both the expanded deck and the collapsed notch.
- **Pin, Refresh &amp; Settings Capsule:** Bottom-right floating glass capsule gives 1-click refresh, pin-open lock, and Settings toggle; right-clicking the tray icon (Windows) or menu bar item (macOS) opens quick actions and placement presets.
- **Mouse Wheel / Trackpad Scroll:** Smooth scrolling inside Overview (multi-provider) and Settings (`588 px` max height).

</details>

<details>
<summary><strong>3. Frequently Asked Questions (Antigravity 403, Cursor Encrypted Storage, Codex Auth &amp; Privacy)</strong></summary>

- **Why does Antigravity show 403 or work even without an OAuth secret?**
  Google's `retrieveUserQuotaSummary` endpoint can return `403` for certain project/account configurations or when no custom `BRIM_ANTIGRAVITY_CLIENT_SECRET` (`antigravity-oauth.json`) is configured. When that happens, Brim automatically falls back to probing a locally running Antigravity `language_server` / `agy` process on loopback (`127.0.0.1`) using its local `--csrf_token` (`GetUserStatus`). Launching Antigravity locally lets Brim read all quota pools without extra OAuth setup.
- **Why does Cursor say its token is sealed (`cursor-safe-storage:v1:`)?**
  Recent Cursor IDE builds encrypt tokens inside `state.vscdb` using Electron `safeStorage`. Rather than requesting elevated privileges or scraping OS browser keyrings unsafely, Brim detects the `cursor-safe-storage:v1:` prefix and prompts you to run `agent login` (Cursor CLI), whose token Brim reads cleanly.
- **Why does Codex show `"Usage not available for API key"` when `OPENAI_API_KEY` is set?**
  `OPENAI_API_KEY` authenticates pay-as-you-go API billing rather than ChatGPT subscription `5h` / `Weekly` / `Spark` quota pools (`https://chatgpt.com/backend-api/wham/usage`). Run `codex login` with your ChatGPT account to track Codex subscription quotas.
- **Does Brim upload my code, prompts, or credentials anywhere?**
  No. Brim has zero telemetry, zero crash-reporting beacons, and zero backend servers. Even `Local Activity` inspects directory metadata timestamps locally without reading or uploading conversation contents. See [`SECURITY.md`](./SECURITY.md) for the full threat model.

</details>

---

<a id="development"></a>

## Development

### Build &amp; Test on Windows

```powershell
cargo test --workspace
cargo build --release --workspace

# Render all 8 deterministic Direct2D showcase PNGs
.\target\release\brim.exe --render-proof proofs-ci

# Check CLI provider JSON output
.\target\release\brim-cli.exe providers --json
```

### Build &amp; Test on macOS

```bash
cargo test -p brim-core -p brim-cli
cargo build --release -p brim-cli

cd macos
swift test
swift build -c release
```

### Packaging a Universal macOS DMG

```bash
./scripts/package-macos-dmg.sh --arch universal --output dist
```

### Regenerating Provider Logo Masks

```bash
node ./scripts/generate-logos.mjs
```

---

## License &amp; Credits

- **License:** Licensed under the [MIT License](./LICENSE) — Copyright (c) 2026 Ghassan Ariq M. (Gariqz).
- **Third-Party Attributions:** See [`NOTICE`](./NOTICE) and [`assets/logos/ATTRIBUTION.md`](./assets/logos/ATTRIBUTION.md) (`burakgon/ai-usage-menubar`, `robinebers/openusage`, and `unslop` CC BY 4.0 by Damir Sokolovsky).
