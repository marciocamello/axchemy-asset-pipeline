# Spec 009 — Complete project screen

Backlog items: B-002 (tabs), B-004 (top buttons) and B-005 (AGENTS.md and restore version).
"+ Regra" ("+ Rule") and the real rules are left for the rules spec (B-003).

## Stories

1. **Open folder**: opens the project folder in Explorer.
2. **Check integrity**: verifies, without changing anything, each LFS object of all branches
   and tags: it exists in the project, the SHA-256 matches, it is in the backend (local store) and the pointers are
   fine (`git lfs fsck --pointers --dry-run`). Report on screen and in the CLI. Quick mode without
   SHA-256.
3. **Sync**: shows beforehand what it will do (backend, how many objects are missing, code
   state) and, with confirmation, runs `git lfs push --all` to the backend and verifies what was
   sent. It does not pull, push the code, checkout, reset or commit (D-039).
4. **Backup tab**: the project's backup jobs (layer 3) and those of its backend's store
   (layer 2), with last result, "Executar agora" ("Run now"), latest snapshots and shortcuts to create
   what is missing.
5. **History and restore tab**: recent commits (`git log`), the app's actions on the
   project and "Restaurar uma versão" ("Restore a version"): clone into a new or empty folder, outside the project, checkout
   of the version, `git lfs fetch` of that version from the backend, SHA-256 check and
   `git lfs checkout`. Never over a folder with content; on failure nothing is deleted.
6. **Copy instructions to AGENTS.md**: generates the text and copies it to the clipboard; the
   app writes nothing into the project.
7. **Rules tab**: keeps the example template, with a clear notice that it is B-003.
8. CLI parity: `axp project open|check|sync|history|restore|agents`.

## Out of scope

- Real rules (B-003); wizard with draft (B-001).
- Any command that changes the project's working tree.
