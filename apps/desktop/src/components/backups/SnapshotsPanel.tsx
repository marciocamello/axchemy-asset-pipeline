import { useState } from "react";
import { FolderOpen } from "lucide-react";
import { toast } from "sonner";
import { CoreError, inTauri, pickFolder } from "@/data/api";
import { useProjects, useRestore, useSnapshots } from "@/data/queries";
import { snapshotContent, snapshotKind, whenText } from "@/data/backups";
import { humanBytes } from "@/data/lfs";
import type { RepoView, ResticSnapshot } from "@/data/schemas";
import { Button } from "@/components/ui/button";
import {
  CodeBlock,
  Field,
  Panel,
  SectionTitle,
  SelectField,
  StatusPill,
  Table,
  Term,
  Th,
  WarnBox,
  cellClass,
  notYet,
} from "@/components/common";
import { failDialog } from "@/components/common/dialogs";
import { num, t } from "@/i18n";

function errText(e: unknown) {
  return e instanceof CoreError ? e.message : String(e);
}

/** Restauração para uma pasta NOVA (o core recusa pasta com arquivos e pasta de projeto). */
function RestoreBox({
  repo,
  snap,
  onClose,
}: {
  repo: string;
  snap: ResticSnapshot;
  onClose: () => void;
}) {
  const restore = useRestore();
  const [target, setTarget] = useState("");
  const [include, setInclude] = useState("");
  const short = snap.short_id || snap.id.slice(0, 8);
  const cli = `axp backup restore ${repo} ${short} --to "${target || "<pasta nova>"}"${
    include.trim() ? ` --include "${include.trim()}"` : ""
  }`;
  return (
    <WarnBox className="flex flex-col gap-3 px-4 py-3.5 text-[13px] leading-normal">
      <div>
        {t("Restaurar {id} ({content}) numa pasta nova ou vazia.", {
          id: short,
          content: snapshotContent(snap),
        })}{" "}
        {t("Nada é sobrescrito, e pastas de projeto registradas são recusadas.")}
      </div>
      <div className="grid grid-cols-1 gap-3 md:grid-cols-[1fr_280px]">
        <Field
          id="restore-target"
          label={t("Pasta de destino")}
          value={target}
          onChange={setTarget}
          placeholder={"X:\\Restauracao\\MeuJogo"}
          hint={t("Pasta nova ou vazia")}
        >
          <Button
            variant="outline"
            className="h-10"
            onClick={async () => {
              if (!inTauri) return notYet(t("Escolher pasta"), "005");
              const d = await pickFolder(t("Pasta nova para a restauração"));
              if (d) setTarget(d);
            }}
          >
            <FolderOpen className="size-4" />
            {t("Escolher")}
          </Button>
        </Field>
        <Field
          id="restore-include"
          label={t("Só este caminho")}
          optional
          value={include}
          onChange={setInclude}
          placeholder={t("ex.: Content/Maps")}
          hint={t("Vazio restaura tudo")}
        />
      </div>
      <CodeBlock>{cli}</CodeBlock>
      <div className="flex justify-end gap-2.5">
        <Button variant="outline" onClick={onClose}>
          {t("Cancelar")}
        </Button>
        <Button
          disabled={!target.trim() || restore.isPending}
          onClick={() =>
            inTauri
              ? restore.mutate(
                  {
                    repo,
                    snapshot: snap.id,
                    target: target.trim(),
                    include: include.trim() || null,
                  },
                  {
                    onSuccess: (r) => {
                      toast.success(t("Restaurado"), {
                        description: t("{files} itens, {bytes} em {target}", {
                          files: num(r.files),
                          bytes: humanBytes(r.bytes),
                          target: r.target,
                        }),
                      });
                      onClose();
                    },
                    onError: (e) =>
                      void failDialog(t("A restauração foi recusada ou falhou"), e, "restic-restore"),
                  },
                )
              : notYet(t("Restaurar"), "005")
          }
        >
          {restore.isPending ? t("Restaurando…") : t("Restaurar")}
        </Button>
      </div>
    </WarnBox>
  );
}

export function SnapshotsPanel({ repos }: { repos: RepoView[] }) {
  const { data: projects } = useProjects();
  const [repo, setRepo] = useState<string | null>(null);
  const [project, setProject] = useState("");
  const [layer, setLayer] = useState("");
  const [restoring, setRestoring] = useState<ResticSnapshot | null>(null);
  const current = repo ?? repos[0]?.id ?? null;
  const filter = { project: project || null, layer: layer ? Number(layer) : null, job: null };
  const { data, isFetching, error } = useSnapshots(current, filter);

  return (
    <Panel>
      <div className="flex flex-wrap items-center justify-between gap-3 px-5 pt-[18px] pb-2">
        <SectionTitle>
          <Term tip={t("Foto do projeto num momento. Cada snapshot novo só guarda o que mudou desde o anterior.")}>
            Snapshots
          </Term>
        </SectionTitle>
        <div className="grid w-full grid-cols-1 gap-3 sm:grid-cols-3 lg:w-auto lg:min-w-[600px]">
          <SelectField
            id="snap-repo"
            label={t("Repositório")}
            value={current ?? ""}
            placeholder={null}
            onChange={(v) => {
              setRepo(v);
              setRestoring(null);
            }}
            options={repos.map((r) => ({ value: r.id, label: r.id }))}
          />
          <SelectField
            id="snap-layer"
            label={t("Camada")}
            value={layer}
            placeholder={t("Todas as camadas")}
            onChange={setLayer}
            options={[
              { value: "2", label: t("Camada 2") },
              { value: "3", label: t("Camada 3") },
            ]}
          />
          <SelectField
            id="snap-project"
            label={t("Projeto")}
            value={project}
            placeholder={t("Todos os projetos")}
            onChange={setProject}
            options={(projects ?? []).map((p) => ({ value: p.id, label: p.name }))}
          />
        </div>
      </div>
      {restoring && current ? (
        <div className="px-5 pb-3">
          <RestoreBox repo={current} snap={restoring} onClose={() => setRestoring(null)} />
        </div>
      ) : null}
      {error ? (
        <div className="px-5 pb-4 text-sm text-pill-bad">{errText(error)}</div>
      ) : !data?.length ? (
        <div className="px-5 pb-4 text-sm text-ax-text-2">
          {isFetching ? t("Lendo snapshots…") : t("Nenhum snapshot com esse filtro.")}
        </div>
      ) : (
        <Table minWidth={680} fixed>
          <thead>
            <tr>
              <Th className="w-[12%]">ID</Th>
              <Th className="w-[20%]">{t("Quando")}</Th>
              <Th className="w-[30%]">{t("Conteúdo")}</Th>
              <Th className="w-[13%]">{t("Novos dados")}</Th>
              <Th className="w-[12%]">{t("Camada")}</Th>
              <Th className="w-[13%]">{t("Ação")}</Th>
            </tr>
          </thead>
          <tbody>
            {data.map((s, i) => {
              const last = i === data.length - 1;
              return (
                <tr key={s.id}>
                  <td className={cellClass(last, "font-mono text-[13px]")}>
                    {s.short_id || s.id.slice(0, 8)}
                  </td>
                  <td className={cellClass(last, "whitespace-nowrap")}>{whenText(s.time)}</td>
                  <td className={cellClass(last, "text-ax-text-code")}>
                    {snapshotContent(s)}
                    {s.summary ? (
                      <div className="text-xs text-ax-faint">
                        {t("{n} arquivos · {bytes}", {
                          n: num(s.summary.total_files_processed),
                          bytes: humanBytes(s.summary.total_bytes_processed),
                        })}
                      </div>
                    ) : null}
                  </td>
                  <td className={cellClass(last, "whitespace-nowrap")}>
                    {s.summary ? humanBytes(s.summary.data_added_packed) : "—"}
                  </td>
                  <td className={cellClass(last)}>
                    <StatusPill status={snapshotKind(s)} />
                  </td>
                  <td className={cellClass(last)}>
                    <Button size="sm" variant="outline" onClick={() => setRestoring(s)}>
                      {t("Restaurar…")}
                    </Button>
                  </td>
                </tr>
              );
            })}
          </tbody>
        </Table>
      )}
    </Panel>
  );
}
