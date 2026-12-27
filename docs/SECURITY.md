# Security & Privacy

## Offline guarantee

- No network capability is granted in Tauri capabilities.
- No telemetry, analytics, crash reporting or external API calls.
- All user content (text, regexes, logs, history) stays on the local device.

## Least privilege

`src-tauri/capabilities/default.json` declares only the core permissions needed for window management and explicitly user-selected file dialogs. Arbitrary filesystem access, shell execution and network access are **not** granted to the WebView.

## Path safety

- All paths received from the frontend are canonicalised and checked against allowed directories.
- Path traversal (`..`, symlink escapes) is rejected before any read/write.
- Temporary files are created securely in the target directory and cleaned on failure.

## Regex safety

- Default engine is Rust `regex` (linear-time, ReDoS-resistant).
- All regex operations run on bounded worker threads with configurable timeout and maximum input size.
- Optional PCRE2 adapter runs only with explicit user selection and strict timeout/cancellation.

## Data protection

- Batch replacement creates backups and uses atomic writes (temp → fsync → rename).
- Structured `tracing` logs never include user text, patterns that may contain secrets, or file contents.
- SQLite database is stored in the OS application data directory.

## Reporting vulnerabilities

Please open a private security advisory on GitHub rather than a public issue.
