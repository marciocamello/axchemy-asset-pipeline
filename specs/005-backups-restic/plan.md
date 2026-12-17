# Implementation Plan: Backups with Restic

**Spec**: [spec.md](spec.md) · **Date**: 2026-12-15

## Experiments (restic 0.20.0, all in `target/restic-exp`)

- `restic -r rclone:<remote>:<pasta> init --json` → `{"message_type":"initialized",...}`.
  restic calls `rclone serve restic --stdio` and inherits `RCLONE_CONFIG`; the cache goes to
  `RESTIC_CACHE_DIR`/`--cache-dir`.
- `backup . --json` run **inside** the source folder writes the snapshot with the folder as root
  (restoring does not recreate the absolute path). `--host` pins the host.
- Exclusions: `Intermediate` matches at any level; `.git/lfs` matches the relative path.
- Backup summary: `{"message_type":"summary", files_new, total_bytes_processed,
  data_added_packed, snapshot_id}`; progress in `"message_type":"status"` lines.
- JSON errors on stderr: `{"message_type":"exit_error","code":12,...}` wrong password,
  `code 10` repository does not exist.
- `restore --target <dir> --overwrite never --verify`; into a non-empty folder restic restores
  on top (that is why the app refuses beforehand).
- `check --read-data-subset 10% --json` → `{"message_type":"summary","num_errors":0,...}`.
- `forget --dry-run --json --keep-daily N` lists `keep`/`remove` per group.

## Architecture

- `crates/axp-core/src/secrets.rs`: `SecretStore` (Windows Credential Manager via `windows-sys`
  or a file in a non-default data folder) — D-025.
- `crates/axp-core/src/restic.rs`: `ResticRunner` (program, env, `RESTIC_PASSWORD`,
  `RCLONE_CONFIG`, cache, no window, timeout), JSON parsing, error classification.
- `crates/axp-core/src/backup.rs`: types (`RepoSettings`, `Retention`, `BackupJob`, `Layer`,
  `JobFormat`), default exclusions, validation; `config.json` v4 (`repos[]`, `jobs[]`) — D-024.
- `crates/axp-core/src/zipper.rs`: streaming Zip into `rclone rcat` (no temporary file).
- `crates/axp-core/src/service_backup.rs`: `Workspace::backup_*` with history and limits.
- CLI `axp backup ...` (`crates/axp-cli/src/backup_cmd.rs`), Tauri commands, Backups screen.

## Constitution

- I/II: thin core + CLI + app. VII: isolated tests (`AXP_HOME`, `RCLONE_CONFIG`, cache,
  secrets in a file, repositories in `target/test-tmp`). IX: no shell commands that delete/move;
  `restic forget/prune` only on test repositories in the tests; the app only deletes its own
  temporary restore-test folder (listed in `AGENTS.md`).
