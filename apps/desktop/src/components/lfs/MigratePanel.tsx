import { useState } from "react";
import { Check } from "lucide-react";
import { toast } from "sonner";
import { CoreError, inTauri } from "@/data/api";
import { useLfsPlan, useLfsUse } from "@/data/queries";
import {
  REPO_RE,
  STEP_LABEL,
  humanBytes,
  planSummary,
  repoOwner,
  sourceLabel,
  suggestRepo,
  urlFor,
} from "@/data/lfs";
import type { BackendView, LfsApplied, MigrationPlan } from "@/data/schemas";
import { num, t } from "@/i18n";
import { Button } from "@/components/ui/button";
import { Link } from "react-router";
import { AddBackendForm } from "@/components/lfs/AddBackendForm";
import { OpCard } from "@/components/activity/ActivityDock";
import { resultDialog } from "@/components/common/dialogs";
import { useLatestOp } from "@/data/ops";
import {
  CodeBlock,
  ConfirmButton,
  Field,
  InlineAdd,
  MissingNote,
  Panel,
  SectionTitle,
  SelectField,
  WarnBox,
  notYet,
} from "@/components/common";

export type ProjectOption = { id: string; name: string; backend?: string };

/** Textos traduzidos na hora de desenhar (`t(s.text)`); as chaves estão em i18n/en/lfs.ts. */
const designSteps = [
  { code: "git lfs fetch --all", text: "do backend atual (pulado se tudo já está na pasta)" },
  { code: "git lfs push --all", text: "para o novo" },
  { text: "Confere SHA-256 de cada objeto nos dois lados" },
  { text: "Só então reescreve o .lfsconfig (o commit fica com você)" },
];

/**
 * Aplicar ou trocar o backend LFS de um projeto: simula (`axp lfs use --dry-run`) e executa
 * (`axp lfs use`). Com `fixedProject`, o projeto não é escolhido (aba LFS do projeto).
 */
export function MigratePanel({
  projects,
  backends,
  fixedProject,
  title = t("Migrar projeto entre backends"),
  className,
}: {
  projects: ProjectOption[];
  backends: BackendView[];
  fixedProject?: string;
  title?: string;
  className?: string;
}) {
  // Nada vem pré-selecionado: o usuário escolhe o projeto e o destino.
  const [picked, setPicked] = useState("");
  const project = fixedProject ?? (projects.some((p) => p.id === picked) ? picked : "");
  const setProject = setPicked;
  const current = projects.find((p) => p.id === project);
  const [backend, setBackend] = useState("");
  const chosenView = backends.find((b) => b.id === backend);
  const chosen = chosenView ? backend : "";
  // Repositório deste projeto no backend compartilhado (`<store>/<repo>.git`).
  const bound = chosenView?.repos.find((r) => r.project === project)?.repo;
  const [repoText, setRepoText] = useState<string | null>(null);
  const repo = repoText ?? bound ?? suggestRepo(current?.name ?? project);
  const repoErr =
    chosenView?.shared && !REPO_RE.test(repo)
      ? t("Use letras, dígitos, '.', '_' e '-' (ex.: MeuJogo).")
      : chosenView?.shared && repoOwner(chosenView, repo, project)
        ? t("Esse repositório já é do projeto '{id}'. Escolha outro nome.", { id: repoOwner(chosenView, repo, project) ?? "" })
        : null;
  const [fromLocal, setFromLocal] = useState(false);
  const [adding, setAdding] = useState(false);

  const [plan, setPlan] = useState<MigrationPlan | null>(null);
  const [result, setResult] = useState<LfsApplied | null>(null);
  const [failure, setFailure] = useState<string | null>(null);
  const planM = useLfsPlan();
  const useM = useLfsUse();
  const planOp = useLatestOp("lfs-plan");
  const useOp = useLatestOp("lfs-use");
  const liveOp = useM.isPending ? useOp : planM.isPending ? planOp : undefined;

  const reset = () => {
    setPlan(null);
    setResult(null);
    setFailure(null);
  };
  const ready = !!project && !!chosen && !repoErr;
  const repoArg = chosenView?.shared ? repo : null;
  const busy = planM.isPending || useM.isPending;

  function simulate() {
    if (!inTauri) return notYet(t("Simular migração (só no app)"), "003");
    reset();
    planM.mutate(
      { project, backend: chosen, repo: repoArg },
      {
        onSuccess: setPlan,
        onError: (e) => setFailure(e instanceof CoreError ? e.message : String(e)),
      },
    );
  }

  function run(acceptMissing = false) {
    if (!inTauri) return notYet(t("Migrar (só no app)"), "003");
    setFailure(null);
    useM.mutate(
      { project, backend: chosen, repo: repoArg, fromLocal, acceptMissing },
      {
        onSuccess: (r) => {
          setResult(r);
          const logFile = useOp?.logFile;
          if (r.blocked) {
            void resultDialog({
              tone: "warning",
              title: t("O .lfsconfig não foi trocado"),
              description: t("{n} objetos não estão nesta pasta nem no destino (só existiam na origem). Os que estavam na pasta já foram enviados e conferidos. Veja a lista no painel antes de decidir.", { n: num(r.missing.length) }),
              details: r.missing.slice(0, 50).map((m) => `${m.oid.slice(0, 12)} · ${m.name}`),
              logFile,
            });
            return;
          }
          if (r.plan.action === "migrate") {
            void resultDialog({
              tone: "success",
              title: t("Migração concluída"),
              description: t("{n} objetos ({size}) enviados e conferidos por SHA-256. O .lfsconfig agora aponta para {url}. Falta registrar no Git: os dois comandos estão no painel.", { n: num(r.plan.objects), size: humanBytes(r.plan.bytes), url: r.plan.to_url }),
              details: r.steps.map((s) => `✓ ${STEP_LABEL[s.step] ? t(STEP_LABEL[s.step]) : s.step}: ${s.detail}`),
              logFile,
            });
          }
          toast.success(
            r.plan.action === "migrate"
              ? t("{n} objetos migrados e conferidos", { n: num(r.plan.objects) })
              : r.plan.action === "write_config"
                ? t(".lfsconfig gravado")
                : t("Nada a fazer"),
            { description: r.cli },
          );
          if (r.warning) toast.warning(r.warning);
        },
        onError: (e) => {
          const msg = e instanceof CoreError ? e.message : String(e);
          setFailure(msg);
          void resultDialog({
            tone: "error",
            title: t("A migração não foi concluída"),
            description: (
              <>
                {msg}
                <span className="mt-2 block">
                  {t("Nada mudou no projeto: o .lfsconfig ficou como estava. O log mostra cada comando que rodou.")}
                </span>
              </>
            ),
            logFile: useOp?.logFile,
          });
        },
      },
    );
  }

  const cmd =
    `axp lfs use ${project || "<projeto>"} ${chosen || "<backend>"}` +
    (repoArg ? ` --repo ${repo}` : "") +
    (fromLocal ? " --from-local" : "");

  return (
    <Panel className={`flex flex-col gap-3.5 p-[22px] ${className ?? ""}`}>
      <SectionTitle>{title}</SectionTitle>
      <div className={`grid gap-3 ${fixedProject ? "grid-cols-1" : "grid-cols-2"}`}>
        {fixedProject ? null : (
          <SelectField
            id="mig-projeto"
            label={t("Projeto")}
            value={project}
            onChange={(v) => {
              setProject(v);
              reset();
            }}
            options={projects.map((p) => ({
              value: p.id,
              label: `${p.name} · ${backends.find((b) => b.id === p.backend)?.name ?? t("sem backend")}`,
            }))}
            empty={
              <>
                {t("Nenhum projeto registrado.")}{" "}
                <Link to="/novo" className="text-ax-link hover:text-ax-link-hover">
                  {t("Registre um projeto")}
                </Link>
                .
              </>
            }
          />
        )}
        <SelectField
          id="mig-para"
          label={t("Para")}
          value={chosen}
          onChange={(v) => {
            setBackend(v);
            setRepoText(null);
            reset();
          }}
          options={backends.map((b) => ({
            value: b.id,
            label: `${b.name} · ${b.id}${b.id === current?.backend ? ` ${t("(atual)")}` : ""}`,
          }))}
          empty={t("Nenhum backend cadastrado: use “+ Novo backend” logo abaixo.")}
        />
      </div>
      <InlineAdd label={t("+ Novo backend")} open={adding} onOpenChange={setAdding}>
        <AddBackendForm
          onDone={(r) => {
            setAdding(false);
            setBackend(r.backend.id);
            setRepoText(null);
            reset();
          }}
          onCancel={() => setAdding(false)}
        />
      </InlineAdd>

      {chosenView?.shared ? (
        <Field
          id="mig-repo"
          label={t("Repositório deste projeto no backend")}
          value={repo}
          onChange={(v) => {
            setRepoText(v);
            reset();
          }}
          placeholder="MeuJogo"
          error={repoErr}
          hint={
            <>
              {t("Cada projeto tem o próprio repositório no backend. URL:")}{" "}
              <span className="font-mono [overflow-wrap:anywhere]">{urlFor(chosenView, repo)}</span>
            </>
          }
        />
      ) : null}

      <label
        className={`flex items-start gap-2.5 text-sm ${chosen ? "cursor-pointer" : "cursor-not-allowed opacity-50"}`}
      >
        <input
          type="checkbox"
          className="mt-1"
          disabled={!chosen}
          checked={fromLocal && !!chosen}
          onChange={(e) => {
            setFromLocal(e.target.checked);
            setResult(null);
          }}
        />
        <span>
          {t("Usar só os arquivos desta pasta (não baixar da origem)")}
          <span className="block text-[13px] text-ax-text-2">
            {t("Para quando a origem LFS está inacessível (ex.: cota do GitHub estourada). O app envia o que está em .git\\lfs\\objects, confere e lista o que faltar antes de trocar o .lfsconfig.")}
            {chosen ? null : ` ${t("Escolha o backend de destino primeiro.")}`}
          </span>
        </span>
      </label>

      {liveOp && liveOp.status === "running" ? (
        <OpCard op={liveOp} defaultOpen />
      ) : result?.blocked ? (
        <WarnBox className="flex flex-col gap-2 px-4 py-3 text-[13px] leading-normal">
          <div className="font-semibold text-ax-warn">
            {t("O .lfsconfig não foi trocado: {n} objetos não estão nesta pasta nem no destino.", { n: num(result.missing.length) })}
          </div>
          <div className="text-ax-text-2">
            {t("Os objetos da pasta já foram enviados e conferidos. Os da lista abaixo só existiam na origem. Se trocar mesmo assim, esses arquivos ficam sem conteúdo no novo backend.")}
          </div>
          <ul className="m-0 max-h-48 list-none overflow-auto p-0 font-mono text-[12px] text-ax-text-code">
            {result.missing.slice(0, 200).map((m) => (
              <li key={m.oid} className="[overflow-wrap:anywhere]">
                {m.oid.slice(0, 12)} · {m.name} · {humanBytes(m.size)}
              </li>
            ))}
          </ul>
          <ConfirmButton
            size="default"
            className="self-start"
            confirmLabel={t("Trocar o backend mesmo faltando objetos?")}
            description={t("Os objetos da lista não existem em lugar nenhum que o app alcance. As versões que dependem deles vão abrir com ponteiros no lugar dos arquivos. Os demais já estão no destino e conferidos.")}
            tone="danger"
            pending={useM.isPending}
            pendingLabel={t("Aplicando…")}
            onConfirm={() => run(true)}
          >
            {t("Aceitar a lista e trocar o backend")}
          </ConfirmButton>
        </WarnBox>
      ) : result ? (
        <>
        <div className="text-sm">
          <span className="font-semibold text-ax-link">{t("Concluído:")}</span>{" "}
          {t("{project} agora usa", { project })}{" "}
          <span className="font-mono">{result.backend}</span>
          <div className="font-mono text-[12.5px] text-ax-text-2 [overflow-wrap:anywhere]">
            {result.plan.to_url}
          </div>
        </div>
        <ol className="m-0 flex list-none flex-col gap-1.5 p-0 text-sm">
          {result.steps.map((s) => (
            <li key={s.step} className="flex gap-2">
              <Check className="mt-0.5 size-4 flex-none text-ax-accent" aria-hidden />
              <span>
                <span className="font-semibold">{STEP_LABEL[s.step] ? t(STEP_LABEL[s.step]) : s.step}</span>
                <span className="text-ax-text-2"> · {s.detail}</span>
              </span>
            </li>
          ))}
          {result.steps.length === 0 ? (
            <li className="text-ax-text-2">{t("Nada a fazer: o projeto já usa este backend.")}</li>
          ) : null}
        </ol>
        </>
      ) : plan ? (
        <dl className="m-0 grid grid-cols-[90px_1fr] gap-x-3 gap-y-1.5 text-sm">
          <dt className="text-ax-text-2">{t("De")}</dt>
          <dd className="m-0 font-mono text-[12.5px] [overflow-wrap:anywhere]">
            {sourceLabel(plan.from)}
          </dd>
          <dt className="text-ax-text-2">{t("Para")}</dt>
          <dd className="m-0 font-mono text-[12.5px] [overflow-wrap:anywhere]">{plan.to_url}</dd>
          <dt className="text-ax-text-2">{t("Objetos")}</dt>
          <dd className="m-0">
            {num(plan.objects)} ({humanBytes(plan.bytes)})
          </dd>
          {plan.local_missing > 0 ? (
            <>
              <dt className="text-ax-text-2">{t("Na pasta")}</dt>
              <dd className="m-0 text-ax-warn">
                {t("faltam {n} objetos (só na origem)", { n: num(plan.local_missing) })}
              </dd>
            </>
          ) : null}
          <dt className="text-ax-text-2">{t("Plano")}</dt>
          <dd className="m-0">{planSummary(plan)}</dd>
        </dl>
      ) : (
        <ol className="m-0 pl-5 text-sm leading-[1.8] text-ax-text-code">
          {designSteps.map((s, i) => (
            <li key={i}>
              {s.code ? <span className="font-mono">{s.code}</span> : null} {t(s.text)}
            </li>
          ))}
        </ol>
      )}

      {failure ? (
        <WarnBox className="px-4 py-3 text-[13px] leading-normal text-ax-warn">
          {failure}
        </WarnBox>
      ) : null}

      {result && result.commit_hint.length > 0 ? (
        <div className="flex flex-col gap-1.5">
          <div className="text-[13px] text-ax-text-2">
            {t("O .lfsconfig mudou. Para registrar no Git, na pasta do projeto:")}
          </div>
          <CodeBlock>{result.commit_hint.join("\n")}</CodeBlock>
        </div>
      ) : (
        <CodeBlock>{plan ? cmd : `${cmd} --dry-run`}</CodeBlock>
      )}

      <div className="text-[13px] leading-normal text-ax-text-2">
        {t("Não reescreve histórico e não apaga nada no backend antigo. Liberar espaço lá é um passo separado.")}
        {useM.isPending ? ` ${t("Com muitos GB a migração pode levar vários minutos.")}` : ""}
      </div>
      <div className="flex flex-wrap gap-2">
        <Button variant="outline" disabled={!ready || busy} onClick={simulate}>
          {planM.isPending ? t("Simulando…") : t("Simular migração")}
        </Button>
        <ConfirmButton
          size="default"
          variant="default"
          confirmLabel={
            plan?.action === "write_config" ? t("Trocar o backend agora?") : t("Migrar agora?")
          }
          description={
            plan?.action === "write_config"
              ? t("Grava lfs.url = {url} no .lfsconfig. Nada é copiado.", { url: plan.to_url })
              : plan
                ? t("Envia {n} objetos ({size}) para {url}, confere cada um por SHA-256 e só no fim troca o .lfsconfig. Pode levar bastante tempo; o progresso aparece aqui e no painel Atividade. Se algo falhar, nada muda no projeto.", { n: num(plan.objects), size: humanBytes(plan.bytes), url: plan.to_url })
                : undefined
          }
          pending={useM.isPending}
          pendingLabel={
            plan?.action === "write_config" ? t("Aplicando…") : t("Migrando… pode levar minutos")
          }
          disabled={!ready || busy || !plan || plan.action === "nothing" || !!result}
          onConfirm={() => run()}
        >
          {plan?.action === "write_config" ? t("Aplicar backend") : t("Migrar")}
        </ConfirmButton>
        {!ready ? (
          <MissingNote
            className="self-center"
            items={[
              ...(project ? [] : [t("projeto")]),
              ...(chosen ? [] : [t("backend de destino")]),
              ...(repoErr ? [t("nome de repositório válido")] : []),
            ]}
          />
        ) : !plan && !result ? (
          <div className="self-center text-xs text-ax-text-2">{t("Simule antes de migrar.")}</div>
        ) : null}
      </div>
    </Panel>
  );
}
