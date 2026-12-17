# 3. Local LFS store

**Goal:** every Git LFS object of your project in a folder on another disk, served with
`file://`. No server, no Docker, no monthly bill.

This is the simplest backend and the one most solo developers and small teams on a LAN should
start with. Your code still goes to your Git host; only the large files stay on your disk (and,
with [guide 9](09-restic-backups.md), in encrypted backups in the cloud).

## How it works

Git LFS supports a bare repository in a folder as its endpoint. AxChemy writes a `.lfsconfig` in
your project such as:

```ini
[lfs]
	url = file:///X:/LFSStore/MyGame.git
```

From then on `git push` sends the code to your Git host and the LFS objects to
`X:\LFSStore\MyGame.git`. `git clone` and `git pull` read the objects back from there.

A store is a **folder**; each project gets its own bare repository inside it
(`X:\LFSStore\<Project>.git`). Two projects never share one.

## Choose the disk

- Prefer a different physical disk from the project, so a failed disk does not take both.
- An HDD is fine: LFS objects are written once and read rarely.
- Leave room: the store keeps every version of every binary. Count at least the size of the
  project's `.git\lfs` folder plus growth.

## 1. Create the backend

**App:** LFS backends → **+ Add backend** → type **Local folder store** → id `home`, store folder
`X:\LFSStore` → check **Create the folder now if it doesn't exist yet**. Then click **Test**.

**CLI:**

```powershell
axp lfs backend add home --kind local --path X:\LFSStore --init
axp lfs backend test home
```

## 2. Apply it to the project

Simulate first. The dry run lists how many objects and bytes would move and writes nothing.

**App:** project → LFS tab → choose `home` → **Simulate migration**, then **Migrate**.

**CLI:**

```powershell
axp lfs use mygame home --dry-run
axp lfs use mygame home
```

What `lfs use` does, in order:

1. fetches every LFS object from the current source (`git lfs fetch --all`; skipped when the
   folder already has all of them);
2. checks each object's SHA-256;
3. pushes everything to the store (`git lfs push --all`);
4. clones the store again into a clean temporary folder and checks every SHA-256 a second time;
5. only then rewrites `.lfsconfig` (UTF-8 without BOM).

If any step fails, `.lfsconfig` is left as it was. It never rewrites history, never deletes
anything on the old backend and never commits for you.

## 3. Commit the `.lfsconfig`

The app shows the two commands. Run them yourself:

```powershell
git add .lfsconfig
git commit -m "chore: LFS objects in local store"
git push
```

## 4. Check

```powershell
axp lfs status mygame        # lfs.url, backend, object count and bytes
axp project check mygame     # every object present and with the right SHA-256
```

## Day to day

Nothing changes: `git add`, `git commit`, `git push`. LFS writes new objects to the store on
push. If a push was interrupted, **Sync** on the project screen (`axp project sync mygame`)
sends what is missing and checks it.

## Cloning on another PC

The other PC must see the same path (`X:\LFSStore`) or you change the URL there with a local
override:

```powershell
git config lfs.url file:///Y:/Shared/LFSStore/MyGame.git
```

A network share works too (`file:////server/share/LFSStore/MyGame.git`), but for a team over
the internet use a server ([guide 4](04-self-hosted-lfs-server.md)).

## Next

The store is now a single copy on a single disk. Back it up: [7. Google Drive
remote](07-google-drive-remote.md) and [9. Restic backups](09-restic-backups.md).
