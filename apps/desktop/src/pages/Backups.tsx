import { useState } from "react";
import { Link } from "react-router";
import { inTauri } from "@/data/api";
import { t } from "@/i18n";
import { useBackupInfo, useJobList, useRemoteList, useRepoList } from "@/data/queries";
import { resticShort, whenText } from "@/data/backups";
import { Button } from "@/components/ui/button";
import {
  Code,
  ExampleTag,
  HelpPanel,
  HelpStep,
  Label,
  Panel,
  PageHeader,
  SectionTitle,
  StatCard,
  Term,
  WarnBox,
} from "@/components/common";
import { AddRepoForm, RepoCard } from "@/components/backups/RepoPanel";
import { AddJobForm, JobsTable, LayerCards } from "@/components/backups/JobsPanel";
import { SnapshotsPanel } from "@/components/backups/SnapshotsPanel";

export function BackupsPage() {
  const { data: info, refetch: refetchInfo, isFetching: infoFetching } = useBackupInfo();
  const { data: remotes = [] } = useRemoteList();
  const { data: repos = [] } = useRepoList();
  const { data: jobs = [] } = useJobList();
  const [addingRepo, setAddingRepo] = useState(false);
  const [addingJob, setAddingJob] = useState(false);

  const runs = jobs.flatMap((j) => (j.last_run ? [j.last_run] : []));
  const lastRun = runs.sort((a, b) => b.at.localeCompare(a.at))[0];
  const checks = repos.flatMap((r) => (r.last_check ? [r.last_check] : []));
  const lastCheck = checks.sort((a, b) => b.at.localeCompare(a.at))[0];

  return (
    <>
      <PageHeader
        label={`${resticShort(info?.restic)} · via rclone`}
        title="Backups"
        actions={
          <>
            <ExampleTag show={!inTauri} spec="005" />
            <div className="flex flex-col items-end gap-1">
              <Button variant="outline" onClick={() => setAddingRepo((v) => !v)}>
                {t("+ Repositório")}
              </Button>
            </div>
            <div className="flex flex-col items-end gap-1">
              <Button onClick={() => setAddingJob((v) => !v)}>{t("+ Trabalho de backup")}</Button>
            </div>
          </>
        }
      />

      {info?.error ? (
        <WarnBox className="flex flex-wrap items-center gap-4 px-4 py-3 text-sm leading-normal">
          <div className="flex-[1_1_360px]">
            {t("restic não encontrado: {msg}.", { msg: info.error.message })}{" "}
            {t("Instale pelo terminal com o comando abaixo e depois clique em Verificar de novo:")}{" "}
            <Code>winget install --id restic.restic -e</Code>
          </div>
          <Button
            variant="outline"
            size="sm"
            disabled={infoFetching}
            onClick={() => void refetchInfo()}
          >
            {infoFetching ? t("Verificando…") : t("Verificar de novo")}
          </Button>
        </WarnBox>
      ) : null}

      <HelpPanel id="backups" title={t("Como montar um backup")}>
        <HelpStep n={1}>
          {t("Cadastre um remote (Google Drive, NAS ou outra pasta de destino) na tela")}{" "}
          <Link to="/remotes" className="text-ax-link hover:text-ax-link-hover">
            Remotes
          </Link>
          .
        </HelpStep>
        <HelpStep n={2}>
          {t("Crie o repositório Restic nele com “+ Repositório”. Guarde a senha fora do PC: sem ela o backup não abre.")}
        </HelpStep>
        <HelpStep n={3}>
          {t("Crie um trabalho com “+ Trabalho de backup”: escolha o projeto, o repositório e a retenção (quantos snapshots manter).")}{" "}
          <Term tip={t("Foto do projeto num momento. Cada snapshot novo só guarda o que mudou desde o anterior.")}>
            {t("O que é um snapshot?")}
          </Term>
        </HelpStep>
        <HelpStep n={4}>
          {t("Para rodar sozinho todo dia, agende na tela")}{" "}
          <Link to="/agendamentos" className="text-ax-link hover:text-ax-link-hover">
            {t("Agendamentos")}
          </Link>
          .
        </HelpStep>
      </HelpPanel>

      <section className="grid grid-cols-2 gap-4 xl:grid-cols-4">
        <Panel className="px-5 py-[18px]">
          <Label>{t("Senhas")}</Label>
          <div className="mt-2 text-sm [overflow-wrap:anywhere]">{info?.secrets.label ?? "—"}</div>
        </Panel>
        <StatCard
          label={t("Último backup")}
          value={lastRun ? (lastRun.ok ? "OK" : t("Falhou")) : t("Nunca")}
          hint={lastRun ? whenText(lastRun.at) : t("nenhum trabalho rodou")}
          valueClassName={`text-[22px] ${lastRun && !lastRun.ok ? "text-pill-bad" : lastRun ? "text-pill-ok" : ""}`}
        />
        <StatCard
          label={t("Última verificação")}
          value={lastCheck ? (lastCheck.ok ? "OK" : t("Falhou")) : t("Nunca")}
          hint={lastCheck ? whenText(lastCheck.at) : t("rode Verificar num repositório")}
          valueClassName={`text-[22px] ${lastCheck && !lastCheck.ok ? "text-pill-bad" : lastCheck ? "text-pill-ok" : ""}`}
        />
        <StatCard
          label={t("Repositórios · trabalhos")}
          value={`${repos.length} · ${jobs.length}`}
          valueClassName="text-[22px]"
        />
      </section>

      <section className="flex flex-col gap-3">
        <div>
          <SectionTitle>
            <Term tip={t("1: arquivos grandes (Git LFS) num store neste PC. 2: cópia desse store num remote. 3: cópia da pasta do projeto num remote.")}>
              {t("Três camadas de proteção")}
            </Term>
          </SectionTitle>
          <div className="mt-1 text-[13px] text-ax-text-2">
            {t("Se uma falhar, as outras duas continuam de pé. Passe o mouse em cada camada para ver o que ela guarda.")}
          </div>
        </div>
        <LayerCards jobs={jobs} />
      </section>

      {addingJob ? <AddJobForm repos={repos} onDone={() => setAddingJob(false)} /> : null}

      <section className="flex flex-col gap-3">
        <SectionTitle>{t("Trabalhos")}</SectionTitle>
        <JobsTable jobs={jobs} />
      </section>

      {addingRepo ? <AddRepoForm info={info} onDone={() => setAddingRepo(false)} /> : null}

      <section className="flex flex-col gap-3">
        <SectionTitle>{t("Repositórios")}</SectionTitle>
        {repos.length ? (
          repos.map((r) => <RepoCard key={r.id} repo={r} />)
        ) : (
          <Panel className="px-5 py-4 text-sm text-ax-text-2">
            {remotes.length ? (
              <>
                {t("Nenhum repositório Restic. Use “+ Repositório” para criar um num remote ou abrir um que já existe.")}
              </>
            ) : (
              <>
                {t("Nenhum repositório Restic. Primeiro cadastre um remote:")}{" "}
                <Link to="/remotes" className="text-ax-link hover:text-ax-link-hover">
                  {t("abrir Remotes")}
                </Link>
                .
              </>
            )}
          </Panel>
        )}
        <div className="text-[13px] leading-normal text-ax-warn">
          {t("Sem a senha o backup não abre. Guarde uma cópia fora deste PC, por exemplo no seu gerenciador de senhas.")}
        </div>
      </section>

      {repos.length ? <SnapshotsPanel repos={repos} /> : null}
    </>
  );
}
