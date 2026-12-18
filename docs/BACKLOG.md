# Backlog

Requests from the owner not yet implemented. Each item becomes a task in an upcoming spec.

## B-001 — "New project" wizard: save and return to where you left off (2026-12-16)

- **Problem**: in the "LFS Backend" step, with no backend registered, the user goes to LFS
  Backends, adds the backend and does not return to the project being created; the wizard loses
  its place and what was filled in (reported by the owner when registering the first project).
- **Request**: in the wizard, a button to save the draft and return exactly where you left off.
- **Target**: next spec. Partly done in the 2026-12-16 fixes: "+ New backend" opens the
  form inside the LFS Backend step and returns with it selected. Still missing: the saved draft
  and "Save and exit".
- **Solution idea**:
  - wizard draft (folder, id, name, Git remote, branch, chosen backend, current step) saved
    automatically in the data folder, and a "Save and exit" button;
  - resumable from the Overview and from Projects ("Continue setting up <name>"); when opening
    New project with a draft: "Continue where you left off" or "Start over";
  - "Add backend" from inside the wizard opens the form in a dialog in the step itself, or
    goes to Backends and returns on its own to the step it was on; in both cases the newly
    created backend comes already selected;
  - the same pattern for any shortcut that leaves the wizard (remotes, backups).

## B-002 — Project: tabs that show the Summary (2026-12-16) — done in spec 009

- **Problem**: on the project screen, the "Storage rules", "Backup" and "History and restore"
  tabs are highlighted, but show the same content as the Summary. Only the LFS tab has its own
  content (`pages/Project.tsx`: only `tab === "LFS"` changes what appears).
- **Request**: each tab with its own content. Backup: jobs, latest snapshots and schedules of
  the project, with a shortcut to create the job. History: project activity and version
  restore.

## B-003 — Real storage rules (2026-12-16)

- **Problem**: the rules still carry the "Example" badge: they neither read nor generate the
  project's `.gitattributes`/`.gitignore`. The "Rules" step of New project also does nothing.
- **Request**: a spec of its own. Read the real `.gitattributes` and `.gitignore`, show the
  differences from the Unreal 5 template, apply the template and edit rules (with a preview and
  without deleting anything), and make the wizard's "Rules" step work.

## B-004 — Project top buttons that still do nothing (2026-12-16) — done in spec 009

- **Problem**: "Open folder", "Verify integrity" and "Sync" are still placeholders: they only
  show the "left for an upcoming spec" notice.
- **Request**:
  - Open folder: opens the project folder in Explorer;
  - Verify integrity: `git lfs fsck` and verification of the objects in the backend, with a
    report;
  - Sync: define what it is (pull/push of the code and `git lfs push` to the backend), with a
    preview and confirmation.

## B-005 — Other placeholder actions on the project screen (2026-12-16) — done in spec 009 (except "+ Rule", which goes with B-003)

- They also only say "next spec": "+ Rule" (goes together with B-003), "Copy instructions for
  AGENTS.md" and "Clone and restore" (restore a version to a new folder).

## B-006 — Wrong main branch in the wizard (2026-12-16) — done

- It suggested the branch of the current checkout (e.g. a feature branch). Now it suggests the
  remote's default (D-041).

## B-007 — Another project's LFS backend offered in the wizard; no project list (2026-12-16) — done

- The backend became a shared place with one repository per project (D-040); "Projects" opens
  the list; migration from local objects for a blocked source LFS (D-041).

## B-008 — Progress, log and debugging in long processes (2026-12-16)

- **Problem**: the LFS migration (tens of GB) only shows "Migrating… may take minutes": no
  current step, no object/byte count, no estimated time and no log. There is no way to tell
  whether it is moving or stuck.
- **What to do**: in every long process (migrate LFS, verify integrity, sync, backup, restore,
  Restic check), show the current step, a bar with objects and bytes, speed and estimated time,
  and a live log panel (git/git-lfs/restic output) with a copy button; write the log to a file in
  the data folder and have a debug mode (detailed log, optional
  `GIT_TRACE`/`GIT_TRANSFER_TRACE`) turned on in the settings. Same pattern in the CLI
  (`--verbose`, `--log-file`).
- **Target**: next spec, at the owner's request.
- **Done** (2026-12-16, D-042): Activity panel, log file, debug mode, CLI
  `--verbose`/`--log-file`, confirmation and result dialogs, loading states.

## B-009 — UI review (spec 010, 2026-12-16)

Seen while going through every screen in both themes and languages. None of this blocks use.

- **Long Settings page**: Appearance, Export/import, data folder, passwords, scheduler,
  axp.exe, logs and tools on a single page. Add an index at the top (anchors) or tabs.
- **Sentences that lost their emphasis**: some Settings sentences were split for translation
  and lost their bold/mono font (e.g. "Atividade", `app_AAAA-MM-DD.log`). Move
  `richText()` from `RemoteForm.tsx` to `src/i18n` and use it there.
- **Browser example data** (mode without the app) remain in Portuguese in English mode
  ("Sincronizado", "Hoje 03:00"). Only affects the browser preview.
- **Accessibility**: check contrast in the light theme (pills and secondary text) and keyboard
  focus in dialogs and in the Activity panel (WCAG AA audit).
- **Narrow window**: below ~900 px the sidebar takes up too much space; collapse it into
  icons.
- **Export from time to time**: option to export the configuration automatically (e.g. every
  week to `config-backups` or to a remote), along with the schedules.

## B-010 — Core and CLI messages in English (2026-12-16) — done

- **Problem**: with the interface in English, errors and warnings that come from the core (and
  the CLI output) appear in Portuguese, sometimes inside an English sentence.
- **What to do**: error codes already exist (`ErrorInfo.code`); translate on screen by code with
  parameters, and give the CLI its own `--language`/setting.
- **Target**: next language spec, if the owner wants it.
- **Done** (2026-12-18, spec 011, D-050): core, CLI and operation titles in English; on-screen
  translation by error code was left out.

## B-011 — Any Git + LFS repository, not only Unreal (2026-12-17) — done

- **Problem**: the app is useful for any project with Git and LFS, but registering a project
  requires a `.uproject` (error `no_uproject`).
- **What to do**: generic project (folder with Git), with Unreal as an optional kind that adds
  engine, `.uproject` and its own rules; wizard, CLI (`--kind generic|unreal`) and
  `config.json` migration.
- **Target**: public v0.1.0 (`docs/ROADMAP.md`).
- **Done** (2026-12-18, spec 011, D-049).
