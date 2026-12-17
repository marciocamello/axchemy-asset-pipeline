# UX Audit — 2026-12-16

Review of every screen and form of the app (`apps/desktop/src`). Priority: P1 gets in the way of
setting up or using; P2 polish. Path examples are generic (D-035).

## Cross-cutting (P1)

- **Incomplete standard field**: the `Field` (components/common) has no `placeholder`, `error`,
  `type`, `required`, `disabled` nor room for a button beside it; the error shows in the same color as the hint.
  There are three clones (`Input` in RemoteForm, `Text` in RepoPanel, loose `fieldClass`/`inputClass`/
  `selectClass`) and ~20 raw `<input>`/`<select>`, some without focus styling.
- **No placeholders**: almost no field has one; the examples are only in the hint.
- **Validation**: the error appears before the user types (wizard id); the "Cadastrar" ("Register") button
  is disabled without saying what is missing (backends, repository, job, schedule).
- **No "how to set up" help** on any screen; unexplained jargon: `lfs.url`, Batch
  API, bare, CMR, snapshot, prune/cleanup, subset, layers 1/2/3, `schedule exec`.
- **Prerequisites**: git and git-lfs are never checked; rclone and restic only say "install"
  with no command. There is no first-use checklist.
- **Inconsistent confirmations**: removing a backend and removing a job do not confirm; others
  use a double click; prune uses typed text. "Migrar" ("Migrate", a long operation) does not confirm.
- **Terms and labels**: "repositório" ("repository") means Git, bare LFS and Restic; "(opcional)" ("(optional)") marked in
  three ways; empty selects show "—"; error toasts with four different wordings.

## Per screen

### New project (P1)
- Code remote tied to GitHub (`dono/nome`) — fixed in this spec: Git URL from any
  server, detected from the folder (`origin`), with the server shown and migration of the old format.
- Texts "O código vai para o GitHub" ("The code goes to GitHub"), "Texto, sempre no GitHub" ("Text, always on GitHub") and a fixed "GitHub" card.
- Folder: no placeholder; you have to click "Ler pasta" ("Read folder") after typing.
- Id/Name/Branch: no placeholder or hint; the id does not warn that it is permanent.
- Steps 5–6 (rules, backup) have no action; "Cancelar" ("Cancel") goes back to the Overview without confirming.
- With no backend registered, the link goes to Backends and the wizard loses what was filled in.

### LFS Backends (P1)
- Examples only in the hint; terms "bare", "CMR", "Batch API", "lfs.url" unexplained.
- The top shows the URL template with `<unidade>` instead of the URL built from the fields.
- Credentials: says they live in Git, but not how to authenticate (first push, token).
- "Remover" ("Remove") without confirmation; the "Contrato de um backend" ("Backend contract", JSON) panel is technical content.
- Migrate without confirmation or progress.

### Remotes (P1)
- Google Client ID/secret with no explanation of where to get them; "modo Teste" ("Testing mode") unexplained.
- User, S3 keys, SSH key, transfers, bandwidth and cap without placeholder; bandwidth by
  time ("08:00,5M 23:00,off") raw.
- "rclone não encontrado" ("rclone not found") without install command or "Verificar de novo" ("Check again").

### Backups (P1)
- "Instale o restic" ("Install restic") without a command; "+ Repositório" ("+ Repository") enabled without a remote; "+ Trabalho" ("+ Job")
  disabled without explanation; empty store select without explanation.
- Restic password without confirmation and without the warning inside the form.
- Retention without a hint; "Permitir limpeza" ("Allow cleanup") saves without feedback.
- Remove job without confirmation; exclusions as CSV text; restore without visible labels.

### Schedules (P2)
- Source folder and subfolder without placeholder; empty target without saying what to create first.
- "Executar agora" ("Run now") without confirmation or progress; jargon `schedule exec <id>`.

### Settings and first launch (P1)
- No tools panel (git, git-lfs, rclone, restic) and no first-use checklist.
- Development text (`target\debug`) visible to the end user.

### Overview (P2)
- "Executar backup agora" ("Run backup now") only navigates to Backups; the empty state shows the CLI before the button.

### Project (P2)
- "em breve" ("coming soon") buttons taking up the main actions; "Commit ou tag" ("Commit or tag") field with `main~3` as a value
  instead of a placeholder; raw `lfs.url` label; a fixed drive letter in the help text.

## What this spec implements

1. Git remote on any server (core, CLI, app, docs).
2. `Field`/`SelectField` with placeholder, actionable error (only after touching), hint and button;
   placeholders and hints in every form; empty selects say what to do.
3. Collapsible "Como configurar" ("How to set up") panel in New project, Backends, Remotes, Backups and
   Schedules; short glossary of the technical terms.
4. Tools panel (git, git-lfs, rclone, restic) in Settings and first-use
   checklist in the Overview.
5. Standardized confirmation for remove and migrate; uniform labels and messages.
