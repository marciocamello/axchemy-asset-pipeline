/**
 * Hooks de dados da interface.
 *
 * No app (Tauri) projetos, atividade, máquina (spec 002), backends LFS (spec 003) e remotes do
 * rclone (spec 004) vêm do `axp-core`. Áreas que ainda não têm spec (backups, destinos) continuam no mock e as
 * telas marcam esses blocos como "Exemplo". No navegador tudo vem do mock (DECISIONS D-009).
 */
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { z } from "zod";
import { core, CoreError, inTauri, type LfsUseOptions } from "./api";
import { exampleBackends, exampleStatus, humanBytes, urlFor } from "./lfs";
import { exampleRcloneInfo, exampleRemoteStatus, exampleRemotes } from "./remotes";
import { exampleScheduleInfo, exampleScheduleRuns, exampleSchedules } from "./schedules";
import {
  exampleBackupInfo,
  exampleJobs,
  exampleRepos,
  exampleSnapshots,
  whenText,
} from "./backups";
import { exampleSettings, exampleTools } from "./settings";
import { providerLabel, shortRemote } from "./git";
import { exampleHistory, exampleIntegrity, exampleSyncPlan } from "./project";
import * as mock from "./mock";
import { locale, t } from "@/i18n";
import {
  ActivitySchema,
  MachineSchema,
  OverviewSchema,
  ProjectDetailSchema,
  ProjectSummarySchema,
  WizardStepSchema,
  type Activity,
  type BackendView,
  type CoreActivity,
  type LfsStatus,
  type NewBackend,
  type NewRemote,
  type BackupInfo,
  type JobView,
  type NewJob,
  type NewRepo,
  type RepoUpdate,
  type RepoView,
  type ResticSnapshot,
  type SnapshotFilter,
  type NewSchedule,
  type ScheduleInfo,
  type ScheduleRun,
  type ScheduleUpdate,
  type ScheduleView,
  type RcloneInfo,
  type RemoteStatus,
  type RemoteUpdate,
  type RemoteView,
  type CoreProject,
  type Machine,
  type NewProject,
  type ProjectDetail,
  type ProjectSummary,
  type SettingsUpdate,
  type ToolsInfo,
  type IntegrityDone,
  type ProjectHistory,
  type SyncPlan,
  type SettingsView,
} from "./schemas";

const fromMock = <T extends z.ZodType>(schema: T, data: unknown) =>
  Promise.resolve(schema.parse(data) as z.output<T>);

export const queryKeys = {
  machine: ["machine"] as const,
  overview: ["overview"] as const,
  projects: ["projects"] as const,
  project: (id: string) => ["project", id] as const,
  activity: ["activity"] as const,
  wizard: ["wizard"] as const,
  remotes: ["remotes"] as const,
  rcloneInfo: ["rclone-info"] as const,
  remoteStatus: (name: string) => ["remote-status", name] as const,
  backupInfo: ["backup-info"] as const,
  scheduleInfo: ["schedule-info"] as const,
  schedules: ["schedules"] as const,
  scheduleRuns: (id: string | null) => ["schedule-runs", id] as const,
  settings: ["settings"] as const,
  tools: ["tools"] as const,
  repos: ["backup-repos"] as const,
  jobs: ["backup-jobs"] as const,
  snapshots: (repo: string, f: SnapshotFilter) => ["backup-snapshots", repo, f] as const,
  backups: ["backups"] as const,
  backendList: ["backend-list"] as const,
  lfsStatus: (id: string) => ["lfs-status", id] as const,
};

/* ----------------------------- mapeamentos ----------------------------- */
// Os textos montados aqui passam por t() na hora da consulta; ao trocar o idioma o AppShell
// invalida as consultas e eles são refeitos.

export function engineLabel(engine?: string | null) {
  if (!engine) return "Unreal";
  return /^\d/.test(engine) ? `Unreal ${engine}` : t("Unreal (build local)");
}

/** Rótulo do tipo do projeto: "Git" para genérico, a versão da engine para Unreal. */
export function kindLabel(p: { kind?: "generic" | "unreal"; engine?: string | null }) {
  return p.kind === "generic" ? t("Repositório Git") : engineLabel(p.engine);
}

export function toSummary(p: CoreProject, backends: BackendView[] = []): ProjectSummary {
  const b = p.lfs ? backends.find((x) => x.id === p.lfs?.backend) : undefined;
  return {
    id: p.id,
    name: p.name,
    engine: kindLabel(p),
    repo: p.code.remote ? shortRemote(p.code.remote) : t("sem remoto Git"),
    lfsBackend: b ? b.name : p.lfs ? p.lfs.backend : t("Não configurado"),
    lfsDetail: b
      ? urlFor(b, p.lfs?.repo ?? "")
      : p.lfs
        ? t("backend fora do cadastro")
        : t("aplique na aba LFS do projeto"),
    status: p.lfs ? { label: t("LFS aplicado"), tone: "ok" } : { label: t("Registrado"), tone: "mut" },
    hasDetail: true,
    path: p.path,
    remote: p.code.remote,
    branch: p.code.branch,
  };
}

/** Hora local curta: "14:05", "ontem 14:05" ou "13/12 14:05". */
export function shortTime(iso: string, now = new Date()): string {
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return iso;
  const hm = d.toLocaleTimeString(locale(), {
    hour: "2-digit",
    minute: "2-digit",
  });
  const day = (x: Date) => new Date(x.getFullYear(), x.getMonth(), x.getDate()).getTime();
  const diff = Math.round((day(now) - day(d)) / 86_400_000);
  if (diff === 0) return hm;
  if (diff === 1) return t("ontem {time}", { time: hm });
  return `${d.toLocaleDateString(locale(), { day: "2-digit", month: "2-digit" })} ${hm}`;
}

export function toActivity(a: CoreActivity): Activity {
  const status =
    a.status === "ok"
      ? ({ label: "OK", tone: "ok" } as const)
      : a.status === "error"
        ? ({ label: t("Erro"), tone: "bad" } as const)
        : ({ label: t("Info"), tone: "inf" } as const);
  return {
    when: shortTime(a.at),
    status,
    action: a.action,
    detail: a.detail,
    cli: a.cli,
  };
}

/** Cartão "Backend LFS" a partir do `axp lfs status`. */
function lfsCard(st: LfsStatus | null, backends: BackendView[]): ProjectDetail["cards"][number] {
  const link = { label: t("Trocar de backend…"), to: "tab:LFS" };
  if (!st) {
    return {
      label: t("Backend LFS"),
      title: t("Indisponível"),
      mono: "—",
      detail: t("Não foi possível ler o estado do LFS (o git está instalado?)."),
      status: { label: t("Erro"), tone: "bad" },
      link,
    };
  }
  const objects = st.git_repo
    ? t("{n} objetos · {size}", { n: st.objects, size: humanBytes(st.bytes) })
    : t("a pasta não é um repositório Git");
  if (!st.lfsconfig.url) {
    return {
      label: t("Backend LFS"),
      title: t("Não configurado"),
      mono: t("sem .lfsconfig"),
      detail: objects,
      status: { label: t("Pendente"), tone: "mut" },
      link: { label: t("Escolher backend…"), to: "tab:LFS" },
    };
  }
  const b = backends.find((x) => x.id === st.backend);
  return {
    label: t("Backend LFS"),
    title: b ? b.name : t("URL não cadastrada"),
    mono: st.lfsconfig.url,
    detail: objects,
    status: st.lfsconfig.bom
      ? { label: t(".lfsconfig com BOM"), tone: "warn" }
      : b
        ? { label: t("Em uso"), tone: "ok" }
        : { label: t("Fora do cadastro"), tone: "warn" },
    link,
  };
}

/** Cartão "Backup" do projeto: os trabalhos da camada 3 dele (spec 005). */
function backupCard(projectId: string, jobs: JobView[]): ProjectDetail["cards"][number] {
  const mine = jobs.filter((j) => j.source.kind === "project" && j.source.project === projectId);
  const link = { label: t("Ver backups do projeto…"), to: "tab:Backup" };
  if (!mine.length) {
    return {
      label: t("Backup"),
      title: t("Não configurado"),
      mono: "—",
      detail: t("Crie um trabalho da camada 3 para este projeto na tela Backups."),
      status: { label: t("Pendente"), tone: "mut" },
      link,
    };
  }
  const runs = mine.flatMap((j) => (j.last_run ? [j.last_run] : []));
  runs.sort((a, b) => b.at.localeCompare(a.at));
  const last = runs[0];
  return {
    label: t("Backup"),
    title: mine.map((j) => j.dest_label).join(" · "),
    mono: mine.map((j) => j.id).join(", "),
    detail: last ? `${whenText(last.at)} · ${last.message}` : t("nenhum backup rodou ainda"),
    status: last
      ? last.ok
        ? { label: "OK", tone: "ok" }
        : { label: t("Falhou"), tone: "bad" }
      : { label: t("Aguardando"), tone: "warn" },
    link,
  };
}

export function toDetail(
  p: CoreProject,
  st: LfsStatus | null = null,
  backends: BackendView[] = [],
  jobs: JobView[] = [],
): ProjectDetail {
  const base = ProjectDetailSchema.parse(mock.projectDetails.meujogo);
  return {
    id: p.id,
    name: p.name,
    subtitle: p.kind === "generic" ? t("Repositório Git + LFS") : t("Projeto {engine}", { engine: engineLabel(p.engine) }),
    path: p.path,
    cards: [
      {
        label: t("Código"),
        title: p.code.remote ? `Git · ${providerLabel(p.code.remote)}` : t("Sem remoto Git"),
        mono: p.code.remote ?? t("Informe a URL do remoto ao registrar o projeto"),
        detail: p.uproject
          ? `${t("branch {name}", { name: p.code.branch })} · ${p.uproject}`
          : t("branch {name}", { name: p.code.branch }),
      },
      lfsCard(st, backends),
      backupCard(p.id, jobs),
    ],
    rulesTemplate: base.rulesTemplate,
    rules: base.rules,
    rulesAreExample: true,
    lfsconfig: st?.lfsconfig.text ?? null,
    agentEnv: base.agentEnv,
    restoreRef: base.restoreRef,
  };
}

/* -------------------------------- hooks -------------------------------- */

export function useMachine() {
  return useQuery({
    queryKey: queryKeys.machine,
    queryFn: async (): Promise<Machine> => {
      if (!inTauri) return MachineSchema.parse(mock.machine);
      const [m, si] = await Promise.all([
        core.machineInfo(),
        core.scheduleInfo().catch(() => null),
      ]);
      return {
        name: m.name,
        schedulerActive: (si?.enabled ?? 0) > 0,
        schedulerText: si
          ? si.enabled
            ? si.enabled > 1
              ? t("{n} agendamentos ligados", { n: si.enabled })
              : t("1 agendamento ligado")
            : t("Sem agendamentos")
          : undefined,
        cli: "axp",
        home: m.home.root,
        isExample: false,
      };
    },
  });
}

/** Partes da Visão geral que ainda são exemplo (alertas, indicadores, destinos). */
export function useOverview() {
  return useQuery({
    queryKey: queryKeys.overview,
    queryFn: () => fromMock(OverviewSchema, mock.overview),
  });
}

export function useProjects() {
  return useQuery({
    queryKey: queryKeys.projects,
    queryFn: async (): Promise<ProjectSummary[]> => {
      if (!inTauri) return z.array(ProjectSummarySchema).parse(mock.overview.projects);
      const [projects, backends] = await Promise.all([core.projectList(), core.backendList()]);
      return projects.map((p) => toSummary(p, backends));
    },
  });
}

export function useActivity(limit = 8) {
  return useQuery({
    queryKey: [...queryKeys.activity, limit],
    queryFn: async (): Promise<Activity[]> => {
      if (!inTauri) return z.array(ActivitySchema).parse(mock.overview.activity);
      return (await core.activityList(limit)).map(toActivity);
    },
  });
}

export function useProject(id: string) {
  return useQuery({
    queryKey: queryKeys.project(id),
    queryFn: async (): Promise<ProjectDetail | null> => {
      if (!inTauri) {
        const data = mock.projectDetails[id];
        return data ? ProjectDetailSchema.parse(data) : null;
      }
      try {
        const [p, backends] = await Promise.all([core.projectGet(id), core.backendList()]);
        // Sem git instalado o status falha; o resto da tela continua.
        const st = await core.lfsStatus(id).catch(() => null);
        const jobs = await core.jobList().catch(() => []);
        return toDetail(p, st, backends, jobs);
      } catch (e) {
        if (e instanceof CoreError && e.code === "project_not_found") return null;
        throw e;
      }
    },
  });
}

/* ----------------------------- LFS (spec 003) ----------------------------- */

export function useBackendList() {
  return useQuery({
    queryKey: queryKeys.backendList,
    queryFn: async (): Promise<BackendView[]> => (inTauri ? core.backendList() : exampleBackends),
  });
}

export function useLfsStatus(projectId: string) {
  return useQuery({
    queryKey: queryKeys.lfsStatus(projectId),
    queryFn: async (): Promise<LfsStatus> => (inTauri ? core.lfsStatus(projectId) : exampleStatus),
    enabled: !!projectId,
  });
}

/** Depois de qualquer ação de LFS: listas, projeto, status e histórico mudam. */
function useInvalidateLfs() {
  const qc = useQueryClient();
  return () => {
    for (const key of [
      queryKeys.backendList,
      queryKeys.projects,
      queryKeys.activity,
      ["project"],
      ["lfs-status"],
    ]) {
      void qc.invalidateQueries({ queryKey: key });
    }
  };
}

export function useAddBackend() {
  const invalidate = useInvalidateLfs();
  return useMutation({
    mutationFn: (input: NewBackend) => core.backendAdd(input),
    onSuccess: invalidate,
  });
}

export function useRemoveBackend() {
  const invalidate = useInvalidateLfs();
  return useMutation({
    mutationFn: (id: string) => core.backendRemove(id),
    onSuccess: invalidate,
  });
}

export function useTestBackend() {
  return useMutation({ mutationFn: (id: string) => core.backendTest(id) });
}

export function useLfsPlan() {
  return useMutation({
    mutationFn: ({ project, backend, repo }: { project: string; backend: string; repo?: string | null }) =>
      core.lfsPlan(project, backend, repo),
  });
}

export function useLfsUse() {
  const invalidate = useInvalidateLfs();
  return useMutation({
    mutationFn: ({ project, backend, ...opts }: { project: string; backend: string } & LfsUseOptions) =>
      core.lfsUse(project, backend, opts),
    // Mesmo com erro a atividade registra a falha.
    onSettled: invalidate,
  });
}

export function useCreateProject() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (input: NewProject) => core.projectCreate(input),
    onSuccess: () => {
      void qc.invalidateQueries({ queryKey: queryKeys.projects });
      void qc.invalidateQueries({ queryKey: queryKeys.activity });
    },
  });
}

export function useWizard() {
  return useQuery({
    queryKey: queryKeys.wizard,
    queryFn: () =>
      fromMock(z.object({ steps: z.array(WizardStepSchema) }), {
        steps: mock.wizardSteps,
      }),
  });
}

/* -------------------------- remotes (spec 004) -------------------------- */

export function useRcloneInfo() {
  return useQuery({
    queryKey: queryKeys.rcloneInfo,
    queryFn: async (): Promise<RcloneInfo> => (inTauri ? core.rcloneInfo() : exampleRcloneInfo),
    staleTime: 5 * 60_000,
  });
}

export function useRemoteList() {
  return useQuery({
    queryKey: queryKeys.remotes,
    queryFn: async (): Promise<RemoteView[]> => (inTauri ? core.remoteList() : exampleRemotes),
  });
}

export function useRemoteStatus(name: string | null) {
  return useQuery({
    queryKey: queryKeys.remoteStatus(name ?? ""),
    queryFn: async (): Promise<RemoteStatus> =>
      inTauri ? core.remoteStatus(name ?? "") : exampleRemoteStatus(name ?? ""),
    enabled: !!name,
    retry: false,
  });
}

function useInvalidateRemotes() {
  const qc = useQueryClient();
  return () => {
    for (const key of [queryKeys.remotes, queryKeys.activity, ["remote-status"]]) {
      void qc.invalidateQueries({ queryKey: key });
    }
  };
}

export function useAddRemote() {
  const invalidate = useInvalidateRemotes();
  return useMutation({
    mutationFn: (i: NewRemote) => core.remoteAdd(i),
    onSuccess: invalidate,
  });
}

export function useSetRemote() {
  const invalidate = useInvalidateRemotes();
  return useMutation({
    mutationFn: (i: RemoteUpdate) => core.remoteSet(i),
    onSuccess: invalidate,
  });
}

export function useRemoveRemote() {
  const invalidate = useInvalidateRemotes();
  return useMutation({
    mutationFn: (n: string) => core.remoteRemove(n),
    onSuccess: invalidate,
  });
}

export function useTestRemote() {
  const invalidate = useInvalidateRemotes();
  return useMutation({
    mutationFn: (n: string) => core.remoteTest(n),
    onSettled: invalidate,
  });
}

export function useAuthorizeRemote() {
  const invalidate = useInvalidateRemotes();
  return useMutation({
    mutationFn: (n: string) => core.remoteAuthorize(n),
    onSettled: invalidate,
  });
}

/* -------------------------- backups (spec 005) -------------------------- */

/**
 * O Agendador de Tarefas roda `axp` por fora do app: listas que ele muda (trabalhos,
 * repositórios, agendamentos, execuções) se atualizam sozinhas (spec 006).
 */
const LIVE = { refetchInterval: 60_000, refetchOnWindowFocus: true } as const;

export function useBackupInfo() {
  return useQuery({
    queryKey: queryKeys.backupInfo,
    queryFn: async (): Promise<BackupInfo> => (inTauri ? core.backupInfo() : exampleBackupInfo),
    staleTime: 5 * 60_000,
  });
}

export function useRepoList() {
  return useQuery({
    ...LIVE,
    queryKey: queryKeys.repos,
    queryFn: async (): Promise<RepoView[]> => (inTauri ? core.repoList() : exampleRepos),
  });
}

export function useJobList() {
  return useQuery({
    ...LIVE,
    queryKey: queryKeys.jobs,
    queryFn: async (): Promise<JobView[]> => (inTauri ? core.jobList() : exampleJobs),
  });
}

export function useSnapshots(repo: string | null, filter: SnapshotFilter) {
  return useQuery({
    queryKey: queryKeys.snapshots(repo ?? "", filter),
    queryFn: async (): Promise<ResticSnapshot[]> =>
      inTauri ? core.snapshots(repo ?? "", filter) : exampleSnapshots,
    enabled: !!repo,
    retry: false,
  });
}

function useInvalidateBackups() {
  const qc = useQueryClient();
  return () => {
    for (const key of [
      queryKeys.repos,
      queryKeys.jobs,
      queryKeys.activity,
      ["backup-snapshots"],
      ["project"],
    ]) {
      void qc.invalidateQueries({ queryKey: key });
    }
  };
}

export function useAddRepo() {
  const invalidate = useInvalidateBackups();
  return useMutation({
    mutationFn: ({ input, file }: { input: NewRepo; file: string | null }) =>
      file ? core.repoAddFromFile(input, file) : core.repoAdd(input),
    onSuccess: invalidate,
  });
}

export function useSetRepo() {
  const invalidate = useInvalidateBackups();
  return useMutation({ mutationFn: (i: RepoUpdate) => core.repoSet(i), onSuccess: invalidate });
}

export function useRemoveRepo() {
  const invalidate = useInvalidateBackups();
  return useMutation({ mutationFn: (id: string) => core.repoRemove(id), onSuccess: invalidate });
}

export function useAddJob() {
  const invalidate = useInvalidateBackups();
  return useMutation({ mutationFn: (i: NewJob) => core.jobAdd(i), onSuccess: invalidate });
}

export function useRemoveJob() {
  const invalidate = useInvalidateBackups();
  return useMutation({ mutationFn: (id: string) => core.jobRemove(id), onSuccess: invalidate });
}

export function useRunJob() {
  const invalidate = useInvalidateBackups();
  return useMutation({
    mutationFn: ({ job, dryRun }: { job: string; dryRun: boolean }) => core.backupRun(job, dryRun),
    onSettled: invalidate,
  });
}

export function useCheckRepo() {
  const invalidate = useInvalidateBackups();
  return useMutation({
    mutationFn: (repo: string) => core.backupCheck(repo, null),
    onSettled: invalidate,
  });
}

export function useRestore() {
  const invalidate = useInvalidateBackups();
  return useMutation({
    mutationFn: (a: { repo: string; snapshot: string; target: string; include: string | null }) =>
      core.backupRestore(a.repo, a.snapshot, a.target, a.include),
    onSettled: invalidate,
  });
}

export function useRestoreTest() {
  const invalidate = useInvalidateBackups();
  return useMutation({
    mutationFn: (a: { repo: string; snapshot: string | null }) =>
      core.restoreTest(a.repo, a.snapshot),
    onSettled: invalidate,
  });
}

export function useForget() {
  const invalidate = useInvalidateBackups();
  return useMutation({
    mutationFn: (a: { repo: string; apply: boolean; confirm: string | null }) =>
      core.forget(a.repo, a.apply, a.confirm),
    onSettled: invalidate,
  });
}

/* ------------------------- agendamentos (spec 006) ------------------------- */

export function useScheduleInfo() {
  return useQuery({
    queryKey: queryKeys.scheduleInfo,
    queryFn: async (): Promise<ScheduleInfo> =>
      inTauri ? core.scheduleInfo() : exampleScheduleInfo,
  });
}

export function useSchedules() {
  return useQuery({
    ...LIVE,
    queryKey: queryKeys.schedules,
    queryFn: async (): Promise<ScheduleView[]> =>
      inTauri ? core.scheduleList() : exampleSchedules,
  });
}

export function useScheduleRuns(id: string | null) {
  return useQuery({
    ...LIVE,
    queryKey: queryKeys.scheduleRuns(id),
    queryFn: async (): Promise<ScheduleRun[]> =>
      inTauri ? core.scheduleRuns(id, 30) : exampleScheduleRuns,
  });
}

function useInvalidateSchedules() {
  const qc = useQueryClient();
  return () => {
    for (const key of [
      queryKeys.schedules,
      queryKeys.scheduleInfo,
      queryKeys.machine,
      queryKeys.activity,
      queryKeys.jobs,
      queryKeys.repos,
      ["schedule-runs"],
      ["project"],
    ]) {
      void qc.invalidateQueries({ queryKey: key });
    }
  };
}

export function useAddSchedule() {
  const invalidate = useInvalidateSchedules();
  return useMutation({
    mutationFn: (i: NewSchedule) => core.scheduleAdd(i),
    onSuccess: invalidate,
  });
}

export function useSetSchedule() {
  const invalidate = useInvalidateSchedules();
  return useMutation({
    mutationFn: (i: ScheduleUpdate) => core.scheduleSet(i),
    onSuccess: invalidate,
  });
}

export function useRemoveSchedule() {
  const invalidate = useInvalidateSchedules();
  return useMutation({
    mutationFn: (id: string) => core.scheduleRemove(id),
    onSuccess: invalidate,
  });
}

export function useRunSchedule() {
  const invalidate = useInvalidateSchedules();
  return useMutation({ mutationFn: (id: string) => core.scheduleRun(id), onSettled: invalidate });
}

/* ------------------------------ ajustes (spec 007) ------------------------------ */

export function useSettings() {
  return useQuery({
    queryKey: queryKeys.settings,
    queryFn: async (): Promise<SettingsView> => (inTauri ? core.settingsGet() : exampleSettings),
  });
}

export function useSetSettings() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (u: SettingsUpdate) => core.settingsSet(u),
    onSuccess: () => {
      for (const key of [
        queryKeys.settings,
        queryKeys.scheduleInfo,
        queryKeys.schedules,
        queryKeys.backupInfo,
        queryKeys.machine,
      ]) {
        void qc.invalidateQueries({ queryKey: key });
      }
    },
  });
}

/* ------------------------------ ferramentas (spec 008) ------------------------------ */

export function useTools() {
  return useQuery({
    queryKey: queryKeys.tools,
    queryFn: async (): Promise<ToolsInfo> => (inTauri ? core.tools() : exampleTools),
  });
}

/* ------------------------------ tela do projeto (spec 009) ------------------------------ */

export function useProjectHistory(id: string, limit = 30) {
  return useQuery({
    queryKey: ["project-history", id, limit],
    queryFn: async (): Promise<ProjectHistory> =>
      inTauri ? core.projectHistory(id, limit) : exampleHistory,
  });
}

export function useSyncPlan(id: string, enabled: boolean) {
  return useQuery({
    queryKey: ["sync-plan", id],
    queryFn: async (): Promise<SyncPlan> => (inTauri ? core.projectSyncPlan(id) : exampleSyncPlan),
    enabled,
    retry: false,
  });
}

/** Depois de verificar, sincronizar ou restaurar: estado do LFS, histórico e atividade. */
function useInvalidateProject(id: string) {
  const qc = useQueryClient();
  return () => {
    void qc.invalidateQueries({ queryKey: queryKeys.lfsStatus(id) });
    void qc.invalidateQueries({ queryKey: ["project-history", id] });
    void qc.invalidateQueries({ queryKey: ["sync-plan", id] });
    void qc.invalidateQueries({ queryKey: queryKeys.activity });
  };
}

export function useProjectCheck(id: string) {
  const invalidate = useInvalidateProject(id);
  return useMutation({
    mutationFn: async (sha: boolean): Promise<IntegrityDone> =>
      inTauri ? core.projectCheck(id, sha) : exampleIntegrity,
    onSettled: invalidate,
  });
}

export function useProjectSync(id: string) {
  const invalidate = useInvalidateProject(id);
  return useMutation({
    mutationFn: () => core.projectSync(id),
    onSettled: invalidate,
  });
}

export function useProjectRestore(id: string) {
  const invalidate = useInvalidateProject(id);
  return useMutation({
    mutationFn: ({ rev, dest }: { rev: string; dest: string }) =>
      core.projectRestore(id, rev, dest),
    onSettled: invalidate,
  });
}
