/**
 * Diálogos no centro da tela (B-008): confirmação antes de ações destrutivas ou longas e
 * resultado de operações demoradas (sucesso, aviso ou erro, com "Ver log"). Chamados de
 * qualquer lugar com `confirmDialog(...)` e `resultDialog(...)`; o `DialogHost` (no AppShell)
 * desenha o que estiver aberto. Avisos curtos continuam em toast.
 */
import * as React from "react";
import { AlertDialog } from "radix-ui";
import { AlertTriangle, CheckCircle2, Info, XCircle } from "lucide-react";
import { Button } from "@/components/ui/button";
import { core, inTauri } from "@/data/api";
import { cn } from "@/lib/utils";
import { latestOp } from "@/data/ops";
import { t } from "@/i18n";

type Tone = "default" | "danger" | "success" | "warning" | "error";

type Confirm = {
  type: "confirm";
  title: string;
  description?: React.ReactNode;
  confirmLabel: string;
  cancelLabel?: string;
  tone?: Tone;
  resolve: (ok: boolean) => void;
};

type Result = {
  type: "result";
  title: string;
  description?: React.ReactNode;
  details?: string[];
  tone: Tone;
  logFile?: string;
  resolve: (ok: boolean) => void;
};

type Pending = Confirm | Result;

let queue: Pending[] = [];
const listeners = new Set<() => void>();
const notify = () => listeners.forEach((l) => l());

/** Pergunta antes de agir. Resolve `true` só se o usuário confirmar. */
export function confirmDialog(opts: Omit<Confirm, "type" | "resolve">): Promise<boolean> {
  return new Promise((resolve) => {
    queue = [...queue, { ...opts, type: "confirm", resolve }];
    notify();
  });
}

/** Mostra o resultado de uma operação demorada. */
export function resultDialog(opts: Omit<Result, "type" | "resolve">): Promise<boolean> {
  return new Promise((resolve) => {
    queue = [...queue, { ...opts, type: "result", resolve }];
    notify();
  });
}

const ICON: Record<Tone, React.ReactNode> = {
  default: <Info className="size-6 text-ax-link" aria-hidden />,
  danger: <AlertTriangle className="size-6 text-pill-bad" aria-hidden />,
  warning: <AlertTriangle className="size-6 text-ax-warn" aria-hidden />,
  success: <CheckCircle2 className="size-6 text-ax-accent" aria-hidden />,
  error: <XCircle className="size-6 text-pill-bad" aria-hidden />,
};

export function DialogHost() {
  const current = React.useSyncExternalStore(
    (l) => {
      listeners.add(l);
      return () => listeners.delete(l);
    },
    () => queue[0],
  );
  const close = (ok: boolean) => {
    if (!current) return;
    queue = queue.slice(1);
    notify();
    current.resolve(ok);
  };
  const tone = current?.tone ?? "default";
  return (
    <AlertDialog.Root open={!!current} onOpenChange={(open) => !open && close(false)}>
      <AlertDialog.Portal>
        <AlertDialog.Overlay className="fixed inset-0 z-50 bg-black/60 backdrop-blur-[2px]" />
        <AlertDialog.Content
          className={cn(
            "fixed top-1/2 left-1/2 z-50 flex w-[min(520px,calc(100vw-48px))] -translate-x-1/2 -translate-y-1/2 flex-col gap-4 rounded-2xl border bg-ax-card p-6 shadow-2xl outline-none",
            tone === "danger" || tone === "error"
              ? "border-pill-bad/50"
              : tone === "warning"
                ? "border-ax-warn-line"
                : "border-ax-line",
          )}
          onEscapeKeyDown={() => close(false)}
        >
          {current ? (
            <>
              <div className="flex items-start gap-3">
                <div className="mt-0.5 flex-none">{ICON[tone]}</div>
                <div className="flex min-w-0 flex-col gap-1.5">
                  <AlertDialog.Title className="m-0 text-[17px] font-semibold">
                    {current.title}
                  </AlertDialog.Title>
                  {current.description ? (
                    <AlertDialog.Description asChild>
                      <div className="text-sm leading-relaxed text-ax-text-2">
                        {current.description}
                      </div>
                    </AlertDialog.Description>
                  ) : (
                    <AlertDialog.Description className="sr-only">{current.title}</AlertDialog.Description>
                  )}
                </div>
              </div>
              {current.type === "result" && current.details?.length ? (
                <ul className="m-0 max-h-56 list-none overflow-auto rounded-lg bg-ax-field p-3 font-mono text-[12px] leading-relaxed text-ax-text-code">
                  {current.details.map((d, i) => (
                    <li key={i} className="[overflow-wrap:anywhere]">
                      {d}
                    </li>
                  ))}
                </ul>
              ) : null}
              <div className="flex flex-wrap justify-end gap-2">
                {current.type === "confirm" ? (
                  <>
                    <AlertDialog.Cancel asChild>
                      <Button variant="outline" onClick={() => close(false)}>
                        {current.cancelLabel ?? t("Cancelar")}
                      </Button>
                    </AlertDialog.Cancel>
                    <AlertDialog.Action asChild>
                      <Button
                        className={cn(
                          current.tone === "danger" &&
                            "border-pill-bad bg-pill-bad-bg text-pill-bad hover:bg-pill-bad-bg/80",
                        )}
                        onClick={() => close(true)}
                      >
                        {current.confirmLabel}
                      </Button>
                    </AlertDialog.Action>
                  </>
                ) : (
                  <>
                    {current.logFile && inTauri ? (
                      <Button
                        variant="outline"
                        onClick={() => void core.logsOpen(current.logFile).catch(() => {})}
                      >
                        {t("Ver log")}
                      </Button>
                    ) : null}
                    <AlertDialog.Action asChild>
                      <Button onClick={() => close(true)}>OK</Button>
                    </AlertDialog.Action>
                  </>
                )}
              </div>
            </>
          ) : null}
        </AlertDialog.Content>
      </AlertDialog.Portal>
    </AlertDialog.Root>
  );
}

/** Erro de uma operação demorada: diálogo com a mensagem e "Ver log" da última do tipo. */
export function failDialog(title: string, e: unknown, kind?: string) {
  const msg =
    e instanceof Error
      ? e.message
      : typeof e === "object" && e && "message" in e
        ? String((e as { message: unknown }).message)
        : String(e);
  return resultDialog({
    tone: "error",
    title,
    description: msg,
    logFile: kind ? latestOp(kind)?.logFile : undefined,
  });
}
