# Spec 011 — Release v0.1.0: any Git + LFS repository, CI and installer, English core

Request from the owner (2026-12-18): do the three `docs/ROADMAP.md` items for v0.1.0:

- any Git + LFS repository, not only Unreal projects (B-011);
- CI and a Windows installer on GitHub Releases;
- core and CLI messages in English (B-010).

## Stories

1. **Any Git repository** (B-011): a project is a folder at the root of a Git repository. Unreal
   is an optional kind: when the folder has a `.uproject`, the app reads its name and engine as
   before. `kind` is `generic` or `unreal`; without `--kind`, a folder with a `.uproject` is
   Unreal and any other Git folder is generic. A folder with neither is refused
   (`not_a_git_repo`); `--kind unreal` without a `.uproject` is refused (`no_uproject`).
   - CLI: `axp project create <id> --path <folder> [--kind generic|unreal]`; `list` and `show`
     print the kind.
   - Wizard: the Source step accepts any Git folder and shows the detected kind (and the engine
     for Unreal).
   - `config.json` v9: projects get `kind`; `uproject` becomes optional. Configs up to v8 (and
     `.axpbackup` files made with them) are read as Unreal projects.
2. **CI** (GitHub Actions, Windows): on every push to `main` and every pull request:
   `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --workspace` with git, git-lfs,
   rclone and restic installed, and the frontend `typecheck`, `i18n:check` and `build`.
3. **Release**: pushing a tag `vX.Y.Z` builds the app with `tauri build` (NSIS installer and MSI,
   with `axp.exe` next to the app), plus a zip with `axp.exe` alone and a `SHA256SUMS.txt`, and
   publishes them as a draft GitHub Release for the owner to review and publish. The tag must
   match the version in `Cargo.toml`, `package.json` and `tauri.conf.json`.
4. **English core and CLI** (B-010): every message from `axp-core` (errors, warnings, results,
   progress phases, log lines) and from the `axp` CLI (help, output, prompts) is in English. The
   interface stays in Portuguese and English (D-044); messages that come from the core are shown
   as they arrive, in English.

## Out of scope

- Code signing and automatic updates (ROADMAP, separate items).
- Translating core messages into Portuguese on screen by error code.
- Reading and writing `.gitattributes` rules per kind (B-003).
- Stable identifiers stored in data stay as they are: Restic tags (`camada:2`), run origin
  (`agendador`), activity actions, error codes.
