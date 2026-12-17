import { useEffect, useState } from "react";
import { toast } from "sonner";
import { CoreError, inTauri } from "@/data/api";
import {
  useAuthorizeRemote,
  useRcloneInfo,
  useRemoteList,
  useRemoteStatus,
  useRemoveRemote,
  useTestRemote,
} from "@/data/queries";
import { bytes, kindLabel, remotePill, remoteTestPill, tokenPill } from "@/data/remotes";
import type { RemoteView } from "@/data/schemas";
import { RemoteForm, SharedClientNote, richText } from "@/components/remotes/RemoteForm";
import { Button } from "@/components/ui/button";
import {
  Code,
  CodeBlock,
  ConfirmButton,
  ExampleTag,
  HelpPanel,
  HelpStep,
  Label,
  LoadingBlock,
  PageHeader,
  Panel,
  SectionTitle,
  StatusPill,
  WarnBox,
  notYet,
} from "@/components/common";
import { cn } from "@/lib/utils";
import { failDialog } from "@/components/common/dialogs";
import { locale, t } from "@/i18n";

function errText(e: unknown) {
  return e instanceof CoreError ? e.message : String(e);
}

function when(at?: string) {
  if (!at) return "—";
  const d = new Date(at);
  return Number.isNaN(d.getTime()) ? at : d.toLocaleString(locale());
}

export function RemotesPage() {
  const { data: remotes, isFetching, error: remotesError } = useRemoteList();
  const { data: info, refetch: refetchInfo, isFetching: checkingInfo } = useRcloneInfo();
  const [selected, setSelected] = useState<string | null>(null);
  const [adding, setAdding] = useState(false);

  // Seleciona o primeiro quando a lista chega ou quando o escolhido some.
  useEffect(() => {
    // Durante o refetch, um remote recém-cadastrado ainda não está na lista: espera.
    if (!remotes || isFetching) return;
    if (!selected || !remotes.some((r) => r.name === selected)) {
      setSelected(remotes[0]?.name ?? null);
    }
  }, [remotes, selected, isFetching]);

  if (!remotes) return <LoadingBlock label={t("Carregando os remotes…")} error={remotesError} />;
  const remote = remotes.find((r) => r.name === selected) ?? null;
  const showForm = adding || remotes.length === 0;

  return (
    <>
      <PageHeader
        label={t("Transporte · rclone")}
        title="Remotes"
        actions={
          <>
            <ExampleTag show={!inTauri} spec="004" />
            <Button
              variant={showForm ? "outline" : "default"}
              onClick={() => setAdding((a) => !a)}
              disabled={remotes.length === 0}
            >
              {showForm && remotes.length ? t("Fechar") : t("+ Novo remote")}
            </Button>
          </>
        }
      />

      <RcloneLine
        version={info?.version}
        config={info?.config}
        error={info?.error?.message}
        loaded={!!info}
        checking={checkingInfo}
        onRecheck={() => void refetchInfo()}
      />

      <HelpPanel id="remotes" title={t("O que é um remote")} className="mb-5">
        <p className="m-0">
          {t(
            "Um remote é um destino do rclone para onde o app copia os backups: Google Drive, um servidor SFTP ou NAS, um bucket S3 (AWS, R2, B2) ou uma pasta num disco.",
          )}
        </p>
        <HelpStep n={1}>{t("Clique em Novo remote e escolha o tipo.")}</HelpStep>
        <HelpStep n={2}>{t("Preencha os campos; cada um traz um exemplo e uma dica.")}</HelpStep>
        <HelpStep n={3}>
          {richText(t("Cadastre e clique em {test}. No Google Drive, autorize no navegador antes."), {
            test: <strong>{t("Testar conexão")}</strong>,
          })}
        </HelpStep>
        <p className="m-0">
          {richText(
            t(
              "Senhas e chaves ficam no {conf} da pasta de dados do app, nunca dentro do projeto. Remover um remote tira só a entrada dele; nada é apagado no destino.",
            ),
            { conf: <Code>rclone.conf</Code> },
          )}
        </p>
      </HelpPanel>

      <section className="flex flex-wrap items-start gap-5">
        <div className="flex min-w-0 flex-[1_1_300px] flex-col gap-2.5">
          {remotes.map((r) => (
            <button
              key={r.name}
              type="button"
              aria-pressed={!adding && r.name === selected}
              onClick={() => {
                setSelected(r.name);
                setAdding(false);
              }}
              className={cn(
                "flex cursor-pointer items-center justify-between gap-2.5 rounded-[10px] px-4 py-3.5 text-left text-ax-text",
                !adding && r.name === selected
                  ? "border-2 border-ax-accent bg-ax-selected"
                  : "border border-ax-line bg-ax-card hover:border-ax-control-line",
              )}
            >
              <div className="min-w-0">
                <div className="truncate font-mono font-semibold">{r.name}</div>
                <div className="truncate text-[13px] text-ax-text-2">
                  {kindLabel(r.kind, r.rclone_type)} · {r.base}
                </div>
              </div>
              <StatusPill status={remotePill(r)} className="flex-none" />
            </button>
          ))}
          {remotes.length === 0 ? (
            <Panel className="flex flex-col gap-1.5 px-4 py-3.5 text-sm text-ax-text-2">
              <strong className="text-ax-text">{t("Nenhum remote ainda.")}</strong>
              <span>
                {t(
                  "Escolha o tipo no formulário ao lado, preencha e clique em Cadastrar. Depois teste a conexão.",
                )}
              </span>
            </Panel>
          ) : null}
          <div className="px-1 pt-1 text-[13px] leading-normal text-ax-faint">
            {t(
              "O app lê e escreve o mesmo rclone.conf da linha de comando. Senhas SFTP ficam cifradas pelo rclone; segredos nunca aparecem na tela nem no histórico.",
            )}
          </div>
        </div>

        <div className="flex min-w-0 flex-[999_1_560px] flex-col gap-4">
          {showForm ? (
            <RemoteForm
              key="novo"
              onCancel={remotes.length ? () => setAdding(false) : undefined}
              onDone={(name) => {
                setAdding(false);
                setSelected(name);
              }}
            />
          ) : remote ? (
            <RemoteDetail key={remote.name} remote={remote} />
          ) : null}
        </div>
      </section>
    </>
  );
}

function RcloneLine({
  version,
  config,
  error,
  loaded,
  checking,
  onRecheck,
}: {
  version?: string;
  config?: string | null;
  error?: string;
  loaded: boolean;
  checking: boolean;
  onRecheck: () => void;
}) {
  const missing = loaded && !version;
  return (
    <>
      <div className="mb-5 flex flex-wrap items-center gap-x-5 gap-y-1 text-[13px] text-ax-text-2">
        <span>
          {version ? (
            <span className="font-mono">{version}</span>
          ) : missing ? (
            <span className="text-ax-warn">{error ?? t("rclone não encontrado")}</span>
          ) : (
            <span>{t("verificando o rclone…")}</span>
          )}
        </span>
        <span className="min-w-0 [overflow-wrap:anywhere]">
          rclone.conf:{" "}
          <span className="font-mono">
            {config ?? t("o padrão do rclone (o mesmo da linha de comando)")}
          </span>
        </span>
      </div>
      {missing ? (
        <WarnBox className="mb-5 flex flex-col gap-2.5 px-5 py-4 text-sm text-ax-warn-text">
          <strong>{t("O app precisa do rclone para falar com os remotes.")}</strong>
          <span>{t("Instale pelo terminal (PowerShell) com:")}</span>
          <CodeBlock>winget install --id Rclone.Rclone -e</CodeBlock>
          <span>{t("Depois feche e abra o terminal, ou o app, e verifique de novo.")}</span>
          <div>
            <Button variant="outline" size="sm" disabled={checking} onClick={onRecheck}>
              {checking ? t("Verificando…") : t("Verificar de novo")}
            </Button>
          </div>
        </WarnBox>
      ) : null}
    </>
  );
}

function RemoteDetail({ remote }: { remote: RemoteView }) {
  const test = useTestRemote();
  const authorize = useAuthorizeRemote();
  const remove = useRemoveRemote();
  const token = tokenPill(remote.token);
  const isDrive = remote.kind === "drive";

  function runTest() {
    if (!inTauri) return notYet(t("Testar conexão"), "004");
    test.mutate(remote.name, {
      onSuccess: (res) => {
        const pill = remoteTestPill(res.status);
        const ok = pill.tone === "ok";
        (ok ? toast.success : toast.error)(`${remote.name}: ${pill.label}`, {
          description: `${res.message} · ${res.ms} ms`,
        });
      },
      onError: (e) => void failDialog(t("O teste do remote não terminou"), e, "remote-test"),
    });
  }

  function runAuthorize() {
    if (!inTauri) return notYet(t("Autorizar no navegador"), "004");
    toast.info(t("Abrindo o navegador"), {
      description: t("Entre na conta Google e permita o acesso. O app espera até 5 minutos."),
    });
    authorize.mutate(remote.name, {
      onSuccess: (r) => toast.success(t("Token gravado"), { description: r.remote.token.message }),
      onError: (e) => void failDialog(t("A autorização não foi concluída"), e, "remote-auth"),
    });
  }

  function runRemove() {
    if (!inTauri) return notYet(t("Remover remote"), "004");
    remove.mutate(remote.name, {
      onSuccess: () =>
        toast.success(t("'{name}' tirado do rclone.conf", { name: remote.name }), {
          description: t("Nada foi apagado no destino."),
        }),
      onError: (e) => toast.error(t("Não foi possível remover"), { description: errText(e) }),
    });
  }

  return (
    <>
      <Panel className="flex flex-col gap-4 p-6">
        <div className="flex flex-wrap items-start justify-between gap-3">
          <div className="min-w-0">
            <h2 className="m-0 font-mono text-xl font-semibold">{remote.name}</h2>
            <div className="mt-1 text-sm text-ax-text-2">
              {kindLabel(remote.kind, remote.rclone_type)} ·{" "}
              <span className="font-mono">{remote.base}</span>
            </div>
          </div>
          <div className="flex flex-wrap gap-2.5">
            <Button variant="outline" disabled={test.isPending} onClick={runTest}>
              {test.isPending ? t("Testando…") : t("Testar conexão")}
            </Button>
            {isDrive ? (
              <Button disabled={authorize.isPending} onClick={runAuthorize}>
                {authorize.isPending
                  ? t("Esperando o navegador…")
                  : remote.secrets.token
                    ? t("Reautorizar no navegador")
                    : t("Autorizar no navegador")}
              </Button>
            ) : null}
          </div>
        </div>

        {isDrive && !remote.own_client ? <SharedClientNote /> : null}

        {isDrive && remote.own_client && remote.settings.oauth_test_mode ? (
          <WarnBox
            className={cn(
              "px-4 py-3.5 text-[13px] leading-[1.55]",
              remote.token.state === "expired" ? "text-pill-bad" : "text-ax-warn-text",
            )}
          >
            {remote.token.state === "expired" ? (
              <>
                <strong>{t("Token vencido.")}</strong>{" "}
                {t("Cópias para este remote ficam paradas até reautorizar no navegador.")}
              </>
            ) : (
              <>
                {richText(
                  t(
                    "O client OAuth está em {mode}, e o Google invalida o token a cada 7 dias. O app avisa 2 dias antes e recusa cópias com o token vencido em vez de deixá-las falhar. Publicar o app OAuth em produção acaba com isso.",
                  ),
                  { mode: <strong>{t("modo Teste")}</strong> },
                )}
                {token ? <> {t("Agora: {message}.", { message: remote.token.message })}</> : null}
              </>
            )}
          </WarnBox>
        ) : null}
      </Panel>

      <StatusPanel remote={remote} />

      <RemoteForm key={`edit-${remote.name}`} remote={remote} />

      <Panel className="flex flex-col gap-2.5 px-6 py-5">
        <SectionTitle>{t("Linha de comando")}</SectionTitle>
        <CodeBlock>
          {[
            `axp remote show ${remote.name}`,
            `axp remote test ${remote.name}`,
            `axp remote status ${remote.name}`,
            isDrive ? `axp remote authorize ${remote.name}` : null,
            `axp remote copy <pasta> ${remote.name} --to <subpasta> --dry-run`,
          ]
            .filter(Boolean)
            .join("\n")}
        </CodeBlock>
        <div className="flex flex-wrap items-center justify-between gap-3 pt-1">
          <span className="text-[13px] text-ax-faint">
            {t("Remover tira só a entrada do rclone.conf. Nada é apagado no destino.")}
          </span>
          <ConfirmButton
            size="default"
            confirmLabel={t("Remover o remote {name}?", { name: remote.name })}
            description={t(
              "Tira a entrada do rclone.conf. Nada é apagado no destino; para usar de novo, cadastre e autorize outra vez.",
            )}
            actionLabel={t("Remover")}
            pending={remove.isPending}
            pendingLabel={t("Removendo…")}
            onConfirm={runRemove}
          >
            {t("Remover do rclone.conf")}
          </ConfirmButton>
        </div>
      </Panel>
    </>
  );
}

function StatusPanel({ remote }: { remote: RemoteView }) {
  const { data: st, isFetching, refetch } = useRemoteStatus(remote.name);
  const last = remote.settings.last_test;
  const token =
    remote.kind === "drive" && !remote.secrets.token
      ? { label: t("Não autorizado"), tone: "warn" as const }
      : tokenPill(remote.token);
  const capped = st?.cap != null;
  const capTone =
    capped && st.uploaded_24h >= (st.cap ?? 0) ? "text-pill-bad" : capped ? "" : "text-ax-text-2";

  return (
    <Panel className="flex flex-col gap-2.5 px-6 py-5">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <SectionTitle>Status</SectionTitle>
        <div className="flex items-center gap-3">
          <span className="font-mono text-[13px] text-ax-faint">
            axp remote status {remote.name}
          </span>
          <Button variant="outline" size="sm" disabled={isFetching} onClick={() => void refetch()}>
            {isFetching ? t("Consultando…") : t("Atualizar")}
          </Button>
        </div>
      </div>
      <div className="grid grid-cols-2 gap-3 text-sm xl:grid-cols-4">
        <div>
          <Label>{t("Espaço")}</Label>
          <div className="mt-1">
            {st?.usage ? (
              t("{used} de {total}", { used: bytes(st.usage.used), total: bytes(st.usage.total) })
            ) : (
              <span className="line-clamp-3 text-ax-text-2" title={st?.usage_note ?? undefined}>
                {isFetching && !st ? t("consultando…") : (st?.usage_note ?? "—")}
              </span>
            )}
          </div>
        </div>
        <div>
          <Label>{t("Upload em 24 h")}</Label>
          <div className={cn("mt-1", capTone)}>
            {st ? bytes(st.uploaded_24h) : "—"}
            {capped ? (
              <> {t("de {cap}", { cap: bytes(st.cap) })}</>
            ) : (
              <span className="text-ax-text-2"> · {t("sem teto")}</span>
            )}
          </div>
        </div>
        <div>
          <Label>{t("Último teste")}</Label>
          <div className="mt-1">
            {last ? (
              <>
                {remoteTestPill(last.status).label} · {last.ms} ms
                <div className="text-xs text-ax-faint">{when(last.at)}</div>
              </>
            ) : (
              <span className="text-ax-text-2">{t("nunca")}</span>
            )}
          </div>
        </div>
        <div>
          <Label>Token</Label>
          <div className="mt-1">
            {token ? <StatusPill status={token} /> : <span className="text-ax-text-2">—</span>}
            {remote.token.expires_at ? (
              <div className="text-xs text-ax-faint">
                {t("vence {date}", { date: when(remote.token.expires_at) })}
              </div>
            ) : null}
          </div>
        </div>
      </div>
    </Panel>
  );
}
