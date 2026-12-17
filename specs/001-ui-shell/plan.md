# Implementation Plan: App visual shell (UI shell)

**Branch**: `001-ui-shell` | **Date**: 2026-12-15 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `/specs/001-ui-shell/spec.md`

## Summary

Set up the workspace (Cargo + Tauri 2 app with React) and implement the 6 design screens with
sample data. The frontend data layer is born in its final shape
(Zod schemas + TanStack Query hooks), but the fetch function returns a TypeScript mock.
In the next specs each hook starts calling a Tauri command that uses `axp-core`.

## Technical Context

**Language/Version**: Rust 1.93 (edition 2024), TypeScript, Node 26 / pnpm 10

**Primary Dependencies**:
- Rust: `tauri` 2.x, `tauri-build` 2.x, `clap` 4 (derive), `serde`
- Frontend: React 19, Vite, Tailwind CSS 4 (`@tailwindcss/vite`), shadcn/ui (components
  copied into `src/components/ui`), TanStack Query 5, Zod 4, React Router, lucide-react,
  `@fontsource-variable/inter`, `@fontsource-variable/jetbrains-mono`

**Storage**: none in this spec (in-memory mock)

**Testing**: `cargo test` (CLI smoke test), `pnpm typecheck`; UI tests wait until there is
logic

**Target Platform**: Windows 11 (WebView2)

**Project Type**: desktop app + CLI on top of a shared core

**Performance Goals**: instant navigation between screens (no I/O)

**Constraints**: offline (local fonts), UTF-8 without BOM, LF

**Scale/Scope**: 6 screens + 1 placeholder, ~20 components

## Constitution Check

| Principle | How this spec complies |
| --- | --- |
| I. Rust core | `axp-core` created as a lib; app and CLI depend on it from the start |
| II. UI ↔ CLI parity | Screens show the equivalent `axp` command; the CLI already exists with `--help` |
| III. External processes | No external calls in this spec |
| IV. Copy, never sync | The option appears checked and documented on the Remotes screen |
| V. Manifest after confirmation | Not applicable (no state is written) |
| VI. No empty backends | Perforce only as a disabled "V2" option; no V2 enum/trait in Rust |
| VII. Isolated tests | The CLI test only checks `--version`/`--help`, without touching the system |
| VIII. Spec before code | This folder; CHANGELOG and DECISIONS updated |

Result: **passes**, no exceptions.

## Project Structure

### Documentation (this feature)

```text
specs/001-ui-shell/
├── spec.md
├── plan.md
└── tasks.md
```

### Source Code (repository root)

```text
Cargo.toml                    # workspace: crates/*, apps/desktop/src-tauri
crates/
├── axp-core/src/lib.rs       # version and base types (no logic yet)
└── axp-cli/src/main.rs       # `axp` binary (clap)
apps/desktop/
├── package.json              # pnpm
├── vite.config.ts
├── components.json           # shadcn/ui
├── index.html
├── src/
│   ├── main.tsx              # QueryClient + Router
│   ├── index.css             # Tailwind + theme tokens
│   ├── app/routes.tsx
│   ├── components/
│   │   ├── layout/           # AppShell, Sidebar, PageHeader
│   │   ├── ui/               # shadcn (button, card, badge, input, table, tabs, radio-group…)
│   │   └── common/           # Pill, StatCard, CodeBlock, CliHint, NotYet
│   ├── data/
│   │   ├── schemas.ts        # Zod
│   │   ├── mock.ts           # sample data from the design
│   │   └── queries.ts        # TanStack Query hooks
│   └── pages/                # Overview, Project, NewProject, Remotes, Backups, Backends, Settings
└── src-tauri/
    ├── Cargo.toml
    ├── tauri.conf.json
    └── src/{main.rs,lib.rs}
scripts/unreal/               # (empty in this spec)
docs/
├── CHANGELOG.md
└── DECISIONS.md
```

**Structure Decision**: single Cargo workspace at the root with the three crates; frontend inside
`apps/desktop` (Tauri standard: `src/` + `src-tauri/`). `target/` lives at the root and is
shared.

## Complexity Tracking

No constitution violations to justify.
