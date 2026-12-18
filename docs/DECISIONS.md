# Decision log

Short format, one entry per decision, most recent last. Each entry states the context, the
decision and the consequence. Decisions are never deleted: a revised decision gets a new entry
that points to the old one.

## D-001 — Spec-driven development with Spec Kit (2026-12-15)

- **Context**: the project will grow feature by feature and the owner wants to know what has
  been done since the beginning.
- **Decision**: use Spec Kit 1.0.4 (`.specify/`, `/speckit-*` skills for Claude Code,
  PowerShell scripts). Each feature is a `specs/NNN-name/` folder with spec, plan and tasks.
- **Consequence**: constitution in `.specify/memory/constitution.md`; `docs/CHANGELOG.md`
  records each delivery.

## D-002 — Visuals first, with sample data (2026-12-15)

- **Context**: the owner's request: "first the whole visual, then feature by feature".
- **Decision**: spec 001 implements the 6 screens with a typed mock (Zod) served by TanStack
  Query hooks. No real calls.
- **Consequence**: in later specs each hook swaps its fetch function for a Tauri command,
  without rewriting the screen.

## D-003 — Single Cargo workspace at the root (2026-12-15)

- **Context**: the app and the CLI need the same core.
- **Decision**: workspace `Cargo.toml` at the root with `crates/axp-core`, `crates/axp-cli` and
  `apps/desktop/src-tauri`. A single shared `target/`.
- **Consequence**: `cargo build --workspace` builds everything; the Tauri app depends on
  `axp-core` by path.

## D-004 — Stable Tauri 2, not Tauri 3 alpha (2026-12-15)

- **Context**: crates.io already publishes `tauri` 3.0.0-alpha.
- **Decision**: stay on stable Tauri 2 (CLI 2.10 installed on the machine).
- **Consequence**: re-evaluate when Tauri 3 becomes stable.

## D-005 — Fonts bundled locally (2026-12-15)

- **Context**: the design uses Inter and JetBrains Mono via Google Fonts; the app must work
  offline and without external calls.
- **Decision**: use the `@fontsource-variable/*` packages.
- **Consequence**: fonts ship in the app bundle.

## D-006 — Data folder: AXP_HOME, dev in target/, production in %APPDATA% (2026-12-15)

- **Context**: the app and the CLI need a place for config and database, and development must
  not write to the user's folder (machine rule and principle VII).
- **Decision**: `AXP_HOME` takes priority; development builds use the workspace's
  `target/axp-dev-home`; release builds use `%APPDATA%\AxChemy`.
- **Consequence**: `pnpm tauri dev` and `cargo run -p axp-cli` never write outside the
  repository.
- **Update**: the development default was replaced by D-033 (chosen folder).

## D-007 — config.json is the source of truth; SQLite keeps history (2026-12-15)

- **Context**: the README plans versioned JSON for configuration and SQLite for
  inventory/cache.
- **Decision**: projects live in `config.json` (v1, atomic write, UTF-8 without BOM). SQLite
  (`axchemy.db`, `sqlx` with embedded migrations) starts with the `activity` table.
- **Consequence**: the config can be read and versioned by hand; losing the database does not
  lose projects.

## D-008 — Project without an LFS backend until spec 003 (2026-12-15)

- **Context**: principle VI forbids empty backends.
- **Decision**: the project record in 002 has no LFS backend field. The wizard keeps the LFS
  Backend step as visual only, noting that it takes effect from 003.
- **Consequence**: 003 adds the field with a `config.json` v1 → v2 migration if needed.

## D-009 — Screens use Tauri when available and the mock in the browser (2026-12-15)

- **Context**: visual review runs in the browser (`pnpm dev`), where there is no `invoke`.
- **Decision**: `src/data/api.ts` detects Tauri; inside it, it calls the commands, outside it
  uses the mock.
- **Consequence**: the real app never shows mock data as real data; areas without a spec yet
  appear marked as "Exemplo" ("Example").

## D-010 — sqlx 0.8 instead of 0.9 (2026-12-15)

- **Context**: sqlx 0.9 requires rustc 1.94; the machine has 1.93, and updating the toolchain
  is a change outside the project.
- **Decision**: use sqlx 0.8 (embedded SQLite, tokio runtime, migrations).
- **Consequence**: move to 0.9 when the owner updates the machine's Rust.

## D-011 — Tauri pinned at 2.12 (crate and npm) (2026-12-15)

- **Context**: `tauri-plugin-dialog` 2.8 (the last one that builds on rustc 1.93) depends on
  `tauri-plugin` 2.7, which pins `tauri-utils` ~2.10. Because of that the `tauri` crate stayed
  at 2.12.7, while npm had `@tauri-apps/api` 2.13, and `tauri dev` complained about mismatched
  versions.
- **Decision**: pin both sides to the same minor with `~`: crate `tauri ~2.12`,
  `@tauri-apps/api ~2.12.5`, `@tauri-apps/cli ~2.12.6`; plugins `opener ~2.7` and `dialog ~2.8`
  matching in the crate and in npm.
- **Consequence**: move everything together to 2.13+ when the machine's Rust is updated.

## D-012 — A local LFS store must be a bare repository (2026-12-15)

- **Context**: in the experiment, `lfs.url = file:///<plain folder>` made git-lfs walk up the
  folders looking for a repository and write the objects into the parent folder's `.git` (in
  the test, the AxChemy repository itself; the two test objects were removed).
- **Decision**: a local store is always a bare repository. The test checks that the folder is
  bare at exactly that path; `axp lfs backend add --kind local --init` creates it with
  `git init --bare`.
- **Consequence**: a store like `X:\LFSStore` becomes `X:\LFSStore\<name>.git`, as in the
  design.

## D-013 — Migration verified with a `--no-local` clone (2026-12-15)

- **Context**: `-c lfs.storage` does not work with a local store, and a `--shared` clone makes
  git-lfs read objects from the original project through alternates, so the check would pass
  even with an object missing at the destination.
- **Decision**: after `push --all`, clone the project with `--no-local --no-checkout` into
  `<home>/tmp`, run `git lfs fetch --all` with the destination's `lfs.url` and check the
  SHA-256 of each downloaded object. The clone is deleted at the end.
- **Consequence**: it costs a copy of the Git objects (code, small) and the download of the
  binaries from the destination; that is the price of a real check.

## D-014 — Config v2 with backends (2026-12-15)

- **Context**: 003 needs to store backends and the project → backend link (planned in D-008).
- **Decision**: `config.json` v2 with `backends[]` and `projects[].lfs.backend`. v1 is read as
  v2 with no backends and rewritten as v2 on the next save.
- **Consequence**: an old app (v1 only) rejects the new config instead of losing backends.

## D-015 — Connection test through git-lfs itself (2026-12-15)

- **Context**: testing the Batch API with our own HTTP client would duplicate authentication
  and proxy handling that git already solves.
- **Decision**: for HTTP, run `git lfs smudge` on a pointer with a nonexistent OID using the
  backend's `lfs.url`, with `GIT_TERMINAL_PROMPT=0`, and classify the message (`ok`, `auth`,
  `unreachable`, `error`). For a local store, check in Rust (folder, bare, writable).
- **Consequence**: the classification depends on git-lfs 3.x text; an unknown message becomes
  `error` with the original text.

## D-016 — The app does not commit `.lfsconfig` (2026-12-15)

- **Context**: the design said "rewrites .lfsconfig and commits"; the repository belongs to the
  user and may have other pending changes.
- **Decision**: the app writes `.lfsconfig` and returns the commit command for the user to run.
- **Consequence**: after migrating, the project's `git status` shows `.lfsconfig` modified
  until it is committed.

## D-017 — Tests with `GIT_CEILING_DIRECTORIES` and git always with an explicit folder (2026-12-15)

- **Context**: `target/test-tmp` is inside the AxChemy repository. A test running git without a
  folder (or in a folder that is not a repository yet) makes git walk up to AxChemy's `.git`;
  in a parallel run an empty `.git/lfs` folder appeared there (removed).
- **Decision**: test Git (core and CLI) runs with `GIT_CEILING_DIRECTORIES` set to the
  temporary folder, and every core git command receives the working folder explicitly.
  Verified with `GIT_TRACE_SETUP`: no git process from the tests resolves to the AxChemy
  repository.
- **Consequence**: the "project inside another repository" test creates the outer repository
  inside the temporary folder instead of relying on the AxChemy repository.
- **Update (spec 004)**: the empty `.git/lfs` folder that kept reappearing came from git-lfs's
  `post-commit` hook, created on every commit (same timestamps as the commits), not from the
  tests. The leak test now checks `.git/lfs/objects`, which is what matters.

## D-018 — Which `rclone.conf` AxChemy uses (2026-12-15)

- **Context**: the app should read and write the same `rclone.conf` as the command line, but
  development and tests must never touch the real one.
- **Decision**: `AXP_RCLONE_CONFIG`, if set; otherwise, if the data folder is not the default
  (`AXP_HOME` or the development one), `<data folder>/rclone.conf`; otherwise, rclone's own
  default (or the user's `RCLONE_CONFIG`). The core always passes `RCLONE_CONFIG` explicitly to
  rclone when there is a path.
- **Consequence**: only the release app without `AXP_HOME` uses the real `rclone.conf`.

## D-019 — Per-remote app settings in `config.json` v3 (2026-12-15)

- **Context**: root folder, limits, OAuth Testing mode and authorization date do not exist in
  `rclone.conf` (or exist only for some types).
- **Decision**: `config.json` v3 gains `remotes[]` with these settings, linked by name.
  `rclone.conf` keeps only what rclone needs. v2 is read and rewritten as v3.
- **Consequence**: a remote created outside the app shows up with default values.

## D-020 — Only `rclone copy`, with a 24 h cap (2026-12-15)

- **Context**: `sync` deletes at the destination what disappeared at the source; Google limits
  uploads to ~750 GB per day.
- **Decision**: the core only builds `rclone copy` (there is no `sync`, `move` or file deletion
  function). Bytes sent are stored in SQLite; each copy gets `--max-transfer` with what is left
  of the cap over the last 24 h and `--cutoff-mode soft`.
- **Consequence**: files deleted at the source stay at the destination until someone cleans
  them up by hand.

## D-021 — Drive OAuth via `rclone authorize` and a 7-day deadline (2026-12-15)

- **Context**: the owner's OAuth client is in Testing mode; Google invalidates the refresh
  token after 7 days and rclone does not know that.
- **Decision**: the app runs `rclone authorize drive <client_id> <secret>` (opens the browser),
  saves the token with `rclone config update` and stores the date. In Testing mode it expires
  in 7 days; a warning starts 2 days before; once expired, copies to the remote are refused.
- **Consequence**: a remote authorized outside the app has an unknown date until it is
  re-authorized.

## D-022 — Status on demand; `rclone rcd` is left for the scheduler (2026-12-15)

- **Context**: the design mentioned `rclone rcd` for status.
- **Decision**: in this spec status is on demand (`rclone about --json` and the last test). The
  background `rcd` process comes with the scheduler (spec 006), which needs it alive.
- **Consequence**: the Remotes screen does not refresh on its own.

## D-023 — Agents do not delete or move files (2026-12-15)

- **Context**: a permanent rule from the owner, with two clarifications on the same day: the
  ban covers shell commands that delete or move files (PowerShell, cmd, bash), anywhere; `git`,
  `restic` and `rclone` may operate freely in test directories, not in projects.
- **Decision**: constitution 1.1.0, principle IX; `AGENTS.md` and `CLAUDE.md` at the root with
  the rule and the list of places where the code deletes or renames today (only what it created
  itself).
- **Consequence**: test leftovers in `target/` (such as `target/rclone-exp`,
  `target/axp-dev-samples`) stay until the owner deletes them by hand.

## D-024 — Backup repositories and jobs in `config.json` v4 (2026-12-15)

- **Context**: spec 005 needs to store Restic repositories and what goes into each one.
- **Decision**: `repos[]` (id, remote, folder, cache, retention, `allow_prune`, last check) and
  `jobs[]` (layer 2: local LFS backend → repository; layer 3: project → Restic repository or
  Zip on a remote, with exclusions). The repository address is always
  `rclone:<remote base>/<folder>`, so the app's limits and `rclone.conf` apply.
- **Consequence**: a repository in a local folder goes through a local-folder type remote.

## D-025 — Restic passwords in Windows Credential Manager (2026-12-15)

- **Context**: the repository password cannot be stored in plain text or on the command line,
  and tests cannot touch the real vault.
- **Decision**: with the default data folder (`%APPDATA%\AxChemy`), the password goes to
  Credential Manager (target `axp/restic/<id>`, Win32 `CredWriteW/CredReadW`). With a
  non-default data folder (`AXP_HOME`, development, tests), it goes to
  `<data folder>\secrets.json` — same rule as `rclone.conf` (D-018). The password reaches
  restic only through `RESTIC_PASSWORD` in the child process environment.
- **Consequence**: the Windows vault path does not run in automated tests; the app shows where
  the password is stored.

## D-026 — Layer 3 as a daily Zip, streamed and never overwritten (2026-12-15)

- **Context**: the design offers a daily Zip as an alternative to Restic for the project
  folder.
- **Decision**: the app streams the Zip to
  `rclone rcat <remote>:<folder>/<project>-YYYY-MM-DD.zip` (no temporary file). If the day's
  Zip already exists at the destination, it is not sent again.
- **Consequence**: a second Zip backup on the same day does not update that day's file.

## D-027 — Retention simulated by default; pruning only with explicit permission (2026-12-15)

- **Context**: `restic forget --prune` deletes data at the destination; the real Drive
  repository must not lose anything by mistake.
- **Decision**: retention is configured and simulated (`forget --dry-run`). Applying it
  requires `allow_prune` enabled on the repository and confirmation by typing the id. In tests,
  only on repositories under `target/`.
- **Consequence**: repositories grow until the owner decides to enable pruning.

## D-028 — Windows Task Scheduler only in the installed app (2026-12-16)

- **Context**: schedules need to run without the app open; Windows Task Scheduler does that.
  But tasks live in `C:\Windows\System32\Tasks` and in the registry, and tests and development
  must not touch the PC's real configuration.
- **Decision**: with the default data folder, each schedule becomes the task `\AxChemy\<id>`
  (`schtasks /Create /XML ... /F`, `/Delete`, `/Run`, `/Query`). With `AXP_HOME` or a
  development folder, the scheduler is the `<data folder>\scheduler` folder with the same XML.
  The task name is always `\AxChemy\` + a validated id; the app never touches other tasks.
- **Consequence**: the Windows path is tested through the XML and the arguments; the first real
  registration is done by the owner in the installed app.

## D-029 — The task runs `axp schedule exec <id>`; config v5 (2026-12-16)

- **Context**: the last result and the per-run log need to live in the app, whatever the
  action.
- **Decision**: `config.json` v5 with `schedules[]`. The task calls `axp schedule exec <id>`,
  which dispatches to the action (backup, check, restore test, copy) and records the result.
  Daily and weekly triggers; options `StartWhenAvailable`, `DisallowStartIfOnBatteries`,
  `RunOnlyIfNetworkAvailable`; one instance at a time; 12 h limit; only with the user logged
  on.
- **Consequence**: changing the action does not require recreating the task; the XML only
  changes with triggers/options.

## D-030 — Runs in the `schedule_runs` table (2026-12-16)

- **Decision**: each run records start, end, seconds, origin (`agendador` (scheduler) or
  `manual`), result and message; the action history gets the row for the action itself.

## D-031 — Development builds with less debug info (2026-12-16)

- **Context**: the `target/` folder reached 24 GB in debug, almost all of it debug info from
  dependencies (Tauri, sqlx, tokio...).
- **Decision**: at the owner's request: `[profile.dev] debug = "line-tables-only"` and
  `[profile.dev.package."*"] debug = false`. Backtraces still have file and line in our code;
  step-by-step debugging inside dependencies stops working.
- **Consequence**: much smaller and slightly faster debug builds. If a dependency needs to be
  debugged, set `debug = true` for that package only, locally.

## D-032 — `cargo clean` when closing each spec (2026-12-16)

- **Context**: `target/debug` accumulates old builds and reached 24 GB.
- **Decision**: at the owner's request: the only exception to principle IX. When closing each
  spec, after the tests and the last commit and with the app and the development vite closed,
  the agent runs `cargo clean` at the root. Nothing else in `target/` is deleted by the agent.
- **Consequence**: the first build after each spec recompiles everything from scratch (a few
  minutes); the disk does not fill up. Constitution 1.1.1.
## D-033 — Chosen data folder, no embedded path (2026-12-16)

- **Context**: in debug the data folder was `target/axp-dev-home`, built from the repository
  path at compile time: the path on the owner's PC ended up in the executable and `cargo clean`
  (D-032) deleted the development data.
- **Decision**: order `--home`/`AXP_HOME` → chosen folder (location file) → in debug, none: the
  app asks for the folder on first launch and the CLI explains how to choose one →
  `%APPDATA%\AxChemy`. The location file is `AXP_LOCATION_FILE`, or `axp-location.json` next
  to the executable in debug, or `%APPDATA%\AxChemy\location.json` in the installed app. A
  folder inside a Cargo `target/` is refused. Replaces the development default from D-006.
- **Consequence**: after a `cargo clean` the development app asks for the folder again (the
  choice goes away with `target/`, the data does not).

## D-034 — Settings in `config.json` v6: passwords, scheduler and `axp.exe` (2026-12-16)

- **Context**: the password vault and the scheduler were chosen only by the origin of the data
  folder (D-025, D-028), and the tasks' `axp.exe` was not configurable.
- **Decision**: `settings` in `config.json` v6, each empty item = automatic. Passwords: Windows
  Credential Manager for a chosen or default folder; `secrets.json` in the folder only if the
  user chooses it, or with `AXP_HOME`/an explicit folder (tests). Scheduler: the Windows one
  outside dev mode with a chosen or default folder; otherwise the folder one. `axp.exe`:
  configured → provided by the client → next to the current executable → `axp.exe` on the
  PATH. rclone's default `rclone.conf` only in the installed app (D-018 still applies to the
  other cases).
- **Consequence**: switching the password mode does not migrate existing passwords; the screen
  warns about it.

## D-035 — No path from the owner's PC in the repository (2026-12-16)

- **Decision**: texts, examples, help and documentation use generic examples
  (`X:\LFSStore`, `file:///<drive>/<store folder>/<project>.git`, `MeuJogo`). In the
  protection rules, "the owner's real projects, stores, repositories and remotes". The
  `sem_caminhos_do_pc` test fails if a path or project name from the owner's PC appears.

## D-036 — Code remote: Git URL from any server (2026-12-16)

- **Context**: the project stored the repository as a GitHub `owner/name`; the owner uses Git,
  not a specific provider.
- **Decision**: `code.remote` stores the remote URL in any form `git clone` accepts
  (`https://`, `ssh://`, `git://`, `file://`, `user@host:path`, folder). A URL with a password
  or token is refused. `config.json` v7: the old `repo: "owner/name"` becomes
  `https://github.com/owner/name.git`. The CLI uses `--remote` and accepts `--repo`. When
  reading the folder, the app fills in the `origin` URL and the current branch when the folder
  is a Git repository.
- **Consequence**: GitHub/Forgejo/Azure LFS backends still ask for `owner/name` because they
  build those services' LFS URL; "LFS genérico (HTTP)" ("Generic LFS (HTTP)") covers the rest.

## D-037 — Form and help patterns (2026-12-16)

- **Decision**: every field uses `Field`/`SelectField` (placeholder with a generic example,
  short hint, red error only after the field is touched); empty selects say what to register
  first; disabled buttons say what is missing; each configuration screen has a collapsible
  "Como configurar" ("How to configure"); technical terms have a short explanation; remove and
  migrate use the same `ConfirmButton` (click and confirm).

## D-038 — Optional Drive OAuth client (2026-12-16)

- **Context**: the owner chose not to require Client ID and Client secret to register a Google
  Drive remote.
- **Decision**: both fields are optional (fill in both or neither). Without them, no client is
  written to `rclone.conf` and `axp remote authorize` runs `rclone authorize drive` with
  rclone's shared client. `RemoteView.own_client` says which one is in use; the screen warns
  that the shared one is much slower because of Google's limits and links to the step-by-step
  guide for your own client. The 7-day Testing mode deadline only applies with your own client:
  without it, `oauth_test_mode` is ignored and the token is not tracked. Refines D-021.


## D-039 — Project screen actions (2026-12-16)

- **Verify integrity** only reads: `git lfs fsck --pointers --dry-run`, existence and SHA-256
  of local objects and, with a `file://` store, existence in the backend. Nothing is fixed
  automatically.
- **Sync** is LFS only: `git lfs push --all <lfs.url>` and a check in the store. The code stays
  with the owner's Git; the screen only reports commits ahead/behind and changed files.
  Mandatory preview and confirmation before sending.
- **Restore version** only into a new or empty folder, outside the project: clone without
  smudge, detached checkout of the version, `git lfs fetch` of that version from the backend,
  SHA-256 and `git lfs checkout`. On failure the folder is left as is for the owner to inspect;
  the app deletes nothing.
- **AGENTS.md**: the app generates the text and copies it to the clipboard; it does not write
  it into the project.

## D-040 — An LFS backend is a shared place; each project has its own repository (2026-12-16)

- **Context**: the backend was a single `lfs.url`. When registering a second project, the
  wizard offered another project's LFS repository (a model error pointed out by the owner).
- **Decision**: a backend is the local store folder (`X:\LFSStore`) or the server/owner
  (GitHub/Forgejo `owner`, Azure `org/project`, HTTP with `{repo}` in the URL). The `url` is a
  template with `{repo}`; the project link stores `repo` and its `lfs.url` is the template with
  the name substituted (`X:\LFSStore\MeuJogo.git`). The bare repository of a local store is
  created when the backend is applied to the project. Two projects never share a repository:
  the app refuses (`lfs_url_in_use`) before touching anything. A folder ending in `.git` or an
  `owner/name` still create a single-repository backend.
- **Migration**: `config.json` v8 converts old backends (local, GitHub, Forgejo, Azure) to the
  `{repo}` template and writes the name they already used into the linked projects; those
  projects' `lfs.url` does not change. An old generic HTTP backend stays as it is.
- **Consequence**: the layer 2 backup job of a local store now covers the whole store folder
  (all projects).

## D-041 — Migration without depending on the source; nothing preselected (2026-12-16)

- `lfs use` does not query the source when all objects are already in the folder (useful when
  GitHub LFS is blocked). With `--from-local` (app: "Usar só os arquivos desta pasta", "Use only
  the files in this folder"), it sends what is in `.git/lfs/objects`, checks by SHA-256 and
  lists what is neither in the folder nor at the destination; with missing objects, the
  `.lfsconfig` is not switched without `--accept-missing` (app: "Aceitar a lista e trocar",
  "Accept the list and switch"). Exit code 3 in the CLI when blocked.
- The wizard and backend switches do not preselect a backend or a project; "Registrar sem
  trocar o backend agora" ("Register without switching the backend now") is an explicit choice
  and does not touch `.lfsconfig`.
- The suggested main branch is the remote's default (`origin/HEAD`), otherwise `main`/`master`,
  otherwise the current one; the checkout branch appears separately, for information only.

## D-042 — Progress, log and debugging for every long-running operation (2026-12-16)

- The core has an "operation" (`axp_core::progress::Op`) per long-running action: phases,
  object and byte counts, log lines and end (ok/error). It follows the task (`task_local`) and
  `service::blocking` (`thread_local`), so git, restic and rclone record each command, the time
  and, on failure, the tail of stderr without the function having to receive anything.
- Each operation writes `<data folder>\logs\YYYY-MM-DD_HHMMSS_<type>.log`. Argument values with
  `token`, `pass`, `secret`, `key`, `auth` or `credential` become `***`; rclone's standard
  output never goes into the log.
- Debug mode (Settings or `axp settings set --debug on`): full output of each command (up to
  400 lines) and `GIT_TRACE=1`. Off by default.
- The app receives `op-event` and shows the **Atividade** (Activity) panel (phase, bar, speed,
  time remaining, phases, live log, copy, open the file); the same card appears inside the
  panel that started the action. Where the tool does not report progress (LFS push and fetch),
  the core counts the files that appear at the destination every second.
- Feedback: confirmations and results of long-running operations in a dialog in the center of
  the screen (with "Ver log" ("View log")); short notices stay as toasts. Screens show
  "Carregando…" ("Loading…") or the error, never stay blank; an invalid route or unexpected
  error shows its own screen.
- CLI: `--verbose` shows phases and progress on stderr; `--log-file <file>` writes the log.
- Daily log `logs\app_YYYY-MM-DD.log`: app launch, each command the screen calls (name, time,
  error; frequent reads only when they fail), start and end of operations, visited screens,
  interface failures and each `axp` run (including scheduled ones), with arguments without
  passwords. With debugging on, it includes the arguments of screen commands, with
  password/token fields replaced by `***`. Settings → "Copiar o registro de hoje" ("Copy
  today's log") copies the last 400 lines to send when something goes wrong.
- Migration steps renamed: `origem` when the source is not queried (formerly `fetch`) and
  `conferir_store` in the "only the files in this folder" mode (formerly `conferir_destino`).


## D-043 — Light, dark or system theme (2026-12-16)

- Interface colors are CSS variables (`--ax-*`, `--pill-*` and the shadcn ones) with two
  blocks: `[data-theme="dark"]` (default, the previous look) and `[data-theme="light"]`.
  Tailwind reads the variables (`--color-ax-x: var(--ax-x)`), so classes with opacity keep
  working in both themes.
- The choice lives in `AppSettings.theme` (`dark` | `light` | `system`; dark is not saved) and
  in a copy in `localStorage` so the first paint does not flicker. "Seguir o sistema" ("Follow
  the system") listens to `prefers-color-scheme`.
- Screens: Settings → Appearance. CLI: `axp settings set --theme dark|light|system`.
- Selects: custom arrow (SVG in the theme color) 12 px from the edge and 36 px of padding on
  the right.

## D-044 — Interface language: Portuguese or English (2026-12-16)

- Function `t("texto em português", {vars})`: the Portuguese text itself is the key and the
  English dictionary lives in `src/i18n/en/*.ts`, one file per area. No external library.
- Module constants stay in Portuguese and are translated where they appear (`t(CONST)`); texts
  built in functions call `t()` when they run. Dates and numbers use `locale()`/`num()`.
- Switching the language remounts the screens and invalidates the queries, so texts already
  built come back in the new language.
- `npm run i18n:check` lists `t()` calls without English and repeated keys with different
  translations across dictionaries; it must report zero before each commit that touches
  screens.
- `AppSettings.language` (`pt-BR` default | `en`), Settings → Appearance and
  `axp settings set --language pt-BR|en`. Core and CLI messages (errors, output) remain in
  Portuguese for now (B-010).

## D-045 — Export and import the configuration (2026-12-16)

- `.axpbackup` file (zip): `manifest.json` (format, app version, date, machine, counts),
  `config.json` (projects, backends, remotes, repositories, jobs, schedules) and, by default,
  `history.db` (a copy of the database made with `VACUUM INTO`).
- Machine settings (data folder, password vault, scheduler, axp.exe, debugging, theme,
  language) never go out or come back in: they belong to this PC.
- Passwords only if the user asks: `secrets.bin` with the Restic repository passwords and the
  `rclone.conf` remotes in use, encrypted with ChaCha20-Poly1305 and a key derived from the
  file password (PBKDF2-HMAC-SHA256, 600 thousand rounds, random salt; minimum 8 characters).
  The screen warns that anyone with the file and the password can access the backups. A wrong
  password imports nothing.
- Import always shows a per-section preview first: new, same, different or "não entra" ("not
  imported") (a new project with the same folder as an existing one; an existing schedule with
  different content). Only what does not exist comes in; "substituir os diferentes" ("replace
  the different ones", `--overwrite`) replaces the different ones, never schedules. Nothing is
  deleted.
- Before applying, the current state is exported to
  `<data folder>\config-backups\antes-de-importar_<date>.axpbackup`.
- Imported schedules arrive disabled (the Windows task is created when enabled); projects
  whose folder does not exist on this PC come in with a warning. History is only appended
  (rows that already exist are kept). rclone remotes are created with `rclone config create`;
  existing ones only change with replace.
- CLI: `axp config export <file> [--no-history] [--with-secrets --password-file <file>]` and
  `axp config import <file> [--apply] [--overwrite] [--no-history] [--password-file <file>]`
  (without `--apply` it only shows the preview). Screen: Settings → Export and import.

## D-046 — Preparing for open source (2026-12-17)

- MIT license (pending the owner's confirmation), `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`
  (Contributor Covenant 2.1), `SECURITY.md` (private reporting through GitHub, no e-mail), issue
  and PR templates in `.github/`, README in English with a complete `README.pt-BR.md`.
- Author and links: GitHub `marciocamello` and the repository
  `github.com/marciocamello/axchemy-asset-pipeline`; no e-mail in the repository.
- Neutral examples in code, tests and docs (`meujogo`/`MeuJogo`/`mygame`, `X:\...`,
  `git.exemplo.com`); the old sample project id was replaced by `meujogo`. The
  `sem_caminhos_do_pc` test now also covers the new root files, `.github/` and the scripts,
  and more forbidden names.
- History audit (59 commits, 2026-12-17): no password, token, private key or secrets file
  (`.env`, `rclone.conf`, `secrets.json`, `location.json`) was committed; only sample values in
  tests and placeholders. There are paths and project names from the author's PC in old
  commits and the personal e-mail as the author of every commit. The history was not
  rewritten; the choice is left to the owner (ROADMAP).

## D-047 — Dual license MIT OR Apache-2.0 (2026-12-17)

- The owner's choice: dual license, as in the Rust ecosystem; users pick either one. Replaces
  the license part of D-046 (which was MIT only).
- Files `LICENSE-MIT` and `LICENSE-APACHE` (official Apache 2.0 text); `license =
  "MIT OR Apache-2.0"` in the workspace (applies to all three crates) and in `package.json`.
- Contributions: unless explicitly stated otherwise, they are licensed under both licenses
  (standard clause in the README and in CONTRIBUTING).
- Copyright holder: "Marcio Vale and contributors" (set by the owner on 2026-12-17).

## D-048 — Documentation in English (2026-12-17)

- At the owner's request, before the public release, all documentation is in English: `docs/`,
  `specs/`, the constitution, `AGENTS.md`, `CLAUDE.md` and the community files. The only
  Portuguese document is `README.pt-BR.md`.
- Constitution 1.1.2: the interface is in Portuguese and English (D-044) and commit messages may
  be in either language.
- Interface source strings stay in Portuguese (they are the `t()` keys); test names and test
  data stay as they are.

## D-049 — Any Git repository is a project; Unreal is a kind (2026-12-18)

- **Context**: registering a project required a `.uproject` (B-011), but nothing else in the
  app depends on Unreal. For the public release the tool should serve any Git + LFS repository.
- **Decision**: `Project.kind` is `generic` or `unreal`. A generic project is a folder at the root
  of a Git repository (`.git` folder or worktree file). An Unreal project needs exactly one
  `.uproject`, as before, and keeps `uproject` and `engine`. Without `--kind`, a folder with a
  `.uproject` is Unreal and any other Git folder is generic; a folder with neither is refused
  with `not_a_git_repo`. `config.json` goes to v9; any project with `uproject` is read as Unreal,
  so old configs and old `.axpbackup` files keep working. The agent instructions
  (`axp project agents`) name the binary types by kind.
- **Consequence**: the wizard, `axp project create --kind`, `list` and `show` show the kind. The
  `.gitattributes` rules per kind are still B-003.

## D-050 — Core and CLI messages in English (2026-12-18)

- **Context**: with the interface in English, errors and results from the core showed up in
  Portuguese (B-010); the public release targets an international audience.
- **Decision**: every human message from `axp-core` (errors, warnings, results, progress phases,
  log lines), the `axp` CLI (help and output) and the titles of the app's operations is in
  English. Numbers use a decimal point (`1.5 GB`). Error codes and stored identifiers do not
  change: Restic tags (`camada:2`, `projeto:<id>`), the run origin `agendador`, activity actions,
  migration step ids and JSON keys stay as they are, so old data still matches. Portuguese
  weekday names are still accepted as input (`--days seg,qua`).
- **Consequence**: in the Portuguese interface, messages that come from the core appear in
  English. Translating them on screen by error code is left for later, if it is wanted.

## D-051 — CI and releases on GitHub Actions (2026-12-18)

- **Context**: v0.1.0 needs checks on every change and an installer people can download.
- **Decision**: `ci.yml` runs on `windows-latest` for pull requests and pushes to `main`:
  `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --workspace` (with git-lfs from
  the runner and rclone and restic from Chocolatey) and the frontend `typecheck`, `i18n:check` and
  `build`. The Rust toolchain is pinned in the workflows (bumped on purpose). `release.yml`
  runs on a `vX.Y.Z` tag: it checks that the tag matches the version in `Cargo.toml`,
  `package.json` and `tauri.conf.json`, builds `axp.exe` and the app with
  `tauri.release.json` (which adds `axp.exe` as an `externalBin`, installed next to the app where
  the app already looks for it), and publishes the NSIS installer (per user, no admin), the MSI,
  a zip with `axp.exe` and `SHA256SUMS.txt` as a **draft** release that the owner reviews and
  publishes. A pull request that touches the release files runs it as a dry run. It never
  replaces an existing release.
- **Consequence**: installers are not signed yet (SmartScreen warns; ROADMAP). Releasing is
  `git tag v0.1.0 && git push origin v0.1.0`, then publishing the draft.
