/**
 * Apoio à tela Agendamentos (spec 006): rótulos, estados e exemplos para o navegador.
 */
import type {
  NewSchedule,
  ScheduleAction,
  ScheduleInfo,
  ScheduleRun,
  ScheduleView,
  Status,
  Trigger,
  Weekday,
} from "./schemas";
import { whenText } from "./backups";
import { getLang, t } from "@/i18n";

export const WEEKDAYS: { id: Weekday; label: string }[] = [
  { id: "mon", label: "seg" },
  { id: "tue", label: "ter" },
  { id: "wed", label: "qua" },
  { id: "thu", label: "qui" },
  { id: "fri", label: "sex" },
  { id: "sat", label: "sáb" },
  { id: "sun", label: "dom" },
];

export const ACTION_KINDS: { id: ScheduleAction["kind"]; label: string }[] = [
  { id: "backup", label: "Rodar um trabalho de backup" },
  { id: "check", label: "Verificar um repositório" },
  { id: "restore_test", label: "Teste de restauração" },
  { id: "copy", label: "Copiar uma pasta para um remote" },
];

/** "2026-12-16T03:00" → "16/12 03:00" (hora local; "12/16 03:00" em inglês). */
export function nextText(next: string | null): string {
  if (!next) return t("desligado");
  const [d, time] = next.split("T");
  const [, m, day] = d.split("-");
  return getLang() === "en" ? `${m}/${day} ${time}` : `${day}/${m} ${time}`;
}

export function schedulePill(s: ScheduleView): Status {
  if (!s.enabled) return { label: t("Desligado"), tone: "mut" };
  if (!s.registered) return { label: t("Tarefa ausente"), tone: "bad" };
  if (!s.last_run) return { label: t("Aguardando"), tone: "warn" };
  return s.last_run.ok ? { label: "OK", tone: "ok" } : { label: t("Falhou"), tone: "bad" };
}

export function lastRunText(s: ScheduleView): string {
  if (!s.last_run) return t("nunca rodou");
  const r = s.last_run;
  return `${whenText(r.at)} · ${r.origin === "agendador" ? t("pelo agendador") : t("manual")} · ${r.message}`;
}

export function scheduleAlerts(list: ScheduleView[]) {
  return list
    .filter((s) => s.enabled && (!s.registered || (s.last_run && !s.last_run.ok)))
    .map((s) => ({
      id: `schedule-${s.id}`,
      title: !s.registered
        ? t("A tarefa do agendamento {id} não está no agendador.", { id: s.id })
        : t("A última execução agendada de {action} falhou.", { action: s.action_label }),
      detail: !s.registered
        ? t("Salve o agendamento de novo para gravar a tarefa.")
        : (s.last_run?.message ?? ""),
      action: { label: t("Abrir agendamentos"), to: "/agendamentos" },
    }));
}

function triggerArgs(t: Trigger): string {
  return t.kind === "daily"
    ? `--daily ${t.time}`
    : `--weekly ${t.days.join(",") || "<dias>"} --at ${t.time}`;
}

/** Versão local do comando `axp schedule add`, usada só fora do app. */
export function exampleScheduleCommand(n: NewSchedule): string {
  const a = n.action;
  let cmd = "axp schedule add ";
  if (a.kind === "backup") cmd += `--backup ${a.job || "<trabalho>"}`;
  else if (a.kind === "check") cmd += `--check ${a.repo || "<repo>"}`;
  else if (a.kind === "restore_test") cmd += `--restore-test ${a.repo || "<repo>"}`;
  else cmd += `--copy "${a.source || "<pasta>"}" --remote ${a.remote || "<remote>"}`;
  cmd += ` ${triggerArgs(n.trigger)}`;
  if (n.ac_only) cmd += " --ac-only true";
  if (n.run_if_missed === false) cmd += " --run-if-missed false";
  if (n.network_only === false) cmd += " --network-only false";
  return cmd;
}

/* ------------------------- exemplos (navegador) ------------------------- */

export const exampleScheduleInfo: ScheduleInfo = {
  scheduler: { kind: "windows", label: "Agendador de Tarefas do Windows", location: "\\AxChemy\\" },
  axp: "X:\\Apps\\AxChemy\\axp.exe",
  axp_found: true,
  total: 2,
  enabled: 2,
};

export const exampleSchedules: ScheduleView[] = [
  {
    id: "bk-lfs-casa",
    action: { kind: "backup", job: "lfs-casa" },
    trigger: { kind: "daily", time: "03:00" },
    run_if_missed: true,
    ac_only: false,
    network_only: true,
    enabled: true,
    created_at: "2026-12-01T12:00:00Z",
    last_run: {
      at: "2026-12-15T06:00:04Z",
      ok: true,
      message: "snapshot 4b17e528 · 3.895 arquivos (12 novos, 3 alterados) · 212,0 MB enviados",
      seconds: 184,
      origin: "agendador",
    },
    task: "\\AxChemy\\bk-lfs-casa",
    action_label: "Backup · lfs-casa",
    trigger_label: "todo dia às 03:00",
    next_run: "2026-12-17T03:00",
    registered: true,
    command: '"X:\\Apps\\AxChemy\\axp.exe" schedule exec bk-lfs-casa',
    action_cli: "axp backup run lfs-casa",
  },
  {
    id: "check-drive-restic",
    action: { kind: "check", repo: "drive-restic" },
    trigger: { kind: "weekly", days: ["sun"], time: "05:00" },
    run_if_missed: true,
    ac_only: true,
    network_only: true,
    enabled: true,
    created_at: "2026-12-01T12:00:00Z",
    task: "\\AxChemy\\check-drive-restic",
    action_label: "Verificação · drive-restic",
    trigger_label: "dom às 05:00",
    next_run: "2026-12-20T05:00",
    registered: true,
    command: '"X:\\Apps\\AxChemy\\axp.exe" schedule exec check-drive-restic',
    action_cli: "axp backup check drive-restic",
  },
];

export const exampleScheduleRuns: ScheduleRun[] = [
  {
    id: 1,
    schedule: "bk-lfs-casa",
    started_at: "2026-12-15T06:00:04Z",
    finished_at: "2026-12-15T06:03:08Z",
    seconds: 184,
    origin: "agendador",
    ok: true,
    message: "snapshot 4b17e528 · 3.895 arquivos (12 novos, 3 alterados) · 212,0 MB enviados",
  },
];
