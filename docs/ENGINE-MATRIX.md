# Regex Engine Capability Matrix

The active engine is reported by the Rust backend. The UI enables/disables features strictly from this matrix; unsupported syntax is never silently accepted or presented as supported.

| Feature | Rust `regex` (default) | PCRE2 (optional, later) | Notes |
| --- | --- | --- | --- |
| Literals & character classes | Yes | Yes | |
| Quantifiers (`*`, `+`, `?`, `{n,m}`) | Yes | Yes | |
| Alternation | Yes | Yes | |
| Capturing / named groups | Yes | Yes | `(?<name>...)` |
| Non-capturing groups | Yes | Yes | `(?:...)` |
| Flags: `i`, `m`, `s`, `x` | Yes | Yes | Dotall via `(?s)` / flag |
| Unicode classes & properties | Yes | Yes | `\p{L}` |
| Lookahead `(?=...)` / `(?!...)` | **No** | Yes | UI must show explicit unsupported warning |
| Lookbehind `(?<=...)` / `(?<!...)` | **No** | Yes | UI must show explicit unsupported warning |
| Backreferences `\1` | **No** | Yes | |
| Conditional `(?(1)...)` | **No** | Yes | |
| Atomic groups `(?>...)` | **No** | Yes | |
| Recursive patterns | **No** | Yes | |
| ReDoS safety | Linear time guaranteed | Bounded by timeout/worker isolation | Rust engine never backtracks exponentially |
| Max pattern / input size | Configurable caps | Configurable caps | Default caps defined in backend config |

## Debugger honesty rule

The regex explanation tree and step visualisation must be generated from the **actual parsed pattern** of the selected engine. If a construct cannot be parsed by the engine, show the parse error with its exact position rather than a fabricated explanation.
