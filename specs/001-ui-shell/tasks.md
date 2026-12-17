---
description: "Tasks for spec 001 — app visual shell"
---

# Tasks: App visual shell (UI shell)

**Input**: `/specs/001-ui-shell/` (spec.md, plan.md)

**Tests**: only the CLI smoke test and the type check; the UI has no logic in this spec.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel (different files, no dependency)
- **[Story]**: US1–US4 from the spec

## Phase 1: Setup

- [x] T001 Check tools (git, git-lfs, node, pnpm, rustc, cargo, tauri-cli, MSVC, WebView2)
- [x] T002 `git init` (main), `.gitignore`, `.gitattributes` (LF), `.editorconfig`
- [x] T003 Install Spec Kit (`specify init --here --integration claude --script ps`)
- [x] T004 Constitution in `.specify/memory/constitution.md`
- [x] T005 Spec 001 (spec, plan, tasks) and `docs/CHANGELOG.md`, `docs/DECISIONS.md`

## Phase 2: Foundational

- [x] T006 Cargo workspace at the root (`Cargo.toml`, optional `rust-toolchain.toml`)
- [x] T007 [P] `crates/axp-core` (lib with `VERSION`)
- [x] T008 [P] `crates/axp-cli` (`axp` binary, clap, `--version`, `--help`) + smoke test
- [x] T009 Tauri 2 app in `apps/desktop` (React + Vite + TS, pnpm), `src-tauri` in the workspace
- [x] T010 Tailwind 4 + theme tokens + local fonts (Inter, JetBrains Mono)
- [x] T011 shadcn/ui initialized and base components added
- [x] T012 TanStack Query, Zod and React Router configured
- [x] T013 Confirm `cargo build --workspace` and `pnpm tauri dev`

## Phase 3: User Story 1 - Navigation (P1) 🎯 MVP

- [x] T014 [US1] `AppShell` + `Sidebar` with the items, active item and machine card
- [x] T015 [US1] Routes for all screens; `Configurações` (Settings) as "Em breve" (Coming soon)
- [x] T016 [P] [US1] Common components: `Pill`, `StatCard`, `CodeBlock`, `CliHint`, `PageHeader`, "Disponível na spec NNN" (Available in spec NNN) notice

## Phase 4: User Story 2 - Overview and Project (P1)

- [x] T017 [P] [US2] Zod schemas + mock + hooks (projects, destinations, activity, rules)
- [x] T018 [US2] Overview screen
- [x] T019 [US2] Project screen (MeuJogo) with tabs

## Phase 5: User Story 3 - New project (P2)

- [x] T020 [US3] 6-step wizard with step 3 (LFS backend) complete

## Phase 6: User Story 4 - Remotes, Backups, Backends (P2)

- [x] T021 [P] [US4] Remotes screen
- [x] T022 [P] [US4] Backups screen (three layers, Restic or Zip)
- [x] T023 [P] [US4] LFS backends screen

## Phase 7: Polish

- [x] T024 `pnpm typecheck`, `pnpm build`, `cargo clippy`, `cargo test`
- [x] T025 Side-by-side visual check against the design (screenshots)
- [x] T026 Update `docs/CHANGELOG.md` and check off tasks

## Dependencies & Execution Order

- Phase 1 → Phase 2 → US1 → (US2, US3, US4 in any order) → Polish.
- T017 before T018–T023 (all screens consume the hooks).
