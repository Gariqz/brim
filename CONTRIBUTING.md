# Contributing to Brim

Thank you for helping make **Brim** faster, sharper, and easier to use across Windows and macOS.

## Repository Layout

| Path | Purpose |
| --- | --- |
| `crates/brim-core` | Cross-platform quota engine, provider contracts, local auth discovery, encrypted store, and shared UI layout/theme/animation primitives |
| `crates/brim-cli` | Cross-platform CLI & JSON bridge (`snapshot`, `providers`, `config`, `doctor`, `version`) |
| `crates/brim-win` | Native Windows Win32 + WIC + Direct2D + DirectWrite Liquid Glass dynamic notch application (`brim.exe`) |
| `macos/` | Native SwiftUI + AppKit `NSPanel` macOS menu bar & notch client (`BrimMac`) |
| `assets/` | Brand SVG/ICO/RC assets and `64×64` white-alpha provider logo masks |
| `scripts/` | Installer, packaging, and logo rasterization scripts |
| `docs/` | Architecture and provider contract reference documentation |

## Prerequisites

### Windows (`x86_64-pc-windows-msvc`)
- [Rust toolchain](https://rustup.rs/) (`stable`) with `x86_64-pc-windows-msvc`
- Visual Studio C++ Build Tools (Desktop development with C++ + Windows 10/11 SDK)
- Node.js 20+ (optional, only needed when regenerating `assets/logos/*.png` via `scripts/generate-logos.mjs`)

### macOS (`arm64` / `x86_64`, macOS 13+)
- Xcode 15+ or Xcode Command Line Tools (`swift` 5.10+)
- [Rust toolchain](https://rustup.rs/) (`stable`) with `aarch64-apple-darwin` and `x86_64-apple-darwin` targets

## Building & Running Tests

### Windows PowerShell
```powershell
cargo test --workspace
cargo build --release --workspace

# Render all 8 deterministic Direct2D UI proofs
.\target\release\brim.exe --render-proof proofs-local

# Verify CLI provider registry & environment diagnostics
.\target\release\brim-cli.exe providers --json
.\target\release\brim-cli.exe doctor
```

### macOS
```bash
cargo test -p brim-core -p brim-cli
cargo build --release -p brim-cli

cd macos
swift test
swift build -c release
```

## Adding or Updating a Provider

1. **Register the Provider ID:**
   Add or inspect the variant in `crates/brim-core/src/model.rs` (`ProviderId`, `supported_windows()`, `subtitle_hint()`).
2. **Implement `UsageProvider`:**
   Create or edit `crates/brim-core/src/providers/<slug>.rs`, wire it in `crates/brim-core/src/providers/mod.rs` and `registry.rs`, and obey `RefreshManager` policies:
   - Never block indefinitely — use `crate::auth_discovery::http_agent()` timeouts.
   - On HTTP `429`, honor `Retry-After` via `parse_retry_after` and call `mgr.record_rate_limited(...)`.
   - On HTTP `401` / `403` / revoked tokens, call `mgr.record_auth_failure(...)` so cached data is cleared immediately.
   - On transient outages, call `mgr.record_transient_failure(...)` to preserve last-known-good windows as `FreshnessState::Stale`.
3. **Add Provider Artwork:**
   Place a `64×64` transparent white-alpha RGBA PNG mask at `assets/logos/<slug>.png` and its source SVG at `assets/logos/svg/<slug>.svg`, and record the source license in `assets/logos/ATTRIBUTION.md`.
4. **Add Unit Tests & Docs:**
   Include payload-parsing, missing-field, and error-mapping unit tests in the provider module, and document its Windows + macOS discovery paths and endpoint contract in [`docs/provider-contracts.md`](./docs/provider-contracts.md).

## Engineering & Craft Rules

- **Zero Secrets or Machine Paths:** Never commit API keys, OAuth client secrets, personal usernames, or local filesystem paths in code, tests, fixtures, or docs.
- **Zero Idle CPU & Focus-Safe Surfaces:** Never keep a 60 Hz timer running when animations are settled, and never steal foreground focus (`WS_EX_NOACTIVATE` / `MA_NOACTIVATE` on Windows; `.nonactivatingPanel` on macOS).
- **Proportional Tabular Numerals:** Keep quota percentages in proportional system sans with explicit tabular-figures (`tnum`) alignment — no monospace code fonts in UI labels.
- **Proof Verification:** When modifying Direct2D rendering or layout code, run `brim.exe --render-proof` and inspect all 8 generated PNGs before opening a pull request.

## Pull Request Checklist

- [ ] `cargo test --workspace` passes (Windows) or `cargo test -p brim-core -p brim-cli` + `swift test` pass (macOS)
- [ ] `brim-cli providers --json` outputs valid JSON for all providers
- [ ] Documentation (`README.md`, `docs/provider-contracts.md`, `docs/architecture.md`) updated if contracts or CLI flags changed
- [ ] No credentials, personal usernames, or local machine paths added
