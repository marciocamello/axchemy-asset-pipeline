# Tasks: rclone remotes

**Input**: [spec.md](./spec.md), [plan.md](./plan.md)

## Phase 1: Base

- [x] T001 Experiments with isolated rclone in `target/rclone-exp`
- [x] T002 Spec, plan, tasks; decisions D-018 to D-022
- [x] T003 `config.json` v3 with `remotes[]`; `rclone.conf` resolution (D-018)
- [x] T004 `RcloneRunner` (program, config, env, no window) and version

## Phase 2: User Story 1 — register, edit, test (P1)

- [x] T005 Types and validation (`drive`, `sftp`, `s3`, `alias`), name, fields, secrets
- [x] T006 `dump` → `RemoteView` without secrets; create/update/remove
- [x] T007 Connection test with classification and ms; `about`
- [x] T008 Tests: local folder, closed port (SFTP/S3), secret never exposed, editing keeps the secret

## Phase 3: User Story 2 — Drive OAuth (P1)

- [x] T009 `authorize` (token between markers), writing the token, date; token state (7 days, warning at 2)
- [x] T010 Tests with a fake `rclone` and simulated dates

## Phase 4: User Story 3 — copy with limits (P2)

- [x] T011 `transfers` migration; limits (validation); `copy` with `--max-transfer` of what is left in 24 h
- [x] T012 Tests: nothing disappears at the destination; cap respected; expired token refuses

## Phase 5: Interfaces

- [x] T013 `Workspace::remote_*` with history
- [x] T014 CLI `axp remote ...` + isolated integration tests
- [x] T015 Tauri commands
- [x] T016 Real Remotes screen (list, registration, editing, test, authorize, limits, status)
- [x] T017 Real Overview alerts

## Phase 6: Wrap-up

- [x] T018 clippy, tests, typecheck, build; check in the real app with `rclone.conf` in `target/`
- [x] T019 CHANGELOG, README, tasks checked off, commit
