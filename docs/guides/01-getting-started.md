# 1. Getting started

**Goal:** the tools installed, a data folder chosen and the app open.

Time: about 15 minutes. Windows 10 or 11 (64-bit).

## Install the external tools

AxChemy drives four well-known tools; it does not replace them.

| Tool | Needed for | Install |
| --- | --- | --- |
| Git | everything | `winget install Git.Git` |
| Git LFS | large files | `winget install GitHub.GitLFS`, then `git lfs install` once |
| rclone | cloud remotes (Drive, S3, SFTP) | `winget install Rclone.Rclone` |
| restic | encrypted backups | `winget install restic.restic` |

rclone and restic are optional until you set up backups. Open a new terminal after installing
so the `PATH` is refreshed.

Check what is missing:

- **App:** Settings → Tools. Each missing tool shows the command to install it; click
  **Check again** when done.
- **CLI:**

  ```powershell
  axp tools
  ```

## Build the app (until there is an installer)

You need Rust 1.93+, Node 22+ with pnpm and the MSVC Build Tools.

```powershell
git clone https://github.com/marciocamello/axchemy-asset-pipeline
cd axchemy-asset-pipeline
cargo build --workspace
cd apps/desktop
pnpm install
pnpm tauri dev
```

The CLI is `target\debug\axp.exe`. Add that folder to your `PATH` or call it by full path.

## Choose the data folder

The data folder keeps `config.json`, the history database (`axchemy.db`), logs and, if you
choose so, `rclone.conf` and `secrets.json`. It is small; put it somewhere you back up.

- **App:** on the first start the app asks for it. You can change it later in Settings → Data
  folder. Changing it never moves or deletes the old folder.
- **CLI:**

  ```powershell
  axp home                          # which folder is in use and why
  axp home set "X:\AxChemyData"     # use this folder from now on
  ```

  `--home <folder>` or the `AXP_HOME` variable override it for one command or one session.

The installed app (once there is one) defaults to `%APPDATA%\AxChemy`. A development build has no
default and refuses folders inside a Cargo `target\` folder, so `cargo clean` never wipes your
data.

## Pick a few settings

- **Where passwords live:** Settings, or `axp settings set --secrets windows|file|auto`.
  `windows` (the default) uses the Windows Credential Manager.
- **Theme and language:** `axp settings set --theme dark|light|system --language en|pt-BR`.
- **Debug logs:** `axp settings set --debug on` writes the full output of every command
  (see [guide 14](14-logs-and-troubleshooting.md)).

## The first-run checklist

The Overview screen shows four steps until they are done: install the tools, set up where large
files are stored, register a project, add a backup destination. The next guides follow the same
order.

Next: [2. Register a project](02-register-a-project.md).
