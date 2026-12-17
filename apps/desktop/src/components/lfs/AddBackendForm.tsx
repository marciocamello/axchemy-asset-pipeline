import { useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { FolderOpen } from "lucide-react";
import { toast } from "sonner";
import { core, CoreError, inTauri, pickFolder } from "@/data/api";
import { useAddBackend } from "@/data/queries";
import { KIND_INFO, KINDS, exampleAddCommand } from "@/data/lfs";
import type { BackendAdded, CoreBackendKind, NewBackend } from "@/data/schemas";
import { t } from "@/i18n";
import { Button } from "@/components/ui/button";
import {
  CodeBlock,
  Field,
  MissingNote,
  Panel,
  SectionTitle,
  SelectField,
  Term,
  notYet,
} from "@/components/common";

/** Mesma regra do axp-core (project::validate_id). */
const ID_RE = /^[a-z](?:[a-z0-9-]{0,38}[a-z0-9])?$/;

// Textos fixos em português: traduzidos com t(...) na hora de desenhar (chaves em i18n/en/lfs.ts).
const TIP_BARE =
  "Repositório Git sem pasta de trabalho: só guarda objetos. É o formato que o Git LFS usa como store.";
const TIP_BATCH = "Protocolo HTTP do Git LFS para enviar e baixar arquivos grandes.";
const TIP_LFS_URL = "Endereço que o Git LFS usa, gravado no .lfsconfig do projeto.";
const TIP_CMR =
  "Gravação convencional. Evite discos SMR para stores: ficam muito lentos em escritas longas.";

type Form = {
  id: string;
  name: string;
  storeDir: string;
  storeName: string;
  init: boolean;
  server: string;
  repo: string;
  url: string;
};

const empty: Form = {
  id: "",
  name: "",
  storeDir: "",
  storeName: "",
  init: true,
  server: "",
  repo: "",
  url: "",
};

function joinPath(dir: string, name: string) {
  const d = dir.trim().replace(/[\\/]+$/, "");
  return d && name.trim() ? `${d}\\${name.trim()}` : d;
}

function toInput(kind: CoreBackendKind, f: Form): NewBackend {
  // Store local = a pasta; cada projeto ganha <pasta>\<repo>.git (D-040).
  const storeName = f.storeName.trim();
  return {
    id: f.id.trim(),
    kind,
    name: f.name.trim() || null,
    path: kind === "local" ? joinPath(f.storeDir, storeName) || f.storeDir.trim() || null : null,
    server: kind === "forgejo" ? f.server.trim() || null : null,
    repo: ["forgejo", "github", "azure"].includes(kind) ? f.repo.trim() || null : null,
    url: kind === "http" ? f.url.trim() || null : null,
    init: kind === "local" && f.init,
  };
}

/**
 * O `lfs.url` montado com os campos atuais (mesma regra do axp-core::backend::build_url).
 * Devolve null enquanto faltar algo; aí a tela mostra o modelo.
 */
function previewUrl(b: NewBackend): string | null {
  const split = (s: string | null) => (s ?? "").trim().replace(/\.git$/, "").split("/").filter(Boolean);
  // Com uma parte a menos, o último pedaço é o repositório de cada projeto: `{repo}`.
  const parts = (s: string | null, n: number) => {
    const p = split(s);
    return p.length === n ? p : p.length === n - 1 ? [...p, "{repo}"] : null;
  };
  const enc = (s: string) => s.replace(/ /g, "%20");
  switch (b.kind) {
    case "local": {
      if (!b.path || !/^[a-zA-Z]:[\\/]/.test(b.path)) return null;
      const base = `file:///${b.path.replace(/\\/g, "/").replace(/\/+$/, "").split("/").map(enc).join("/")}`;
      return /\.git$/i.test(b.path.trim()) ? base : `${base}/{repo}.git`;
    }
    case "forgejo": {
      const server = (b.server ?? "").trim().replace(/\/+$/, "");
      const p = parts(b.repo, 2);
      if (!/^https?:\/\/\S+$/.test(server) || !p) return null;
      return `${server}/${p[0]}/${p[1]}.git/info/lfs`;
    }
    case "github": {
      const p = parts(b.repo, 2);
      return p ? `https://github.com/${p[0]}/${p[1]}.git/info/lfs` : null;
    }
    case "azure": {
      const p = parts(b.repo, 3);
      return p ? `https://dev.azure.com/${enc(p[0])}/${enc(p[1])}/_git/${p[2]}.git/info/lfs` : null;
    }
    case "http": {
      const u = (b.url ?? "").trim();
      return /^https?:\/\/\S+$/.test(u) ? u : null;
    }
  }
}

const repoField: Partial<
  Record<CoreBackendKind, { hint: string; placeholder: string; parts: number }>
> = {
  forgejo: {
    hint: "Dono (usuário ou organização). Cada projeto usa o próprio repositório desse dono. Para um repositório só, use dono/nome.",
    placeholder: "minha-org",
    parts: 2,
  },
  github: {
    hint: "Dono (usuário ou organização). Cada projeto usa o próprio repositório desse dono. Para um repositório só, use dono/nome.",
    placeholder: "minha-org",
    parts: 2,
  },
  azure: {
    hint: "organização/projeto. Cada projeto usa o próprio repositório. Para um só, use organização/projeto/repositório.",
    placeholder: "minhaorg/MeuJogo",
    parts: 3,
  },
};

/** Como a autenticação funciona em cada tipo. */
const AUTH_NOTE: Record<CoreBackendKind, string> = {
  local: "Não precisa de login: o store é uma pasta neste computador.",
  forgejo:
    "No primeiro push o Git pede usuário e token do servidor; o gerenciador de credenciais do Git guarda.",
  github:
    "No primeiro push o Git pede usuário e token (ou abre o login do GitHub); o gerenciador de credenciais do Git guarda.",
  azure:
    "No primeiro push o Git pede usuário e token (PAT) do Azure DevOps; o gerenciador de credenciais do Git guarda.",
  http: "Se o servidor pedir login, o Git pergunta usuário e token no primeiro push e o gerenciador de credenciais guarda.",
};

/** Cadastro de backend (`axp lfs backend add`). */
export function AddBackendForm({
  initialKind = "local",
  onDone,
  onCancel,
}: {
  initialKind?: CoreBackendKind;
  onDone: (added: BackendAdded) => void;
  onCancel: () => void;
}) {
  const [kind, setKind] = useState<CoreBackendKind>(initialKind);
  const [form, setForm] = useState<Form>(empty);
  const [touched, setTouched] = useState<Partial<Record<keyof Form, boolean>>>({});
  const add = useAddBackend();
  const set = (k: keyof Form) => (v: string | boolean) => setForm((f) => ({ ...f, [k]: v }));
  const touch = (k: keyof Form) => () => setTouched((prev) => ({ ...prev, [k]: true }));

  const input = toInput(kind, form);
  const idOk = ID_RE.test(input.id);
  const repoInfo = repoField[kind];
  const repoParts = form.repo.trim().replace(/\.git$/, "").split("/").filter(Boolean).length;
  const repoOk = !repoInfo || repoParts === repoInfo.parts || repoParts === repoInfo.parts - 1;
  const serverOk = /^https?:\/\/\S+$/.test(form.server.trim());
  const urlOk = /^https?:\/\/\S+$/.test(form.url.trim());

  const missing: string[] = [];
  if (!input.id) missing.push(t("id"));
  else if (!idOk) missing.push(t("id válido"));
  if (kind === "local" && !form.storeDir.trim()) missing.push(t("pasta do store"));
  if (kind === "forgejo" && !form.server.trim()) missing.push(t("servidor"));
  if (repoInfo && !form.repo.trim()) missing.push(t("repositório"));
  if (kind === "http" && !form.url.trim()) missing.push("URL");
  const fieldsOk = missing.length === 0;

  const { data: command, error: commandError } = useQuery({
    queryKey: ["backend-add-command", input],
    queryFn: () =>
      inTauri ? core.backendAddCommand(input) : Promise.resolve(exampleAddCommand(input)),
    retry: false,
  });

  async function choose() {
    if (!inTauri) return set("storeDir")("X:\\LFSStore");
    // Sem pasta sugerida: o store é sempre uma escolha explícita.
    const picked = await pickFolder(t("Pasta onde fica o store LFS"));
    if (picked) set("storeDir")(picked);
  }

  function submit() {
    if (!inTauri) return notYet(t("Cadastrar backend (só no app)"), "003");
    add.mutate(input, {
      onSuccess: (r) => {
        toast.success(t("Backend '{id}' cadastrado", { id: r.backend.id }), {
          description: r.initialized
            ? `${r.backend.url.includes("{repo}") ? t("Pasta do store criada") : t("Repositório bare criado")}. ${r.cli}`
            : r.cli,
        });
        if (r.warning) toast.warning(r.warning);
        setForm(empty);
        setTouched({});
        onDone(r);
      },
      onError: (e) =>
        toast.error(t("Não foi possível cadastrar"), {
          description: e instanceof CoreError ? e.message : String(e),
        }),
    });
  }

  const info = KIND_INFO[kind];
  const url = previewUrl(input);
  return (
    <Panel className="flex flex-col gap-4 p-[22px]">
      <div className="flex flex-col gap-1">
        <SectionTitle>{t("Adicionar backend")}</SectionTitle>
        <div className="text-[13px] text-ax-faint">
          <Term tip={t(TIP_LFS_URL)}>lfs.url</Term>
          {url ? ` ${t("que será gravado:")} ` : ` ${t("(modelo):")} `}
          <span
            className={`font-mono [overflow-wrap:anywhere] ${url ? "text-ax-text-code" : ""}`}
          >
            {url ?? info.urlHint}
          </span>
        </div>
      </div>
      <div className="grid grid-cols-1 gap-4 md:grid-cols-3">
        <SelectField
          id="bk-tipo"
          label={t("Tipo")}
          value={kind}
          placeholder={null}
          onChange={(v) => setKind(v as CoreBackendKind)}
          options={KINDS.map((k) => ({ value: k, label: KIND_INFO[k].label }))}
        />
        <Field
          id="bk-id"
          label="Id"
          value={form.id}
          onChange={set("id")}
          onBlur={touch("id")}
          placeholder="casa"
          error={
            touched.id && form.id && !idOk
              ? t("Use minúsculas, dígitos e '-', começando por letra.")
              : null
          }
          hint={t("Nome curto e permanente, usado nos comandos.")}
        />
        <Field
          id="bk-nome"
          label={t("Nome")}
          optional
          value={form.name}
          onChange={set("name")}
          mono={false}
          placeholder={kind === "local" ? t("Store local") : info.label}
          hint={t("Como aparece nas telas.")}
        />
      </div>

      {kind === "local" ? (
        <>
          <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
            <Field
              id="bk-store"
              label={t("Pasta do store")}
              value={form.storeDir}
              onChange={set("storeDir")}
              onBlur={touch("storeDir")}
              placeholder="X:\LFSStore"
              error={touched.storeDir && !form.storeDir.trim() ? t("Escolha a pasta do store.") : null}
              hint={
                <>
                  {t("De preferência um HD")} <Term tip={t(TIP_CMR)}>CMR</Term>
                  {t(", interno ou externo. Serve para vários projetos.")}
                </>
              }
            >
              <Button variant="outline" className="h-10 flex-none" onClick={() => void choose()}>
                <FolderOpen aria-hidden /> {t("Escolher…")}
              </Button>
            </Field>
          </div>
          <label className="flex cursor-pointer items-center gap-2 text-sm">
            <input
              type="checkbox"
              checked={form.init}
              onChange={(e) => set("init")(e.target.checked)}
              className="size-4 accent-ax-accent"
            />
            <span>{t("Criar a pasta agora, se ainda não existir")}</span>
          </label>
          <div className="text-[13px] leading-normal text-ax-text-2">
            {t("Cada projeto ganha o próprio repositório")} <Term tip={t(TIP_BARE)}>bare</Term>{" "}
            {t("dentro da pasta (ex.: X:\\LFSStore\\MeuJogo.git), criado quando você aplica o backend ao projeto. Dois projetos nunca dividem o mesmo repositório.")}
          </div>
        </>
      ) : null}

      {kind === "forgejo" ? (
        <Field
          id="bk-server"
          label={t("Servidor")}
          value={form.server}
          onChange={set("server")}
          onBlur={touch("server")}
          placeholder="https://git.exemplo.com"
          error={
            touched.server && form.server.trim() && !serverOk
              ? t("Comece com http:// ou https://.")
              : null
          }
          hint={t("Endereço do Forgejo ou Gitea.")}
        />
      ) : null}
      {repoInfo ? (
        <Field
          id="bk-repo"
          label={t("Repositório")}
          value={form.repo}
          onChange={set("repo")}
          onBlur={touch("repo")}
          placeholder={t(repoInfo.placeholder)}
          error={
            touched.repo && form.repo.trim() && !repoOk
              ? t("Use o formato {fmt}.", { fmt: t(repoInfo.placeholder) })
              : null
          }
          hint={t(repoInfo.hint)}
        />
      ) : null}
      {kind === "http" ? (
        <Field
          id="bk-url"
          label={t("URL do servidor LFS")}
          type="url"
          value={form.url}
          onChange={set("url")}
          onBlur={touch("url")}
          placeholder="https://lfs.exemplo.com/meujogo.git/info/lfs"
          error={
            touched.url && form.url.trim() && !urlOk ? t("Comece com http:// ou https://.") : null
          }
          hint={
            <>
              {t("O")} <Term tip={t(TIP_LFS_URL)}>lfs.url</Term> {t("completo, com")}{" "}
              <Term tip={t(TIP_BATCH)}>Batch API</Term>. {t("Ponha")}{" "}
              <span className="font-mono">{"{repo}"}</span>{" "}
              {t("onde entra o nome de cada projeto (ex.: {example}).", { example: "https://lfs.exemplo.com/{repo}.git/info/lfs" })}
            </>
          }
        />
      ) : null}

      <div className="flex flex-col gap-1.5">
        <div className="text-[13px] text-ax-faint">{t("Mesmo comando que um agente rodaria")}</div>
        <CodeBlock>
          {commandError instanceof Error ? commandError.message : (command ?? "…")}
        </CodeBlock>
      </div>
      <div className="text-[13px] leading-normal text-ax-text-2">
        <span className="font-semibold">{t("Login:")}</span> {t(AUTH_NOTE[kind])}{" "}
        {t("O app nunca guarda senha ou token.")}
      </div>
      <div className="flex flex-wrap items-center justify-end gap-2">
        {!fieldsOk ? <MissingNote items={missing} className="mr-auto" /> : null}
        <Button variant="outline" onClick={onCancel}>
          {t("Cancelar")}
        </Button>
        <Button disabled={!fieldsOk || add.isPending} onClick={submit}>
          {add.isPending ? t("Cadastrando…") : t("Cadastrar")}
        </Button>
      </div>
    </Panel>
  );
}
