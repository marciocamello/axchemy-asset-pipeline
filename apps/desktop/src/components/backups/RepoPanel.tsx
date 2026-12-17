import { useState } from "react";
import { RemoteForm } from "@/components/remotes/RemoteForm";
import { FileKey, FolderOpen } from "lucide-react";
import { toast } from "sonner";
import { CoreError, inTauri, pickFile, pickFolder } from "@/data/api";
import {
  useAddRepo,
  useCheckRepo,
  useForget,
  useRemoteList,
  useRemoveRepo,
  useRestoreTest,
  useSetRepo,
} from "@/data/queries";
import { retentionText, whenText } from "@/data/backups";
import type { BackupInfo, ForgetDone, RepoView, Retention } from "@/data/schemas";
import { Button } from "@/components/ui/button";
import {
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
  Term,
  WarnBox,
  controlClass,
  notYet,
} from "@/components/common";
import { cn } from "@/lib/utils";
import { t } from "@/i18n";
import { failDialog } from "@/components/common/dialogs";

const ID_RE = /^[a-z](?:[a-z0-9-]{0,38}[a-z0-9])?$/;

/* Dicas em português; traduzidas com t() ao desenhar. */
const TIP_SNAPSHOT =
  "Foto do projeto num momento. Cada snapshot novo só guarda o que mudou desde o anterior.";
const TIP_PRUNE = "Apaga os snapshots antigos que a retenção manda descartar.";
const TIP_SUBSET = "Confere só uma parte dos dados a cada vez. É mais rápido que conferir tudo.";

function errText(e: unknown) {
  return e instanceof CoreError ? e.message : String(e);
}

/** Cadastro de repositório: cria (init) ou abre; senha digitada ou importada de arquivo. */
export function AddRepoForm({
  info,
  onDone,
}: {
  info?: BackupInfo;
  /** Recebe o id do repositório criado; sem id, foi cancelado. */
  onDone: (id?: string) => void;
}) {
  const { data: remotes } = useRemoteList();
  const add = useAddRepo();
  const [id, setId] = useState("");
  const [remote, setRemote] = useState("");
  const [path, setPath] = useState("");
  const [password, setPassword] = useState("");
  const [password2, setPassword2] = useState("");
  const [touched, setTouched] = useState<Record<string, boolean>>({});
  const [file, setFile] = useState<string | null>(null);
  const [init, setInit] = useState(true);
  const [cache, setCache] = useState("");
  const [addingRemote, setAddingRemote] = useState(false);
  const touch = (k: string) => setTouched((t) => ({ ...t, [k]: true }));

  const idOk = ID_RE.test(id);
  const passMatch = !!file || (!!password && password === password2);
  const canSave = idOk && remote && path.trim() && (password || file) && passMatch;
  const missing = [
    !idOk && "id",
    !remote && "remote",
    !path.trim() && t("pasta no remote"),
    !password && !file && t("senha"),
    !file && password && password !== password2 && t("confirmação da senha"),
  ].filter((x): x is string => !!x);
  const cli = `axp backup repo add ${id || "<id>"} --remote ${remote || "<remote>"} --path ${
    path.trim() || "<pasta>"
  }${init ? " --init" : ""} ${file ? `--password-file "${file}"` : "--password-stdin"}${
    cache.trim() ? ` --cache-dir "${cache.trim()}"` : ""
  }`;

  function submit() {
    if (!inTauri) return notYet(t("Cadastrar repositório"), "005");
    add.mutate(
      {
        input: {
          id,
          remote,
          path: path.trim(),
          password: file ? "" : password,
          init,
          cache_dir: cache.trim() || null,
        },
        file,
      },
      {
        onSuccess: (r) => {
          toast.success(
            r.initialized
              ? t("Repositório '{id}' criado", { id: r.repo.id })
              : t("Repositório '{id}' aberto", { id: r.repo.id }),
            { description: t("{location} · senha guardada", { location: r.repo.location }) },
          );
          setPassword("");
          setPassword2("");
          onDone(r.repo.id);
        },
        onError: (e) => toast.error(t("Não foi possível cadastrar"), { description: errText(e) }),
      },
    );
  }

  return (
    <Panel className="flex flex-col gap-4 p-5">
      <SectionTitle>{t("Novo repositório Restic")}</SectionTitle>
      <div className="grid grid-cols-1 gap-4 md:grid-cols-3">
        <Field
          id="repo-id"
          label="Id"
          value={id}
          onChange={setId}
          onBlur={() => touch("id")}
          placeholder={t("ex.: nuvem-restic")}
          hint={t("Nome curto para achar o repositório depois")}
          error={touched.id && !idOk ? t("Use minúsculas, números e '-', começando por letra") : null}
        />
        <SelectField
          id="repo-remote"
          label="Remote"
          value={remote}
          onChange={setRemote}
          options={(remotes ?? []).map((r) => ({ value: r.name, label: `${r.name} (${r.base})` }))}
          hint={t("Onde o backup fica guardado")}
          empty={t("Nenhum remote ainda: use “+ Novo remote” logo abaixo.")}
        />
        <Field
          id="repo-path"
          label={t("Pasta no remote")}
          value={path}
          onChange={setPath}
          placeholder={t("ex.: restic")}
          hint={t("Dentro da pasta raiz do remote")}
        />
      </div>
      <InlineAdd label={t("+ Novo remote")} open={addingRemote} onOpenChange={setAddingRemote}>
        <RemoteForm
          onDone={(name) => {
            setAddingRemote(false);
            setRemote(name);
          }}
          onCancel={() => setAddingRemote(false)}
        />
      </InlineAdd>
      <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
        <Field
          id="repo-pass"
          label={t("Senha do repositório")}
          type="password"
          value={file ? "" : password}
          onChange={(v) => {
            setPassword(v);
            setFile(null);
          }}
          placeholder={file ? t("importada do arquivo") : t("uma frase longa e única")}
          hint={
            file
              ? t("Arquivo: {file}", { file })
              : t("Vai para: {vault}", { vault: info?.secrets.label ?? t("o cofre") })
          }
        >
          <Button
            variant="outline"
            className="h-10"
            onClick={async () => {
              if (!inTauri) return notYet(t("Importar senha de arquivo"), "005");
              const f = await pickFile(t("Arquivo com a senha do Restic"));
              if (f) {
                setFile(f);
                setPassword("");
                setPassword2("");
              }
            }}
          >
            <FileKey className="size-4" />
            {t("Importar")}
          </Button>
        </Field>
        <Field
          id="repo-pass2"
          label={t("Confirme a senha")}
          type="password"
          value={file ? "" : password2}
          onChange={setPassword2}
          onBlur={() => touch("pass2")}
          disabled={!!file}
          placeholder={file ? t("não precisa com arquivo") : t("digite a mesma senha")}
          error={
            !file && touched.pass2 && password2 !== password ? t("As senhas não são iguais") : null
          }
        />
      </div>
      <WarnBox className="px-4 py-3 text-[13px] leading-normal text-ax-warn">
        {t("Guarde esta senha fora do PC (gerenciador de senhas ou papel). Sem ela o backup não pode ser lido por ninguém, nem por você.")}
      </WarnBox>
      <Field
        id="repo-cache"
        label="Cache"
        optional
        value={cache}
        onChange={setCache}
        placeholder="X:\Cache\restic"
        hint={
          info?.cache_dir
            ? t("Padrão: {dir}", { dir: info.cache_dir })
            : t("Padrão: o cache do restic neste PC")
        }
      >
        <Button
          variant="outline"
          className="h-10"
          title={t("Escolher pasta")}
          onClick={async () => {
            if (!inTauri) return notYet(t("Escolher pasta de cache"), "005");
            const d = await pickFolder(t("Pasta de cache do Restic"));
            if (d) setCache(d);
          }}
        >
          <FolderOpen className="size-4" />
        </Button>
      </Field>
      <label className="flex items-center gap-2.5 text-sm">
        <input
          type="checkbox"
          checked={init}
          onChange={(e) => setInit(e.target.checked)}
          className="size-[18px] accent-ax-accent"
        />
        {t("Criar o repositório agora (restic init). Desmarque para abrir um que já existe.")}
      </label>
      <CodeBlock>{cli}</CodeBlock>
      <div className="flex flex-wrap items-center justify-end gap-3">
        {!canSave ? <MissingNote items={missing} /> : null}
        <Button variant="outline" onClick={() => onDone()}>
          {t("Cancelar")}
        </Button>
        <Button disabled={!canSave || add.isPending} onClick={submit}>
          {add.isPending
            ? init
              ? t("Criando…")
              : t("Abrindo…")
            : init
              ? t("Criar")
              : t("Abrir")}
        </Button>
      </div>
    </Panel>
  );
}

function num(v: string) {
  const n = Number.parseInt(v, 10);
  return Number.isFinite(n) && n >= 0 ? n : 0;
}

/** Um repositório: endereço, senha, verificação, teste de restauração e retenção. */
export function RepoCard({ repo }: { repo: RepoView }) {
  const check = useCheckRepo();
  const test = useRestoreTest();
  const set = useSetRepo();
  const forget = useForget();
  const remove = useRemoveRepo();
  const [ret, setRet] = useState<Retention>(repo.retention);
  const [sim, setSim] = useState<ForgetDone | null>(null);
  const [confirm, setConfirm] = useState("");
  const retChanged = JSON.stringify(ret) !== JSON.stringify(repo.retention);

  const guard = (action: string) => {
    if (!inTauri) {
      notYet(action, "005");
      return false;
    }
    return true;
  };

  return (
    <Panel className="flex flex-col gap-4 p-5">
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div className="min-w-0">
          <h3 className="m-0 font-mono text-base font-semibold">{repo.id}</h3>
          <div className="mt-1 font-mono text-[13px] text-ax-text-code [overflow-wrap:anywhere]">
            {repo.location}
          </div>
        </div>
        <div className="flex flex-wrap gap-2">
          <Button
            variant="outline"
            disabled={check.isPending}
            title={t("Confere {subset} dos dados (subset): mais rápido que conferir tudo", {
              subset: repo.check_subset,
            })}
            onClick={() =>
              guard(t("Verificar")) &&
              check.mutate(repo.id, {
                onSuccess: (r) =>
                  (r.ok ? toast.success : toast.error)(t("Verificação de {id}", { id: repo.id }), {
                    description: `${r.message} · ${r.seconds} s`,
                  }),
                onError: (e) => void failDialog(t("A verificação do repositório não terminou"), e, "restic-check"),
              })
            }
          >
            {check.isPending
              ? t("Verificando…")
              : t("Verificar ({subset})", { subset: repo.check_subset })}
          </Button>
          <Button
            variant="outline"
            disabled={test.isPending}
            onClick={() =>
              guard(t("Teste de restauração")) &&
              test.mutate(
                { repo: repo.id, snapshot: null },
                {
                  onSuccess: (r) =>
                    (r.ok ? toast.success : toast.error)(t("Teste de restauração"), {
                      description: `${r.message} · ${r.seconds} s`,
                    }),
                  onError: (e) =>
                    void failDialog(t("O teste de restauração não terminou"), e, "restore-test"),
                },
              )
            }
          >
            {test.isPending ? t("Restaurando…") : t("Teste de restauração")}
          </Button>
        </div>
      </div>

      <div className="grid grid-cols-2 gap-3 text-sm xl:grid-cols-4">
        <div>
          <Label>{t("Senha")}</Label>
          <div className="mt-1">
            {repo.password_saved ? (
              <StatusPill status={{ label: t("Guardada"), tone: "ok" }} />
            ) : (
              <StatusPill status={{ label: t("Falta"), tone: "bad" }} />
            )}
          </div>
        </div>
        <div className="min-w-0">
          <Label>Cache</Label>
          <div className="mt-1 truncate font-mono text-[13px]" title={repo.cache ?? undefined}>
            {repo.cache ?? t("padrão do restic")}
          </div>
        </div>
        <div>
          <Label>{t("Última verificação")}</Label>
          <div className={cn("mt-1", repo.last_check && !repo.last_check.ok && "text-pill-bad")}>
            {repo.last_check ? (repo.last_check.ok ? "OK" : t("Falhou")) : t("nunca")}
            <div className="text-xs text-ax-faint">{whenText(repo.last_check?.at)}</div>
            <div className="text-xs text-ax-faint">
              <Term tip={t(TIP_SUBSET)}>{t("subset de {subset}", { subset: repo.check_subset })}</Term>
            </div>
          </div>
        </div>
        <div>
          <Label>{t("Usado por")}</Label>
          <div className="mt-1 font-mono text-[13px]">{repo.jobs.join(", ") || "—"}</div>
        </div>
      </div>

      <div className="flex flex-col gap-3 border-t border-ax-line pt-4">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <h4 className="m-0 text-sm font-semibold">{t("Retenção")}</h4>
          <span className="text-[13px] text-ax-text-2">{retentionText(repo.retention)}</span>
        </div>
        <div className="text-[13px] text-ax-text-2">
          <Term tip={t(TIP_SNAPSHOT)}>{t("Quantos snapshots manter.")}</Term> {t("0 desliga a regra.")}
        </div>
        <div className="grid grid-cols-2 gap-3 md:grid-cols-4">
          {(
            [
              ["keep_last", t("Últimos"), t("quantos dos mais recentes manter")],
              ["keep_daily", t("Diários"), t("quantos dias manter (um por dia)")],
              ["keep_weekly", t("Semanais"), t("quantas semanas manter (um por semana)")],
              ["keep_monthly", t("Mensais"), t("quantos meses manter (um por mês)")],
            ] as const
          ).map(([k, l, h]) => (
            <Field
              key={k}
              id={`${repo.id}-${k}`}
              label={l}
              type="number"
              value={String(ret[k])}
              onChange={(v) => setRet((r) => ({ ...r, [k]: num(v) }))}
              placeholder="0"
              hint={h}
            />
          ))}
        </div>
        <label className="flex items-center gap-2.5 text-sm">
          <input
            type="checkbox"
            checked={repo.allow_prune}
            onChange={(e) => {
              const on = e.target.checked;
              if (!guard(t("Permitir limpeza"))) return;
              set.mutate(
                {
                  id: repo.id,
                  retention: null,
                  allow_prune: on,
                  check_subset: null,
                  cache_dir: null,
                },
                {
                  onSuccess: () =>
                    toast.success(on ? t("Limpeza permitida") : t("Limpeza desligada"), {
                      description: on
                        ? t("Aplicar a retenção em {id} pode apagar snapshots antigos", { id: repo.id })
                        : t("Nada é apagado em {id}", { id: repo.id }),
                    }),
                  onError: (er) => toast.error(t("Não salvou"), { description: errText(er) }),
                },
              );
            }}
            className="size-[18px] accent-ax-accent"
          />
          <span>
            <Term tip={t(TIP_PRUNE)}>
              {t("Permitir limpeza (forget --prune) neste repositório")}
            </Term>
          </span>
        </label>
        <div className="flex flex-wrap justify-end gap-2.5">
          <Button
            variant="outline"
            disabled={!retChanged || set.isPending}
            onClick={() =>
              guard(t("Salvar retenção")) &&
              set.mutate(
                {
                  id: repo.id,
                  retention: ret,
                  allow_prune: null,
                  check_subset: null,
                  cache_dir: null,
                },
                {
                  onSuccess: () =>
                    toast.success(t("Retenção salva"), { description: retentionText(ret) }),
                  onError: (e) => toast.error(t("Não salvou"), { description: errText(e) }),
                },
              )
            }
          >
            {t("Salvar retenção")}
          </Button>
          <Button
            variant="outline"
            disabled={forget.isPending || retChanged}
            onClick={() =>
              guard(t("Simular retenção")) &&
              forget.mutate(
                { repo: repo.id, apply: false, confirm: null },
                {
                  onSuccess: setSim,
                  onError: (e) => void failDialog(t("A simulação da limpeza não terminou"), e, "forget"),
                },
              )
            }
          >
            {t("Simular retenção")}
          </Button>
        </div>
        {sim ? (
          <WarnBox className="flex flex-col gap-2.5 px-4 py-3.5 text-[13px] leading-normal">
            <div>
              {sim.applied
                ? t("Aplicado ({retention}): {keep} snapshots ficam, {remove} foram removidos.", {
                    retention: sim.retention,
                    keep: sim.keep,
                    remove: sim.remove,
                  })
                : t("Simulação ({retention}): {keep} snapshots ficam, {remove} seriam removidos.", {
                    retention: sim.retention,
                    keep: sim.keep,
                    remove: sim.remove,
                  })}
            </div>
            {!sim.applied && sim.remove > 0 ? (
              repo.allow_prune ? (
                <div className="flex flex-wrap items-center gap-2.5">
                  <span>{t("Para aplicar, digite")}</span>
                  <span className="font-mono">{repo.id}</span>
                  <input
                    aria-label={t("Confirmação")}
                    className={cn(controlClass, "h-9 w-48 font-mono")}
                    value={confirm}
                    onChange={(e) => setConfirm(e.target.value)}
                  />
                  <Button
                    disabled={confirm !== repo.id || forget.isPending}
                    className="border-pill-bad bg-transparent text-pill-bad hover:bg-pill-bad/10"
                    onClick={() =>
                      forget.mutate(
                        { repo: repo.id, apply: true, confirm },
                        {
                          onSuccess: (r) => {
                            setSim(r);
                            setConfirm("");
                            toast.success(t("Retenção aplicada"), {
                              description: t("{n} snapshots removidos", { n: r.remove }),
                            });
                          },
                          onError: (e) =>
                            void failDialog(t("A limpeza não terminou"), e, "forget"),
                        },
                      )
                    }
                  >
                    {t("Aplicar e limpar")}
                  </Button>
                </div>
              ) : (
                <div className="text-ax-text-2">
                  {t("A limpeza está desligada neste repositório; nada é apagado.")}
                </div>
              )
            ) : null}
          </WarnBox>
        ) : null}
      </div>

      <div className="flex flex-wrap items-center justify-between gap-3 border-t border-ax-line pt-4">
        <span className="text-[13px] text-ax-faint">
          {t("Remover tira do cadastro e do cofre. Nada é apagado no remote.")}
        </span>
        <ConfirmButton
          size="default"
          confirmLabel={t("Remover o repositório {id}?", { id: repo.id })}
          description={t("Tira do cadastro e a senha do cofre. Nada é apagado no remote: os snapshots continuam lá e dá para cadastrar de novo com a mesma senha.")}
          actionLabel={t("Remover")}
          pending={remove.isPending}
          pendingLabel={t("Removendo…")}
          disabled={repo.jobs.length > 0}
          title={
            repo.jobs.length
              ? t("Em uso por: {jobs}. Remova esses trabalhos antes.", { jobs: repo.jobs.join(", ") })
              : undefined
          }
          onConfirm={() => {
            if (!guard(t("Remover repositório"))) return;
            remove.mutate(repo.id, {
              onSuccess: () => toast.success(t("'{id}' tirado do cadastro", { id: repo.id })),
              onError: (e) => toast.error(t("Não foi possível remover"), { description: errText(e) }),
            });
          }}
        >
          {t("Remover do cadastro")}
        </ConfirmButton>
      </div>
    </Panel>
  );
}
