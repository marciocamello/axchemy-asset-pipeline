/**
 * Apoio à tela Backups (spec 005): rótulos, estados e exemplos para a revisão no navegador.
 * Nenhum formulário vem com caminho real preenchido.
 */
import type {
  BackupInfo,
  JobView,
  NewJob,
  RepoView,
  ResticSnapshot,
  Retention,
  Status,
} from "./schemas";
import { locale, t } from "@/i18n";

export const DEFAULT_EXCLUDES = [
  "DerivedDataCache",
  "Intermediate",
  "Binaries",
  "Saved",
  ".git/lfs",
];

export function retentionText(r: Retention): string {
  const parts = (
    [
      [r.keep_last, t("{n} último", { n: r.keep_last }), t("{n} últimos", { n: r.keep_last })],
      [r.keep_daily, t("{n} diário", { n: r.keep_daily }), t("{n} diários", { n: r.keep_daily })],
      [r.keep_weekly, t("{n} semanal", { n: r.keep_weekly }), t("{n} semanais", { n: r.keep_weekly })],
      [r.keep_monthly, t("{n} mensal", { n: r.keep_monthly }), t("{n} mensais", { n: r.keep_monthly })],
    ] as const
  )
    .filter(([n]) => n > 0)
    .map(([n, one, many]) => (n === 1 ? one : many));
  return parts.length ? parts.join(", ") : t("guardar tudo");
}

/** "restic 0.20.0 compiled with …" → "restic 0.20.0" */
export function resticShort(v?: string): string {
  return v ? v.split(" ").slice(0, 2).join(" ") : "Restic";
}

export function whenText(at?: string): string {
  if (!at) return "—";
  const d = new Date(at);
  return Number.isNaN(d.getTime()) ? at : d.toLocaleString(locale());
}

export function jobPill(j: JobView): Status {
  if (!j.last_run) return { label: t("Nunca rodou"), tone: "mut" };
  return j.last_run.ok ? { label: "OK", tone: "ok" } : { label: t("Falhou"), tone: "bad" };
}

/** Estado de uma camada a partir dos trabalhos dela. */
export function layerPill(jobs: JobView[]): Status {
  if (!jobs.length) return { label: t("Não configurada"), tone: "mut" };
  if (jobs.some((j) => j.last_run && !j.last_run.ok)) return { label: t("Com falha"), tone: "bad" };
  if (jobs.every((j) => j.last_run?.ok)) return { label: t("Protegida"), tone: "ok" };
  return { label: t("Aguardando 1º backup"), tone: "warn" };
}

export function snapshotKind(s: ResticSnapshot): Status {
  if (s.tags.includes("camada:2")) return { label: t("Camada 2"), tone: "inf" };
  if (s.tags.includes("camada:3")) return { label: t("Camada 3"), tone: "ok" };
  return { label: t("Outro"), tone: "mut" };
}

export function snapshotContent(s: ResticSnapshot): string {
  const tag = (p: string) => s.tags.find((t) => t.startsWith(p))?.slice(p.length);
  const proj = tag("projeto:");
  const backend = tag("backend:");
  if (proj) return t("Projeto {id}", { id: proj });
  if (backend) return t("Store LFS {id}", { id: backend });
  return s.paths.join(", ");
}

/** Versão local do `add_job_command` do core, usada só fora do app. */
export function exampleJobCommand(n: NewJob): string {
  let cmd =
    n.source.kind === "store"
      ? `axp backup job add --store ${n.source.backend || "<backend>"}`
      : `axp backup job add --project ${n.source.project || "<projeto>"}`;
  if (n.id) cmd += ` --id ${n.id}`;
  if (n.format === "restic") cmd += ` --repo ${n.repo || "<repo>"}`;
  else {
    cmd += ` --zip-remote ${n.zip_remote || "<remote>"}`;
    if (n.zip_path) cmd += ` --zip-path ${n.zip_path}`;
  }
  for (const e of n.excludes ?? []) cmd += ` --exclude ${e}`;
  return cmd;
}

/* ----------------------------- Visão geral ----------------------------- */

export function lastBackupStat(jobs: JobView[]) {
  const runs = jobs.flatMap((j) => (j.last_run ? [{ job: j, run: j.last_run }] : []));
  runs.sort((a, b) => b.run.at.localeCompare(a.run.at));
  const last = runs[0];
  if (!last) {
    return {
      label: t("Último backup"),
      value: t("Nunca"),
      hint: jobs.length ? t("nenhum trabalho rodou ainda") : t("configure em Backups"),
      className: "text-[22px]",
    };
  }
  return {
    label: t("Último backup"),
    value: whenText(last.run.at),
    hint: `${last.job.id} → ${last.job.dest_label} · ${last.run.ok ? "OK" : t("falhou")}`,
    className: `text-[22px] ${last.run.ok ? "" : "text-pill-bad"}`,
  };
}

export function backupAlerts(jobs: JobView[]) {
  return jobs
    .filter((j) => j.last_run && !j.last_run.ok)
    .map((j) => ({
      id: `backup-${j.id}`,
      title: t("O último backup de {source} falhou.", { source: j.source_label }),
      detail: j.last_run?.message ?? "",
      action: { label: t("Abrir backups"), to: "/backups" },
    }));
}

export function repoDestinations(repos: RepoView[]) {
  return repos.map((r) => ({
    name: r.location,
    detail: `${retentionText(r.retention)} · ${
      r.last_check
        ? t("verificação {when}", { when: whenText(r.last_check.at) })
        : t("verificação nunca rodou")
    }`,
    status: (r.last_check
      ? r.last_check.ok
        ? { label: t("Verificado"), tone: "ok" }
        : { label: t("Com erro"), tone: "bad" }
      : { label: t("Sem verificação"), tone: "warn" }) as Status,
  }));
}

/* ------------------------- exemplos (navegador) ------------------------- */

export const exampleBackupInfo: BackupInfo = {
  restic: "restic 0.20.0",
  secrets: { kind: "windows", label: "Gerenciador de Credenciais do Windows" },
  cache_dir: null,
};

export const exampleRepos: RepoView[] = [
  {
    id: "drive-restic",
    remote: "gdrive",
    path: "restic",
    retention: { keep_last: 0, keep_daily: 7, keep_weekly: 4, keep_monthly: 12 },
    allow_prune: false,
    check_subset: "5%",
    created_at: "2026-12-01T12:00:00Z",
    last_check: {
      at: "2026-12-14T03:40:00Z",
      ok: true,
      message: "sem erros (amostra de 5% dos dados)",
    },
    location: "rclone:gdrive:AxChemyBackups/restic",
    password_saved: true,
    cache: null,
    jobs: ["lfs-casa", "proj-meujogo"],
  },
];

export const exampleJobs: JobView[] = [
  {
    id: "lfs-casa",
    source: { kind: "store", backend: "casa" },
    format: "restic",
    repo: "drive-restic",
    excludes: [],
    created_at: "2026-12-01T12:00:00Z",
    last_run: {
      at: "2026-12-15T03:00:00Z",
      ok: true,
      message: "snapshot 4b17e528 · 3.895 arquivos · 212,0 MB enviados",
      files: 3895,
      bytes: 222298112,
    },
    layer: 2,
    source_label: "Store LFS Casa",
    source_path: "X:\\exemplo\\store.git",
    dest_label: "Restic · drive-restic",
    cli: "axp backup run lfs-casa",
  },
  {
    id: "proj-meujogo",
    source: { kind: "project", project: "meujogo" },
    format: "restic",
    repo: "drive-restic",
    excludes: DEFAULT_EXCLUDES,
    created_at: "2026-12-01T12:00:00Z",
    layer: 3,
    source_label: "Projeto MeuJogo",
    source_path: "X:\\exemplo\\MeuJogo",
    dest_label: "Restic · drive-restic",
    cli: "axp backup run proj-meujogo",
  },
];

export const exampleSnapshots: ResticSnapshot[] = [
  {
    id: "4b17e52805fa5da81500dc3bbc87d9f0517f37c55ca0f7f1242f782b06f1f6cd",
    short_id: "4b17e528",
    time: "2026-12-15T03:00:00Z",
    paths: ["X:\\exemplo\\store.git"],
    hostname: "WORKSTATION",
    tags: ["axp", "camada:2", "job:lfs-casa", "backend:casa"],
    summary: {
      total_files_processed: 3895,
      total_bytes_processed: 5787000000,
      data_added_packed: 222298112,
    },
  },
];
