import { useState } from "react";
import { Link, useNavigate } from "react-router";
import { Search } from "lucide-react";
import { useJobList, useProjects } from "@/data/queries";
import type { JobView, ProjectSummary } from "@/data/schemas";
import { Button } from "@/components/ui/button";
import {
  CodeBlock,
  LoadingBlock,
  PageHeader,
  Panel,
  Pill,
  StatusPill,
  Table,
  Th,
  cellClass,
  controlClass,
} from "@/components/common";
import { t } from "@/i18n";

function backupState(p: ProjectSummary, jobs: JobView[]) {
  const mine = jobs.filter((j) => j.source.kind === "project" && j.source.project === p.id);
  if (mine.length === 0) return { label: t("Sem backup"), tone: "mut" as const };
  const runs = mine.map((j) => j.last_run).filter((r) => !!r);
  if (runs.length === 0) return { label: t("Nunca rodou"), tone: "warn" as const };
  return runs.every((r) => r!.ok)
    ? { label: t("Backup ok"), tone: "ok" as const }
    : { label: t("Backup falhou"), tone: "bad" as const };
}

/** "Projetos" na sidebar: a lista. O projeto só abre ao clicar. */
export function ProjectsIndexPage() {
  const { data, error } = useProjects();
  const { data: jobs = [] } = useJobList();
  const [q, setQ] = useState("");
  const navigate = useNavigate();
  if (!data) return <LoadingBlock label={t("Carregando os projetos…")} error={error} />;

  if (data.length === 0) {
    return (
      <>
        <PageHeader label={t("Projetos")} title={t("Nenhum projeto ainda")} />
        <Panel className="flex flex-col gap-3 px-6 py-5">
          <div className="text-sm text-ax-text-2">
            {t("Registre a pasta de um repositório Git ou de um projeto Unreal pelo assistente ou pela CLI:")}
          </div>
          <CodeBlock>
            axp project create &lt;id&gt; --path &lt;{t("pasta do projeto")}&gt;
          </CodeBlock>
          <Button asChild className="self-start">
            <Link to="/novo">{t("+ Novo projeto")}</Link>
          </Button>
        </Panel>
      </>
    );
  }

  const term = q.trim().toLowerCase();
  const shown = term
    ? data.filter((p) =>
        [p.id, p.name, p.path, p.remote, p.lfsBackend]
          .filter(Boolean)
          .some((v) => v!.toLowerCase().includes(term)),
      )
    : data;

  return (
    <>
      <PageHeader
        label={t("Projetos")}
        title={data.length === 1 ? t("1 projeto") : t("{n} projetos", { n: data.length })}
        actions={
          <Button asChild>
            <Link to="/novo">{t("+ Novo projeto")}</Link>
          </Button>
        }
      />
      {data.length > 5 ? (
        <label className="relative flex max-w-md items-center">
          <Search className="pointer-events-none absolute left-3 size-4 text-ax-faint" aria-hidden />
          <span className="sr-only">{t("Buscar projeto")}</span>
          <input
            className={`${controlClass} pl-9`}
            value={q}
            onChange={(e) => setQ(e.target.value)}
            placeholder={t("Buscar por nome, id, pasta, remoto ou backend")}
          />
        </label>
      ) : null}
      <Panel>
        <Table minWidth={820}>
          <thead>
            <tr>
              <Th className="w-[22%]">{t("Projeto")}</Th>
              <Th className="w-[24%]">{t("Pasta")}</Th>
              <Th className="w-[20%]">{t("Código")}</Th>
              <Th className="w-[20%]">LFS</Th>
              <Th className="w-[14%]">Backup</Th>
            </tr>
          </thead>
          <tbody>
            {shown.map((p, i) => {
              const td = cellClass(i === shown.length - 1);
              return (
                <tr
                  key={p.id}
                  className="cursor-pointer hover:bg-ax-hover"
                  onClick={() => p.hasDetail && navigate(`/projetos/${p.id}`)}
                >
                  <th scope="row" className={`${td} text-left font-normal`}>
                    <Link
                      to={`/projetos/${p.id}`}
                      className="font-semibold text-ax-text no-underline hover:text-ax-link"
                      onClick={(e) => e.stopPropagation()}
                    >
                      {p.name}
                    </Link>
                    <div className="text-xs text-ax-faint">
                      {p.id} · {p.engine}
                    </div>
                  </th>
                  <td className={`${td} font-mono text-[12.5px] [overflow-wrap:anywhere]`}>
                    {p.path ?? "—"}
                  </td>
                  <td className={td}>
                    <div className="font-mono text-[12.5px] text-ax-text-code [overflow-wrap:anywhere]">
                      {p.repo}
                    </div>
                    {p.branch ? <div className="text-xs text-ax-faint">{t("branch {name}", { name: p.branch })}</div> : null}
                  </td>
                  <td className={td}>
                    <div>{p.lfsBackend}</div>
                    <div className="text-xs text-ax-faint [overflow-wrap:anywhere]">{p.lfsDetail}</div>
                  </td>
                  <td className={td}>
                    <div className="flex flex-col items-start gap-1">
                      <StatusPill status={backupState(p, jobs)} />
                      <StatusPill status={p.status} />
                    </div>
                  </td>
                </tr>
              );
            })}
            {shown.length === 0 ? (
              <tr>
                <td colSpan={5} className="px-5 py-4 text-sm text-ax-text-2">
                  {t("Nenhum projeto com “{q}”.", { q })}{" "}
                  <Pill tone="mut">{t("{n} no total", { n: data.length })}</Pill>
                </td>
              </tr>
            ) : null}
          </tbody>
        </Table>
      </Panel>
    </>
  );
}
