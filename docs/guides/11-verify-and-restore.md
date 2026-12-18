# 11. Verify and restore

**Goal:** proof that you can get your project back. A backup you never restored is a hope, not
a backup.

## Verify the project and its LFS objects

```powershell
axp project check mygame          # every object exists and matches its SHA-256 (read only)
axp project check mygame --quick  # existence only, faster
axp project sync mygame --dry-run # what the backend is missing, and the code state
```

**App:** project screen → **Check integrity**. Nothing is fixed automatically; the report says
what is wrong.

## Restore an old version of the project (from Git + LFS)

Get any tag, branch or commit as a clean, complete copy in a new folder:

```powershell
axp project history mygame --limit 20
axp project restore mygame --rev v1.2 --to X:\Restore\MyGame-v1.2
axp project restore mygame --rev main~3 --to X:\Restore\MyGame-3-back
```

**App:** project → **History and restore** → **Restore this one** next to a commit.

It clones without downloading binaries, checks out that version, fetches only that version's LFS
objects from the backend, checks every SHA-256 and then materializes the files. The destination
must be new or empty and outside the project: your working copy is never touched.

## Verify the Restic repository

```powershell
axp backup check cloud                 # restic check reading 5% of the data (default)
axp backup check cloud --subset 1/10
axp backup restore-test cloud          # restores latest into a temporary folder, checks, cleans up
```

Schedule both ([guide 10](10-schedules.md)) so you find a problem before you need the backup.

## Restore from Restic

```powershell
axp backup snapshots cloud --project mygame --layer 3
axp backup restore cloud latest --to X:\Restored\mygame
axp backup restore cloud 3f6c68e1 --to X:\Restored\store --include /X/LFSStore/MyGame.git
```

**App:** Backups → repository → snapshots → **Restore…**.

Restores only go to a new or empty folder, never on top of a project.

## The fire drill: a fresh clone on another machine

Once in a while, do what you would do after losing the PC:

1. On another machine (or another folder), clone the code from your Git host.
2. If the LFS store is gone, restore it from layer 2 to a new folder.
3. Point the clone at it if the path differs:
   `git config lfs.url file:///Y:/Restored/LFSStore/MyGame.git`.
4. `git lfs pull` and open the project (for Unreal, open the `.uproject` and play a map).

If that works, your backups work.
