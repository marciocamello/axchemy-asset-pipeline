# 10. Schedules

**Goal:** backups, checks, restore tests and copies that run on their own, even with the app
closed.

Each schedule becomes a task `\AxChemy\<id>` in the Windows Task Scheduler that runs
`axp schedule exec <id>`. Results are written to the history database, so the app shows the last
run and the next one.

## Create schedules

**App:** Schedules → **+ Schedule**, or **+ Schedule** next to a backup job or repository.

**CLI:**

```powershell
# every night: store (layer 2) and project (layer 3)
axp schedule add --backup lfs-home --daily 02:00
axp schedule add --backup proj-mygame --daily 03:00

# every Sunday: check 5% of the data in the repository, only on AC power
axp schedule add --check cloud --weekly sun --at 05:00 --ac-only true

# every Saturday: restore test into a temporary folder
axp schedule add --restore-test cloud --weekly sat --at 06:00

# plain copy of a folder to a remote
axp schedule add --copy X:\Deliveries --remote gdrive --to deliveries --daily 22:30
```

Default ids are `bk-<job>`, `check-<repo>`, `rt-<repo>` and `copy-<remote>`; use `--id` to pick
your own.

Options:

| Option | Default | Meaning |
| --- | --- | --- |
| `--run-if-missed true\|false` | true | Run as soon as possible if the PC was off at the time |
| `--ac-only true\|false` | false | Only on AC power (laptops) |
| `--network-only true\|false` | true | Only with a network connection |

## Manage them

```powershell
axp schedule list                 # next run and last result
axp schedule run bk-proj-mygame   # "Run now"
axp schedule runs                 # recent runs of all schedules
axp schedule set bk-proj-mygame --daily 01:30
axp schedule disable bk-proj-mygame   # and enable
axp schedule remove bk-proj-mygame    # removes only the task the app created; history stays
```

## Which `axp.exe` the tasks call

The scheduler needs a stable path to `axp.exe`. The app detects the one next to it; to use
another:

```powershell
axp schedule info
axp schedule config --axp "X:\Tools\AxChemy\axp.exe"
```

## Development builds

In a development build (or with `AXP_HOME` set), the default scheduler is **folder only**: the
task XML is written to `<data folder>\scheduler` and nothing is registered in Windows. Switch it
in Settings or with `axp settings set --scheduler windows` when you want real tasks.
