# Feature Specification: Backups with Restic

**Feature Branch**: `005-backups-restic` (work directly on `main`, as in the previous ones)

**Created**: 2026-12-15

**Status**: Done (2026-12-15)

**Input**: Approved by the owner on 2026-12-15 ("Sim, começar a 005" — "Yes, start 005"): the three backup layers,
snapshots, verification and restore, testing only with temporary Restic repositories.

## Layers

1. **Local LFS store**: the source. Only shown as state (backend, folder, size).
2. **Restic of the LFS store → remote**: the store's bare repository goes to a Restic repository
   on an rclone remote (`rclone:<remote>:<pasta>`).
3. **Project folder → remote, daily**: in Restic format (deduplicated, with history) or Zip
   per day (`<projeto>-AAAA-MM-DD.zip`, i.e. YYYY-MM-DD), without `DerivedDataCache`, `Intermediate`, `Binaries`,
   `Saved` and `.git/lfs` (the LFS binaries already go through layer 2).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Restic repositories (Priority: P1)

The owner registers a Restic repository on a remote (creating it with `init` or opening one that already
exists). The password goes into the Windows Credential Manager (or is imported from a file) and
never appears on screen, in output or in the history. The owner picks the cache folder and the retention.

**Independent Test**: with temporary `AXP_HOME`, `rclone.conf` and repository: register with
`--init`, open again with the right password (OK) and with the wrong one ("password" error).

**Acceptance Scenarios**:

1. **Given** a local folder remote, **When** I register `teste` with `--init`, **Then** the
   repository is created at `rclone:<remote>:<pasta>`, the password goes to the password vault and the list shows
   the repository as "open".
2. **Given** an existing repository, **When** I register without `--init` with the wrong password,
   **Then** the app refuses with "wrong password" and nothing is written.

### User Story 2 - Backup of layers 2 and 3 (Priority: P1)

The owner turns on layer 2 for an LFS store and layer 3 for a project, and runs "backup now".
They see progress, the snapshot created, bytes sent, and the history records the equivalent command.

**Acceptance Scenarios**:

1. **Given** a project with `Saved/` and `Intermediate/`, **When** I run layer 3 in Restic,
   **Then** the snapshot has the tags `axp`, `camada:3`, `projeto:<id>` and does not contain the excluded
   folders.
2. **Given** layer 3 in Zip, **When** I run it twice on the same day, **Then** the first one sends
   `<projeto>-AAAA-MM-DD.zip` and the second does not overwrite it (it warns that today's already exists).
3. **Given** the remote's 24 h cap is used up or the Drive token is expired, **When** I run,
   **Then** the backup does not even start.

### User Story 3 - Snapshots, verification and restore (Priority: P1)

The owner lists snapshots by project/layer, runs `restic check` with a sample of the data, restores
a snapshot to a NEW folder (never overwrites) and runs a restore test.

**Acceptance Scenarios**:

1. **Given** snapshots of two projects, **When** I filter by project, **Then** only that project's appear.
2. **Given** a destination folder that already exists and is not empty, **When** I restore, **Then** the
   app refuses.
3. **Given** a snapshot, **When** I run the restore test, **Then** the app restores into its own temporary
   folder, checks files and bytes with `--verify` and reports the result.

### User Story 4 - Retention (Priority: P2)

The policy (`--keep-daily/weekly/monthly/last`) is configured and shown; the simulation
(`forget --dry-run`) shows what would be removed. Applying it (`forget --prune`) only with the
"permitir limpeza" (allow cleanup) option turned on for the repository and confirmation by typing the id.

## Requirements *(mandatory)*

- **FR-001**: repositories at `rclone:<base do remote>/<pasta>`; `init` optional; opening validates the password.
- **FR-002**: password in the Windows Credential Manager (target `axp/restic/<id>`); import
  from a file; never in command-line arguments, output, screen or history (passed through
  `RESTIC_PASSWORD` only to the restic process).
- **FR-003**: cache configurable per repository (`--cache-dir`).
- **FR-004**: backup jobs: layer 2 (local LFS store → repository) and layer 3 (project →
  Restic repository or Zip on a remote), with editable default exclusions.
- **FR-005**: backup with `restic --json`; progress; summary (files, bytes, snapshot).
- **FR-006**: the remote's limits apply: `--bwlimit` passed on to rclone, 24 h cap added up
  with what was already sent, expired token refuses.
- **FR-007**: snapshots listed by tag (`axp`, `camada:N`, `projeto:<id>`, `backend:<id>`).
- **FR-008**: `restic check` with configurable `--read-data-subset`.
- **FR-009**: restore only to a new or empty folder, with `--overwrite never`.
- **FR-010**: restore test in a temporary folder of the app, with `--verify` and checking of
  files and bytes; the temporary folder is removed by the app itself at the end.
- **FR-011**: retention configurable and simulable; applying only with `allow_prune` and confirmation.
- **FR-012**: `axp backup ...` CLI with parity and `--json`; history for each action.
- **FR-013**: Backups screen and Overview with real data.

## Success Criteria *(mandatory)*

- **SC-001**: the cycle register → backup → list → check → restore → restore test runs
  in the tests with repositories in `target/`.
- **SC-002**: no password appears in output, history or the screen's JSON (verified in a test).
- **SC-003**: no test touches real Restic repositories, the real Drive, the real `rclone.conf` or the real Credential
  Manager.

## Assumptions

- The daily schedule (running on its own at 03:00) belongs to spec 006; here the backup is manual.
- In development and in the tests (a data folder that is not the default one), the passwords live in
  `<pasta de dados>\secrets.json` (`<data folder>\secrets.json`), never in the Windows password vault (D-025).
