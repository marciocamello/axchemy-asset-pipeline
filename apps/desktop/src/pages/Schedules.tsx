import { useState } from "react";
import { Link, useNavigate } from "react-router";
import { useQuery } from "@tanstack/react-query";
import { FolderOpen } from "lucide-react";
import { toast } from "sonner";
import { CoreError, core, inTauri, pickFolder } from "@/data/api";
import {
  useAddSchedule,
  useJobList,
  useRemoteList,
  useRemoveSchedule,
  useRepoList,
  useRunSchedule,
  useScheduleInfo,
  useScheduleRuns,
  useSchedules,
  useSetSchedule,
} from "@/data/queries";
import {
  ACTION_KINDS,
  WEEKDAYS,
  exampleScheduleCommand,
  lastRunText,
  nextText,
  schedulePill,
} from "@/data/schedules";
import { whenText } from "@/data/backups";
import { AddJobForm } from "@/components/backups/JobsPanel";
import { AddRepoForm } from "@/components/backups/RepoPanel";
import { RemoteForm, richText } from "@/components/remotes/RemoteForm";
import type { NewSchedule, ScheduleAction, ScheduleView, Trigger, Weekday } from "@/data/schemas";
import { Button } from "@/components/ui/button";
import {
  CodeBlock,
  ConfirmButton,
  ExampleTag,
  Field,
  HelpPanel,
  HelpStep,
  InlineAdd,
  Label,
  MissingNote,
  PageHeader,
  Panel,
  SectionTitle,
  SelectField,
  StatCard,
  StatusPill,
  Table,
  Th,
  WarnBox,
  cellClass,
  controlClass,
  notYet,
} from "@/components/common";
import { cn } from "@/lib/utils";
import { failDialog } from "@/components/common/dialogs";
import { t } from "@/i18n";

const fieldClass = controlClass;
const linkClass = "text-ax-link hover:text-ax-link-hover";

function errText(e: unknown) {
  return e instanceof CoreError ? e.message : String(e);
}

function Check({
  checked,
  onChange,
  children,
}: {
  checked: boolean;
  onChange: (v: boolean) => void;
  children: React.ReactNode;
}) {
  return (
    <label className="flex items-center gap-2.5 text-sm">
      <input
        type="checkbox"
        checked={checked}
        onChange={(e) => onChange(e.target.checked)}
        className="size-[18px] accent-ax-accent"
      />
      {children}
    </label>
  );
}

/** Horário, dias e opções: igual na criação e na edição. */
function WhenFields({
  trigger,
  setTrigger,
  opts,
  setOpts,
}: {
  trigger: Trigger;
  setTrigger: (t: Trigger) => void;
  opts: { run_if_missed: boolean; ac_only: boolean; network_only: boolean };
  setOpts: (o: { run_if_missed: boolean; ac_only: boolean; network_only: boolean }) => void;
}) {
  const days = trigger.kind === "weekly" ? trigger.days : [];
  const toggle = (d: Weekday) => {
    const next = days.includes(d) ? days.filter((x) => x !== d) : [...days, d];
    setTrigger({ kind: "weekly", days: next, time: trigger.time });
  };
  return (
    <>
      <div className="grid grid-cols-1 gap-4 md:grid-cols-[200px_160px_1fr]">
        <div className="flex flex-col gap-1.5">
          <label htmlFor="sc-freq" className="ax-label">
            {t("Frequência")}
          </label>
          <select
            id="sc-freq"
            className={fieldClass}
            value={trigger.kind}
            onChange={(e) =>
              setTrigger(
                e.target.value === "daily"
                  ? { kind: "daily", time: trigger.time }
                  : { kind: "weekly", days: days.length ? days : ["mon"], time: trigger.time },
              )
            }
          >
            <option value="daily">{t("Todo dia")}</option>
            <option value="weekly">{t("Dias da semana")}</option>
          </select>
        </div>
        <div className="flex flex-col gap-1.5">
          <label htmlFor="sc-time" className="ax-label">
            {t("Horário")}
          </label>
          <input
            id="sc-time"
            type="time"
            className={cn(fieldClass, "font-mono")}
            value={trigger.time}
            onChange={(e) => setTrigger({ ...trigger, time: e.target.value })}
          />
        </div>
        {trigger.kind === "weekly" ? (
          <fieldset className="m-0 flex flex-col gap-1.5 border-0 p-0">
            <legend className="ax-label mb-1.5">{t("Dias")}</legend>
            <div className="flex flex-wrap gap-1.5">
              {WEEKDAYS.map((d) => (
                <button
                  key={d.id}
                  type="button"
                  aria-pressed={days.includes(d.id)}
                  onClick={() => toggle(d.id)}
                  className={cn(
                    "h-10 min-w-12 rounded-lg border px-3 text-sm",
                    days.includes(d.id)
                      ? "border-ax-accent bg-ax-selected text-ax-link"
                      : "border-ax-control-line bg-ax-field text-ax-text-2",
                  )}
                >
                  {t(d.label)}
                </button>
              ))}
            </div>
          </fieldset>
        ) : null}
      </div>
      <div className="flex flex-wrap gap-x-6 gap-y-2">
        <Check
          checked={opts.run_if_missed}
          onChange={(v) => setOpts({ ...opts, run_if_missed: v })}
        >
          {t("Executar assim que possível se o horário passou com o PC desligado")}
        </Check>
        <Check checked={opts.ac_only} onChange={(v) => setOpts({ ...opts, ac_only: v })}>
          {t("Só na tomada")}
        </Check>
        <Check checked={opts.network_only} onChange={(v) => setOpts({ ...opts, network_only: v })}>
          {t("Só com rede")}
        </Check>
      </div>
    </>
  );
}

function AddForm({ onDone }: { onDone: () => void }) {
  const { data: jobs = [] } = useJobList();
  const { data: repos = [] } = useRepoList();
  const { data: remotes = [] } = useRemoteList();
  const add = useAddSchedule();
  const [kind, setKind] = useState<ScheduleAction["kind"]>("backup");
  const [target, setTarget] = useState("");
  const [source, setSource] = useState("");
  const [to, setTo] = useState("");
  const [trigger, setTrigger] = useState<Trigger>({ kind: "daily", time: "03:00" });
  const [opts, setOpts] = useState({ run_if_missed: true, ac_only: false, network_only: true });
  const [adding, setAdding] = useState(false);

  const action: ScheduleAction =
    kind === "backup"
      ? { kind, job: target }
      : kind === "copy"
        ? { kind, remote: target, source, ...(to.trim() ? { to: to.trim() } : {}) }
        : { kind, repo: target };
  const input: NewSchedule = {
    id: null,
    action,
    trigger,
    run_if_missed: opts.run_if_missed ? null : false,
    ac_only: opts.ac_only ? true : null,
    network_only: opts.network_only ? null : false,
  };
  const ok =
    target &&
    (kind !== "copy" || source.trim()) &&
    trigger.time &&
    (trigger.kind === "daily" || trigger.days.length > 0);
  const { data: cli } = useQuery({
    queryKey: ["schedule-add-command", input],
    queryFn: () =>
      inTauri ? core.scheduleAddCommand(input) : Promise.resolve(exampleScheduleCommand(input)),
  });

  const options =
    kind === "backup"
      ? jobs.map((j) => ({ value: j.id, label: `${j.id} · ${j.source_label} → ${j.dest_label}` }))
      : kind === "copy"
        ? remotes.map((r) => ({ value: r.name, label: `${r.name} (${r.base})` }))
        : repos.map((r) => ({ value: r.id, label: `${r.id} (${r.location})` }));
  const targetLabel =
    kind === "backup" ? t("Trabalho") : kind === "copy" ? "Remote" : t("Repositório");
  const emptyTarget =
    kind === "backup"
      ? t("Nada cadastrado: use “+ Novo trabalho de backup” logo abaixo.")
      : kind === "copy"
        ? t("Nada cadastrado: use “+ Novo remote” logo abaixo.")
        : t("Nada cadastrado: use “+ Novo repositório” logo abaixo.");
  const missing = [
    !target && targetLabel.toLowerCase(),
    kind === "copy" && !source.trim() && t("pasta de origem"),
    !trigger.time && t("horário"),
    trigger.kind === "weekly" && !trigger.days.length && t("dias da semana"),
  ].filter((x): x is string => !!x);

  function submit() {
    if (!inTauri) return notYet(t("Criar agendamento"), "006");
    add.mutate(input, {
      onSuccess: (r) => {
        toast.success(t("Agendamento '{id}' criado", { id: r.schedule.id }), {
          description: `${r.schedule.action_label} · ${r.schedule.trigger_label}`,
        });
        onDone();
      },
      onError: (e) => toast.error(t("Não foi possível agendar"), { description: errText(e) }),
    });
  }

  return (
    <Panel className="flex flex-col gap-4 p-5">
      <SectionTitle>{t("Novo agendamento")}</SectionTitle>
      <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
        <SelectField
          id="sc-kind"
          label={t("O que fazer")}
          value={kind}
          placeholder={null}
          onChange={(v) => {
            setKind(v as ScheduleAction["kind"]);
            setTarget("");
            setAdding(false);
          }}
          options={ACTION_KINDS.map((k) => ({ value: k.id, label: t(k.label) }))}
        />
        <SelectField
          id="sc-target"
          label={targetLabel}
          value={target}
          onChange={setTarget}
          options={options}
          empty={emptyTarget}
        />
      </div>
      <InlineAdd
        label={
          kind === "backup"
            ? t("+ Novo trabalho de backup")
            : kind === "copy"
              ? t("+ Novo remote")
              : t("+ Novo repositório")
        }
        open={adding}
        onOpenChange={setAdding}
      >
        {kind === "backup" ? (
          <AddJobForm
            repos={repos}
            onDone={(id) => {
              setAdding(false);
              if (id) setTarget(id);
            }}
          />
        ) : kind === "copy" ? (
          <RemoteForm
            onDone={(name) => {
              setAdding(false);
              setTarget(name);
            }}
            onCancel={() => setAdding(false)}
          />
        ) : (
          <AddRepoForm
            onDone={(id) => {
              setAdding(false);
              if (id) setTarget(id);
            }}
          />
        )}
      </InlineAdd>
      {kind === "copy" ? (
        <div className="grid grid-cols-1 gap-4 md:grid-cols-[1fr_260px]">
          <Field
            id="sc-src"
            label={t("Pasta de origem")}
            value={source}
            onChange={setSource}
            placeholder={"X:\\Projetos\\MeuJogo"}
            hint={t("A pasta deste PC que vai ser copiada")}
          >
            <Button
              variant="outline"
              className="h-10"
              title={t("Escolher pasta")}
              onClick={async () => {
                if (!inTauri) return notYet(t("Escolher pasta"), "006");
                const d = await pickFolder(t("Pasta para copiar"));
                if (d) setSource(d);
              }}
            >
              <FolderOpen className="size-4" />
            </Button>
          </Field>
          <Field
            id="sc-to"
            label={t("Subpasta no remote")}
            optional
            value={to}
            onChange={setTo}
            placeholder={t("ex.: meujogo")}
            hint={t("Vazio usa a raiz do remote")}
          />
        </div>
      ) : null}
      <WhenFields trigger={trigger} setTrigger={setTrigger} opts={opts} setOpts={setOpts} />
      {cli ? <CodeBlock>{cli}</CodeBlock> : null}
      <div className="flex flex-wrap items-center justify-end gap-3">
        {!ok ? <MissingNote items={missing} /> : null}
        <Button variant="outline" onClick={onDone}>
          {t("Cancelar")}
        </Button>
        <Button disabled={!ok || add.isPending} onClick={submit}>
          {add.isPending ? t("Agendando…") : t("Agendar")}
        </Button>
      </div>
    </Panel>
  );
}

function EditForm({ s, onDone }: { s: ScheduleView; onDone: () => void }) {
  const set = useSetSchedule();
  const [trigger, setTrigger] = useState<Trigger>(s.trigger);
  const [opts, setOpts] = useState({
    run_if_missed: s.run_if_missed,
    ac_only: s.ac_only,
    network_only: s.network_only,
  });
  return (
    <Panel className="flex flex-col gap-4 p-5">
      <SectionTitle>
        {t("Editar")} <span className="font-mono">{s.id}</span> · {s.action_label}
      </SectionTitle>
      <WhenFields trigger={trigger} setTrigger={setTrigger} opts={opts} setOpts={setOpts} />
      <div className="flex justify-end gap-3">
        <Button variant="outline" onClick={onDone}>
          {t("Cancelar")}
        </Button>
        <Button
          disabled={set.isPending || (trigger.kind === "weekly" && !trigger.days.length)}
          onClick={() =>
            inTauri
              ? set.mutate(
                  { id: s.id, trigger, ...opts },
                  {
                    onSuccess: (r) => {
                      toast.success(t("Agendamento salvo"), {
                        description: t("{trigger} · tarefa {task} gravada", {
                          trigger: r.schedule.trigger_label,
                          task: r.schedule.task,
                        }),
                      });
                      onDone();
                    },
                    onError: (e) => toast.error(t("Não salvou"), { description: errText(e) }),
                  },
                )
              : notYet(t("Salvar agendamento"), "006")
          }
        >
          {set.isPending ? t("Salvando…") : t("Salvar")}
        </Button>
      </div>
    </Panel>
  );
}

function ScheduleRow({ s, last, onEdit }: { s: ScheduleView; last: boolean; onEdit: () => void }) {
  const run = useRunSchedule();
  const set = useSetSchedule();
  const remove = useRemoveSchedule();
  const guard = (a: string) => {
    if (!inTauri) notYet(a, "006");
    return inTauri;
  };
  const opts = [
    s.run_if_missed && t("se perdido"),
    s.ac_only && t("na tomada"),
    s.network_only && t("com rede"),
  ].filter(Boolean);
  return (
    <tr>
      <td className={cellClass(last)}>
        <div className="font-mono text-[13px]">{s.id}</div>
        <div className="text-xs text-ax-faint">{s.task}</div>
      </td>
      <td className={cellClass(last)}>
        <div>{s.action_label}</div>
        <div className="font-mono text-xs text-ax-text-2">{s.action_cli}</div>
      </td>
      <td className={cellClass(last)}>
        <div>{s.trigger_label}</div>
        <div className="text-xs text-ax-faint">{opts.join(" · ") || "—"}</div>
      </td>
      <td className={cellClass(last, "whitespace-nowrap font-mono text-[13px]")}>
        {nextText(s.next_run)}
      </td>
      <td className={cellClass(last)}>
        <StatusPill status={schedulePill(s)} />
        <div className="mt-1 line-clamp-2 text-xs text-ax-text-2" title={lastRunText(s)}>
          {lastRunText(s)}
        </div>
      </td>
      <td className={cellClass(last)}>
        <div className="flex flex-wrap gap-2">
          <ConfirmButton
            variant="default"
            confirmLabel={t("Executar este agendamento agora?")}
            description={t(
              "Roda o trabalho na hora, sem esperar o horário. O progresso aparece no painel Atividade.",
            )}
            actionLabel={t("Executar")}
            pending={run.isPending}
            pendingLabel={t("Executando…")}
            title={t("Roda esta ação já, sem esperar o horário")}
            onConfirm={() =>
              guard(t("Executar agora")) &&
              run.mutate(s.id, {
                onSuccess: (r) =>
                  (r.ok ? toast.success : toast.error)(`${s.action_label}`, {
                    description: `${r.message} · ${r.seconds} s`,
                  }),
                onError: (e) => void failDialog(t("O agendamento não executou"), e, "schedule-run"),
              })
            }
          >
            {t("Executar agora")}
          </ConfirmButton>
          <Button size="sm" variant="outline" onClick={onEdit}>
            {t("Editar")}
          </Button>
          <Button
            size="sm"
            variant="outline"
            disabled={set.isPending}
            onClick={() =>
              guard(s.enabled ? t("Desligar") : t("Ligar")) &&
              set.mutate(
                { id: s.id, enabled: !s.enabled },
                {
                  onSuccess: () =>
                    toast.success(
                      s.enabled
                        ? t("'{id}' desligado", { id: s.id })
                        : t("'{id}' ligado", { id: s.id }),
                    ),
                  onError: (e) => toast.error(t("Não mudou"), { description: errText(e) }),
                },
              )
            }
          >
            {s.enabled ? t("Desligar") : t("Ligar")}
          </Button>
          <ConfirmButton
            confirmLabel={t("Remover este agendamento?")}
            description={t(
              "Tira a tarefa do agendador do Windows. O trabalho de backup continua cadastrado.",
            )}
            actionLabel={t("Remover")}
            pending={remove.isPending}
            pendingLabel={t("Removendo…")}
            title={t("Tira o agendamento e a tarefa do agendador; o histórico fica")}
            onConfirm={() => {
              if (!guard(t("Remover agendamento"))) return;
              remove.mutate(s.id, {
                onSuccess: () => toast.success(t("'{id}' removido", { id: s.id })),
                onError: (e) => toast.error(t("Não removeu"), { description: errText(e) }),
              });
            }}
          >
            {t("Remover")}
          </ConfirmButton>
        </div>
      </td>
    </tr>
  );
}

export function SchedulesPage() {
  const navigate = useNavigate();
  const { data: info } = useScheduleInfo();
  const { data: list = [] } = useSchedules();
  const { data: runs = [] } = useScheduleRuns(null);
  const [adding, setAdding] = useState(false);
  const [editing, setEditing] = useState<string | null>(null);
  const editingView = list.find((s) => s.id === editing);
  const next = list
    .filter((s) => s.next_run)
    .sort((a, b) => (a.next_run ?? "").localeCompare(b.next_run ?? ""))[0];
  const failed = list.filter((s) => s.last_run && !s.last_run.ok).length;

  return (
    <>
      <PageHeader
        label={info?.scheduler.label ?? t("Agendador")}
        title={t("Agendamentos")}
        actions={
          <>
            <ExampleTag show={!inTauri} spec="006" />
            <Button onClick={() => setAdding((v) => !v)}>{t("+ Agendamento")}</Button>
          </>
        }
      />

      {info?.scheduler.kind === "folder" ? (
        <WarnBox className="flex flex-wrap items-center gap-4 px-4 py-3 text-sm leading-normal">
          <div className="flex-[1_1_360px]">
            {richText(
              t(
                "Agendador em modo \"só arquivos\": as tarefas ficam como XML em {location} e nada roda sozinho. Para rodar de verdade, escolha o Agendador do Windows em Configurações.",
              ),
              {
                location: (
                  <span className="font-mono [overflow-wrap:anywhere]">
                    {info.scheduler.location}
                  </span>
                ),
              },
            )}
          </div>
          <Button variant="outline" size="sm" onClick={() => navigate("/configuracoes")}>
            {t("Abrir configurações")}
          </Button>
        </WarnBox>
      ) : null}
      {info && !info.axp_found ? (
        <WarnBox className="flex flex-wrap items-center gap-4 px-4 py-3 text-sm">
          <div className="flex-[1_1_360px]">
            {richText(
              t(
                "Configure o caminho do axp: não achei {path}, e sem ele as tarefas não conseguem rodar.",
              ),
              { path: <span className="font-mono [overflow-wrap:anywhere]">{info.axp}</span> },
            )}
          </div>
          <Button size="sm" onClick={() => navigate("/configuracoes")}>
            {t("Configurar o axp.exe")}
          </Button>
        </WarnBox>
      ) : null}

      <HelpPanel id="agendamentos" title={t("O que é um agendamento")}>
        <div>
          {t(
            "Um agendamento roda sozinho uma ação (backup, verificação ou cópia) no horário que você escolher, mesmo com o app fechado.",
          )}
        </div>
        <HelpStep n={1}>
          {richText(
            t(
              "Crie antes o que vai rodar: um trabalho ou repositório em {backups}, ou um remote em {remotes}.",
            ),
            {
              backups: (
                <Link to="/backups" className={linkClass}>
                  Backups
                </Link>
              ),
              remotes: (
                <Link to="/remotes" className={linkClass}>
                  Remotes
                </Link>
              ),
            },
          )}
        </HelpStep>
        <HelpStep n={2}>{t("Use “+ Agendamento”, escolha a ação, os dias e o horário.")}</HelpStep>
        <HelpStep n={3}>
          {richText(
            t(
              "Neste PC quem dispara a tarefa é o Agendador de Tarefas do Windows. Se em {settings} você escolheu uma pasta de tarefas, elas só ficam gravadas lá e nada roda sozinho.",
            ),
            {
              settings: (
                <Link to="/configuracoes" className={linkClass}>
                  {t("Configurações")}
                </Link>
              ),
            },
          )}
        </HelpStep>
        <HelpStep n={4}>
          {t(
            "Use “Executar agora” para testar sem esperar o horário. O resultado aparece em Execuções recentes.",
          )}
        </HelpStep>
      </HelpPanel>

      <section className="grid grid-cols-2 gap-4 xl:grid-cols-4">
        <StatCard
          label={t("Agendamentos")}
          value={t("{n} ligados", { n: info?.enabled ?? 0 })}
          hint={t("{n} no total", { n: info?.total ?? 0 })}
          valueClassName="text-[22px]"
        />
        <StatCard
          label={t("Próxima execução")}
          value={next ? nextText(next.next_run) : "—"}
          hint={next?.action_label ?? t("nenhum agendamento ligado")}
          valueClassName="text-[22px]"
        />
        <StatCard
          label={t("Com falha")}
          value={String(failed)}
          hint={t("última execução de cada agendamento")}
          valueClassName={cn("text-[22px]", failed > 0 && "text-pill-bad")}
        />
        <Panel className="min-w-0 px-5 py-[18px]">
          <Label>{t("As tarefas executam")}</Label>
          <div className="mt-2 truncate font-mono text-[13px] text-ax-text-code" title={info?.axp}>
            {info?.axp ?? "—"}
          </div>
          <div className="mt-1 text-xs text-ax-faint">
            {t("com o id do agendamento, no horário marcado")}
          </div>
        </Panel>
      </section>

      {adding ? <AddForm onDone={() => setAdding(false)} /> : null}
      {editingView ? <EditForm s={editingView} onDone={() => setEditing(null)} /> : null}

      <section className="flex flex-col gap-3">
        <SectionTitle>{t("Agendados")}</SectionTitle>
        {list.length ? (
          <Panel>
            <Table minWidth={1040} fixed>
              <thead>
                <tr>
                  <Th className="w-[13%]">Id</Th>
                  <Th className="w-[20%]">{t("Ação")}</Th>
                  <Th className="w-[14%]">{t("Quando")}</Th>
                  <Th className="w-[9%]">{t("Próxima")}</Th>
                  <Th className="w-[20%]">{t("Última execução")}</Th>
                  <Th className="w-[24%]">{t("Ações")}</Th>
                </tr>
              </thead>
              <tbody>
                {list.map((s, i) => (
                  <ScheduleRow
                    key={s.id}
                    s={s}
                    last={i === list.length - 1}
                    onEdit={() => setEditing(s.id)}
                  />
                ))}
              </tbody>
            </Table>
          </Panel>
        ) : (
          <Panel className="px-5 py-4 text-sm text-ax-text-2">
            {t(
              "Nenhum agendamento. Use “+ Agendamento” para rodar backups, verificações e cópias sozinhos, mesmo com o app fechado.",
            )}
          </Panel>
        )}
      </section>

      <Panel className="flex flex-col gap-3 px-5 py-[18px]">
        <SectionTitle>{t("Execuções recentes")}</SectionTitle>
        {runs.length === 0 ? (
          <div className="text-sm text-ax-text-2">{t("Nenhuma execução registrada ainda.")}</div>
        ) : (
          <div className="flex flex-col gap-2 overflow-x-auto text-[13px]">
            {runs.map((r) => (
              <div key={r.id} className="flex gap-4 whitespace-nowrap">
                <span className="w-36 flex-none text-ax-faint">{whenText(r.started_at)}</span>
                <StatusPill
                  status={r.ok ? { label: "OK", tone: "ok" } : { label: t("Falhou"), tone: "bad" }}
                />
                <span className="font-mono">{r.schedule}</span>
                <span className="text-ax-text-2">
                  {r.origin === "agendador" ? t("agendador") : t("manual")} · {r.seconds} s
                </span>
                <span className="text-ax-text-code">{r.message}</span>
              </div>
            ))}
          </div>
        )}
      </Panel>
    </>
  );
}
