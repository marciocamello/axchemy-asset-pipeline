# CLAUDE.md

Read and follow `AGENTS.md` (instructions for agents) and the constitution in
`.specify/memory/constitution.md`.

Summary of the most important rule (principle IX):

- **Never** run shell commands (PowerShell, cmd or bash) that delete or move files or
  folders: `Remove-Item`, `Move-Item`, `Rename-Item`, `rm`, `del`, `rmdir`, `mv`, `move`,
  `ren` and similar. Anywhere.
- `git`, `restic` and `rclone` are free in the test directories that you created yourself in
  `target/`; outside them (real projects, real stores, real Drive) nothing is deleted or moved.
- Single exception (D-032): `cargo clean` at the root when closing each spec (after the tests and
  the last commit, with the development app and vite closed).
- If something needs to be deleted or moved, list it and ask the owner to do it by hand.
