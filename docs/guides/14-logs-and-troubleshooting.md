# 14. Logs and troubleshooting

## Where things are written

- **Activity panel** (app): every long operation shows phase, progress, speed, time left and the
  live log, with **Copy log** and **Open log file**.
- **Per-operation logs:** `<data folder>\logs`, secrets masked.
- **Daily log:** `<data folder>\logs\app_YYYY-MM-DD.log`.
- **History:** `axp activity list --limit 50`, and the project's **History** tab.

## More detail

```powershell
axp settings set --debug on                 # full output of every command and GIT_TRACE
axp lfs use mygame home --verbose --log-file migration.log
```

Every command accepts `--verbose` (phases, progress and each git/restic/rclone command on stderr)
and `--log-file <file>` (appends). Turn debug off when done: logs get large.

## For scripts and agents

Every command accepts `--json`:

```json
{"ok": true, "data": { ... }}
{"ok": false, "error": {"code": "lfs_url_in_use", "message": "..."}}
```

## Common problems

| Symptom | Likely cause | What to do |
| --- | --- | --- |
| `git lfs` says the `.lfsconfig` is invalid, or LFS ignores it | File saved as UTF-16 or with a BOM | Let AxChemy write it (`axp lfs use`), or save as UTF-8 without BOM |
| Migration from GitHub fails at "fetch" | GitHub LFS over quota | `--from-local` ([guide 6](06-migrate-between-backends.md)) |
| Drive copies stopped after a week | OAuth client in Testing mode, token expired | `axp remote authorize gdrive`, or publish the OAuth app |
| Drive is very slow | Using rclone's shared client | Create your own client ([guide 7](07-google-drive-remote.md)) |
| Backup says it cannot open the repository | Wrong or missing password | Check Settings → passwords; restore it from where you kept it |
| Scheduled task did not run | Folder-only scheduler in a dev build, or `axp.exe` moved | `axp schedule info`, `axp settings set --scheduler windows`, `axp schedule config --axp ...` |
| A tool is "missing" right after installing it | Old `PATH` | Open a new terminal or restart the app |

Still stuck? Open an issue with the log (secrets are masked, but read it before posting) or ask
in [Discussions](https://github.com/marciocamello/axchemy-asset-pipeline/discussions).
