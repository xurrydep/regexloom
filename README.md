# RegexLoom

> **Status: Phase 3 — Regex Tester, Debugger & Pattern Library implemented.** Other modules are planned. See [ROADMAP.md](docs/ROADMAP.md).

**Offline, local-first text processing and Regex development laboratory** built with Tauri 2, Rust, React, TypeScript and Vite.

RegexLoom is designed for developers, sysadmins and data analysts who need a professional workstation for regex testing and debugging, text diffing, JSON/XML inspection, log analysis, batch replacement and everyday text utilities. **Everything runs locally.** No API, cloud service, account, telemetry or paid dependency.

## Design principles

1. **Local-first & private:** User text never leaves the machine. Minimal Tauri capabilities, no network scope.
2. **Honest capability reporting:** The UI only advertises regex features that the active engine actually supports. See [ENGINE-MATRIX.md](docs/ENGINE-MATRIX.md).
3. **Feature-based modularity:** Every tool is an independent feature folder with its own state, tests and IPC boundary.
4. **Type-safe IPC:** Rust commands and TypeScript callers share an explicit command contract via `serde`.
5. **No forced technology:** Dependencies are chosen per need — see [ARCHITECTURE.md](ARCHITECTURE.md#technology-rationale).

## Planned modules

| # | Module | Status |
| --- | --- | --- |
| 1 | Regex Tester | Implemented |
| 2 | Regex Debugger | Implemented |
| 3 | Text Diff | Planned |
| 4 | JSON Formatter / Tree / Path / CSV conversion | Planned |
| 5 | XML Formatter / Tree / XPath / JSON conversion | Planned |
| 6 | Log Analyzer | Planned |
| 7 | Batch Replace | Planned |
| 8 | Text Tools | Planned |
| 9 | Pattern Library | Implemented |
| 10 | History & Collections (SQLite) | Planned |
| 11 | Settings (TR/EN, dark/light, shortcuts) | Planned |

## Repository layout

```text
regexloom/
├── src/                         # React + TypeScript frontend
│   ├── app/                     # App shell, navigation, command palette
│   ├── components/ui/           # Shared design-system primitives
│   ├── features/                # One folder per tool module
│   │   ├── regex-tester/
│   │   ├── regex-debugger/
│   │   ├── text-diff/
│   │   ├── json-tools/
│   │   ├── xml-tools/
│   │   ├── log-analyzer/
│   │   ├── batch-replace/
│   │   ├── text-tools/
│   │   ├── pattern-library/
│   │   ├── history/
│   │   └── settings/
│   ├── lib/
│   │   ├── ipc/                 # Typed Tauri command wrappers
│   │   ├── i18n/                # Turkish / English dictionaries
│   │   └── store/               # Zustand stores
│   └── styles/                  # Tailwind entry + theme tokens
├── src-tauri/                   # Rust backend (Tauri 2)
│   ├── capabilities/            # Minimum-privilege permission sets
│   ├── src/
│   │   ├── commands/            # Thin IPC handlers
│   │   ├── core/                # Business logic, no UI concerns
│   │   ├── db/                  # Local SQLite (rusqlite)
│   │   └── error.rs             # thiserror-based error types
│   ├── Cargo.toml
│   ├── build.rs
│   └── tauri.conf.json
├── tests/                       # Vitest + E2E specs
├── docs/                        # Architecture, roadmap, engine matrix, security
├── .github/workflows/           # CI & release pipelines
├── package.json
├── tsconfig.json
├── vite.config.ts
├── biome.json
├── LICENSE
└── CONTRIBUTING.md
```

## Technology stack (selected by need)

| Layer | Chosen | Reason |
| --- | --- | --- |
| Desktop shell | Tauri 2 | Small native binary, WebView2/WebKitGTK, capability permissions |
| Core / heavy work | Rust, `regex`, `similar`, `serde`, `thiserror`, `tracing`, `rusqlite` | Performance, ReDoS-safe engine, local persistence |
| UI | React + TypeScript (strict) + Vite | Fast iteration, strong typing |
| Styling | Tailwind CSS | Consistent design tokens, dark-first theme |
| Editor | CodeMirror 6 | Lightweight, extensible syntax highlighting |
| State | Zustand | Minimal state layer without boilerplate |
| i18n | i18next | Turkish / English |
| Quality | Biome, Vitest, Cargo Test, cargo-deny | Formatting, lint, unit tests, license/security audit |

Intentionally **not** included in the base stack: TanStack Query (no server state), TanStack Table, Monaco Editor, shadcn/ui, Sentry (external service), Playwright (added with E2E phase), PCRE2 (optional engine adapter, separate phase).

## Local development (only when you choose to install)

> Nothing is installed automatically by this repository. Installing a Rust toolchain plus Node dependencies requires several GB of disk and significant RAM/CPU during the first build.

Prerequisites for local builds: Rust (MSVC on Windows), Node.js 20+, WebView2 (Windows) or WebKitGTK (Linux), and platform Tauri prerequisites.

```bash
npm install
npm run tauri dev
```

Tests and builds run in isolated GitHub Actions runners — see `.github/workflows/ci.yml`.

## Security & privacy

- No network capability in `src-tauri/capabilities/default.json`; file access is scoped to explicitly selected paths.
- Regex execution uses the linear-time Rust `regex` engine with pattern/input caps, match limits and time checks; heavy operations move to background threads in later phases.
- File modifications use atomic writes and backups.
- No telemetry, analytics or error-reporting services.

See [SECURITY.md](docs/SECURITY.md) for details.

## License

MIT — see [LICENSE](LICENSE).
