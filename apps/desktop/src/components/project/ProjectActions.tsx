/**
 * Ações e abas da tela do projeto (spec 009): verificar integridade, sincronizar o LFS,
 * backup do projeto, histórico, restaurar uma versão e instruções para agentes.
 */
import { useState } from "react";
import { Link } from "react-router";
import { FolderOpen } from "lucide-react";
import { toast } from "sonner";
import { core, CoreError, inTauri, pickFolder } from "@/data/api";
import {
  useJobList,
  useProjectCheck,
  useProjectHistory,
  useProjectRestore,
  useProjectSync,
  useRunJob,
  useSnapshots,
  useSyncPlan,
} from "@/data/queries";
import { humanBytes } from "@/data/lfs";
import { locale, t } from "@/i18n";
import { exampleAgents } from "@/data/project";
import { useLatestOp } from "@/data/ops";
import { OpCard } from "@/components/activity/ActivityDock";
import { resultDialog, failDialog } from "@/components/common/dialogs";
import type { Commit, IntegrityDone, JobView } from "@/data/schemas";
import { Button } from "@/components/ui/button";
import {
  CodeBlock,
  ConfirmButton,
  Field,
  LoadingBlock,
  MissingNote,
  Panel,
  Pill,
  SectionTitle,
  StatusPill,
  Term,
  WarnBox,
  notYet,
} from "@/components/common";

function errText(e: unknown) {
  return e instanceof CoreError ? e.message : e instanceof Error ? e.message : String(e);
}

function when(iso: string) {
  const d = new Date(iso);
  return Number.isNaN(d.getTime())
    ? iso
    : d.toLocaleString(locale(), { dateStyle: "short", timeStyle: "short" });
}

/* ------------------------------------ Abrir pasta ------------------------------------ */

export async function openProjectFolder(id: string) {
  if (!inTauri) return notYet(t("Abrir pasta (só no app)"), "009");
  try {
    await core.projectOpen(id);
  } catch (e) {
    toast.error(t("Não foi possível abrir a pasta"), { description: errText(e) });
  }
}

/* ------------------------------- Verificar integridade ------------------------------- */

function Count({ label, value, tone }: { label: string; value: string; tone?: "bad" | "ok" }) {
  return (
    <div className="flex flex-col gap-0.5 rounded-lg border border-ax-line bg-ax-field px-3 py-2">
      <span className="text-xs text-ax-faint">{label}</span>
      <span
        className={
          tone === "bad" ? "font-semibold text-pill-bad" : tone === "ok" ? "font-semibold text-pill-ok" : "font-semibold"
        }
      >
        {value}
      </span>
    </div>
  );
}

export function IntegrityPanel({ id, onClose }: { id: string; onClose: () => void }) {
  const check = useProjectCheck(id);
  const r: IntegrityDone | undefined = check.data;
  const op = useLatestOp("check");
  const run = (sha: boolean) =>
    check.mutate(sha, {
      onSuccess: (d) => {
        if (d.ok) toast.success(t("Integridade conferida"), { description: d.summary });
        else
          void resultDialog({
            tone: "warning",
            title: t("A verificação encontrou problemas"),
            description: d.summary,
            details: d.problems.slice(0, 30),
            logFile: op?.logFile,
          });
      },
      onError: (e) =>
        void resultDialog({
          tone: "error",
          title: t("A verificação não terminou"),
          description: errText(e),
          logFile: op?.logFile,
        }),
    });
  return (
    <Panel className="flex flex-col gap-3 px-5 py-[18px]">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <SectionTitle>{t("Verificar integridade")}</SectionTitle>
        <Button variant="outline" size="sm" onClick={onClose}>
          Fechar
        </Button>
      </div>
      <div className="text-[13px] leading-normal text-ax-text-2">
        {t("Confere cada objeto LFS de todas as branches e tags: se existe no projeto, se o")}{" "}
        <Term tip={t("Impressão digital do arquivo; o nome do objeto LFS é o próprio SHA-256")}>SHA-256</Term>{" "}
        {t("bate e, num store local, se está no backend. Também procura ponteiros com problema. Só lê: nada é alterado.")}
      </div>
      <div className="flex flex-wrap gap-2">
        <Button disabled={check.isPending} onClick={() => run(true)}>
          {check.isPending ? t("Verificando… pode levar minutos") : r ? t("Verificar de novo") : t("Verificar")}
        </Button>
        <Button variant="outline" disabled={check.isPending} onClick={() => run(false)}>
          {t("Rápida (sem SHA-256)")}
        </Button>
      </div>
      {check.isPending && op?.status === "running" ? <OpCard op={op} defaultOpen /> : null}
      {check.error ? (
        <WarnBox className="px-4 py-3 text-sm text-pill-bad">{errText(check.error)}</WarnBox>
      ) : null}
      {r ? (
        <>
          <div className="flex flex-wrap items-center gap-2">
            <StatusPill status={r.ok ? { label: t("Tudo certo"), tone: "ok" } : { label: t("Atenção"), tone: "warn" }} />
            <span className="text-sm">{r.summary}</span>
          </div>
          <div className="grid grid-cols-2 gap-2 md:grid-cols-4">
            <Count label={t("Objetos")} value={`${r.objects} (${humanBytes(r.bytes)})`} />
            <Count label={t("No projeto")} value={`${r.local_present}`} />
            <Count label={t("Corrompidos")} value={`${r.corrupt}`} tone={r.corrupt ? "bad" : "ok"} />
            <Count
              label={t("Faltam no backend")}
              value={r.store_checked ? `${r.store_missing}` : t("não conferido")}
              tone={r.store_checked ? (r.store_missing ? "bad" : "ok") : undefined}
            />
          </div>
          {r.problems.length ? (
            <ul className="m-0 flex list-disc flex-col gap-1 pl-5 font-mono text-[12.5px] text-ax-text-code">
              {r.problems.map((p) => (
                <li key={p} className="[overflow-wrap:anywhere]">
                  {p}
                </li>
              ))}
            </ul>
          ) : null}
          {[...r.notes, ...(r.not_checked_out ? [t("{n} arquivos da versão atual estão só como ponteiro (rode git lfs pull na pasta)", { n: r.not_checked_out })] : [])].map((n) => (
            <div key={n} className="text-[13px] text-ax-text-2">
              · {n}
            </div>
          ))}
          {r.store_missing > r.lost ? (
            <div className="text-[13px] text-ax-text-2">
              {t("Para enviar ao backend o que falta, use")} <strong>{t("Sincronizar")}</strong>.
            </div>
          ) : null}
          <CodeBlock>{r.cli}</CodeBlock>
        </>
      ) : null}
    </Panel>
  );
}

/* ------------------------------------ Sincronizar ------------------------------------ */

export function SyncPanel({ id, onClose }: { id: string; onClose: () => void }) {
  const plan = useSyncPlan(id, true);
  const sync = useProjectSync(id);
  const syncOp = useLatestOp("sync");
  const p = plan.data;
  return (
    <Panel className="flex flex-col gap-3 px-5 py-[18px]">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <SectionTitle>{t("Sincronizar com o backend LFS")}</SectionTitle>
        <Button variant="outline" size="sm" onClick={onClose}>
          Fechar
        </Button>
      </div>
      <div className="text-[13px] leading-normal text-ax-text-2">
        {t("Envia ao backend os arquivos grandes que ainda não estão lá e confere. O código não é tocado: nada de pull, push do código, checkout, reset ou commit. Para o código, use o seu Git de sempre.")}
      </div>
      {plan.isPending ? (
        <LoadingBlock label={t("Calculando o que falta no backend…")} />
      ) : null}
      {plan.error ? (
        <WarnBox className="px-4 py-3 text-sm text-pill-bad">{errText(plan.error)}</WarnBox>
      ) : null}
      {p ? (
        <>
          <dl className="m-0 grid grid-cols-[150px_1fr] gap-x-3 gap-y-2 text-sm">
            <dt className="text-ax-text-2">{t("Backend")}</dt>
            <dd className="m-0 font-mono text-[12.5px] [overflow-wrap:anywhere]">{p.lfs_url}</dd>
            <dt className="text-ax-text-2">{t("A enviar")}</dt>
            <dd className="m-0">
              {p.to_push === undefined
                ? t("{n} objetos locais serão oferecidos; o servidor recebe só o que falta", { n: p.local_objects })
                : p.to_push === 0
                  ? t("nada: o backend já tem todos os objetos do projeto")
                  : t("{n} objetos ({size})", { n: p.to_push, size: humanBytes(p.to_push_bytes ?? 0) })}
            </dd>
            <dt className="text-ax-text-2">{t("Código")}</dt>
            <dd className="m-0">
              {p.code.branch ? <span className="font-mono text-[12.5px]">{p.code.branch} · </span> : null}
              {p.code.message || t("em dia")}
            </dd>
          </dl>
          <ol className="m-0 flex flex-col gap-1 pl-5 text-[13px] text-ax-text-2">
            {p.steps.map((s) => (
              <li key={s}>{s}</li>
            ))}
          </ol>
          <CodeBlock>{`axp project sync ${id}`}</CodeBlock>
          <div className="flex flex-wrap items-center gap-3">
            <ConfirmButton
              size="default"
              variant="default"
              disabled={!inTauri || p.to_push === 0}
              pending={sync.isPending}
              pendingLabel={t("Enviando… pode levar minutos")}
              confirmLabel={t("Enviar ao backend agora?")}
              description={t("Envia os arquivos grandes que faltam no backend e confere. O código não é tocado. O progresso aparece aqui e no painel Atividade.")}
              onConfirm={() =>
                sync.mutate(undefined, {
                  onSuccess: (r) => toast.success(t("Backend em dia"), { description: r.message }),
                  onError: (e) =>
                    void resultDialog({
                      tone: "error",
                      title: t("A sincronização parou"),
                      description: errText(e),
                      logFile: syncOp?.logFile,
                    }),
                })
              }
            >
              {t("Enviar ao backend")}
            </ConfirmButton>
            {!inTauri ? <MissingNote items={[t("abrir no app (no navegador é só exemplo)")]} /> : null}
          </div>
          {sync.isPending && syncOp?.status === "running" ? <OpCard op={syncOp} defaultOpen /> : null}
          {sync.data ? <div className="text-sm text-pill-ok">{sync.data.message}</div> : null}
        </>
      ) : null}
    </Panel>
  );
}

/* --------------------------------------- Backup --------------------------------------- */

function JobRow({ job }: { job: JobView }) {
  const run = useRunJob();
  const last = job.last_run;
  return (
    <li className="flex flex-wrap items-center gap-3 rounded-lg border border-ax-line bg-ax-field px-4 py-3">
      <div className="min-w-0 flex-[1_1_280px]">
        <div className="font-semibold">
          {job.id}{" "}
          <span className="font-normal text-ax-faint">
            · <Term tip={job.layer === 2 ? t("Cópia Restic do store LFS num remote") : t("Pasta do projeto num remote, sem caches")}>{t("camada {n}", { n: job.layer })}</Term> ·{" "}
            {job.dest_label}
          </span>
        </div>
        <div className="text-[13px] text-ax-text-2">
          {last
            ? `${last.ok ? t("Último backup em {when}", { when: when(last.at) }) : t("Última tentativa falhou em {when}", { when: when(last.at) })} · ${last.message}`
            : t("Ainda não rodou.")}
        </div>
      </div>
      {last ? (
        <StatusPill status={last.ok ? { label: "OK", tone: "ok" } : { label: t("Falhou"), tone: "bad" }} />
      ) : (
        <Pill tone="mut">{t("Nunca")}</Pill>
      )}
      <ConfirmButton
        disabled={!inTauri}
        pending={run.isPending}
        pendingLabel={t("Rodando…")}
        confirmLabel={t("Fazer o backup {id} agora?", { id: job.id })}
        description={t("Envia o projeto ao repositório do trabalho. O progresso aparece no painel Atividade.")}
        actionLabel={t("Fazer backup")}
        onConfirm={() =>
          run.mutate(
            { job: job.id, dryRun: false },
            {
              onSuccess: () => toast.success(t("Backup '{id}' concluído", { id: job.id })),
              onError: (e) => void failDialog(t("O backup {id} falhou", { id: job.id }), e, "backup"),
            },
          )
        }
      >
        {t("Executar agora")}
      </ConfirmButton>
    </li>
  );
}

export function BackupTab({ id, lfsBackend }: { id: string; lfsBackend?: string | null }) {
  const { data: jobs = [] } = useJobList();
  const mine = jobs.filter(
    (j) =>
      (j.source.kind === "project" && j.source.project === id) ||
      (j.source.kind === "store" && !!lfsBackend && j.source.backend === lfsBackend),
  );
  const resticJob = mine.find((j) => j.format === "restic" && j.repo && j.source.kind === "project");
  const snaps = useSnapshots(resticJob?.repo ?? null, { project: id, layer: null, job: null });
  const has3 = mine.some((j) => j.layer === 3);
  const has2 = mine.some((j) => j.layer === 2);
  return (
    <section className="flex flex-wrap items-start gap-4">
      <Panel className="flex min-w-0 flex-[2_1_520px] flex-col gap-3 px-5 py-[18px]">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <SectionTitle>{t("Trabalhos de backup deste projeto")}</SectionTitle>
          <Button variant="outline" size="sm" asChild>
            <Link to="/backups">{t("Abrir Backups")}</Link>
          </Button>
        </div>
        {mine.length ? (
          <ul className="m-0 flex list-none flex-col gap-2 p-0">
            {mine.map((j) => (
              <JobRow key={j.id} job={j} />
            ))}
          </ul>
        ) : (
          <div className="text-sm text-ax-text-2">
            {t("Nenhum trabalho de backup ainda. Crie em Backups: escolha este projeto e um repositório Restic num remote.")}
          </div>
        )}
        {!has2 || !has3 ? (
          <div className="flex flex-col gap-1 rounded-lg border border-dashed border-ax-control-line px-4 py-3 text-[13px] text-ax-text-2">
            {!has2 ? (
              <div>
                <strong>{t("Camada 2")}</strong> {t("(cópia do store LFS num remote):")}{" "}
                {lfsBackend ? (
                  <Link to="/backups">{t("criar trabalho para o store “{id}”", { id: lfsBackend })}</Link>
                ) : (
                  t("aplique um backend LFS antes, na aba LFS")
                )}
                .
              </div>
            ) : null}
            {!has3 ? (
              <div>
                <strong>{t("Camada 3")}</strong> {t("(pasta do projeto num remote):")}{" "}
                <Link to="/backups">{t("criar trabalho para este projeto")}</Link>.
              </div>
            ) : null}
          </div>
        ) : null}
      </Panel>
      <Panel className="flex min-w-0 flex-[1_1_340px] flex-col gap-3 px-5 py-[18px]">
        <SectionTitle>{t("Últimos snapshots")}</SectionTitle>
        {!resticJob ? (
          <div className="text-[13px] text-ax-text-2">
            {t("Aparecem aqui depois do primeiro backup Restic da camada 3.")}
          </div>
        ) : snaps.isPending ? (
          <div className="text-[13px] text-ax-text-2">{t("Lendo o repositório…")}</div>
        ) : snaps.error ? (
          <div className="text-[13px] text-pill-bad">{errText(snaps.error)}</div>
        ) : (snaps.data ?? []).length === 0 ? (
          <div className="text-[13px] text-ax-text-2">{t("Nenhum snapshot ainda.")}</div>
        ) : (
          <ul className="m-0 flex list-none flex-col gap-1.5 p-0 text-[13px]">
            {(snaps.data ?? []).slice(0, 10).map((s) => (
              <li key={s.id} className="flex justify-between gap-3">
                <span className="font-mono text-ax-text-code">{s.short_id}</span>
                <span className="text-ax-text-2">{when(s.time)}</span>
              </li>
            ))}
          </ul>
        )}
        {resticJob ? (
          <div className="text-[13px] text-ax-text-2">
            {t("Restaurar um snapshot: em")} <Link to="/backups">{t("Backups")}</Link>
            {t(", painel Snapshots.")}
          </div>
        ) : null}
      </Panel>
    </section>
  );
}

/* --------------------------------- Histórico e restauração --------------------------------- */

export function HistoryTab({ id }: { id: string }) {
  const { data: h, error } = useProjectHistory(id);
  const [rev, setRev] = useState("");
  return (
    <section className="flex flex-wrap items-start gap-4">
      <div className="flex min-w-0 flex-[2_1_560px] flex-col gap-4">
        <Panel className="flex flex-col gap-3 px-5 py-[18px]">
          <SectionTitle>{t("Commits recentes")}</SectionTitle>
          {error ? <div className="text-[13px] text-pill-bad">{errText(error)}</div> : null}
          {h && !h.git_repo ? (
            <div className="text-[13px] text-ax-text-2">{t("A pasta do projeto não é um repositório Git.")}</div>
          ) : null}
          {h && h.git_repo && h.commits.length === 0 ? (
            <div className="text-[13px] text-ax-text-2">{t("Ainda não há commits.")}</div>
          ) : null}
          <ul className="m-0 flex list-none flex-col gap-1 p-0">
            {(h?.commits ?? []).map((c: Commit) => (
              <li
                key={c.hash}
                className="flex flex-wrap items-center gap-x-3 gap-y-1 border-b border-ax-line py-2 last:border-b-0"
              >
                <span className="font-mono text-[12.5px] text-ax-text-code">{c.short}</span>
                <span className="min-w-0 flex-[1_1_240px] text-sm">
                  {c.subject}
                  {c.refs ? <span className="ml-2 text-xs text-ax-faint">({c.refs})</span> : null}
                </span>
                <span className="text-xs text-ax-faint">
                  {when(c.date)} · {c.author}
                </span>
                <Button variant="outline" size="sm" onClick={() => setRev(c.short)}>
                  {t("Restaurar esta")}
                </Button>
              </li>
            ))}
          </ul>
        </Panel>
        <Panel className="flex flex-col gap-3 px-5 py-[18px]">
          <SectionTitle>{t("Ações do app neste projeto")}</SectionTitle>
          {(h?.activity ?? []).length === 0 ? (
            <div className="text-[13px] text-ax-text-2">{t("Nenhuma ação registrada ainda.")}</div>
          ) : (
            <ul className="m-0 flex list-none flex-col gap-1.5 p-0 text-[13px]">
              {(h?.activity ?? []).map((a) => (
                <li key={a.id} className="flex flex-wrap gap-x-3">
                  <span className="text-ax-faint">{when(a.at)}</span>
                  <span className={a.status === "error" ? "font-semibold text-pill-bad" : "font-semibold"}>
                    {a.action}
                  </span>
                  <span className="min-w-0 flex-1 text-ax-text-2 [overflow-wrap:anywhere]">{a.detail}</span>
                </li>
              ))}
            </ul>
          )}
        </Panel>
      </div>
      <RestorePanel id={id} rev={rev} setRev={setRev} className="flex-[1_1_360px]" />
    </section>
  );
}

export function RestorePanel({
  id,
  rev,
  setRev,
  className,
}: {
  id: string;
  rev: string;
  setRev: (v: string) => void;
  className?: string;
}) {
  const [dest, setDest] = useState("");
  const restore = useProjectRestore(id);
  const restoreOp = useLatestOp("restore");
  const missing = [!rev.trim() ? t("versão (commit ou tag)") : "", !dest.trim() ? t("pasta de destino") : ""].filter(Boolean);
  async function choose() {
    if (!inTauri) return setDest("X:\\Restauracao\\MeuJogo-v1");
    const picked = await pickFolder(t("Pasta nova ou vazia para a versão restaurada"));
    if (picked) setDest(picked);
  }
  return (
    <Panel className={`flex min-w-0 flex-col gap-3 px-5 py-[18px] ${className ?? ""}`}>
      <SectionTitle>{t("Restaurar uma versão")}</SectionTitle>
      <div className="text-[13px] leading-normal text-ax-text-2">
        {t("Faz um clone do projeto numa pasta nova ou vazia, fora do projeto, troca para a versão escolhida, baixa do backend os arquivos grandes daquela versão e confere por SHA-256. A pasta do projeto não é tocada e nada é sobrescrito.")}
      </div>
      <Field
        id="restore-rev"
        label={t("Commit ou tag")}
        value={rev}
        onChange={setRev}
        placeholder={t("v1.2  ou  main~3  ou  a1b2c3d")}
        hint={t("Tag, branch, hash ou main~3 (três commits antes do último). Ou clique em Restaurar esta na lista.")}
      />
      <Field
        id="restore-dest"
        label={t("Pasta de destino")}
        value={dest}
        onChange={setDest}
        placeholder="X:\Restauracao\MeuJogo-v1"
        hint={t("Nova ou vazia; o app cria se não existir.")}
      >
        <Button variant="outline" onClick={() => void choose()}>
          <FolderOpen className="size-4" />
          {t("Escolher…")}
        </Button>
      </Field>
      <div className="flex flex-wrap items-center gap-3">
        <ConfirmButton
          size="default"
          variant="default"
          disabled={missing.length > 0 || !inTauri}
          pending={restore.isPending}
          pendingLabel={t("Restaurando… pode levar minutos")}
          confirmLabel={t("Restaurar esta versão?")}
          description={t("Clona o projeto em {dest}, traz a versão {rev} e baixa do backend os arquivos grandes dela. A pasta do projeto não é tocada.", { dest: dest.trim(), rev: rev.trim() })}
          onConfirm={() =>
            restore.mutate(
              { rev: rev.trim(), dest: dest.trim() },
              {
                onSuccess: (r) =>
                  void resultDialog({
                    tone: "success",
                    title: t("Versão restaurada"),
                    description: t("Pronto em {dest}. {n} objetos LFS conferidos por SHA-256.", { dest: r.dest, n: r.objects }),
                    details: r.steps.map((s) => `✓ ${s}`),
                    logFile: restoreOp?.logFile,
                  }),
                onError: (e) =>
                  void resultDialog({
                    tone: "error",
                    title: t("A restauração parou"),
                    description: errText(e),
                    logFile: restoreOp?.logFile,
                  }),
              },
            )
          }
        >
          {t("Clonar e restaurar")}
        </ConfirmButton>
        <MissingNote items={inTauri ? missing : [...missing, t("abrir no app")]} />
      </div>
      {restore.isPending && restoreOp?.status === "running" ? (
        <OpCard op={restoreOp} defaultOpen />
      ) : null}
      {restore.data ? (
        <div className="flex flex-col gap-1 text-[13px] text-ax-text-2">
          {restore.data.steps.map((s) => (
            <div key={s}>✓ {s}</div>
          ))}
          <div className="font-semibold text-pill-ok [overflow-wrap:anywhere]">
            {t("Pronto em {dest}", { dest: restore.data.dest })}
          </div>
        </div>
      ) : null}
      <CodeBlock>{`axp project restore ${id} --rev ${rev.trim() || "<versão>"} --to ${dest.trim() || "<pasta nova>"}`}</CodeBlock>
    </Panel>
  );
}

/* ------------------------------------ AGENTS.md ------------------------------------ */

export function AgentsPanel({ id, agentEnv }: { id: string; agentEnv: string }) {
  const [text, setText] = useState<string | null>(null);
  async function copy() {
    try {
      const txt = inTauri ? await core.projectAgents(id) : exampleAgents;
      setText(txt);
      await navigator.clipboard.writeText(txt);
      toast.success(t("Instruções copiadas"), {
        description: t("Cole no AGENTS.md do projeto. O app não grava nada no projeto."),
      });
    } catch (e) {
      toast.error(t("Não foi possível copiar"), { description: errText(e) });
    }
  }
  return (
    <Panel className="flex flex-col gap-2.5 px-5 py-[18px]">
      <SectionTitle>{t("Agentes na nuvem")}</SectionTitle>
      <div className="text-[13px] leading-normal text-ax-text-2">
        {t("Eles não alcançam o store LFS deste PC: clonam só o código e os ponteiros LFS.")}
      </div>
      <CodeBlock>{agentEnv}</CodeBlock>
      <Button variant="outline" className="self-start" onClick={() => void copy()}>
        {t("Copiar instruções para AGENTS.md")}
      </Button>
      {text ? (
        <details>
          <summary className="cursor-pointer text-[13px] text-ax-link">{t("Ver o texto copiado")}</summary>
          <CodeBlock className="mt-2 whitespace-pre-wrap">{text}</CodeBlock>
        </details>
      ) : null}
    </Panel>
  );
}
