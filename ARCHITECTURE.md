# Architecture

## Process model

```text
┌───────────────────────────────┐        IPC (serde JSON)        ┌──────────────────────────────┐
│  WebView / React + TypeScript │  ────────────────────────────▶ │  Rust (Tauri 2 core)         │
│  - UI shell, editors, panels  │  ◀──────────────────────────── │  - regex / diff / JSON / XML │
│  - Zustand view state         │      typed command results     │  - streaming file I/O        │
│  - CodeMirror 6               │                                │  - SQLite (rusqlite)         │
└───────────────────────────────┘                                │  - structured tracing logs   │
                                                                 └──────────────────────────────┘
```

- The frontend never touches the filesystem directly. It calls Rust commands through `src/lib/ipc`.
- Heavy operations (large files, regex matching, diffing, log parsing) execute in Rust on background threads with cancellation and progress events, keeping the UI responsive.
- Business logic lives in `src-tauri/src/core/*`; Tauri command functions are thin adapters that validate input and map errors to typed IPC responses.

## Frontend structure (feature-based)

Each feature under `src/features/<name>/` owns:

```text
<feature>/
├── index.ts            # public feature surface
├── <Feature>Page.tsx   # composition only, no business logic
├── components/         # feature-specific widgets
├── hooks/              # React bindings to IPC/store
└── <feature>.test.ts   # Vitest unit tests
```

Shared primitives live in `src/components/ui`, typed IPC wrappers in `src/lib/ipc`, persisted/view state in `src/lib/store`, and translations in `src/lib/i18n`.

### Layout

Three resizable panes: left navigation + collections + history, centre editor/test/diff area, right match details + capture groups + regex explanation + statistics. Command palette (`Ctrl/Cmd+K`), keyboard shortcuts, dark-first theme with light alternative, TR/EN languages.

## Backend structure

```text
src-tauri/src/
├── main.rs             # Tauri builder, plugin registration, state setup
├── lib.rs              # module exports + run() for testability
├── error.rs            # thiserror AppError → serializable IPC error
├── commands/           # #[tauri::command] handlers grouped by feature
├── core/
│   ├── regex_engine/   # engine abstraction, capability flags, safe execution
│   ├── regex_parser/   # AST/explanation tree for the debugger
│   ├── diff/           # line / word / char diff + unified export
│   ├── json/           # format, minify, tree, path, CSV conversion
│   ├── xml/            # format, minify, tree, XPath, JSON conversion
│   ├── logs/           # parser registry, custom parser, aggregation
│   ├── batch/          # preview, atomic replace, backup/restore
│   └── text/           # encodings, checksums, unicode, counters
├── db/                 # SQLite connection, FTS or indexed history schema
└── state/              # AppState (db handle, cancellation registry)
```

## Regex engine abstraction

`core/regex_engine` exposes a `RegexEngine` trait with a capability descriptor:

```text
EngineCapabilities {
  lookaround: bool,
  backreferences: bool,
  atomic_groups: bool,
  conditional: bool,
  unicode: bool,
  max_pattern_len: usize,
  max_input_bytes: usize,
  timeout_ms: u64,
}
```

- **Rust `regex` crate (default):** linear-time, ReDoS-safe, supports Unicode, named groups, flags; **no lookaround or backreferences**.
- **PCRE2 adapter (optional, later phase):** dynamic engine selected per pattern; built only if native PCRE2 build is available on the target platform; capability flags used by the UI to disable unsupported options and explain why.

The UI must render capability flags from the backend, never hard-code assumptions.

## SQLite schema (planned)

- `history_items(id, kind, title, payload_json, created_at)` — recent regexes, files, scenarios.
- `saved_patterns(id, name, category, pattern, flags, sample_text, engine, description, created_at, updated_at)`.
- `collections(id, name, description)` + `collection_patterns(collection_id, pattern_id)`.
- `favorites(id, tool_key, created_at)`.
- `app_settings(key, value_json)`.

All user data stays in the OS application data directory managed by Tauri.

## Performance & reliability rules

- Streaming/chunked readers for large files; never load unbounded input into WebView memory.
- Timeouts and cancellation tokens for regex, diff and parsing operations.
- Atomic file writes (write temp file in same directory → fsync → rename) plus `.bak` copies before batch replacement.
- Structured `tracing` logs with **no user text or secret values** ever logged.
- Invalid JSON/XML/log input returns a typed error with line/column; never panics.

## Technology rationale

Dependencies are chosen per module need rather than applied uniformly:

| Candidate | Decision |
| --- | --- |
| TanStack Query | Skip — no remote/server data to cache |
| TanStack Table | Defer — simple virtualised tables first |
| shadcn/ui | Defer — Tailwind-based local primitives avoid heavy Radix setup |
| Monaco Editor | Defer — CodeMirror 6 covers JSON/XML/text editing |
| Playwright | Add in E2E phase |
| Sentry | Never — external service violates offline requirement |
| PCRE2 | Optional adapter phase, engine capability gating required |
| cargo-deny | Add in CI hardening phase |

## Build & release pipeline (GitHub Actions only)

- `ci.yml`: Biome check, TypeScript check, Vitest, Cargo fmt/clippy/test, Tauri build check on ubuntu/windows/macos matrix.
- `release.yml`: tag-triggered signed builds and installer artifacts for Windows x64, Linux (.deb/.AppImage), macOS (dmg/app).
