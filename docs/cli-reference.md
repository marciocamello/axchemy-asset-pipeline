# `axp` CLI reference

Every action in the app has an `axp` command, so the same work can be scripted, scheduled or
handed to an agent. Messages printed by the CLI are still in Portuguese (B-010); commands and
flags are the same in any language.

Step-by-step tutorials: [guides](guides/README.md).

## Global options

| Option | Meaning |
| --- | --- |
| `--json` | Stable JSON output: `{"ok":true,"data":...}` or `{"ok":false,"error":{"code","message"}}` |
| `--home <folder>` | Data folder for this command (same as `AXP_HOME`) |
| `-v`, `--verbose` | Phases, progress and every git/restic/rclone command on stderr |
| `--log-file <file>` | Append the run's log to this file |

## General

```powershell
axp info                        # core name and version
axp tools                       # git, git-lfs, rclone, restic: version or how to install
axp home                        # data folder in use and where it came from
axp home set "X:\AxChemyData"   # use this folder from now on (moves nothing)
axp activity list --limit 20    # recent actions
```

### Data folder

Order: `--home` or `AXP_HOME` → the folder chosen in the app or with `axp home set` → in the
installed app, `%APPDATA%\AxChemy` (a development build has no default and asks). The choice is
kept in `AXP_LOCATION_FILE`, `axp-location.json` next to the executable (development) or
`%APPDATA%\AxChemy\location.json` (installed). A folder inside a Cargo `target\` is refused.

## Settings and configuration

```powershell
axp settings show
axp settings set --secrets windows|file|auto      # Windows Credential Manager or secrets.json
axp settings set --scheduler windows|folder|auto  # real Task Scheduler or XML files only
axp settings set --axp auto|"X:\path\axp.exe"     # axp.exe the scheduled tasks call
axp settings set --debug on|off                   # full command output and GIT_TRACE in logs
axp settings set --theme dark|light|system --language en|pt-BR

axp config export <file.axpbackup> [--no-history] [--with-secrets --password-stdin|--password-file <f>]
axp config import <file.axpbackup> [--apply] [--overwrite] [--no-history] [--password-stdin|--password-file <f>]
```

Import without `--apply` only shows a preview. Nothing is deleted; before applying, the current
state is exported to `<data folder>\config-backups`.

## Projects

```powershell
axp project create <id> --path <folder> [--kind generic|unreal] [--name <name>] [--remote <git url>] [--branch <branch>]
axp project list
axp project show <id>
axp project remove <id>                    # registration only; no file is deleted
axp project open <id>                      # Explorer
axp project check <id> [--quick]           # LFS integrity, read only; --quick skips SHA-256
axp project sync <id> [--dry-run]          # git lfs push --all of what the backend lacks, then verify
axp project history <id> [--limit 30]      # commits and app actions
axp project restore <id> --rev <rev> --to <new folder>   # tag, branch, hash or main~3
axp project agents <id>                    # text for AGENTS.md
```

`--remote` accepts any clone URL (`https://`, `ssh://`, `git@host:...`, `file://`); `owner/name`
becomes a GitHub URL. The folder is the root of a Git repository (`generic`) or an Unreal project
with a `.uproject` (`unreal`, which also reads the engine version). Without `--kind`, a folder with
a `.uproject` is Unreal and any other Git folder is generic.

## LFS backends

```powershell
axp lfs backend add <id> --kind local   --path X:\LFSStore [--init]
axp lfs backend add <id> --kind forgejo --server https://git.example.com --repo <owner>[/<name>]
axp lfs backend add <id> --kind github  --repo <owner>[/<name>]
axp lfs backend add <id> --kind azure   --repo <org>/<project>[/<repo>]
axp lfs backend add <id> --kind http    --url "https://lfs.example.com/{repo}.git/info/lfs"
axp lfs backend list | show <id> | test <id>
axp lfs backend remove <id>               # registration only; refused while a project uses it

axp lfs status <project>
axp lfs use <project> <backend> [--dry-run] [--repo <name>] [--from-local [--accept-missing]]
```

`--kind gitea` is an alias of `forgejo`. `lfs use` fetches all objects from the source (skipped
when the folder has them all), checks each SHA-256, pushes to the destination, checks again from
a clean clone and only then writes `.lfsconfig` (UTF-8 without BOM). It never rewrites history,
never deletes on the old backend and never commits. `--from-local` uses only the objects in the
working copy; with missing objects it exits with code 3 unless `--accept-missing`.

## rclone remotes

```powershell
axp remote info                       # rclone version and which rclone.conf is used
axp remote add <name> --kind drive|sftp|s3|local [--set FIELD=VALUE ...] [--secret-stdin FIELD ...] [--root <folder>] [--oauth-test-mode]
axp remote authorize <name>           # Google Drive: browser sign-in, token to rclone.conf
axp remote set <name> [--set ...] [--secret-stdin ...] [--root <folder>] [--transfers 1-32] [--bwlimit <spec>] [--daily-cap 700G|off] [--oauth-test-mode true|false]
axp remote list | show <name> | test <name> | status <name>
axp remote copy <folder> <name> [--to <subfolder>] [--dry-run]   # rclone copy, never deletes
axp remote remove <name>              # from rclone.conf only
```

`rclone.conf` order: `AXP_RCLONE_CONFIG` → `<data folder>\rclone.conf` when the data folder is
not the default → rclone's default.

## Restic backups

```powershell
axp backup info
axp backup repo add <id> --remote <remote> --path <folder> [--init] [--password-stdin|--password-file <f>] [--cache-dir <folder>]
axp backup repo set <id> [--keep-last N] [--keep-daily N] [--keep-weekly N] [--keep-monthly N] [--allow-prune true|false] [--check-subset 5%] [--cache-dir <folder>]
axp backup repo list | show <id> | remove <id>      # remove: registry and vault only

axp backup job add --store <backend> --repo <repo>                  # layer 2 (id lfs-<backend>)
axp backup job add --project <id> --repo <repo> [--exclude ...]     # layer 3 Restic (id proj-<id>)
axp backup job add --project <id> --zip-remote <remote> --zip-path <folder>   # layer 3 daily Zip
axp backup job list | remove <id>

axp backup run <job> [--dry-run]
axp backup snapshots <repo> [--project <id>] [--layer 2|3] [--job <job>]
axp backup check <repo> [--subset 5%|1/10]
axp backup restore <repo> <snapshot|latest> --to <new folder> [--include <path>]
axp backup restore-test <repo> [<snapshot>]
axp backup forget <repo>                              # simulates retention
axp backup forget <repo> --apply --confirm <repo>     # only with --allow-prune true
```

Layer 3 default exclusions: `DerivedDataCache`, `Intermediate`, `Binaries`, `Saved`, `.git/lfs`.

## Schedules (Windows Task Scheduler, folder `\AxChemy\`)

```powershell
axp schedule info
axp schedule config --axp <path|auto>
axp schedule add (--backup <job> | --check <repo> | --restore-test <repo> | --copy <folder> --remote <name> [--to <sub>])
                 (--daily HH:MM | --weekly mon,tue,... --at HH:MM)
                 [--id <id>] [--run-if-missed true|false] [--ac-only true|false] [--network-only true|false]
axp schedule list | show <id>
axp schedule set <id> [--daily ...|--weekly ... --at ...] [options]
axp schedule enable <id> | disable <id>
axp schedule run <id>                 # run now
axp schedule runs [<id>] [--limit 20]
axp schedule remove <id>              # removes the task the app created; history stays
```

Default ids: `bk-<job>`, `check-<repo>`, `rt-<repo>`, `copy-<remote>`. Weekdays also accept
Portuguese abbreviations (`seg,ter,...`).
