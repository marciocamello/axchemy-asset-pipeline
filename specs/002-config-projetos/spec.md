# Feature Specification: Configuration and projects

**Feature Branch**: `002-config-projetos` (work directly on `main`, as in 001)

**Created**: 2026-12-15

**Status**: Done (2026-12-15)

**Input**: Order approved by the owner on 2026-12-15 ("Sim, começar a 002" — "Yes, start 002"): configuration in versioned
JSON, inventory in SQLite, `axp project create/list`, and the Overview, Project and
New project screens wired to the core.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Register an Unreal project from the CLI (Priority: P1)

The owner (or an agent) runs `axp project create meujogo --path X:\...\MeuJogo
--repo dono/meujogo`. `axp` checks that the folder exists and has a `.uproject`,
reads the engine version, writes the project to the configuration and records the action in the history.
`axp project list` and `axp project show meujogo` show what was written, with stable `--json`.

**Why this priority**: it is the base for all other specs (LFS, remotes, backups work on
registered projects) and it fulfills principle II (the CLI exists before the screen).

**Independent Test**: with `AXP_HOME` in a temporary folder, create, list, show and remove a
sample project; check `config.json` and the history.

**Acceptance Scenarios**:

1. **Given** a folder with `Jogo.uproject`, **When** I run `axp project create jogo --path <pasta>`,
   **Then** the project appears in `axp project list` with name "Jogo" and the engine read from the file.
2. **Given** a project `jogo` already registered, **When** I try to create another with the same id, **Then** the
   command fails with a clear message and a non-zero exit code, without changing the config.
3. **Given** a folder without `.uproject`, **When** I try to register it, **Then** the command fails saying
   it is not an Unreal project.
4. **Given** a registered project, **When** I run `axp project remove jogo`, **Then** it leaves the
   configuration and **no file in the project folder is touched**.

---

### User Story 2 - See the real projects in the app (Priority: P1)

The Overview lists the projects from the configuration (no longer the mock) and the recent activity comes from the
SQLite history, with the `axp` command of each action. The Project screen shows the real data
(folder, engine, repository) and makes clear what is not configured yet (LFS backend in 003,
backup in 005).

**Why this priority**: it is the first real use of the app.

**Independent Test**: register a project from the CLI and open the app: it appears in the Overview and
on the Project screen.

**Acceptance Scenarios**:

1. **Given** no projects, **When** I open the Overview, **Then** I see an empty state with the
   "+ Novo projeto" (+ New project) button and the `axp project create` command.
2. **Given** a project created from the CLI, **When** I open the app, **Then** it appears in the table and the
   activity item shows `axp project create <id>`.
3. **Given** a project screen, **When** I look at the LFS backend card, **Then** it says "Não
   configurado" (Not configured) and points to spec 003, with no invented data.

---

### User Story 3 - Create a project from the wizard (Priority: P2)

In the wizard, the Source step has a button to choose the folder; the app reads the `.uproject` and fills in
name, suggested id and engine. The Code step asks for the GitHub repository and the branch. The LFS backend,
Rules and Backup steps stay visual and say in which spec they start to apply. The Review shows the
equivalent `axp` command and the "Criar projeto" (Create project) button really writes, leading to the project screen.

**Why this priority**: same action as US1 through the interface (principle II).

**Independent Test**: create a project from the wizard and check with `axp project list`.

**Acceptance Scenarios**:

1. **Given** the Source step, **When** I choose a folder with `.uproject`, **Then** name, id and
   engine appear filled in.
2. **Given** an invalid folder, **When** I move forward, **Then** I see the error and don't get past step 1.
3. **Given** the Review, **When** I click "Criar projeto" (Create project), **Then** the project is written, the
   activity records the action and the app opens the project screen.

### Edge Cases

- Missing `config.json`: treated as an empty configuration; created on the first registration.
- `config.json` with a `version` higher than supported: clear error, nothing is overwritten.
- Corrupted `config.json`: clear error with the file path; nothing is overwritten.
- Interrupted write: atomic write (temporary file + rename), no half-written config.
- More than one `.uproject` in the folder: error asking to point to the file.
- Invalid id: only lowercase letters, digits and `-`, 1 to 40 characters, starting with a letter.
- Folder registered in another project: error, the same folder cannot be two projects.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The core MUST resolve the data folder (`home`) like this: the `AXP_HOME` variable if
  set; otherwise, in a development build, the workspace's `target/axp-dev-home`; otherwise
  `%APPDATA%\AxChemy`. App and CLI use the same rule.
- **FR-002**: The configuration MUST live in `<home>/config.json`, UTF-8 without BOM, LF, with a
  `version` field (1), written atomically.
- **FR-003**: The action history MUST live in `<home>/axchemy.db` (SQLite), table `activity`
  with time (UTC, RFC 3339), result, action, detail and equivalent `axp` command, created by a
  versioned migration.
- **FR-004**: `axp project create <id> --path <pasta> [--name] [--repo owner/nome] [--branch]`
  MUST validate id, folder and `.uproject`, write the project and record the activity.
- **FR-005**: `axp project list`, `axp project show <id>` and `axp activity list [--limit]` MUST
  exist, all with `--json`.
- **FR-006**: `axp project remove <id>` MUST remove only the record; it never deletes files.
- **FR-007**: Registration MUST happen only after full validation; the configuration is written
  before the history, and a failure in the history does not undo the registration but is reported (principle V:
  state only changes after it is confirmed).
- **FR-008**: The app MUST expose the same use cases as thin Tauri commands over `axp-core`
  and the Overview, Project and New project screens MUST use them.
- **FR-009**: Data from areas not implemented yet (LFS store, Drive, backups, destinations, rules)
  MUST appear marked as "Exemplo" (Example) or "Não configurado" (Not configured), never as if they were real.
- **FR-010**: Outside the app (browser, `pnpm dev`), the screens MUST keep working with the mock
  for visual review.

### Key Entities

- **Home**: AxChemy data folder (config + database).
- **Config** (v1): `version`, `projects[]`.
- **Project**: `id`, `name`, `path`, `uproject` (file name), `engine` (the `.uproject`
  association, optional), `code` (`repo` `owner/nome` optional, `branch`), `created_at`.
- **Activity**: `id`, `at`, `status` (`ok`/`error`/`info`), `action`, `detail`, `cli`.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A project created from the CLI appears in the app, and one created from the app appears in the CLI.
- **SC-002**: All tests pass without touching `%APPDATA%`, `HOME` or any folder outside the
  project (principle VII).
- **SC-003**: `cargo clippy -D warnings`, `cargo test`, `pnpm typecheck` and `pnpm build` pass.

## Assumptions

- A project's LFS backend is left for 003; in this spec the project has no LFS configured.
- Checking the GitHub repository (exists, access) waits until there is git
  integration; here only the `owner/nome` format is validated.
- The machine name comes from `COMPUTERNAME`; the scheduler shows as "não configurado" (not configured) until 006.
