# 6. Move between backends

**Goal:** move a project's LFS objects from one backend to another (for example from GitHub LFS
to a local store) with proof that nothing was lost.

## The normal case

The current backend is reachable. One command does it all:

```powershell
axp lfs status mygame                 # where it is today
axp lfs use mygame home --dry-run     # plan: objects and bytes to move
axp lfs use mygame home               # fetch, SHA-256, push, verify from a clean clone, .lfsconfig
```

**App:** LFS backends → **Migrate a project between backends**, or the project's LFS tab →
choose the new backend → **Simulate migration** → **Migrate**. Long migrations show phase,
progress, speed and time left in the Activity panel, with the live log.

Then commit and push `.lfsconfig`.

Nothing is deleted on the old backend. When you are sure (after a fresh clone works, see
[guide 11](11-verify-and-restore.md)), clean it up yourself with that service's own tools.

## When the old backend is blocked (GitHub LFS over quota)

If GitHub LFS has run out of storage or bandwidth, `git lfs fetch` fails and a normal migration
cannot read the source. If your working copy already has the objects (because you have been
working with them), migrate from the folder itself:

**App:** in the migration dialog check **Use only the files in this folder**.

**CLI:**

```powershell
axp lfs use mygame home --from-local --dry-run
axp lfs use mygame home --from-local
```

AxChemy pushes what is in `.git\lfs\objects`, checks every SHA-256 and lists any object that is
neither in the folder nor at the destination (usually old versions you never downloaded).

- With nothing missing, `.lfsconfig` is switched as usual.
- With missing objects, the switch is blocked (exit code 3 in the CLI) and the list is shown.
  Decide whether those old versions matter. To switch anyway:

  ```powershell
  axp lfs use mygame home --from-local --accept-missing
  ```

  (app: **Accept the list and switch**). The missing objects stay referenced in old commits; if
  you ever get access to the old backend again, `git lfs fetch --all` from it and
  `axp project sync mygame` will fill the gap.

## Several projects in one backend

A backend is a place (a store folder, a server owner). Each project gets its own repository in
it; use `--repo <Name>` to choose the name. Two projects never share a repository: the app
refuses before touching anything.
