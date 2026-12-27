# Roadmap

Phases are small, independently testable and reported after completion. No feature is marked complete until its tests pass.

## Phase 0 — Architecture & folder structure

- [x] Folder layout, configs, capability manifest, CI templates
- [x] Architecture, roadmap, engine matrix, security docs
- [x] Public GitHub repository published

## Phase 1 — Working base application

- [x] Minimal Tauri 2 window config + React shell + three-pane resizable layout
- [x] Dark/light theme tokens, TR/EN i18n dictionary, typed IPC client, Zustand store
- [x] Rust `AppError`, `AppState`, SQLite schema skeleton, `app_info` command, Rust tests
- [x] CI green on ubuntu/windows/macos (frontend + Rust fmt/clippy/test)
- [ ] Command palette & keyboard shortcuts (deferred to Phase 7)

## Phase 2 — Regex Tester + Engine

- [x] `RegexEngine` trait, Rust `regex` implementation, capability flags
- [x] Live matching, match highlighting, capture & named groups, flags (`i`, `m`, `s`, `x`)
- [x] Timeouts, input caps, ReDoS-safe execution, UTF-16 offsets, honest unsupported-syntax errors
- [x] Unit tests (Rust + Vitest)

## Phase 3 — Regex Debugger & Pattern Library

- [x] Parser/explanation tree, exact error position, actual match/capture steps
- [x] Built-in pattern categories + custom saved patterns (persistent SQLite in OS app data)

## Phase 4 — Text Diff & Text Tools

- [ ] Line/word/char diff, side-by-side & inline, unified export
- [ ] Base64, URL, HTML entities, Unicode, case, sort, dedupe, counters, SHA-256, hex viewer

## Phase 5 — JSON & XML Tools

- [ ] Format/minify/tree/path/diff/CSV conversion
- [ ] XML format/minify/tree/XPath/JSON conversion
- [ ] Large-file streaming view

## Phase 6 — Log Analyzer & Batch Replace

- [ ] TXT/LOG/JSONL/CSV/web server formats, custom parser, filters, charts, export
- [ ] Multi-file regex replace with mandatory preview, change count, backup & restore

## Phase 7 — History, Settings, E2E & Release

- [ ] SQLite history/collections/favorites, shortcuts, settings
- [ ] Playwright E2E, cargo-deny, multi-platform release workflow
