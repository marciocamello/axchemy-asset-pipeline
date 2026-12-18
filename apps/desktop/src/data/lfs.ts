/**
 * Apoio às telas de LFS (spec 003): catálogo dos tipos de backend, rótulos e exemplos para a
 * revisão visual no navegador.
 */
import type {
  BackendView,
  CoreBackendKind,
  LfsStatus,
  MigrationPlan,
  NewBackend,
  Source,
  Status,
  TestStatus,
} from "./schemas";
import { locale, t } from "@/i18n";

/** Rótulo com texto traduzido na hora de ler (nunca no carregamento do módulo). */
function pill(label: string, tone: Status["tone"]): Status {
  return {
    get label() {
      return t(label);
    },
    tone,
  };
}

/**
 * Características de cada tipo (as linhas da tabela do design). Os textos são getters: `t()`
 * roda quando a tela lê o campo, então a troca de idioma vale na hora.
 */
export const KIND_INFO: Record<
  CoreBackendKind,
  {
    label: string;
    subtitle: string;
    urlHint: string;
    locks: Status | null;
    locksText?: string;
    otherMachines: Status;
    cost: string;
  }
> = {
  local: {
    get label() {
      return t("Store local em pasta");
    },
    get subtitle() {
      return t("Nativo do git-lfs");
    },
    get urlHint() {
      return t("file:///<unidade>/<pasta do store>/{repo}.git");
    },
    locks: pill("Não", "mut"),
    otherMachines: pill("Não", "mut"),
    get cost() {
      return t("Zero");
    },
  },
  forgejo: {
    label: "Forgejo / Gitea",
    get subtitle() {
      return t("Self-hosted");
    },
    get urlHint() {
      return t("https://<servidor>/<dono>/{repo}.git/info/lfs");
    },
    locks: pill("Sim", "ok"),
    otherMachines: pill("Sim", "ok"),
    get cost() {
      return t("Servidor seu");
    },
  },
  github: {
    label: "GitHub LFS",
    get subtitle() {
      return t("Hospedado");
    },
    get urlHint() {
      return t("https://github.com/<dono>/{repo}.git/info/lfs");
    },
    locks: pill("Sim", "ok"),
    otherMachines: pill("Sim", "ok"),
    get cost() {
      return t("Por GB acima da cota");
    },
  },
  azure: {
    label: "Azure DevOps",
    get subtitle() {
      return t("Hospedado");
    },
    get urlHint() {
      return t("https://dev.azure.com/<org>/<projeto>/_git/{repo}.git/info/lfs");
    },
    locks: pill("Sim", "ok"),
    otherMachines: pill("Sim", "ok"),
    get cost() {
      return t("Grátis");
    },
  },
  http: {
    get label() {
      return t("LFS genérico (HTTP)");
    },
    get subtitle() {
      return t("GitLab, rudolfs, etc.");
    },
    get urlHint() {
      return t("qualquer servidor Git LFS (Batch API)");
    },
    locks: null,
    get locksText() {
      return t("Depende");
    },
    otherMachines: pill("Sim", "ok"),
    get cost() {
      return t("Depende");
    },
  },
};

export const KINDS = Object.keys(KIND_INFO) as CoreBackendKind[];

export const TEST_PILL: Record<TestStatus, Status> = {
  ok: { label: "OK", tone: "ok" },
  auth: pill("Credencial", "warn"),
  unreachable: pill("Fora do ar", "bad"),
  not_bare: pill("Não é bare", "bad"),
  missing: pill("Não existe", "bad"),
  error: pill("Erro", "bad"),
};

/** Marcador do repositório do projeto na URL de um backend compartilhado (D-040). */
export const REPO = "{repo}";

/** Nome de repositório sugerido a partir do nome do projeto (igual ao núcleo). */
export function suggestRepo(name: string): string {
  const s = name.replace(/[^A-Za-z0-9._-]/g, "").replace(/^\.+/, "");
  return s || "project";
}

export const REPO_RE = /^(?!\.)[A-Za-z0-9._-]{1,100}$/;

/** `lfs.url` do projeto no backend: troca `{repo}` pelo nome (backend antigo: a própria URL). */
export function urlFor(b: { url: string }, repo: string): string {
  return b.url.includes(REPO) ? b.url.replace(REPO, repo.replace(/\.git$/, "")) : b.url;
}

/** Projeto que já usa esse repositório no backend (comparação sem maiúsculas). */
export function repoOwner(b: BackendView, repo: string, except?: string): string | undefined {
  const want = urlFor(b, repo).toLowerCase();
  return b.repos.find((r) => r.project !== except && r.url?.toLowerCase() === want)?.project;
}

/** Texto curto do lugar do backend: a pasta ou o servidor, sem o marcador. */
export function backendPlace(b: { url: string }): string {
  return b.url.replace(`/${REPO}.git/info/lfs`, "/…").replace(`/${REPO}.git`, "").replace(REPO, "…");
}

/** Rótulos dos passos da migração, em português: a tela mostra `t(STEP_LABEL[passo])`. */
export const STEP_LABEL: Record<string, string> = {
  origem: "Origem",
  fetch: "Baixar da origem",
  conferir_local: "Conferir SHA-256 na pasta",
  push: "Enviar para o destino",
  conferir_destino: "Baixar do destino e conferir SHA-256",
  conferir_store: "Conferir SHA-256 no store de destino",
  lfsconfig: "Gravar o .lfsconfig",
};

/** 1536 → "1,5 KB". */
export function humanBytes(n: number): string {
  const units = ["B", "KB", "MB", "GB", "TB"];
  let v = n;
  let i = 0;
  while (v >= 1024 && i < units.length - 1) {
    v /= 1024;
    i++;
  }
  return i === 0
    ? `${n} B`
    : `${v.toLocaleString(locale(), { minimumFractionDigits: 1, maximumFractionDigits: 1 })} ${units[i]}`;
}

export function sourceLabel(s: Source): string {
  if (s.kind === "url") return s.value;
  if (s.kind === "origin") return t("endpoint padrão do remote origin");
  return t("só os objetos que estão no disco");
}

export function planSummary(p: MigrationPlan): string {
  if (p.action === "nothing") return t("Nada a fazer: o projeto já usa este backend.");
  if (p.action === "write_config")
    return p.git_repo
      ? t("Sem objetos LFS para mover: só grava o .lfsconfig.")
      : t("A pasta não é um repositório Git: só grava o .lfsconfig.");
  return t("Migrar {n} objetos ({size}) e conferir antes de gravar o .lfsconfig.", {
    n: p.objects.toLocaleString(locale()),
    size: humanBytes(p.bytes),
  });
}

/** Versão local do `backend::add_command`, usada só fora do app. */
export function exampleAddCommand(b: NewBackend): string {
  const q = (s: string) => (/\s/.test(s) ? `"${s}"` : s);
  let cmd = `axp lfs backend add ${b.id || "<id>"} --kind ${b.kind}`;
  if (b.name) cmd += ` --name ${q(b.name)}`;
  if (b.path) cmd += ` --path ${q(b.path)}`;
  if (b.server) cmd += ` --server ${q(b.server)}`;
  if (b.repo) cmd += ` --repo ${q(b.repo)}`;
  if (b.url) cmd += ` --url ${q(b.url)}`;
  if (b.init) cmd += " --init";
  return cmd;
}

/* ------------------------- exemplos (navegador) ------------------------- */

export const exampleBackends: BackendView[] = [
  {
    id: "casa",
    name: "Store local",
    kind: "local",
    url: "file:///X:/LFSStore/{repo}.git",
    created_at: "2026-12-15T18:00:00Z",
    projects: ["meujogo"],
    shared: true,
    repos: [{ project: "meujogo", repo: "MeuJogo", url: "file:///X:/LFSStore/MeuJogo.git" }],
  },
  {
    id: "gh-outrojogo",
    name: "GitHub LFS",
    kind: "github",
    url: "https://github.com/dono/{repo}.git/info/lfs",
    created_at: "2026-12-15T18:00:00Z",
    projects: [],
    shared: true,
    repos: [],
  },
];

export const exampleStatus: LfsStatus = {
  lfsconfig: {
    exists: true,
    url: "file:///X:/LFSStore/MeuJogo.git",
    bom: false,
    text: "[lfs]\n\turl = file:///X:/LFSStore/MeuJogo.git\n\tlocksverify = false\n",
  },
  backend: "casa",
  git_repo: true,
  objects: 1243,
  bytes: 5_787_000_000,
};
