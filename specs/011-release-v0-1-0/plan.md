# Plan — Spec 011

## Constitution check

- I/II: kind detection and validation live in `axp-core` (`project::detect`); CLI `--kind` and the
  wizard use the same call (`inspect_folder_as`, `create_project`).
- III: CI installs git-lfs, rclone and restic as processes; nothing is reimplemented.
- IV/V: no change to transfers or to when state is written.
- VI: only two kinds that exist; no Perforce/Lore kind.
- VII: new tests use temporary folders in `target/test-tmp` with a fake `.git` folder.
- VIII: this spec, D-049, D-050, D-051 and the CHANGELOG.
- IX: no delete or move commands; CI runs in GitHub's own disposable machines.

## Design

- `project::ProjectKind { Generic, Unreal }` (serde lowercase); `Project.kind` with default and
  `Project.uproject: Option<String>`; `NewProject.kind: Option<ProjectKind>`.
- `project::detect(dir, wanted)` returns kind, display name and `.uproject` info. Generic needs
  `<dir>/.git` (folder or worktree file).
- `config::load`: `CONFIG_VERSION = 9`; a project with `uproject` is always Unreal (covers old
  configs and old export files, which go through `config::load`).
- `FolderInspection` gets `kind` and `name`; `uproject` becomes optional.
- CI: `.github/workflows/ci.yml` on `windows-latest`; tools through `winget`/`choco` are slow,
  so rclone and restic come from their official GitHub release zips.
- Release: `.github/workflows/release.yml` on tag `v*`: version check, `pnpm tauri build` with
  `axp.exe` built first and added as a bundle resource, zip of the CLI, SHA-256 sums, draft release
  through `gh release create`.
- English: `Error` display strings, `format!` messages, progress phases and CLI `clap` help and
  `println!` output translated. Tests that compare messages updated.
