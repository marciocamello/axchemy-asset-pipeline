# 9. Restic backups in three layers

**Goal:** encrypted, deduplicated, versioned backups of your LFS store and of your project
folder on any remote, with a password only you have.

## The three layers

| Layer | What | Where | Protects against |
| --- | --- | --- | --- |
| 1 | The local LFS store (the original objects) | A folder on another disk | A broken project disk; Git hosting limits |
| 2 | Restic snapshots of the store | A remote (Drive, S3, SFTP...) | Losing the store disk, ransomware, theft, fire |
| 3 | The project folder, uncommitted work included | Restic snapshots or a daily Zip on a remote | Losing work you have not committed yet |

Layer 1 is the backend from [guide 3](03-local-lfs-store.md). This guide sets up layers 2 and 3.

[Restic](https://restic.net) encrypts everything on your PC before upload and only uploads chunks
it has not seen before, so a daily backup of a 40 GB store usually sends a few MB.

## 1. Create a Restic repository on the remote

You need a remote first ([guide 7](07-google-drive-remote.md) or [8](08-other-remotes.md)).

**App:** Backups → **+ Repository** → remote `gdrive`, path `restic`, check
**Create the repository now (restic init)**, type and confirm the password.

**CLI:**

```powershell
axp backup repo add cloud --remote gdrive --path restic --init --password-stdin
```

(or `--password-file X:\secure\restic.txt` to import it from a file). Without `--init` it opens
a repository that already exists.

> **Keep the password somewhere off this PC** (a password manager, a paper in a drawer).
> Without it the backup cannot be opened by anyone, including you.

The password goes to the Windows Credential Manager (`axp/restic/<id>`), or to
`<data folder>\secrets.json` only if you chose that in Settings. Restic runs over rclone
(`rclone:gdrive:AxChemyBackups/restic`), so any remote works.

Optional: put the Restic cache on a fast disk that is not `C:`:

```powershell
axp backup repo set cloud --cache-dir X:\ResticCache
```

## 2. Layer 2: back up the LFS store

**App:** Backups → **+ Backup job** → layer 2 → store `home` → repository `cloud`.

**CLI:**

```powershell
axp backup job add --store home --repo cloud
axp backup run lfs-home --dry-run
axp backup run lfs-home
```

The job covers the whole store folder, so every project in that store is included.

## 3. Layer 3: back up the project folder

Restic (recommended):

```powershell
axp backup job add --project mygame --repo cloud
axp backup run proj-mygame
```

Default exclusions: `DerivedDataCache`, `Intermediate`, `Binaries`, `Saved` and `.git/lfs`
(the LFS objects are already in layers 1 and 2). Pass `--exclude` (repeatable) to replace the
list.

Or a daily Zip, one full file per day, readable without Restic:

```powershell
axp backup job add --project mygame --zip-remote nas --zip-path zip
```

## 4. Retention

Choose how many snapshots to keep:

```powershell
axp backup repo set cloud --keep-daily 7 --keep-weekly 4 --keep-monthly 12
axp backup forget cloud          # simulates only: shows what would be removed
```

Applying retention deletes old snapshots, so it is off by default. To allow it on a repository
you must turn on pruning and confirm by typing the repository id:

```powershell
axp backup repo set cloud --allow-prune true
axp backup forget cloud --apply --confirm cloud
```

Leave it off until you have done at least one restore test.

## 5. Look at your snapshots

```powershell
axp backup snapshots cloud
axp backup snapshots cloud --project mygame --layer 3
```

Next: run this every night with [10. Schedules](10-schedules.md), and prove you can get it back
with [11. Verify and restore](11-verify-and-restore.md).
