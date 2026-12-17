# Feature Specification: LFS backends

**Feature Branch**: `003-backends-lfs` (work directly on `main`, as in the previous ones)

**Created**: 2026-12-15

**Status**: Done (2026-12-15)

**Input**: Approved by the owner on 2026-12-15 ("Sim, começar a 003" — "Yes, start 003"): `.lfsconfig` per project,
connection test and migration between backends with SHA-256 verification.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Register and test a backend (Priority: P1)

The owner registers where the binaries live: a local folder (`X:\LFSStore\meujogo.git`), a Forgejo or
Gitea, GitHub LFS, Azure DevOps or any server with the Git LFS Batch API. Each backend is
just an `lfs.url` URL with a name. From the CLI (`axp lfs backend add`) or from the LFS backends screen, the owner
registers it and clicks "Testar" (Test), which says whether the backend responds, a credential is missing or it is
down.

**Why this priority**: without a registered backend there is nothing to apply to the project and nowhere to migrate to.

**Independent Test**: with a temporary `AXP_HOME`, register a local store (bare repository created
with `--init`) and an HTTP backend pointing to a local test server; test both.

**Acceptance Scenarios**:

1. **Given** an empty folder, **When** I run `axp lfs backend add casa --kind local --path <pasta>
   --init`, **Then** the folder becomes a bare repository and the backend appears in `axp lfs backend list`
   with the URL `file:///...`.
2. **Given** a local backend whose folder is not a bare repository, **When** I test it, **Then** the
   test fails saying the folder must be a bare repository (otherwise git-lfs writes into the
   parent folder's repository).
3. **Given** an HTTP backend that answers the Batch API, **When** I test it, **Then** the result is "ok".
4. **Given** a server that asks for a credential and no credential is saved, **When** I test it, **Then** the
   result is "credential", without opening a prompt in the terminal.
5. **Given** a backend used by a project, **When** I try to remove it, **Then** the removal is
   refused, saying which project uses it.

---

### User Story 2 - Apply a backend to a project (Priority: P1)

The project has no `.lfsconfig` yet. The owner runs `axp lfs use meujogo casa` (or picks the backend
in the project's LFS tab). The app writes the `.lfsconfig` in the project folder with the backend's `lfs.url`,
in UTF-8 without BOM, and records the project → backend link.

**Why this priority**: it is the basic use: tell git-lfs where to send the binaries.

**Independent Test**: temporary project with no LFS objects; apply a backend; check the file and
`axp lfs status`.

**Acceptance Scenarios**:

1. **Given** a project without `.lfsconfig` and without LFS objects, **When** I apply a backend, **Then** the
   `.lfsconfig` now has `[lfs] url = <url>` and `axp lfs status` shows the backend.
2. **Given** a `.lfsconfig` with other keys, **When** I apply a backend, **Then** only `lfs.url`
   changes and the other keys stay.
3. **Given** a `.lfsconfig` written with a BOM by another editor, **When** I open the status, **Then** the app
   warns about the BOM; when rewriting, it writes without BOM.

---

### User Story 3 - Migrate a project between backends (Priority: P1)

The project already has objects in backend A. The owner asks to move to B
(`axp lfs use meujogo casa`, or "Migrar" (Migrate) on the screen). The app:

1. downloads all objects from A (`git lfs fetch --all`);
2. verifies the SHA-256 of each local object;
3. sends everything to B (`git lfs push --all`);
4. downloads everything from B into a separate temporary clone and verifies the SHA-256 again;
5. only then rewrites the `.lfsconfig` with B's URL.

Nothing is deleted in A and the Git history is not rewritten. With `--dry-run` ("Simular migração" — Simulate migration) the
app shows the plan (source, destination, how many objects and bytes) without transferring anything.

**Why this priority**: it is the reason the app exists: switching backend without fear of losing a binary.

**Independent Test**: two bare local stores in a temporary folder, project with objects in A;
migrate to B; check objects in B, new `.lfsconfig` and A intact. Repeat with an object
missing in A and check that the `.lfsconfig` does not change.

**Acceptance Scenarios**:

1. **Given** a project with 2 objects in A, **When** I simulate the migration to B, **Then** I see
   source, destination, "2 objects" and the total bytes, and nothing is transferred or written.
2. **Given** the same project, **When** I migrate, **Then** the 2 objects exist in B, the `.lfsconfig`
   points to B, A still has the 2 objects and the activity records the migration.
3. **Given** an object that exists nowhere, **When** I migrate, **Then** the migration stops at the
   step that failed, the `.lfsconfig` still points to A and the activity records the error.
4. **Given** a B that loses an object between the upload and the verification, **When** I migrate, **Then** the
   verification flags the object and the `.lfsconfig` does not change.

### Edge Cases

- Project folder is not a Git repository: applying a backend only writes the `.lfsconfig` (no objects
  to migrate); the status shows "no Git repository".
- `.lfsconfig` points to a URL that belongs to no registered backend: the status shows the URL and
  "not registered"; the migration uses that URL as the source.
- Applying the backend the project already uses: nothing to do, no error.
- Local store whose path has a space or an accent: the `file:///` URL is built with `/` and accepted by
  git-lfs.
- Credentials: the app never stores a password or token; git uses its own credential manager.
  `GIT_TERMINAL_PROMPT=0` prevents a prompt stuck in the terminal.
- Long migration: the screen shows it is in progress; detailed progress is left for later.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The configuration MUST move to version 2, with `backends[]` and the
  `projects[].lfs.backend` link. A v1 config MUST be read and rewritten as v2 on the next write.
- **FR-002**: A backend MUST have `id`, `name`, `kind` (`local`, `forgejo`, `github`, `azure`,
  `http`) and `url` (the `lfs.url`). The `kind` only helps build the URL and describe the backend; all
  are treated as `lfs.url` by git-lfs.
- **FR-003**: `axp lfs backend add <id> --kind <k>` MUST build the URL from `--path`
  (local), `--server` + `--repo` (forgejo), `--repo` (github, `dono/nome`; azure,
  `org/projeto/repo`) or `--url` (http). `--init` MUST create the bare repository of a local store
  if the folder does not exist or is empty.
- **FR-004**: `axp lfs backend list|show|remove|test` MUST exist, with `--json`. `remove` MUST
  refuse a backend in use.
- **FR-005**: The test of a local store MUST check that the folder exists, is a bare repository
  at exactly that path and is writable. The test of an HTTP backend MUST ask
  git-lfs for a nonexistent object and classify the answer as `ok`, `auth`, `unreachable` or `error`.
- **FR-006**: `axp lfs status <projeto>` MUST show the current URL in the `.lfsconfig`, the matching
  registered backend, whether the folder is a Git repository, how many LFS objects exist in the refs and
  whether the `.lfsconfig` has a BOM.
- **FR-007**: `axp lfs use <projeto> <backend> [--dry-run]` MUST apply or migrate according to
  US2 and US3. The `.lfsconfig` MUST be written only after all steps pass
  (principle V) and MUST be UTF-8 without BOM, with LF.
- **FR-008**: The migration MUST verify the SHA-256 of the local objects and of the objects downloaded from the
  destination in a temporary clone without alternates (`--no-local`), in `<home>/tmp`, deleted at the end.
- **FR-009**: The migration MUST NOT delete objects in the old backend, rewrite history or
  commit. The result MUST include the command for the user to commit the `.lfsconfig`.
- **FR-010**: Every git call MUST be a process (`git`, `git lfs`), with
  `GIT_TERMINAL_PROMPT=0` and without opening a console window in the app.
- **FR-011**: The app MUST expose the same use cases as Tauri commands. The LFS backends screen
  MUST list the real backends, register, test, remove and simulate/migrate. The project's LFS tab
  MUST show the status and allow applying or switching the backend. The wizard's LFS backend step MUST
  allow picking a registered backend.
- **FR-012**: Each action (register, remove, apply, migrate) MUST record an activity with the
  equivalent `axp` command.

### Key Entities

- **Backend**: `id`, `name`, `kind`, `url`, `created_at`.
- **Project.lfs**: `{ backend: <id> }`, optional.
- **LfsStatus**: `lfsconfig_url`, `backend` (id or null), `git_repo`, `objects`, `bytes`,
  `lfsconfig_bom`.
- **TestResult**: `status` (`ok` | `auth` | `unreachable` | `not_bare` | `missing` | `error`),
  `message`.
- **MigrationPlan / MigrationReport**: source, destination, objects, bytes, steps with result,
  `lfsconfig_written`, `commit_hint`.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A migration between two local stores ends with all objects verified by
  SHA-256 at the destination and not a single object fewer at the source.
- **SC-002**: On every migration failure the `.lfsconfig` stays byte-for-byte identical to before.
- **SC-003**: Tests only use repositories and stores in `target/`, with `GIT_CONFIG_GLOBAL`,
  `GIT_CONFIG_NOSYSTEM` and `HOME` isolated; nothing reads or writes the real Git config (principle VII).
- **SC-004**: `cargo clippy -D warnings`, `cargo test`, `pnpm typecheck` and `pnpm build` pass.

## Assumptions

- A backend is a concrete URL. For GitHub, each repository is a backend. Templates with
  `{proj}` in the URL are left for later, if they are needed.
- Storage rules (`.gitattributes`/`.gitignore`) are not part of this spec; they stay as
  examples and become a spec of their own.
- Locks, "Verificar integridade" (Verify integrity), "Sincronizar" (Sync) and "Clonar e restaurar" (Clone and restore) are not part of this spec.
- The app does not commit or push code; it shows the command.
