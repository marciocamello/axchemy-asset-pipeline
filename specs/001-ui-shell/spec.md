# Feature Specification: App visual shell (UI shell)

**Feature Branch**: `001-ui-shell` (work directly on `main` in this early phase)

**Created**: 2026-12-15

**Status**: Done (2026-12-15)

**Input**: Owner's request: "first the whole visual, then feature by feature". Implement
the 6 screens of the reference design (a private design canvas, "AxChemy Asset
Pipeline") with sample data, no real logic.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Navigate through all screens (Priority: P1)

The owner opens the desktop app and sees the fixed sidebar on the left with: Visão geral (Overview),
Projetos (Projects), Novo projeto (New project), Remotes (rclone), Backups (Restic), Backends LFS
(LFS backends) and Configurações (Settings). Clicking each item opens the matching screen, with the
active item highlighted in teal.

**Why this priority**: it is the structure every following feature will plug into. Without it
nothing else has a place to live.

**Independent Test**: run `pnpm tauri dev`, click each sidebar item and check that the right
screen appears and the item becomes active.

**Acceptance Scenarios**:

1. **Given** the app is open, **When** I click "Remotes (rclone)", **Then** I see the Remotes screen and
   the item gets background `#17302B` and teal text.
2. **Given** any screen, **When** I resize the window to 1280 px wide, **Then** the
   sidebar stays visible and the content scrolls without clipping text.

---

### User Story 2 - Overview and Project with sample data (Priority: P1)

The Overview shows the `gdrive` token alert, the four indicators (Projects, local LFS store,
Google Drive, Last backup), the projects table (MeuJogo and OutroJogo), the
destinations and the recent activity with the equivalent `axp` command. Clicking MeuJogo
opens the project screen with tabs, the three cards (Code, LFS backend, Backup), the storage
rules, the generated `.lfsconfig`, the cloud agents block and the restore block.

**Why this priority**: these are the most used screens day to day and they show the app's mental model.

**Independent Test**: open the Overview, check texts and numbers against the design; click the project
and check the project screen.

**Acceptance Scenarios**:

1. **Given** the Overview, **When** I click "MeuJogo", **Then** the project screen opens
   with the breadcrumb "Projetos / MeuJogo".
2. **Given** the project screen, **When** I click the "Regras de armazenamento" (Storage rules) tab, **Then** the tab
   becomes active (the other tabs may show the same sample content in this spec).

---

### User Story 3 - New project wizard (Priority: P2)

The wizard has 6 steps (Source, Code, LFS backend, Rules, Backup, Review). The screen opens on
step 3, LFS backend, with the options Local store (recommended), Forgejo/Gitea, GitHub LFS, Azure
DevOps, Generic LFS and Perforce disabled (V2). It shows the store folder and repository name
fields, the SMR disk warning and the "O que será feito" (What will be done) block with the git commands and the equivalent
`axp` command. Back and Continue switch steps.

**Why this priority**: it is the entry flow for a new project, but it only depends on mocks.

**Independent Test**: go through the 6 steps with Back/Continue and change the backend option.

**Acceptance Scenarios**:

1. **Given** step 3, **When** I pick "GitHub LFS", **Then** the chosen card gets a teal
   border and the commands block changes to that backend's example.
2. **Given** step 3, **When** I try to pick Perforce, **Then** nothing happens (option
   disabled, V2 label).
3. **Given** any step, **When** I click Continue, **Then** the step indicator marks the
   current one as done and moves forward.

---

### User Story 4 - Remotes, Backups and LFS backends (Priority: P2)

- **Remotes**: list of remotes (gdrive, sftp-box, lfsstore-local), `gdrive` detail with an
  OAuth Testing-mode warning, client/scope/root folder fields, limits (transfers,
  bandwidth, daily cap), the "Só copy, nunca sync" (Copy only, never sync) option and status.
- **Backups**: four indicators, the three layers (local store, store → Drive, project folder
  → Drive), layer 3 configuration with Restic or Zip-per-day format, snapshots table,
  layer 2 policy and the keys and cache card.
- **LFS backends**: comparison table of the backends, migration-between-backends card with the
  four steps and the card with a backend's JSON contract.

**Why this priority**: completes the requested "whole visual".

**Independent Test**: open each screen and compare with the design.

**Acceptance Scenarios**:

1. **Given** Remotes, **When** I click another remote in the list, **Then** it becomes selected
   (teal border) and the detail shows its name.
2. **Given** Backups, **When** I pick "Zip por dia" (Zip per day), **Then** the Zip card becomes selected.

### Edge Cases

- Narrow window (minimum 1024 px): 3- and 4-column grids wrap to 2; tables scroll
  horizontally inside the card.
- Long path texts (`file:///X:/...`) break at any point without overflowing the card.
- Items that have no screen yet (Settings) show an empty screen with a title and the text "Em breve" (Coming soon),
  without faking functionality.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The app MUST have a fixed sidebar on the left with the "Ax / AxChemy / Asset
  Pipeline" brand, the 6 navigation items, Settings and the machine card (WORKSTATION, scheduler,
  `axp` CLI).
- **FR-002**: The app MUST implement the routes `/` (Overview), `/projetos/:id` (Project),
  `/novo` (New project), `/remotes`, `/backups`, `/backends` and `/configuracoes`.
- **FR-003**: All displayed data MUST come from mock modules typed in TypeScript, validated with
  Zod and served via TanStack Query, so that swapping them for real Tauri commands in the following
  specs is only a matter of swapping the fetch function.
- **FR-004**: Action buttons without logic in this spec (Run backup, Sync, Test
  connection etc.) MUST exist visually and show a "Disponível na spec NNN" (Available in spec NNN) notice when clicked,
  without running anything.
- **FR-005**: Each visible action MUST show, when the design shows it, the equivalent `axp`
  command (principle II).
- **FR-006**: The theme MUST follow the tokens: background `#0E1014`, sidebar `#12151B`, cards
  `#161A21` with border `#252B35`, text `#E6E9EF`, secondary `#A9B1BF`, accent `#4FD1B5`, warning
  `#F4C064`; Inter and JetBrains Mono fonts bundled locally (the app works offline).
- **FR-007**: Perforce MUST appear only as a disabled option with the V2 label (principle VI).
- **FR-008**: The Cargo workspace MUST build `axp-core`, `axp-cli` (`axp` binary with `--help`
  and `--version`) and the Tauri app.

### Key Entities

- **Project**: id, name, engine, code (repository), LFS backend, state, size.
- **LFS backend**: id, type, URL, locks, access from other machines, cost, projects using it.
- **Remote**: name, type, description, token state, limits.
- **Backup layer / Snapshot**: layer, source, destination, schedule, retention; snapshot with id,
  date, content, new data and type.
- **Activity**: time, result, action, detail, `axp` command.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: The 6 design screens are navigable from the sidebar, with no console errors.
- **SC-002**: Compared side by side with the design, colors, typography and content match on all
  screens.
- **SC-003**: `cargo build --workspace`, `pnpm build` and `pnpm typecheck` finish without errors.
- **SC-004**: `pnpm tauri dev` opens the app window on Windows 11.

## Assumptions

- No real logic: no git/rclone/restic process is called in this spec.
- Settings stays as a "Coming soon" screen; its content will be specified later.
- The project screen tabs switch visual state; the specific content of each tab is left
  to the project/LFS/backup specs.
- Only wizard step 3 has the full design content; the other steps show simple sample
  content consistent with the step title.
