# Plan — Spec 010

- Selects: `controlClass` without the native arrow (`appearance-none`) and a custom icon 12 px from the
  border, with `pr-9`; applies to `SelectField` and to the loose selects.
- Theme (D-043): the design colors become variables (`--ax-*`) with a dark block and a light one;
  `@theme inline` points to them. `AppSettings.theme` (dark|light|system) in the core and
  `localStorage` as a copy for the first paint (`index.html` applies it before React).
- Language (D-044): `src/i18n` with `t("texto em português")`; Portuguese is the key and the
  English dictionary lives in `src/i18n/en/*.ts`, per area. Without a translation, it shows the Portuguese.
  `AppSettings.language` and `localStorage` as with the theme. Dates and numbers with the active locale.
- Export/import (D-045): `axp-core/src/portable.rs` with `export`, `inspect` (preview) and
  `import`. Zip with `manifest.json`, `config.json`, `history.db` (via `VACUUM INTO`) and, if
  requested, an encrypted `secrets.bin` (ChaCha20-Poly1305 + PBKDF2; zip AES requires a pre-release version of the `aes` crate). History import with `ATTACH` and
  `INSERT … WHERE NOT EXISTS`. CLI `axp config export|import`; Tauri `config_export`,
  `config_inspect`, `config_import`; app in Settings.
- Tests only in temporary folders with the data folder isolated.
