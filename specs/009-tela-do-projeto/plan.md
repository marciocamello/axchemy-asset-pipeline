# Plan — Spec 009

- `axp-core/src/project_ops.rs`: pure functions over Git/LFS (`check_integrity`,
  `code_status`, `sync_plan`, `sync`, `commits`, `validate_restore_dest`, `restore_version`,
  `agents_instructions`). They reuse `lfs::objects_in`, `verify_objects`, `test_local`.
- `axp-core/src/service_project.rs`: `Workspace` methods that find the project, the
  `.lfsconfig` and log to the activity (`project check`, `project sync`, `project restore`).
- CLI `crates/axp-cli/src/project_cmd.rs`; `AXP_NO_OPEN` makes `project open` only print the
  path (tests).
- Tauri: `project_open`, `project_check`, `project_sync_plan`, `project_sync`,
  `project_history`, `project_restore`, `project_agents`.
- App: `components/project/ProjectActions.tsx` (Check and Sync panels, Backup
  and History tabs, restore, AGENTS.md) and `pages/Project.tsx`; examples in `data/project.ts`.
- Tests only in `target/test-tmp` with isolated Git (temporary `file://` store).
