# 4. Self-hosted LFS server (Forgejo or Gitea)

**Goal:** LFS objects on your own Forgejo or Gitea server, reachable by every machine of the
team, with file locking.

Use this when more than one person (or PC) needs the binaries over the network. A small VPS, a
home server or a NAS that runs Docker is enough. The code can stay where it is (for example on
GitHub); only `lfs.url` points to your server.

## Before you start

- A Forgejo or Gitea instance with LFS enabled (it is on by default in recent versions;
  `[server] LFS_START_SERVER = true` in `app.ini`).
- An owner (user or organization) on that server where the LFS repositories will be created,
  for example `studio`.
- For each project, an empty repository on the server with the same name you will use in
  AxChemy (for example `studio/MyGame`). It only holds LFS objects; the code can live elsewhere.
- Your credentials in the Git Credential Manager (a `git push` to that server once is enough).
  AxChemy never stores server passwords or tokens.

## 1. Create the backend

**App:** LFS backends → **+ Add backend** → type **Forgejo / Gitea** → server
`https://git.example.com`, repository `studio` (the owner). **Test**.

**CLI:**

```powershell
axp lfs backend add forge --kind forgejo --server https://git.example.com --repo studio
axp lfs backend test forge
```

With `--repo studio` (an owner) each project gets
`https://git.example.com/studio/<repo>.git/info/lfs`. With `--repo studio/MyGame` the backend
points to one repository only.

`--kind gitea` is accepted as an alias.

## 2. Apply it to the project

```powershell
axp lfs use mygame forge --dry-run
axp lfs use mygame forge --repo MyGame
```

`--repo` is the repository name on the server (default: the name the project already uses, or
the project id). The migration steps and guarantees are the same as in
[guide 3](03-local-lfs-store.md#2-apply-it-to-the-project): fetch, SHA-256, push, verify again
from a clean clone, and only then write `.lfsconfig`.

Commit and push the `.lfsconfig` so every clone uses the server.

## 3. File locking (optional)

Forgejo and Gitea implement the Git LFS locking API. To lock Unreal assets while you edit them,
mark them lockable in `.gitattributes`:

```gitattributes
*.uasset filter=lfs diff=lfs merge=lfs -text lockable
*.umap   filter=lfs diff=lfs merge=lfs -text lockable
```

and use `git lfs lock Content/Maps/Main.umap` / `git lfs unlock ...`. The Unreal Editor's Git
plugin can show the locks.

## Backups

The server is not a backup. If the LFS data folder of the server is reachable from a PC with
AxChemy, back it up as layer 2 ([guide 9](09-restic-backups.md)); otherwise back up the server
with its own tools. Layer 3 (the project folder) works the same for any backend.
