# Windows x64 Benchmark Methodology

This document records the measurement setup, telemetry definitions, candidate screening, and raw per-run data behind [`results-windows-x64.json`](./results-windows-x64.json) (generated `2026-12-09T16:06:51Z`, schema version `1`).

All measurements come from [`bench-windows.ps1`](./bench-windows.ps1) running against the release artifacts declared in [`bench-targets.json`](./bench-targets.json).

## Test Hardware and OS

| Property | Value |
| --- | --- |
| Operating System | `Microsoft Windows 11 Pro` (Build `26200`, `64-bit`) |
| Processor | `AMD Ryzen 7 9700X 8-Core Processor` (`8` physical cores, `16` logical threads) |
| System Memory | `31.1 GB` (`TotalVisibleMemorySize`) |
| GPU | `AMD Radeon(TM) Graphics` |

## Measurement Protocol

Each target runs serially for `3` cold-idle trials with no concurrent benchmark targets active:

1. **Artifact staging and integrity verification:** Assets are downloaded from their upstream GitHub Releases and verified against their expected SHA-256 digests (`Get-FileHash -Algorithm SHA256`). Installed disk footprint (`installed_bytes` and `file_count`) sums every file inside the extracted application folder (`Get-ChildItem -Recurse -File`).
2. **Per-run sandbox isolation:** Before each run, [`bench-windows.ps1`](./bench-windows.ps1) creates an empty directory keyed by a unique marker (`bench-<slug>-r<run>-<rand>`) and assigns isolated environment variables:
   `USERPROFILE`, `APPDATA`, `LOCALAPPDATA`, `HOME`, `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `WEBVIEW2_USER_DATA_FOLDER`, `BRIM_DATA_DIR`, `DOTNET_BUNDLE_EXTRACT_BASE_DIR`, `TEMP`, and `TMP`.
   This keeps all runs in an unauthenticated cold-idle state, blocks cross-run cache reuse, and prevents applications from reading live user credentials on the host.
3. **Warmup window (`15 s` at `500 ms` polling):** The executable starts from its staged directory with `UseShellExecute = $false`. During warmup, the harness records the maximum `TotalProcessorTime` observed per PID (`warmupCpuMax`) so short-lived child processes that exit before second `15` are still counted in `startup_cpu_ms`.
4. **Brim collapsed notch check (`brim-collapsed`):** Around `3.5 s` after launch (after the startup splash finishes), the harness locates the top-level window matching class `BrimWindowClass` for the target root PID, sends `WM_KEYDOWN` and `WM_KEYUP` for `VK_ESCAPE` (`0x1B`) via `PostMessageW`, waits `450 ms`, and asserts the window geometry change via `GetWindowRect`. All three `brim-collapsed` runs transitioned from `412x536` to `172x28`.
5. **Steady-state sampling (`60 s` at `500 ms` polling):** At the `15 s` mark, the harness records per-PID CPU baselines (`cpuBaseline`). Over the following `60 s` (`117` to `119` samples per run; `353` to `355` samples pooled per target), `Sample-ProcessTree` polls memory, thread, handle, and CPU counters at `500 ms` cadence.
6. **Teardown:** After the `60 s` window, every tracked PID in the target process tree is terminated via `Stop-Process -Force`, followed by a `2 s` cooldown and recursive deletion of the run profile directory.

## Recursive Process-Tree Accounting

Measuring only the initial root PID undercounts multi-process shells such as Tauri 2 / WebView2 (`msedgewebview2.exe` GPU, network, storage, and renderer processes). At every `500 ms` sample, `Get-TrackedProcessIds` builds the full target tree:

- **Harness exclusion (`Get-RunnerAncestorPids`):** Walks up to `24` `ParentProcessId` links from the PowerShell runner `$PID` so the runner, terminal, and host environment are never attributed to a target.
- **Seed discovery:** Matches `RootPid`, any running process whose `ExecutablePath` begins with the target's staged `$AppDir`, and any process whose `CommandLine` contains the run-unique `$ProfileMarker` (catching detached WebView2 helper processes spawned under `WEBVIEW2_USER_DATA_FOLDER`).
- **Recursive descendant closure:** Performs breadth-first traversal over `Win32_Process.ParentProcessId` from all seed PIDs to capture every child and grandchild process.

## Metric Definitions and Formulas

Byte values from Windows CIM counters are converted to MiB (`bytes / 1,048,576`) during sampling and rounded to `3` decimal places in summary statistics (`2` decimal places for download and installed MiB). Tables below and in [`README.md`](../README.md#hardware-benchmarks) label binary MiB values as `MB` to match the JSON field names (`*_mb`) and Windows Task Manager.

- **Private Working Set (`priv_ws_mb`):** Sum of `Win32_PerfRawData_PerfProc_Process.WorkingSetPrivate` across the tracked tree. Counts resident physical pages private to those processes (excluding shared system DLL pages). This is the primary idle RAM metric in the README comparison.
- **Private Commit (`priv_commit_mb`):** Sum of `Win32_PerfRawData_PerfProc_Process.PrivateBytes` across the tracked tree. Counts committed virtual memory backed by physical RAM or the pagefile, including reserved heap arenas (Go runtime reservations, .NET GC heaps, WebView2 renderer heaps).
- **Total Working Set (`total_ws_mb`):** Sum of `Win32_PerfRawData_PerfProc_Process.WorkingSet` across the tracked tree. Includes shared OS pages alongside private pages; in multi-process trees, identical system DLL mappings can be counted once per process.
- **Threads and Handles:** Sum of `ThreadCount` and `HandleCount` across all PIDs in the tracked tree at each sample.
- **Startup CPU (`startup_cpu_ms`):** Sum of `warmupCpuMax[pid]` across all PIDs observed during the `15 s` warmup and at the `t = 15 s` baseline snapshot.
- **Steady-State Idle CPU (`idle_cpu_pct`):** During the `60 s` sample window (`wallMs` elapsed via `System.Diagnostics.Stopwatch`), the harness tracks `cpuSteadyMax[pid]` (using `0` as the baseline for any child spawned after `t = 15 s`) and computes:

  ```text
  steadyDeltaCpuMs = sum_k max(0, cpuSteadyMax[k] - cpuBaseline[k])
  idle_cpu_pct     = (steadyDeltaCpuMs / (wallMs * logicalCores)) * 100.0
  ```

  With `logicalCores = 16` and `wallMs ~ 60,000 ms`, a single `15.625 ms` Windows kernel timer tick inside the 60-second window yields `15.625 / (60000 * 16) * 100 = 0.0016%`, matching the discrete tick increments (`0.0016%`, `0.0032%`, `0.0049%`, `0.0081%`) observed in the raw data.
- **Percentiles (`summary` and per-run stats):** `Get-Percentile` sorts pooled samples ascending and linearly interpolates at `rank = (Pct / 100.0) * (N - 1)` for `Pct = 50` (median) and `Pct = 95` (P95).

## Candidate Screening and Exclusions

Only candidates that launched cleanly and held a representative steady-state runtime inside the isolated sandbox were included in [`results-windows-x64.json`](./results-windows-x64.json):

- **`wojtekmaj/ai-usage` (excluded):** Failed during smoke testing immediately after launch with exit code `-1073741189`, leaving `0` active processes before the `15 s` warmup completed.
- **`ap08960695/ai-usage-tracker` (excluded):** Electron application whose renderer process remained deferred inside the unauthenticated headless sandbox. Reporting only the main host shell without an active renderer would have understated real memory and process overhead, so it was excluded instead of reporting incomplete numbers.
- **macOS-only utilities (separate reference only):** macOS-only menu bar utilities (`steipete/CodexBar` `v0.86.0` `85.69 MB` universal zip, `robinebers/openusage` `v0.8.1` `19.25 MB` DMG, `hamed-elfayome/Claude-Usage-Tracker` `v3.4.0` `8.93 MB` zip, and `burakgon/ai-usage-menubar` `v0.6.0` `4.45 MB` DMG) target macOS exclusively and do not run on Windows x64. They appear only in the [README macOS ecosystem reference](../README.md#hardware-benchmarks) with published package sizes rather than simulated Windows telemetry.

## Tested Binary Manifest and SHA-256 Digests

| Target | Version | Asset Filename | Download Size | Installed Size (Files) | SHA-256 Digest |
| --- | --- | --- | ---: | ---: | --- |
| [Brim](https://github.com/Gariqz/brim/releases/download/v0.3.0/Brim-Windows-x64.zip) | `v0.3.0` | `Brim-Windows-x64.zip` | `2,727,369 B` (`2.60 MB`) | `5,640,310 B` (`5.38 MB`, `5`) | `10142f79d68861938df9caee266004ee0443d49be63e9b8bcb9f94b8eeb64194` |
| [Claude Account Switcher](https://github.com/SnlperStripes/claude-account-switcher/releases/download/v0.7.0/claude-account-switcher-windows-amd64.exe) | `v0.7.0` | `claude-account-switcher-windows-amd64.exe` | `8,079,872 B` (`7.71 MB`) | `8,079,872 B` (`7.71 MB`, `1`) | `890931971c6f13ae520a14419531173736a1edc861bbd42d7a8291ac26f71bee` |
| [Quota Usage Monitor](https://github.com/rozsazoltan/quota-usage-monitor/releases/download/v2026.10.2/quota-usage.exe) | `v2026.10.2` | `quota-usage.exe` | `25,703,424 B` (`24.51 MB`) | `25,703,424 B` (`24.51 MB`, `1`) | `e93911e49f80b02d7f1e4a64eaace8c82dd1c00f05498b281f86d49d658562ca` |
| [CodexBar for Windows](https://github.com/dontcallmejames/CodexBar-Windows/releases/download/v0.25.8/CodexBar-Windows-0.25.8-win-x64.zip) | `v0.25.8` | `CodexBar-Windows-0.25.8-win-x64.zip` | `69,232,503 B` (`66.03 MB`) | `175,521,035 B` (`167.39 MB`, `459`) | `d296f2597c9a800f4d71350605d2ba67d6e92526a51646bf3f1bea71a1c11e00` |
| [Costats](https://github.com/fmdz387/costats/releases/download/v1.4.6/costats-win-x64-v1.4.6.zip) | `v1.4.6` | `costats-win-x64-v1.4.6.zip` | `60,709,163 B` (`57.90 MB`) | `66,428,575 B` (`63.35 MB`, `4`) | `c2e3f887a25a8f5693ad39eeb0d1b3f359dbcb10075a0d1b12bf097b7df83f92` |
| [Win-CodexBar](https://github.com/nesszer/Win-CodexBar/releases/download/v0.70.0/CodexBar-0.70.0-portable.exe) | `v0.70.0` | `CodexBar-0.70.0-portable.exe` | `41,027,584 B` (`39.13 MB`) | `41,028,507 B` (`39.13 MB`, `23`) | `6607fa34a68b1aea0bbcf810871a71debca628e95df1c8068a14b45510c54454` |

Note: `Brim-Windows-x64.zip` is tested under two configurations (`brim-collapsed` and `brim-expanded`) from the same binary archive (`5` files: `brim.exe`, `brim-cli.exe`, `README.md`, `LICENSE`, `NOTICE`).

## Pooled Summary Telemetry (All 3 Runs)

| Target | Samples | Priv WS Min / Med / P95 / Max (MB) | Priv Commit Min / Med / P95 / Max (MB) | Total WS Med (MB) | Idle CPU Med / Max (%) | Startup CPU Med (ms) | Procs Med | Threads Med (Max) | Handles Med (Max) |
| --- | ---: | --- | --- | ---: | --- | ---: | ---: | --- | --- |
| **Brim (Collapsed Idle)** | `355` | `9.477` / `10.523` / `10.691` / `10.691` | `17.469` / `19.367` / `19.668` / `19.668` | `29.441` | `0.000` / `0.000` | `500.000` | `1` | `17` (`19`) | `218` (`219`) |
| **Brim (Expanded Active)** | `354` | `10.637` / `11.547` / `12.051` / `12.051` | `19.246` / `22.012` / `22.348` / `22.348` | `31.154` | `0.000` / `0.002` | `328.125` | `1` | `19` (`20`) | `217` (`217`) |
| Claude Account Switcher | `355` | `2.473` / `2.637` / `2.691` / `2.691` | `46.105` / `46.246` / `46.594` / `46.594` | `12.965` | `0.000` / `0.000` | `15.625` | `1` | `7` (`10`) | `178` (`180`) |
| Quota Usage Monitor | `355` | `2.074` / `2.125` / `2.215` / `2.230` | `2.840` / `3.020` / `3.207` / `3.250` | `17.461` | `0.003` / `0.008` | `62.500` | `1` | `10` (`12`) | `276` (`278`) |
| CodexBar for Windows | `354` | `29.434` / `30.359` / `31.086` / `31.129` | `84.121` / `85.793` / `85.996` / `86.020` | `121.391` | `0.008` / `0.008` | `390.625` | `1` | `58` (`60`) | `947` (`954`) |
| Costats | `353` | `95.918` / `111.445` / `112.195` / `112.305` | `114.621` / `130.566` / `131.203` / `131.355` | `245.980` | `0.005` / `0.007` | `1421.875` | `1` | `22` (`25`) | `784` (`794`) |
| Win-CodexBar | `354` | `117.551` / `119.465` / `120.094` / `120.996` | `236.949` / `242.473` / `243.715` / `245.594` | `497.027` | `0.016` / `0.028` | `2875.000` | `8` | `261` (`267`) | `4065` (`4091`) |

## Per-Run Raw Telemetry

| Target | Run | Samples | Wall (ms) | Collapse | Startup CPU (ms) | Steady CPU (ms) | Idle CPU (%) | Priv WS Min / Med / P95 / Max (MB) | Priv Commit Min / Med / P95 / Max (MB) | Procs Med / Max | Threads Med | Handles Med |
| --- | ---: | ---: | ---: | --- | ---: | ---: | ---: | --- | --- | --- | ---: | ---: |
| **Brim (Collapsed Idle)** | `1` | `118` | `60034.0` | `412x536->172x28` | `625.00` | `0.00` | `0.0000` | `10.668` / `10.684` / `10.691` / `10.691` | `19.340` / `19.367` / `19.375` / `19.375` | `1` / `1` | `17` | `218` |
| **Brim (Collapsed Idle)** | `2` | `119` | `60434.4` | `412x536->172x28` | `328.12` | `0.00` | `0.0000` | `9.477` / `9.496` / `9.527` / `9.527` | `17.469` / `17.500` / `17.559` / `17.559` | `1` / `1` | `17` | `218` |
| **Brim (Collapsed Idle)** | `3` | `118` | `60095.9` | `412x536->172x28` | `500.00` | `0.00` | `0.0000` | `10.512` / `10.523` / `10.527` / `10.527` | `19.641` / `19.664` / `19.668` / `19.668` | `1` / `1` | `19` | `218` |
| **Brim (Expanded Active)** | `1` | `118` | `60049.7` | `-` | `328.12` | `0.00` | `0.0000` | `12.031` / `12.047` / `12.051` / `12.051` | `21.984` / `22.012` / `22.016` / `22.016` | `1` / `1` | `19` | `217` |
| **Brim (Expanded Active)** | `2` | `118` | `60389.2` | `-` | `609.38` | `15.62` | `0.0016` | `10.637` / `10.652` / `10.656` / `10.656` | `19.246` / `19.273` / `19.277` / `19.277` | `1` / `1` | `16` | `217` |
| **Brim (Expanded Active)** | `3` | `118` | `60074.5` | `-` | `218.75` | `0.00` | `0.0000` | `11.531` / `11.547` / `11.551` / `11.551` | `22.316` / `22.344` / `22.348` / `22.348` | `1` / `1` | `20` | `217` |
| Claude Account Switcher | `1` | `119` | `60479.7` | `-` | `31.25` | `0.00` | `0.0000` | `2.637` / `2.637` / `2.684` / `2.684` | `46.246` / `46.246` / `46.340` / `46.340` | `1` / `1` | `7` | `178` |
| Claude Account Switcher | `2` | `118` | `60078.1` | `-` | `0.00` | `0.00` | `0.0000` | `2.473` / `2.488` / `2.520` / `2.520` | `46.105` / `46.137` / `46.199` / `46.199` | `1` / `1` | `7` | `174` |
| Claude Account Switcher | `3` | `118` | `60023.4` | `-` | `15.62` | `0.00` | `0.0000` | `2.645` / `2.645` / `2.691` / `2.691` | `46.500` / `46.500` / `46.594` / `46.594` | `1` / `1` | `7` | `180` |
| Quota Usage Monitor | `1` | `118` | `60132.2` | `-` | `62.50` | `31.25` | `0.0032` | `2.074` / `2.117` / `2.125` / `2.141` | `2.902` / `3.049` / `3.094` / `3.137` | `1` / `1` | `10.5` | `276` |
| Quota Usage Monitor | `2` | `118` | `60021.5` | `-` | `93.75` | `78.12` | `0.0081` | `2.074` / `2.109` / `2.121` / `2.121` | `2.840` / `2.914` / `2.926` / `2.926` | `1` / `1` | `10` | `276` |
| Quota Usage Monitor | `3` | `119` | `60495.7` | `-` | `46.88` | `15.62` | `0.0016` | `2.168` / `2.203` / `2.215` / `2.230` | `3.020` / `3.121` / `3.207` / `3.250` | `1` / `1` | `10` | `276` |
| CodexBar for Windows | `1` | `118` | `60069.2` | `-` | `468.75` | `78.12` | `0.0081` | `29.434` / `29.520` / `29.539` / `29.770` | `84.121` / `84.293` / `84.348` / `84.348` | `1` / `1` | `58` | `952` |
| CodexBar for Windows | `2` | `118` | `60111.6` | `-` | `375.00` | `46.88` | `0.0049` | `30.270` / `30.359` / `30.609` / `30.609` | `85.766` / `85.941` / `85.996` / `85.996` | `1` / `1` | `58` | `939` |
| CodexBar for Windows | `3` | `118` | `60038.7` | `-` | `390.62` | `78.12` | `0.0081` | `30.672` / `31.086` / `31.129` / `31.129` | `85.219` / `85.922` / `86.020` / `86.020` | `1` / `1` | `58` | `947` |
| Costats | `1` | `118` | `60023.3` | `-` | `1421.88` | `46.88` | `0.0049` | `112.109` / `112.172` / `112.305` / `112.305` | `131.020` / `131.148` / `131.355` / `131.355` | `1` / `1` | `22` | `785` |
| Costats | `2` | `117` | `60090.0` | `-` | `1609.38` | `15.62` | `0.0016` | `111.402` / `111.445` / `111.551` / `111.551` | `130.445` / `130.566` / `130.777` / `130.777` | `1` / `1` | `22` | `784` |
| Costats | `3` | `118` | `60059.9` | `-` | `984.38` | `62.50` | `0.0065` | `95.918` / `95.980` / `96.109` / `96.109` | `114.621` / `114.746` / `114.949` / `114.949` | `1` / `1` | `21` | `784` |
| Win-CodexBar | `1` | `118` | `60066.2` | `-` | `3171.88` | `156.25` | `0.0163` | `117.551` / `119.465` / `119.602` / `120.590` | `240.316` / `242.473` / `243.453` / `244.441` | `8` / `8` | `261` | `4088` |
| Win-CodexBar | `2` | `118` | `60079.9` | `-` | `2859.38` | `265.62` | `0.0276` | `118.059` / `120.045` / `120.094` / `120.996` | `236.949` / `239.371` / `240.508` / `241.547` | `8` / `8` | `259` | `4064` |
| Win-CodexBar | `3` | `118` | `60057.3` | `-` | `2875.00` | `93.75` | `0.0098` | `117.602` / `119.301` / `119.562` / `120.582` | `241.750` / `243.631` / `243.719` / `245.594` | `8` / `8` | `260` | `4076` |

## Limitations and Interpretation Notes

1. **Cold-idle vs authenticated refresh bursts:** All runs operate without signed-in OAuth sessions or local credentials so network TLS handshakes, JSON parsing, and third-party API latency do not skew steady-state comparisons. Authenticated refresh cycles (`1m` to `60m` configurable in Brim) will briefly allocate TLS/HTTP buffers during polling.
2. **Visible composited window vs tray-only cold idle:** Both `Brim (Collapsed Idle)` (`172x28` layered Direct2D window) and `Brim (Expanded Active)` (`412x536` multi-provider glass panel) maintain an active composited window during measurement. By contrast, `Quota Usage Monitor` (`2.13 MB` Private WS, `3.02 MB` Private Commit) and `Claude Account Switcher` (`2.64 MB` Private WS, `46.25 MB` Private Commit) idle as tray-only processes without a rendered UI surface open.
3. **Installed footprint vs shared Windows runtimes:** `installed_mb` counts only files inside each staged target directory. Apps using system-shared components (`msedgewebview2.exe` for `Win-CodexBar`, system WinUI/Windows App SDK libraries for `Quota Usage Monitor`) map external Windows components at runtime that do not appear in their `installed_mb` totals, whereas `CodexBar for Windows` (`167.39 MB`, `459` files) and `Costats` (`63.35 MB`) ship self-contained .NET dependencies inside their release archives.
4. **Cross-system scaling:** `idle_cpu_pct` normalizes against `16` logical threads and `WorkingSet` totals reflect Windows 11 Build `26200` with AMD Radeon Graphics drivers. Single-thread percentage and Direct2D / D3D11 memory driver allocations will vary across hardware configurations.

## Reproducing Locally

Run the harness from the repository root in PowerShell (`5.1` or `7+`):

```powershell
.\benchmarks\bench-windows.ps1 -FetchMissing -CleanupSandbox
```

The command downloads any missing GitHub release assets to `%TEMP%\brim-bench-sandbox\downloads`, verifies every SHA-256 hash against [`bench-targets.json`](./bench-targets.json), executes all `7` targets (`3 × 60 s` steady-state windows after `15 s` warmup), writes [`results-windows-x64.json`](./results-windows-x64.json), and removes the temporary sandbox directory.

Optional parameters exposed by [`bench-windows.ps1`](./bench-windows.ps1):

| Parameter | Default | Purpose |
| --- | --- | --- |
| `-Runs` | `3` | Number of cold-idle runs per target |
| `-WarmupSec` | `15` | Warmup duration before baseline capture |
| `-SampleSec` | `60` | Steady-state sampling duration per run |
| `-IntervalMs` | `500` | Polling cadence in milliseconds |
| `-SandboxRoot` | `%TEMP%\brim-bench-sandbox` | Override staging and isolated profile directory |
| `-OutJson` | `.\benchmarks\results-windows-x64.json` | Output JSON destination |
| `-FetchMissing` | `$false` | Download release assets if not already staged |
| `-CleanupSandbox` | `$false` | Delete `$SandboxRoot` after completion |

## Related Links

- Summary charts and cross-platform context: [`README.md` (`#hardware-benchmarks`)](../README.md#hardware-benchmarks)
- Machine-readable telemetry snapshot: [`results-windows-x64.json`](./results-windows-x64.json)
- Project site and docs: [brim-bg9.pages.dev](https://brim-bg9.pages.dev) · [brim-bg9.pages.dev/docs](https://brim-bg9.pages.dev/docs)
