<!--
Sync Impact Report
- Version: 1.1.1 → 1.1.2 (2026-12-17): interface in Portuguese and English, docs in English, commits in either language (D-048)
- Version: 1.1.0 → 1.1.1 (2026-12-16): `cargo clean` exception when closing a spec in principle IX (D-032)
- Version: 1.0.0 → 1.1.0 (2026-12-15)
- Principle added: IX. Agents do not delete or move files (owner's rule, D-023)
- Governance: plan review checks I–IX
- Templates: plan-template.md ✅ no change needed
- Pending TODOs: none

History: 1.0.0 (2026-12-15) created principles I–VIII.
-->

# AxChemy Asset Pipeline Constitution

## Principles

### I. One Rust core, two clients

All business logic lives in `crates/axp-core`. The desktop app (Tauri) and the `axp` CLI
are thin clients of this core: they do not duplicate logic and do not have their own paths to
write state. If the app does something the CLI cannot do, the code is in the wrong
place.

### II. UI ↔ CLI parity (non-negotiable)

Every action available in the interface has an equivalent `axp` command, with the same
semantics and the same effects. The interface shows that command next to the action
("the same command an agent would run"). Agents and the Windows Task Scheduler
use only the CLI. Every CLI output has a stable `--json` mode.

### III. External tools are processes, never reimplementations

git, git-lfs, rclone and restic are called as processes (sidecar or PATH), with
structured output when it exists (`restic --json`, `rclone rcd`/`rc`). AxChemy does not
reimplement the LFS protocol, the Restic repository format or the rclone transport.
Integrating a new LFS backend is configuration (a JSON contract), not code.

### IV. Copy, never sync

No app operation deletes data on a remote destination as a side effect.
Transfers use `rclone copy`, never `rclone sync`. Removing old data
(`restic forget --prune`, cleaning up an old LFS backend) is always a separate,
explicit step confirmed by the user.

### V. Manifest only after the storage confirms

The recorded state (manifest, `.lfsconfig`, SQLite inventory) only changes after the
storage has confirmed the operation: upload completed, SHA-256 verified on both
sides, snapshot written. A backend migration only rewrites the `.lfsconfig` after
verifying all objects at the destination.

### VI. No empty backends

Perforce (V2) and Lore (V3) do not appear as code, enum, empty trait or functional
option until they are actually implemented. In the interface they may appear only
as a disabled item with the version label. No stubs that pretend to work.

### VII. Tests isolated from the system

Every core behavior has an automated test. Tests run only inside the project folder
(temporary folders in `target/` or equivalent), isolate `HOME`,
`USERPROFILE`, `APPDATA`, `RCLONE_CONFIG`, `RESTIC_*` and the like, and never read or write
the machine's real configuration, real LFS stores and Restic repositories or the real Google
Drive. No path or project name from the owner's machine enters the repository (D-035).
External tools in tests use disposable repositories and remotes (local folder).

### VIII. Spec before code

Every feature is born as a numbered spec in `specs/NNN-name/` (spec.md, plan.md,
tasks.md) in the Spec Kit format. Architecture decisions go in `docs/DECISIONS.md`
and every delivery closes with an entry in `docs/CHANGELOG.md`. That way it is always
possible to know what was done, why and in what order.

### IX. Agents do not delete or move files

Permanent rule from the project owner (2026-12-15, with the clarifications of the same day). AI
agents (Claude, Codex, Gemini and the like) working in this repository:

- **Never** run shell commands (PowerShell, cmd or bash) that delete or move
  files or folders, anywhere, not even inside the project or in `target/`:
  `Remove-Item`, `Move-Item`, `Rename-Item`, `rm`, `del`, `erase`, `rmdir`, `rd`, `mv`,
  `move`, `ren`, `robocopy /MOV` or `/MIR` and similar.
- May use `git`, `restic` and `rclone` freely in the test directories that they themselves
  created (temporary folders in `target/`, test stores, repositories and `rclone.conf`),
  including operations that delete or move data there.
- In the owner's real projects, LFS stores, Restic repositories and remotes (real Google Drive,
  real `rclone.conf`) and in anything outside the test directories,
  nothing is deleted or moved, by any tool (`git clean`, `git rm`,
  `git reset --hard`, `rclone sync/move/delete/purge`, `restic forget/prune` etc.).
- Single exception (owner, 2026-12-16, D-032): when closing each spec, after the tests and the
  last commit and with the development app and vite closed, the agent runs
  `cargo clean` at the repository root. Only that command, only there; nothing else in `target/`.
- If something needs to be deleted or moved (including test leftovers in `target/`), the
  agent lists what it is and asks the owner to do it by hand.
- Test code only deletes temporary folders that it created itself. App code only
  deletes or renames what it created itself at that moment (temporary file for an atomic
  write, verification clone in `<data folder>/tmp`); any new case is
  recorded in `docs/DECISIONS.md`.

## Technical constraints

- Target platform of V1: Windows 11. Windows paths are first-class citizens.
- Generated text files (`.lfsconfig`, `.gitattributes`, configuration JSON) in
  UTF-8 without BOM and LF.
- Secrets in the Windows Credential Manager (`keyring` crate), never as plain text
  in the configuration JSON. The Restic password stays where the user chooses; the app warns
  them to keep a copy off the machine.
- V1 scope: Git + local LFS store + Google Drive via rclone + Restic.
- Interface in Brazilian Portuguese and English (`t()` and dictionaries, D-044); documentation in
  English, with `README.pt-BR.md` as the Portuguese entry point.

## Development workflow

1. Open the spec (`/speckit-specify`), plan (`/speckit-plan`) and tasks (`/speckit-tasks`).
2. Implement in small commits, one per step, messages in English or Portuguese in the
   Conventional Commits style (`feat:`, `fix:`, `docs:`, `chore:`).
3. Before closing the spec: `cargo build`, `cargo test`, `cargo clippy`, `pnpm build`
   and `pnpm typecheck` pass.
4. Record it in `docs/CHANGELOG.md` and mark the completed tasks.
5. The next spec only starts with the project owner's approval.

## Governance

This constitution prevails over any other practice in the repository. Changes require
an entry in `docs/DECISIONS.md` with the reason, and a version bump: MAJOR when
a principle is removed or inverted, MINOR when a principle is added, PATCH
for wording. Every plan review (`plan.md`, "Constitution Check" section) checks
principles I–IX.

**Version**: 1.1.2 | **Ratified**: 2026-12-15 | **Last amended**: 2026-12-17
