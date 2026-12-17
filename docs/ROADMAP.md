# Roadmap to the public v0.1.0

What is left to open the repository and publish the first version. Suggested order; items
marked **(owner)** depend on a decision or action by the owner.

## Before making the repository public

1. **Git history** **(owner)**: the old commits have paths and project names from the author's
   PC and the personal e-mail as the commit author (no passwords or keys; see D-046). Choose
   between publishing a new repository with a single clean commit of `main` or rewriting the
   history with `git filter-repo`. In both cases, use the GitHub `noreply` e-mail as the author.
2. **License**: MIT OR Apache-2.0, holder "Marcio Vale and contributors" (D-047). Done.
3. **Conduct and security contact** **(owner)**: currently through GitHub (private
   vulnerability reporting); turn on "Private vulnerability reporting" in the repository
   settings.

## v0.1.0

- **Any Git + LFS repository** (B-011): today a project needs a `.uproject`. Accept any folder
  with Git, with Unreal as an optional "kind" (engine, maps, `.gitattributes` rules). This is
  what makes the tool useful for the community at large.
- **CI on GitHub Actions** (Windows): `cargo fmt --check`, `cargo clippy -D warnings`,
  `cargo test --workspace` (with git-lfs; rclone and restic installed through winget, or the
  tests that depend on them marked), typecheck, `npm run i18n:check` and the frontend build.
- **Release build and installer**: `tauri build` producing MSI/NSIS with `axp.exe` bundled,
  a single version across the workspace, `package.json` and `tauri.conf.json`; publish to
  GitHub Releases by tag (`v0.1.0`) with checksums.
- **Code signing** of the installer and of `axp.exe` (without it SmartScreen warns); evaluate
  an OV/EV certificate or Azure Trusted Signing. Until then, document the warning.
- **Automatic updates** (Tauri updater plugin) with its own signing key, kept outside the
  repository.
- **Screenshots and a short GIF** in the README (project, LFS migration, backups), made with
  example data.
- **Core and CLI messages in English** (B-010). The CLI reference in English is done
  (`docs/cli-reference.md`).
- **First run**: check for git/git-lfs/rclone/restic with guided installation (already partly
  exists in Settings → Tools).
- **GitHub templates**: labels (`bug`, `enhancement`, `good first issue`), Discussions,
  repository description and topics.

## After v0.1.0

- macOS and Linux: password vault and scheduler per system (today Windows only).
- UI review items in `docs/BACKLOG.md` (B-009) and real storage rules (B-003).
- Perforce (V2) and Lore (V3), only when actually implemented.
