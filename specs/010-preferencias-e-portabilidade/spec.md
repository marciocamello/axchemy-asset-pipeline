# Spec 010 — Preferences, language, theme and taking the configuration along

Request from the owner (2026-12-16): select arrows pressed against the right edge, language, light and
dark theme, database backup and export/import of the configuration and the configured projects, and
review what else is missing in the interface.

## Stories

1. **Selects**: the arrow of every `select` gets the same spacing from the border that the text has on the
   left side, the same on every screen.
2. **Theme**: Settings → Appearance with "Escuro" ("Dark"), "Claro" ("Light") and "Seguir o sistema" ("Follow the system"). Takes effect
   immediately, on every screen and dialog, and persists when reopening the app (without flashing the wrong theme
   at startup). `axp settings set --theme dark|light|system`.
3. **Language**: Settings → Appearance with "Português (Brasil)" and "English". The whole
   interface switches immediately; date and number formats follow the language.
   `axp settings set --language pt-BR|en`. Messages coming from the core (errors, CLI
   output) remain in Portuguese in this spec (B-010).
4. **Export the configuration**: an `.axpbackup` file with projects, LFS backends, remotes
   (app settings), Restic repositories, jobs, schedules and preferences, plus the
   history (`axchemy.db` database: activities, uploads and runs). Passwords (Restic
   repositories) and the remotes' `rclone.conf` are only included if the user checks them, with a warning, and are
   encrypted with a password they choose (ChaCha20-Poly1305). `axp config export <arquivo>
   [--no-history] [--with-secrets --password-file <arquivo>]`.
5. **Import**: choose the file, see beforehand what comes in (new, same, different) per
   section, and only then apply. By default it only adds what does not exist; what has the same id
   and different content is only replaced if the user checks "Substituir os diferentes" ("Replace the different ones"). Before
   applying, the app automatically exports the current state to `<pasta de dados>\config-backups` (`<data folder>\config-backups`).
   Imported schedules arrive disabled (enabling creates the task in Windows). Projects whose
   folder does not exist on this PC come in with a warning. Machine settings (where to keep passwords,
   scheduler, `axp.exe`) are never imported. History: only adds missing rows.
   `axp config import <arquivo> [--apply] [--overwrite] [--no-history] [--password-file]`.
6. **UI review**: whatever else is missing becomes items in `docs/BACKLOG.md`.

## Out of scope

- Translating core and CLI messages (B-010).
- Syncing the configuration between PCs automatically.
