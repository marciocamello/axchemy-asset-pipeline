/**
 * Em que spec cada área ganha lógica real. Usado nos avisos das ações que, na spec 001,
 * ainda são só visuais. Mantenha em sincronia com a ordem combinada no docs/CHANGELOG.md.
 */
export const SPEC = {
  projects: "002",
  lfs: "003",
  remotes: "004",
  backups: "005",
  scheduler: "006",
  /** Ainda sem número: regras de armazenamento, integridade, sincronizar, restaurar. */
  later: "futura",
} as const;
