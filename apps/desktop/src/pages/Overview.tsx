import { Link } from "react-router";
import { inTauri } from "@/data/api";
import {
  useActivity,
  useJobList,
  useMachine,
  useOverview,
  useProjects,
  useRemoteList,
  useRepoList,
  useSchedules,
} from "@/data/queries";
import { scheduleAlerts } from "@/data/schedules";
import { remoteAlerts } from "@/data/remotes";
import { backupAlerts, lastBackupStat, repoDestinations } from "@/data/backups";
import { Button } from "@/components/ui/button";
import { FirstRunChecklist } from "@/components/tools/FirstRunChecklist";
import {
  CodeBlock,
  ExampleTag,
  LoadingBlock,
  PageHeader,
  Panel,
  Pill,
  SectionTitle,
  StatCard,
  StatusPill,
  Table,
  Th,
  WarnBox,
  cellClass,
} from "@/components/common";
import { t } from "@/i18n";

export function OverviewPage() {
  const { data: examples } = useOverview();
  const { data: projects, error: projectsError } = useProjects();
  const { data: activity } = useActivity();
  const { data: machine } = useMachine();
  const { data: remotes } = useRemoteList();
  const { data: repos } = useRepoList();
  const { data: jobs } = useJobList();
  const { data: schedules } = useSchedules();
  if (!examples || !projects || !activity)
    return <LoadingBlock label={t("Carregando a visão geral…")} error={projectsError} />;

  // No app, "Projetos" e "Último backup" são reais; os outros dois ainda são exemplo.
  const backupStat = inTauri ? lastBackupStat(jobs ?? []) : null;
  const exampleStats = examples.stats
    .slice(1)
    .filter((s) => !(backupStat && t(s.label) === backupStat.label));
  const destinations = inTauri ? repoDestinations(repos ?? []) : examples.destinations;
  const projectStat = inTauri
    ? {
        label: t("Projetos"),
        value: String(projects.length),
        hint: projects.length === 1 ? t("1 registrado") : t("{n} registrados", { n: projects.length }),
      }
    : examples.stats[0];

  return (
    <>
      <PageHeader
        label={`Workspace · ${machine?.name ?? examples.workspace}`}
        title={t("Visão geral")}
        actions={
          <>
            <Button variant="outline" asChild>
              <Link to="/backups">{t("Abrir Backups")}</Link>
            </Button>
            <Button asChild>
              <Link to="/novo">{t("+ Novo projeto")}</Link>
            </Button>
          </>
        }
      />

      {/* Alertas dos remotes (spec 004): token do Drive vencendo, vencido ou sem autorização. */}
      {[
        ...backupAlerts(jobs ?? []),
        ...(inTauri ? scheduleAlerts(schedules ?? []) : []),
        ...remoteAlerts(remotes ?? []),
      ].map((alert) => (
        <WarnBox key={alert.id} className="flex flex-wrap items-center gap-4 px-5 py-4">
          <Pill tone="warn">{t("Atenção")}</Pill>
          <div className="flex-[1_1_360px] text-sm leading-normal">
            <strong>{alert.title}</strong> <span className="text-ax-text-code">{alert.detail}</span>
          </div>
          <Button variant="outline" asChild>
            <Link to={alert.action.to}>{alert.action.label}</Link>
          </Button>
        </WarnBox>
      ))}

      {inTauri ? <FirstRunChecklist /> : null}

      <section className="grid grid-cols-2 gap-4 xl:grid-cols-4">
        <StatCard label={projectStat.label} value={projectStat.value} hint={projectStat.hint} />
        {exampleStats.map((s) => (
          <StatCard
            key={s.label}
            label={t(s.label)}
            value={s.value}
            hint={
              inTauri ? (
                <span className="flex flex-wrap items-center gap-2">
                  <ExampleTag />
                </span>
              ) : (
                s.hint
              )
            }
            mono={!inTauri && s.mono}
            valueClassName={inTauri ? "text-ax-faint" : undefined}
          />
        ))}
        {backupStat ? (
          <StatCard
            label={backupStat.label}
            value={backupStat.value}
            hint={backupStat.hint}
            valueClassName={backupStat.className}
          />
        ) : null}
      </section>

      <section className="flex flex-wrap items-start gap-4">
        <Panel className="flex-[2_1_560px]">
          <div className="flex items-center justify-between px-5 pt-[18px] pb-1.5">
            <SectionTitle>{t("Projetos")}</SectionTitle>
            {projects.length > 0 ? (
              <Link to="/projetos" className="text-[13px]">
                {t("Ver todos")}
              </Link>
            ) : null}
          </div>
          {projects.length === 0 ? (
            <div className="flex flex-col gap-3 px-5 pt-2 pb-5">
              <div className="text-sm text-ax-text-2">
                {t(
                  "Nenhum projeto registrado ainda. Escolha a pasta de um repositório Git ou de um projeto Unreal: o app lê o remoto Git (e o .uproject), sem alterar nada.",
                )}
              </div>
              <Button asChild className="self-start">
                <Link to="/novo">{t("+ Novo projeto")}</Link>
              </Button>
              <div className="text-xs text-ax-faint">{t("Ou pela CLI:")}</div>
              <CodeBlock>
                axp project create &lt;id&gt; --path &lt;{t("pasta do projeto")}&gt; --remote &lt;url&gt;
              </CodeBlock>
            </div>
          ) : (
            <Table minWidth={640}>
              <thead>
                <tr>
                  <Th className="w-[26%]">{t("Projeto")}</Th>
                  <Th className="w-[24%]">{t("Código")}</Th>
                  <Th className="w-[26%]">LFS</Th>
                  <Th className="w-[24%]">{t("Estado")}</Th>
                </tr>
              </thead>
              <tbody>
                {projects.map((p, i) => {
                  const td = cellClass(i === projects.length - 1);
                  return (
                    <tr key={p.id}>
                      <th scope="row" className={`${td} text-left font-normal`}>
                        {p.hasDetail ? (
                          <Link
                            to={`/projetos/${p.id}`}
                            className="font-semibold text-ax-text no-underline hover:text-ax-link"
                          >
                            {p.name}
                          </Link>
                        ) : (
                          <span className="font-semibold">{p.name}</span>
                        )}
                        <div className="text-xs text-ax-faint">{p.engine}</div>
                      </th>
                      <td className={`${td} font-mono text-[13px] text-ax-text-code`}>{p.repo}</td>
                      <td className={td}>
                        <div>{p.lfsBackend}</div>
                        <div className="text-xs text-ax-faint">{p.lfsDetail}</div>
                      </td>
                      <td className={td}>
                        <StatusPill status={p.status} />
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </Table>
          )}
        </Panel>

        <Panel className="flex flex-[1_1_320px] flex-col gap-3.5 px-5 py-[18px]">
          <div className="flex items-center justify-between gap-2">
            <SectionTitle>{t("Destinos")}</SectionTitle>
            <Link to="/backups" className="text-[13px]">
              {t("Backups")}
            </Link>
          </div>
          {destinations.length === 0 ? (
            <div className="text-sm text-ax-text-2">
              {t("Nenhum repositório de backup. Cadastre em Backups.")}
            </div>
          ) : null}
          {destinations.map((d) => (
            <div key={d.name} className="flex items-start justify-between gap-3">
              <div>
                <div className="font-mono font-semibold">{d.name}</div>
                <div className="text-[13px] text-ax-text-2">{d.detail}</div>
              </div>
              <StatusPill status={d.status} />
            </div>
          ))}
        </Panel>
      </section>

      <Panel className="flex flex-col gap-3 px-5 py-[18px]">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <SectionTitle>{t("Atividade recente")}</SectionTitle>
          <span className="text-[13px] text-ax-faint">
            {t("Cada ação tem o comando de CLI equivalente para os agentes")}
          </span>
        </div>
        {activity.length === 0 ? (
          <div className="text-sm text-ax-text-2">{t("Nenhuma ação registrada ainda.")}</div>
        ) : (
          <div className="flex flex-col gap-2 overflow-x-auto font-mono text-[13px]">
            {activity.map((a, i) => (
              <div key={i} className="flex gap-4 whitespace-nowrap">
                <span className="w-24 flex-none text-ax-faint">{a.when}</span>
                <StatusPill status={a.status} />
                <span>{a.action}</span>
                <span className="text-ax-text-2">{a.detail}</span>
                <span className="text-ax-faint">{a.cli}</span>
              </div>
            ))}
          </div>
        )}
      </Panel>
    </>
  );
}
