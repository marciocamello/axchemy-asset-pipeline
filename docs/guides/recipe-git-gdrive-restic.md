# Recipe: Git + Google Drive + Restic for an Unreal project

**The setup in one page.** Code on any Git host, every large binary in a Git LFS store on your
own disk, and encrypted, versioned backups on the Google Drive storage you already pay for. No
LFS bandwidth bill, no server to run, no history rewrite.

```
            ┌──────────── your PC ─────────────┐
 code  ───▶ │  MyGame\  (Git working copy)      │ ───▶  GitHub / GitLab / Forgejo / ... (code + LFS pointers)
            │     │ git push (LFS objects)      │
            │     ▼                             │
 layer 1    │  X:\LFSStore\MyGame.git  (bare)   │
            └─────┬──────────────────┬──────────┘
                  │ restic (layer 2)  │ restic (layer 3: project folder, uncommitted work)
                  ▼                   ▼
            Google Drive: AxChemyBackups/restic   (encrypted, deduplicated, versioned)
```

Time: about an hour, plus the first upload. Each step links to the full guide.

## 0. Tools

```powershell
winget install Git.Git
winget install GitHub.GitLFS
winget install Rclone.Rclone
winget install restic.restic
git lfs install
axp tools
```

Build the app and choose a data folder: [guide 1](01-getting-started.md).

## 1. Register the project

```powershell
axp project create mygame --path X:\Projects\MyGame --remote https://github.com/me/mygame.git
```

[Guide 2](02-register-a-project.md). In the app: **New project**.

## 2. Layer 1: a local LFS store on another disk

```powershell
axp lfs backend add home --kind local --path X:\LFSStore --init
axp lfs use mygame home --dry-run
axp lfs use mygame home                 # verified twice by SHA-256 before .lfsconfig is written
git -C X:\Projects\MyGame add .lfsconfig
git -C X:\Projects\MyGame commit -m "chore: LFS objects in local store"
git -C X:\Projects\MyGame push
```

GitHub LFS already over quota? Add `--from-local`: [guide 6](06-migrate-between-backends.md).
Details: [guide 3](03-local-lfs-store.md).

## 3. Google Drive through rclone

Create your own OAuth client (10 minutes, free, much faster than the shared one), then:

```powershell
axp remote add gdrive --kind drive --set client_id=XXXX.apps.googleusercontent.com `
  --secret-stdin client_secret --root AxChemyBackups --oauth-test-mode
axp remote authorize gdrive
axp remote set gdrive --bwlimit "08:00,5M 23:00,off" --daily-cap 700G
```

[Guide 7](07-google-drive-remote.md) has the Google Cloud console steps and explains the
7-day token of Testing mode.

## 4. Restic repository on the Drive

```powershell
axp backup repo add cloud --remote gdrive --path restic --init --password-stdin
```

Write the password down somewhere that is not this PC. [Guide 9](09-restic-backups.md).

## 5. Layers 2 and 3

```powershell
axp backup job add --store home --repo cloud          # layer 2: the whole LFS store
axp backup job add --project mygame --repo cloud      # layer 3: project folder, no caches
axp backup run lfs-home
axp backup run proj-mygame
```

The first layer 2 run uploads the whole store (Drive takes about 750 GB a day); after that only
what changed.

## 6. Every night, by itself

```powershell
axp schedule add --backup lfs-home --daily 02:00
axp schedule add --backup proj-mygame --daily 03:00
axp schedule add --check cloud --weekly sun --at 05:00
axp schedule add --restore-test cloud --weekly sat --at 06:00
```

[Guide 10](10-schedules.md).

## 7. Prove it

```powershell
axp project check mygame
axp backup restore-test cloud
axp project restore mygame --rev main --to X:\Restore\MyGame-check
```

Then do the fire drill once: a fresh clone on another machine, store restored from Drive, open
in Unreal. [Guide 11](11-verify-and-restore.md).

## 8. Tell your cloud agents

```powershell
axp project agents mygame     # paste into AGENTS.md
```

[Guide 12](12-cloud-agents.md).

## What you end up with

- Code and history on your Git host, as before. Clones are small and fast.
- Every version of every binary in a store you own, with no bandwidth or storage bill.
- Two more copies on Google Drive: the store (layer 2) and your working folder including
  uncommitted work (layer 3), encrypted with a key only you have.
- A daily schedule, weekly checks and a restore test, with history in the app.
- Nothing ever deleted by the tool: no `sync`, no history rewrite, restores only to new folders.
