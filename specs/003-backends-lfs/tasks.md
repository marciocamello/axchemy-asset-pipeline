---
description: "Tasks for spec 003 — LFS backends"
---

# Tasks: LFS backends

**Input**: `/specs/003-backends-lfs/` (spec.md, plan.md)

**Tests**: required by the constitution (principle VII) — core and CLI, with isolated Git.

## Format: `[ID] [P?] [Story] Description`

## Phase 1: Setup

- [x] T001 Spec, plan and tasks for 003; D-012 to D-016 in `docs/DECISIONS.md`
- [x] T002 `sha2` dependency; `GitRunner` in `git.rs` with tests (git version, isolated env)

## Phase 2: Foundational

- [x] T003 `config.rs` v2: `backends[]`, `projects[].lfs`; v1 read and rewritten as v2; tests
- [x] T004 `backend.rs`: kinds, URL building (local/forgejo/github/azure/http), validation; tests
- [x] T005 `lfs.rs`: read/write `.lfsconfig` (only `lfs.url`, no BOM, LF), detect BOM; tests
- [x] T006 testutil: isolated Git (temporary gitconfig with the LFS filter), repo with objects, bare store

## Phase 3: User Story 1 - Backends (P1) 🎯 MVP

- [x] T007 [US1] Registration: add (with `--init` for a local store), list, show, remove (refuses when in use)
- [x] T008 [US1] Connection test: local (bare, exact path, writable) and HTTP (smudge); tests with a fake server
- [x] T009 [US1] CLI `axp lfs backend add|list|show|remove|test` with `--json`

## Phase 4: User Story 2 - Apply backend (P1)

- [x] T010 [US2] `lfs status` (current URL, backend, git, objects, bytes, BOM)
- [x] T011 [US2] `lfs use` without objects: writes `.lfsconfig` and link; CLI `axp lfs status|use`

## Phase 5: User Story 3 - Migration (P1)

- [x] T012 [US3] Plan (`--dry-run`): source, destination, objects, bytes
- [x] T013 [US3] Migration: fetch --all, local SHA-256, push --all, `--no-local` clone + fetch + SHA-256, only then `.lfsconfig`
- [x] T014 [US3] Tests: success between two stores, source intact, failure does not change `.lfsconfig`
- [x] T015 [US3] CLI integration tests (`cli_lfs.rs`)

## Phase 6: App

- [x] T016 Tauri commands `lfs_*` (migration on a separate thread)
- [x] T017 LFS backends screen: real table, register, test, remove, simulate and migrate
- [x] T018 Project: real LFS backend card, `.lfsconfig` panel and LFS tab
- [x] T019 Wizard: LFS backend step picks a registered backend; creation applies the backend

## Phase 7: Polish

- [x] T020 clippy, tests, typecheck, build; check in the real app with stores in `target/`
- [x] T021 CHANGELOG, README (`axp lfs` commands), tasks checked off
