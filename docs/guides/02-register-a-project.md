# 2. Register a project

**Goal:** your project registered in AxChemy, with the Git remote of its code.

A project is any folder at the root of a Git repository (kind **generic**). If the folder has a
`.uproject`, it is registered as an **Unreal** project and the app also reads the engine
version.

## Before you start

- The project folder is the root of a Git repository (`git init` or a clone). It does not need
  LFS yet. (An Unreal project folder is accepted even before `git init`.)
- Code can live on **any** Git host: GitHub, GitLab, Forgejo/Gitea, Azure DevOps, Bitbucket, your
  own server or a plain folder. AxChemy reads the remote; it never pushes code for you.

## In the app

1. **New project** (left menu).
2. **Source:** choose the project folder. The app shows the detected kind (Git repository or
   Unreal project), reads the `origin` remote and the current branch and, for Unreal, the
   `.uproject`.
3. **Code:** check the id (short, lowercase, e.g. `mygame`), the display name, the Git remote URL
   and the main branch.
4. **LFS backend:** pick where the binaries go, or create one right there with
   **+ New backend** (see guides [3](03-local-lfs-store.md), [4](04-self-hosted-lfs-server.md)
   and [5](05-hosted-lfs.md)). Nothing comes preselected. Each project gets its own repository
   inside the backend (for example `X:\LFSStore\MyGame.git`). If you are not ready, choose
   **Register without switching the backend now**: the `.lfsconfig` stays as it is and you apply
   a backend later on the project's LFS tab.
5. **Rules:** the default Unreal 5 `.gitattributes` template is shown for reference.
6. **Backup:** backup jobs are created after registration, on the Backups screen.
7. **Review:** check and create. If you chose a backend, the app applies it right after
   registering, exactly like `axp lfs use` (migration and verification included).

## With the CLI

```powershell
axp project create mygame --path X:\Projects\MyGame --remote git@git.example.com:team/mygame.git
axp project create site --path X:\Projects\website           # any Git repository: kind generic
axp project create mygame2 --path X:\Projects\MyGame2 --kind generic   # Unreal folder, but as generic
axp project list
axp project show mygame
```

`--remote` takes any clone URL (`https://`, `ssh://`, `git@host:...`, `file://`). The old
`owner/name` form still works and becomes a GitHub URL. `--branch` defaults to `main`.

## What you can do from the project screen

| Action | CLI | What it does |
| --- | --- | --- |
| Open folder | `axp project open mygame` | Opens the folder in Explorer |
| Check integrity | `axp project check mygame [--quick]` | Every LFS object exists and matches its SHA-256 (read only) |
| Sync | `axp project sync mygame [--dry-run]` | `git lfs push --all` of what is missing on the backend, then verifies |
| History and restore | `axp project history mygame` | Recent commits plus what the app did to the project |
| Restore a version | `axp project restore mygame --rev v1.2 --to X:\Restore\MyGame-v1` | A clean copy of any tag, branch or commit in a new folder |
| Cloud agents | `axp project agents mygame` | Text for your `AGENTS.md` ([guide 12](12-cloud-agents.md)) |

`axp project remove mygame` only removes the registration. No file is deleted.

Next: choose where the binaries live, starting with the simplest,
[3. Local LFS store](03-local-lfs-store.md).
