/**
 * Operações demoradas em andamento e concluídas nesta sessão (B-008, D-042).
 *
 * O núcleo emite `op-event` (início, fase, progresso, log, fim); aqui viram um estado que o
 * painel de atividade e os painéis de cada tela leem com `useOps`/`useLatestOp`. A velocidade e
 * o tempo restante saem das últimas amostras de bytes (ou itens) da fase atual.
 */
import { useSyncExternalStore } from "react";
import { appLog, inTauri, onOpEvent, type OpEvent } from "./api";
import { locale } from "@/i18n";

export type OpLog = { t: number; level: NonNullable<OpEvent["level"]>; line: string };
export type OpPhase = { key: string; label: string; startedAt: number; endedAt?: number };

export type Op = {
  id: string;
  /** Tipo da operação ("lfs-use", "check"...): o id sem o número. */
  kind: string;
  title: string;
  status: "running" | "ok" | "error";
  startedAt: number;
  endedAt?: number;
  phase: string;
  label: string;
  done: number;
  total: number;
  bytesDone: number;
  bytesTotal: number;
  /** Bytes (ou itens, sem bytes) por segundo na fase atual. */
  rate: number;
  /** Segundos que faltam na fase atual, quando dá para estimar. */
  eta: number | null;
  phases: OpPhase[];
  logs: OpLog[];
  logFile?: string;
  message?: string;
};

const MAX_LOGS = 2000;
const MAX_OPS = 30;

let ops: Op[] = [];
const listeners = new Set<() => void>();
const samples = new Map<string, { t: number; v: number }[]>();

function notify() {
  for (const l of listeners) l();
}

function kindOf(id: string) {
  return id.replace(/-\d+$/, "");
}

function measure(op: Op): Pick<Op, "rate" | "eta"> {
  const useBytes = op.bytesTotal > 0;
  const v = useBytes ? op.bytesDone : op.done;
  const total = useBytes ? op.bytesTotal : op.total;
  const now = Date.now();
  const list = samples.get(op.id) ?? [];
  list.push({ t: now, v });
  while (list.length > 2 && now - list[0].t > 15_000) list.shift();
  samples.set(op.id, list);
  const first = list[0];
  const dt = (now - first.t) / 1000;
  const rate = dt >= 1 ? Math.max(0, (v - first.v) / dt) : op.rate;
  const eta = total > 0 && rate > 0 ? Math.max(0, (total - v) / rate) : null;
  return { rate, eta };
}

export function applyOpEvent(e: OpEvent) {
  const now = Date.now();
  let op = ops.find((o) => o.id === e.id);
  if (!op) {
    op = {
      id: e.id,
      kind: kindOf(e.id),
      title: e.title,
      status: "running",
      startedAt: now - e.elapsed_ms,
      phase: "",
      label: "",
      done: 0,
      total: 0,
      bytesDone: 0,
      bytesTotal: 0,
      rate: 0,
      eta: null,
      phases: [],
      logs: [],
      logFile: e.log_file,
    };
    ops = [op, ...ops].slice(0, MAX_OPS);
  }
  const next: Op = { ...op, logFile: e.log_file ?? op.logFile };
  if (e.kind === "phase") {
    const phases = next.phases.map((p) => (p.endedAt ? p : { ...p, endedAt: now }));
    phases.push({ key: e.phase, label: e.label, startedAt: now });
    next.phases = phases;
    samples.delete(e.id);
    next.rate = 0;
    next.eta = null;
  }
  if (e.kind !== "log") {
    next.phase = e.phase;
    next.label = e.label;
    next.done = e.done;
    next.total = e.total;
    next.bytesDone = e.bytes_done;
    next.bytesTotal = e.bytes_total;
  }
  if (e.kind === "progress") Object.assign(next, measure(next));
  if (e.line && (e.kind === "log" || e.kind === "end")) {
    next.logs = [...next.logs, { t: now, level: e.level ?? "info", line: e.line }].slice(-MAX_LOGS);
  }
  if (e.kind === "start") appLog("info", `operação começou: ${e.title}`);
  if (e.kind === "end") {
    const secs = Math.round((now - next.startedAt) / 1000);
    appLog(
      e.ok ? "info" : "error",
      `operação ${e.ok ? "concluída" : "falhou"}: ${e.title} (${secs} s)${e.ok ? "" : ` · ${e.line ?? ""}`}${e.log_file ? ` · log ${e.log_file}` : ""}`,
    );
    next.status = e.ok ? "ok" : "error";
    next.endedAt = now;
    next.message = e.line;
    next.eta = null;
    next.phases = next.phases.map((p) => (p.endedAt ? p : { ...p, endedAt: now }));
    samples.delete(e.id);
  }
  ops = ops.map((o) => (o.id === e.id ? next : o));
  notify();
}

export function clearFinishedOps() {
  ops = ops.filter((o) => o.status === "running");
  notify();
}

let started = false;
/** Começa a ouvir os eventos do app (uma vez, no AppShell). */
export function startOpListener() {
  if (started) return;
  started = true;
  void onOpEvent(applyOpEvent);
  // Falhas da própria interface também vão para o registro do dia.
  window.addEventListener("error", (ev) =>
    appLog("error", `tela: ${ev.message} (${ev.filename}:${ev.lineno})`),
  );
  window.addEventListener("unhandledrejection", (ev) =>
    appLog("error", `tela: promessa sem tratamento: ${String(ev.reason?.message ?? ev.reason)}`),
  );
  window.addEventListener("hashchange", () =>
    appLog("info", `tela: ${location.hash.replace(/^#/, "") || "/"}`),
  );
  if (!inTauri) {
    // No navegador (exemplo), `window.axpDemoOp()` simula uma migração para ver o painel.
    (window as unknown as { axpDemoOp: () => void }).axpDemoOp = demoOp;
  }
}

function subscribe(l: () => void) {
  listeners.add(l);
  return () => listeners.delete(l);
}

export function useOps(): Op[] {
  return useSyncExternalStore(subscribe, () => ops);
}

/** Fora de componentes: a operação mais recente de um tipo. */
export function latestOp(kind: string): Op | undefined {
  return ops.find((o) => o.kind === kind);
}

/** A operação mais recente de um tipo ("lfs-use", "check"...), se houver. */
export function useLatestOp(kind: string): Op | undefined {
  const all = useOps();
  return all.find((o) => o.kind === kind);
}

export function secondsText(s: number): string {
  if (s < 60) return `${Math.max(1, Math.round(s))} s`;
  if (s < 3600) return `${Math.floor(s / 60)} min ${String(Math.round(s % 60)).padStart(2, "0")} s`;
  return `${Math.floor(s / 3600)} h ${String(Math.round((s % 3600) / 60)).padStart(2, "0")} min`;
}

/** Texto do log inteiro, para copiar. */
export function logText(op: Op): string {
  const head = `${op.title}\n`;
  return (
    head +
    op.logs
      .map((l) => {
        const when = new Date(l.t).toLocaleTimeString(locale());
        const tag = l.level === "info" ? "" : `${l.level.toUpperCase()} `;
        return `${when} ${tag}${l.line}`;
      })
      .join("\n")
  );
}

/* Simulação para o modo exemplo (navegador). */
function demoOp() {
  const id = `lfs-use-${Date.now()}`;
  const send = (e: Partial<OpEvent>) =>
    applyOpEvent({
      id,
      title: "Migrar o LFS de meujogo para casa",
      kind: "progress",
      phase: "",
      label: "",
      done: 0,
      total: 0,
      bytes_done: 0,
      bytes_total: 0,
      elapsed_ms: 0,
      ...e,
    } as OpEvent);
  const n = 400;
  const bytes = 6 * 1024 ** 3;
  send({ kind: "start", log_file: "X:\\AxChemyDados\\logs\\2026-01-01_120000_lfs-use-1.log" });
  send({ kind: "phase", phase: "listar", label: "Listar os objetos LFS do histórico" });
  send({ kind: "log", line: "$ git lfs ls-files --all --long", level: "info" });
  let i = 0;
  setTimeout(() => {
    send({ kind: "phase", phase: "conferir_local", label: "Conferir o SHA-256 na pasta", total: n, bytes_total: bytes });
    const t = setInterval(() => {
      i += 20;
      send({
        kind: "progress",
        phase: "conferir_local",
        label: "Conferir o SHA-256 na pasta",
        total: n,
        bytes_total: bytes,
        done: Math.min(i, n),
        bytes_done: Math.min(bytes, (bytes * i) / n),
      });
      if (i >= n) {
        clearInterval(t);
        send({ kind: "log", line: "git terminou com erro (3,2 s)", level: "warn" });
        send({ kind: "end", ok: true, line: "concluído em 12 s", level: "info" });
      }
    }, 400);
  }, 800);
}
