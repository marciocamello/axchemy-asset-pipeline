# Implementation Plan: rclone remotes

**Branch**: `004-remotes-rclone` | **Date**: 2026-12-15 | **Spec**: [spec.md](./spec.md)

## Summary

An `rclone` module in `axp-core` that calls the `rclone` binary (like `git` in 003), with the
`rclone.conf` chosen by the client; app settings per remote in `config.json` v3;
bytes sent in SQLite; `axp remote ...` CLI; Remotes screen and Overview alerts.

## Technical Context

**Language/Version**: Rust 1.93 (edition 2024), TypeScript 6

**Primary Dependencies**: those from 003. None new.

**External tools**: rclone 1.76, through `std::process::Command` with `CREATE_NO_WINDOW`,
explicit `RCLONE_CONFIG` and `--ask-password=false`.

**Storage**: `rclone.conf` (rclone's); `config.json` v3 (`remotes[]` with the app
settings); SQLite: table `transfers` (bytes sent per remote and time).

**Testing**: `rclone.conf`, sources and destinations in `target/test-tmp`; local remotes (`alias`);
SFTP/S3 on a closed port of 127.0.0.1; OAuth with a fake `rclone` (`.cmd`) that prints a
token. No test talks to Google.

**Constraints**: only `copy`; secrets never leave the core; the development app never uses the
real `rclone.conf`.

## Findings from the experiments (target/rclone-exp, 2026-12-15)

- `rclone config create NOME TIPO k=v --non-interactive` writes without asking and returns a JSON
  state; `--obscure` obscures the SFTP `pass`; the S3 `secret_access_key` and the Drive `client_secret`
  stay in plain text in `rclone.conf` (rclone behavior).
- `alias` with `remote=<pasta>` works as a "local folder"; rclone writes the folder with `/`.
- `rclone config dump` returns all options (including secrets and token) as JSON.
- Test: `rclone lsjson --max-depth 1 NOME:RAIZ --contimeout 5s --timeout 10s
  --low-level-retries 1 --retries 1` answers in ~0.2 s in all three cases: `directory not found`
  (connected), `dial tcp ... connectex` (down), `authError`/`Invalid Credentials` (credential).
- `rclone about NOME: --json` → `{total, used, free}`; S3 answers "doesn't support about".
- `rclone copy ... --use-json-log -v --stats 0` prints one JSON line per file
  (`"msg":"Copied (new)"`, `"size"`); `--max-transfer X --cutoff-mode soft` cuts at the cap
  (exit code 8).
- `rclone authorize drive CLIENT_ID SECRET` opens the browser and prints the token between
  `Paste the following into your remote machine --->` and `<---End paste`.
- A `drive` remote can be created with `token=<json> config_refresh_token=false` without network.

## Constitution Check

- I. CLI first: every action exists in `axp remote ...` and the app shows the command. ✔
- II. History: every action recorded, without secrets. ✔
- III. Never lose data: only `copy`; removing only takes it out of the registry. ✔
- IV. Isolated tests: `rclone.conf` and folders in `target/test-tmp`. ✔
- V. Standard tools: rclone does the work; the app does not reimplement any backend. ✔

## Project Structure

```text
crates/axp-core/src/rclone.rs        # runner, registration, test, about, authorize, copy
crates/axp-core/src/remote.rs        # RemoteSettings, validation, token, limits
crates/axp-core/migrations/0002_transfers.sql
crates/axp-core/src/service.rs       # Workspace: remote_*
crates/axp-cli/src/main.rs           # axp remote ...
crates/axp-cli/tests/cli_remote.rs
apps/desktop/src-tauri/src/lib.rs    # remote_* commands
apps/desktop/src/pages/Remotes.tsx, Overview.tsx, data/*
```

## Complexity Tracking

No deviations.
