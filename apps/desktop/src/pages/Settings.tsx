import { useState } from "react";
import { FileSearch, FolderOpen } from "lucide-react";
import { toast } from "sonner";
import { CoreError, core, inTauri, pickFile, pickFolder } from "@/data/api";
import { useSetSettings, useSettings } from "@/data/queries";
import { ToolsPanel } from "@/components/tools/ToolsPanel";
import { AppearancePanel } from "@/components/settings/AppearancePanel";
import { PortablePanel } from "@/components/settings/PortablePanel";
import { confirmDialog } from "@/components/common/dialogs";
import {
  HOME_SOURCE,
  SCHEDULER_MODES,
  SECRET_MODES,
  settingsCommand,
} from "@/data/settings";
import type { SettingsUpdate } from "@/data/schemas";
import { Button } from "@/components/ui/button";
import {
  ChoiceCard,
  CodeBlock,
  ExampleTag,
  Label,
  LoadingBlock,
  PageHeader,
  Panel,
  Pill,
  SectionTitle,
  WarnBox,
  notYet,
} from "@/components/common";
import { t } from "@/i18n";

function errText(e: unknown) {
  return e instanceof CoreError ? e.message : String(e);
}

function Mono({ children }: { children: React.ReactNode }) {
  return <span className="font-mono text-[13px] [overflow-wrap:anywhere]">{children}</span>;
}

/** Tela Configurações (spec 007): pasta de dados, senhas, agendador e `axp.exe`. */
export function SettingsPage() {
  const { data: s } = useSettings();
  const save = useSetSettings();
  const [moving, setMoving] = useState(false);
  if (!s)
    return (
      <>
        <PageHeader label={t("Aplicativo")} title={t("Configurações")} />
        <LoadingBlock label={t("Carregando os ajustes…")} />
      </>
    );

  function apply(u: SettingsUpdate, done: string) {
    if (!inTauri) return notYet(t("Salvar ajuste"), "007");
    save.mutate(u, {
      onSuccess: () => toast.success(done, { description: settingsCommand(u) }),
      onError: (e) => toast.error(t("Não salvou"), { description: errText(e) }),
    });
  }

  async function chooseHome() {
    if (!inTauri) return notYet(t("Trocar a pasta de dados"), "007");
    const dir = await pickFolder(t("Nova pasta de dados do AxChemy"));
    if (!dir) return;
    const ok = await confirmDialog({
      title: t("Trocar a pasta de dados?"),
      description: (
        <>
          {t("O app reinicia usando a pasta:")} <Mono>{dir}</Mono>
          <br />
          {t(
            "Nada é copiado nem apagado: projetos, backends e backups cadastrados na pasta atual continuam lá, e você pode voltar a ela depois.",
          )}
        </>
      ),
      confirmLabel: t("Trocar e reiniciar"),
    });
    if (!ok) return;
    setMoving(true);
    try {
      // O app grava a escolha e reinicia com a nova pasta.
      await core.homeSet(dir);
    } catch (e) {
      toast.error(t("Pasta recusada"), { description: errText(e) });
      setMoving(false);
    }
  }

  async function copyTodayLog() {
    if (!inTauri)
      return toast.info(t("Só no app"), { description: t("No navegador a tela é só exemplo.") });
    try {
      const tail = await core.appLogTail(400);
      if (!tail.text.trim()) return toast.info(t("O registro de hoje ainda está vazio"));
      await navigator.clipboard.writeText(`${tail.file}\n${tail.text}`);
      toast.success(t("Registro de hoje copiado"), { description: t("As últimas 400 linhas.") });
    } catch (e) {
      toast.error(t("Não foi possível copiar"), { description: errText(e) });
    }
  }

  async function chooseAxp() {
    if (!inTauri) return notYet(t("Escolher o axp.exe"), "007");
    const file = await pickFile(t("axp.exe que as tarefas agendadas vão chamar"));
    if (file) apply({ axp_path: file }, t("Caminho do axp.exe salvo"));
  }

  return (
    <>
      <PageHeader
        label={t("Aplicativo")}
        title={t("Configurações")}
        actions={<ExampleTag show={!inTauri} spec="007" />}
      />

      <AppearancePanel settings={s} />
      <PortablePanel />

      <ToolsPanel />

      <Panel className="flex flex-col gap-4 p-5">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <SectionTitle>{t("Pasta de dados")}</SectionTitle>
          {s.dev ? <Pill tone="mut">{t("build de desenvolvimento")}</Pill> : null}
        </div>
        <div className="text-sm leading-normal text-ax-text-2">
          {t(
            "Configuração, banco local e histórico. Trocar de pasta não move nem apaga nada: o app passa a usar a nova pasta e reinicia.",
          )}
        </div>
        <div className="grid grid-cols-1 gap-3 md:grid-cols-[1fr_auto] md:items-end">
          <div className="min-w-0">
            <Label>{t("Em uso")}</Label>
            <div className="mt-1.5">
              <Mono>{s.home.root}</Mono>
            </div>
            <div className="mt-1 text-xs text-ax-faint">{t(HOME_SOURCE[s.home.source])}</div>
          </div>
          <Button
            variant="outline"
            disabled={moving || s.home.source === "env"}
            title={
              s.home.source === "env"
                ? t("A pasta veio de --home / AXP_HOME; tire a variável para escolher outra")
                : undefined
            }
            onClick={chooseHome}
          >
            <FolderOpen className="size-4" />
            {moving ? t("Reiniciando…") : t("Trocar pasta…")}
          </Button>
        </div>
        <CodeBlock>axp home set "&lt;{t("pasta")}&gt;"</CodeBlock>
      </Panel>

      <Panel className="flex flex-col gap-4 p-5">
        <SectionTitle>{t("Senhas (repositórios Restic)")}</SectionTitle>
        <div className="grid grid-cols-1 gap-3 md:grid-cols-2">
          {SECRET_MODES.map((m) => (
            <ChoiceCard
              key={m.id}
              name="secrets"
              checked={s.secrets.effective === m.id}
              disabled={save.isPending}
              onSelect={() =>
                apply(
                  { secrets: m.id === s.secrets.automatic ? "auto" : m.id },
                  t("Cofre das senhas salvo"),
                )
              }
            >
              <span className="text-sm font-semibold">
                {t(m.label)}
                {m.id === s.secrets.automatic ? (
                  <span className="font-normal text-ax-faint"> · {t("automático")}</span>
                ) : null}
              </span>
              <span className="text-xs text-ax-text-2">{t(m.hint)}</span>
            </ChoiceCard>
          ))}
        </div>
        <div className="text-xs text-ax-faint">
          {t("Em uso:")} <Mono>{s.secrets.label}</Mono>.{" "}
          {t("Trocar o cofre não copia as senhas já gravadas; informe-as de novo em Backups.")}
        </div>
      </Panel>

      <Panel className="flex flex-col gap-4 p-5">
        <SectionTitle>{t("Agendador")}</SectionTitle>
        <div className="grid grid-cols-1 gap-3 md:grid-cols-2">
          {SCHEDULER_MODES.map((m) => (
            <ChoiceCard
              key={m.id}
              name="scheduler"
              checked={s.scheduler.effective === m.id}
              disabled={save.isPending}
              onSelect={() =>
                apply(
                  { scheduler: m.id === s.scheduler.automatic ? "auto" : m.id },
                  t("Agendador salvo"),
                )
              }
            >
              <span className="text-sm font-semibold">
                {t(m.label)}
                {m.id === s.scheduler.automatic ? (
                  <span className="font-normal text-ax-faint"> · {t("automático")}</span>
                ) : null}
              </span>
              <span className="text-xs text-ax-text-2">{t(m.hint)}</span>
            </ChoiceCard>
          ))}
        </div>
        <div className="text-xs text-ax-faint">
          {t(
            "Trocar o agendador não move as tarefas já criadas: salve cada agendamento de novo em Agendamentos.",
          )}
        </div>
      </Panel>

      <Panel className="flex flex-col gap-4 p-5">
        <SectionTitle>{t("axp.exe das tarefas agendadas")}</SectionTitle>
        {!s.axp.found ? (
          <WarnBox className="px-4 py-3 text-sm">
            {t("Não achei:")} <Mono>{s.axp.effective}</Mono>.{" "}
            {t(
              "Sem ele as tarefas agendadas não rodam. Escolha o axp.exe: ele fica na mesma pasta do aplicativo AxChemy.",
            )}
          </WarnBox>
        ) : null}
        <div className="grid grid-cols-1 gap-3 md:grid-cols-[1fr_auto] md:items-end">
          <div className="min-w-0">
            <Label>{s.axp.configured ? t("Escolhido") : t("Detectado automaticamente")}</Label>
            <div className="mt-1.5">
              <Mono>{s.axp.effective}</Mono>
            </div>
            {s.axp.configured ? (
              <div className="mt-1 text-xs text-ax-faint">
                {t("Detecção automática acharia:")} <Mono>{s.axp.detected}</Mono>
              </div>
            ) : null}
          </div>
          <div className="flex flex-wrap gap-2">
            <Button variant="outline" disabled={save.isPending} onClick={chooseAxp}>
              <FileSearch className="size-4" />
              {t("Escolher arquivo…")}
            </Button>
            {s.axp.configured ? (
              <Button
                variant="outline"
                disabled={save.isPending}
                onClick={() => apply({ axp_path: "auto" }, t("Voltou à detecção automática"))}
              >
                {t("Detectar")}
              </Button>
            ) : null}
          </div>
        </div>
        <CodeBlock>axp schedule config --axp "&lt;{t("caminho do axp.exe")}&gt;"</CodeBlock>
      </Panel>

      <Panel className="flex flex-col gap-4 p-5">
        <SectionTitle>{t("Logs e depuração")}</SectionTitle>
        <div className="text-[13px] leading-normal text-ax-text-2">
          {t(
            "Toda operação demorada (migrar LFS, verificar, sincronizar, restaurar, backup) aparece no painel Atividade, no canto da tela, com a fase, o progresso e o log ao vivo, e grava um arquivo de log com cada comando git, restic e rclone que rodou.",
          )}{" "}
          {t("Além disso, o app guarda um registro por dia de tudo o que foi feito.")}{" "}
          {t("Senhas e tokens nunca vão para os logs.")}
        </div>
        <div className="flex flex-col gap-1">
          <Label>{t("Pasta dos logs")}</Label>
          <Mono>{s.logs_dir}</Mono>
        </div>
        <label className="flex cursor-pointer items-start gap-2.5 text-sm">
          <input
            type="checkbox"
            className="mt-1"
            checked={s.debug}
            disabled={save.isPending}
            onChange={(e) =>
              apply(
                { debug: e.target.checked },
                e.target.checked ? t("Modo de depuração ligado") : t("Modo de depuração desligado"),
              )
            }
          />
          <span>
            {t("Modo de depuração")}
            <span className="block text-[13px] text-ax-text-2">
              {t(
                "O log passa a trazer a saída inteira de cada comando e o rastreio do Git (GIT_TRACE). Ligue para investigar um problema; os arquivos ficam bem maiores.",
              )}
            </span>
          </span>
        </label>
        <div className="flex flex-wrap gap-2">
          <Button
            variant="outline"
            onClick={() =>
              inTauri
                ? void core
                    .logsOpen()
                    .catch((e) => toast.error(t("Não foi possível abrir"), { description: errText(e) }))
                : toast.info(t("Só no app"), { description: t("No navegador a tela é só exemplo.") })
            }
          >
            <FolderOpen className="size-4" /> {t("Abrir a pasta dos logs")}
          </Button>
          <Button variant="outline" onClick={() => void copyTodayLog()}>
            {t("Copiar o registro de hoje")}
          </Button>
        </div>
        <div className="text-[13px] text-ax-text-2">
          {t(
            "O registro do dia ({file}) anota cada ação feita no app, o tempo, os erros e as falhas da tela. Para pedir ajuda, copie e cole na conversa.",
            { file: t("app_AAAA-MM-DD.log") },
          )}
        </div>
        <CodeBlock>{`axp settings set --debug ${s.debug ? "off" : "on"}
axp <${t("comando")}> --verbose --log-file "<${t("arquivo.log")}>"`}</CodeBlock>
      </Panel>
    </>
  );
}
