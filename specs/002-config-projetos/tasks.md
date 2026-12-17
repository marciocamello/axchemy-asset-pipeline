---
description: "Tasks for spec 002 — configuration and projects"
---

# Tasks: Configuration and projects

**Input**: `/specs/002-config-projetos/` (spec.md, plan.md)

**Tests**: required by the constitution (principle VII) — core and CLI.

## Format: `[ID] [P?] [Story] Description`

## Phase 1: Setup

- [x] T001 Spec, plan and tasks for 002; D-006 to D-009 in `docs/DECISIONS.md`
- [x] T002 Dependencies: `thiserror`, `time`, `dirs`, `sqlx`, `tokio`, `tempfile`, `assert_cmd`

## Phase 2: Foundational

- [x] T003 `error.rs` and `home.rs` (AXP_HOME → dev → APPDATA) with tests
- [x] T004 `config.rs`: Config v1, load (missing = empty, future version = error), atomic save without BOM, tests
- [x] T005 [P] `unreal.rs`: find and read the `.uproject` (name, EngineAssociation), tests
- [x] T006 [P] `activity.rs` + migration `0001_activity.sql`: record and list, tests

## Phase 3: User Story 1 - CLI (P1) 🎯 MVP

- [x] T007 [US1] `project.rs`: id/repo validation, create/list/get/remove, tests
- [x] T008 [US1] `service.rs`: use cases with activity recording
- [x] T009 [US1] CLI: `axp project create|list|show|remove`, `axp activity list`, `axp home`, `--json`
- [x] T010 [US1] CLI integration tests with an isolated environment

## Phase 4: User Story 2 - App shows real data (P1)

- [x] T011 [US2] Tauri commands: `machine_info`, `project_list`, `project_get`, `activity_list`
- [x] T012 [US2] `api.ts` (invoke inside Tauri, mock in the browser) and hooks
- [x] T013 [US2] Overview: real projects and activity, empty state, sample cards marked
- [x] T014 [US2] Project: real data, LFS/backup "Não configurado" (Not configured), rules marked as example

## Phase 5: User Story 3 - Wizard really creates (P2)

- [x] T015 [US3] `tauri-plugin-dialog` + `inspect_folder` command
- [x] T016 [US3] Source and Code steps with real data; Review with `axp` command and creation

## Phase 6: Polish

- [x] T017 clippy, tests, typecheck, build; app opened with a project created from the CLI and from the wizard
- [x] T018 CHANGELOG, tasks checked off, README
