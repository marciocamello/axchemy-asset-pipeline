import { useEffect, useState } from "react";
import { Link } from "react-router";
import { useQuery } from "@tanstack/react-query";
import { toast } from "sonner";
import { CoreError, core, inTauri, onBackupProgress, type BackupProgress } from "@/data/api";
import {
  useAddJob,
  useBackendList,
  useProjects,
  useRemoteList,
  useRemoveJob,
  useRunJob,
} from "@/data/queries";
import { DEFAULT_EXCLUDES, exampleJobCommand, jobPill, layerPill, whenText } from "@/data/backups";
import { humanBytes } from "@/data/lfs";
import { num, t } from "@/i18n";
import type { JobFormat, JobView, NewJob, RepoView } from "@/data/schemas";
import { Button } from "@/components/ui/button";
import {
  ChoiceCard,
  CodeBlock,
  ConfirmButton,
  Field,
  InlineAdd,
  Label,
  MissingNote,
  Panel,
  SectionTitle,
  SelectField,
  StatusPill,
  Table,
  Term,
  Th,
  cellClass,
  notYet,
} from "@/components/common";
import { cn } from "@/lib/utils";
import { AddBackendForm } from "@/components/lfs/AddBackendForm";
import { RemoteForm } from "@/components/remotes/RemoteForm";
import { AddRepoForm } from "@/components/backups/RepoPanel";
import { failDialog } from "@/components/common/dialogs";

const linkClass = "text-ax-link hover:text-ax-link-hover";

/** Explicação curta de cada camada: 1 = LFS local, 2 = cópia do store, 3 = projeto (traduzida com t() ao desenhar). */
const LAYER_TIPS: Record<1 | 2 | 3, string> = {
  1: "Os arquivos grandes do projeto (Git LFS) guardados num store neste PC.",
  2: "Cópia do store LFS num remote, feita pelo Restic (criptografada, só envia o que mudou).",
  3: "Cópia da pasta do projeto num remote, sem caches, em Restic ou Zip por dia.",
};

function errText(e: unknown) {
  return e instanceof CoreError ? e.message : String(e);
}

/** `file:///X:/LFSStore/{repo}.git` → `X:\LFSStore · 2 projetos` (a pasta, não o modelo). */
function storeLine(b: { url: string; projects: string[] }) {
  let dir = b.url.replace(/^file:\/\/\/?/, "");
  try {
    dir = decodeURI(dir);
  } catch {
    /* fica como está */
  }
  if (dir.includes("{repo}")) dir = dir.slice(0, dir.indexOf("{repo}"));
  dir = dir.replace(/\//g, "\\").replace(/\\+$/, "");
  const n = b.projects.length;
  return `${dir} · ${n === 0 ? t("nenhum projeto") : n === 1 ? t("1 projeto") : t("{n} projetos", { n })}`;
}

/** As três camadas, com estado real. */
export function LayerCards({ jobs }: { jobs: JobView[] }) {
  const { data: backends } = useBackendList();
  const stores = (backends ?? []).filter((b) => b.kind === "local");
  const l2 = jobs.filter((j) => j.layer === 2);
  const l3 = jobs.filter((j) => j.layer === 3);
  const cards = [
    {
      label: t("Camada 1"),
      tip: t(LAYER_TIPS[1]),
      title: t("Store LFS local"),
      mono:
        stores.map(storeLine).join("\n") || t("nenhum store local cadastrado"),
      text: t("Os binários dos projetos, neste PC. É a origem da camada 2."),
      status: stores.length
        ? {
            label: stores.length > 1 ? t("{n} stores", { n: stores.length }) : t("1 store"),
            tone: "ok" as const,
          }
        : { label: t("Sem store"), tone: "mut" as const },
    },
    {
      label: t("Camada 2"),
      tip: t(LAYER_TIPS[2]),
      title: t("Restic do store → remote"),
      mono: l2.map((j) => `${j.source_label} → ${j.dest_label}`).join("\n") || t("sem trabalho"),
      text: t("Cópia deduplicada e criptografada do store LFS num remote."),
      status: layerPill(l2),
      highlight: true,
    },
    {
      label: t("Camada 3"),
      tip: t(LAYER_TIPS[3]),
      title: t("Pasta do projeto → remote"),
      mono: l3.map((j) => `${j.source_label} → ${j.dest_label}`).join("\n") || t("sem trabalho"),
      text: t("Projeto sem caches nem .git/lfs, em Restic ou Zip por dia."),
      status: layerPill(l3),
    },
  ];
  return (
    <div className="grid grid-cols-1 gap-4 lg:grid-cols-3">
      {cards.map((l) => (
        <Panel
          key={l.label}
          className={cn(
            "flex flex-col gap-2.5 px-5 py-[18px]",
            l.highlight && "border-2 border-ax-accent bg-ax-selected",
          )}
        >
          <div className="flex items-center justify-between gap-2">
            <Label className={cn(l.highlight && "text-ax-link")}>
              <Term tip={l.tip}>{l.label}</Term>
            </Label>
            <StatusPill status={l.status} />
          </div>
          <div className="text-base font-semibold">{l.title}</div>
          <div className="whitespace-pre-line font-mono text-[13px] text-ax-text-code [overflow-wrap:anywhere]">
            {l.mono}
          </div>
          <div className="text-[13px] leading-normal text-ax-text-2">{l.text}</div>
        </Panel>
      ))}
    </div>
  );
}

/** Tabela de trabalhos com rodar, simular e remover; progresso ao vivo. */
export function JobsTable({ jobs }: { jobs: JobView[] }) {
  const run = useRunJob();
  const remove = useRemoveJob();
  const [running, setRunning] = useState<string | null>(null);
  const [progress, setProgress] = useState<BackupProgress | null>(null);

  useEffect(() => {
    let off: (() => void) | undefined;
    void onBackupProgress(setProgress).then((f) => (off = f));
    return () => off?.();
  }, []);

  function start(job: string, dryRun: boolean) {
    if (!inTauri) return notYet(dryRun ? t("Simular backup") : t("Rodar backup"), "005");
    setRunning(job);
    setProgress(null);
    run.mutate(
      { job, dryRun },
      {
        onSuccess: (r) => {
          (r.skipped ? toast.info : toast.success)(
            r.dry_run ? t("Simulação de {job}", { job: r.job }) : t("Backup de {job}", { job: r.job }),
            { description: `${r.message} · ${r.seconds} s` },
          );
          if (r.warning) toast.warning(r.warning);
        },
        onError: (e) => void failDialog(t("O backup {job} falhou", { job }), e, "backup"),
        onSettled: () => {
          setRunning(null);
          setProgress(null);
        },
      },
    );
  }

  if (!jobs.length) {
    return (
      <Panel className="px-5 py-4 text-sm text-ax-text-2">
        {t("Nenhum trabalho de backup ainda. Cadastre um repositório e crie o primeiro trabalho.")}
      </Panel>
    );
  }

  return (
    <Panel>
      <Table minWidth={860} fixed>
        <thead>
          <tr>
            <Th className="w-[14%]">{t("Trabalho")}</Th>
            <Th className="w-[8%]">{t("Camada")}</Th>
            <Th className="w-[30%]">{t("Origem → destino")}</Th>
            <Th className="w-[26%]">{t("Último backup")}</Th>
            <Th className="w-[22%]">{t("Ações")}</Th>
          </tr>
        </thead>
        <tbody>
          {jobs.map((j, i) => {
            const last = i === jobs.length - 1;
            const busy = running === j.id;
            const p = busy && progress?.job === j.id ? progress.progress : null;
            return (
              <tr key={j.id}>
                <td className={cellClass(last, "font-mono text-[13px]")}>{j.id}</td>
                <td className={cellClass(last)}>{j.layer}</td>
                <td className={cellClass(last)}>
                  <div>{j.source_label}</div>
                  <div className="text-[13px] text-ax-text-2">→ {j.dest_label}</div>
                </td>
                <td className={cellClass(last)}>
                  {busy ? (
                    <div className="flex flex-col gap-1">
                      <div className="h-1.5 overflow-hidden rounded bg-ax-line">
                        <div
                          className="h-full bg-ax-accent transition-[width]"
                          style={{ width: `${Math.round((p?.percent_done ?? 0) * 100)}%` }}
                        />
                      </div>
                      <div className="text-xs text-ax-text-2">
                        {p
                          ? t("{pct}% · {done} de {total} arquivos · {bytes}", {
                              pct: Math.round(p.percent_done * 100),
                              done: num(p.files_done),
                              total: num(p.total_files),
                              bytes: humanBytes(p.bytes_done),
                            })
                          : t("começando…")}
                      </div>
                    </div>
                  ) : (
                    <>
                      <StatusPill status={jobPill(j)} />
                      {j.last_run ? (
                        <div
                          className="mt-1 line-clamp-2 text-xs text-ax-text-2"
                          title={j.last_run.message}
                        >
                          {whenText(j.last_run.at)} · {j.last_run.message}
                        </div>
                      ) : null}
                    </>
                  )}
                </td>
                <td className={cellClass(last)}>
                  <div className="flex flex-wrap gap-2">
                    <Button size="sm" disabled={!!running} onClick={() => start(j.id, false)}>
                      {busy && !run.variables?.dryRun ? t("Rodando…") : t("Rodar agora")}
                    </Button>
                    <Button
                      size="sm"
                      variant="outline"
                      disabled={!!running}
                      onClick={() => start(j.id, true)}
                    >
                      {t("Simular")}
                    </Button>
                    <ConfirmButton
                      confirmLabel={t("Remover o trabalho {id}?", { id: j.id })}
                      description={t("Tira só o trabalho do cadastro. Snapshots e zips já enviados continuam no destino.")}
                      actionLabel={t("Remover")}
                      disabled={!!running}
                      pending={remove.isPending && remove.variables === j.id}
                      pendingLabel={t("Removendo…")}
                      title={t("Tira só o trabalho; snapshots e zips continuam no destino")}
                      onConfirm={() =>
                        inTauri
                          ? remove.mutate(j.id, {
                              onSuccess: () => toast.success(t("Trabalho '{id}' removido", { id: j.id })),
                              onError: (e) =>
                                toast.error(t("Não foi possível remover"), {
                                  description: errText(e),
                                }),
                            })
                          : notYet(t("Remover trabalho"), "005")
                      }
                    >
                      {t("Remover")}
                    </ConfirmButton>
                  </div>
                </td>
              </tr>
            );
          })}
        </tbody>
      </Table>
    </Panel>
  );
}

/** Novo trabalho: camada 2 (store LFS local) ou 3 (projeto), Restic ou Zip. */
export function AddJobForm({
  repos,
  onDone,
}: {
  repos: RepoView[];
  /** Recebe o id do trabalho criado; sem id, foi cancelado. */
  onDone: (id?: string) => void;
}) {
  const { data: projects } = useProjects();
  const { data: backends } = useBackendList();
  const { data: remotes } = useRemoteList();
  const add = useAddJob();
  const stores = (backends ?? []).filter((b) => b.kind === "local");
  const [layer, setLayer] = useState<2 | 3>(3);
  const [source, setSource] = useState("");
  const [format, setFormat] = useState<JobFormat>("restic");
  const [repo, setRepo] = useState("");
  const [zipRemote, setZipRemote] = useState("");
  const [zipPath, setZipPath] = useState("zip");
  const [excludes, setExcludes] = useState(DEFAULT_EXCLUDES.join(", "));
  const [adding, setAdding] = useState<"store" | "repo" | "remote" | null>(null);
  const open = (k: "store" | "repo" | "remote") => (v: boolean) => setAdding(v ? k : null);

  const fmt: JobFormat = layer === 2 ? "restic" : format;
  const ex = excludes
    .split(",")
    .map((e) => e.trim())
    .filter(Boolean);
  const input: NewJob = {
    id: null,
    source: layer === 2 ? { kind: "store", backend: source } : { kind: "project", project: source },
    format: fmt,
    repo: fmt === "restic" ? repo || null : null,
    zip_remote: fmt === "zip" ? zipRemote || null : null,
    zip_path: fmt === "zip" ? zipPath.trim() || null : null,
    excludes: layer === 3 && ex.join(",") !== DEFAULT_EXCLUDES.join(",") ? ex : null,
  };
  const ok = source && (fmt === "restic" ? repo : zipRemote);
  const missing = [
    !source && (layer === 2 ? t("store LFS") : t("projeto")),
    fmt === "restic" ? !repo && t("repositório") : !zipRemote && t("remote do Zip"),
  ].filter((x): x is string => !!x);
  const autoId = source ? (layer === 2 ? `lfs-${source}` : `proj-${source}`) : null;
  const { data: cli } = useQuery({
    queryKey: ["job-add-command", input],
    queryFn: () =>
      inTauri ? core.jobAddCommand(input) : Promise.resolve(exampleJobCommand(input)),
  });

  function submit() {
    if (!inTauri) return notYet(t("Criar trabalho"), "005");
    add.mutate(input, {
      onSuccess: (r) => {
        toast.success(t("Trabalho '{id}' criado", { id: r.job.id }), {
          description: `${r.job.source_label} → ${r.job.dest_label}`,
        });
        onDone(r.job.id);
      },
      onError: (e) => toast.error(t("Não foi possível criar"), { description: errText(e) }),
    });
  }

  return (
    <Panel className="flex flex-col gap-4 p-5">
      <SectionTitle>{t("Novo trabalho de backup")}</SectionTitle>
      <div className="grid grid-cols-1 gap-3 md:grid-cols-2">
        <ChoiceCard
          name="layer"
          checked={layer === 2}
          onSelect={() => {
            setLayer(2);
            setSource("");
          }}
          className="px-4 py-3"
        >
          <div className="font-semibold">{t("Camada 2 · store LFS")}</div>
          <div className="text-[13px] text-ax-text-2">{t("O repositório bare do store, em Restic.")}</div>
        </ChoiceCard>
        <ChoiceCard
          name="layer"
          checked={layer === 3}
          onSelect={() => {
            setLayer(3);
            setSource("");
          }}
          className="px-4 py-3"
        >
          <div className="font-semibold">{t("Camada 3 · pasta do projeto")}</div>
          <div className="text-[13px] text-ax-text-2">{t("Sem caches e sem .git/lfs.")}</div>
        </ChoiceCard>
      </div>
      <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
        <SelectField
          id="job-src"
          label={layer === 2 ? t("Store LFS local") : t("Projeto")}
          value={source}
          onChange={setSource}
          options={
            layer === 2
              ? stores.map((b) => ({ value: b.id, label: `${b.name} (${b.id})` }))
              : (projects ?? []).map((p) => ({ value: p.id, label: `${p.name} (${p.id})` }))
          }
          hint={autoId ? t("id do trabalho: {id}", { id: autoId }) : t("O que vai para o backup")}
          empty={
            layer === 2 ? (
              <>
                {t("Nenhum store LFS local: use “+ Novo store LFS” logo abaixo.")}
              </>
            ) : (
              <>
                {t("Nenhum projeto.")}{" "}
                <Link to="/novo" className={linkClass}>
                  {t("Crie um em Novo projeto")}
                </Link>
                .
              </>
            )
          }
        />
        {layer === 3 ? (
          <SelectField
            id="job-fmt"
            label={t("Formato")}
            value={format}
            onChange={(v) => setFormat(v as JobFormat)}
            placeholder={null}
            options={[
              { value: "restic", label: t("Restic (recomendado: só envia o que mudou)") },
              { value: "zip", label: t("Zip por dia (um arquivo inteiro por dia)") },
            ]}
          />
        ) : null}
      </div>
      {layer === 2 ? (
        <InlineAdd label={t("+ Novo store LFS")} open={adding === "store"} onOpenChange={open("store")}>
          <AddBackendForm
            onDone={(r) => {
              setAdding(null);
              if (r.backend.kind === "local") setSource(r.backend.id);
            }}
            onCancel={() => setAdding(null)}
          />
        </InlineAdd>
      ) : null}
      {fmt === "restic" ? (
        <SelectField
          id="job-repo"
          label={t("Repositório")}
          value={repo}
          onChange={setRepo}
          options={repos.map((r) => ({ value: r.id, label: `${r.id} (${r.location})` }))}
          hint={t("Onde os snapshots ficam guardados")}
          empty={t("Nenhum repositório: use “+ Novo repositório” logo abaixo.")}
        />
      ) : (
        <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
          <SelectField
            id="job-zr"
            label={t("Remote do Zip")}
            value={zipRemote}
            onChange={setZipRemote}
            options={(remotes ?? []).map((r) => ({ value: r.name, label: `${r.name} (${r.base})` }))}
            empty={t("Nenhum remote: use “+ Novo remote” logo abaixo.")}
          />
          <Field
            id="job-zp"
            label={t("Pasta no remote")}
            value={zipPath}
            onChange={setZipPath}
            placeholder={t("ex.: zip")}
            hint={t("Um arquivo por dia: <projeto>-AAAA-MM-DD.zip; o do dia nunca é sobrescrito")}
          />
        </div>
      )}
      {fmt === "restic" ? (
        <InlineAdd label={t("+ Novo repositório")} open={adding === "repo"} onOpenChange={open("repo")}>
          <AddRepoForm
            onDone={(id) => {
              setAdding(null);
              if (id) setRepo(id);
            }}
          />
        </InlineAdd>
      ) : (
        <InlineAdd label={t("+ Novo remote")} open={adding === "remote"} onOpenChange={open("remote")}>
          <RemoteForm
            onDone={(name) => {
              setAdding(null);
              setZipRemote(name);
            }}
            onCancel={() => setAdding(null)}
          />
        </InlineAdd>
      )}
      {layer === 3 ? (
        <Field
          id="job-ex"
          label={t("Fica de fora")}
          value={excludes}
          onChange={setExcludes}
          placeholder={t("ex.: Saved, Intermediate, DerivedDataCache")}
          hint={t("Pastas separadas por vírgula. .git/lfs fica de fora porque já está na camada 2.")}
        />
      ) : null}
      {cli ? <CodeBlock>{cli}</CodeBlock> : null}
      <div className="flex flex-wrap items-center justify-end gap-3">
        {!ok ? <MissingNote items={missing} /> : null}
        <Button variant="outline" onClick={() => onDone()}>
          {t("Cancelar")}
        </Button>
        <Button disabled={!ok || add.isPending} onClick={submit}>
          {add.isPending ? t("Criando…") : t("Criar trabalho")}
        </Button>
      </div>
    </Panel>
  );
}
