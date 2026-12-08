# Brim Architecture

Brim separates all quota fetching, credential discovery, encrypted storage, and layout/motion math into a single cross-platform Rust core (`brim-core`), pairing it with native OS shells on Windows (`brim-win` Direct2D) and macOS (`BrimMac` SwiftUI + AppKit via `brim-cli`).

```mermaid
flowchart TB
    subgraph Core["brim-core (Rust Library)"]
        Model["model.rs — ProviderId (15), QuotaWindow, FreshnessState, Pace Math"]
        Providers["providers/* — UsageProvider Trait & Scoped Parallel RefreshManager"]
        Auth["auth_discovery.rs & crypto_store.rs — Local Discovery, DPAPI, Keychain"]
        Config["config.rs — AppConfig, ProviderPref, Placement, Launch-at-Login"]
        UIPrimitives["ui/* — Layout Geometry, ThemePalette, Cubic-Bezier Motion & HoverIntent"]
    end

    subgraph Windows["Windows Native Host (brim-win)"]
        WinMain["brim.exe — Layered Win32 Popup (WS_EX_NOACTIVATE, HTTRANSPARENT)"]
        D2D["WIC + Direct2D + DirectWrite (tnum) -> Dynamic DIB -> UpdateLayeredWindow"]
        Proof["--render-proof -> 8 Deterministic Liquid Glass PNGs"]
    end

    subgraph Bridge["Cross-Platform CLI & JSON Bridge (brim-cli)"]
        CLI["brim-cli — snapshot | providers | config | doctor | version (--json)"]
    end

    subgraph macOS["macOS Native Host (BrimMac SwiftPM)"]
        Menu["MenuBarController — NSStatusItem, NSTrackingArea Hover, Context Menu"]
        Panel["FloatingPanelController — Non-Activating NSPanel & Startup Splash"]
        SwiftViews["SwiftUI Liquid Glass — NSVisualEffectView, OverviewView, SettingsView"]
        SwiftBridge["CoreBridge & BrimStore — Process Subprocess + LaunchAgentManager"]
    end

    Model --> Providers
    Auth --> Providers
    Config --> Providers
    Model --> UIPrimitives
    Config --> UIPrimitives

    Core --> WinMain
    UIPrimitives --> D2D
    D2D --> Proof

    Core --> CLI
    CLI -->|"JSON stdout (Codable)"| SwiftBridge
    SwiftBridge --> Menu
    SwiftBridge --> Panel
    Panel --> SwiftViews
```

## Module Map

| Component | Target / Language | Responsibility |
| --- | --- | --- |
| `crates/brim-core` | Rust library | 15 `UsageProvider` adapters, `RefreshManager` cooldown/stale state machine, DPAPI/Keychain persistence, atomic JSON config, `ThemePalette`, `MotionState`, `HoverIntent` |
| `crates/brim-cli` | Rust binary (`brim-cli`) | Headless CLI & JSON bridge (`snapshot`, `providers`, `config get/set/toggle-provider`, `doctor`, `version`) |
| `crates/brim-win` | Rust Windows binary (`brim.exe`) | Borderless layered Win32 notch window, Direct2D/DirectWrite Liquid Glass renderer, system tray icon/menu, loopback OAuth helper, `--render-proof` PNG exporter |
| `macos/` (`BrimMac`) | Swift 5.10 executable (`Brim`) | macOS 13+ menu bar `NSStatusItem` & non-activating `NSPanel`, `NSVisualEffectView` Liquid Glass views, `CoreBridge` subprocess client, `LaunchAgentManager` |
| `assets/` | SVG / PNG / ICO / RC | Brand squircle icon, meniscus mark, `64×64` white-alpha provider logo masks + SVG sources |
| `scripts/` | PowerShell / Shell / Node.js | Cross-platform installers, universal `.dmg` packager, and logo PNG rasterizer/verifier |

## 1. Core Quota Engine & Parallel Refresh

- Every provider implements `UsageProvider` (`id()`, `detect_auth()`, `refresh()`) in `crates/brim-core/src/providers/`.
- `registry::refresh_all_enabled` executes all enabled providers concurrently using `std::thread::scope`.
- To avoid lock contention while keeping per-account cooldowns and `last_good` caches isolated, `RefreshManager::take_provider_state` detaches each provider's slice before spawning its thread and `merge_provider_state` reattaches results in deterministic `ProviderId` order.
- Network calls use bounded timeouts (`http_agent()`: 6 s connect, 10 s read, 6 s write; 1.5 s on local language-server / `gh` CLI probes) so an unreachable host never stalls the UI.

## 2. Configuration & Encrypted Credential Storage

### Configuration Paths (`AppConfig`)
- Override via `BRIM_DATA_DIR` when present.
- **Windows:** `%LOCALAPPDATA%\Brim\config.json` (with one-time migration from legacy `%LOCALAPPDATA%\AIUsageIsland\config.json` if present).
- **macOS:** `~/Library/Application Support/Brim/config.json`.
- **Linux / other Unix:** `$XDG_CONFIG_HOME/brim/config.json` or `~/.config/brim/config.json`.
- All writes go through a temporary file followed by atomic rename (`config.json.tmp` → `config.json`), and `AppConfig::normalize()` guarantees valid refresh cadences (`1 | 5 | 15 | 30 | 60` minutes), non-empty `nine_router_url` (`http://127.0.0.1:20128` default), and all 15 `ProviderPref` entries.

### Credential Storage (`AccountsStore`)
- **Windows:** Encrypted per-user via `CryptProtectData` (`CRYPTPROTECT_UI_FORBIDDEN`) in `%LOCALAPPDATA%\Brim\accounts.dpapi`.
- **macOS:** Stored in Login Keychain under service `dev.gariqz.brim.accounts` (account `antigravity`), with atomic `0600` file fallback.
- **Other Unix:** Atomic write with `0600` file permissions.

## 3. Windows Rendering Pipeline (`brim-win`)

1. **Non-Activating Layered Popup:**
   `WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE` combined with `WM_MOUSEACTIVATE -> MA_NOACTIVATE` ensures hovering, clicking, or toggling never steals keyboard focus from your editor or terminal.
2. **Direct2D + DirectWrite + WIC Offscreen Compositing:**
   Each frame builds a `ComputedLayout`, renders into an `IWICBitmap` (`GUID_WICPixelFormat32bppPBGRA`) backed by a Direct2D `ID2D1RenderTarget`, and presents premultiplied ARGB pixels to the desktop via `UpdateLayeredWindow(..., ULW_ALPHA)`.
3. **Dynamic DIB Shrink:**
   `LayeredSurface::ensure(w_px, h_px)` sizes the Win32 `CreateDIBSection` and WIC bitmap to the exact current silhouette (`~156×28` collapsed vs `392×588` expanded max), keeping idle working set minimal.
4. **Click-Through Silhouette & Fullscreen Auto-Hide:**
   `WM_NCHITTEST` returns `HTTRANSPARENT` outside the active notch/panel silhouette (plus concave ear fillets when `NotchTopCenter`). `SHQueryUserNotificationState` hides the overlay automatically when `QUNS_RUNNING_D3D_FULL_SCREEN` is active.
5. **Zero-Idle-CPU Timer Discipline:**
   The 16 ms `TIMER_ANIM` tick runs strictly while the startup splash, cubic-Bézier morph, refresh spinner, or `HoverIntent` debounce is active, and is killed immediately once settled.
6. **DirectWrite Tabular Numerals:**
   Quota figures use `Segoe UI Variable Display` / `Text` paired with `IDWriteTypography` (`DWRITE_FONT_FEATURE_TAG_TABULAR_FIGURES`) so percentages align vertically without monospace styling.

## 4. macOS Native Shell (`BrimMac`)

1. **Menu Bar & Hover-Intent Controller (`MenuBarController`):**
   Creates a variable-length `NSStatusItem` displaying the vector Brim template mark and pinned provider percentages. Supports left-click toggle, `NSTrackingArea` hover-to-expand (`0.28 s` debounce), and a right-click `NSMenu` (`Open/Hide Brim`, `Refresh`, `Settings…`, `Quit Brim`).
2. **Non-Activating Floating Panel (`FloatingPanelController`):**
   Uses a custom `BrimPanel: NSPanel` (`canBecomeKey = true`, `canBecomeMain = false`, `[.borderless, .nonactivatingPanel]`, `.statusBar` level, `[.canJoinAllSpaces, .fullScreenAuxiliary, .ignoresCycle]`).
3. **Zero-CPU Idle Teardown:**
   When collapsed (`hide()`), `FloatingPanelController::tearDownPanelContent()` releases the SwiftUI `NSHostingView`, invalidates the 30 s countdown clock timer, and removes global mouse and Escape-key monitors for `0.0%` idle CPU.
4. **Notch-Aware Placement & Fullscreen Respect:**
   `computePanelOrigin` checks `NSScreen.safeAreaInsets.top > 0` for hardware notch clearance and supports `NotchTopCenter`, `BelowBarCenter`, `TopRight`, and `TopLeft` plus `offsetX` / `offsetY`. Fullscreen spaces are detected via `frame.maxY - visibleFrame.maxY < 2.0 && safeAreaInsets.top == 0`.
5. **Liquid Glass Surface (`GlassSurface.swift`):**
   Pairs `NSVisualEffectView` (`.hudWindow` / `.popover`) with specular directional gradient strokes and `64×64` template-tinted provider glyphs (`ProviderGlyph`).
6. **Subprocess JSON Bridge (`CoreBridge` & `BrimStore`):**
   Resolves `brim-cli` in priority order (`BRIM_CLI_PATH`, `Brim.app/Contents/MacOS/brim-cli`, sibling directory, `~/.local/bin/brim-cli`, `/usr/local/bin/brim-cli`, `/opt/homebrew/bin/brim-cli`, `target/{release,debug}/brim-cli`), decodes Rust `chrono` RFC 3339 timestamps (normalizing sub-millisecond fractional digits), and preserves last-known-good snapshots on refresh error.
7. **Launch at Login (`LaunchAgentManager`):**
   Atomically manages `~/Library/LaunchAgents/dev.gariqz.brim.plist` (`RunAtLoad = true`).

## 5. Motion, Hover Intent & Pace Math

- **Cubic-Bézier Curve (`ease_out_expo_quint`):** Evaluates `cubic-bezier(0.22, 1.0, 0.36, 1.0)` via Newton-Raphson + bisection over `180 ms` for panel morphing and `140 ms` for `Left` / `Used` segmented pill slides (instant snap when OS reduced-motion is enabled).
- **Hover Intent (`HoverIntent`):** `160 ms` enter debounce prevents accidental triggers on fast cursor sweeps across the top edge; `260 ms` leave grace keeps the deck steady until the user finishes reading (suppressed when pinned, in Settings, or during OAuth).
- **Elapsed-Time Pace & Exhaustion ETA (`QuotaWindow`):**
  - `pace_tick_fraction` computes elapsed ratio `(now - (reset - window_secs)) / window_secs`, flipped (`1.0 - elapsed`) in `Left` mode so users can compare remaining quota against remaining window time at a glance.
  - `pace_exhaustion` projects exhaustion ETA (`remaining_percent / (used_percent / elapsed_secs)`) only on session-paced windows (`window_secs <= 24h`) when `used_percent >= 5%`, `elapsed_secs >= 60s`, and projected exhaustion occurs before `resets_at`.

## 6. CLI & Proof Pipeline

- `brim-cli` exposes scriptable JSON contracts for automation, macOS integration, and diagnostics (`snapshot --json`, `providers --json`, `config get`, `config set`, `config toggle-provider`, `doctor --json`, `version --json`).
- `brim.exe --render-proof <dir>` drives `D2dEngine` headlessly on Windows to render all 8 showcase PNGs at `96 DPI` with reproducible fixture data, verified in CI on every push and pull request.
