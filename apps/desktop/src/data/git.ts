/**
 * Remoto Git de qualquer servidor (spec 008, D-036). Mesmas regras de
 * `project::validate_remote`, `remote_host` e `migrate_legacy_remote` do axp-core.
 */
import { t } from "@/i18n";

const SCHEMES = ["https://", "http://", "ssh://", "git://", "file://"];

/** `dono/nome` sozinho (formato antigo, só GitHub). */
const LEGACY = /^[A-Za-z0-9._-]{1,100}\/[A-Za-z0-9._-]{1,100}$/;

/** Exemplo do campo; quem desenha mostra `t(REMOTE_PLACEHOLDER)` (chave em i18n/en/lfs.ts). */
export const REMOTE_PLACEHOLDER = "https://servidor.com/time/jogo.git  ou  git@servidor.com:time/jogo.git";

/** Mensagem de erro acionável, ou null se a URL é aceita (vazia também é aceita). */
export function remoteError(raw: string): string | null {
  const u = raw.trim();
  if (!u || LEGACY.test(u)) return null;
  if (/\s/.test(u)) return t("A URL não pode ter espaços.");
  const lower = u.toLowerCase();
  const scheme = SCHEMES.find((s) => lower.startsWith(s));
  if (scheme) {
    const rest = u.slice(scheme.length);
    if (!rest || (rest.startsWith("/") && scheme !== "file://"))
      return t("Falta o servidor depois de ://.");
    const authority = rest.split("/")[0];
    const at = authority.lastIndexOf("@");
    if (at > 0 && authority.slice(0, at).includes(":"))
      return t("Não coloque senha ou token na URL: o Git pede na primeira vez e guarda no gerenciador de credenciais.");
    return null;
  }
  if (lower.includes("://")) return t("Use https://, ssh://, git:// ou file://.");
  if (/^[A-Za-z]:[\\/]/.test(u) || u.startsWith("\\\\") || u.startsWith("/")) return null;
  const colon = u.indexOf(":");
  if (colon > 0) {
    const host = u.slice(0, colon).split("@").pop() ?? "";
    if (host.length > 1 && !/[\\/]/.test(host) && u.slice(colon + 1)) return null;
  }
  return t("Use a URL de clone do repositório, por exemplo https://servidor.com/time/jogo.git ou git@servidor.com:time/jogo.git.");
}

/** O formato antigo `dono/nome` vira a URL do GitHub, como no núcleo. */
export function normalizeRemote(raw: string): string {
  const u = raw.trim();
  return LEGACY.test(u) ? `https://github.com/${u.replace(/\.git$/, "")}.git` : u;
}

/** Servidor da URL ("github.com", "pasta local"). */
export function remoteHost(raw: string): string {
  const u = raw.trim();
  const lower = u.toLowerCase();
  if (lower.startsWith("file://") || /^[A-Za-z]:[\\/]/.test(u) || u.startsWith("\\\\"))
    return t("pasta local");
  const scheme = SCHEMES.find((s) => lower.startsWith(s));
  if (scheme) {
    const authority = u.slice(scheme.length).split("/")[0];
    return (authority.split("@").pop() ?? "").split(":")[0].toLowerCase();
  }
  const colon = u.indexOf(":");
  return colon > 0 ? (u.slice(0, colon).split("@").pop() ?? "").toLowerCase() : u;
}

/** Nome amigável do serviço, quando conhecido; senão o próprio servidor. */
export function providerLabel(raw: string): string {
  const h = remoteHost(normalizeRemote(raw));
  if (h === "github.com") return "GitHub";
  if (h === "gitlab.com" || h.startsWith("gitlab.")) return "GitLab";
  if (h === "dev.azure.com" || h.endsWith("visualstudio.com")) return "Azure DevOps";
  if (h === "bitbucket.org") return "Bitbucket";
  if (h === "codeberg.org") return "Codeberg (Forgejo)";
  return h || "Git";
}

/** Forma curta para tabelas: `git.exemplo.com/time/jogo` (sem esquema, usuário e `.git`). */
export function shortRemote(raw: string): string {
  return raw
    .trim()
    .replace(/^[a-z+]+:\/\//i, "")
    .replace(/^[^@/]+@/, "")
    .replace(/^([^:/]+):(?!\d)/, "$1/")
    .replace(/\.git$/, "");
}
