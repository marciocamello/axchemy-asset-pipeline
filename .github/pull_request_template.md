## What and why

<!-- What does this change and which issue does it close? -->

## How it was tested

<!-- Commands you ran; screenshots for UI changes. -->

## Checklist

- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass
- [ ] Frontend typecheck and `npm run i18n:check` pass (if the UI changed)
- [ ] The same action works in the app and in the `axp` CLI (if it adds an action)
- [ ] Tests only use temporary folders and never touch real configuration or data
- [ ] No secrets, personal paths or machine names in code, docs or tests
- [ ] `docs/CHANGELOG.md` updated (and `docs/DECISIONS.md` if a decision was made)
