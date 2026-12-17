/**
 * Ponte com o núcleo (DECISIONS D-009).
 *
 * Dentro do app Tauri cada função chama um comando que usa o `axp-core`.
 * No navegador (`pnpm dev`, revisão visual) não há núcleo: as funções devolvem o mock.
 */
import { invoke, isTauri } from "@tauri-apps/api/core";

/** Opções de `axp lfs use`: repositório no backend compartilhado e migração pela pasta. */
export type LfsUseOptions = { repo?: string | null; fromLocal?: boolean; acceptMissing?: boolean };
import { z } from "zod";
import {
  BackendAddedSchema,
  BackendRemovedSchema,
  BackendViewSchema,
  LfsAppliedSchema,
  LfsStatusSchema,
  MigrationPlanSchema,
  TestResultSchema,
  type NewBackend,
  RcloneInfoSchema,
  RemoteDoneSchema,
  RemoteRemovedSchema,
  RemoteStatusSchema,
  RemoteTestResultSchema,
  RemoteViewSchema,
  type NewRemote,
  BackupInfoSchema,
  CheckDoneSchema,
  ForgetDoneSchema,
  JobDoneSchema,
  JobViewSchema,
  RepoDoneSchema,
  RepoViewSchema,
  ResticSnapshotSchema,
  RestoreDoneSchema,
  RestoreTestSchema,
  RunDoneSchema,
  type NewJob,
  type NewRepo,
  type RepoUpdate,
  type SnapshotFilter,
  ScheduleDoneSchema,
  ScheduleInfoSchema,
  ScheduleRunDoneSchema,
  ScheduleRunSchema,
  ScheduleViewSchema,
  type NewSchedule,
  type ScheduleUpdate,
  SettingsViewSchema,
  ToolsInfoSchema,
  IntegrityDoneSchema,
  SyncPlanSchema,
  SyncDoneSchema,
  ProjectHistorySchema,
  VersionRestoreDoneSchema,
  type SettingsUpdate,
  type RemoteUpdate,
  CoreActivitySchema,
  CoreErrorSchema,
  CoreMachineSchema,
  CoreProjectSchema,
  CreatedSchema,
  ExportedSchema,
  ImportPreviewSchema,
  ImportedSchema,
  FolderInspectionSchema,
  type NewProject,
} from "./schemas";

export const inTauri = isTauri();

/** Erro vindo do núcleo, com o mesmo código da saída `axp --json`. */
export class CoreError extends Error {
  constructor(
    public code: string,
    message: string,
  ) {
    super(message);
    this.name = "CoreError";
  }
}

/* ------------------------- registro geral do app (B-008, D-042) ------------------------- */

type LogLevel = "info" | "warn" | "error" | "debug";
let logQueue: { level: LogLevel; line: string }[] = [];
let logTimer: ReturnType<typeof setTimeout> | null = null;
let logArgs = false;

/** Com a depuração ligada, o registro traz também os argumentos (sem senhas). */
export function setAppLogDebug(on: boolean) {
  logArgs = on;
}

/** Acrescenta uma linha ao registro do dia (`<pasta de dados>\logs\app_AAAA-MM-DD.log`). */
export function appLog(level: LogLevel, line: string) {
  if (!inTauri) return;
  logQueue.push({ level, line: line.slice(0, 4000) });
  if (logQueue.length > 500) logQueue = logQueue.slice(-500);
  if (!logTimer)
    logTimer = setTimeout(() => {
      logTimer = null;
      const lines = logQueue;
      logQueue = [];
      invoke("app_log", { lines }).catch(() => {});
    }, 1500);
}

const SECRET_KEY = /pass|token|secret|key|auth|credential/i;
function safeArgs(v: unknown, depth = 0): unknown {
  if (depth > 4 || v === null || typeof v !== "object") return v;
  if (Array.isArray(v)) return v.map((x) => safeArgs(x, depth + 1));
  return Object.fromEntries(
    Object.entries(v as Record<string, unknown>).map(([k, x]) => [
      k,
      SECRET_KEY.test(k) && typeof x === "string" && x ? "***" : safeArgs(x, depth + 1),
    ]),
  );
}

/** Comandos que só leem e rodam o tempo todo: no registro só aparecem se falharem. */
const QUIET = /^(app_info|machine_info|project_list|project_get|activity_list|backend_list|lfs_status|settings_get|tools_status|remote_list|remote_status|rclone_info|backup_info|repo_list|job_list|snapshot_list|schedule_list|schedule_info|schedule_runs|project_history|wizard_.*|.*_command)$/;

async function call<T extends z.ZodType>(
  schema: T,
  command: string,
  args?: Record<string, unknown>,
): Promise<z.output<T>> {
  let raw: unknown;
  const t0 = performance.now();
  const what = () =>
    logArgs && args ? `${command} ${JSON.stringify(safeArgs(args)).slice(0, 1500)}` : command;
  try {
    raw = await invoke(command, args);
  } catch (e) {
    const parsed = CoreErrorSchema.safeParse(e);
    const err = parsed.success
      ? new CoreError(parsed.data.code, parsed.data.message)
      : new CoreError("unknown", String(e));
    appLog(
      "error",
      `${what()} falhou em ${Math.round(performance.now() - t0)} ms: [${err.code}] ${err.message}`,
    );
    throw err;
  }
  const ms = Math.round(performance.now() - t0);
  if (!QUIET.test(command) || logArgs) appLog(logArgs ? "debug" : "info", `${what()} ok (${ms} ms)`);
  const parsed = schema.safeParse(raw);
  if (!parsed.success) {
    appLog("error", `${command}: resposta fora do formato esperado: ${parsed.error.message}`);
    throw new CoreError("invalid_response", `Resposta inesperada do núcleo em ${command}`);
  }
  return parsed.data;
}

export const core = {
  configExport: (file: string, history: boolean, password?: string) =>
    call(ExportedSchema, "config_export", { file, history, password: password || null }),
  configInspect: (file: string, overwrite: boolean, password?: string) =>
    call(ImportPreviewSchema, "config_inspect", { file, overwrite, password: password || null }),
  configImport: (file: string, overwrite: boolean, history: boolean, password?: string) =>
    call(ImportedSchema, "config_import", {
      file,
      overwrite,
      history,
      password: password || null,
    }),
  appLogTail: (lines = 400) =>
    call(z.object({ file: z.string(), text: z.string() }), "app_log_tail", { lines }),
  machineInfo: () => call(CoreMachineSchema, "machine_info"),
  projectList: () => call(z.array(CoreProjectSchema), "project_list"),
  projectGet: (id: string) => call(CoreProjectSchema, "project_get", { id }),
  activityList: (limit: number) => call(z.array(CoreActivitySchema), "activity_list", { limit }),
  folderInspect: (path: string) => call(FolderInspectionSchema, "folder_inspect", { path }),
  projectCreateCommand: (input: NewProject) =>
    call(z.string(), "project_create_command", { input }),
  projectCreate: (input: NewProject) => call(CreatedSchema, "project_create", { input }),

  // spec 003 — backends LFS
  backendList: () => call(z.array(BackendViewSchema), "backend_list"),
  backendAddCommand: (input: NewBackend) => call(z.string(), "backend_add_command", { input }),
  backendAdd: (input: NewBackend) => call(BackendAddedSchema, "backend_add", { input }),
  backendRemove: (id: string) => call(BackendRemovedSchema, "backend_remove", { id }),
  backendTest: (id: string) => call(TestResultSchema, "backend_test", { id }),
  lfsStatus: (project: string) => call(LfsStatusSchema, "lfs_status", { project }),
  lfsPlan: (project: string, backend: string, repo?: string | null) =>
    call(MigrationPlanSchema, "lfs_plan", { project, backend, repo: repo || null }),
  lfsUse: (project: string, backend: string, opts: LfsUseOptions = {}) =>
    call(LfsAppliedSchema, "lfs_use", {
      project,
      backend,
      repo: opts.repo || null,
      fromLocal: opts.fromLocal ?? false,
      acceptMissing: opts.acceptMissing ?? false,
    }),

  // spec 004 — remotes do rclone
  rcloneInfo: () => call(RcloneInfoSchema, "rclone_info"),
  remoteList: () => call(z.array(RemoteViewSchema), "remote_list"),
  remoteAddCommand: (input: NewRemote) => call(z.string(), "remote_add_command", { input }),
  remoteAdd: (input: NewRemote) => call(RemoteDoneSchema, "remote_add", { input }),
  remoteSet: (input: RemoteUpdate) => call(RemoteDoneSchema, "remote_set", { input }),
  remoteRemove: (name: string) => call(RemoteRemovedSchema, "remote_remove", { name }),
  remoteTest: (name: string) => call(RemoteTestResultSchema, "remote_test", { name }),
  remoteStatus: (name: string) => call(RemoteStatusSchema, "remote_status", { name }),
  remoteAuthorize: (name: string) => call(RemoteDoneSchema, "remote_authorize", { name }),

  // spec 005 — backups com Restic
  backupInfo: () => call(BackupInfoSchema, "backup_info"),
  repoList: () => call(z.array(RepoViewSchema), "backup_repo_list"),
  repoAdd: (input: NewRepo) => call(RepoDoneSchema, "backup_repo_add", { input }),
  repoAddFromFile: (input: NewRepo, file: string) =>
    call(RepoDoneSchema, "backup_repo_add_from_file", { input, file }),
  repoSet: (input: RepoUpdate) => call(RepoDoneSchema, "backup_repo_set", { input }),
  repoRemove: (id: string) => call(z.string(), "backup_repo_remove", { id }),
  jobList: () => call(z.array(JobViewSchema), "backup_job_list"),
  jobAddCommand: (input: NewJob) => call(z.string(), "backup_job_add_command", { input }),
  jobAdd: (input: NewJob) => call(JobDoneSchema, "backup_job_add", { input }),
  jobRemove: (id: string) => call(z.string(), "backup_job_remove", { id }),
  backupRun: (job: string, dryRun: boolean) => call(RunDoneSchema, "backup_run", { job, dryRun }),
  snapshots: (repo: string, filter: SnapshotFilter) =>
    call(z.array(ResticSnapshotSchema), "backup_snapshots", { repo, filter }),
  backupCheck: (repo: string, subset: string | null) =>
    call(CheckDoneSchema, "backup_check", { repo, subset }),
  backupRestore: (repo: string, snapshot: string, target: string, include: string | null) =>
    call(RestoreDoneSchema, "backup_restore", { repo, snapshot, target, include }),
  restoreTest: (repo: string, snapshot: string | null) =>
    call(RestoreTestSchema, "backup_restore_test", { repo, snapshot }),
  forget: (repo: string, apply: boolean, confirm: string | null) =>
    call(ForgetDoneSchema, "backup_forget", { repo, apply, confirm }),

  // spec 006 — agendamentos
  scheduleInfo: () => call(ScheduleInfoSchema, "schedule_info"),
  scheduleList: () => call(z.array(ScheduleViewSchema), "schedule_list"),
  scheduleAddCommand: (input: NewSchedule) => call(z.string(), "schedule_add_command", { input }),
  scheduleAdd: (input: NewSchedule) => call(ScheduleDoneSchema, "schedule_add", { input }),
  scheduleSet: (input: ScheduleUpdate) => call(ScheduleDoneSchema, "schedule_set", { input }),
  scheduleRemove: (id: string) => call(z.string(), "schedule_remove", { id }),
  scheduleRun: (id: string) => call(ScheduleRunDoneSchema, "schedule_run", { id }),
  scheduleRuns: (id: string | null, limit: number) =>
    call(z.array(ScheduleRunSchema), "schedule_runs", { id, limit }),

  // spec 007 — ajustes
  settingsGet: () => call(SettingsViewSchema, "settings_get"),
  // spec 008 — ferramentas externas
  tools: () => call(ToolsInfoSchema, "tools_info"),
  // spec 009 — tela do projeto
  projectOpen: (id: string) => call(z.string(), "project_open", { id }),
  projectCheck: (id: string, sha: boolean) => call(IntegrityDoneSchema, "project_check", { id, sha }),
  projectSyncPlan: (id: string) => call(SyncPlanSchema, "project_sync_plan", { id }),
  projectSync: (id: string) => call(SyncDoneSchema, "project_sync", { id }),
  projectHistory: (id: string, limit: number) =>
    call(ProjectHistorySchema, "project_history", { id, limit }),
  projectRestore: (id: string, rev: string, dest: string) =>
    call(VersionRestoreDoneSchema, "project_restore", { id, rev, dest }),
  projectAgents: (id: string) => call(z.string(), "project_agents", { id }),
  settingsSet: (input: SettingsUpdate) => call(SettingsViewSchema, "settings_set", { input }),
  /** Abre no Explorer a pasta dos logs, ou um log dela. */
  logsOpen: (file?: string | null) => call(z.string(), "logs_open", { file: file ?? null }),
  /** Grava a nova pasta de dados e reinicia o app. */
  homeSet: (path: string) => call(z.unknown(), "home_set", { path }),
};

/** Abre o seletor de pasta do sistema. Devolve null se o usuário cancelar. */
export async function pickFolder(title: string): Promise<string | null> {
  const { open } = await import("@tauri-apps/plugin-dialog");
  const picked = await open({ directory: true, multiple: false, title });
  return typeof picked === "string" ? picked : null;
}

/** "Salvar como" do sistema. Devolve null se o usuário cancelar. */
export async function pickSaveFile(
  title: string,
  defaultPath: string,
  filters?: { name: string; extensions: string[] }[],
): Promise<string | null> {
  const { save } = await import("@tauri-apps/plugin-dialog");
  return (await save({ title, defaultPath, filters })) ?? null;
}

/** Abre o seletor de arquivo do sistema. Devolve null se o usuário cancelar. */
export async function pickFile(
  title: string,
  filters?: { name: string; extensions: string[] }[],
): Promise<string | null> {
  const { open } = await import("@tauri-apps/plugin-dialog");
  const picked = await open({ directory: false, multiple: false, title, filters });
  return typeof picked === "string" ? picked : null;
}

/** Progresso do backup (evento `backup-progress` do app). */
export type BackupProgress = {
  job: string;
  progress: {
    percent_done: number;
    files_done: number;
    total_files: number;
    bytes_done: number;
    total_bytes: number;
    seconds_elapsed: number;
  };
};

export async function onBackupProgress(cb: (p: BackupProgress) => void): Promise<() => void> {
  if (!inTauri) return () => {};
  const { listen } = await import("@tauri-apps/api/event");
  return listen<BackupProgress>("backup-progress", (e) => cb(e.payload));
}

/** Evento de uma operação demorada (`op-event`, B-008): fase, progresso, log e fim. */
export type OpEvent = {
  id: string;
  title: string;
  kind: "start" | "phase" | "progress" | "log" | "end";
  phase: string;
  label: string;
  done: number;
  total: number;
  bytes_done: number;
  bytes_total: number;
  elapsed_ms: number;
  line?: string;
  level?: "info" | "warn" | "error" | "debug";
  ok?: boolean;
  log_file?: string;
};

export async function onOpEvent(cb: (e: OpEvent) => void): Promise<() => void> {
  if (!inTauri) return () => {};
  const { listen } = await import("@tauri-apps/api/event");
  return listen<OpEvent>("op-event", (e) => cb(e.payload));
}
