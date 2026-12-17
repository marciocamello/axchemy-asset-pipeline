# Instructions for AI agents

Applies to any agent (Claude, Codex, Gemini and the like) working in this repository.
The source is the constitution in `.specify/memory/constitution.md`; in case of conflict, it wins.

## Permanent rule: do not delete or move files (constitution, principle IX)

- **Never** run shell commands (PowerShell, cmd or bash) that delete or move files or
  folders, anywhere, not even inside the project or in `target/`: `Remove-Item`,
  `Move-Item`, `Rename-Item`, `rm`, `del`, `erase`, `rmdir`, `rd`, `mv`, `move`, `ren`,
  `robocopy /MOV` or `/MIR` and similar.
- `git`, `restic` and `rclone` may be used freely in the test directories that you
  created yourself (temporary folders in `target/`, test stores, repositories and
  `rclone.conf`), including operations that delete or move data there.
- In the owner's real projects, LFS stores, Restic repositories and remotes (real Google Drive,
  real `rclone.conf`) and in anything outside the test directories,
  nothing is deleted or moved, by any tool (`git clean`, `git rm`,
  `git reset --hard`, `rclone sync/move/delete/purge`, `restic forget/prune` etc.).
- Single exception (D-032): when closing each spec, after the tests and the last commit and with
  the development app and vite closed, run `cargo clean` at the repository root. Only
  that command, only there.
- If something needs to be deleted or moved (including test leftovers in `target/`), list what
  it is and ask the owner to do it by hand.
- Test code only deletes temporary folders that it created itself; report it if you find any
  that does not follow this.

### Where the code deletes or renames today (reviewed on 2026-12-16)

- `crates/axp-core/src/config.rs`: writes `config.json.tmp` and renames it to `config.json`
  (atomic write of its own file).
- `crates/axp-core/src/lfs.rs`: writes `.lfsconfig.axp-tmp` and renames it to `.lfsconfig`
  (atomic write); deletes the verification clone that it created itself in
  `<data folder>/tmp`; the local store test creates and deletes a probe file inside the
  store's `lfs/tmp`.
- `crates/axp-core/src/service_backup.rs`: the restore test restores into a folder
  `<data folder>/tmp/restore-test-*` that it creates itself and deletes right after.
- `crates/axp-core/src/secrets.rs`: removes a repository's password from the vault (or from the
  development `secrets.json`) when the repository is removed from the registry.
- `crates/axp-core/src/service_backup.rs` (`forget --apply`): only with `allow_prune` turned on
  in the repository and confirmation by typing the id (D-027); in tests, only in repositories in
  `target/test-tmp`.
- `crates/axp-core/src/scheduler.rs`: removes the `\AxChemy\<id>` task that the app itself
  created (`schtasks /Delete`, only with the default data folder) or the `<id>.xml` of the
  development folder scheduler; deletes the temporary XML that it writes itself in
  `<data folder>/tmp` before `schtasks /Create`. The name is always `\AxChemy\` + validated id
  (D-028).
- Tests (`testutil.rs`, `lfs.rs` tests): delete files and folders that they created themselves
  in `target/test-tmp`.

## System boundaries

- All work happens only inside the project folder or in the tool's sandbox.
- Never read, write or list system folders, user folders (`C:\Users\...`), configs of
  other tools, credentials or real environment variables.
- Tests isolate `HOME`, `USERPROFILE`, `APPDATA`, `RCLONE_CONFIG`, Git config and the like,
  using folders in `target/` (constitution, principle VII).

## Workflow

- Spec before code (Spec Kit, `specs/NNN-name/`), decisions in `docs/DECISIONS.md`,
  deliveries in `docs/CHANGELOG.md`.
- Small local commits in English or Portuguese (Conventional Commits). No push without the owner's request.
- The next spec only starts with the owner's approval.
