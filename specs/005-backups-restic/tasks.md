# Tasks: Backups with Restic

## Phase 1 — Preparation

- [x] T001 Experiments with isolated restic in `target/restic-exp`
- [x] T002 Spec, plan, tasks; decisions D-024 to D-027

## Phase 2 — Foundations

- [x] T003 `SecretStore` (Credential Manager / file) and tests with a file
- [x] T004 `ResticRunner` (env, password through a variable, cache, timeout, JSON, errors)
- [x] T005 `config.json` v4: `repos[]`, `jobs[]`; validation; default exclusions

## Phase 3 — US1 Repositories

- [x] T006 register (init/open), list, remove, password (password vault/file)
- [x] T007 Tests: init, wrong password, nonexistent repository, password never exposed

## Phase 4 — US2 Backup

- [x] T008 layer 2 and 3 jobs; Restic backup with tags, exclusions, limits
- [x] T009 Zip per day in streaming (`rclone rcat`), without overwriting
- [x] T010 Tests: exclusions, tags, the day's zip, cap and token

## Phase 5 — US3/US4 Snapshots, check, restore, retention

- [x] T011 snapshots by tag; check with subset; restore to a new folder; restore test
- [x] T012 retention: simulate; apply only with `allow_prune` and confirmation
- [x] T013 Tests for the whole cycle

## Phase 6 — Interfaces

- [x] T014 `Workspace::backup_*` with history
- [x] T015 CLI `axp backup ...` + integration tests
- [x] T016 Tauri commands; real Backups screen; Overview (last backup)

## Phase 7 — Wrap-up

- [x] T017 clippy, tests, typecheck, build; check in the real app with repositories in `target/`
- [x] T018 CHANGELOG, README, tasks checked off, commit
