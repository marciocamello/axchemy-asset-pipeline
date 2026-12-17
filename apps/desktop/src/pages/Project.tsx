import { useState } from "react";
import { Link, useParams } from "react-router";
import { useBackendList, useLfsStatus, useProject } from "@/data/queries";
import { humanBytes } from "@/data/lfs";
import { num, t } from "@/i18n";
import type { LfsStatus, ProjectDetail, StorageTarget, Tone } from "@/data/schemas";
import { MigratePanel } from "@/components/lfs/MigratePanel";
import {
  AgentsPanel,
  BackupTab,
  HistoryTab,
  IntegrityPanel,
  SyncPanel,
  openProjectFolder,
} from "@/components/project/ProjectActions";
import { Button } from "@/components/ui/button";
import { FolderOpen } from "lucide-react";
import { cn } from "@/lib/utils";
import {
  CodeBlock,
  ExampleTag,
  Label,
  LoadingBlock,
  PageHeader,
  Panel,
  PendingButton,
  Pill,
  SectionTitle,
  StatusPill,
  Table,
  Th,
  WarnBox,
  cellClass,
} from "@/components/common";

const tabs = [
  "Resumo",
  "Regras de armazenamento",
  "LFS",
  "Backup",
  "Histórico e restauração",
] as const;

const targetTone: Record<StorageTarget, Tone> = {
  Git: "mut",
  LFS: "ok",
  Drive: "inf",
  Ignorado: "mut",
};

export function ProjectPage() {
  const { id = "" } = useParams();
  const { data, isPending } = useProject(id);
  const [tab, setTab] = useState<(typeof tabs)[number]>("Resumo");
  /** Painel de ação aberto pelos botões do topo. */
  const [action, setAction] = useState<"check" | "sync" | null>(null);
  const { data: lfs } = useLfsStatus(id);

  if (isPending) return null;
  if (!data) {
    return (
      <>
        <PageHeader label={t("Projeto")} title={t("Projeto não encontrado")} />
        <p className="m-0 text-ax-text-2">
          {t("Não há projeto registrado com o id")} <span className="font-mono">{id}</span>.{" "}
          <Link to="/projetos">{t("Ver a lista de projetos")}</Link>
        </p>
      </>
    );
  }

  return (
    <>
      <PageHeader
        breadcrumb={
          <>
            <Link to="/projetos" className="text-ax-text-2">
              {t("Projetos")}
            </Link>{" "}
            / {data.name}
          </>
        }
        label={data.subtitle}
        title={data.name}
        actions={
          <>
            <Button variant="outline" onClick={() => void openProjectFolder(data.id)}>
              <FolderOpen className="size-4" />
              {t("Abrir pasta")}
            </Button>
            <Button
              variant={action === "check" ? "default" : "outline"}
              onClick={() => setAction(action === "check" ? null : "check")}
            >
              {t("Verificar integridade")}
            </Button>
            <Button
              variant={action === "sync" ? "default" : "outline"}
              onClick={() => setAction(action === "sync" ? null : "sync")}
            >
              {t("Sincronizar")}
            </Button>
          </>
        }
      />

      <div className="-mt-3 font-mono text-[13px] text-ax-text-2 [overflow-wrap:anywhere]">
        {data.path}
      </div>

      {action === "check" ? (
        <IntegrityPanel id={data.id} onClose={() => setAction(null)} />
      ) : action === "sync" ? (
        <SyncPanel id={data.id} onClose={() => setAction(null)} />
      ) : null}

      <nav aria-label={t("Seções do projeto")} className="flex flex-wrap gap-6 border-b border-ax-line">
        {tabs.map((name) => (
          <button
            key={name}
            type="button"
            aria-current={tab === name ? "page" : undefined}
            onClick={() => setTab(name)}
            className={cn(
              "-mb-px cursor-pointer border-0 border-b-2 bg-transparent px-0.5 py-3 text-sm font-semibold",
              tab === name
                ? "border-ax-accent text-ax-link"
                : "border-transparent text-ax-text-2 hover:text-ax-text",
            )}
          >
            {t(name)}
          </button>
        ))}
      </nav>

      {tab === "LFS" ? (
        <LfsTab projectId={data.id} projectName={data.name} lfsconfig={data.lfsconfig} />
      ) : tab === "Backup" ? (
        <BackupTab id={data.id} lfsBackend={lfs?.backend ?? null} />
      ) : tab === "Histórico e restauração" ? (
        <HistoryTab id={data.id} />
      ) : tab === "Regras de armazenamento" ? (
        <RulesPanel data={data} />
      ) : (
        <>
      <section className="grid grid-cols-1 gap-4 lg:grid-cols-3">
        {data.cards.map((c) => (
          <Panel key={c.label} className="flex flex-col gap-2.5 px-5 py-[18px]">
            <Label>{c.label}</Label>
            <div className="font-semibold">{c.title}</div>
            <div className="font-mono text-[13px] text-ax-text-code [overflow-wrap:anywhere]">
              {c.mono}
            </div>
            <div className="text-[13px] text-ax-text-2">{c.detail}</div>
            {c.status ? <StatusPill status={c.status} className="self-start" /> : null}
            {c.link?.to.startsWith("tab:") ? (
              <button
                type="button"
                className="cursor-pointer self-start border-0 bg-transparent p-0 text-[13px] text-ax-link hover:text-ax-link-hover"
                onClick={() => setTab(c.link!.to.slice(4) as (typeof tabs)[number])}
              >
                {c.link.label}
              </button>
            ) : c.link ? (
              <Link to={c.link.to} className="text-[13px]">
                {c.link.label}
              </Link>
            ) : null}
          </Panel>
        ))}
      </section>

      <section className="flex flex-wrap items-start gap-4">
        <div className="flex min-w-0 flex-[1_1_420px] flex-col gap-4">
          <LfsConfigPanel text={data.lfsconfig} />
        </div>
        <div className="flex min-w-0 flex-[1_1_420px] flex-col gap-4">
          <AgentsPanel id={data.id} agentEnv={data.agentEnv} />
        </div>
      </section>
        </>
      )}
    </>
  );
}

function LfsConfigPanel({ text, bom = false }: { text: string | null; bom?: boolean }) {
  return (
    <Panel className="flex flex-col gap-2.5 px-5 py-[18px]">
      <div className="flex items-center justify-between">
        <SectionTitle>.lfsconfig</SectionTitle>
        {text === null ? (
          <Pill tone="mut">{t("Ausente")}</Pill>
        ) : bom ? (
          <Pill tone="warn">{t("Com BOM")}</Pill>
        ) : (
          <Pill tone="ok">{t("Gravado")}</Pill>
        )}
      </div>
      {text !== null ? (
        <>
          <CodeBlock className="leading-[1.6]">{text}</CodeBlock>
          <div className="text-[13px] leading-normal text-ax-text-2">
            {bom
              ? t("Outro editor gravou este arquivo com BOM. Aplicar um backend regrava sem BOM.")
              : t("Salvo em UTF-8 sem BOM. O app avisa se outro editor gravar com BOM.")}
          </div>
        </>
      ) : (
        <div className="text-[13px] leading-normal text-ax-text-2">
          {t("Ainda não existe. É gravado quando você aplica um backend na aba LFS.")}
        </div>
      )}
    </Panel>
  );
}

function statusRows(st: LfsStatus, backendName?: string): [string, React.ReactNode][] {
  return [
    [t("Endereço LFS (lfs.url)"), st.lfsconfig.url ?? t("sem .lfsconfig")],
    [
      t("Backend"),
      st.backend ? `${backendName ?? st.backend} (${st.backend})` : st.lfsconfig.url ? t("URL fora do cadastro") : "—",
    ],
    [t("Repositório Git"), st.git_repo ? t("sim, na raiz da pasta") : t("não (só o .lfsconfig pode ser gravado)")],
    [t("Objetos LFS"), st.git_repo ? `${num(st.objects)} (${humanBytes(st.bytes)})` : "—"],
  ];
}

function LfsTab({
  projectId,
  projectName,
  lfsconfig,
}: {
  projectId: string;
  projectName: string;
  lfsconfig: string | null;
}) {
  const { data: st, error } = useLfsStatus(projectId);
  const { data: backends } = useBackendList();
  if (error) {
    return (
      <WarnBox className="px-5 py-4 text-sm text-ax-warn">
        {t("Não foi possível ler o estado do LFS: {msg}", { msg: error.message })}
      </WarnBox>
    );
  }
  if (!st || !backends) return <LoadingBlock label={t("Lendo o estado do LFS…")} error={error} />;
  const name = backends.find((b) => b.id === st.backend)?.name;
  return (
    <section className="flex flex-wrap items-start gap-4">
      <div className="flex min-w-0 flex-[1_1_420px] flex-col gap-4">
        <Panel className="flex flex-col gap-3 px-5 py-[18px]">
          <SectionTitle>{t("Estado do LFS")}</SectionTitle>
          <dl className="m-0 grid grid-cols-[130px_1fr] gap-x-3 gap-y-2 text-sm">
            {statusRows(st, name).map(([k, v]) => (
              <div key={k} className="contents">
                <dt className="text-ax-text-2">{k}</dt>
                <dd className="m-0 font-mono text-[12.5px] [overflow-wrap:anywhere]">{v}</dd>
              </div>
            ))}
          </dl>
          <CodeBlock>{`axp lfs status ${projectId}`}</CodeBlock>
        </Panel>
        <LfsConfigPanel text={st.lfsconfig.text ?? lfsconfig} bom={st.lfsconfig.bom} />
      </div>
      <MigratePanel
        className="flex-[1_1_420px]"
        title={st.backend || st.lfsconfig.url ? t("Trocar de backend") : t("Aplicar um backend")}
        projects={[{ id: projectId, name: projectName, backend: st.backend ?? undefined }]}
        backends={backends}
        fixedProject={projectId}
      />
    </section>
  );
}

function RulesPanel({ data }: { data: ProjectDetail }) {
  return (
    <section className="flex flex-col gap-4">
      <WarnBox className="px-5 py-3.5 text-[13px] leading-[1.55] text-ax-warn-text">
        {t("Por enquanto esta tabela é o modelo Unreal 5 de exemplo: o app ainda não lê nem grava o .gitattributes e o .gitignore do projeto. Isso vem numa spec própria (backlog B-003).")}
      </WarnBox>
      <Panel className="flex-[2_1_600px]">
          <div className="flex flex-wrap items-center justify-between gap-2 px-5 pt-[18px] pb-2">
            <div>
              <div className="flex flex-wrap items-center gap-2">
                <SectionTitle>{t("Regras de armazenamento")}</SectionTitle>
                <ExampleTag show={data.rulesAreExample} />
              </div>
              <div className="mt-1 text-[13px] text-ax-text-2">
                {t("Geram o .gitattributes e o .gitignore. Modelo: {name}.", { name: data.rulesTemplate })}
              </div>
            </div>
            <PendingButton action={t("+ Regra")} spec={t("as regras de armazenamento (B-003)")} />
          </div>
          <Table minWidth={640}>
            <thead>
              <tr>
                <Th className="w-[32%]">{t("Padrão")}</Th>
                <Th className="w-[24%]">{t("Tipo")}</Th>
                <Th className="w-[14%]">{t("Destino")}</Th>
                <Th className="w-[30%]">{t("Observação")}</Th>
              </tr>
            </thead>
            <tbody>
              {data.rules.map((r, i) => {
                const last = i === data.rules.length - 1;
                return (
                  <tr key={r.pattern}>
                    <td className={cellClass(last, "font-mono text-[13px]")}>{r.pattern}</td>
                    <td className={cellClass(last)}>{r.kind}</td>
                    <td className={cellClass(last)}>
                      <Pill tone={targetTone[r.target]}>{t(r.target)}</Pill>
                    </td>
                    <td className={cellClass(last, "text-[13px] text-ax-text-2")}>{r.note}</td>
                  </tr>
                );
              })}
            </tbody>
          </Table>
        </Panel>

    </section>
  );
}
