# Working on Hintleaf

- Read README.md and the relevant sections of docs/ before editing. Treat platform documents as design targets until validated. Keep the current implementation status accurate.
- Scope each change to one testable result. Keep the core portable. Native dependencies and unsafe boundaries belong in platform packages with ownership, lifetime and threading guarantees documented. Do not fork the gesture logic for different views.
- Preserve local-only operation. No telemetry, uploading, keyboard capture logs, reading document contents, opening menu items, synthetic input, input device access or privilege escalation. Use only classified gestures. Keep app-specific labels out of diagnostics. Use synthetic fixtures.
- A passive panel must preserve foreground and selection. Check request generation and active context before rendering. Keep manual profile selection available without desktop permissions. Never silently substitute unrelated commands or treat defaults as live data.
- Update tests and the affected docs. Explain new dependencies and licenses. No release or publication as part of implementation tasks.
- For each change, run the checks below. For changes to the demo or catalog also build the preview, then test focus, hold, interruption, release, search, empty state and app changes. Native tests require the target graphical environment. Report commands, actual results, untested paths and remaining risks separately.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

For the optional browser smoke test, use Python 3.10+ and install Playwright in an isolated environment. The test accepts an existing Chromium executable via CHROMIUM_PATH.

```sh
python3 -m pip install playwright
python3 -m playwright install chromium
python3 scripts/preview.py
python3 scripts/check_preview.py
```
