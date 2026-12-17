# Feature Specification: Configurable paths

**Feature Branch**: `007-caminhos-configuraveis` (work done directly on `main`, as in the previous ones)

**Created**: 2026-12-16

**Status**: Completed (2026-12-16)

**Input**: Request from the owner on 2026-12-16: no path from their PC in the code; data folder,
passwords and the tasks' `axp.exe` configurable ("the path has to be configurable and the code
must not contain paths from my PC").

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Choose the data folder (Priority: P1)

On the first launch of the development app, with no `AXP_HOME` and no chosen folder, the app asks
for the data folder. The folder is remembered and can be changed in Settings (the app restarts). In
the installed app the default remains `%APPDATA%\AxChemy`, and it can also be changed.

**Independent Test**: with a temporary `AXP_LOCATION_FILE`, `axp home set <folder>` saves the
choice and `axp home` then shows it; a folder inside a Cargo `target/` is rejected; in a
debug build with nothing set the CLI explains how to choose.

### User Story 2 - Passwords and scheduler (Priority: P1)

Settings show where the passwords are kept (Windows Credential Manager by default;
`secrets.json` in the data folder only if the user chooses it) and which scheduler is used.

### User Story 3 - The tasks' `axp.exe` (Priority: P1)

The path of the `axp.exe` written into the tasks is detected (next to the app) or chosen in
Settings and via `axp schedule config --axp <path>`. Without `axp.exe`, the Schedules screen
shows "configure the axp path" with a button to Settings.

### User Story 4 - Nothing from the PC in the code (Priority: P1)

Texts, hints, examples, CLI help and documentation use generic examples. A test fails if
a path or project name from the owner's PC appears in the repository.

## Requirements

- **FR-001**: data folder: `--home`/`AXP_HOME` → chosen folder (location file)
  → in a debug build, none (the app asks, the CLI explains) → `%APPDATA%\AxChemy`. No
  path embedded at compile time (D-033).
- **FR-002**: location file: `AXP_LOCATION_FILE`, otherwise `axp-location.json` next to the
  executable (debug) or `%APPDATA%\AxChemy\location.json` (release).
- **FR-003**: data folder never inside a Cargo `target/` folder (marked by
  `CACHEDIR.TAG`).
- **FR-004**: `config.json` v6 with `settings`: password mode (`windows`/`file`), scheduler
  (`windows`/`folder`) and `axp.exe` path; empty = automatic (D-034).
- **FR-005**: CLI `axp home [set <folder>]`, `axp settings show|set`, `axp schedule config`.
- **FR-006**: real Settings screen; `axp.exe` warning with a button.
- **FR-007**: test that blocks paths and names from the owner's PC in the repository (D-035).

## Out of scope

- Migrating passwords between the Windows vault and `secrets.json` when changing the mode (the app warns).
- Moving the data when changing the folder (the app just starts using the new one).
