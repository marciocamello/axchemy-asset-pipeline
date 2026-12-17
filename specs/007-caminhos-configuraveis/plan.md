# Implementation Plan: Configurable paths

**Spec**: [spec.md](spec.md) · **Date**: 2026-12-16

## Architecture

- `crates/axp-core/src/home.rs`: `Home::resolve(env, chosen, dev)`; origins `env`,
  `chosen`, `app_data`, `explicit`; `Home::dev` marks a development build;
  `validate_data_dir` rejects a folder inside a Cargo `target/`.
- `crates/axp-core/src/location.rs`: reads and writes the location file (`{"data_dir": ...}`).
  The caller decides the file path; the core does not read environment variables.
- `crates/axp-core/src/settings.rs`: `AppSettings` in `config.json` v6 and the effective value of each
  item (`SettingsView`), `Workspace::settings`, `Workspace::set_settings`.
- Defaults (D-034): passwords in Windows for a chosen or default folder; `secrets.json` for
  `AXP_HOME`/explicit (tests). Windows scheduler only outside dev mode with a chosen or
  default folder; otherwise the folder scheduler. rclone's default `rclone.conf` only in the installed app.
- `axp.exe`: configured → provided by the client (CLI: its own executable) → next to the
  current executable → `axp.exe` from PATH.
- Tauri: resolves the folder before opening the window; in dev without a folder, opens the folder picker
  (`rfd`) and saves the choice. Commands `settings_get`, `settings_set`, `home_set` (restarts).
- Test `tests/sem_caminhos_do_pc.rs` reads the repository's text files and fails on the
  forbidden patterns (built from pieces, so the test itself does not contain the text).

## Constitution

- VII: tests with temporary `AXP_HOME` and `AXP_LOCATION_FILE` in `target/test-tmp`; no
  test writes to the Windows vault or to the Task Scheduler. IX: nothing is deleted or moved; changing the folder
  only changes the location file.
