# Implementation Plan: Usability and Git remote

**Spec**: [spec.md](spec.md) · **Date**: 2026-12-16

## Architecture

- `project.rs`: `validate_remote`, `remote_host`, `migrate_legacy_remote`; `CodeRepo.remote`
  with `alias = "repo"`; `config.rs` v7 converts `dono/nome`.
- `service.rs`: `inspect_folder` reads `rev-parse --show-toplevel`, `remote get-url origin` and
  `symbolic-ref --short HEAD` (read-only, with the workspace's `GitRunner`).
- `service.rs`: `Workspace::tools()` gathers the versions of git, git-lfs, rclone and restic.
- App: extended `Field` and `SelectField`; `HelpPanel` (collapsible, remembers whether it is open),
  `Term` (term with explanation), `ConfirmButton`; `data/help.ts` with the help texts.
- Tests: core (validation, migration, detection with isolated Git), CLI (`--remote`, `--repo`,
  `axp tools`); app typecheck and build.

## Constitution

- VII: Git detection in tests only with `TestGit` (isolated config, ceiling at `target/test-tmp`).
- IX: nothing is deleted; inspection only reads the repository.
