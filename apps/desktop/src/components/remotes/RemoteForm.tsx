import { Fragment, useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { FileKey, FolderOpen } from "lucide-react";
import { toast } from "sonner";
import { core, CoreError, inTauri, pickFile, pickFolder } from "@/data/api";
import { useAddRemote, useSetRemote } from "@/data/queries";
import { KIND_ORDER, REMOTE_KINDS, type FieldInfo, exampleAddCommand } from "@/data/remotes";
import type { NewRemote, RemoteKind, RemoteUpdate, RemoteView } from "@/data/schemas";
import { Button } from "@/components/ui/button";
import {
  Code,
  CodeBlock,
  Field,
  HelpPanel,
  HelpStep,
  MissingNote,
  Panel,
  SectionTitle,
  SelectField,
  Term,
  WarnBox,
  notYet,
  openHelp,
} from "@/components/common";
import { cn } from "@/lib/utils";
import { t } from "@/i18n";

/** Mesma regra do axp-core (remote::validate_name). */
const NAME_RE = /^[A-Za-z0-9][A-Za-z0-9_.-]{0,39}$/;

function errText(e: unknown) {
  return e instanceof CoreError ? e.message : String(e);
}

/**
 * Frase traduzida com pedaços de JSX no meio: `richText(t(frase com {b}), { b: <strong/> })`.
 * A frase inteira é uma chave só; os pedaços entram no lugar das variáveis.
 */
export function richText(text: string, parts: Record<string, React.ReactNode>): React.ReactNode {
  return text
    .split(/\{(\w+)\}/g)
    .map((piece, i) =>
      i % 2 ? <Fragment key={i}>{piece in parts ? parts[piece] : `{${piece}}`}</Fragment> : piece,
    );
}

/** Aviso do cliente compartilhado do rclone (D-038). */
export function SharedClientNote({ half = false }: { half?: boolean }) {
  return (
    <WarnBox className="px-4 py-3 text-[13px] leading-[1.55] text-ax-warn-text">
      {half ? (
        <>
          {richText(t("{fill}, ou deixe os dois em branco."), {
            fill: <strong>{t("Preencha o Client ID e o Client secret juntos")}</strong>,
          })}{" "}
        </>
      ) : null}
      {richText(
        t(
          "{shared} funciona sem configurar nada, mas é bem mais lento por causa dos limites do Google. Recomendado: criar o seu client OAuth (grátis, uns 5 minutos).",
        ),
        { shared: <strong>{t("Cliente compartilhado do rclone:")}</strong> },
      )}{" "}
      <button
        type="button"
        onClick={() => openHelp("remotes-google")}
        className="cursor-pointer border-0 bg-transparent p-0 text-[13px] text-ax-link underline hover:text-ax-link-hover"
      >
        {t("Ver o passo a passo")}
      </button>
    </WarnBox>
  );
}

/** Passo a passo para criar o client OAuth próprio do Google Drive. */
function GoogleHelp() {
  return (
    <HelpPanel id="remotes-google" title={t("Como criar o client do Google")}>
      <p className="m-0">
        {richText(
          t(
            "O app usa um {term} seu, criado de graça no Google Cloud. Assim o Drive não divide limites com outros usuários do rclone, e as cópias ficam mais rápidas.",
          ),
          {
            term: (
              <Term tip={t("Par Client ID + Client secret que identifica o app junto ao Google")}>
                {t("client OAuth")}
              </Term>
            ),
          },
        )}
      </p>
      <HelpStep n={1}>
        {richText(t("Abra o {console} (console.cloud.google.com) e crie um projeto (ex.: {example})."), {
          console: <strong>Google Cloud Console</strong>,
          example: <Code>axchemy-backup</Code>,
        })}
      </HelpStep>
      <HelpStep n={2}>
        {richText(t("Em {menu}, ative a {api}."), {
          menu: <strong>{t("APIs e serviços → Biblioteca")}</strong>,
          api: <strong>Google Drive API</strong>,
        })}
      </HelpStep>
      <HelpStep n={3}>
        {richText(t("Em {screen}, escolha o tipo {external} e adicione o seu e-mail como {tester}."), {
          screen: <strong>{t("Tela de consentimento OAuth")}</strong>,
          external: <strong>{t("Externo")}</strong>,
          tester: <strong>{t("usuário de teste")}</strong>,
        })}
      </HelpStep>
      <HelpStep n={4}>
        {richText(t("Em {menu}, escolha o tipo {type}."), {
          menu: <strong>{t("Credenciais → Criar credenciais → ID do cliente OAuth")}</strong>,
          type: <strong>{t("App para computador")}</strong>,
        })}
      </HelpStep>
      <HelpStep n={5}>
        {richText(
          t("Copie o {id} e o {secret} para os campos acima, cadastre e clique em {authorize}."),
          {
            id: <strong>Client ID</strong>,
            secret: <strong>Client secret</strong>,
            authorize: <strong>{t("Autorizar no navegador")}</strong>,
          },
        )}
      </HelpStep>
      <p className="m-0">
        <strong>{t("Modo Teste:")}</strong>{" "}
        {t(
          "enquanto o app OAuth não for publicado, o Google faz o token expirar em 7 dias. Deixe marcada a opção de modo Teste para o app avisar antes; quando vencer, reautorize. Para acabar com isso, publique o app OAuth na tela de consentimento.",
        )}
      </p>
      <p className="m-0">
        {t(
          "Sem client próprio (campos em branco), o rclone usa o cliente compartilhado dele: funciona na hora, mas é bem mais lento porque os limites do Google são divididos entre todos os usuários do rclone. Dá para preencher depois, editando o remote, e reautorizar.",
        )}
      </p>
    </HelpPanel>
  );
}

type Limits = {
  root: string;
  transfers: string;
  bwlimit: string;
  daily_cap: string;
  test: boolean;
};

function limitsOf(r?: RemoteView): Limits {
  return {
    root: r?.settings.root ?? "",
    transfers: String(r?.settings.transfers ?? 4),
    bwlimit: r?.settings.bwlimit ?? "off",
    daily_cap: r?.settings.daily_cap ?? "off",
    test: r?.settings.oauth_test_mode ?? true,
  };
}

/** Campos do rclone + pasta raiz + limites. Serve para cadastrar e para editar. */
export function RemoteForm({
  remote,
  onDone,
  onCancel,
}: {
  /** Ausente = cadastro novo. */
  remote?: RemoteView;
  onDone?: (name: string) => void;
  onCancel?: () => void;
}) {
  const editing = !!remote;
  const [kind, setKind] = useState<Exclude<RemoteKind, "other">>(
    remote && remote.kind !== "other" ? remote.kind : "drive",
  );
  const [name, setName] = useState(remote?.name ?? "");
  // Campos não secretos vêm do rclone.conf; secretos sempre começam em branco.
  const [fields, setFields] = useState<Record<string, string>>(() => ({
    ...(remote?.fields ?? {}),
  }));
  const [limits, setLimits] = useState<Limits>(() => limitsOf(remote));
  // Erros só aparecem depois que o usuário sai do campo.
  const [touched, setTouched] = useState<Record<string, boolean>>({});
  const touch = (k: string) => () => setTouched((prev) => ({ ...prev, [k]: true }));
  const add = useAddRemote();
  const set = useSetRemote();
  const info = REMOTE_KINDS[kind];
  const editableFields = remote?.kind === "other" ? [] : info.fields;

  const setField = (k: string, v: string) => setFields((f) => ({ ...f, [k]: v }));
  const setLimit = <K extends keyof Limits>(k: K, v: Limits[K]) =>
    setLimits((l) => ({ ...l, [k]: v }));

  const kindFields = Object.fromEntries(
    editableFields.map((f) => [f.key, (fields[f.key] ?? "").trim()]).filter(([, v]) => v),
  );

  // Client próprio: os dois campos preenchidos agora, ou já salvos (o secret nunca volta).
  const clientId = (fields.client_id ?? "").trim();
  const clientSecret = (fields.client_secret ?? "").trim();
  const ownClient =
    kind === "drive" && !!clientId && (!!clientSecret || !!remote?.secrets.client_secret);
  const halfClient = kind === "drive" && !!clientId !== !!(clientSecret || remote?.secrets.client_secret);

  const newInput: NewRemote = {
    name: name.trim(),
    kind,
    fields: kindFields,
    root: limits.root.trim() || null,
    oauth_test_mode: kind === "drive" && limits.test && ownClient,
  };

  const missing = editableFields.filter(
    (f) =>
      f.required &&
      !(fields[f.key] ?? "").trim() &&
      !(editing && f.secret && remote?.secrets[f.key]),
  );
  const nameOk = NAME_RE.test(name.trim());
  const transfersOk =
    /^\d+$/.test(limits.transfers) && +limits.transfers >= 1 && +limits.transfers <= 32;
  const canSave = nameOk && missing.length === 0 && transfersOk;

  const { data: command } = useQuery({
    queryKey: ["remote-add-command", newInput],
    queryFn: () =>
      inTauri ? core.remoteAddCommand(newInput) : Promise.resolve(exampleAddCommand(newInput)),
    enabled: !editing,
  });

  function update(): RemoteUpdate {
    const changed: Record<string, string> = {};
    for (const f of editableFields) {
      const v = (fields[f.key] ?? "").trim();
      if (v && v !== (remote?.fields[f.key] ?? "")) changed[f.key] = v;
    }
    const s = remote!.settings;
    const root = limits.root.trim();
    return {
      name: remote!.name,
      fields: changed,
      root: root !== (s.root ?? "") ? root : null,
      transfers: +limits.transfers !== s.transfers ? +limits.transfers : null,
      bwlimit: limits.bwlimit.trim() !== s.bwlimit ? limits.bwlimit.trim() : null,
      daily_cap: limits.daily_cap.trim() !== s.daily_cap ? limits.daily_cap.trim() : null,
      oauth_test_mode:
        remote!.kind === "drive" && limits.test !== s.oauth_test_mode ? limits.test : null,
    };
  }

  function submit() {
    if (!inTauri) {
      notYet(editing ? t("Salvar remote") : t("Cadastrar remote"), "004");
      return;
    }
    if (editing) {
      set.mutate(update(), {
        onSuccess: (r) => {
          toast.success(t("Remote '{name}' salvo", { name: r.remote.name }), {
            description: r.cli,
          });
          if (r.warning) toast.warning(r.warning);
          // Segredos digitados não ficam na tela.
          setFields({ ...r.remote.fields });
          onDone?.(r.remote.name);
        },
        onError: (e) => toast.error(t("Não foi possível salvar"), { description: errText(e) }),
      });
    } else {
      add.mutate(newInput, {
        onSuccess: (r) => {
          toast.success(t("Remote '{name}' cadastrado", { name: r.remote.name }), {
            description: r.remote.kind === "drive" ? t("Agora autorize no navegador.") : r.remote.base,
          });
          if (r.warning) toast.warning(r.warning);
          onDone?.(r.remote.name);
        },
        onError: (e) =>
          toast.error(t("Não foi possível cadastrar o remote"), {
            description: errText(e),
          }),
      });
    }
  }

  async function browse(f: FieldInfo) {
    if (!inTauri) return notYet(t("Escolher no disco"), "004");
    const title = t(f.label);
    const picked = f.key === "key_file" ? await pickFile(title) : await pickFolder(title);
    if (picked) setField(f.key, picked);
  }

  const missingLabels = [
    ...(!editing && !nameOk ? [t("nome válido")] : []),
    ...missing.map((f) => t(f.label)),
    ...(!transfersOk ? [t("transferências de 1 a 32")] : []),
  ];

  const pending = add.isPending || set.isPending;

  return (
    <Panel className="flex flex-col gap-[18px] p-6">
      {!editing ? (
        <>
          <div className="flex flex-wrap items-center justify-between gap-3">
            <SectionTitle>{t("Novo remote")}</SectionTitle>
            {onCancel ? (
              <Button variant="outline" onClick={onCancel}>
                {t("Cancelar")}
              </Button>
            ) : null}
          </div>
          <div className="flex flex-wrap gap-2" role="radiogroup" aria-label={t("Tipo")}>
            {KIND_ORDER.map((k) => (
              <button
                key={k}
                type="button"
                role="radio"
                aria-checked={k === kind}
                onClick={() => setKind(k)}
                className={cn(
                  "cursor-pointer rounded-lg px-3.5 py-2 text-left text-sm",
                  k === kind
                    ? "border-2 border-ax-accent bg-ax-selected"
                    : "border border-ax-control-line bg-ax-card hover:border-ax-faint/60",
                )}
              >
                <div className="font-semibold">{t(REMOTE_KINDS[k].label)}</div>
                <div className="text-xs text-ax-text-2">{t(REMOTE_KINDS[k].description)}</div>
              </button>
            ))}
          </div>
          <Field
            id="remote-name"
            label={t("Nome no rclone.conf")}
            value={name}
            onChange={setName}
            onBlur={touch("name")}
            placeholder={t("ex.: gdrive, nas, backup-s3")}
            hint={t("Nome curto usado nos comandos: nome:pasta")}
            error={
              touched.name && name && !nameOk
                ? t("Até 40 caracteres: letras, números, - _ . (começa com letra ou número)")
                : null
            }
          />
        </>
      ) : null}

      {remote?.kind === "other" ? (
        <div className="text-[13px] leading-normal text-ax-text-2">
          {richText(
            t(
              "Remote do tipo {type}: o app ajusta pasta raiz e limites; os campos do rclone se editam com {cmd}.",
            ),
            {
              type: <span className="font-mono">{remote.rclone_type}</span>,
              cmd: <span className="font-mono">rclone config</span>,
            },
          )}
        </div>
      ) : (
        <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
          {editableFields.map((f) => {
            const keep = f.secret && editing && remote?.secrets[f.key];
            const id = `remote-${f.key}`;
            const value = fields[f.key] ?? "";
            if (f.options)
              return (
                <SelectField
                  key={f.key}
                  id={id}
                  label={t(f.label)}
                  optional={!f.required}
                  value={value}
                  onChange={(v) => setField(f.key, v)}
                  options={f.options.map((o) => ({ value: o, label: o }))}
                  placeholder={f.required ? t("Escolha…") : t("Padrão do rclone")}
                  hint={f.hint && t(f.hint)}
                />
              );
            const pickable = (kind === "local" && f.key === "remote") || f.key === "key_file";
            return (
              <Field
                key={f.key}
                id={id}
                label={t(f.label)}
                optional={!f.required}
                type={f.secret ? "password" : "text"}
                value={value}
                onChange={(v) => setField(f.key, v)}
                placeholder={
                  keep ? t("já definido · em branco mantém") : f.placeholder && t(f.placeholder)
                }
                hint={f.hint && t(f.hint)}
                className={cn(kind === "local" && f.key === "remote" && "md:col-span-2")}
              >
                {pickable ? (
                  <Button variant="outline" className="h-10" onClick={() => void browse(f)}>
                    {f.key === "key_file" ? (
                      <FileKey className="size-4" />
                    ) : (
                      <FolderOpen className="size-4" />
                    )}
                    {t("Escolher")}
                  </Button>
                ) : null}
              </Field>
            );
          })}
        </div>
      )}

      {kind === "drive" && remote?.kind !== "other" && !ownClient ? (
        <SharedClientNote half={halfClient} />
      ) : null}
      {kind === "drive" && remote?.kind !== "other" ? <GoogleHelp /> : null}

      <h3 className="mt-1 mb-0 text-[15px] font-semibold">{t("Pasta raiz e limites")}</h3>
      <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
        <Field
          id="remote-root"
          label={kind === "s3" ? t("Bucket e pasta") : t("Pasta raiz")}
          optional
          value={limits.root}
          onChange={(v) => setLimit("root", v)}
          placeholder={kind === "s3" ? t("meu-bucket/AxChemyBackups") : "AxChemyBackups"}
          hint={
            kind === "s3"
              ? t("Bucket, depois a pasta onde o app grava")
              : t("Onde o app grava dentro do remote. Vazio usa a raiz")
          }
        />
        <Field
          id="remote-transfers"
          label={t("Transferências paralelas")}
          value={limits.transfers}
          onChange={(v) => setLimit("transfers", v)}
          onBlur={touch("transfers")}
          placeholder="4"
          hint={t("Quantos arquivos sobem ao mesmo tempo (1 a 32). 4 serve bem")}
          error={touched.transfers && !transfersOk ? t("Use um número de 1 a 32") : null}
        />
        <Field
          id="remote-bwlimit"
          label={t("Limite de banda")}
          value={limits.bwlimit}
          onChange={(v) => setLimit("bwlimit", v)}
          placeholder="off"
          hint={richText(
            t(
              "{off} sem limite, {m5} = 5 MB/s. Por horário: {sched} = 5 MB/s a partir das 8h, sem limite a partir das 23h",
            ),
            {
              off: <Code>off</Code>,
              m5: <Code>5M</Code>,
              sched: <Code>08:00,5M 23:00,off</Code>,
            },
          )}
        />
        <Field
          id="remote-cap"
          label={t("Teto de envio por dia")}
          value={limits.daily_cap}
          onChange={(v) => setLimit("daily_cap", v)}
          placeholder={kind === "drive" ? "700G" : "off"}
          hint={
            kind === "drive"
              ? t("Máximo enviado em 24 h. O Drive aceita ~750G por dia; use 700G")
              : t("Máximo enviado em 24 h: off ou ex.: 500G")
          }
        />
      </div>

      <div className="flex flex-col gap-2.5 text-sm">
        {kind === "drive" && ownClient ? (
          <label className="flex items-center gap-2.5">
            <input
              type="checkbox"
              checked={limits.test}
              onChange={(e) => setLimit("test", e.target.checked)}
              className="size-[18px] accent-ax-accent"
            />
            {t("Client OAuth em modo Teste (o Google invalida o token a cada 7 dias)")}
          </label>
        ) : null}
        <label className="flex items-center gap-2.5">
          <input type="checkbox" checked disabled className="size-[18px] accent-ax-accent" />
          <span>
            {richText(t("Só {copy}, nunca {sync} (nada é apagado no destino)"), {
              copy: <span className="font-mono">copy</span>,
              sync: <span className="font-mono">sync</span>,
            })}
          </span>
        </label>
      </div>

      {!editing && command ? <CodeBlock>{command}</CodeBlock> : null}

      <div className="flex flex-wrap items-center justify-end gap-3">
        {!canSave ? <MissingNote items={missingLabels} /> : null}
        <Button disabled={!canSave || pending} onClick={submit}>
          {pending ? t("Salvando…") : editing ? t("Salvar") : t("Cadastrar")}
        </Button>
      </div>
    </Panel>
  );
}
