# Implementation Plan: Scheduler

**Spec**: [spec.md](spec.md) · **Date**: 2026-12-16

## Important limit

The owner's global instructions forbid reading or changing Windows settings. Task Scheduler
tasks live in `C:\Windows\System32\Tasks` and in the registry, so **no test and no
verification of this work registers or queries real tasks**, not even with a test prefix.
The Windows path is covered by tests of the XML and of the `schtasks` arguments (pure functions);
the first real registration is left to the owner, in the installed app, following the report's script.

## Architecture

- `crates/axp-core/src/schedule.rs`: types (`Schedule`, `ScheduleAction`, `Trigger`,
  `Weekday`, `LastRun`), validation, `next_run(trigger, local now)`, task XML
  (Task Scheduler 1.2, UTF-16 LE with BOM), `schtasks` arguments.
- `crates/axp-core/src/scheduler.rs`: `Scheduler { Windows { program }, Folder(PathBuf) }`
  with `register`, `unregister`, `exists`, `info`. Chosen by `Scheduler::for_home` (like the
  password vault, D-025).
- `migrations/0003_schedule_runs.sql`: `schedule_runs` table.
- `crates/axp-core/src/service_schedule.rs`: `Workspace::schedule_*`, `run_schedule` (dispatches
  to `run_job`, `check_repo`, `restore_test`, `copy_to_remote`), history.
- Path of `axp.exe` written into the task: `Workspace::with_axp_path` (CLI: its own executable;
  app: `axp.exe` next to the app executable, otherwise `axp` from PATH).
- CLI `axp schedule ...`, Tauri commands, Schedules screen.

## Constitution

- VII: tests with `AXP_HOME` in `target/test-tmp`; folder scheduler. IX: the app only deletes the
  `\AxChemy\<id>` task it created and the temporary XML it wrote itself in `<home>\tmp`.
