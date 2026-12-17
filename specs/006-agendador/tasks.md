# Tasks: Scheduler

## Phase 1 — Setup

- [x] T001 Spec, plan, tasks; decisions D-028 to D-030

## Phase 2 — Foundations

- [x] T002 `schedule.rs`: types, validation, next run, XML, schtasks arguments; tests
- [x] T003 `scheduler.rs`: Windows scheduler and folder scheduler; `config.json` v5
- [x] T004 `schedule_runs` table

## Phase 3 — Service

- [x] T005 `Workspace::schedule_*` (add, set, enable/disable, remove, list, runs)
- [x] T006 `run_schedule` (exec and "run now") with history; lifecycle tests

## Phase 4 — Clients

- [x] T007 CLI `axp schedule ...` + integration tests
- [x] T008 Tauri commands; Schedules screen; Overview and sidebar

## Phase 5 — Wrap-up

- [x] T009 clippy, tests, typecheck, build; check in the development app
- [x] T010 CHANGELOG, README, tasks checked off, commit
