# 13. New PC or reinstall

**Goal:** all your AxChemy configuration (projects, backends, remotes, Restic repositories, jobs,
schedules and history) on another PC, from one file.

## Export

**App:** Settings → **Export and import the configuration** → **Export to file…**. **CLI:**

```powershell
axp config export X:\Backups\axchemy.axpbackup
axp config export X:\Backups\axchemy.axpbackup --no-history
```

Passwords are **not** included unless you ask. To include the Restic passwords and the remotes
from `rclone.conf`, encrypted with a password of your choice (8+ characters):

```powershell
axp config export X:\Backups\axchemy-full.axpbackup --with-secrets --password-stdin
```

Keep that file as safe as the passwords themselves.

## Import

Import always shows a preview first and never deletes anything:

```powershell
axp config import X:\Backups\axchemy.axpbackup               # preview
axp config import X:\Backups\axchemy.axpbackup --apply       # import new items
axp config import X:\Backups\axchemy.axpbackup --apply --overwrite   # also replace items with the same id
```

Add `--password-stdin` for a file exported with secrets. Before applying, the current state is
exported to `<data folder>\config-backups`, so you can go back.

Schedules are imported as data only; create the Windows tasks again on the new PC (paths and
`axp.exe` usually differ).

## After importing

- Check that project folders and the store exist at the same paths, or update them.
- `axp tools`, then `axp remote test <name>` and `axp backup check <repo>`.
- Reauthorize Google Drive if the token expired: `axp remote authorize gdrive`.
