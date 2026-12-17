/** Dicionário inglês: junta os arquivos por área (chave = texto em português). */
import { backups } from "./backups.ts";
import { common } from "./common.ts";
import { lfs } from "./lfs.ts";
import { newProject } from "./newProject.ts";
import { portable } from "./portable.ts";
import { remotes } from "./remotes.ts";

export const en: Record<string, string> = {
  ...common,
  ...lfs,
  ...newProject,
  ...backups,
  ...remotes,
  ...portable,
};
