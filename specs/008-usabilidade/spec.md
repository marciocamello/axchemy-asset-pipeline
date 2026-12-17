# Feature Specification: Usability and Git remote on any server

**Feature Branch**: `008-usabilidade` (work done directly on `main`, as in the previous ones)

**Created**: 2026-12-16

**Status**: Completed (2026-12-16)

**Input**: Request from the owner on 2026-12-16: the code repository cannot be tied to
GitHub ("it was supposed to be git, the whole URL"); user help and placeholders in the
forms are missing; analyze the usability of every screen. Audit in [ux-audit.md](ux-audit.md).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Git remote on any server (Priority: P1)

In New project, the owner enters the Git remote URL (GitHub, GitLab, Forgejo/Gitea, Azure
DevOps, Bitbucket, self-hosted server or folder). If the folder is already a Git repository, the
`origin` URL and the current branch appear pre-filled, with the detected server.

**Independent Test**: `axp project create --remote git@gitlab.com:time/jogo.git` saves the URL;
`--repo dono/nome` is still accepted and becomes `https://github.com/dono/nome.git`; a URL with a password is
rejected; config v6 with `repo` is read as v7 with `remote`.

### User Story 2 - Forms that explain themselves (Priority: P1)

Every field has a placeholder with an example and a short hint; errors appear after the field has been
touched, in red, saying what to fix; disabled buttons say what is missing; empty selects
say what to register first.

### User Story 3 - Help and first use (Priority: P1)

Each configuration screen has a collapsible "Como configurar" ("How to set up") panel and technical terms with
a short explanation. Settings show the tools (git, git-lfs, rclone, restic) with
version or install command; the Overview shows a first-use checklist.

### User Story 4 - Safe and consistent actions (Priority: P2)

Remove and migrate ask for confirmation the same way on every screen; labels and messages
follow one pattern.

## Requirements

- **FR-001**: `CodeRepo.remote` (Git URL) in `config.json` v7; old `repo: dono/nome`
  migrated (D-036). `validate_remote` accepts what `git clone` accepts and rejects credentials in the
  URL.
- **FR-002**: `FolderInspection` with `git_repo`, `git_remote` and `git_branch` (read-only).
- **FR-003**: CLI `--remote` (alias `--repo`); `axp tools` lists the tools.
- **FR-004**: `Field`/`SelectField` with placeholder, error and hint (D-037).
- **FR-005**: "Como configurar" ("How to set up") panels, glossary, tools and checklist.
- **FR-006**: standardized confirmation (`ConfirmButton`) for remove and migrate.
