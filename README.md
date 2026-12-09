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
  <a href="https://brim-bg9.pages.dev">
    <img src="https://img.shields.io/badge/Website-brim--bg9.pages.dev-2AC4D6" alt="Brim Website" />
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
  <a href="https://brim-bg9.pages.dev">Website</a> ·
  <a href="https://brim-bg9.pages.dev/docs">Docs</a> ·
  <a href="#why-brim">Why Brim</a> ·
  <a href="#hardware-benchmarks">Benchmarks</a> ·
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

<a id="hardware-benchmarks"></a>

## Hardware Benchmarks

Brim and five Windows AI quota utilities were measured across `3 × 60 s` unauthenticated cold-idle runs at `500 ms` intervals (`353–355` samples per target after a `15 s` warmup) on `Windows 11 Pro Build 26200` (`AMD Ryzen 7 9700X`, `31.1 GB RAM`). Each sample tracks the **full recursive Win32 process tree**, including spawned `msedgewebview2.exe` subprocesses alongside the root binary.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./.github/readme/bench-memory-dark.svg" />
    <img src="./.github/readme/bench-memory-light.svg" width="100%" alt="Windows x64 idle RAM comparison (Private Working Set and Private Commit) across AI coding quota monitors" />
  </picture>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./.github/readme/bench-footprint-dark.svg" />
    <img src="./.github/readme/bench-footprint-light.svg" width="100%" alt="Windows x64 installed disk footprint, process tree count, and steady-state idle CPU comparison" />
  </picture>
</p>

| App | Stack | Providers | Idle RAM (Priv WS) | Private Commit | Idle CPU (60s) | Download / Disk | Procs / Threads / Handles |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| **Brim (Collapsed Idle)** `v0.3.0` | `Rust + Win32 Direct2D / DirectWrite` | `15` | `10.52 MB` | `19.37 MB` | `0.000%` | `2.60 MB / 5.38 MB` | `1 / 17 / 218` |
| **Brim (Expanded Active)** `v0.3.0` | `Rust + Win32 Direct2D / DirectWrite` | `15` | `11.55 MB` | `22.01 MB` | `0.000%` | `2.60 MB / 5.38 MB` | `1 / 19 / 217` |
| [Quota Usage Monitor](https://github.com/rozsazoltan/quota-usage-monitor) `v2026.10.2` | `Rust + Win32 / WinUI 3` | `7` | `2.13 MB` | `3.02 MB` | `0.003%` | `24.51 MB / 24.51 MB` | `1 / 10 / 276` |
| [Claude Account Switcher](https://github.com/SnlperStripes/claude-account-switcher) `v0.7.0` | `Go Native Tray` | `1 (Claude)` | `2.64 MB` | `46.25 MB` | `0.000%` | `7.71 MB / 7.71 MB` | `1 / 7 / 178` |
| [CodexBar for Windows](https://github.com/dontcallmejames/CodexBar-Windows) `v0.25.8` | `C# / .NET + WinUI 3` | `5` | `30.36 MB` | `85.79 MB` | `0.008%` | `66.03 MB / 167.39 MB` | `1 / 58 / 947` |
| [Costats](https://github.com/fmdz387/costats) `v1.4.6` | `C# / .NET 10 WPF` | `3` | `111.45 MB` | `130.57 MB` | `0.005%` | `57.90 MB / 63.35 MB` | `1 / 22 / 784` |
| [Win-CodexBar](https://github.com/nesszer/Win-CodexBar) `v0.70.0` | `Rust + Tauri 2 (WebView2)` | `100+` | `119.47 MB` | `242.47 MB` | `0.016%` | `39.13 MB / 39.13 MB` | `8 / 261 / 4,065` |

> **Why tray-only tools look smaller in working set:** `Quota Usage Monitor` (`2.13 MB` Private WS, `3.02 MB` Commit) and `Claude Account Switcher` (`2.64 MB` Private WS, single provider, `46.25 MB` Go commit) sit lighter in resident working set because both wait as tray-only processes with no visible UI surface rendered at idle (and `Quota Usage Monitor` loads system-shared WinUI libraries not counted in its binary size). Brim renders a full Direct2D + DirectWrite Liquid Glass UI across **15 providers** in `10.52 MB` Private WS when collapsed (`19.37 MB` Commit, `0.000%` median idle CPU) with a `5.38 MB` disk footprint (`4.5x` smaller than `Quota Usage Monitor` at `24.51 MB`, `11.4x` less working-set RAM and `12.5x` less private commit than `Win-CodexBar` Tauri 2/WebView2 at `119.47 MB` / `242.47 MB` across `8` processes). Medians above are rounded to `0.01 MB` (full `0.001 MB` bounds and per-run data are below).

<details>
<summary><strong>1. Test Rig, Sandbox Isolation &amp; Why Process-Tree Accounting Matters</strong></summary>

- **Test machine (`results-windows-x64.json`):** `Microsoft Windows 11 Pro` (Build `26200`, `64-bit`), `AMD Ryzen 7 9700X 8-Core Processor` (`8` physical cores, `16` logical threads), `31.1 GB` RAM, `AMD Radeon(TM) Graphics`.
- **Per-run sandbox isolation:** Targets execute serially (`3` trials each: `15 s` warmup + `60 s` sampling at `500 ms` intervals = `117–119` samples per run, `353–355` pooled samples per target). Before each trial, [`bench-windows.ps1`](./benchmarks/bench-windows.ps1) creates a clean folder keyed by `bench-<slug>-r<run>-<rand>` and isolates `USERPROFILE`, `APPDATA`, `LOCALAPPDATA`, `HOME`, `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `WEBVIEW2_USER_DATA_FOLDER`, `BRIM_DATA_DIR`, `DOTNET_BUNDLE_EXTRACT_BASE_DIR`, `TEMP`, and `TMP` so apps hold an unauthenticated cold-idle state without touching host tokens or reusing caches. For `Brim (Collapsed Idle)`, the harness posts `VK_ESCAPE` (`0x1B`) around `3.5 s` after launch and asserts the `412x536` to `172x28` window collapse across all 3 trials.
- **Why full process-tree accounting matters:** Reading only the initial root PID ignores child helpers spawned by webview shells (`msedgewebview2.exe` GPU, network, storage, and renderer processes). On every `500 ms` poll, the harness matches the root PID, staged-directory executables, and processes whose command line contains the run-unique profile marker, recursively traverses `Win32_Process.ParentProcessId`, and excludes PowerShell runner and terminal ancestors (`Get-RunnerAncestorPids`).
- **Candidate screening exclusions:** `wojtekmaj/ai-usage` exited on startup (`-1073741189`) before completing warmup. `ap08960695/ai-usage-tracker` (Electron) left its renderer deferred in the unauthenticated headless sandbox and was excluded rather than reporting host-only figures.

</details>

<details>
<summary><strong>2. Raw 3-Run Breakdown (Min / Median / P95 / Max) &amp; Tested Binary SHA-256 Manifest</strong></summary>

#### Pooled Summary (`3` Runs Combined, Exact `0.001 MB`)

| Target | Samples | Priv WS Min / Med / P95 / Max (MB) | Priv Commit Min / Med / P95 / Max (MB) | Total WS Med (MB) | Idle CPU Med / Max (%) | Startup CPU Med (ms) | Procs / Threads (Max) / Handles (Max) |
| --- | ---: | --- | --- | ---: | --- | ---: | --- |
| **Brim (Collapsed Idle)** | `355` | `9.477` / `10.523` / `10.691` / `10.691` | `17.469` / `19.367` / `19.668` / `19.668` | `29.441` | `0.000` / `0.000` | `500.000` | `1` / `17` (`19`) / `218` (`219`) |
| **Brim (Expanded Active)** | `354` | `10.637` / `11.547` / `12.051` / `12.051` | `19.246` / `22.012` / `22.348` / `22.348` | `31.154` | `0.000` / `0.002` | `328.125` | `1` / `19` (`20`) / `217` (`217`) |
| Quota Usage Monitor | `355` | `2.074` / `2.125` / `2.215` / `2.230` | `2.840` / `3.020` / `3.207` / `3.250` | `17.461` | `0.003` / `0.008` | `62.500` | `1` / `10` (`12`) / `276` (`278`) |
| Claude Account Switcher | `355` | `2.473` / `2.637` / `2.691` / `2.691` | `46.105` / `46.246` / `46.594` / `46.594` | `12.965` | `0.000` / `0.000` | `15.625` | `1` / `7` (`10`) / `178` (`180`) |
| CodexBar for Windows | `354` | `29.434` / `30.359` / `31.086` / `31.129` | `84.121` / `85.793` / `85.996` / `86.020` | `121.391` | `0.008` / `0.008` | `390.625` | `1` / `58` (`60`) / `947` (`954`) |
| Costats | `353` | `95.918` / `111.445` / `112.195` / `112.305` | `114.621` / `130.566` / `131.203` / `131.355` | `245.980` | `0.005` / `0.007` | `1421.875` | `1` / `22` (`25`) / `784` (`794`) |
| Win-CodexBar | `354` | `117.551` / `119.465` / `120.094` / `120.996` | `236.949` / `242.473` / `243.715` / `245.594` | `497.027` | `0.016` / `0.028` | `2875.000` | `8` / `261` (`267`) / `4065` (`4091`) |

#### Per-Run Telemetry (`21` Individual Trials)

| Target | Run | Samples | Wall (ms) | Startup / Steady CPU (ms) | Idle CPU (%) | Priv WS Min / Med / P95 / Max (MB) | Priv Commit Min / Med / P95 / Max (MB) | Procs / Thr / Hdl |
| --- | ---: | ---: | ---: | ---: | ---: | --- | --- | ---: |
| **Brim (Collapsed Idle)** | `1` | `118` | `60034.0` | `625.00` / `0.00` | `0.0000` | `10.668` / `10.684` / `10.691` / `10.691` | `19.340` / `19.367` / `19.375` / `19.375` | `1` / `17` / `218` |
| **Brim (Collapsed Idle)** | `2` | `119` | `60434.4` | `328.12` / `0.00` | `0.0000` | `9.477` / `9.496` / `9.527` / `9.527` | `17.469` / `17.500` / `17.559` / `17.559` | `1` / `17` / `218` |
| **Brim (Collapsed Idle)** | `3` | `118` | `60095.9` | `500.00` / `0.00` | `0.0000` | `10.512` / `10.523` / `10.527` / `10.527` | `19.641` / `19.664` / `19.668` / `19.668` | `1` / `19` / `218` |
| **Brim (Expanded Active)** | `1` | `118` | `60049.7` | `328.12` / `0.00` | `0.0000` | `12.031` / `12.047` / `12.051` / `12.051` | `21.984` / `22.012` / `22.016` / `22.016` | `1` / `19` / `217` |
| **Brim (Expanded Active)** | `2` | `118` | `60389.2` | `609.38` / `15.62` | `0.0016` | `10.637` / `10.652` / `10.656` / `10.656` | `19.246` / `19.273` / `19.277` / `19.277` | `1` / `16` / `217` |
| **Brim (Expanded Active)** | `3` | `118` | `60074.5` | `218.75` / `0.00` | `0.0000` | `11.531` / `11.547` / `11.551` / `11.551` | `22.316` / `22.344` / `22.348` / `22.348` | `1` / `20` / `217` |
| Quota Usage Monitor | `1` | `118` | `60132.2` | `62.50` / `31.25` | `0.0032` | `2.074` / `2.117` / `2.125` / `2.141` | `2.902` / `3.049` / `3.094` / `3.137` | `1` / `10.5` / `276` |
| Quota Usage Monitor | `2` | `118` | `60021.5` | `93.75` / `78.12` | `0.0081` | `2.074` / `2.109` / `2.121` / `2.121` | `2.840` / `2.914` / `2.926` / `2.926` | `1` / `10` / `276` |
| Quota Usage Monitor | `3` | `119` | `60495.7` | `46.88` / `15.62` | `0.0016` | `2.168` / `2.203` / `2.215` / `2.230` | `3.020` / `3.121` / `3.207` / `3.250` | `1` / `10` / `276` |
| Claude Account Switcher | `1` | `119` | `60479.7` | `31.25` / `0.00` | `0.0000` | `2.637` / `2.637` / `2.684` / `2.684` | `46.246` / `46.246` / `46.340` / `46.340` | `1` / `7` / `178` |
| Claude Account Switcher | `2` | `118` | `60078.1` | `0.00` / `0.00` | `0.0000` | `2.473` / `2.488` / `2.520` / `2.520` | `46.105` / `46.137` / `46.199` / `46.199` | `1` / `7` / `174` |
| Claude Account Switcher | `3` | `118` | `60023.4` | `15.62` / `0.00` | `0.0000` | `2.645` / `2.645` / `2.691` / `2.691` | `46.500` / `46.500` / `46.594` / `46.594` | `1` / `7` / `180` |
| CodexBar for Windows | `1` | `118` | `60069.2` | `468.75` / `78.12` | `0.0081` | `29.434` / `29.520` / `29.539` / `29.770` | `84.121` / `84.293` / `84.348` / `84.348` | `1` / `58` / `952` |
| CodexBar for Windows | `2` | `118` | `60111.6` | `375.00` / `46.88` | `0.0049` | `30.270` / `30.359` / `30.609` / `30.609` | `85.766` / `85.941` / `85.996` / `85.996` | `1` / `58` / `939` |
| CodexBar for Windows | `3` | `118` | `60038.7` | `390.62` / `78.12` | `0.0081` | `30.672` / `31.086` / `31.129` / `31.129` | `85.219` / `85.922` / `86.020` / `86.020` | `1` / `58` / `947` |
| Costats | `1` | `118` | `60023.3` | `1421.88` / `46.88` | `0.0049` | `112.109` / `112.172` / `112.305` / `112.305` | `131.020` / `131.148` / `131.355` / `131.355` | `1` / `22` / `785` |
| Costats | `2` | `117` | `60090.0` | `1609.38` / `15.62` | `0.0016` | `111.402` / `111.445` / `111.551` / `111.551` | `130.445` / `130.566` / `130.777` / `130.777` | `1` / `22` / `784` |
| Costats | `3` | `118` | `60059.9` | `984.38` / `62.50` | `0.0065` | `95.918` / `95.980` / `96.109` / `96.109` | `114.621` / `114.746` / `114.949` / `114.949` | `1` / `21` / `784` |
| Win-CodexBar | `1` | `118` | `60066.2` | `3171.88` / `156.25` | `0.0163` | `117.551` / `119.465` / `119.602` / `120.590` | `240.316` / `242.473` / `243.453` / `244.441` | `8` / `261` / `4088` |
| Win-CodexBar | `2` | `118` | `60079.9` | `2859.38` / `265.62` | `0.0276` | `118.059` / `120.045` / `120.094` / `120.996` | `236.949` / `239.371` / `240.508` / `241.547` | `8` / `259` / `4064` |
| Win-CodexBar | `3` | `118` | `60057.3` | `2875.00` / `93.75` | `0.0098` | `117.602` / `119.301` / `119.562` / `120.582` | `241.750` / `243.631` / `243.719` / `245.594` | `8` / `260` / `4076` |

#### Tested Binary SHA-256 Manifest

| App | Version | Asset Filename | Download Size | Installed Size (Files) | SHA-256 |
| --- | --- | --- | ---: | ---: | --- |
| [Brim](https://github.com/Gariqz/brim/releases/download/v0.3.0/Brim-Windows-x64.zip) | `v0.3.0` | `Brim-Windows-x64.zip` | `2,727,369 B` (`2.60 MB`) | `5,640,310 B` (`5.38 MB`, `5`) | `10142f79d68861938df9caee266004ee0443d49be63e9b8bcb9f94b8eeb64194` |
| [Quota Usage Monitor](https://github.com/rozsazoltan/quota-usage-monitor/releases/download/v2026.10.2/quota-usage.exe) | `v2026.10.2` | `quota-usage.exe` | `25,703,424 B` (`24.51 MB`) | `25,703,424 B` (`24.51 MB`, `1`) | `e93911e49f80b02d7f1e4a64eaace8c82dd1c00f05498b281f86d49d658562ca` |
| [Claude Account Switcher](https://github.com/SnlperStripes/claude-account-switcher/releases/download/v0.7.0/claude-account-switcher-windows-amd64.exe) | `v0.7.0` | `claude-account-switcher-windows-amd64.exe` | `8,079,872 B` (`7.71 MB`) | `8,079,872 B` (`7.71 MB`, `1`) | `890931971c6f13ae520a14419531173736a1edc861bbd42d7a8291ac26f71bee` |
| [CodexBar for Windows](https://github.com/dontcallmejames/CodexBar-Windows/releases/download/v0.25.8/CodexBar-Windows-0.25.8-win-x64.zip) | `v0.25.8` | `CodexBar-Windows-0.25.8-win-x64.zip` | `69,232,503 B` (`66.03 MB`) | `175,521,035 B` (`167.39 MB`, `459`) | `d296f2597c9a800f4d71350605d2ba67d6e92526a51646bf3f1bea71a1c11e00` |
| [Costats](https://github.com/fmdz387/costats/releases/download/v1.4.6/costats-win-x64-v1.4.6.zip) | `v1.4.6` | `costats-win-x64-v1.4.6.zip` | `60,709,163 B` (`57.90 MB`) | `66,428,575 B` (`63.35 MB`, `4`) | `c2e3f887a25a8f5693ad39eeb0d1b3f359dbcb10075a0d1b12bf097b7df83f92` |
| [Win-CodexBar](https://github.com/nesszer/Win-CodexBar/releases/download/v0.70.0/CodexBar-0.70.0-portable.exe) | `v0.70.0` | `CodexBar-0.70.0-portable.exe` | `41,027,584 B` (`39.13 MB`) | `41,028,507 B` (`39.13 MB`, `23`) | `6607fa34a68b1aea0bbcf810871a71debca628e95df1c8068a14b45510c54454` |

Raw machine-readable dataset: [`benchmarks/results-windows-x64.json`](./benchmarks/results-windows-x64.json) · Full protocol: [`benchmarks/METHODOLOGY.md`](./benchmarks/METHODOLOGY.md).

</details>

<details>
<summary><strong>3. macOS-Only Ecosystem Reference (Published Release Footprint &amp; Architecture)</strong></summary>

These four utilities target macOS only and do not ship Windows x64 binaries, so no Windows runtime metrics are reported or extrapolated for them. Only published release artifact sizes and platform notes appear below alongside Brim's macOS architecture (`BrimMac` `NSPanel` SwiftUI + AppKit over the `brim-cli` Rust core, packaged as `Brim-macOS-Universal.dmg`).

| App | Version | Platform Architecture | Published Release Asset | Download Size |
| --- | --- | --- | --- | ---: |
| [`steipete/CodexBar`](https://github.com/steipete/CodexBar) | `v0.86.0` | macOS-only Universal menu bar app | Universal `.zip` | `85.69 MB` |
| [`robinebers/openusage`](https://github.com/robinebers/openusage) | `v0.8.1` | macOS-only menu bar app | `.dmg` | `19.25 MB` |
| [`hamed-elfayome/Claude-Usage-Tracker`](https://github.com/hamed-elfayome/Claude-Usage-Tracker) | `v3.4.0` | macOS-only menu bar app | `.zip` | `8.93 MB` |
| [`burakgon/ai-usage-menubar`](https://github.com/burakgon/ai-usage-menubar) | `v0.6.0` | macOS-only menu bar app | `.dmg` | `4.45 MB` |

</details>

<details>
<summary><strong>4. Reproduce Locally (<code>.\benchmarks\bench-windows.ps1</code>)</strong></summary>

Run the Windows benchmark harness from the repository root in PowerShell (`5.1` or `7+`):

```powershell
.\benchmarks\bench-windows.ps1 -FetchMissing -CleanupSandbox
```

The script downloads missing upstream release assets into `%TEMP%\brim-bench-sandbox\downloads`, verifies each file against the SHA-256 digests in [`benchmarks/bench-targets.json`](./benchmarks/bench-targets.json), executes all `7` targets serially (`3 × 60 s` cold-idle runs after `15 s` warmup at `500 ms` intervals), writes [`benchmarks/results-windows-x64.json`](./benchmarks/results-windows-x64.json), and removes the temporary sandbox folder. See [`benchmarks/METHODOLOGY.md`](./benchmarks/METHODOLOGY.md) for metric formulas, kernel timer tick quantization (`15.625 ms`), exclusions, and optional script flags.

</details>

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

> Interactive 3D web preview and provider explorer: [brim-bg9.pages.dev](https://brim-bg9.pages.dev) · Hosted documentation: [brim-bg9.pages.dev/docs](https://brim-bg9.pages.dev/docs).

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

- **Website &amp; Docs:** Live web preview at [brim-bg9.pages.dev](https://brim-bg9.pages.dev) and documentation at [brim-bg9.pages.dev/docs](https://brim-bg9.pages.dev/docs).
- **License:** Licensed under the [MIT License](./LICENSE) — Copyright (c) 2026 Ghassan Ariq M. (Gariqz).
- **Third-Party Attributions:** See [`NOTICE`](./NOTICE) and [`assets/logos/ATTRIBUTION.md`](./assets/logos/ATTRIBUTION.md) (`burakgon/ai-usage-menubar`, `robinebers/openusage`, and `unslop` CC BY 4.0 by Damir Sokolovsky).
