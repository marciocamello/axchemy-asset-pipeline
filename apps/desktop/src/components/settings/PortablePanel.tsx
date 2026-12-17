/**
 * Configurações → Exportar e importar (spec 010, D-045): leva projetos, backends, remotes,
 * repositórios, trabalhos, agendamentos e o histórico para um arquivo `.axpbackup`, e traz de
 * volta com prévia. Nada é apagado; antes de importar, o estado atual vai para
 * `<pasta de dados>\config-backups`.
 */
import { useState } from "react";
import { Download, Upload } from "lucide-react";
import { toast } from "sonner";
import { useQueryClient } from "@tanstack/react-query";
import { core, CoreError, inTauri, pickFile, pickSaveFile } from "@/data/api";
import type { ImportPreview } from "@/data/schemas";
import { Button } from "@/components/ui/button";
import { CodeBlock, Field, Panel, Pill, SectionTitle, Spinner, WarnBox } from "@/components/common";
import { confirmDialog, failDialog, resultDialog } from "@/components/common/dialogs";
import { t, num, locale } from "@/i18n";

const FILTER = [{ name: "AxChemy", extensions: ["axpbackup"] }];

function errText(e: unknown) {
  return e instanceof CoreError ? e.message : e instanceof Error ? e.message : String(e);
}

function today() {
  const d = new Date();
  const p = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}`;
}

const SECTION_LABEL: Record<string, string> = {
  projects: "Projetos",
  backends: "Backends LFS",
  remotes: "Remotes",
  repos: "Repositórios",
  jobs: "Trabalhos",
  schedules: "Agendamentos",
};

const STATE: Record<string, { label: string; tone: "ok" | "mut" | "warn" | "bad" }> = {
  new: { label: "Novo", tone: "ok" },
  same: { label: "Igual", tone: "mut" },
  different: { label: "Diferente", tone: "warn" },
  blocked: { label: "Não entra", tone: "bad" },
};

const ACTION: Record<string, string> = {
  add: "entra",
  keep: "fica o daqui",
  replace: "substitui o daqui",
  skip: "não entra",
};

/** Prévia de exemplo para o navegador (o app de verdade lê o arquivo). */
const examplePreview: ImportPreview = {
  file: "X:\\Backups\\axchemy_2026-01-01.axpbackup",
  manifest: {
    format: 1,
    app_version: "0.1.0",
    created_at: "2026-01-01T12:00:00Z",
    machine: "OUTRO-PC",
    config_version: 8,
    counts: { projects: 2, backends: 1, remotes: 1, repos: 1, jobs: 1, schedules: 1 },
    has_history: true,
    has_secrets: true,
  },
  sections: [
    {
      section: "projects",
      items: [
        { id: "meujogo", state: "same", action: "keep" },
        {
          id: "outrojogo",
          state: "new",
          action: "add",
          note: "pasta X:\\Projetos\\OutroJogo não existe neste PC",
        },
      ],
    },
    { section: "backends", items: [{ id: "casa", state: "different", action: "keep" }] },
    { section: "repos", items: [{ id: "restic-lfs", state: "new", action: "add" }] },
    {
      section: "schedules",
      items: [
        {
          id: "noturno",
          state: "new",
          action: "add",
          note: "chega desligado; ligue em Agendamentos para criar a tarefa",
        },
      ],
    },
  ],
  history: { activity: 120, transfers: 8, schedule_runs: 30 },
  warnings: ["o arquivo tem senhas e remotes criptografados; informe a senha para importá-los"],
  cli: 'axp config import "X:\\Backups\\axchemy_2026-01-01.axpbackup"',
};

export function PortablePanel() {
  const qc = useQueryClient();
  // Exportar
  const [withHistory, setWithHistory] = useState(true);
  const [withSecrets, setWithSecrets] = useState(false);
  const [exportPw, setExportPw] = useState("");
  const [exportPw2, setExportPw2] = useState("");
  const [exporting, setExporting] = useState(false);
  // Importar
  const [file, setFile] = useState<string | null>(null);
  const [importPw, setImportPw] = useState("");
  const [overwrite, setOverwrite] = useState(false);
  const [importHistory, setImportHistory] = useState(true);
  const [preview, setPreview] = useState<ImportPreview | null>(null);
  const [busy, setBusy] = useState(false);

  const pwError =
    withSecrets && exportPw.length > 0 && exportPw.length < 8
      ? t("Pelo menos 8 caracteres.")
      : withSecrets && exportPw2 && exportPw2 !== exportPw
        ? t("As senhas não conferem.")
        : null;
  const canExport = !withSecrets || (exportPw.length >= 8 && exportPw === exportPw2);

  async function doExport() {
    if (!inTauri)
      return toast.info(t("Só no app"), { description: t("No navegador a tela é só exemplo.") });
    const dest = await pickSaveFile(
      t("Salvar a configuração exportada"),
      `axchemy_${today()}.axpbackup`,
      FILTER,
    );
    if (!dest) return;
    setExporting(true);
    try {
      const e = await core.configExport(dest, withHistory, withSecrets ? exportPw : undefined);
      const c = e.manifest.counts;
      void resultDialog({
        tone: e.warnings.length ? "warning" : "success",
        title: t("Configuração exportada"),
        description: t(
          "{projects} projetos, {backends} backends, {repos} repositórios, {jobs} trabalhos e {schedules} agendamentos em {file}.",
          {
            projects: num(c.projects),
            backends: num(c.backends),
            repos: num(c.repos),
            jobs: num(c.jobs),
            schedules: num(c.schedules),
            file: e.file,
          },
        ),
        details: [
          e.manifest.has_history ? t("✓ Histórico incluído") : t("· Sem histórico"),
          e.manifest.has_secrets
            ? t("✓ Senhas e remotes incluídos, cifrados com a sua senha")
            : t("· Sem senhas: no outro PC, informe as senhas dos repositórios de novo"),
          ...e.warnings.map((w) => `! ${w}`),
        ],
      });
      setExportPw("");
      setExportPw2("");
    } catch (err) {
      void failDialog(t("A exportação falhou"), err, "config-export");
    } finally {
      setExporting(false);
    }
  }

  async function inspect(path: string, ow = overwrite, pw = importPw) {
    setBusy(true);
    try {
      setPreview(await core.configInspect(path, ow, pw || undefined));
    } catch (err) {
      setPreview(null);
      toast.error(t("Não foi possível ler o arquivo"), { description: errText(err) });
    } finally {
      setBusy(false);
    }
  }

  async function chooseFile() {
    if (!inTauri) {
      setFile(examplePreview.file);
      setPreview(examplePreview);
      return;
    }
    const f = await pickFile(t("Arquivo de configuração exportada"), FILTER);
    if (!f) return;
    setFile(f);
    await inspect(f);
  }

  const counts = preview
    ? preview.sections.reduce(
        (a, s) => {
          for (const it of s.items) {
            if (it.action === "add") a.add++;
            else if (it.action === "replace") a.replace++;
          }
          return a;
        },
        { add: 0, replace: 0 },
      )
    : { add: 0, replace: 0 };

  async function doImport() {
    if (!preview || !file) return;
    if (!inTauri)
      return toast.info(t("Só no app"), { description: t("No navegador a tela é só exemplo.") });
    const ok = await confirmDialog({
      title: t("Importar agora?"),
      description: t(
        "Entram {add} itens novos e {replace} substituem os daqui. Nada é apagado; antes, o estado atual é salvo em config-backups na pasta de dados.",
        { add: num(counts.add), replace: num(counts.replace) },
      ),
      confirmLabel: t("Importar"),
    });
    if (!ok) return;
    setBusy(true);
    try {
      const r = await core.configImport(file, overwrite, importHistory, importPw || undefined);
      await qc.invalidateQueries();
      void resultDialog({
        tone: r.warnings.length ? "warning" : "success",
        title: t("Configuração importada"),
        description: t(
          "{added} novos e {replaced} substituídos. O estado anterior ficou salvo em {file}.",
          { added: num(r.added), replaced: num(r.replaced), file: r.safety_backup },
        ),
        details: [
          ...(r.history
            ? [
                t("✓ Histórico: +{n} atividades", { n: num(r.history.activity) }),
              ]
            : []),
          ...(r.passwords ? [t("✓ {n} senhas de repositório", { n: num(r.passwords) })] : []),
          ...(r.rclone_remotes
            ? [t("✓ {n} remotes no rclone.conf", { n: num(r.rclone_remotes) })]
            : []),
          ...r.warnings.map((w) => `! ${w}`),
        ],
      });
      setPreview(r.preview);
    } catch (err) {
      void failDialog(t("A importação falhou"), err, "config-import");
    } finally {
      setBusy(false);
    }
  }

  return (
    <Panel className="flex flex-col gap-5 p-5">
      <div className="flex flex-col gap-1">
        <SectionTitle>{t("Exportar e importar a configuração")}</SectionTitle>
        <div className="text-[13px] leading-normal text-ax-text-2">
          {t(
            "Um arquivo .axpbackup com projetos, backends LFS, remotes, repositórios, trabalhos, agendamentos e o histórico. Serve de cópia de segurança do app e para levar tudo a outro PC. Os arquivos dos projetos e os backups em si não vão no arquivo.",
          )}
        </div>
      </div>

      {/* Exportar */}
      <div className="flex flex-col gap-3 rounded-xl border border-ax-line p-4">
        <div className="text-sm font-semibold">{t("Exportar")}</div>
        <label className="flex items-center gap-2.5 text-sm">
          <input
            type="checkbox"
            checked={withHistory}
            onChange={(e) => setWithHistory(e.target.checked)}
          />
          {t("Incluir o histórico (atividades, envios e execuções dos agendamentos)")}
        </label>
        <label className="flex items-start gap-2.5 text-sm">
          <input
            type="checkbox"
            className="mt-1"
            checked={withSecrets}
            onChange={(e) => setWithSecrets(e.target.checked)}
          />
          <span>
            {t("Incluir as senhas dos repositórios e os remotes do rclone.conf")}
            <span className="block text-[13px] text-ax-text-2">
              {t(
                "Ficam cifrados com uma senha que você escolhe agora; sem ela, ninguém lê. Guarde o arquivo e a senha em lugares diferentes.",
              )}
            </span>
          </span>
        </label>
        {withSecrets ? (
          <>
            <WarnBox className="px-4 py-3 text-[13px] text-ax-warn-text">
              {t(
                "O arquivo vai conter as senhas dos backups e os tokens dos remotes. Quem tiver o arquivo e a senha acessa os seus backups.",
              )}
            </WarnBox>
            <div className="grid grid-cols-1 gap-3 md:grid-cols-2">
              <Field
                id="export-pw"
                label={t("Senha do arquivo")}
                type="password"
                mono={false}
                value={exportPw}
                onChange={setExportPw}
                error={pwError}
              />
              <Field
                id="export-pw2"
                label={t("Repita a senha")}
                type="password"
                mono={false}
                value={exportPw2}
                onChange={setExportPw2}
              />
            </div>
          </>
        ) : null}
        <div>
          <Button disabled={exporting || !canExport} onClick={() => void doExport()}>
            {exporting ? <Spinner /> : <Download className="size-4" aria-hidden />}
            {exporting ? t("Exportando…") : t("Exportar para arquivo…")}
          </Button>
        </div>
        <CodeBlock>{`axp config export "<arquivo.axpbackup>"${withHistory ? "" : " --no-history"}${withSecrets ? " --with-secrets --password-file <arquivo>" : ""}`}</CodeBlock>
      </div>

      {/* Importar */}
      <div className="flex flex-col gap-3 rounded-xl border border-ax-line p-4">
        <div className="text-sm font-semibold">{t("Importar")}</div>
        <div className="text-[13px] text-ax-text-2">
          {t(
            "Escolha o arquivo e veja antes o que entra. Por padrão só entra o que não existe aqui; ajustes desta máquina (cofre das senhas, agendador, axp.exe, tema e idioma) nunca são trocados.",
          )}
        </div>
        <div className="flex flex-wrap items-center gap-2">
          <Button variant="outline" disabled={busy} onClick={() => void chooseFile()}>
            {busy ? <Spinner /> : <Upload className="size-4" aria-hidden />}
            {t("Escolher arquivo…")}
          </Button>
          {file ? <span className="font-mono text-[12.5px] [overflow-wrap:anywhere]">{file}</span> : null}
        </div>

        {preview ? (
          <>
            <div className="text-[13px] text-ax-text-2">
              {t("Exportado em {when}{machine} · app {version}", {
                when: new Date(preview.manifest.created_at).toLocaleString(locale(), {
                  dateStyle: "short",
                  timeStyle: "short",
                }),
                machine: preview.manifest.machine ? ` · ${preview.manifest.machine}` : "",
                version: preview.manifest.app_version,
              })}
            </div>
            {preview.manifest.has_secrets ? (
              <div className="flex flex-wrap items-end gap-2">
                <Field
                  id="import-pw"
                  label={t("Senha do arquivo (para importar senhas e remotes)")}
                  type="password"
                  mono={false}
                  optional
                  value={importPw}
                  onChange={setImportPw}
                  onEnter={() => file && void inspect(file)}
                  className="min-w-[260px] flex-1"
                />
                <Button
                  variant="outline"
                  disabled={busy || !importPw || !inTauri}
                  onClick={() => file && void inspect(file)}
                >
                  {t("Abrir senhas")}
                </Button>
              </div>
            ) : null}
            {preview.secrets ? (
              <div className="text-[13px] text-pill-ok">
                {t("Senhas de {repos} repositórios e {remotes} remotes do rclone prontas para importar.", {
                  repos: num(preview.secrets.restic.length),
                  remotes: num(preview.secrets.rclone.length),
                })}
              </div>
            ) : null}
            <div className="flex flex-col gap-3">
              {preview.sections
                .filter((s) => s.items.length)
                .map((s) => (
                  <div key={s.section} className="flex flex-col gap-1.5">
                    <div className="ax-label">{t(SECTION_LABEL[s.section])}</div>
                    <ul className="m-0 flex list-none flex-col gap-1 p-0">
                      {s.items.map((it) => (
                        <li
                          key={it.id}
                          className="flex flex-wrap items-center gap-2 rounded-lg bg-ax-row px-3 py-2 text-sm"
                        >
                          <span className="font-mono text-[13px]">{it.id}</span>
                          <Pill tone={STATE[it.state].tone}>{t(STATE[it.state].label)}</Pill>
                          <span className="text-ax-text-2">→ {t(ACTION[it.action])}</span>
                          {it.note ? (
                            <span className="basis-full text-[12.5px] text-ax-text-2">{it.note}</span>
                          ) : null}
                        </li>
                      ))}
                    </ul>
                  </div>
                ))}
            </div>
            {preview.history ? (
              <label className="flex items-center gap-2.5 text-sm">
                <input
                  type="checkbox"
                  checked={importHistory}
                  onChange={(e) => setImportHistory(e.target.checked)}
                />
                {t("Acrescentar o histórico do arquivo ({n} atividades; só entra o que falta)", {
                  n: num(preview.history.activity),
                })}
              </label>
            ) : null}
            <label className="flex items-start gap-2.5 text-sm">
              <input
                type="checkbox"
                className="mt-1"
                checked={overwrite}
                onChange={(e) => {
                  setOverwrite(e.target.checked);
                  if (file && inTauri) void inspect(file, e.target.checked);
                }}
              />
              <span>
                {t("Substituir os diferentes")}
                <span className="block text-[13px] text-ax-text-2">
                  {t(
                    "Itens com o mesmo id e conteúdo diferente passam a ser os do arquivo. Agendamentos que já existem nunca são trocados.",
                  )}
                </span>
              </span>
            </label>
            {preview.warnings.map((w) => (
              <div key={w} className="text-[13px] text-ax-warn">
                ! {w}
              </div>
            ))}
            <div className="flex flex-wrap items-center gap-3">
              <Button
                disabled={busy || counts.add + counts.replace === 0}
                onClick={() => void doImport()}
              >
                {busy ? <Spinner /> : null}
                {counts.add + counts.replace === 0
                  ? t("Nada a importar")
                  : t("Importar {n} itens", { n: num(counts.add + counts.replace) })}
              </Button>
            </div>
            <CodeBlock>{`${preview.cli} --apply`}</CodeBlock>
          </>
        ) : null}
      </div>
    </Panel>
  );
}
