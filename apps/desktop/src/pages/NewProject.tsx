import { Fragment, useState, type ReactNode } from "react";
import { Link, useNavigate } from "react-router";
import { useQuery } from "@tanstack/react-query";
import { Check, FolderOpen } from "lucide-react";
import { toast } from "sonner";
import { core, CoreError, inTauri, pickFolder } from "@/data/api";
import {
  engineLabel,
  useBackendList,
  useCreateProject,
  useLfsUse,
  useWizard,
} from "@/data/queries";
import { KIND_INFO, REPO_RE, backendPlace, repoOwner, suggestRepo, urlFor } from "@/data/lfs";
import { AddBackendForm } from "@/components/lfs/AddBackendForm";
import type { BackendView, FolderInspection, NewProject, WizardStep } from "@/data/schemas";
import { SPEC } from "@/app/specs";
import { cn } from "@/lib/utils";
import { Button } from "@/components/ui/button";
import {
  ChoiceCard,
  Code,
  CodeBlock,
  ConfirmButton,
  Field,
  HelpPanel,
  HelpStep,
  Label,
  LoadingBlock,
  MissingNote,
  PageHeader,
  Panel,
  Pill,
  SectionTitle,
  StatusPill,
  Term,
  notYet,
} from "@/components/common";
import { REMOTE_PLACEHOLDER, normalizeRemote, providerLabel, remoteError } from "@/data/git";
import { getLang, num, t } from "@/i18n";

/** Encaixa elementos (Code, Link…) nos `{nome}` de uma frase já traduzida. */
function fill(text: string, parts: Record<string, ReactNode>): ReactNode {
  return text.split(/(\{\w+\})/).map((s, i) => {
    const m = /^\{(\w+)\}$/.exec(s);
    return m && m[1] in parts ? <Fragment key={i}>{parts[m[1]]}</Fragment> : s;
  });
}

/** Mesmas regras do axp-core (project::validate_id / validate_remote). */
const ID_RE = /^[a-z](?:[a-z0-9-]{0,38}[a-z0-9])?$/;

type Form = { id: string; name: string; remote: string; branch: string };
type Touched = Partial<Record<keyof Form, boolean>>;

/** Fora do app não há disco: inspeção de exemplo para a revisão visual. */
function exampleInspection(path: string): FolderInspection {
  const name = path.split(/[\\/]/).filter(Boolean).pop() ?? "Projeto";
  return {
    path,
    kind: "unreal",
    name,
    uproject: { file_name: `${name}.uproject`, name, engine: "5.4" },
    suggested_id: "meujogo",
    git_repo: true,
    git_remote: "git@git.exemplo.com:time/meujogo.git",
    git_branch: "main",
    git_default_branch: "main",
  };
}

/** Versão local do `project::create_command`, usada só fora do app. */
function exampleCommand(input: NewProject) {
  const q = (s: string) => (/\s/.test(s) ? `"${s}"` : s);
  let cmd = `axp project create ${input.id} --path ${q(input.path)}`;
  if (input.name) cmd += ` --name ${q(input.name)}`;
  if (input.remote) cmd += ` --remote ${q(input.remote)}`;
  if (input.branch && input.branch !== "main") cmd += ` --branch ${input.branch}`;
  if (input.kind) cmd += ` --kind ${input.kind}`;
  return cmd;
}

export function NewProjectPage() {
  const { data, error: wizardError } = useWizard();
  const navigate = useNavigate();
  const create = useCreateProject();
  const applyLfs = useLfsUse();
  const { data: backends = [] } = useBackendList();

  const [step, setStep] = useState(0);
  const [path, setPath] = useState("");
  const [inspection, setInspection] = useState<FolderInspection | null>(null);
  const [inspectError, setInspectError] = useState<string | null>(null);
  const [form, setForm] = useState<Form>({ id: "", name: "", remote: "", branch: "main" });
  const [touched, setTouched] = useState<Touched>({});
  /** De onde veio a URL do remoto: lida do `origin` da pasta ou digitada. */
  const [remoteFrom, setRemoteFrom] = useState<"git" | null>(null);
  /** Backend LFS: null = ainda não escolhido; "" = registrar sem trocar; id = backend. */
  const [lfs, setLfs] = useState<LfsChoice>({ backend: null, repo: null, fromLocal: false });
  const backend = lfs.backend ?? "";
  const chosenBackend = backends.find((b) => b.id === backend) ?? null;
  const lfsRepo = lfs.repo ?? suggestRepo(form.name || inspection?.name || form.id);
  const lfsErr = chosenBackend ? repoProblem(chosenBackend, lfsRepo) : null;

  if (!data) return <LoadingBlock error={wizardError} />;
  const last = data.steps.length - 1;

  const input: NewProject = {
    id: form.id,
    path: inspection?.path ?? path,
    name:
      form.name.trim() && form.name.trim() !== inspection?.name ? form.name.trim() : null,
    remote: form.remote.trim() ? normalizeRemote(form.remote) : null,
    branch: form.branch.trim() || null,
  };

  const originOk = !!inspection && !inspection.registered_as;
  const idOk = ID_RE.test(form.id);
  const remoteErr = remoteError(form.remote);
  const codeOk = idOk && !remoteErr && !!form.branch.trim();
  const missing = (i: number) =>
    i === 0
      ? [!inspection ? t("ler a pasta do projeto (Escolher pasta… ou Ler pasta)") : "", inspection?.registered_as ? t("escolher uma pasta ainda não registrada") : ""].filter(Boolean)
      : i === 1
        ? [!idOk ? t("id válido") : "", remoteErr ? t("URL do remoto válida (ou em branco)") : "", !form.branch.trim() ? t("branch") : ""].filter(Boolean)
        : i === 2
          ? [lfs.backend === null ? t("escolher um backend ou “Registrar sem trocar o backend agora”") : "", lfsErr ? t("nome de repositório válido") : ""].filter(Boolean)
          : [];
  const lfsOk = lfs.backend !== null && !lfsErr;
  const canLeave = (i: number) => (i === 0 ? originOk : i === 1 ? codeOk : i === 2 ? lfsOk : true);
  const maxReachable = !originOk ? 0 : !codeOk ? 1 : !lfsOk ? 2 : last;

  async function inspect(target: string) {
    setPath(target);
    setInspectError(null);
    setInspection(null);
    if (!target.trim()) return;
    try {
      const result = inTauri ? await core.folderInspect(target.trim()) : exampleInspection(target);
      setInspection(result);
      setForm((f) => ({
        ...f,
        id: f.id || result.suggested_id,
        name: f.name || result.name,
        // Pasta que já é repositório Git: usa o remoto `origin` e a branch padrão dele
        // (não a do checkout de agora, que pode ser uma branch de trabalho).
        remote: f.remote || result.git_remote || "",
        branch:
          (result.git_default_branch ?? result.git_branch) && (f.branch === "main" || !f.branch)
            ? (result.git_default_branch ?? result.git_branch ?? "main")
            : f.branch,
      }));
      setRemoteFrom(result.git_remote ? "git" : null);
    } catch (e) {
      setInspectError(e instanceof Error ? e.message : String(e));
    }
  }

  async function choose() {
    if (!inTauri) {
      await inspect("X:\\Projetos\\MeuJogo");
      return;
    }
    const picked = await pickFolder(t("Pasta do projeto Unreal"));
    if (picked) await inspect(picked);
  }

  function submit() {
    if (!inTauri) {
      notYet(t("Criar projeto (só no app)"), SPEC.projects);
      return;
    }
    create.mutate(input, {
      onSuccess: (r) => {
        toast.success(t("Projeto '{id}' registrado", { id: r.project.id }), { description: r.cli });
        if (r.warning) toast.warning(r.warning);
        const id = r.project.id;
        if (!backend) {
          navigate(`/projetos/${id}`);
          return;
        }
        // Depois do registro, aplica o backend (mesmo que `axp lfs use`).
        applyLfs.mutate(
          {
            project: id,
            backend,
            repo: chosenBackend?.shared ? lfsRepo : null,
            fromLocal: lfs.fromLocal,
          },
          {
            onSuccess: (a) => {
              if (a.blocked) {
                toast.warning(t("Projeto criado; o .lfsconfig não foi trocado"), {
                  description: t(
                    "{n} objetos não estão na pasta nem no destino. Veja a lista e decida na aba LFS do projeto.",
                    { n: num(a.missing.length) },
                  ),
                  duration: 15000,
                });
                return;
              }
              toast.success(
                a.plan.action === "migrate"
                  ? t("{n} objetos migrados para '{backend}'", { n: num(a.plan.objects), backend })
                  : t("Backend '{backend}' aplicado", { backend }),
                { description: a.cli },
              );
            },
            onError: (e) =>
              toast.error(t("Projeto criado, mas o backend não foi aplicado"), {
                description: t("{erro} Tente de novo na aba LFS do projeto.", {
                  erro: e instanceof CoreError ? e.message : String(e),
                }),
              }),
            onSettled: () => navigate(`/projetos/${id}`),
          },
        );
      },
      onError: (e) => {
        toast.error(t("Não foi possível criar o projeto"), {
          description: e instanceof CoreError ? e.message : String(e),
        });
      },
    });
  }

  return (
    <>
      <PageHeader
        breadcrumb={
          <>
            <Link to="/projetos" className="text-ax-text-2">
              {t("Projetos")}
            </Link>{" "}
            / {t("Novo projeto")}
          </>
        }
        label={t("Passo {n} de {total}", { n: step + 1, total: data.steps.length })}
        title={t("Novo projeto")}
        actions={
          path || form.id ? (
            <ConfirmButton
              size="default"
              confirmLabel={t("Descartar o que preencheu?")}
              onConfirm={() => navigate("/projetos")}
            >
              {t("Cancelar")}
            </ConfirmButton>
          ) : (
            <Button variant="outline" asChild>
              <Link to="/projetos">{t("Cancelar")}</Link>
            </Button>
          )
        }
      />

      <section className="flex flex-wrap items-start gap-6">
        <Stepper steps={data.steps} current={step} maxReachable={maxReachable} onPick={setStep} />

        <div className="flex min-w-0 flex-[999_1_520px] flex-col gap-5">
          {step === 0 ? (
            <OriginStep
              path={path}
              inspection={inspection}
              error={inspectError}
              onPath={(p) => {
                setPath(p);
                setInspection(null);
                setInspectError(null);
              }}
              onInspect={() => void inspect(path)}
              onChoose={() => void choose()}
            />
          ) : step === 1 ? (
            <CodeStep
              form={form}
              setForm={setForm}
              touched={touched}
              setTouched={setTouched}
              idOk={idOk}
              remoteErr={remoteErr}
              remoteFrom={remoteFrom}
              onRemoteEdit={() => setRemoteFrom(null)}
              currentBranch={inspection?.git_branch}
            />
          ) : step === 2 ? (
            <BackendStep
              backends={backends}
              choice={lfs}
              setChoice={setLfs}
              projectId={form.id}
              projectName={form.name || inspection?.name || form.id}
            />
          ) : step === last ? (
            <ReviewStep
              input={input}
              inspection={inspection}
              backend={chosenBackend}
              repo={lfsRepo}
              fromLocal={lfs.fromLocal}
            />
          ) : (
            <PendingStep step={data.steps[step]} index={step} />
          )}

          <div className="flex flex-wrap justify-between gap-3">
            <Button
              variant="outline"
              disabled={step === 0}
              onClick={() => setStep((s) => Math.max(0, s - 1))}
            >
              {t("Voltar")}
            </Button>
            {step < last ? (
              <div className="flex flex-col items-end gap-1">
                <Button
                  disabled={!canLeave(step)}
                  onClick={() => setStep((s) => Math.min(last, s + 1))}
                >
                  {t("Continuar para {etapa}", {
                    etapa:
                      getLang() === "en"
                        ? t(data.steps[step + 1].title)
                        : data.steps[step + 1].title.toLowerCase(),
                  })}
                </Button>
                <MissingNote items={missing(step)} />
              </div>
            ) : (
              <Button
                disabled={!originOk || !codeOk || !lfsOk || create.isPending || applyLfs.isPending}
                onClick={submit}
              >
                {create.isPending
                  ? t("Criando…")
                  : applyLfs.isPending
                    ? t("Aplicando backend…")
                    : t("Criar projeto")}
              </Button>
            )}
          </div>
        </div>
      </section>
    </>
  );
}

function Stepper({
  steps,
  current,
  maxReachable,
  onPick,
}: {
  steps: WizardStep[];
  current: number;
  maxReachable: number;
  onPick: (i: number) => void;
}) {
  return (
    <Panel className="flex-[1_1_220px] p-5">
      <ol className="m-0 flex list-none flex-col gap-[18px] p-0">
        {steps.map((s, i) => {
          const done = i < current;
          const active = i === current;
          const reachable = i <= maxReachable;
          return (
            <li key={s.title}>
              <button
                type="button"
                disabled={!reachable}
                onClick={() => onPick(i)}
                aria-current={active ? "step" : undefined}
                className="flex w-full cursor-pointer items-start gap-3 border-0 bg-transparent p-0 text-left disabled:cursor-not-allowed"
              >
                <span
                  className={cn(
                    "flex size-7 flex-none items-center justify-center rounded-full text-[13px] font-bold",
                    done && "bg-ax-accent text-ax-accent-ink",
                    active && "border-2 border-ax-accent bg-ax-active text-ax-link",
                    !done && !active && "border border-ax-control-line bg-ax-control text-ax-faint",
                  )}
                >
                  {done ? (
                    <Check className="size-4" strokeWidth={3} aria-label={t("Concluído")} />
                  ) : (
                    i + 1
                  )}
                </span>
                <div>
                  <div
                    className={cn(
                      "font-semibold",
                      done || active ? "text-ax-text" : "text-ax-text-2",
                    )}
                  >
                    {t(s.title)}
                  </div>
                  <div className="text-[13px] text-ax-faint">{t(s.hint)}</div>
                </div>
              </button>
            </li>
          );
        })}
      </ol>
    </Panel>
  );
}

function StepIntro({ label, title, text }: { label: string; title: string; text: string }) {
  return (
    <div>
      <Label>{label}</Label>
      <h2 className="mt-1.5 mb-0 text-xl font-semibold">{title}</h2>
      <div className="mt-1.5 text-sm leading-normal text-ax-text-2">{text}</div>
    </div>
  );
}

function OriginStep({
  path,
  inspection,
  error,
  onPath,
  onInspect,
  onChoose,
}: {
  path: string;
  inspection: FolderInspection | null;
  error: string | null;
  onPath: (p: string) => void;
  onInspect: () => void;
  onChoose: () => void;
}) {
  return (
    <Panel className="flex flex-col gap-[18px] p-6">
      <StepIntro
        label={t("Origem")}
        title={t("De onde vem o projeto?")}
        text={t(
          "Escolha a pasta do projeto: a raiz de qualquer repositório Git, ou a pasta de um projeto Unreal (a que tem o arquivo .uproject). O app lê o remoto e a branch do Git e, no Unreal, o .uproject. Nada é alterado na pasta.",
        )}
      />
      <Field
        id="origem"
        label={t("Pasta do projeto")}
        value={path}
        onChange={onPath}
        onEnter={() => path.trim() && onInspect()}
        placeholder="X:\Projetos\MeuJogo"
        hint={t("Cole o caminho e tecle Enter, ou use Escolher pasta…")}
      >
        <Button variant="outline" onClick={onInspect} disabled={!path.trim()}>
          {t("Ler pasta")}
        </Button>
        <Button onClick={onChoose}>
          <FolderOpen aria-hidden="true" />
          {t("Escolher pasta…")}
        </Button>
      </Field>

      {error ? (
        <div className="rounded-lg border border-pill-bad/40 bg-pill-bad-bg px-4 py-3 text-[13px] text-pill-bad">
          {error}
        </div>
      ) : null}

      {inspection ? (
        <div className="grid grid-cols-1 gap-4 rounded-[10px] border border-ax-line bg-ax-field p-4 sm:grid-cols-3">
          <div>
            <Label>{t("Projeto")}</Label>
            <div className="mt-1 font-semibold">{inspection.name}</div>
          </div>
          <div>
            <Label>{t("Tipo")}</Label>
            <div className="mt-1">
              {inspection.kind === "unreal" ? t("Projeto Unreal") : t("Repositório Git (genérico)")}
            </div>
          </div>
          {inspection.uproject ? (
            <div>
              <Label>Engine</Label>
              <div className="mt-1">
                {engineLabel(inspection.uproject.engine)}
                <span className="ml-2 font-mono text-[12px] text-ax-faint">{inspection.uproject.file_name}</span>
              </div>
            </div>
          ) : (
            <div />
          )}
          <div className="sm:col-span-3">
            <Label>Git</Label>
            <div className="mt-1 text-[13px] [overflow-wrap:anywhere]">
              {inspection.git_repo ? (
                inspection.git_remote ? (
                  fill(
                    !inspection.git_branch
                      ? t("Repositório com remoto {remoto}. Preenchido no próximo passo.")
                      : inspection.git_default_branch &&
                          inspection.git_default_branch !== inspection.git_branch
                        ? t(
                            "Repositório com remoto {remoto} (checkout atual: {branch}; branch principal do remoto: {principal}). Preenchido no próximo passo.",
                          )
                        : t(
                            "Repositório com remoto {remoto} (checkout atual: {branch}). Preenchido no próximo passo.",
                          ),
                    {
                      remoto: <Code>{inspection.git_remote}</Code>,
                      branch: <Code>{inspection.git_branch}</Code>,
                      principal: <Code>{inspection.git_default_branch}</Code>,
                    },
                  )
                ) : (
                  t("Repositório Git sem remoto origin: informe a URL no próximo passo, se quiser.")
                )
              ) : (
                t("A pasta ainda não é um repositório Git. Tudo bem: o registro não depende disso.")
              )}
            </div>
          </div>
          {inspection.registered_as ? (
            <div className="text-[13px] text-ax-warn sm:col-span-3">
              {fill(t("Esta pasta já está registrada no projeto {projeto}."), {
                projeto: (
                  <Link to={`/projetos/${inspection.registered_as}`}>
                    {inspection.registered_as}
                  </Link>
                ),
              })}
            </div>
          ) : null}
        </div>
      ) : null}
    </Panel>
  );
}

function CodeStep({
  form,
  setForm,
  touched,
  setTouched,
  idOk,
  remoteErr,
  remoteFrom,
  onRemoteEdit,
  currentBranch,
}: {
  currentBranch?: string;
  form: Form;
  setForm: (f: (prev: Form) => Form) => void;
  touched: Touched;
  setTouched: (f: (prev: Touched) => Touched) => void;
  idOk: boolean;
  remoteErr: string | null;
  remoteFrom: "git" | null;
  onRemoteEdit: () => void;
}) {
  const set = (k: keyof Form) => (v: string) => setForm((f) => ({ ...f, [k]: v }));
  const touch = (k: keyof Form) => () => setTouched((t) => ({ ...t, [k]: true }));
  const remote = form.remote.trim();
  const legacy = remote && normalizeRemote(remote) !== remote;
  return (
    <>
      <Panel className="flex flex-col gap-[18px] p-6">
        <StepIntro
          label={t("Código")}
          title={t("Como o projeto se chama e onde fica o código?")}
          text={t(
            "O código vai para o remoto Git que você quiser: GitHub, GitLab, Forgejo/Gitea, Azure DevOps, Bitbucket, um servidor próprio ou uma pasta. Os arquivos grandes vão para o backend LFS do próximo passo.",
          )}
        />
        <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
          <Field
            id="pid"
            label={t("Id")}
            value={form.id}
            onChange={set("id")}
            onBlur={touch("id")}
            placeholder={t("meu-jogo")}
            hint={fill(t("Curto e permanente; usado na CLI ({comando})."), {
              comando: <Code>axp project show {form.id || t("meu-jogo")}</Code>,
            })}
            error={
              (touched.id || form.id) && !idOk
                ? t("Use minúsculas, dígitos e “-”, começando por letra (até 40). Ex.: meu-jogo")
                : null
            }
          />
          <Field
            id="pname"
            label={t("Nome de exibição")}
            value={form.name}
            onChange={set("name")}
            mono={false}
            optional
            placeholder={t("Meu Jogo")}
            hint={t("Só para exibir no app. Em branco, usa o nome do .uproject ou da pasta.")}
          />
          <Field
            id="premote"
            label={t("URL do remoto Git")}
            className="md:col-span-2"
            value={form.remote}
            onChange={(v) => {
              set("remote")(v);
              onRemoteEdit();
            }}
            onBlur={touch("remote")}
            optional
            placeholder={t(REMOTE_PLACEHOLDER)}
            error={touched.remote || remoteFrom ? remoteErr : null}
            hint={
              remote && !remoteErr ? (
                <>
                  {remoteFrom === "git" ? `${t("Lido do origin da pasta")} · ` : ""}
                  {fill(t("Servidor: {servidor}"), {
                    servidor: <strong className="text-ax-text-2">{providerLabel(remote)}</strong>,
                  })}
                  {legacy ? (
                    <>
                      {" · "}
                      {fill(t("vai ser gravado como {url}"), {
                        url: <Code>{normalizeRemote(remote)}</Code>,
                      })}
                    </>
                  ) : null}
                </>
              ) : (
                t(
                  "A URL de clone (HTTPS ou SSH) que o servidor mostra no botão Clone. Pode ficar em branco por enquanto.",
                )
              )
            }
          />
          <Field
            id="pbranch"
            label={t("Branch principal")}
            value={form.branch}
            onChange={set("branch")}
            onBlur={touch("branch")}
            placeholder="main"
            hint={
              currentBranch && currentBranch !== form.branch
                ? fill(
                    t(
                      "A branch principal do remoto (main, master…), não a do checkout de agora. A pasta está agora em {branch}; isso não muda nada.",
                    ),
                    { branch: <Code>{currentBranch}</Code> },
                  )
                : t("A branch principal do remoto (main, master, develop…).")
            }
            error={touched.branch && !form.branch.trim() ? t("Informe a branch (ex.: main).") : null}
          />
        </div>
      </Panel>
      <HelpPanel id="novo-projeto-remoto">
        <HelpStep n={1}>
          {fill(
            t(
              "Crie um repositório vazio no seu servidor Git (sem README) e copie a URL do botão {clone}.",
            ),
            { clone: <strong>Clone</strong> },
          )}
        </HelpStep>
        <HelpStep n={2}>
          {fill(
            t("{https} é o mais simples no Windows. Com {ssh}, a chave precisa estar cadastrada no servidor."),
            {
              https: (
                <Term
                  tip={t(
                    "https://servidor/time/jogo.git: pede usuário e token na primeira vez e o gerenciador de credenciais do Git guarda.",
                  )}
                >
                  HTTPS
                </Term>
              ),
              ssh: (
                <Term tip={t("git@servidor:time/jogo.git: usa sua chave SSH, cadastrada no servidor.")}>
                  SSH
                </Term>
              ),
            },
          )}
        </HelpStep>
        <HelpStep n={3}>
          {t(
            "Nunca cole senha ou token dentro da URL: o Git pede na primeira vez e guarda no gerenciador de credenciais do Windows.",
          )}
        </HelpStep>
        <HelpStep n={4}>
          {fill(
            t(
              "Se a pasta já tem um {origin}, o app preenche sozinho. O formato antigo {dononome} ainda é aceito e vira o endereço do GitHub.",
            ),
            { origin: <Code>origin</Code>, dononome: <Code>{t("dono/nome")}</Code> },
          )}
        </HelpStep>
      </HelpPanel>
    </>
  );
}

/** Escolha do backend LFS no wizard. `null` = ainda não escolheu (nada vem marcado). */
export type LfsChoice = { backend: string | null; repo: string | null; fromLocal: boolean };

function BackendStep({
  backends,
  choice,
  setChoice,
  projectId,
  projectName,
}: {
  backends: BackendView[];
  choice: LfsChoice;
  setChoice: (f: (c: LfsChoice) => LfsChoice) => void;
  projectId: string;
  projectName: string;
}) {
  const [adding, setAdding] = useState(false);
  const chosen = backends.find((b) => b.id === choice.backend);
  const repo = choice.repo ?? suggestRepo(projectName);
  const err = chosen ? repoProblem(chosen, repo) : null;
  const url = chosen ? urlFor(chosen, repo) : null;
  return (
    <>
      <Panel className="flex flex-col gap-[18px] p-6">
        <div>
          <h2 className="m-0 text-xl font-semibold">{t("Onde ficam os binários?")}</h2>
          <div className="mt-1.5 text-sm leading-normal text-ax-text-2">
            {t(
              "Escolha o backend LFS deste projeto. Cada projeto ganha o próprio repositório dentro do backend (ex.: X:\\LFSStore\\MeuJogo.git); dois projetos nunca dividem um repositório. Dá para trocar depois na aba LFS do projeto.",
            )}
          </div>
        </div>
        <fieldset className="m-0 border-0 p-0">
          <legend className="ax-label mb-2.5">{t("Backend LFS")}</legend>
          <div className="grid grid-cols-1 gap-3 xl:grid-cols-2">
            {backends.map((b) => {
              const lockedBy = !b.shared ? b.projects[0] : undefined;
              return (
                <ChoiceCard
                  key={b.id}
                  name="backend"
                  checked={b.id === choice.backend}
                  disabled={!!lockedBy}
                  onSelect={() => setChoice((c) => ({ ...c, backend: b.id }))}
                >
                  <div className="font-semibold">
                    {b.name} <span className="font-normal text-ax-faint">· {b.id}</span>
                  </div>
                  <div className="font-mono text-[12.5px] text-ax-text-code [overflow-wrap:anywhere]">
                    {backendPlace(b)}
                  </div>
                  <div className="flex flex-wrap gap-1.5">
                    <StatusPill status={{ label: t(KIND_INFO[b.kind].label), tone: "inf" }} />
                    {b.projects.length ? (
                      <StatusPill
                        status={{
                          label: t("{n} projeto(s) já usam", { n: num(b.projects.length) }),
                          tone: "mut",
                        }}
                      />
                    ) : null}
                  </div>
                  {lockedBy ? (
                    <div className="text-[12.5px] text-ax-warn">
                      {t("Cadastro antigo de um repositório só, já usado por {projeto}.", {
                        projeto: lockedBy,
                      })}
                    </div>
                  ) : null}
                </ChoiceCard>
              );
            })}
            <ChoiceCard
              name="backend"
              checked={choice.backend === ""}
              onSelect={() => setChoice((c) => ({ ...c, backend: "" }))}
            >
              <div className="font-semibold">{t("Registrar sem trocar o backend agora")}</div>
              <div className="text-[13px] leading-normal text-ax-text-2">
                {t(
                  "Não mexe no .lfsconfig: se a pasta já aponta para algum LFS (ex.: GitHub), continua igual. Você aplica um backend depois, na aba LFS do projeto.",
                )}
              </div>
            </ChoiceCard>
          </div>
        </fieldset>

        {adding ? (
          <AddBackendForm
            onDone={(r) => {
              setAdding(false);
              setChoice((c) => ({ ...c, backend: r.backend.id, repo: null }));
            }}
            onCancel={() => setAdding(false)}
          />
        ) : (
          <Button variant="outline" className="self-start" onClick={() => setAdding(true)}>
            {t("+ Novo backend")}
          </Button>
        )}
        {!adding ? (
          <div className="text-[13px] text-ax-text-2">
            {t(
              "O cadastro abre aqui mesmo; o que você preencheu no assistente continua, e o backend novo já volta escolhido.",
            )}
          </div>
        ) : null}

        {chosen ? (
          <div className="flex flex-col gap-3 border-t border-ax-line pt-4">
            {chosen.shared ? (
              <Field
                id="wiz-repo"
                label={t("Repositório deste projeto no backend")}
                value={repo}
                onChange={(v) => setChoice((c) => ({ ...c, repo: v }))}
                placeholder={t("MeuJogo")}
                error={err}
                hint={t("Sugerido a partir do nome do projeto. Só letras, dígitos, '.', '_' e '-'.")}
              />
            ) : null}
            <div className="text-sm">
              <span className="text-ax-text-2">{t("lfs.url deste projeto:")} </span>
              <span className="font-mono text-[12.5px] [overflow-wrap:anywhere]">{url}</span>
            </div>
            <label className="flex cursor-pointer items-start gap-2.5 text-sm">
              <input
                type="checkbox"
                className="mt-1"
                checked={choice.fromLocal}
                onChange={(e) => setChoice((c) => ({ ...c, fromLocal: e.target.checked }))}
              />
              <span>
                {t("Usar só os arquivos desta pasta (não baixar da origem)")}
                <span className="block text-[13px] text-ax-text-2">
                  {t(
                    "Marque se o LFS atual está inacessível (ex.: cota do GitHub estourada). O app envia o que está em .git\\lfs\\objects, confere e, se faltar algum objeto, mostra a lista e não troca o .lfsconfig sem você confirmar. Se tudo já estiver na pasta, a origem nem é consultada, marcado ou não.",
                  )}
                </span>
              </span>
            </label>
          </div>
        ) : null}
      </Panel>

      <Panel className="flex flex-col gap-2.5 px-6 py-5">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <SectionTitle>{t("O que será feito")}</SectionTitle>
          <span className="text-[13px] text-ax-faint">{t("Mesmo comando que um agente rodaria")}</span>
        </div>
        <CodeBlock>
          {chosen
            ? `${lfsCommand(projectId, chosen, repo, choice.fromLocal)}\n${t("# grava lfs.url = {url} no .lfsconfig depois de copiar e conferir os objetos", { url: url ?? "" })}`
            : choice.backend === ""
              ? t("# sem troca de backend: o .lfsconfig fica como está")
              : t("# escolha um backend ou 'Registrar sem trocar o backend agora'")}
        </CodeBlock>
      </Panel>
    </>
  );
}

/** Problema no nome do repositório (formato ou já usado por outro projeto). */
function repoProblem(b: BackendView, repo: string): string | null {
  if (!b.shared) return null;
  if (!REPO_RE.test(repo)) return t("Use letras, dígitos, '.', '_' e '-' (ex.: MeuJogo).");
  const owner = repoOwner(b, repo);
  return owner ? t("Esse repositório já é do projeto '{owner}'. Escolha outro nome.", { owner }) : null;
}

function lfsCommand(id: string, b: BackendView, repo: string, fromLocal: boolean) {
  return (
    `axp lfs use ${id || "<id>"} ${b.id}` +
    (b.shared ? ` --repo ${repo}` : "") +
    (fromLocal ? " --from-local" : "")
  );
}

const pendingSteps: Record<number, { title: string; text: string; spec: string; note?: string }> = {
  3: {
    title: "Regras de armazenamento",
    text: "O modelo Unreal 5 padrão gera o .gitattributes e o .gitignore. A gravação das regras fica para uma próxima spec.",
    spec: SPEC.later,
  },
  4: {
    title: "Backup",
    text: "Os trabalhos de backup (camadas 2 e 3) são criados depois do registro, na tela Backups.",
    spec: SPEC.backups,
    note: "Na tela Backups, depois do registro",
  },
};

function PendingStep({ step, index }: { step: WizardStep; index: number }) {
  const content = pendingSteps[index];
  return (
    <Panel className="flex flex-col gap-[18px] p-6">
      <StepIntro label={t(step.title)} title={t(content.title)} text={t(content.text)} />
      <div>
        <Pill tone="mut">
          {t("{nota} · pode avançar", {
            nota: content.note
              ? t(content.note)
              : /^\d+$/.test(content.spec)
                ? t("Disponível na spec {spec}", { spec: content.spec })
                : t("Numa próxima spec"),
          })}
        </Pill>
      </div>
    </Panel>
  );
}

function ReviewStep({
  input,
  inspection,
  backend,
  repo,
  fromLocal,
}: {
  input: NewProject;
  inspection: FolderInspection | null;
  backend: BackendView | null;
  repo: string;
  fromLocal: boolean;
}) {
  const { data: command } = useQuery({
    queryKey: ["create-command", input],
    queryFn: () =>
      inTauri ? core.projectCreateCommand(input) : Promise.resolve(exampleCommand(input)),
  });
  const rows: [string, string][] = [
    [t("Id"), input.id],
    [t("Nome"), input.name ?? inspection?.name ?? ""],
    [t("Pasta"), input.path],
    [t("Tipo"), inspection?.kind === "generic" ? t("Repositório Git (genérico)") : engineLabel(inspection?.uproject?.engine)],
    [
      t("Remoto Git"),
      input.remote ? `${input.remote} (${providerLabel(input.remote)})` : t("nenhum por enquanto"),
    ],
    [t("Branch"), input.branch ?? "main"],
    [
      t("Backend LFS"),
      backend
        ? `${backend.name} · ${urlFor(backend, repo)}${fromLocal ? ` (${t("só arquivos da pasta")})` : ""}`
        : t("sem troca agora (o .lfsconfig fica como está)"),
    ],
    [t("Backup"), t("configure depois, na tela Backups")],
  ];
  return (
    <>
      <Panel className="flex flex-col gap-[18px] p-6">
        <StepIntro
          label={t("Revisão")}
          title={t("Conferir e criar")}
          text={
            backend
              ? t(
                  "Nada é gravado até você clicar em Criar projeto. Depois do registro, o app escreve o .lfsconfig na pasta do projeto (e migra objetos, se já houver em outro backend).",
                )
              : t(
                  "Nada é gravado até você clicar em Criar projeto. O registro não altera nenhum arquivo da pasta do projeto.",
                )
          }
        />
        <dl className="m-0 grid grid-cols-[160px_1fr] gap-x-4 gap-y-2 text-sm">
          {rows.map(([k, v]) => (
            <div key={k} className="contents">
              <dt className="text-ax-text-2">{k}</dt>
              <dd className="m-0 font-mono text-[13px] [overflow-wrap:anywhere]">{v}</dd>
            </div>
          ))}
        </dl>
      </Panel>
      <Panel className="flex flex-col gap-2.5 px-6 py-5">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <SectionTitle>{t("O que será feito")}</SectionTitle>
          <span className="text-[13px] text-ax-faint">{t("Mesmo comando que um agente rodaria")}</span>
        </div>
        <CodeBlock>
          {(command ?? "…") + (backend ? `\n${lfsCommand(input.id, backend, repo, fromLocal)}` : "")}
        </CodeBlock>
      </Panel>
    </>
  );
}
