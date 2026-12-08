# Brim — Design Spec & Tokens (macOS Tahoe Liquid Glass)

Derived from `unslop` (Damir Sokolovsky, `@heydamir`, CC BY 4.0) and aligned with [`burakgon/ai-usage-menubar`](https://github.com/burakgon/ai-usage-menubar) and [`robinebers/openusage`](https://github.com/robinebers/openusage).

## Brand Identity (`Brim`)

- **Name:** `Brim` ("filled to the brim" + anchored cleanly along the top brim of the screen).
- **Signature Mark (`assets/brand/brim-app-icon.svg`, `assets/brand/brim-mark.svg`, `assets/brand/brim.ico`):** Nocturnal macOS Tahoe Liquid Glass squircle (`56 px` corner radius on `256×256` canvas) with radial Apple Teal glass sheen (`#2AC4D6`), luminous directional rim, and three stepped vertical gauge pills framed beneath a horizon meniscus arc.
- **Startup Splash Screen:** `312×196 px` translucent Liquid Glass sheet centered on screen (~1.15 s, click to skip) featuring the `62×62 px` Brim squircle icon, `"Brim"` (`22 px` Display SemiBold), `"AI Quota Monitor"`, and an Apple Teal capsule progress track, dissolving smoothly into the expanded Brim top-bar deck.

## Direction

- **Product:** Top-bar Dynamic Notch for Windows (`brim.exe`, Direct2D) and macOS (`BrimMac`, SwiftUI + AppKit `NSPanel`) showing real-time AI coding-agent quotas across 15 providers and reset countdowns without stealing focus.
- **Character:** `translucent, calm, tactile`.
- **World:** Authentic **macOS Tahoe Liquid Glass** panel anchored seamlessly into the top menu bar notch (`#0B0D12` @ 98% when collapsed, morphing into translucent smoked/frosted glass with luminous top specular bevel rims when expanded).
- **Moments:**
  1. Cubic-Bézier inverted-ear notch silhouette (`cubic-bezier(0.22, 1, 0.36, 1)`, 180 ms) morphing smoothly from a compact `28–30 px` top-bar notch into a `392 px`-wide 2-column Liquid Glass quota instrument deck.
  2. Clean proportional tabular quota readouts (`58% left`) paired with slim `4.5 px` capsule tracks and an **Elapsed-Time Pace Tick** (`Pace` burn-rate exhaustion warning when usage velocity will exhaust a `<= 24h` window before reset).

## Spacing & Geometry (4 px Grid)

- Spacing scale: `4, 8, 12, 16, 20, 24` px.
- Collapsed notch height: `workArea.top` clamped `[24, 36]` px (`28 px` default on 96 DPI; `30 px` floating; hardware notch safe area on notched MacBooks).
- Collapsed notch width: dynamic `[124, 290]` px (`156 px` default fallback when no windows pinned).
- Expanded deck width: `392 px` (`372 px` content width inside `10 px` outer inset padding).
- Expanded max height: `588 px` (smooth mouse-wheel / trackpad scroll on Overview & Settings).
- Nested radii:
  - Expanded outer shell bottom radius: `22 px` (top concave ear fillet `10 px` in `NotchTopCenter`, `22 px` convex all-around when floating).
  - Overview & Settings inset glass containers: `18 px` (Overview) / `16 px` (Settings & floating footer bar).
  - Pill buttons, segmented controls, and switches: `radius = height / 2` (true macOS capsule geometry).
  - Meter tracks: `4.5 px` tall → `2.25 px` radius.

## Color Ramps (macOS Tahoe Liquid Glass)

### Dark Liquid Glass (Default)

| Role | Hex / Alpha | Notes |
| --- | --- | --- |
| Collapsed Notch Surface | `#0B0D12` @ 98% | Fuses cleanly with dark top-bar / hardware notch |
| Expanded Shell Gradient | `#262B36` @ 80% → `#141822` @ 86% | Translucent smoked glass depth |
| Shell Specular Rim | `#FFFFFF` @ 28% → 9% → 16% | 1 px luminous directional bevel |
| Glass Sheet / Card Gradient | `#FFFFFF` @ 8.5% → 4.2% | Translucent nested glass sheet |
| Card Specular Rim | `#FFFFFF` @ 21% → 6% → 11% | Soft bevel edge |
| Floating Footer & Capsules | `#FFFFFF` @ 7.5–9.5% | Floating bottom bar & `[ ↻ \| Pin \| ⚙ ]` capsule |
| Primary / Secondary / Muted Ink | `#F5F5F7` / `#A6ACB8` / `#7D8494` | Clean Apple label hierarchy |
| Apple System Blue (Accent / Switch ON) | `#0A84FF` | Selected segmented pill (`Left / Used`), active switches & checkboxes |
| Healthy Meter (Teal) / Connected (Green) | `#2AC4D6` / `#30D158` | Calm Apple System Teal (`<60% used`) & Apple Green |
| Caution / Critical | `#FF9F0A` / `#FF453A` | Apple System Orange (`60–84% used`) & Red (`>=85% used`) |

### Light Liquid Glass

| Role | Hex / Alpha |
| --- | --- |
| Collapsed Notch Surface | `#F4F6FA` @ 95% |
| Expanded Shell Gradient | `#FCFDFF` @ 82% → `#EEF1F7` @ 87% |
| Shell Specular Rim | `#FFFFFF` @ 92% → `#000000` @ 10% → 13% |
| Glass Sheet / Card Gradient | `#FFFFFF` @ 78% → 64% |
| Primary / Secondary / Muted Ink | `#1D1D1F` / `#565C68` / `#787E8C` |
| Apple Blue / Teal / Green / Orange / Red | `#007AFF` / `#00A8BA` / `#28B44A` / `#E67E00` / `#E03126` |

### Threshold Semantics (`ThemePalette` & `QuotaWindow`)

- **Progress Track & Numeric Value Tint:**
  - `< 60% used`: Healthy Teal (`#2AC4D6` Dark / `#00A8BA` Light) track, primary ink numeral
  - `60% – 84.9% used`: Caution Orange (`#FF9F0A` / `#E67E00`) track and numeral
  - `>= 85% used`: Critical Red (`#FF453A` / `#E03126`) track and numeral

## Typography (Zero Monospace Slop)

- **Windows:** `Segoe UI Variable Display` (`12.5–16 px` SemiBold) and `Segoe UI Variable Text` (`9–12.5 px` Regular/Medium).
- **macOS:** `SF Pro Display` and `SF Pro Text` via SwiftUI system fonts.
- **Tabular Numerals (`tnum`):** Applied via DirectWrite `IDWriteTypography` + `DWRITE_FONT_FEATURE_TAG_TABULAR_FIGURES` on Windows and `.monospacedDigit()` on macOS so percentages align cleanly while preserving proportional macOS aesthetics.
- **Two-Tone Baseline-Aligned Quota Figures:** `58%` (Display SemiBold `tnum`) + `left` / `used` (Text Medium secondary).

## Provider Logos (`assets/logos/*.png`)

- All 15 providers ship with `64×64` transparent white-alpha PNG masks (`assets/logos/*.png`) and vector SVGs (`assets/logos/svg/*.svg`), decoded via WIC on Windows and SwiftUI `Image` template rendering on macOS, tinted dynamically for Dark, Light, and Muted states (`assets/logos/ATTRIBUTION.md`).

## Platform Parity & Ergonomics

- **Zero-Activation Focus Discipline:** Windows uses `WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE` with `MA_NOACTIVATE` and `HTTRANSPARENT` outside the rendered silhouette; macOS uses a non-activating `NSPanel` (`.nonactivatingPanel`).
- **Hover Intent & Reduced Motion:** `160 ms` enter debounce, `260 ms` leave grace (suppressed when pinned, on Settings, or during OAuth), and instant snap when OS reduced-motion is active (`SPI_GETCLIENTAREAANIMATION` / `NSWorkspace.accessibilityDisplayShouldReduceMotion`).
- **Simplified Settings UX:** Unified `Providers` Liquid Glass table (`Provider` | `Track` | `Notch` switches + inline Antigravity metric checkboxes), unified `Accounts` glass group, and unified `General` glass group (`Numbers`, `Position`, `Refresh` cycle, `Appearance`, plus `Expand on hover`, `Hide in fullscreen`, and `Launch at login`). Fine horizontal nudging uses `Alt + Drag` on the notch (`snap-to-center` within `±4 px`) rather than cluttered nudge buttons.
