# AGENTS.md

- Keep changes small and focused on the issue.
- Each panel lives in its own file under `src/panels/`. Change only the panel the issue names; leave `src/app.rs` and the other panels alone unless the issue says otherwise.
- Put logic (formatting, thresholds, history buffers) in plain functions and cover every behavior change with a unit test.
- Before you commit, run: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`
- No new dependencies.
