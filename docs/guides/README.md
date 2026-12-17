# Guides

Step-by-step tutorials for everything AxChemy Asset Pipeline does today. Each guide shows the
desktop app first and the equivalent `axp` command after it, so you can follow along in either
one (or hand the commands to a script or an agent).

All examples use neutral names: the project `mygame`, the drive `X:` and the Git server
`git.example.com`. Replace them with your own.

## Start here

| Guide | What you get |
| --- | --- |
| [Recipe: Git + Google Drive + Restic](recipe-git-gdrive-restic.md) | The whole setup in one page: code on any Git host, binaries in a local LFS store, encrypted backups on Google Drive |
| [1. Getting started](01-getting-started.md) | Tools installed, data folder chosen, the app running |
| [2. Register a project](02-register-a-project.md) | Your Unreal project in the app, with its Git remote |

## Where the big files live (Git LFS backends)

| Guide | What you get |
| --- | --- |
| [3. Local LFS store](03-local-lfs-store.md) | LFS objects in a folder on another disk, no server, no monthly bill |
| [4. Self-hosted LFS server](04-self-hosted-lfs-server.md) | LFS on your own Forgejo or Gitea |
| [5. Hosted LFS: GitHub, Azure DevOps, any Batch API](05-hosted-lfs.md) | LFS on a hosted service |
| [6. Move between backends](06-migrate-between-backends.md) | Migrate safely from one backend to another, including when GitHub LFS is over quota |

## Backups

| Guide | What you get |
| --- | --- |
| [7. Google Drive remote](07-google-drive-remote.md) | rclone talking to your Google Drive, with your own OAuth client |
| [8. Other remotes: S3, R2, B2, SFTP/NAS, a disk](08-other-remotes.md) | Any other backup destination |
| [9. Restic backups in three layers](09-restic-backups.md) | Encrypted, deduplicated snapshots of the LFS store and of the project folder |
| [10. Schedules](10-schedules.md) | Backups, checks and copies that run every day, even with the app closed |
| [11. Verify and restore](11-verify-and-restore.md) | Proof that you can get your project back |

## Day to day

| Guide | What you get |
| --- | --- |
| [12. Cloud AI agents and LFS](12-cloud-agents.md) | Agents that work on code without touching your binaries |
| [13. New PC or reinstall](13-move-to-a-new-pc.md) | All your configuration moved with one `.axpbackup` file |
| [14. Logs and troubleshooting](14-logs-and-troubleshooting.md) | Where to look when something fails |

The full command list is in the [CLI reference](../cli-reference.md).
