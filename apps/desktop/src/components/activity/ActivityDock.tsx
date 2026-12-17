/**
 * Painel de atividade (B-008): toda operação demorada aparece aqui com a fase atual, barra de
 * progresso, contagem, velocidade, tempo restante e o log ao vivo, com copiar e "Abrir log".
 * Fica no canto inferior direito; abre sozinho quando uma operação começa.
 */
import * as React from "react";
import { Activity, Check, ChevronDown, ChevronUp, Copy, FileText, X } from "lucide-react";
import { toast } from "sonner";
import { core, inTauri } from "@/data/api";
import { humanBytes } from "@/data/lfs";
import { clearFinishedOps, logText, secondsText, useOps, type Op } from "@/data/ops";
import { Button } from "@/components/ui/button";
import { Spinner } from "@/components/common";
import { cn } from "@/lib/utils";
import { locale, num, t } from "@/i18n";

/** Barra de progresso; sem total, uma faixa que corre (indeterminada). */
export function ProgressBar({ op, className }: { op: Op; className?: string }) {
  const pct =
    op.bytesTotal > 0
      ? (op.bytesDone / op.bytesTotal) * 100
      : op.total > 0
        ? (op.done / op.total) * 100
        : null;
  const done = op.status !== "running";
  return (
    <div
      role="progressbar"
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={pct === null ? undefined : Math.round(pct)}
      aria-label={op.label || op.title}
      className={cn("relative h-2 overflow-hidden rounded-full bg-ax-control", className)}
    >
      {done ? (
        <div
          className={cn(
            "h-full w-full",
            op.status === "ok" ? "bg-ax-accent" : "bg-pill-bad",
          )}
        />
      ) : pct === null ? (
        <div className="ax-indeterminate absolute inset-y-0 w-1/3 rounded-full bg-ax-accent" />
      ) : (
        <div
          className="h-full rounded-full bg-ax-accent transition-[width] duration-300"
          style={{ width: `${Math.min(100, pct)}%` }}
        />
      )}
    </div>
  );
}

/** "1.234 de 12.864 · 9,5 GB de 31,7 GB · 46 MB/s · faltam ~8 min". */
export function progressText(op: Op): string {
  const parts: string[] = [];
  if (op.total > 0)
    parts.push(t("{done} de {total}", { done: num(op.done), total: num(op.total) }));
  else if (op.done > 0) parts.push(num(op.done));
  if (op.bytesTotal > 0)
    parts.push(t("{done} de {total}", { done: humanBytes(op.bytesDone), total: humanBytes(op.bytesTotal) }));
  if (op.status === "running" && op.rate > 0)
    parts.push(op.bytesTotal > 0 ? `${humanBytes(op.rate)}/s` : `${op.rate.toFixed(1)}/s`);
  if (op.status === "running" && op.eta !== null && op.eta > 1)
    parts.push(t("faltam ~{time}", { time: secondsText(op.eta) }));
  return parts.join(" · ");
}

function Elapsed({ op }: { op: Op }) {
  const [, tick] = React.useState(0);
  React.useEffect(() => {
    if (op.status !== "running") return;
    const timer = setInterval(() => tick((n) => n + 1), 1000);
    return () => clearInterval(timer);
  }, [op.status]);
  const end = op.endedAt ?? Date.now();
  return <>{secondsText((end - op.startedAt) / 1000)}</>;
}

async function copyLog(op: Op) {
  try {
    await navigator.clipboard.writeText(logText(op));
    toast.success(t("Log copiado"));
  } catch {
    toast.error(t("Não foi possível copiar o log"));
  }
}

function LogView({ op }: { op: Op }) {
  const ref = React.useRef<HTMLDivElement>(null);
  const [stick, setStick] = React.useState(true);
  React.useEffect(() => {
    if (stick && ref.current) ref.current.scrollTop = ref.current.scrollHeight;
  }, [op.logs.length, stick]);
  return (
    <div
      ref={ref}
      onScroll={(e) => {
        const el = e.currentTarget;
        setStick(el.scrollHeight - el.scrollTop - el.clientHeight < 24);
      }}
      className="max-h-56 overflow-auto rounded-lg bg-ax-field p-2.5 font-mono text-[11.5px] leading-relaxed"
      aria-live="off"
    >
      {op.logs.length === 0 ? (
        <div className="text-ax-faint">{t("Sem linhas de log ainda.")}</div>
      ) : (
        op.logs.map((l, i) => (
          <div
            key={i}
            className={cn(
              "whitespace-pre-wrap [overflow-wrap:anywhere]",
              l.level === "error"
                ? "text-pill-bad"
                : l.level === "warn"
                  ? "text-ax-warn"
                  : l.level === "debug"
                    ? "text-ax-faint"
                    : "text-ax-text-code",
            )}
          >
            <span className="text-ax-faint">{new Date(l.t).toLocaleTimeString(locale())} </span>
            {l.line}
          </div>
        ))
      )}
    </div>
  );
}

/** Uma operação: título, fase, barra, números; com `expanded`, fases e log. */
export function OpCard({
  op,
  defaultOpen = false,
  className,
}: {
  op: Op;
  defaultOpen?: boolean;
  className?: string;
}) {
  const [open, setOpen] = React.useState(defaultOpen);
  const stats = progressText(op);
  return (
    <div className={cn("flex flex-col gap-2 rounded-xl border border-ax-line bg-ax-card p-3", className)}>
      <div className="flex items-start gap-2">
        <div className="mt-0.5 flex-none">
          {op.status === "running" ? (
            <Spinner className="text-ax-accent" />
          ) : op.status === "ok" ? (
            <Check className="size-4 text-ax-accent" aria-hidden />
          ) : (
            <X className="size-4 text-pill-bad" aria-hidden />
          )}
        </div>
        <div className="min-w-0 flex-1">
          <div className="text-sm font-semibold [overflow-wrap:anywhere]">{op.title}</div>
          <div className="text-[12.5px] text-ax-text-2">
            {op.status === "running"
              ? op.label || t("Começando…")
              : op.status === "ok"
                ? t("Concluído")
                : t("Falhou")}{" "}
            · <Elapsed op={op} />
          </div>
        </div>
        <button
          type="button"
          className="cursor-pointer rounded-md border-0 bg-transparent p-1 text-ax-text-2 hover:bg-ax-hover hover:text-ax-text"
          aria-label={open ? t("Esconder detalhes") : t("Mostrar detalhes e log")}
          aria-expanded={open}
          onClick={() => setOpen((v) => !v)}
        >
          {open ? <ChevronUp className="size-4" /> : <ChevronDown className="size-4" />}
        </button>
      </div>
      <ProgressBar op={op} />
      {stats ? <div className="text-[12px] text-ax-text-2 tabular-nums">{stats}</div> : null}
      {op.status === "error" && op.message ? (
        <div className="text-[12.5px] text-pill-bad [overflow-wrap:anywhere]">{op.message}</div>
      ) : null}
      {open ? (
        <div className="flex flex-col gap-2">
          {op.phases.length ? (
            <ol className="m-0 flex list-none flex-col gap-1 p-0 text-[12.5px]">
              {op.phases.map((p, i) => {
                const current = !p.endedAt && op.status === "running";
                const failed = op.status === "error" && i === op.phases.length - 1;
                return (
                  <li key={i} className="flex items-center gap-2">
                    {current ? (
                      <Spinner className="size-3 text-ax-accent" />
                    ) : failed ? (
                      <X className="size-3.5 text-pill-bad" aria-hidden />
                    ) : (
                      <Check className="size-3.5 text-ax-accent" aria-hidden />
                    )}
                    <span className={current ? "text-ax-text" : "text-ax-text-2"}>{p.label}</span>
                    <span className="ml-auto text-ax-faint tabular-nums">
                      {secondsText(((p.endedAt ?? Date.now()) - p.startedAt) / 1000)}
                    </span>
                  </li>
                );
              })}
            </ol>
          ) : null}
          <LogView op={op} />
          <div className="flex flex-wrap gap-2">
            <Button variant="outline" size="sm" onClick={() => void copyLog(op)}>
              <Copy className="size-3.5" aria-hidden /> {t("Copiar log")}
            </Button>
            {op.logFile && inTauri ? (
              <Button
                variant="outline"
                size="sm"
                title={op.logFile}
                onClick={() =>
                  void core
                    .logsOpen(op.logFile)
                    .catch((e) => toast.error(t("Não foi possível abrir o log"), { description: String(e) }))
                }
              >
                <FileText className="size-3.5" aria-hidden /> {t("Abrir arquivo de log")}
              </Button>
            ) : null}
          </div>
        </div>
      ) : null}
    </div>
  );
}

export function ActivityDock() {
  const ops = useOps();
  const running = ops.filter((o) => o.status === "running").length;
  const [open, setOpen] = React.useState(false);
  const seen = React.useRef(new Set<string>());
  // Abre sozinho quando começa uma operação nova.
  React.useEffect(() => {
    for (const o of ops) {
      if (!seen.current.has(o.id)) {
        seen.current.add(o.id);
        if (o.status === "running") setOpen(true);
      }
    }
  }, [ops]);
  // Quando tudo termina, recolhe sozinho depois de alguns segundos para não cobrir a página,
  // a menos que o mouse esteja em cima (o usuário está lendo).
  const hover = React.useRef(false);
  React.useEffect(() => {
    if (!open || running > 0) return;
    const timer = setTimeout(() => {
      if (!hover.current) setOpen(false);
    }, 8000);
    return () => clearTimeout(timer);
  }, [open, running]);
  if (!ops.length) return null;
  return (
    <div className="pointer-events-none fixed right-5 bottom-5 z-40 flex w-[400px] max-w-[calc(100vw-40px)] flex-col items-end gap-2">
      {open ? (
        <div
          onMouseEnter={() => (hover.current = true)}
          onMouseLeave={() => (hover.current = false)}
          className="pointer-events-auto flex max-h-[70vh] w-full flex-col gap-2 overflow-auto rounded-2xl border border-ax-line bg-ax-sidebar p-3 shadow-2xl">
          <div className="flex items-center justify-between gap-2 px-1">
            <div className="text-sm font-semibold">{t("Atividade")}</div>
            <div className="flex gap-1">
              {ops.some((o) => o.status !== "running") ? (
                <Button variant="outline" size="sm" onClick={clearFinishedOps}>
                  {t("Limpar concluídas")}
                </Button>
              ) : null}
              <Button variant="outline" size="sm" onClick={() => setOpen(false)}>
                {t("Minimizar")}
              </Button>
            </div>
          </div>
          {ops.map((o, i) => (
            <OpCard key={o.id} op={o} defaultOpen={i === 0 && o.status === "running"} />
          ))}
        </div>
      ) : null}
      <Button
        variant={running ? "default" : "outline"}
        className="pointer-events-auto shadow-lg"
        aria-expanded={open}
        onClick={() => setOpen((v) => !v)}
      >
        {running ? <Spinner /> : <Activity className="size-4" aria-hidden />}
        {running ? t("{n} em andamento", { n: running }) : t("Atividade")}
      </Button>
    </div>
  );
}
