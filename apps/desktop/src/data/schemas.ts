/**
 * Schemas Zod dos dados exibidos pela interface.
 *
 * Na spec 001 os dados vêm de `mock.ts`. Nas specs seguintes os mesmos schemas validam a
 * resposta dos comandos Tauri (que chamam o `axp-core`), então as telas não mudam.
 */
import { z } from "zod";

export const ToneSchema = z.enum(["ok", "warn", "bad", "mut", "inf"]);
export type Tone = z.infer<typeof ToneSchema>;

export const StatusSchema = z.object({
  label: z.string(),
  tone: ToneSchema,
});
export type Status = z.infer<typeof StatusSchema>;

export const MachineSchema = z.object({
  name: z.string(),
  schedulerActive: z.boolean(),
  /** Texto do agendador na barra lateral. */
  schedulerText: z.string().optional(),
  cli: z.string(),
  /** Pasta de dados em uso (só no app). */
  home: z.string().optional(),
  /** true quando os dados vêm do mock (navegador). */
  isExample: z.boolean().default(false),
});
export type Machine = z.infer<typeof MachineSchema>;

export const AlertSchema = z.object({
  id: z.string(),
  title: z.string(),
  detail: z.string(),
  action: z.object({ label: z.string(), to: z.string() }),
});
export type Alert = z.infer<typeof AlertSchema>;

export const StatSchema = z.object({
  label: z.string(),
  value: z.string(),
  hint: z.string(),
  mono: z.boolean().default(false),
});
export type Stat = z.infer<typeof StatSchema>;

export const ProjectSummarySchema = z.object({
  id: z.string(),
  name: z.string(),
  engine: z.string(),
  repo: z.string(),
  lfsBackend: z.string(),
  lfsDetail: z.string(),
  status: StatusSchema,
  hasDetail: z.boolean(),
  /** Lista de projetos: pasta, URL do remoto e branch (só no app; o mock pode não ter). */
  path: z.string().optional(),
  remote: z.string().optional(),
  branch: z.string().optional(),
});
export type ProjectSummary = z.infer<typeof ProjectSummarySchema>;

export const DestinationSchema = z.object({
  name: z.string(),
  detail: z.string(),
  status: StatusSchema,
});
export type Destination = z.infer<typeof DestinationSchema>;

export const ActivitySchema = z.object({
  when: z.string(),
  status: StatusSchema,
  action: z.string(),
  detail: z.string(),
  cli: z.string(),
});
export type Activity = z.infer<typeof ActivitySchema>;

export const OverviewSchema = z.object({
  workspace: z.string(),
  stats: z.array(StatSchema),
  projects: z.array(ProjectSummarySchema),
  destinations: z.array(DestinationSchema),
  activity: z.array(ActivitySchema),
});
export type Overview = z.infer<typeof OverviewSchema>;

export const StorageTargetSchema = z.enum(["Git", "LFS", "Drive", "Ignorado"]);
export type StorageTarget = z.infer<typeof StorageTargetSchema>;

export const StorageRuleSchema = z.object({
  pattern: z.string(),
  kind: z.string(),
  target: StorageTargetSchema,
  note: z.string(),
});
export type StorageRule = z.infer<typeof StorageRuleSchema>;

export const InfoCardSchema = z.object({
  label: z.string(),
  title: z.string(),
  mono: z.string(),
  detail: z.string(),
  status: StatusSchema.optional(),
  link: z.object({ label: z.string(), to: z.string() }).optional(),
});
export type InfoCard = z.infer<typeof InfoCardSchema>;

export const ProjectDetailSchema = z.object({
  id: z.string(),
  name: z.string(),
  subtitle: z.string(),
  path: z.string(),
  cards: z.array(InfoCardSchema),
  rulesTemplate: z.string(),
  rules: z.array(StorageRuleSchema),
  /** As regras ainda são o modelo de exemplo (spec 003 grava as reais). */
  rulesAreExample: z.boolean().default(false),
  /** null enquanto o projeto não tem backend LFS. */
  lfsconfig: z.string().nullable(),
  agentEnv: z.string(),
  restoreRef: z.string(),
});
export type ProjectDetail = z.infer<typeof ProjectDetailSchema>;

export const WizardStepSchema = z.object({
  title: z.string(),
  hint: z.string(),
});
export type WizardStep = z.infer<typeof WizardStepSchema>;

export const BackupLayerSchema = z.object({
  layer: z.number().int().min(1).max(3),
  label: z.string(),
  title: z.string(),
  mono: z.string(),
  description: z.string(),
  status: StatusSchema,
  highlight: z.boolean().default(false),
});
export type BackupLayer = z.infer<typeof BackupLayerSchema>;

export const SnapshotSchema = z.object({
  id: z.string(),
  when: z.string(),
  content: z.string(),
  added: z.string(),
  type: StatusSchema,
});
export type Snapshot = z.infer<typeof SnapshotSchema>;

export const CoreErrorSchema = z.object({
  code: z.string(),
  message: z.string(),
});
export type CoreErrorInfo = z.infer<typeof CoreErrorSchema>;

export const CoreProjectSchema = z.object({
  id: z.string(),
  name: z.string(),
  path: z.string(),
  /** `generic` (any Git repository) or `unreal` (B-011). Configs before v9 are Unreal. */
  kind: z.enum(["generic", "unreal"]).default("unreal"),
  uproject: z.string().optional(),
  engine: z.string().optional(),
  /** `remote`: URL do remoto Git de qualquer servidor (D-036). */
  code: z.object({ remote: z.string().optional(), branch: z.string() }),
  created_at: z.string(),
  /** Backend LFS aplicado pelo app (spec 003). */
  lfs: z.object({ backend: z.string(), repo: z.string().optional() }).optional(),
});
export type CoreProject = z.infer<typeof CoreProjectSchema>;

export const CoreActivitySchema = z.object({
  id: z.number(),
  at: z.string(),
  status: z.enum(["ok", "error", "info"]),
  action: z.string(),
  detail: z.string(),
  cli: z.string(),
});
export type CoreActivity = z.infer<typeof CoreActivitySchema>;

export const HomeInfoSchema = z.object({
  root: z.string(),
  source: z.enum(["env", "chosen", "app_data", "explicit"]),
  config: z.string(),
  db: z.string(),
});
export type HomeInfo = z.infer<typeof HomeInfoSchema>;

export const CoreMachineSchema = z.object({
  name: z.string(),
  version: z.string(),
  home: HomeInfoSchema,
});
export type CoreMachine = z.infer<typeof CoreMachineSchema>;

export const FolderInspectionSchema = z.object({
  path: z.string(),
  /** Tipo detectado: `unreal` quando a pasta tem um .uproject, senão `generic` (B-011). */
  kind: z.enum(["generic", "unreal"]),
  /** Nome sugerido: o do .uproject ou o da pasta. */
  name: z.string(),
  uproject: z
    .object({
      file_name: z.string(),
      name: z.string(),
      engine: z.string().nullable().optional(),
    })
    .optional(),
  suggested_id: z.string(),
  registered_as: z.string().optional(),
  /** A pasta é a raiz de um repositório Git; remoto `origin` e branch atual (spec 008). */
  git_repo: z.boolean().default(false),
  git_remote: z.string().optional(),
  git_branch: z.string().optional(),
  /** Branch principal sugerida: a padrão do `origin`, senão main/master, senão a atual. */
  git_default_branch: z.string().optional(),
});
export type FolderInspection = z.infer<typeof FolderInspectionSchema>;

export const CreatedSchema = z.object({
  project: CoreProjectSchema,
  cli: z.string(),
  warning: z.string().optional(),
});
export type Created = z.infer<typeof CreatedSchema>;

/** Entrada de `axp project create` / comando `project_create`. */
export const NewProjectSchema = z.object({
  id: z.string(),
  path: z.string(),
  name: z.string().nullable(),
  /** URL do remoto Git (qualquer servidor). */
  remote: z.string().nullable(),
  branch: z.string().nullable(),
  /** `null`: o core detecta (com .uproject é Unreal). */
  kind: z.enum(["generic", "unreal"]).nullable().optional(),
});
export type NewProject = z.infer<typeof NewProjectSchema>;

/* ------------------------------------------------------------------ */
/* Backends LFS (spec 003). Mesmo formato de `axp lfs ... --json`.     */
/* ------------------------------------------------------------------ */

export const CoreBackendKindSchema = z.enum(["local", "forgejo", "github", "azure", "http"]);
export type CoreBackendKind = z.infer<typeof CoreBackendKindSchema>;

export const CoreBackendSchema = z.object({
  id: z.string(),
  name: z.string(),
  kind: CoreBackendKindSchema,
  url: z.string(),
  created_at: z.string(),
});
export type CoreBackend = z.infer<typeof CoreBackendSchema>;

/** Backend com os projetos que o usam (`axp lfs backend list`). */
export const BackendViewSchema = CoreBackendSchema.extend({
  projects: z.array(z.string()),
  /** Um repositório por projeto: a URL tem `{repo}` (D-040). */
  shared: z.boolean().default(false),
  repos: z
    .array(z.object({ project: z.string(), repo: z.string().optional(), url: z.string().optional() }))
    .default([]),
});
export type BackendView = z.infer<typeof BackendViewSchema>;

export const BackendAddedSchema = z.object({
  backend: CoreBackendSchema,
  cli: z.string(),
  initialized: z.boolean(),
  warning: z.string().optional(),
});
export type BackendAdded = z.infer<typeof BackendAddedSchema>;

export const BackendRemovedSchema = z.object({
  backend: CoreBackendSchema,
  cli: z.string(),
  warning: z.string().optional(),
});

/** Entrada de `axp lfs backend add` / comando `backend_add`. */
export const NewBackendSchema = z.object({
  id: z.string(),
  kind: CoreBackendKindSchema,
  name: z.string().nullable(),
  path: z.string().nullable(),
  server: z.string().nullable(),
  repo: z.string().nullable(),
  url: z.string().nullable(),
  init: z.boolean(),
});
export type NewBackend = z.infer<typeof NewBackendSchema>;

export const TestStatusSchema = z.enum([
  "ok",
  "auth",
  "unreachable",
  "not_bare",
  "missing",
  "error",
]);
export type TestStatus = z.infer<typeof TestStatusSchema>;

export const TestResultSchema = z.object({
  status: TestStatusSchema,
  message: z.string(),
});
export type TestResult = z.infer<typeof TestResultSchema>;

export const LfsStatusSchema = z.object({
  lfsconfig: z.object({
    exists: z.boolean(),
    url: z.string().nullable(),
    bom: z.boolean(),
    text: z.string().nullable(),
  }),
  backend: z.string().nullable(),
  git_repo: z.boolean(),
  objects: z.number(),
  bytes: z.number(),
});
export type LfsStatus = z.infer<typeof LfsStatusSchema>;

export const SourceSchema = z.discriminatedUnion("kind", [
  z.object({ kind: z.literal("url"), value: z.string() }),
  z.object({ kind: z.literal("origin") }),
  z.object({ kind: z.literal("local_only") }),
]);
export type Source = z.infer<typeof SourceSchema>;

export const MigrationPlanSchema = z.object({
  action: z.enum(["nothing", "write_config", "migrate"]),
  from: SourceSchema,
  to_url: z.string(),
  git_repo: z.boolean(),
  objects: z.number(),
  bytes: z.number(),
  /** Objetos referenciados que não estão na pasta (só na origem). */
  local_missing: z.number().default(0),
});
export type MigrationPlan = z.infer<typeof MigrationPlanSchema>;

export const LfsAppliedSchema = z.object({
  plan: MigrationPlanSchema,
  steps: z.array(z.object({ step: z.string(), detail: z.string() })),
  lfsconfig: z.string().nullable(),
  missing: z
    .array(z.object({ oid: z.string(), size: z.number(), name: z.string(), dest_checked: z.boolean() }))
    .default([]),
  /** O .lfsconfig não foi gravado: faltam objetos e eles não foram aceitos. */
  blocked: z.boolean().default(false),
  backend: z.string(),
  repo: z.string().optional(),
  cli: z.string(),
  commit_hint: z.array(z.string()),
  warning: z.string().optional(),
});
export type LfsApplied = z.infer<typeof LfsAppliedSchema>;

/* ------------------------------------------------------------------ */
/* Remotes do rclone (spec 004). Mesmo formato de `axp remote ... --json`. */
/* ------------------------------------------------------------------ */

export const RemoteKindSchema = z.enum(["drive", "sftp", "s3", "local", "other"]);
export type RemoteKind = z.infer<typeof RemoteKindSchema>;

export const RemoteTestStatusSchema = z.enum(["ok", "ok_empty", "auth", "unreachable", "error"]);
export type RemoteTestStatus = z.infer<typeof RemoteTestStatusSchema>;

export const RemoteSettingsSchema = z.object({
  name: z.string(),
  root: z.string().optional(),
  transfers: z.number(),
  bwlimit: z.string(),
  daily_cap: z.string(),
  oauth_test_mode: z.boolean(),
  authorized_at: z.string().optional(),
  last_test: z
    .object({ at: z.string(), status: RemoteTestStatusSchema, ms: z.number() })
    .optional(),
});
export type RemoteSettings = z.infer<typeof RemoteSettingsSchema>;

export const TokenInfoSchema = z.object({
  state: z.enum(["not_tracked", "unknown", "ok", "expiring", "expired"]),
  expires_at: z.string().optional(),
  hours_left: z.number().optional(),
  message: z.string(),
});
export type TokenInfo = z.infer<typeof TokenInfoSchema>;

export const RemoteViewSchema = z.object({
  name: z.string(),
  kind: RemoteKindSchema,
  rclone_type: z.string(),
  fields: z.record(z.string(), z.string()),
  secrets: z.record(z.string(), z.boolean()),
  settings: RemoteSettingsSchema,
  token: TokenInfoSchema,
  base: z.string(),
  editable: z.boolean(),
  /** Drive com client OAuth próprio; sem ele, o cliente compartilhado do rclone (D-038). */
  own_client: z.boolean().default(false),
});
export type RemoteView = z.infer<typeof RemoteViewSchema>;

export const RcloneInfoSchema = z.object({
  version: z.string().optional(),
  config: z.string().nullable(),
  error: CoreErrorSchema.optional(),
});
export type RcloneInfo = z.infer<typeof RcloneInfoSchema>;

export const RemoteDoneSchema = z.object({
  remote: RemoteViewSchema,
  cli: z.string(),
  warning: z.string().optional(),
});
export type RemoteDone = z.infer<typeof RemoteDoneSchema>;

export const RemoteRemovedSchema = z.object({
  name: z.string(),
  cli: z.string(),
  warning: z.string().optional(),
});

export const RemoteTestResultSchema = z.object({
  status: RemoteTestStatusSchema,
  message: z.string(),
  ms: z.number(),
});
export type RemoteTestResult = z.infer<typeof RemoteTestResultSchema>;

export const RemoteStatusSchema = z.object({
  remote: RemoteViewSchema,
  usage: z
    .object({
      total: z.number().nullable(),
      used: z.number().nullable(),
      free: z.number().nullable(),
    })
    .optional(),
  usage_note: z.string().optional(),
  uploaded_24h: z.number(),
  cap: z.number().optional(),
});
export type RemoteStatus = z.infer<typeof RemoteStatusSchema>;

/** Entrada de `axp remote add`. */
export type NewRemote = {
  name: string;
  kind: Exclude<RemoteKind, "other">;
  fields: Record<string, string>;
  root: string | null;
  oauth_test_mode: boolean;
};

/** Entrada de `axp remote set`: só o que vier preenchido muda. */
export type RemoteUpdate = {
  name: string;
  fields: Record<string, string>;
  root: string | null;
  transfers: number | null;
  bwlimit: string | null;
  daily_cap: string | null;
  oauth_test_mode: boolean | null;
};

/* ------------------------------------------------------------------ */
/* Backups com Restic (spec 005). Mesmo formato de `axp backup ... --json`. */
/* ------------------------------------------------------------------ */

export const RetentionSchema = z.object({
  keep_last: z.number(),
  keep_daily: z.number(),
  keep_weekly: z.number(),
  keep_monthly: z.number(),
});
export type Retention = z.infer<typeof RetentionSchema>;

const LastCheckSchema = z.object({ at: z.string(), ok: z.boolean(), message: z.string() });

export const RepoViewSchema = z.object({
  id: z.string(),
  remote: z.string(),
  path: z.string(),
  cache_dir: z.string().optional(),
  retention: RetentionSchema,
  allow_prune: z.boolean(),
  check_subset: z.string(),
  created_at: z.string(),
  last_check: LastCheckSchema.optional(),
  location: z.string(),
  password_saved: z.boolean(),
  cache: z.string().nullable(),
  jobs: z.array(z.string()),
});
export type RepoView = z.infer<typeof RepoViewSchema>;

export const BackupInfoSchema = z.object({
  restic: z.string().optional(),
  error: CoreErrorSchema.optional(),
  secrets: z.object({ kind: z.string(), label: z.string() }),
  cache_dir: z.string().nullable(),
});
export type BackupInfo = z.infer<typeof BackupInfoSchema>;

export const JobSourceSchema = z.discriminatedUnion("kind", [
  z.object({ kind: z.literal("store"), backend: z.string() }),
  z.object({ kind: z.literal("project"), project: z.string() }),
]);
export type JobSource = z.infer<typeof JobSourceSchema>;

export const JobFormatSchema = z.enum(["restic", "zip"]);
export type JobFormat = z.infer<typeof JobFormatSchema>;

export const LastRunSchema = z.object({
  at: z.string(),
  ok: z.boolean(),
  message: z.string(),
  snapshot: z.string().optional(),
  files: z.number(),
  bytes: z.number(),
});

export const JobViewSchema = z.object({
  id: z.string(),
  source: JobSourceSchema,
  format: JobFormatSchema,
  repo: z.string().optional(),
  zip_remote: z.string().optional(),
  zip_path: z.string().optional(),
  excludes: z.array(z.string()),
  created_at: z.string(),
  last_run: LastRunSchema.optional(),
  layer: z.number(),
  source_label: z.string(),
  source_path: z.string().optional(),
  dest_label: z.string(),
  cli: z.string(),
});
export type JobView = z.infer<typeof JobViewSchema>;

export const RepoDoneSchema = z.object({
  repo: RepoViewSchema,
  cli: z.string(),
  initialized: z.boolean(),
  warning: z.string().optional(),
});
export const JobDoneSchema = z.object({
  job: JobViewSchema,
  cli: z.string(),
  warning: z.string().optional(),
});

export const RunDoneSchema = z.object({
  job: z.string(),
  format: JobFormatSchema,
  dry_run: z.boolean(),
  skipped: z.boolean(),
  files: z.number(),
  bytes_processed: z.number(),
  bytes_sent: z.number(),
  snapshot: z.string().optional(),
  dest: z.string(),
  message: z.string(),
  cli: z.string(),
  seconds: z.number(),
  warning: z.string().optional(),
});
export type RunDone = z.infer<typeof RunDoneSchema>;

export const ResticSnapshotSchema = z.object({
  id: z.string(),
  short_id: z.string(),
  time: z.string(),
  paths: z.array(z.string()),
  hostname: z.string(),
  tags: z.array(z.string()),
  summary: z
    .object({
      total_files_processed: z.number(),
      total_bytes_processed: z.number(),
      data_added_packed: z.number(),
    })
    .nullable()
    .optional(),
});
export type ResticSnapshot = z.infer<typeof ResticSnapshotSchema>;

export const CheckDoneSchema = z.object({
  ok: z.boolean(),
  num_errors: z.number(),
  subset: z.string(),
  message: z.string(),
  seconds: z.number(),
});
export const RestoreDoneSchema = z.object({
  snapshot: z.string(),
  target: z.string(),
  files: z.number(),
  bytes: z.number(),
  cli: z.string(),
});
export const RestoreTestSchema = z.object({
  snapshot: z.string(),
  ok: z.boolean(),
  files: z.number(),
  bytes: z.number(),
  expected_files: z.number(),
  expected_bytes: z.number(),
  message: z.string(),
  seconds: z.number(),
});
export const ForgetDoneSchema = z.object({
  applied: z.boolean(),
  retention: z.string(),
  keep: z.number(),
  remove: z.number(),
  groups: z.array(z.unknown()),
  cli: z.string(),
});
export type ForgetDone = z.infer<typeof ForgetDoneSchema>;

export type NewRepo = {
  id: string;
  remote: string;
  path: string;
  password: string;
  init: boolean;
  cache_dir: string | null;
};
export type RepoUpdate = {
  id: string;
  retention: Retention | null;
  allow_prune: boolean | null;
  check_subset: string | null;
  cache_dir: string | null;
};
export type NewJob = {
  id: string | null;
  source: JobSource;
  format: JobFormat;
  repo: string | null;
  zip_remote: string | null;
  zip_path: string | null;
  excludes: string[] | null;
};
export type SnapshotFilter = { project: string | null; layer: number | null; job: string | null };

/* ------------------------------------------------------------------ */
/* Agendamentos (spec 006). Mesmo formato de `axp schedule ... --json`. */
/* ------------------------------------------------------------------ */

export const ScheduleActionSchema = z.discriminatedUnion("kind", [
  z.object({ kind: z.literal("backup"), job: z.string() }),
  z.object({ kind: z.literal("check"), repo: z.string() }),
  z.object({ kind: z.literal("restore_test"), repo: z.string() }),
  z.object({
    kind: z.literal("copy"),
    remote: z.string(),
    source: z.string(),
    to: z.string().optional(),
  }),
]);
export type ScheduleAction = z.infer<typeof ScheduleActionSchema>;

export const WeekdaySchema = z.enum(["mon", "tue", "wed", "thu", "fri", "sat", "sun"]);
export type Weekday = z.infer<typeof WeekdaySchema>;

export const TriggerSchema = z.discriminatedUnion("kind", [
  z.object({ kind: z.literal("daily"), time: z.string() }),
  z.object({ kind: z.literal("weekly"), days: z.array(WeekdaySchema), time: z.string() }),
]);
export type Trigger = z.infer<typeof TriggerSchema>;

export const ScheduleViewSchema = z.object({
  id: z.string(),
  action: ScheduleActionSchema,
  trigger: TriggerSchema,
  run_if_missed: z.boolean(),
  ac_only: z.boolean(),
  network_only: z.boolean(),
  enabled: z.boolean(),
  created_at: z.string(),
  last_run: z
    .object({
      at: z.string(),
      ok: z.boolean(),
      message: z.string(),
      seconds: z.number(),
      origin: z.enum(["agendador", "manual"]),
    })
    .optional(),
  task: z.string(),
  action_label: z.string(),
  trigger_label: z.string(),
  next_run: z.string().nullable(),
  registered: z.boolean(),
  command: z.string(),
  action_cli: z.string(),
});
export type ScheduleView = z.infer<typeof ScheduleViewSchema>;

export const ScheduleInfoSchema = z.object({
  scheduler: z.object({ kind: z.string(), label: z.string(), location: z.string() }),
  axp: z.string(),
  axp_found: z.boolean(),
  total: z.number(),
  enabled: z.number(),
});
export type ScheduleInfo = z.infer<typeof ScheduleInfoSchema>;

export const ScheduleDoneSchema = z.object({
  schedule: ScheduleViewSchema,
  cli: z.string(),
  warning: z.string().optional(),
});

export const ScheduleRunDoneSchema = z.object({
  schedule: z.string(),
  ok: z.boolean(),
  message: z.string(),
  seconds: z.number(),
  origin: z.enum(["agendador", "manual"]),
  started_at: z.string(),
  cli: z.string(),
  warning: z.string().optional(),
});

export const ScheduleRunSchema = z.object({
  id: z.number(),
  schedule: z.string(),
  started_at: z.string(),
  finished_at: z.string(),
  seconds: z.number(),
  origin: z.string(),
  ok: z.boolean(),
  message: z.string(),
});
export type ScheduleRun = z.infer<typeof ScheduleRunSchema>;

export type NewSchedule = {
  id: string | null;
  action: ScheduleAction;
  trigger: Trigger;
  run_if_missed: boolean | null;
  ac_only: boolean | null;
  network_only: boolean | null;
};
export type ScheduleUpdate = {
  id: string;
  trigger?: Trigger | null;
  run_if_missed?: boolean | null;
  ac_only?: boolean | null;
  network_only?: boolean | null;
  enabled?: boolean | null;
};

/* ------------------------------ ajustes (spec 007) ------------------------------ */

export const SecretModeSchema = z.enum(["windows", "file"]);
export type SecretMode = z.infer<typeof SecretModeSchema>;
export const SchedulerModeSchema = z.enum(["windows", "folder"]);
export type SchedulerMode = z.infer<typeof SchedulerModeSchema>;

const modeView = <T extends z.ZodType>(mode: T) =>
  z.object({
    configured: mode.nullable(),
    automatic: mode,
    effective: mode,
    label: z.string(),
  });

export const SettingsViewSchema = z.object({
  home: HomeInfoSchema,
  dev: z.boolean(),
  secrets: modeView(SecretModeSchema),
  scheduler: modeView(SchedulerModeSchema),
  axp: z.object({
    configured: z.string().nullable(),
    detected: z.string(),
    effective: z.string(),
    found: z.boolean(),
  }),
  debug: z.boolean().default(false),
  logs_dir: z.string().default(""),
  theme: z.enum(["dark", "light", "system"]).default("dark"),
  language: z.enum(["pt-BR", "en"]).default("pt-BR"),
});
export type SettingsView = z.infer<typeof SettingsViewSchema>;

/** `null`/ausente = não mexe; "auto" = volta ao automático. */
export type SettingsUpdate = {
  secrets?: SecretMode | "auto";
  scheduler?: SchedulerMode | "auto";
  axp_path?: string;
  debug?: boolean;
  theme?: "dark" | "light" | "system";
  language?: "pt-BR" | "en";
};

/* ------------------------------ ferramentas (spec 008) ------------------------------ */

export const ToolSchema = z.object({
  id: z.string(),
  label: z.string(),
  purpose: z.string(),
  version: z.string().optional(),
  install: z.string(),
  url: z.string(),
  needed_for: z.string(),
});
export type Tool = z.infer<typeof ToolSchema>;
export const ToolsInfoSchema = z.object({ tools: z.array(ToolSchema), missing: z.number() });
export type ToolsInfo = z.infer<typeof ToolsInfoSchema>;

/* ------------------------- ações da tela do projeto (spec 009) ------------------------- */

const withCli = { cli: z.string(), warning: z.string().optional() };

export const IntegrityReportSchema = z.object({
  lfs_url: z.string().nullable(),
  objects: z.number(),
  bytes: z.number(),
  local_present: z.number(),
  local_missing: z.number(),
  sha_checked: z.boolean(),
  corrupt: z.number(),
  store_checked: z.boolean(),
  store_missing: z.number(),
  lost: z.number(),
  pointer_problems: z.number(),
  not_checked_out: z.number(),
  problems: z.array(z.string()),
  notes: z.array(z.string()),
  ok: z.boolean(),
  summary: z.string(),
});
export type IntegrityReport = z.infer<typeof IntegrityReportSchema>;
export const IntegrityDoneSchema = IntegrityReportSchema.extend(withCli);
export type IntegrityDone = z.infer<typeof IntegrityDoneSchema>;

export const CodeStatusSchema = z.object({
  branch: z.string().optional(),
  upstream: z.string().optional(),
  ahead: z.number().optional(),
  behind: z.number().optional(),
  changed_files: z.number(),
  message: z.string(),
});
export const SyncPlanSchema = z.object({
  lfs_url: z.string(),
  local_objects: z.number(),
  to_push: z.number().optional(),
  to_push_bytes: z.number().optional(),
  code: CodeStatusSchema,
  steps: z.array(z.string()),
});
export type SyncPlan = z.infer<typeof SyncPlanSchema>;
export const SyncDoneSchema = z.object({
  plan: SyncPlanSchema,
  pushed: z.number(),
  verified: z.boolean(),
  message: z.string(),
  ...withCli,
});
export type SyncDone = z.infer<typeof SyncDoneSchema>;

export const CommitSchema = z.object({
  hash: z.string(),
  short: z.string(),
  date: z.string(),
  author: z.string(),
  subject: z.string(),
  refs: z.string(),
});
export type Commit = z.infer<typeof CommitSchema>;
export const ProjectHistorySchema = z.object({
  git_repo: z.boolean(),
  commits: z.array(CommitSchema),
  activity: z.array(CoreActivitySchema),
});
export type ProjectHistory = z.infer<typeof ProjectHistorySchema>;

export const VersionRestoreDoneSchema = z.object({
  dest: z.string(),
  commit: z.string(),
  objects: z.number(),
  bytes: z.number(),
  steps: z.array(z.string()),
  ...withCli,
});
export type VersionRestoreDone = z.infer<typeof VersionRestoreDoneSchema>;

/* ------------------------- exportar e importar (spec 010, D-045) ------------------------- */

const CountsSchema = z.object({
  projects: z.number(),
  backends: z.number(),
  remotes: z.number(),
  repos: z.number(),
  jobs: z.number(),
  schedules: z.number(),
});

export const ManifestSchema = z.object({
  format: z.number(),
  app_version: z.string(),
  created_at: z.string(),
  machine: z.string().optional(),
  config_version: z.number(),
  counts: CountsSchema,
  has_history: z.boolean(),
  has_secrets: z.boolean(),
});

export const ExportedSchema = z.object({
  file: z.string(),
  bytes: z.number(),
  manifest: ManifestSchema,
  warnings: z.array(z.string()),
  cli: z.string(),
});
export type Exported = z.infer<typeof ExportedSchema>;

const HistoryCountsSchema = z.object({
  activity: z.number(),
  transfers: z.number(),
  schedule_runs: z.number(),
});
export type HistoryCounts = z.infer<typeof HistoryCountsSchema>;

export const ImportPreviewSchema = z.object({
  file: z.string(),
  manifest: ManifestSchema,
  sections: z.array(
    z.object({
      section: z.enum(["projects", "backends", "remotes", "repos", "jobs", "schedules"]),
      items: z.array(
        z.object({
          id: z.string(),
          state: z.enum(["new", "same", "different", "blocked"]),
          action: z.enum(["add", "keep", "replace", "skip"]),
          note: z.string().optional(),
        }),
      ),
    }),
  ),
  history: HistoryCountsSchema.optional(),
  secrets: z.object({ restic: z.array(z.string()), rclone: z.array(z.string()) }).optional(),
  warnings: z.array(z.string()),
  cli: z.string(),
});
export type ImportPreview = z.infer<typeof ImportPreviewSchema>;

export const ImportedSchema = z.object({
  preview: ImportPreviewSchema,
  added: z.number(),
  replaced: z.number(),
  history: HistoryCountsSchema.optional(),
  passwords: z.number(),
  rclone_remotes: z.number(),
  safety_backup: z.string(),
  warnings: z.array(z.string()),
});
export type Imported = z.infer<typeof ImportedSchema>;
