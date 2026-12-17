# 7. Google Drive remote

**Goal:** rclone connected to your Google Drive, ready to hold Restic backups and copies.

AxChemy talks to cloud storage through [rclone](https://rclone.org). A **remote** is an entry in
`rclone.conf`. The app only ever **copies** to a remote, never syncs: nothing is deleted at the
destination.

## Your own OAuth client (recommended)

Without one, rclone uses its shared client, which works but is much slower because of Google's
per-client limits. Creating your own takes about ten minutes and is free:

1. Go to the [Google Cloud console](https://console.cloud.google.com/) and create a project
   (any name, e.g. "rclone backups").
2. **APIs & Services → Library**: enable the **Google Drive API**.
3. **APIs & Services → OAuth consent screen**: user type **External**, fill in the app name and
   your e-mail, add your own Google account under **Test users**.
4. **APIs & Services → Credentials → Create credentials → OAuth client ID**, application type
   **Desktop app**. Copy the **Client ID** and **Client secret**.

rclone's own walkthrough is at <https://rclone.org/drive/#making-your-own-client-id>.

> **Testing mode and the 7-day token.** While the consent screen is in *Testing*, Google expires
> the refresh token every 7 days. Keep **OAuth client in Testing mode** checked in AxChemy: the
> app warns you 2 days before (Overview and Remotes) and refuses copies with an expired token
> instead of failing halfway. Reauthorize with one click. To stop this, publish the OAuth app on
> the consent screen.

## 1. Add the remote

**App:** Remotes → **+ New remote** → type **Google Drive** → name `gdrive`, Client ID and Client
secret (both or neither), root folder `AxChemyBackups`, check Testing mode if it applies.

**CLI** (the secret is read from standard input, so it never lands in your shell history):

```powershell
axp remote add gdrive --kind drive --set client_id=XXXX.apps.googleusercontent.com `
  --secret-stdin client_secret --root AxChemyBackups --oauth-test-mode
```

Without your own client:

```powershell
axp remote add gdrive --kind drive --root AxChemyBackups
```

## 2. Authorize

**App:** **Authorize in browser**. **CLI:**

```powershell
axp remote authorize gdrive
```

A browser window opens; sign in with the Google account and allow access. The token is written to
`rclone.conf`.

## 3. Test and set limits

```powershell
axp remote test gdrive        # lists the root folder
axp remote status gdrive      # space, uploads in the last 24 h, token state
axp remote set gdrive --transfers 4 --bwlimit "08:00,5M 23:00,off" --daily-cap 700G
```

- `--bwlimit` uses rclone's timetable syntax: 5 MB/s during the day, unlimited at night.
- `--daily-cap` caps what the app uploads in 24 h. Google Drive accepts about **750 GB per day**
  per account; a first backup of a big LFS store may take more than one day, and that is fine:
  the next run continues.

## Which `rclone.conf`

`axp remote info` shows it. Order: `AXP_RCLONE_CONFIG`, then `<data folder>\rclone.conf` when
the data folder is not the default one, then rclone's default. The app and the CLI always use
the same file.

## Copy a folder (without Restic)

For deliverables or anything you just want mirrored as plain files:

```powershell
axp remote copy X:\Deliveries gdrive --to deliveries --dry-run
axp remote copy X:\Deliveries gdrive --to deliveries
```

For versioned, encrypted backups use Restic: [9. Restic backups](09-restic-backups.md).
