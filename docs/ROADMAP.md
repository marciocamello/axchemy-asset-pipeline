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

- **Any Git + LFS repository** (B-011): done in spec 011 (D-049). Per-kind `.gitattributes`
  rules remain B-003.
- **CI on GitHub Actions** (Windows): done in spec 011 (`.github/workflows/ci.yml`, D-051).
- **Release build and installer**: done in spec 011 (`.github/workflows/release.yml`, D-051):
  push the tag `v0.1.0`, then review and publish the draft release.
- **Code signing** of the installer and of `axp.exe` (without it SmartScreen warns); evaluate
  an OV/EV certificate or Azure Trusted Signing. Until then, document the warning.
- **Automatic updates** (Tauri updater plugin) with its own signing key, kept outside the
  repository.
- **Screenshots and a short GIF** in the README (project, LFS migration, backups), made with
  example data.
- **Core and CLI messages in English** (B-010): done in spec 011 (D-050).
- **First run**: check for git/git-lfs/rclone/restic with guided installation (already partly
  exists in Settings → Tools).
- **GitHub templates**: labels (`bug`, `enhancement`, `good first issue`), Discussions,
  repository description and topics.

## After v0.1.0

- macOS and Linux: password vault and scheduler per system (today Windows only).
- UI review items in `docs/BACKLOG.md` (B-009) and real storage rules (B-003).
- Perforce (V2) and Lore (V3), only when actually implemented.
