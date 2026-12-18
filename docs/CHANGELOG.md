# Changelog

Record of what was delivered, by spec. Format inspired by
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Pending

- Next spec: draft of the New project wizard saved in the data folder, "Save and
  exit", resuming from the Overview and Projects, and return to the right step with the newly
  created backend already selected (`docs/BACKLOG.md`, B-001).

### Release v0.1.0 (spec 011, 2026-12-18)

- **Any Git repository** (B-011, D-049): a project is any folder at the root of a Git
  repository; Unreal is an optional kind detected from the `.uproject`.
  `axp project create --kind generic|unreal`; `list` and `show` print the kind; the wizard shows
  the detected kind. `config.json` v9 (older configs read as Unreal).
- **English core and CLI** (B-010, D-050): errors, results, progress, logs, the CLI help and output
  and the app's operation titles are in English; decimal point in sizes and times.
- **CI** (D-051): Windows workflow with fmt, clippy, the whole test suite (with git-lfs, rclone and
  restic) and the frontend checks, on every pull request.
- **Releases** (D-051): a `vX.Y.Z` tag builds the NSIS and MSI installers (with `axp.exe`), a CLI
  zip and `SHA256SUMS.txt` as a draft GitHub Release.
- Clippy 1.100 lints fixed; `homepage` points to the website.

### Guides (2026-12-17)

- `docs/guides/`: 14 step-by-step tutorials (app and CLI side by side) covering every flow the
  app offers, plus a one-page recipe "Git + Google Drive + Restic".
- `docs/cli-reference.md`: the `axp` command reference in English. All `axp` lines in the
  guides were parsed against the current CLI.

### Open source (2026-12-17)

- README in English and `README.pt-BR.md`; `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`,
  `SECURITY.md`, dual MIT OR Apache-2.0 license (D-047), issue and PR templates, `docs/ROADMAP.md` (D-046).
- Neutral examples in place of the old project id; broader test for paths from the PC.
- All documentation translated to English (docs, specs, constitution, AGENTS); only
  `README.pt-BR.md` stays in Portuguese (D-048). Neutral drive letters (X:) in test paths.

### Preferences and portability (spec 010, 2026-12-16)

- Selects with the arrow in the right place (12 px from the edge) and room so the text does not
  touch it.
- Light, dark or system theme in Settings → Appearance and
  `axp settings set --theme` (D-043).
- Interface in Portuguese or English (Settings → Appearance, `axp settings set --language`);
  all screens translated; core and CLI messages remain in Portuguese (D-044, B-010).
- Export and import the configuration: `.axpbackup` file with projects, backends, remotes,
  repositories, jobs, schedules and history; passwords and remotes only if requested, encrypted
  with their own password; import with a preview, without deleting anything and with a copy of
  the previous state (D-045). CLI `axp config export|import`.
- Outlined buttons no longer get white text on hover in the light theme.

### Progress, log and debugging (B-008, 2026-12-16)

- **Activity** panel in the corner of the screen: every long operation (migrate LFS, verify,
  sync, restore, backup, Restic check/restore/cleanup, remote and backend tests, schedule run
  now) shows the phase, the bar with objects and bytes, the speed, the time remaining, the
  completed phases and the live log, with copy and open the file. The same card appears inside
  the panel that started the action.
- Log file per operation in `<data folder>\logs`, with each git, restic and rclone command, the
  time and the error; passwords and tokens become `***` (D-042).
- Debug mode in Settings (`axp settings set --debug on`): full output of the commands and
  `GIT_TRACE`. "Open the logs folder" button.
- CLI: `--verbose` (phases and progress on stderr) and `--log-file <file>` on any command.
- Daily log in `<data folder>\logs\app_YYYY-MM-DD.log`: what the app and `axp` did, how long it
  took and what failed, without passwords; "Copy today's log" in Settings.
- Confirmations in a dialog in the center of the screen, with what is going to happen; result of
  the migration, the restore and the verification with problems in a dialog, with "View log";
  failures of backup, check, restore, cleanup, remote test and schedule too.
- Loading line at the top, "Loading…" or the error on screens, dedicated screen for an invalid
  route or unexpected error; toasts at the top, colored and with a close button.
- Migration steps: `origem` (source not queried) and `conferir_store` (folder-only mode).
- The Activity panel collapses on its own 8 s after everything finishes (stays open with the
  mouse over it) and no longer covers the page buttons; the "Layer 1" card shows the store folder
  and how many projects use it, not the `{repo}.git` template.

### Fixes after spec 009 (2026-12-16)

- Shared LFS backend: the local store is the folder and each project gets
  `<folder>\<repo>.git`; GitHub/Forgejo per owner, Azure per org/project, HTTP with `{repo}`;
  a repository repeated across projects is refused; `config.json` v8 converts the old backends
  without changing the `lfs.url` of any project (D-040).
- Migration that does not depend on the source: skips the download when everything is already
  in the folder; `axp lfs use --from-local` / "Use only the files in this folder" uploads what
  exists, verifies it and lists what is missing before switching the `.lfsconfig`
  (`--accept-missing` to accept) (D-041).
- Wizard: no backend comes preselected; project repository name with the resulting URL and a
  conflict warning; "+ New backend" opens the form in the step itself and returns with it
  selected; "Register without changing the backend now".
- The suggested main branch is the remote's default, not the one of the current checkout.
- In-place creation: "+ New backend" in the project's LFS tab and in Backends; "+ New remote"
  when creating a Restic repository; "+ New repository", "+ New remote" and "+ New LFS store"
  when creating a backup job; "+ New job/remote/repository" when scheduling. The created item
  comes back selected; no screen sends you away to create it elsewhere. With no destination
  chosen, "Use only the files in this folder" is disabled with the reason.
- Projects in the sidebar opens the list (folder, code, LFS, backup, search); the project only
  opens when clicked. Shortcuts on the project cards switch tabs instead of leaving the screen;
  switching backends does not preselect a project or destination.

### Spec 009 — Complete project screen (completed on 2026-12-16)

- Real top buttons: Open folder (Explorer), Verify integrity (objects, SHA-256, pointers and
  backend, read-only, with a report) and Sync (preview of what is missing in the backend and of
  the code state, then `git lfs push --all` with verification) (D-039).
- Backup tab: jobs of the project and of its store, last result, "Run now", latest snapshots
  and shortcuts to create what is missing.
- History and restore tab: recent commits, app actions on the project and restoring a version
  to a new folder with SHA-256 verification (never overwrites).
- "Copy instructions for AGENTS.md" copies the text to the clipboard.
- Rules tab warns that it is still the example template (B-003).
- CLI: `axp project open|check|sync|history|restore|agents`.

### Spec 008 — Usability and a Git remote from any server (completed on 2026-12-16)

- The code remote is the Git URL of any server (`https://`, `ssh://`, `git@host:...`,
  `file://`, folder), with the server detected and a URL with a password refused;
  `config.json` v7 migrates the old `owner/name` to `https://github.com/owner/name.git`;
  CLI `--remote` (accepts `--repo`) (D-036).
- New project reads the `origin` and the branch when the folder is already a Git repository.
- `axp tools` and Tools panel (git, git-lfs, rclone, restic: version or install command);
  getting started checklist in the Overview.
- Forms with placeholder, hint, actionable error after editing and "Missing: …" on disabled
  buttons; "How to set up" panels (backends, remotes and Google OAuth, backups, schedules, Git
  remote); technical terms explained; remove and migrate with standardized confirmation
  (D-037). Audit in `specs/008-usabilidade/ux-audit.md`.
- Google Drive without its own OAuth client: uses rclone's shared client, with a slowness
  warning and a link to the step by step; 7-day deadline only with your own client (D-038).

### Spec 007 — Configurable paths (completed on 2026-12-16)

- Data folder without a path built into the compilation: `--home`/`AXP_HOME` → chosen folder
  → `%APPDATA%\AxChemy` in the installed app; in development the app asks for the folder on the
  first start and the CLI explains how to choose. A folder inside a Cargo `target/` is refused
  (D-033).
- `config.json` v6 with `settings`: password vault (Windows Credential Manager by default,
  `secrets.json` only if chosen), scheduler (Windows or files only) and the path of the
  `axp.exe` used by the tasks (detected or chosen) (D-034).
- CLI: `axp home set <folder>`, `axp settings show|set`, `axp schedule config --axp`.
- App: real Settings screen (data folder with restart, passwords, scheduler, `axp.exe`);
  Schedules with "set up the axp path" and a button to Settings.
- Texts, examples, help and documentation without paths or project names from the owner's
  machine; the `sem_caminhos_do_pc` test blocks them from coming back (D-035).

### Spec 006 — Scheduler (completed on 2026-12-16)

- `axp-core`: schedules for backup, verification, restore test and copy to remote; daily and
  weekly triggers, "run if missed", "only on AC power", "only with network";
  `config.json` v5 with `schedules[]` (D-029).
- Installed app: tasks `\AxChemy\<id>` in the Windows Task Scheduler via `schtasks` with XML;
  a test/development data folder uses a folder scheduler (`<data folder>\scheduler`) and never
  touches Windows (D-028). Removing only touches the tasks the app created.
- The task runs `axp schedule exec <id>`; each run (start, end, origin, result, message) goes
  to the `schedule_runs` table in SQLite (D-030). Next run computed by the app.
- CLI: `axp schedule info|list|show|add|set|enable|disable|remove|run|exec|runs` and global
  `--home`.
- App: Schedules screen (create, edit time and options, enable/disable, run now, recent runs);
  Overview with an alert for a failed schedule or missing task; sidebar with the scheduler
  state.
- Smaller development builds (D-031) and `cargo clean` when closing each spec (D-032).
- Tests only with the folder scheduler in `target/`; no real task registered.

### Spec 005 — Backups with Restic (completed on 2026-12-15)

- `axp-core`: Restic repositories on rclone remotes (`rclone:<remote>:<root>/<folder>`),
  created (`init`) or opened; `config.json` v4 with `repos[]` and `jobs[]` (D-024).
- Password in the Windows Credential Manager (`axp/restic/<id>`) or, in a test/development data
  folder, in `<data folder>\secrets.json`; reaches restic only through `RESTIC_PASSWORD` in the
  child process; import from a file; never on screen, in the history or in the config (D-025).
  Configurable cache per repository.
- Layer 2 (local LFS store → Restic) and layer 3 (project folder → Restic or Zip per day),
  default exclusions `DerivedDataCache`, `Intermediate`, `Binaries`, `Saved`, `.git/lfs`; tags
  `axp`, `camada:N`, `job:<id>`, `projeto:`/`backend:`; progress through `restic --json`;
  24 h cap and Drive token checked before running.
- Zip per day streamed to `rclone rcat` (`<project>-YYYY-MM-DD.zip`), without a temporary file
  and without overwriting the one of the day (D-026).
- Snapshots by layer/project/job; `restic check --read-data-subset`; restore only to a new or
  empty folder, outside the project folders; restore test in a temporary folder verified
  against `restic stats`.
- Configurable and displayed retention; `forget` only simulates, and applying (`--prune`)
  requires the repository's permission turned on and confirmation with the id (D-027).
- CLI: `axp backup info|repo|job|run|snapshots|check|restore|restore-test|forget`.
- App: real Backups screen (layers, jobs with progress, repositories, retention, snapshots,
  restore) and Overview with the last backup, the destinations and an alert for a failed
  backup.
- Tests only with Restic repositories and temporary local remotes in `target/`.

### Spec 004 — rclone remotes (completed on 2026-12-15)

- `axp-core`: remotes in `rclone.conf` (Google Drive with its own OAuth client, SFTP/Storage
  Box, S3/R2/B2 and local folder) through `rclone config create/update/delete`, never exposing
  secrets; app settings per remote in `config.json` v3 (root folder, transfers, bandwidth,
  24 h cap, OAuth Testing mode, last test) (D-018, D-019).
- Classified connection test (OK, OK with new folder, credential, offline, error) with timing;
  space through `rclone about` on demand (D-022).
- Drive OAuth through `rclone authorize`; 7-day deadline tracked, warning 2 days before, copy
  refused with an expired token (D-021).
- `rclone copy` only (never sync) with `--transfers`, `--bwlimit` and a 24 h cap summed in the
  SQLite `transfers` table (D-020).
- CLI: `axp remote info|list|show|add|set|remove|test|status|authorize|copy`, secrets through
  `--secret-stdin`.
- App: real Remotes screen (list, create, edit, test, authorize, limits, status, commands) and
  Overview alerts for a token expiring, expired or without authorization.
- Tests with a temporary `rclone.conf` in `target/`, local destinations, closed ports on
  127.0.0.1 and a fake rclone for `authorize`: no test talks to Google or reads the real
  `rclone.conf`.
- Permanent rule: agents do not delete or move files through the shell (constitution 1.1.0,
  principle IX; `AGENTS.md`; D-023).

### Spec 003 — LFS backends (completed on 2026-12-15)

- Tauri aligned at 2.12 on both sides (crate and npm, with `~`): `pnpm tauri dev` starts
  without the mismatched versions warning (D-011).
- `axp-core`: backend registry in `config.json` v2 (local `file://`, Forgejo/Gitea, GitHub,
  Azure DevOps, generic HTTP), reading and writing `.lfsconfig` (UTF-8 without BOM, atomic
  write), connection test (local store: bare and writable; HTTP: probe on the Batch API) and
  migration between backends with SHA-256 verification before writing the `.lfsconfig`.
  No history rewriting, nothing deleted on the old backend, no commit (D-012 to D-017).
- A project registered with a `.lfsconfig` pointing to a registered backend is linked to it
  from the start.
- CLI: `axp lfs backend add|list|show|test|remove`, `axp lfs status`, `axp lfs use [--dry-run]`.
- App: real LFS Backends screen (add, test, remove, simulate and migrate), project LFS tab
  (state, `.lfsconfig`, switch backend) and the wizard's LFS Backend step, which applies the
  backend right after registration.
- Isolated tests: temporary repositories and stores in `target/`, git with its own config and
  `GIT_CEILING_DIRECTORIES`; a test ensures nothing leaks into the repository's `.git`.
  70 tests in the workspace.
- Verified in the real app with stores in `target/axp-dev-samples`: add, test, migration
  there and back through the LFS tab and a new project through the wizard already migrated to
  the chosen backend.

### Spec 002 — Configuration and projects (completed on 2026-12-15)

- `axp-core`: data folder (`AXP_HOME` → `target/axp-dev-home` in debug → `%APPDATA%\AxChemy`),
  versioned `config.json` (v1, atomic write, UTF-8 without BOM), reading the `.uproject`,
  project registration with validation (id, repository, branch, duplicate folder) and activity
  log in SQLite (sqlx 0.8, embedded migration). 30 isolated tests in `target/test-tmp`.
- CLI: `axp home`, `axp project create|list|show|remove`, `axp activity list`, all with
  `--json`. 4 integration tests with an isolated environment.
- App: thin Tauri commands over the core. Overview, Projects and Project show real data; what
  has no spec yet appears as "Example" or "Not configured".
- New project wizard: choose a folder (native dialog), read the `.uproject`, fill in id, name,
  repository and branch, review the equivalent `axp` command and create.
- Verified in the real app: a project created by the wizard shows up in the CLI and vice versa.

### Spec 001 — Visual shell of the app (completed on 2026-12-15)

- Local Git repository (`main`), `.gitignore`, `.gitattributes` (LF) and `.editorconfig`.
- Spec Kit 1.0.4 installed; constitution v1.0.0 with the project principles.
- Spec, plan and tasks of 001 in `specs/001-ui-shell/`.
- Cargo workspace: `axp-core` (lib), `axp-cli` (binary `axp`: `--version`, `--help`,
  `info [--json]`) and `axp-desktop` (Tauri 2). `cargo build`, `cargo test` and
  `cargo clippy -D warnings` pass.
- Desktop app in `apps/desktop`: React 19, Vite 8, TypeScript 6, Tailwind 4, shadcn/ui,
  TanStack Query 5, Zod 4, React Router 8, local Inter and JetBrains Mono fonts.
- The 6 screens of the design with example data: Overview, Project (MeuJogo),
  New project (6-step wizard, LFS Backend step complete), Remotes, Backups (three
  layers, Restic or Zip) and LFS Backends. Settings stays as "Coming soon".
- Actions without logic show a notice with the spec in which they will exist; nothing external
  is called.

### Next specs (proposed, awaiting approval)

1. 003 — LFS backends (`.lfsconfig`, connection test, migration with SHA-256)
2. 004 — rclone remotes (`rclone rcd`, OAuth, limits, copy only)
3. 005 — Restic backups (three layers, snapshots, verification, restore)
4. 006 — Scheduler (Windows Task Scheduler calling `axp`)
