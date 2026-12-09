import { PROVIDERS } from './providers';
import { RELEASE_INFO } from './releases';

export type DocsSlug =
  | 'quick-start'
  | 'how-it-works'
  | 'providers'
  | 'cli'
  | 'privacy-security'
  | 'troubleshooting';

export interface DocsCodeTab {
  id: string;
  label: string;
  command: string;
  output?: string;
  caption?: string;
}

export interface DocsOsTab {
  id: 'windows' | 'macos';
  label: string;
  downloadLabel?: string;
  downloadUrl?: string;
  secondaryLabel?: string;
  secondaryUrl?: string;
  steps: ReadonlyArray<{
    title: string;
    detail: string;
    command?: string;
  }>;
}

export interface DocsFaqItem {
  id: string;
  question: string;
  answer: string[];
  command?: string;
}

export type DocsBlock =
  | { type: 'paragraph'; text: string }
  | { type: 'list'; ordered?: boolean; items: string[] }
  | { type: 'callout'; tone: 'info' | 'security' | 'warning'; title: string; text: string }
  | { type: 'os-tabs'; tabs: DocsOsTab[] }
  | { type: 'code-tabs'; tabs: DocsCodeTab[] }
  | { type: 'provider-ref' }
  | { type: 'faq'; items: DocsFaqItem[] };

export interface DocsSection {
  id: string;
  title: string;
  blocks: DocsBlock[];
}

export interface DocsChapter {
  slug: DocsSlug;
  title: string;
  summary: string;
  sections: DocsSection[];
}

export const DOCS_CHAPTERS: DocsChapter[] = [
  {
    slug: 'quick-start',
    title: 'Quick start',
    summary: 'Install Brim on Windows or macOS, verify SHA-256 checksums, and run your first local discovery check.',
    sections: [
      {
        id: 'install-brim',
        title: 'Install Brim',
        blocks: [
          {
            type: 'paragraph',
            text: `Release ${RELEASE_INFO.version} ships native binaries for Windows x64 and macOS 13+ Universal (Apple Silicon and Intel). Pick your platform below to install the app and brim-cli together.`,
          },
          {
            type: 'os-tabs',
            tabs: [
              {
                id: 'windows',
                label: 'Windows',
                downloadLabel: 'Download Brim-Setup-x64.exe',
                downloadUrl: RELEASE_INFO.windowsSetupUrl,
                secondaryLabel: 'Portable ZIP',
                secondaryUrl: RELEASE_INFO.windowsZipUrl,
                steps: [
                  {
                    title: 'Interactive Liquid Glass setup (Brim-Setup-x64.exe)',
                    detail:
                      'Run Brim-Setup-x64.exe to install brim.exe and brim-cli.exe into %LOCALAPPDATA%\\Brim\\bin, register a Start Menu shortcut, add bin to your User PATH, and optionally enable launch at Windows sign-in.',
                  },
                  {
                    title: 'PowerShell 1-line installer',
                    detail:
                      'Fetches scripts/install-windows.ps1, installs prebuilt release assets if Rust is absent, or compiles locally when run inside a cloned Brim repository.',
                    command: RELEASE_INFO.windowsPsCommand,
                  },
                  {
                    title: 'Portable archive (Brim-Windows-x64.zip)',
                    detail:
                      'Extract brim.exe and brim-cli.exe into any folder and start brim.exe directly without modifying User PATH or Start Menu shortcuts.',
                  },
                ],
              },
              {
                id: 'macos',
                label: 'macOS',
                downloadLabel: 'Download Brim-macOS-Universal.dmg',
                downloadUrl: RELEASE_INFO.macosDmgUrl,
                secondaryLabel: 'All v0.3.0 assets',
                secondaryUrl: RELEASE_INFO.releaseUrl,
                steps: [
                  {
                    title: 'Custom Universal DMG (macOS 13+ arm64 and x86_64)',
                    detail:
                      'Open Brim-macOS-Universal.dmg and drag Brim.app into Applications. The bundle includes both BrimMac and brim-cli inside Contents/MacOS.',
                  },
                  {
                    title: 'Shell installer',
                    detail:
                      'Runs scripts/install-macos.sh to build brim-cli and BrimMac, assemble ~/Applications/Brim.app, link ~/.local/bin/brim-cli, ad-hoc codesign the bundle, and launch Brim.',
                    command: RELEASE_INFO.macosShCommand,
                  },
                  {
                    title: 'Build from a local clone',
                    detail:
                      'Requires Xcode Command Line Tools (Swift 5.10) and Rust. Passes optional --prefix <dir>, --no-launch, or --skip-cli-symlink flags.',
                    command:
                      'git clone https://github.com/Gariqz/brim.git && cd brim && chmod +x ./scripts/install-macos.sh && ./scripts/install-macos.sh',
                  },
                ],
              },
            ],
          },
        ],
      },
      {
        id: 'verify-checksums',
        title: 'Verify SHA-256 checksums',
        blocks: [
          {
            type: 'paragraph',
            text: `Compare downloaded archives against ${RELEASE_INFO.version} SHA256SUMS.txt before extracting or running installers.`,
          },
          {
            type: 'code-tabs',
            tabs: [
              {
                id: 'sha-win',
                label: 'Windows PowerShell',
                command: `Invoke-WebRequest -Uri "${RELEASE_INFO.checksumsUrl}" -OutFile "SHA256SUMS.txt"\nGet-FileHash .\\Brim-Setup-x64.exe -Algorithm SHA256\nGet-Content .\\SHA256SUMS.txt`,
                caption: 'Check that the SHA256 hash matches the Brim-Setup-x64.exe or Brim-Windows-x64.zip line in SHA256SUMS.txt.',
              },
              {
                id: 'sha-mac',
                label: 'macOS Terminal',
                command: `curl -fsSLO "${RELEASE_INFO.checksumsUrl}"\nshasum -a 256 -c SHA256SUMS.txt --ignore-missing`,
                caption: 'shasum prints "OK" when Brim-macOS-Universal.dmg matches SHA256SUMS.txt.',
              },
            ],
          },
        ],
      },
      {
        id: 'first-launch',
        title: 'First-launch checklist',
        blocks: [
          {
            type: 'list',
            ordered: true,
            items: [
              'Run brim-cli doctor in a terminal to see which of the 15 provider credential sources Brim detected automatically.',
              'Hover over the top-edge notch on Windows (160 ms debounce) or the menu bar icon on macOS (280 ms debounce), or click to pin the deck open.',
              'Open Settings to toggle Track and Notch pins per provider, switch between Left and Used percentages, and pick Notch, Below bar, Top right, or Top left placement.',
              'On Windows, hold Alt and drag the notch horizontally (+/-800 px, snapping to 0 within +/-4 px) to align cleanly with centered taskbars or ultrawide displays.',
            ],
          },
          {
            type: 'callout',
            tone: 'info',
            title: 'Keyboard shortcuts inside the expanded deck',
            text: 'Press Escape to collapse (and unpin on Windows). Press R inside the Windows deck to trigger an immediate background refresh across enabled providers.',
          },
        ],
      },
    ],
  },
  {
    slug: 'how-it-works',
    title: 'How it works',
    summary: 'Shared Rust engine, zero-focus Direct2D and NSPanel surfaces, elapsed-time pace math, and 429 cooldown retention.',
    sections: [
      {
        id: 'local-discovery',
        title: 'Local credential discovery',
        blocks: [
          {
            type: 'paragraph',
            text: 'Brim places provider adapters, credential discovery, encrypted storage, and pace math inside one Rust crate (brim-core). Windows (brim-win), the cross-platform CLI (brim-cli), and the macOS SwiftUI shell (BrimMac) consume the exact same normalized ProviderSnapshot and QuotaWindow models.',
          },
          {
            type: 'paragraph',
            text: 'When a refresh runs, registry::refresh_all_enabled executes enabled providers concurrently via std::thread::scope. RefreshManager detaches each provider slice before spawning worker threads and merges results in deterministic ProviderId order.',
          },
          {
            type: 'list',
            items: [
              'HTTP client timeouts are capped at 6s connect, 10s read, and 6s write.',
              'Localhost language-server probes, 9Router checks, and gh auth token calls time out at 1.5s.',
              'Unconfigured providers return FreshnessState::NotConfigured immediately with zero network requests.',
            ],
          },
        ],
      },
      {
        id: 'zero-focus-surfaces',
        title: 'Zero-focus Direct2D and NSPanel surfaces',
        blocks: [
          {
            type: 'paragraph',
            text: 'Brim displays quota bars without pulling keyboard focus away from your editor or terminal.',
          },
          {
            type: 'list',
            items: [
              'Windows (brim-win): Uses WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE with WM_MOUSEACTIVATE returning MA_NOACTIVATE. Direct2D and DirectWrite render into a dynamic WIC bitmap sized tightly to the current shell (~156x28 px collapsed, up to 392x588 px expanded).',
              'Click-through & fullscreen hide: WM_NCHITTEST returns HTTRANSPARENT outside the rendered notch silhouette, and SHQueryUserNotificationState hides the overlay whenever QUNS_RUNNING_D3D_FULL_SCREEN is active.',
              'macOS (BrimMac): Uses a borderless non-activating NSPanel (.nonactivatingPanel at .statusBar level) paired with NSVisualEffectView. Collapsing invokes tearDownPanelContent() to release the SwiftUI NSHostingView and stop timers for 0.0% idle CPU.',
              'Motion discipline: Panel morphs run on cubic-bezier(0.22, 1.0, 0.36, 1.0) over 180 ms (140 ms for Left/Used pill slides) and snap immediately when OS reduced-motion is enabled.',
            ],
          },
        ],
      },
      {
        id: 'pace-math',
        title: 'Elapsed-time pace math',
        blocks: [
          {
            type: 'paragraph',
            text: 'Every quota bar draws a vertical tick indicating elapsed time within the reset window, so you can see whether remaining quota is ahead of or behind schedule.',
          },
          {
            type: 'list',
            items: [
              'Elapsed fraction: (now - (resets_at - window_secs)) / window_secs, clamped between 0 and 1. In Left mode, the tick flips to 1.0 - elapsed so it aligns directly with remaining percentage.',
              'Burn-rate exhaustion ETA: Computed strictly on session-paced windows where window_secs <= 24h (Session 5h and Daily), once used_percent >= 5% and at least 60 seconds have elapsed.',
              'Warning threshold: Brim calculates remaining_percent / (used_percent / elapsed_secs) and surfaces a Pace ETA warning only when projected exhaustion falls earlier than resets_at.',
            ],
          },
        ],
      },
      {
        id: 'backoff-and-stale',
        title: 'HTTP 429 backoff and stale cache retention',
        blocks: [
          {
            type: 'list',
            items: [
              'HTTP 429 RateLimited: RefreshManager enters per-account cooldown starting at 300s (5 minutes) and doubling on each consecutive 429 up to 3600s (60 minutes). Retry-After headers (integer seconds or RFC 2822 dates) are clamped to [60s, 3600s] and respected when longer than the backoff.',
              'Transient 5xx or timeout: Prior cached windows stay visible under FreshnessState::Stale { reason } so a brief upstream outage never blanks your notch. If no prior snapshot exists, Brim shows Unavailable.',
              'Auth rejection (401 / 403 / revoked): RefreshManager::record_auth_failure deletes last_good and active cooldowns for that (ProviderId, account_id) pair immediately and switches to AuthRequired.',
            ],
          },
          {
            type: 'callout',
            tone: 'warning',
            title: 'Antigravity daily-to-production failover guard',
            text: 'Brim falls back from daily-cloudcode-pa.googleapis.com to cloudcode-pa.googleapis.com only when a daily response omits quota data, never during a daily host 5xx or timeout.',
          },
        ],
      },
    ],
  },
  {
    slug: 'providers',
    title: '15 providers',
    summary: 'Complete path, quota window, endpoint, and fallback reference across all 15 supported AI tools.',
    sections: [
      {
        id: 'provider-reference-matrix',
        title: 'Provider discovery reference',
        blocks: [
          {
            type: 'paragraph',
            text: 'Select Windows or macOS below to inspect exact read-only credential files, environment variables, tracked quota buckets, and upstream endpoints for every provider in brim-core.',
          },
          {
            type: 'provider-ref',
          },
        ],
      },
    ],
  },
  {
    slug: 'cli',
    title: 'CLI & JSON bridge',
    summary: 'Scriptable commands, JSON contracts, configuration keys, and macOS CoreBridge resolution.',
    sections: [
      {
        id: 'cli-commands',
        title: 'Command reference',
        blocks: [
          {
            type: 'paragraph',
            text: 'brim-cli shares brim-core with the Windows tray app and powers BrimMac on macOS over stdout JSON. Switch commands below to view exact syntax and serialized payloads.',
          },
          {
            type: 'code-tabs',
            tabs: [
              {
                id: 'cli-snapshot',
                label: 'snapshot',
                command: 'brim-cli snapshot',
                output: `Brim snapshot (2026-04-12 09:15:04 UTC, mode: left, 3 active providers)\n- Antigravity (AG) [Google AI Pro]: Current (just now)\n    Session 5h      76% left (Resets in 3h 42m · 12:57)\n    Weekly          88% left (Resets in 5d 4h · Thu 13:15)\n- Claude Code (CC) [Max]: Current (just now)\n    Session 5h      58% left (Resets in 2h 18m · 11:33 · Pace: ~1h 54m left)\n    Weekly          74% left (Resets in 4d 9h · Wed 18:15)`,
              },
              {
                id: 'cli-snapshot-json',
                label: 'snapshot --json',
                command: 'brim-cli snapshot --json',
                output: `{\n  "generated_at": "2026-04-12T09:15:04.210Z",\n  "config": {\n    "number_mode": "left",\n    "theme": "dark",\n    "placement": "notch_top_center",\n    "refresh_minutes": 5\n  },\n  "snapshots": [\n    {\n      "provider": "antigravity",\n      "accounts": [\n        {\n          "account_id": "default",\n          "account_label": "Personal",\n          "plan_name": "Google AI Pro",\n          "windows": [\n            {\n              "kind": "session5h",\n              "label": "Session 5h",\n              "short_label": "5h",\n              "used_percent": 24.0,\n              "resets_at": "2026-04-12T12:57:00Z",\n              "window_secs": 18000,\n              "extra_detail": null\n            }\n          ],\n          "fetched_at": "2026-04-12T09:15:04Z",\n          "freshness": { "state": "current" }\n        }\n      ],\n      "active_account_idx": 0,\n      "refreshing": false\n    }\n  ]\n}`,
              },
              {
                id: 'cli-providers-json',
                label: 'providers --json',
                command: 'brim-cli providers --json',
                output: `[\n  {\n    "id": "antigravity",\n    "slug": "antigravity",\n    "display_name": "Antigravity",\n    "short_code": "AG",\n    "subtitle_hint": "Gemini 5h/Weekly, Argon Weekly, Claude pool",\n    "enabled": true,\n    "show_in_notch": true,\n    "pinned_windows": ["session5h", "weekly7d"],\n    "auth_detected": true,\n    "supported_windows": ["session5h", "weekly7d", "argon_weekly", "claude_pool5h", "claude_pool_weekly"]\n  }\n]`,
              },
              {
                id: 'cli-config',
                label: 'config',
                command:
                  'brim-cli config get\nbrim-cli config set theme light\nbrim-cli config set refresh_minutes 15\nbrim-cli config toggle-provider openrouter enabled true\nbrim-cli config toggle-provider claude_code notch',
                output: `{\n  "number_mode": "left",\n  "theme": "light",\n  "placement": "notch_top_center",\n  "offset_x": 0,\n  "offset_y": 0,\n  "refresh_minutes": 15,\n  "hover_to_expand": true,\n  "hide_in_fullscreen": true,\n  "launch_at_login": false,\n  "nine_router_url": "http://127.0.0.1:20128",\n  "providers": [ ... ]\n}`,
              },
              {
                id: 'cli-doctor-json',
                label: 'doctor --json',
                command: 'brim-cli doctor --json',
                output: `{\n  "version": "0.3.0",\n  "os": "windows",\n  "arch": "x86_64",\n  "app_data_dir": "C:\\\\Users\\\\dev\\\\AppData\\\\Local\\\\Brim",\n  "config_path": "C:\\\\Users\\\\dev\\\\AppData\\\\Local\\\\Brim\\\\config.json",\n  "config_exists": true,\n  "refresh_minutes": 5,\n  "detected_count": 4,\n  "enabled_count": 4,\n  "providers": [\n    {\n      "id": "antigravity",\n      "slug": "antigravity",\n      "display_name": "Antigravity",\n      "enabled": true,\n      "show_in_notch": true,\n      "auth_detected": true\n    }\n  ]\n}`,
              },
            ],
          },
        ],
      },
      {
        id: 'config-keys',
        title: 'Supported config keys',
        blocks: [
          {
            type: 'list',
            items: [
              'theme: dark | light | system',
              'number_mode: left | used',
              'placement: notch_top_center | below_bar_center | top_right | top_left',
              'refresh_minutes: 1 | 5 | 15 | 30 | 60',
              'hover_to_expand, hide_in_fullscreen, launch_at_login: true | false',
              'offset_x, offset_y: signed integer pixels',
              'nine_router_url: http:// or https:// base URL (defaults to http://127.0.0.1:20128)',
              'toggle-provider <slug> <enabled|notch> [true|false]: flips or sets tracking and notch pinning for any of the 15 slugs',
            ],
          },
          {
            type: 'callout',
            tone: 'info',
            title: 'macOS CoreBridge binary lookup order',
            text: 'BrimMac locates brim-cli in this order: BRIM_CLI_PATH, Brim.app/Contents/MacOS/brim-cli, sibling directory, ~/.local/bin/brim-cli, /usr/local/bin/brim-cli, /opt/homebrew/bin/brim-cli, and target/release or target/debug.',
          },
        ],
      },
    ],
  },
  {
    slug: 'privacy-security',
    title: 'Privacy & security',
    summary: 'Per-user DPAPI and Keychain sealing, read-only Cursor SQLite inspection, zero bundled OAuth secrets, and zero telemetry.',
    sections: [
      {
        id: 'encrypted-storage',
        title: 'Encrypted account storage (DPAPI & Keychain)',
        blocks: [
          {
            type: 'paragraph',
            text: 'Signed-in Antigravity OAuth refresh tokens are never written in plaintext.',
          },
          {
            type: 'list',
            items: [
              'Windows: Encrypted per-user via Windows DPAPI (CryptProtectData with CRYPTPROTECT_UI_FORBIDDEN) inside %LOCALAPPDATA%\\Brim\\accounts.dpapi.',
              'macOS: Stored in the user Login Keychain under service dev.gariqz.brim.accounts (account antigravity).',
              'Non-Keychain Unix fallback: Writes atomically with 0600 file permissions.',
            ],
          },
        ],
      },
      {
        id: 'cursor-sqlite-wal',
        title: 'Read-only Cursor SQLite and WAL inspection',
        blocks: [
          {
            type: 'paragraph',
            text: 'Cursor stores authentication keys inside state.vscdb. Brim reads that database through a pure-Rust SqlitePager that handles both the main database file and companion WAL frames in read-only mode without mutating files or taking editor locks.',
          },
          {
            type: 'callout',
            tone: 'security',
            title: 'No keychain scraping or elevation',
            text: 'When Cursor IDE stores an OS-encrypted token prefixed with cursor-safe-storage:v1:, Brim does not invoke Electron safeStorage decryption or ask for administrator privileges. It reports AuthRequired and asks you to sign in with agent login.',
          },
        ],
      },
      {
        id: 'zero-oauth-secrets',
        title: 'Zero bundled OAuth client secrets',
        blocks: [
          {
            type: 'paragraph',
            text: 'Brim ships with no embedded OAuth client secret in its binaries or source tree. Interactive Antigravity sign-in uses RFC 8252 loopback PKCE OAuth on 127.0.0.1:0 with a cryptographic random state token and S256 challenge when you supply BRIM_ANTIGRAVITY_CLIENT_ID and BRIM_ANTIGRAVITY_CLIENT_SECRET (or %LOCALAPPDATA%\\Brim\\antigravity-oauth.json). Otherwise, Brim probes your local Antigravity language server over loopback.',
          },
        ],
      },
      {
        id: 'zero-telemetry-config',
        title: 'Zero telemetry and atomic local config',
        blocks: [
          {
            type: 'list',
            items: [
              'Direct provider traffic: Every API call travels straight from your machine to the provider endpoint or 127.0.0.1 (9Router and Antigravity language server). There is no analytics beacon, crash collector, or relay server.',
              'Offline Local Activity bounds: Directory traversal is capped at max depth 3 and 400 entries per root, counting modification timestamps within 24 hours without reading transcript text.',
              'Atomic config writes: Preferences save via temporary file rename (config.json.tmp to config.json) at %LOCALAPPDATA%\\Brim\\config.json on Windows or ~/Library/Application Support/Brim/config.json on macOS (override with BRIM_DATA_DIR).',
            ],
          },
        ],
      },
    ],
  },
  {
    slug: 'troubleshooting',
    title: 'Troubleshooting',
    summary: 'Solutions for Codex API keys, Cursor safeStorage tokens, Antigravity 403 responses, fullscreen hiding, and macOS Gatekeeper.',
    sections: [
      {
        id: 'faq-items',
        title: 'Common issues and fixes',
        blocks: [
          {
            type: 'faq',
            items: [
              {
                id: 'codex-api-key',
                question: 'Why does Codex show "Usage not available for API key"?',
                answer: [
                  'OPENAI_API_KEY authenticates pay-as-you-go OpenAI API billing rather than ChatGPT subscription quota pools (Session 5h, Weekly, Spark 5h, Spark Weekly) served by https://chatgpt.com/backend-api/wham/usage.',
                  'Run codex login with your ChatGPT account so Brim can read ChatGPT OAuth tokens from $CODEX_HOME/auth.json or ~/.codex/auth.json (or Codex Auth in macOS Login Keychain).',
                ],
                command: 'codex login',
              },
              {
                id: 'cursor-safe-storage',
                question: 'Why does Cursor report an encrypted cursor-safe-storage:v1: token?',
                answer: [
                  'Recent Cursor IDE builds encrypt tokens inside state.vscdb using Electron safeStorage. Brim avoids decrypting another app\'s safeStorage payload or requesting elevated privileges.',
                  'Run agent login (the Cursor CLI login flow) so Brim can read ~/.cursor/auth.json cleanly.',
                ],
                command: 'agent login',
              },
              {
                id: 'antigravity-403',
                question: 'Why does Antigravity show HTTP 403 or work without an OAuth client secret?',
                answer: [
                  'Cloud Code retrieveUserQuotaSummary can return HTTP 403 for certain project configurations, or Brim may have no custom BRIM_ANTIGRAVITY_CLIENT_SECRET configured.',
                  'In both cases, Brim automatically probes a running local Antigravity language_server or agy process on 127.0.0.1 using its --csrf_token (GetUserStatus). Keep Antigravity running locally and verify with brim-cli doctor.',
                ],
                command: 'brim-cli doctor',
              },
              {
                id: 'windows-fullscreen',
                question: 'Why does Brim disappear during games or fullscreen video on Windows and macOS?',
                answer: [
                  'Hide in fullscreen is enabled by default. On Windows, Brim polls SHQueryUserNotificationState and hides whenever QUNS_RUNNING_D3D_FULL_SCREEN is active. On macOS, Brim hides when the active screen reports frame.maxY - visibleFrame.maxY < 2.0 and safeAreaInsets.top == 0.',
                  'If you want the notch to stay visible over borderless fullscreen windows, disable hide_in_fullscreen via Settings or the CLI.',
                ],
                command: 'brim-cli config set hide_in_fullscreen false',
              },
              {
                id: 'macos-gatekeeper',
                question: 'How do I open Brim on macOS if Gatekeeper warns about an unidentified developer?',
                answer: [
                  'Community release builds and ./scripts/install-macos.sh bundles use ad-hoc signing (codesign --force --deep --sign -) rather than an Apple Developer ID notarization ticket.',
                  'On first launch, Control-click (or right-click) Brim.app in Applications and choose Open, then confirm Open in the dialog. Subsequent launches start normally without prompts.',
                ],
              },
              {
                id: 'nine-router-missing',
                question: 'Why is 9Router not detected automatically?',
                answer: [
                  'Brim checks for a listening proxy on 127.0.0.1, localhost, or ::1 with a 250 ms TCP handshake against nine_router_url (default http://127.0.0.1:20128).',
                  'Start 9Router before running discovery, or point nine_router_url to your custom port and set NINE_ROUTER_API_KEY if bearer authentication is enabled.',
                ],
                command: 'brim-cli config set nine_router_url http://127.0.0.1:20128',
              },
            ],
          },
        ],
      },
    ],
  },
];

export function getDocsChapter(slug: string | undefined): DocsChapter {
  return DOCS_CHAPTERS.find((chapter) => chapter.slug === slug) ?? DOCS_CHAPTERS[0];
}

export function getChapterSearchText(chapter: DocsChapter): string {
  const parts: string[] = [chapter.title, chapter.summary];
  for (const section of chapter.sections) {
    parts.push(section.title);
    for (const block of section.blocks) {
      if (block.type === 'paragraph') {
        parts.push(block.text);
      } else if (block.type === 'list') {
        parts.push(...block.items);
      } else if (block.type === 'callout') {
        parts.push(block.title, block.text);
      } else if (block.type === 'os-tabs') {
        for (const tab of block.tabs) {
          parts.push(tab.label);
          for (const step of tab.steps) {
            parts.push(step.title, step.detail, step.command ?? '');
          }
        }
      } else if (block.type === 'code-tabs') {
        for (const tab of block.tabs) {
          parts.push(tab.label, tab.command, tab.output ?? '', tab.caption ?? '');
        }
      } else if (block.type === 'faq') {
        for (const item of block.items) {
          parts.push(item.question, ...item.answer, item.command ?? '');
        }
      } else if (block.type === 'provider-ref') {
        for (const provider of PROVIDERS) {
          parts.push(
            provider.id,
            provider.shortCode,
            provider.name,
            ...provider.windowsTracked,
            ...provider.windowsSources,
            ...provider.macosSources,
            provider.endpointSummary,
            provider.notes,
          );
        }
      }
    }
  }
  return parts.join(' ').toLowerCase();
}
