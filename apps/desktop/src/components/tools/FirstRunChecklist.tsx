/**
 * Checklist de primeiro uso na Visão geral (spec 008). Some quando tudo está feito ou quando o
 * usuário esconde (lembrado neste computador).
 */
import { useState } from "react";
import { Link } from "react-router";
import { Check } from "lucide-react";
import {
  useBackendList,
  useJobList,
  useProjects,
  useRemoteList,
  useRepoList,
  useSchedules,
  useTools,
} from "@/data/queries";
import { cn } from "@/lib/utils";
import { Button } from "@/components/ui/button";
import { Panel, SectionTitle } from "@/components/common";
import { t } from "@/i18n";

const HIDE_KEY = "axp-first-run-hidden";

export function FirstRunChecklist() {
  const { data: tools } = useTools();
  const { data: projects } = useProjects();
  const { data: backends } = useBackendList();
  const { data: remotes } = useRemoteList();
  const { data: repos } = useRepoList();
  const { data: jobs } = useJobList();
  const { data: schedules } = useSchedules();
  const [hidden, setHidden] = useState(() => localStorage.getItem(HIDE_KEY) === "1");

  const steps = [
    {
      done: !!tools && tools.missing === 0,
      title: t("Instalar as ferramentas"),
      text: t("git, git-lfs, rclone e restic. Configurações mostra o que falta e o comando."),
      to: "/configuracoes",
      action: t("Ver ferramentas"),
    },
    {
      done: (backends?.length ?? 0) > 0,
      title: t("Cadastrar onde ficam os arquivos grandes"),
      text: t("Um backend LFS. O mais simples é um store local numa pasta de outro disco."),
      to: "/backends",
      action: t("Backends LFS"),
    },
    {
      done: (projects?.length ?? 0) > 0,
      title: t("Registrar um projeto"),
      text: t("Escolha a pasta; o app lê o remoto Git e, no Unreal, o .uproject."),
      to: "/novo",
      action: t("Novo projeto"),
    },
    {
      done: (remotes?.length ?? 0) > 0,
      title: t("Cadastrar um destino de backup"),
      text: t("Um remote: Google Drive, NAS por SFTP, S3 ou uma pasta."),
      to: "/remotes",
      action: t("Remotes"),
    },
    {
      done: (repos?.length ?? 0) > 0 && (jobs?.length ?? 0) > 0,
      title: t("Criar o backup"),
      text: t("Um repositório Restic no remote (guarde a senha fora do PC) e um trabalho para o projeto."),
      to: "/backups",
      action: t("Backups"),
    },
    {
      done: (schedules?.length ?? 0) > 0,
      title: t("Agendar"),
      text: t("O backup roda sozinho no horário escolhido."),
      to: "/agendamentos",
      action: t("Agendamentos"),
    },
  ];
  const doneCount = steps.filter((s) => s.done).length;
  if (hidden || doneCount === steps.length) return null;
  const next = steps.findIndex((s) => !s.done);

  return (
    <Panel className="flex flex-col gap-4 p-5">
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <SectionTitle>Primeiros passos</SectionTitle>
          <div className="mt-1 text-sm text-ax-text-2">
            {t("{done} de {total} feitos. Siga na ordem; cada passo abre a tela certa.", {
              done: doneCount,
              total: steps.length,
            })}
          </div>
        </div>
        <Button
          variant="outline"
          size="sm"
          onClick={() => {
            localStorage.setItem(HIDE_KEY, "1");
            setHidden(true);
          }}
        >
          {t("Esconder")}
        </Button>
      </div>
      <ol className="m-0 flex list-none flex-col gap-2 p-0">
        {steps.map((s, i) => (
          <li
            key={s.to}
            className={cn(
              "flex flex-wrap items-center gap-3 rounded-lg border px-4 py-3",
              i === next ? "border-ax-accent/60 bg-ax-active" : "border-ax-line bg-ax-field",
            )}
          >
            <span
              className={cn(
                "flex size-6 flex-none items-center justify-center rounded-full text-xs font-bold",
                s.done
                  ? "bg-ax-accent text-ax-accent-ink"
                  : "border border-ax-control-line text-ax-faint",
              )}
            >
              {s.done ? <Check className="size-3.5" strokeWidth={3} aria-label={t("Feito")} /> : i + 1}
            </span>
            <div className="min-w-0 flex-[1_1_300px]">
              <div className={cn("font-semibold", s.done && "text-ax-text-2 line-through")}>
                {s.title}
              </div>
              <div className="text-[13px] text-ax-faint">{s.text}</div>
            </div>
            {!s.done ? (
              <Button variant={i === next ? "default" : "outline"} size="sm" asChild>
                <Link to={s.to}>{s.action}</Link>
              </Button>
            ) : null}
          </li>
        ))}
      </ol>
    </Panel>
  );
}
