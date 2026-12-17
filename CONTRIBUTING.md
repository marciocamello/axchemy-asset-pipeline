# Contributing

Thanks for your interest in AxChemy Asset Pipeline! Issues, ideas and pull requests are
welcome. Issues and PRs can be written in English or Portuguese.

## Before you start

- For anything bigger than a small fix, open an issue first so we can agree on the approach.
- Read the project principles in [`.specify/memory/constitution.md`](.specify/memory/constitution.md).
  The short version:
  1. **One Rust core, two clients**: the app and the `axp` CLI call the same code in
     `crates/axp-core`. Every action in the app has a CLI equivalent, and the other way round.
  2. **External tools are processes**: git, git-lfs, rclone and restic are called, never
     reimplemented.
  3. **Copy, never sync**: the code never deletes data on a backend, a store or a remote, and
     never rewrites Git history.
  4. **Tests are isolated from the machine**: tests only use temporary folders under `target/`
     and override `HOME`, `USERPROFILE`, `APPDATA`, `RCLONE_CONFIG`, Git config and friends.
     A test must never read or write your real configuration, credentials or projects.
  5. **Spec before code**: each feature has a folder in `specs/NNN-name/` (spec, plan, tasks),
     decisions go to `docs/DECISIONS.md`, deliveries to `docs/CHANGELOG.md`.
- No personal paths, machine names, project names or secrets in the repository. Use neutral
  examples such as `X:\Projects\MyGame`, `MeuJogo` or `git.example.com`. The test
  `crates/axp-core/tests/sem_caminhos_do_pc.rs` checks part of this: besides a few generic
  patterns, it reads your own patterns (your drive paths, user name, project names), one per
  line, from an untracked `.forbidden-local.txt` at the repository root.

## Development setup

Windows 10/11, Rust 1.93+, Node 22+ with pnpm, MSVC Build Tools, Git and Git LFS. rclone and
restic are needed only for the tests and features that use them.

```powershell
cargo build --workspace
cargo test --workspace
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings

cd apps/desktop
pnpm install
pnpm tauri dev                 # the app
pnpm exec tsc --noEmit         # typecheck
npm run i18n:check             # every t("...") text has an English translation
```

The frontend also runs in a plain browser (`pnpm dev`) with example data, which is handy for
layout work. While developing, point the app to a data folder of its own (it asks on first
start), never to the one you use for real projects.

## Translations

Interface texts are written in Portuguese and wrapped in `t("...")`; the English dictionary is
in `apps/desktop/src/i18n/en/*.ts`. `npm run i18n:check` lists missing translations and keys
translated differently in two dictionaries. Adding a language means adding a dictionary folder
and an entry in `src/i18n/index.ts`.

## Pull requests

- One topic per PR, with tests for new behavior in the core and the CLI.
- `cargo fmt`, `cargo clippy -D warnings`, `cargo test --workspace`, the typecheck and
  `npm run i18n:check` must pass.
- Commit messages follow [Conventional Commits](https://www.conventionalcommits.org)
  (`feat:`, `fix:`, `docs:`...). The existing history is in Portuguese; either language is fine.
- Update `docs/CHANGELOG.md` (and `docs/DECISIONS.md` when you make a design decision).
- Never commit `.env`, `rclone.conf`, `secrets.json`, logs, `.axpbackup` files or anything from
  your data folder.

## AI coding agents

If you use an AI agent, point it to [AGENTS.md](AGENTS.md). Among other rules, agents must not
run shell commands that delete or move files.

## License of contributions

The project is dual licensed under MIT or Apache-2.0, at your option. Unless you explicitly
state otherwise, any contribution intentionally submitted for inclusion in the work by you, as
defined in the Apache-2.0 license, shall be dual licensed as above, without any additional
terms or conditions.

## Code of Conduct

This project follows the [Code of Conduct](CODE_OF_CONDUCT.md). By participating you agree to
uphold it.
