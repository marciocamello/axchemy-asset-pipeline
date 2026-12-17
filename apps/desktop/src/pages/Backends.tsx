import { useState } from "react";
import { toast } from "sonner";
import { CoreError, inTauri } from "@/data/api";
import { useBackendList, useProjects, useRemoveBackend, useTestBackend } from "@/data/queries";
import { KIND_INFO, KINDS, TEST_PILL } from "@/data/lfs";
import type { BackendView, CoreBackendKind, TestResult } from "@/data/schemas";
import { t } from "@/i18n";
import { Button } from "@/components/ui/button";
import {
  Code,
  CodeBlock,
  ConfirmButton,
  ExampleTag,
  HelpPanel,
  HelpStep,
  LoadingBlock,
  PageHeader,
  Panel,
  SectionTitle,
  StatusPill,
  Table,
  Term,
  Th,
  cellClass,
  notYet,
} from "@/components/common";
import { AddBackendForm } from "@/components/lfs/AddBackendForm";
import { MigratePanel } from "@/components/lfs/MigratePanel";

export function BackendsPage() {
  const { data: backends, error: backendsError } = useBackendList();
  const { data: projects } = useProjects();
  const [adding, setAdding] = useState<CoreBackendKind | null>(null);
  const [tests, setTests] = useState<Record<string, TestResult | "running">>({});
  const test = useTestBackend();
  const remove = useRemoveBackend();

  if (!backends) return <LoadingBlock label={t("Carregando os backends…")} error={backendsError} />;

  async function runTest(id: string) {
    if (!inTauri) return notYet(t("Testar conexão (só no app)"), "003");
    setTests((prev) => ({ ...prev, [id]: "running" }));
    try {
      const r = await test.mutateAsync(id);
      setTests((prev) => ({ ...prev, [id]: r }));
    } catch (e) {
      setTests((prev) => ({
        ...prev,
        [id]: { status: "error", message: e instanceof CoreError ? e.message : String(e) },
      }));
    }
  }

  async function testAll() {
    if (!inTauri) return notYet(t("Testar todos (só no app)"), "003");
    for (const b of backends ?? []) await runTest(b.id);
  }

  function removeBackend(b: BackendView) {
    if (!inTauri) return notYet(t("Remover backend (só no app)"), "003");
    remove.mutate(b.id, {
      onSuccess: (r) =>
        toast.success(t("Backend '{id}' tirado do cadastro", { id: r.backend.id }), {
          description: `${t("Nada foi apagado no store.")} ${r.cli}`,
        }),
      onError: (e) =>
        toast.error(t("Não foi possível remover"), {
          description: e instanceof CoreError ? e.message : String(e),
        }),
    });
  }

  const projectOptions = (projects ?? []).map((p) => ({
    id: p.id,
    name: p.name,
    backend: backends.find((b) => b.projects.includes(p.id))?.id,
  }));
  const contract = backends[0]
    ? JSON.stringify(
        {
          id: backends[0].id,
          name: backends[0].name,
          kind: backends[0].kind,
          url: backends[0].url,
          created_at: backends[0].created_at,
        },
        null,
        2,
      )
    : JSON.stringify(
        {
          id: "forgejo-casa",
          name: "Forgejo de casa",
          kind: "forgejo",
          url: "https://git.exemplo.com/dono/meujogo.git/info/lfs",
        },
        null,
        2,
      );

  return (
    <>
      <PageHeader
        label={t("Integrações")}
        title={t("Backends LFS")}
        actions={
          <>
            <Button variant="outline" disabled={backends.length === 0} onClick={() => void testAll()}>
              {t("Testar todos")}
            </Button>
            <Button onClick={() => setAdding(adding ? null : "local")}>{t("+ Adicionar backend")}</Button>
          </>
        }
      />
      <p className="m-0 max-w-[820px] text-[15px] leading-[1.6] text-ax-text-2">
        {t("Todo backend é só um")}{" "}
        <Term tip={t("Endereço que o Git LFS usa, gravado no .lfsconfig do projeto.")}>lfs.url</Term>{" "}
        {t("e uma credencial. O app escreve o .lfsconfig, testa a conexão e move os objetos quando você troca.")}
      </p>

      <HelpPanel id="backends">
        <HelpStep n={1}>
          <span className="font-semibold text-ax-text">{t("O que é um backend LFS:")}</span>{" "}
          {t("o lugar onde ficam os arquivos grandes do projeto (texturas, modelos, áudio). O código continua no repositório Git; o Git LFS guarda só um ponteiro e manda o arquivo para o backend.")}
        </HelpStep>
        <HelpStep n={2}>
          <span className="font-semibold text-ax-text">{t("Como escolher:")}</span>
          <ul className="m-0 mt-1 flex list-disc flex-col gap-1 pl-5">
            <li>
              <span className="font-semibold">{t("Store local em pasta")}</span>
              {t(": o mais simples e rápido. Uma pasta num disco interno ou externo, por exemplo")}{" "}
              <Code>X:\LFSStore</Code>.
            </li>
            <li>
              <span className="font-semibold">{t("GitHub, Forgejo ou Azure")}</span>
              {t(": no mesmo servidor do código, acessível de outras máquinas; pode ter cota de espaço.")}
            </li>
            <li>
              <span className="font-semibold">{t("HTTP genérico")}</span>
              {t(": qualquer servidor Git LFS (GitLab, rudolfs etc.).")}
            </li>
          </ul>
        </HelpStep>
        <HelpStep n={3}>
          {t("Clique em")} <span className="font-semibold">{t("+ Adicionar backend")}</span>
          {t(", preencha os campos e use")} <span className="font-semibold">{t("Testar")}</span>{" "}
          {t("para conferir a conexão.")}
        </HelpStep>
        <HelpStep n={4}>
          {t("Dá para trocar depois: em")}{" "}
          <span className="font-semibold">{t("Migrar projeto entre backends")}</span>{" "}
          {t("o app copia os objetos, confere e só então troca o .lfsconfig.")}
        </HelpStep>
      </HelpPanel>

      {adding ? (
        <AddBackendForm
          key={adding}
          initialKind={adding}
          onCancel={() => setAdding(null)}
          onDone={(r) => {
            setAdding(null);
            void runTest(r.backend.id);
          }}
        />
      ) : null}

      {backends.length === 0 ? (
        <Panel>
          <div className="px-5 pt-[18px] pb-2">
            <SectionTitle>{t("Nenhum backend cadastrado")}</SectionTitle>
            <div className="mt-1 flex flex-wrap items-center gap-3 text-[13px] text-ax-text-2">
              {t("Cadastre o primeiro backend: um store local em pasta é o mais simples.")}
              <Button size="sm" onClick={() => setAdding("local")}>
                {t("Cadastrar store local")}
              </Button>
            </div>
          </div>
          <Table minWidth={900}>
            <thead>
              <tr>
                <Th className="w-[22%]">{t("Tipo")}</Th>
                <Th className="w-[34%]">URL</Th>
                <Th className="w-[9%]">Locks</Th>
                <Th className="w-[12%]">{t("Outras máquinas")}</Th>
                <Th className="w-[13%]">{t("Custo")}</Th>
                <Th className="w-[10%]">
                  <span className="sr-only">{t("Ação")}</span>
                </Th>
              </tr>
            </thead>
            <tbody>
              {KINDS.map((k, i) => {
                const info = KIND_INFO[k];
                const last = i === KINDS.length - 1;
                return (
                  <tr key={k}>
                    <th scope="row" className={cellClass(last, "text-left font-semibold")}>
                      {info.label}
                      <div className="text-xs font-normal text-ax-faint">{info.subtitle}</div>
                    </th>
                    <td className={cellClass(last, "font-mono text-[12.5px] text-ax-text-code")}>
                      {info.urlHint}
                    </td>
                    <td className={cellClass(last)}>
                      {info.locks ? <StatusPill status={info.locks} /> : info.locksText}
                    </td>
                    <td className={cellClass(last)}>
                      <StatusPill status={info.otherMachines} />
                    </td>
                    <td className={cellClass(last, "text-[13px]")}>{info.cost}</td>
                    <td className={cellClass(last)}>
                      <Button size="sm" variant="outline" onClick={() => setAdding(k)}>
                        {t("Cadastrar")}
                      </Button>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </Table>
        </Panel>
      ) : (
        <Panel>
          {!inTauri ? (
            <div className="px-5 pt-4">
              <ExampleTag />
            </div>
          ) : null}
          <Table minWidth={1000} fixed>
            <thead>
              <tr>
                <Th className="w-[15%]">{t("Backend")}</Th>
                <Th className="w-[26%]">URL</Th>
                <Th className="w-[7%]">Locks</Th>
                <Th className="w-[9%]">{t("Outras máquinas")}</Th>
                <Th className="w-[19%]">{t("Conexão")}</Th>
                <Th className="w-[13%]">{t("Projetos")}</Th>
                <Th className="w-[11%]">
                  <span className="sr-only">{t("Ações")}</span>
                </Th>
              </tr>
            </thead>
            <tbody>
              {backends.map((b, i) => {
                const info = KIND_INFO[b.kind];
                const last = i === backends.length - 1;
                const res = tests[b.id];
                return (
                  <tr key={b.id}>
                    <th scope="row" className={cellClass(last, "text-left font-semibold")}>
                      {b.name}
                      <div className="text-xs font-normal text-ax-faint">
                        {b.id} · {info.label}
                      </div>
                    </th>
                    <td
                      className={cellClass(
                        last,
                        "font-mono text-[12.5px] text-ax-text-code [overflow-wrap:anywhere]",
                      )}
                    >
                      {b.url}
                      {b.shared ? (
                        <div className="mt-1 font-sans text-xs text-ax-text-2">
                          {t("Um repositório por projeto")}
                          {b.repos.length
                            ? `: ${b.repos.map((r) => `${r.project} → ${r.repo ?? "?"}`).join(", ")}`
                            : "."}
                        </div>
                      ) : (
                        <div className="mt-1 font-sans text-xs text-ax-text-2">
                          {t("Repositório único (cadastro antigo)")}
                        </div>
                      )}
                    </td>
                    <td className={cellClass(last)}>
                      {info.locks ? <StatusPill status={info.locks} /> : info.locksText}
                    </td>
                    <td className={cellClass(last)}>
                      <StatusPill status={info.otherMachines} />
                    </td>
                    <td className={cellClass(last)}>
                      {res === "running" ? (
                        <span className="text-[13px] text-ax-text-2">{t("Testando…")}</span>
                      ) : res ? (
                        <div className="flex flex-col items-start gap-1">
                          <StatusPill status={TEST_PILL[res.status]} />
                          <span
                            title={res.message}
                            className="line-clamp-2 text-xs leading-snug text-ax-faint [overflow-wrap:anywhere]"
                          >
                            {res.message}
                          </span>
                          <button
                            type="button"
                            onClick={() => void runTest(b.id)}
                            className="cursor-pointer border-0 bg-transparent p-0 text-xs text-ax-link hover:text-ax-link-hover"
                          >
                            {t("Testar de novo")}
                          </button>
                        </div>
                      ) : (
                        <Button size="sm" variant="outline" onClick={() => void runTest(b.id)}>
                          {t("Testar")}
                        </Button>
                      )}
                    </td>
                    <td className={cellClass(last)}>
                      <StatusPill
                        status={
                          b.projects.length
                            ? { label: t("Em uso · {projects}", { projects: b.projects.join(", ") }), tone: "ok" }
                            : { label: t("Disponível"), tone: "mut" }
                        }
                      />
                    </td>
                    <td className={cellClass(last)}>
                      <ConfirmButton
                        confirmLabel={t("Remover o backend {id}?", { id: b.id })}
                        description={t("Tira só do cadastro do app. Nenhum objeto é apagado do store ou do servidor.")}
                        actionLabel={t("Remover")}
                        pending={remove.isPending && remove.variables === b.id}
                        pendingLabel={t("Removendo…")}
                        disabled={b.projects.length > 0 || remove.isPending}
                        title={
                          b.projects.length
                            ? t("Em uso: troque o backend do projeto antes de remover")
                            : t("Tira do cadastro; nada é apagado no store")
                        }
                        onConfirm={() => removeBackend(b)}
                      >
                        {t("Remover")}
                      </ConfirmButton>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </Table>
        </Panel>
      )}

      <section className="flex flex-wrap items-start gap-4">
        <MigratePanel
          className="flex-[1_1_440px]"
          projects={projectOptions}
          backends={backends}
        />

        <details className="group flex-[1_1_440px] rounded-xl border border-ax-line bg-ax-card px-[22px] py-4">
          <summary className="flex cursor-pointer list-none items-center gap-2 text-sm font-semibold text-ax-text-2 select-none">
            <span className="inline-block transition-transform group-open:rotate-90" aria-hidden>
              ›
            </span>
            {t("Avançado: contrato de um backend")}
          </summary>
          <div className="mt-3 flex flex-col gap-3">
          <div className="text-sm leading-normal text-ax-text-2">
            {backends[0]
              ? t("É isto no config.json (backend '{id}'). Adicionar um novo é escrever isto, sem plugin.", { id: backends[0].id })
              : t("Um registro no config.json por backend. Adicionar um novo é escrever isto, sem plugin.")}
          </div>
          <CodeBlock className="leading-[1.65]">{contract}</CodeBlock>
          <div className="text-[13px] text-ax-faint">
            {t("Perforce (V2) e Lore (V3) entram aqui quando forem implementados.")}
          </div>
          </div>
        </details>
      </section>
    </>
  );
}
