# AxChemy Asset Pipeline

**English** · [Português](README.pt-BR.md)

A desktop app and CLI (`axp`) for projects that keep code in Git and big binary assets in
Git LFS: any Git repository, with extra support for Unreal Engine projects. It lets you point a project's LFS objects at a backend you control, check that every
object is really there, and back everything up in three layers, without rewriting history and
without deleting anything.

> **Status: early (0.1.0), Windows only.** A project is any folder at the root of a Git
> repository; Unreal projects (with a `.uproject`) also get their engine version read. The
> interface is available in English and Portuguese; the core and the CLI speak English.

## What it does

- **Any Git host for code**: GitHub, GitLab, Forgejo/Gitea, Azure DevOps, Bitbucket, your own
  server or a plain folder. The app reads the remote; it never pushes code for you.
- **Pluggable LFS backend**: a local bare store (`file://`), Forgejo/Gitea, GitHub LFS, Azure
  DevOps or any server with the Git LFS Batch API. `axp lfs use` migrates the objects,
  verifies every SHA-256 at the source and again from a clean clone of the destination, and
  only then rewrites `.lfsconfig`. Nothing is deleted on the old backend.
- **Three backup layers**:
  1. the local LFS store (the original objects);
  2. [Restic](https://restic.net) snapshots of the store on a cloud remote;
  3. the project folder (including uncommitted work) as Restic snapshots or a daily zip.
- **Cloud remotes through [rclone](https://rclone.org)**: Google Drive, S3/R2, SFTP, local
  disks. Copy only, never sync: nothing is deleted at the destination.
- **Schedules** through the Windows Task Scheduler, running `axp` even with the app closed.
- **Progress and logs** for every long operation, a debug mode, a daily log without secrets.
- **Export/import** of the whole configuration (`.axpbackup`), with a preview and no overwrite
  unless you ask. Passwords are only included on request, encrypted with your own password.
- **Light/dark theme** and **English/Portuguese** interface.

## Website and guides

The website, with screenshots, guides and the CLI reference, is at
<https://marciocamello.github.io/axchemy-asset-pipeline/> (source in [site/](site/README.md)).

Step-by-step tutorials, app and CLI side by side, are in [docs/guides](docs/guides/README.md).
Start with the one-page [recipe: Git + Google Drive + Restic](docs/guides/recipe-git-gdrive-restic.md).

## Requirements

- Windows 10 or 11 (64-bit) with WebView2 (already present on Windows 11).
- [Git](https://git-scm.com) and [Git LFS](https://git-lfs.com).
- Optional: [rclone](https://rclone.org) (`winget install Rclone.Rclone`) for remotes and
  [restic](https://restic.net) (`winget install restic.restic`) for backups.
  `axp tools` tells you what is missing and how to install it.

Download the installer (`-setup.exe` or `.msi`, both with the `axp` CLI) or the CLI zip from
[GitHub Releases](https://github.com/marciocamello/axchemy-asset-pipeline/releases), and check
it against `SHA256SUMS.txt`. The installer is not code-signed yet, so Windows SmartScreen warns
on the first run (**More info → Run anyway**). Or build from source (below).

## Build from source

You need Rust 1.93+, Node 22+ with pnpm, and the MSVC Build Tools.

```powershell
git clone https://github.com/marciocamello/axchemy-asset-pipeline
cd axchemy-asset-pipeline
cargo build --workspace
cargo test --workspace

cd apps/desktop
pnpm install
pnpm tauri dev        # opens the app
```

On first start the app asks for a **data folder** (configuration, history database and logs).
You can also set it with `axp home set "X:\AxChemyData"` or the `AXP_HOME` variable.

## Quick tour of the CLI

Every command accepts `--json` (`{"ok":true,"data":...}` or
`{"ok":false,"error":{"code","message"}}`), `--verbose` and `--log-file <file>`.

```powershell
axp tools                                       # git, git-lfs, rclone, restic
axp project create mygame --path X:\Projects\MyGame --remote git@git.example.com:team/mygame.git
axp project check mygame                        # LFS integrity (read only)

axp lfs backend add home --kind local --path X:\LFSStore --init
axp lfs use mygame home --dry-run               # simulate the migration
axp lfs use mygame home                         # migrate, verify, write .lfsconfig

axp remote add drive --kind drive               # then: axp remote authorize drive
axp backup repo add cloud --remote drive --path restic --init --password-stdin
axp backup job add --project mygame --repo cloud
axp schedule add --backup proj-mygame --daily 03:00

axp config export X:\Backups\axchemy.axpbackup  # configuration + history
axp settings set --theme light --language en
```

The full command reference is in [docs/cli-reference.md](docs/cli-reference.md).

## Safety rules the code follows

- It never rewrites Git history and never deletes objects on a backend, a store or a remote.
- Restores only go to a new or empty folder.
- Restic retention is simulated unless you enable pruning on that repository and confirm.
- Passwords live in the Windows Credential Manager; tokens and passwords are redacted from
  logs and output.

## Project layout

```
crates/axp-core   core logic: projects, LFS backends, remotes, backups, schedules
crates/axp-cli    the `axp` binary
apps/desktop      Tauri 2 app (src-tauri + React/TypeScript frontend)
docs/             decisions, changelog, backlog, roadmap
specs/            one folder per feature (Spec Kit)
```

Stack: Rust, Tauri 2, React, Vite, TypeScript, Tailwind, TanStack Query, Zod, SQLite (sqlx).

## Contributing

Contributions are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) and the
[Code of Conduct](CODE_OF_CONDUCT.md). Report security problems privately as described in
[SECURITY.md](SECURITY.md).

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or
  <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion
in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.

Copyright (c) 2026 Marcio Vale ([@marciocamello](https://github.com/marciocamello)) and contributors.
