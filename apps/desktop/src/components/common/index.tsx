/**
 * Peças visuais reaproveitadas por todas as telas, fiéis ao design.
 */
import * as React from "react";
import { toast } from "sonner";
import { cn } from "@/lib/utils";
import type { Status, Tone } from "@/data/schemas";
import { Button } from "@/components/ui/button";
import { confirmDialog } from "@/components/common/dialogs";
import { t } from "@/i18n";

const toneClass: Record<Tone, string> = {
  ok: "bg-pill-ok-bg text-pill-ok",
  warn: "bg-pill-warn-bg text-pill-warn",
  bad: "bg-pill-bad-bg text-pill-bad",
  mut: "bg-pill-mut-bg text-pill-mut",
  inf: "bg-pill-inf-bg text-pill-inf",
};

/** Etiqueta arredondada de estado. */
export function Pill({
  tone,
  children,
  className,
}: {
  tone: Tone;
  children: React.ReactNode;
  className?: string;
}) {
  return (
    <span
      className={cn(
        "inline-flex items-center gap-1.5 whitespace-nowrap rounded-full px-2.5 py-[3px] text-xs font-semibold",
        toneClass[tone],
        className,
      )}
    >
      {children}
    </span>
  );
}

export function StatusPill({ status, className }: { status: Status; className?: string }) {
  return (
    <Pill tone={status.tone} className={className}>
      {status.label}
    </Pill>
  );
}

/** Cartão base do design: fundo e borda do tema (--ax-surface, --ax-line), raio 12 px. */
export function Panel({
  className,
  ...props
}: React.ComponentProps<"div">) {
  return (
    <div
      className={cn("min-w-0 rounded-xl border border-ax-line bg-ax-card", className)}
      {...props}
    />
  );
}

/** Rótulo em caixa alta. */
export function Label({
  className,
  ...props
}: React.ComponentProps<"div">) {
  return <div className={cn("ax-label", className)} {...props} />;
}

/** Bloco de código / texto mono com fundo de campo. */
export function CodeBlock({ children, className }: { children: React.ReactNode; className?: string }) {
  return (
    <pre
      className={cn(
        "m-0 whitespace-pre-wrap break-words rounded-lg border border-ax-line bg-ax-field px-4 py-3.5 font-mono text-[12.5px] leading-[1.7] text-ax-text-code [overflow-wrap:anywhere]",
        className,
      )}
    >
      {children}
    </pre>
  );
}

/** Título de seção dentro de um cartão. */
export function SectionTitle({ className, ...props }: React.ComponentProps<"h2">) {
  return <h2 className={cn("m-0 text-[17px] font-semibold", className)} {...props} />;
}

/** Cabeçalho de página: rótulo, título e ações. */
export function PageHeader({
  label,
  title,
  actions,
  breadcrumb,
}: {
  label: string;
  title: string;
  actions?: React.ReactNode;
  breadcrumb?: React.ReactNode;
}) {
  return (
    <>
      {breadcrumb ? <div className="text-[13px] text-ax-faint">{breadcrumb}</div> : null}
      <header className="flex flex-wrap items-end justify-between gap-4">
        <div>
          <Label>{label}</Label>
          <h1 className="mt-1.5 mb-0 text-[30px] font-bold tracking-[-0.01em]">{title}</h1>
        </div>
        {actions ? <div className="flex flex-wrap gap-2.5">{actions}</div> : null}
      </header>
    </>
  );
}

/** Indicador numérico do topo das telas. */
export function StatCard({
  label,
  value,
  hint,
  mono,
  valueClassName,
}: {
  label: string;
  value: React.ReactNode;
  hint?: React.ReactNode;
  mono?: boolean;
  valueClassName?: string;
}) {
  return (
    <Panel className="px-5 py-[18px]">
      <Label>{label}</Label>
      <div className={cn("mt-2 text-[28px] font-bold", valueClassName)}>{value}</div>
      {hint ? (
        <div className={cn("mt-1 text-[13px] text-ax-text-2", mono && "font-mono")}>{hint}</div>
      ) : null}
    </Panel>
  );
}

/** Classe dos controles de formulário (input e select), com foco visível. */
export const controlClass =
  "h-10 w-full min-w-0 rounded-lg border border-ax-control-line bg-ax-field px-3 text-sm text-ax-text outline-none placeholder:text-ax-faint/70 focus-visible:border-ax-accent focus-visible:ring-3 focus-visible:ring-ax-accent/30 disabled:cursor-not-allowed disabled:opacity-55 aria-invalid:border-pill-bad";

/** Rótulo do campo, com "(opcional)" padronizado. */
function FieldLabel({ id, label, optional }: { id: string; label: string; optional?: boolean }) {
  return (
    <label htmlFor={id} className="ax-label">
      {label}
      {optional ? (
        <span className="ml-1 font-normal normal-case tracking-normal text-ax-faint">
          {t("(opcional)")}
        </span>
      ) : null}
    </label>
  );
}

/** Dica cinza ou erro vermelho (acionável) sob o campo. */
function FieldNote({ id, hint, error }: { id: string; hint?: React.ReactNode; error?: string | null }) {
  if (error)
    return (
      <div id={`${id}-note`} role="alert" className="text-xs text-pill-bad">
        {error}
      </div>
    );
  if (!hint) return null;
  return (
    <div id={`${id}-note`} className="text-xs leading-normal text-ax-faint">
      {hint}
    </div>
  );
}

/**
 * Campo rotulado (D-037): placeholder com exemplo, dica curta, erro em vermelho e espaço para
 * um botão ao lado (`children`). Mostre `error` só depois que o usuário mexeu no campo.
 */
export function Field({
  id,
  label,
  value,
  hint,
  error,
  placeholder,
  optional,
  type = "text",
  disabled,
  mono = true,
  onChange,
  onBlur,
  onEnter,
  children,
  className,
}: {
  id: string;
  label: string;
  value: string;
  hint?: React.ReactNode;
  error?: string | null;
  placeholder?: string;
  optional?: boolean;
  type?: "text" | "password" | "number" | "time" | "url";
  disabled?: boolean;
  mono?: boolean;
  onChange?: (value: string) => void;
  onBlur?: () => void;
  onEnter?: () => void;
  children?: React.ReactNode;
  className?: string;
}) {
  return (
    <div className={cn("flex min-w-0 flex-col gap-1.5", className)}>
      <FieldLabel id={id} label={label} optional={optional} />
      <div className="flex gap-2">
        <input
          id={id}
          type={type}
          className={cn(controlClass, mono && "font-mono")}
          placeholder={placeholder}
          disabled={disabled}
          spellCheck={false}
          autoComplete="off"
          aria-invalid={error ? true : undefined}
          aria-describedby={hint || error ? `${id}-note` : undefined}
          defaultValue={onChange ? undefined : value}
          value={onChange ? value : undefined}
          readOnly={!onChange}
          onChange={onChange ? (e) => onChange(e.target.value) : undefined}
          onBlur={onBlur}
          onKeyDown={onEnter ? (e) => e.key === "Enter" && onEnter() : undefined}
        />
        {children}
      </div>
      <FieldNote id={id} hint={hint} error={error} />
    </div>
  );
}

/**
 * Lista de escolha rotulada. Sem opções, mostra `empty` (o que cadastrar antes) no lugar da
 * dica e desabilita o select.
 */
export function SelectField({
  id,
  label,
  value,
  onChange,
  options,
  placeholder,
  hint,
  error,
  empty,
  optional,
  disabled,
  className,
}: {
  id: string;
  label: string;
  value: string;
  onChange: (value: string) => void;
  options: { value: string; label: string }[];
  placeholder?: string | null;
  hint?: React.ReactNode;
  error?: string | null;
  empty?: React.ReactNode;
  optional?: boolean;
  disabled?: boolean;
  className?: string;
}) {
  const none = options.length === 0;
  return (
    <div className={cn("flex min-w-0 flex-col gap-1.5", className)}>
      <FieldLabel id={id} label={label} optional={optional} />
      <select
        id={id}
        className={controlClass}
        value={value}
        disabled={disabled || (none && !!empty)}
        aria-invalid={error ? true : undefined}
        aria-describedby={hint || error || empty ? `${id}-note` : undefined}
        onChange={(e) => onChange(e.target.value)}
      >
        {placeholder !== null ? (
          <option value="">{none && empty ? t("Nada cadastrado ainda") : (placeholder ?? t("Escolha…"))}</option>
        ) : null}
        {options.map((o) => (
          <option key={o.value} value={o.value}>
            {o.label}
          </option>
        ))}
      </select>
      <FieldNote id={id} hint={none && empty ? empty : hint} error={error} />
    </div>
  );
}

/**
 * Botão de ação destrutiva ou longa (D-037): abre um diálogo de confirmação no centro da tela
 * (B-008) e só executa se o usuário confirmar. `confirmLabel` é a pergunta ("Remover o
 * backend?"); `description` explica o que acontece.
 */
export function ConfirmButton({
  children,
  confirmLabel,
  onConfirm,
  disabled,
  pending,
  pendingLabel,
  size = "sm",
  variant = "outline",
  title,
  className,
  description,
  actionLabel,
  tone,
}: {
  children: React.ReactNode;
  confirmLabel: string;
  onConfirm: () => void;
  disabled?: boolean;
  pending?: boolean;
  pendingLabel?: string;
  size?: "sm" | "default";
  variant?: "outline" | "default";
  title?: string;
  className?: string;
  description?: React.ReactNode;
  /** Texto do botão de confirmar no diálogo (padrão: o texto do próprio botão). */
  actionLabel?: string;
  /** "danger" para remover/apagar; padrão: danger nos botões contornados. */
  tone?: "danger" | "default";
}) {
  const label = actionLabel ?? (typeof children === "string" ? children : t("Confirmar"));
  return (
    <Button
      size={size}
      variant={variant}
      disabled={disabled || pending}
      title={title}
      className={className}
      onClick={async () => {
        const ok = await confirmDialog({
          title: confirmLabel,
          description,
          confirmLabel: label.replace(/…$/, ""),
          tone: tone ?? (variant === "outline" ? "danger" : "default"),
        });
        if (ok) onConfirm();
      }}
    >
      {pending ? (
        <>
          <Spinner />
          {pendingLabel ?? t("Aguarde…")}
        </>
      ) : (
        children
      )}
    </Button>
  );
}

/** Círculo girando, para botões e linhas "em andamento". */
export function Spinner({ className }: { className?: string }) {
  return (
    <span
      aria-hidden
      className={cn(
        "inline-block size-3.5 flex-none animate-spin rounded-full border-2 border-current border-t-transparent",
        className,
      )}
    />
  );
}

/**
 * Bloco "Carregando…" enquanto a primeira resposta do núcleo não chega. Com `error`, mostra o
 * erro no lugar (uma tela nunca fica girando para sempre).
 */
export function LoadingBlock({
  label,
  error,
  className,
}: {
  label?: string;
  error?: unknown;
  className?: string;
}) {
  if (error)
    return (
      <div
        role="alert"
        className={cn(
          "rounded-xl border border-pill-bad/40 bg-pill-bad-bg px-4 py-3 text-sm text-pill-bad",
          className,
        )}
      >
        {t("Não foi possível carregar:")}{" "}
        {error instanceof Error ? error.message : typeof error === "object" && error && "message" in error ? String((error as { message: unknown }).message) : String(error)}
      </div>
    );
  return (
    <div
      role="status"
      className={cn("flex items-center gap-2.5 px-1 py-4 text-sm text-ax-text-2", className)}
    >
      <Spinner className="text-ax-accent" />
      {label ?? t("Carregando…")}
    </div>
  );
}

/** "Falta: …" ao lado de um botão desabilitado, para dizer o que completar. */
export function MissingNote({ items, className }: { items: string[]; className?: string }) {
  if (!items.length) return null;
  return (
    <div className={cn("text-xs text-ax-text-2", className)}>{t("Falta: {items}.", { items: items.join(", ") })}</div>
  );
}

/** Termo técnico com explicação curta ao passar o mouse ou focar. */
export function Term({ children, tip }: { children: React.ReactNode; tip: string }) {
  return (
    <abbr
      title={tip}
      tabIndex={0}
      className="cursor-help underline decoration-ax-faint decoration-dotted underline-offset-4 [text-decoration-line:underline]"
    >
      {children}
    </abbr>
  );
}

/**
 * Painel "Como configurar" recolhível. Lembra se ficou aberto (por `id`) neste computador.
 */
export function HelpPanel({
  id,
  title,
  defaultOpen = false,
  children,
  className,
}: {
  id: string;
  title?: string;
  defaultOpen?: boolean;
  children: React.ReactNode;
  className?: string;
}) {
  const key = `axp-help-${id}`;
  const stored = typeof localStorage !== "undefined" ? localStorage.getItem(key) : null;
  const open = stored === null ? defaultOpen : stored === "1";
  return (
    <details
      id={`help-${id}`}
      open={open}
      onToggle={(e) => localStorage.setItem(key, (e.currentTarget as HTMLDetailsElement).open ? "1" : "0")}
      className={cn("group rounded-xl border border-ax-line bg-ax-card px-5 py-3", className)}
    >
      <summary className="flex cursor-pointer list-none items-center gap-2 text-sm font-semibold text-ax-link select-none">
        <span className="inline-block transition-transform group-open:rotate-90" aria-hidden>
          ›
        </span>
        {title ?? t("Como configurar")}
      </summary>
      <div className="ax-help mt-3 flex flex-col gap-2.5 pb-1 text-sm leading-relaxed text-ax-text-2">
        {children}
      </div>
    </details>
  );
}

/** Passo numerado dentro de um HelpPanel. */
export function HelpStep({ n, children }: { n: number; children: React.ReactNode }) {
  return (
    <div className="flex gap-3">
      <span className="flex size-6 flex-none items-center justify-center rounded-full bg-ax-selected text-xs font-semibold text-ax-link">
        {n}
      </span>
      <div className="min-w-0 pt-0.5">{children}</div>
    </div>
  );
}

/** Código curto em linha (comando, caminho). */
export function Code({ children }: { children: React.ReactNode }) {
  return (
    <code className="rounded bg-ax-field px-1.5 py-0.5 font-mono text-[12.5px] text-ax-text-code [overflow-wrap:anywhere]">
      {children}
    </code>
  );
}

/** Opção selecionável (rádio em forma de cartão), usada no wizard e nos backups. */
export function ChoiceCard({
  name,
  checked,
  disabled,
  onSelect,
  children,
  className,
}: {
  name: string;
  checked: boolean;
  disabled?: boolean;
  onSelect: () => void;
  children: React.ReactNode;
  className?: string;
}) {
  return (
    <label
      className={cn(
        "flex cursor-pointer gap-3 rounded-[10px] p-4",
        checked
          ? "border-2 border-ax-accent bg-ax-selected"
          : "border border-ax-control-line bg-ax-card hover:border-ax-faint/60",
        disabled && "cursor-not-allowed opacity-55 hover:border-ax-control-line",
        className,
      )}
    >
      <input
        type="radio"
        name={name}
        checked={checked}
        disabled={disabled}
        onChange={onSelect}
        className="mt-0.5 size-[18px] flex-none accent-ax-accent"
      />
      <div className="flex min-w-0 flex-col gap-1.5">{children}</div>
    </label>
  );
}

/**
 * Aviso para ações que ainda não têm lógica (spec 001 é só visual).
 * Nunca executa nada; só diz em que spec a ação vai existir.
 */
export function notYet(action: string, spec: string) {
  const when = /^\d+$/.test(spec) ? t("disponível na spec {spec}", { spec }) : t("fica para uma próxima spec");
  toast.info(`${action}: ${when}`, {
    description: t("Esta versão mostra só o visual, com dados de exemplo."),
  });
}

/** Botão que, nesta spec, só avisa onde a ação será implementada. */
export function PendingButton({
  action,
  spec,
  variant = "outline",
  className,
  children,
}: {
  action: string;
  spec: string;
  variant?: "default" | "outline";
  className?: string;
  children?: React.ReactNode;
}) {
  return (
    <Button variant={variant} className={className} onClick={() => notYet(action, spec)}>
      {children ?? action}
    </Button>
  );
}

/** Link de texto (teal) que, nesta spec, só avisa. */
export function PendingLink({ action, spec, children }: { action: string; spec: string; children?: React.ReactNode }) {
  return (
    <button
      type="button"
      onClick={() => notYet(action, spec)}
      className="cursor-pointer border-0 bg-transparent p-0 text-left text-[13px] text-ax-link hover:text-ax-link-hover"
    >
      {children ?? action}
    </button>
  );
}

/** Aviso amarelo (cores do tema: --ax-warn-*). */
export function WarnBox({ className, ...props }: React.ComponentProps<"div">) {
  return (
    <div
      className={cn("rounded-xl border border-ax-warn-line bg-ax-warn-bg", className)}
      {...props}
    />
  );
}

/** Cabeçalho de coluna das tabelas do design. */
export function Th({
  className,
  children,
}: {
  className?: string;
  children: React.ReactNode;
}) {
  return (
    <th
      scope="col"
      className={cn(
        "border-b border-ax-line px-4 py-3 text-left text-xs font-semibold text-ax-faint",
        className,
      )}
    >
      {children}
    </th>
  );
}

/** Célula com a borda de linha do design; a última linha não tem borda. */
export function cellClass(last: boolean, extra?: string) {
  return cn("px-4 py-3.5 align-middle", !last && "border-b border-ax-row", extra);
}

/** Tabela base (rola na horizontal dentro do cartão). */
export function Table({
  minWidth,
  fixed = false,
  children,
}: {
  minWidth: number;
  /** Larguras das colunas vêm dos `Th` (table-layout: fixed). */
  fixed?: boolean;
  children: React.ReactNode;
}) {
  return (
    <div className="overflow-x-auto">
      <table
        className={cn("w-full border-separate border-spacing-0 text-sm", fixed && "table-fixed")}
        style={{ minWidth }}
      >
        {children}
      </table>
    </div>
  );
}

/**
 * Marca de "dado de exemplo" para blocos que ainda não têm spec (FR-009 da spec 002).
 * Só aparece dentro do app; no navegador tudo é exemplo de qualquer forma.
 */
export function ExampleTag({ spec, show = true }: { spec?: string; show?: boolean }) {
  if (!show) return null;
  return (
    <Pill tone="mut" className="font-medium">
      {t("Exemplo")}
      {spec ? ` · spec ${spec}` : ""}
    </Pill>
  );
}

/** Abre e rola até um HelpPanel (`id` dele). */
export function openHelp(id: string) {
  const el = document.getElementById(`help-${id}`) as HTMLDetailsElement | null;
  if (!el) return;
  el.open = true;
  el.scrollIntoView({ behavior: "smooth", block: "start" });
}

/**
 * "+ Novo …" ao lado de uma escolha que depende de um cadastro: abre o formulário ali mesmo
 * e, ao concluir, quem usa seleciona o item novo. Nunca obriga a sair da tela.
 */
export function InlineAdd({
  label,
  open,
  onOpenChange,
  children,
  className,
}: {
  label: string;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  children: React.ReactNode;
  className?: string;
}) {
  if (open)
    return (
      <div
        className={cn(
          "flex flex-col gap-2 rounded-xl border border-dashed border-ax-control-line p-1",
          className,
        )}
      >
        {children}
      </div>
    );
  return (
    <Button
      type="button"
      variant="outline"
      size="sm"
      className={cn("self-start", className)}
      onClick={() => onOpenChange(true)}
    >
      {label}
    </Button>
  );
}
