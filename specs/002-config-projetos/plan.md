# Implementation Plan: Configuration and projects

**Branch**: `002-config-projetos` | **Date**: 2026-12-15 | **Spec**: [spec.md](./spec.md)

## Summary

Create in `axp-core` the data folder, the versioned JSON configuration, the registration of Unreal
projects and the activity history in SQLite. Expose everything in the CLI (`axp project`, `axp activity`) and
as Tauri commands, and replace the mock in the Overview, Project and New project screens with the
real data when the app runs inside Tauri.

## Technical Context

**Language/Version**: Rust 1.93 (edition 2024), TypeScript 6

**Primary Dependencies**:
- Core: `serde`/`serde_json`, `thiserror`, `time` (RFC 3339), `dirs` (APPDATA),
  `sqlx` 0.9 (SQLite, embedded migrations), `tokio` (sqlx runtime)
- CLI: `clap`, `tokio` (`#[tokio::main]`), `assert_cmd` + `tempfile` in the tests
- App: `tauri-plugin-dialog` 2 (choose folder), `@tauri-apps/plugin-dialog`

**Storage**: `<home>/config.json` (source of truth for the configuration) and `<home>/axchemy.db`
(history; later also inventory and cache)

**Testing**: unit tests in `axp-core` with temporary folders in `target/test-tmp`;
CLI integration tests running the binary with `AXP_HOME`, `APPDATA`, `USERPROFILE` and `HOME`
pointing to the temporary folder

**Target Platform**: Windows 11

**Constraints**: no writes outside `home`; never delete project files

## Constitution Check

| Principle | How this spec complies |
| --- | --- |
| I. Rust core | Use cases in `axp_core::{config, project, activity}`; CLI and Tauri only call them |
| II. UI ↔ CLI parity | Create/list/show project and history exist in both; the Review shows the command |
| III. External processes | None in this spec (reading `.uproject` is local JSON) |
| IV. Copy, never sync | `project remove` only removes the record; nothing is deleted |
| V. Manifest after confirmation | Config is only written after full validation, with an atomic write |
| VI. No empty backends | Project has no LFS backend field until 003; the screen says "Não configurado" (Not configured) |
| VII. Isolated tests | Explicit `Home` in tests; dev uses `target/axp-dev-home`; integration isolates env |
| VIII. Spec before code | This folder; D-006 to D-009 in DECISIONS |

Result: **passes**.

## Project Structure

```text
crates/axp-core/
├── migrations/0001_activity.sql
└── src/
    ├── lib.rs
    ├── error.rs        # Error + Result
    ├── home.rs         # data folder resolution
    ├── config.rs       # Config v1, atomic load/save
    ├── unreal.rs       # reading the .uproject
    ├── project.rs      # Project, validation, create/list/get/remove
    ├── activity.rs     # SQLite: record and list
    └── service.rs      # use cases joining config + activity (used by CLI and app)
crates/axp-cli/
├── src/main.rs
└── tests/cli_project.rs
apps/desktop/src-tauri/src/lib.rs     # commands: machine_info, overview, project_*, inspect_folder
apps/desktop/src/data/
├── api.ts            # invoke() inside Tauri, mock outside it
├── queries.ts        # hooks + mutations
└── schemas.ts        # new schemas (Project, Activity, Inspection)
```

## Complexity Tracking

| Item | Why | Rejected alternative |
| --- | --- | --- |
| `tokio` in the CLI | `sqlx` is async | synchronous `rusqlite`: the README had already settled on `sqlx` for the inventory |
