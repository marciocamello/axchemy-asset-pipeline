# Feature Specification: Scheduler

**Feature Branch**: `006-agendador` (work done directly on `main`, as in the previous ones)

**Created**: 2026-12-16

**Status**: Completed (2026-12-16)

**Input**: Approved by the owner on 2026-12-16 ("Yes, start 006"): scheduling through the
Windows Task Scheduler calling `axp`, testing only with test tasks.

## Scope

Schedules for the actions that already exist: running a backup job (`axp backup run`),
checking a repository (`axp backup check`), restore test (`axp backup restore-test`)
and copying a folder to a remote (`axp remote copy`). Each schedule becomes a task in the
Windows Task Scheduler in the `\AxChemy\` folder, which runs `axp schedule exec <id>`.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Create and view schedules (Priority: P1)

The owner creates a daily schedule (e.g. 03:00) or a weekly one (days and time) for a job,
with the options "run if missed", "only on AC power" and "only with network". The list shows
the next run, the last result and whether the task is registered in the Task Scheduler.

**Independent Test**: with a temporary `AXP_HOME`, create, list, change the time, disable,
enable and remove; check the task XML (trigger, options, command).

### User Story 2 - Run and record (Priority: P1)

The task calls `axp schedule exec <id>`, which runs the action, records each run (start, end,
result, message, origin) in SQLite and updates the last result. "Run now" does the same from
the app or via `axp schedule run <id>`.

**Independent Test**: backup schedule for a repository in `target/`; `exec` and `run`
record runs; an action with an error records "failed" with the message.

### User Story 3 - Only what belongs to the app (Priority: P1)

Removing or disabling touches only the `\AxChemy\<id>` task that the app itself created. The
task name is always built by the app from a validated id; no other folders.

## Requirements

- **FR-001**: `config.json` v5 with `schedules[]`: id, action, trigger (daily/weekly + time),
  `run_if_missed`, `ac_only`, `network_only`, `enabled`, `last_run`.
- **FR-002**: in the installed app (default data folder) the tasks go to the Windows Task
  Scheduler via `schtasks /Create /XML /TN \AxChemy\<id> /F`, `/Delete`, `/Run`,
  `/Query`. With a test or development data folder, the "scheduler" is the folder
  `<data folder>\scheduler` with the XML of each task; nothing goes to Windows (D-028).
- **FR-003**: next run computed by the app from the trigger and the local time.
- **FR-004**: runs in the SQLite `schedule_runs` table, in addition to the action history.
- **FR-005**: CLI `axp schedule info|list|show|add|set|enable|disable|remove|run|exec|runs`,
  all with `--json`.
- **FR-006**: Schedules screen (list, create, edit time and options, enable/disable,
  run now, recent runs); Overview and sidebar with the scheduler state.
- **FR-007**: tests never register tasks in the real Windows Task Scheduler, nor read its
  tasks; they use the folder scheduler in `target/`.

## Out of scope

- Triggers other than daily and weekly (at logon, on idle).
- Running without a logged-in user (would require the Windows password or S4U).
