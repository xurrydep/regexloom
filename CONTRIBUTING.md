# Contributing

Thank you for your interest in PatternLoom.

## Ground rules

- **Offline-first:** never add remote APIs, telemetry, accounts or paid services.
- **Honest features:** do not present unsupported regex constructs as supported; update `docs/ENGINE-MATRIX.md` when engine capability changes.
- **Small, testable modules:** business logic belongs in `src-tauri/src/core`, not inside React components.
- **Least privilege:** any new filesystem or system access must be justified in `src-tauri/capabilities/default.json` and `docs/SECURITY.md`.
- **No user data in logs:** never log file contents, patterns or secrets via `tracing`.

## Workflow

1. Pick a phase item from [ROADMAP.md](docs/ROADMAP.md).
2. Create a feature branch from `main`.
3. Implement one small module with Rust and/or Vitest unit tests.
4. Run local checks (when you have the toolchain):

```bash
npm run check && npm test && npm run build
cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
```

5. Open a pull request describing behaviour, tests and any capability changes.

## Style

- TypeScript strict mode; avoid `any` (enforced by Biome).
- Rust: explicit `thiserror` error types, no `unwrap()` in command handlers.
- Keep README, roadmap and release notes accurate — no placeholder claims of completion.
