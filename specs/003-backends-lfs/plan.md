# Implementation Plan: LFS backends

**Branch**: `003-backends-lfs` | **Date**: 2026-12-15 | **Spec**: [spec.md](./spec.md)

## Summary

Registration of LFS backends in the config (v2), writing the project's `.lfsconfig`, connection test and
migration between backends with double SHA-256 verification, all in `axp-core` calling `git` and
`git lfs` as processes. `axp lfs ...` CLI and Tauri commands on top; LFS backends screen, the project's LFS tab
and the wizard's LFS backend step wired to them.

## Technical Context

**Language/Version**: Rust 1.93 (edition 2024), TypeScript 6

**Primary Dependencies**: those from 002, plus `sha2` (SHA-256 of the objects). No HTTP client: the
connection test uses git-lfs itself (principle III).

**External tools**: git 2.54 and git-lfs 3.7 (already on the machine). Called through `std::process::Command`
via a `GitRunner` with extra environment (the tests isolate the Git config through it) and
`CREATE_NO_WINDOW` on Windows.

**Storage**: `config.json` v2 (`backends[]`, `projects[].lfs`); `.lfsconfig` in the project folder;
verification clones in `<home>/tmp/` (deleted at the end).

**Testing**: repositories, bare remotes and bare stores in `target/test-tmp`, with
`GIT_CONFIG_GLOBAL` pointing to a temporary file, `GIT_CONFIG_NOSYSTEM=1` and a temporary
`HOME`. Fake Batch API server (thread with `TcpListener`) for the HTTP connection test.

**Constraints**: never delete in the old backend; never commit/push; `.lfsconfig` only after
everything is verified.

## Findings from the experiments (target/lfs-exp, 2026-12-15)

1. `lfs.url = file:///pasta` with a regular folder makes git-lfs look for the repository walking up
   the folders and write the objects into the parent folder's `.git`. A local store must be a **bare
   repository**; the objects live in `<store>/lfs/objects/aa/bb/<oid>`. → D-012.
2. `git lfs push --all <url>` and `git lfs fetch --all <url>` work passing the URL itself as the
   remote, without needing `origin`.
3. Verifying with `-c lfs.storage=...` does not work with a local store (the option also applies to the
   store side). A `--shared` clone doesn't work either: git-lfs reads the objects of the original project
   through the alternates and the verification passes even with an object missing at the destination. A
   `--no-local` clone flags the missing object. → D-013.
4. HTTP test: `git lfs smudge` of a pointer with a nonexistent OID returns distinct messages:
   `Object does not exist` (reached and authenticated), `credentials ... not found` (missing
   credential), `dial tcp`/`connectex` (down). With `file://` smudge does not work, which is
   why the local store is tested in Rust. → D-015.

## Constitution Check

| Principle | How this spec complies |
| --- | --- |
| I. Rust core | `axp_core::{backend, git, lfs}`; CLI and Tauri only call the `Workspace` |
| II. UI ↔ CLI parity | Each button has the equivalent `axp lfs ...`, shown on screen and in the history |
| III. External processes | `git`/`git lfs` as processes; no reimplementation of transfers |
| IV. Copy, never sync | Migration copies; nothing is deleted in the old backend |
| V. Manifest after confirmation | `.lfsconfig` and link only after verification at the destination |
| VI. No empty backends | Only the 5 kinds that work via `lfs.url`; Perforce stays disabled |
| VII. Isolated tests | Git config isolated through environment variables; everything in `target/test-tmp` |
| VIII. Spec before code | This folder; D-012 to D-016 in DECISIONS |

Result: **passes**.

## Project Structure

```text
crates/axp-core/src/
├── config.rs     # v2 + reading v1
├── backend.rs    # Backend, kinds, URL building, validation
├── git.rs        # GitRunner: run git/git lfs with extra env and no window
├── lfs.rs        # .lfsconfig (read/write without BOM), status, test, migration
└── service.rs    # lfs_* use cases with activity
crates/axp-cli/src/main.rs              # axp lfs backend add|list|show|remove|test, lfs status|use
crates/axp-cli/tests/cli_lfs.rs         # integration with isolated git
apps/desktop/src-tauri/src/lib.rs       # lfs_* commands
apps/desktop/src/pages/Backends.tsx     # real data, registration, test, migration
apps/desktop/src/pages/Project.tsx      # real LFS tab and LFS backend card
apps/desktop/src/pages/NewProject.tsx   # LFS backend step picks a registered backend
```

## Complexity Tracking

| Item | Why | Rejected alternative |
| --- | --- | --- |
| `--no-local` clone in the verification | The only reliable way to really download from the destination | `--shared` and `lfs.storage` (finding 3) |
| Synchronous migration in the core | Simple and testable; the app runs it on a separate thread | Queue with progress: left for when there are really large files |
