/**
 * Ferramentas externas (git, git-lfs, rclone, restic): versão ou como instalar (spec 008).
 */
import { useQueryClient } from "@tanstack/react-query";
import { RefreshCw } from "lucide-react";
import { queryKeys, useTools } from "@/data/queries";
import { Button } from "@/components/ui/button";
import { Code, Panel, SectionTitle, StatusPill } from "@/components/common";
import { t } from "@/i18n";

export function ToolsPanel({ compact = false }: { compact?: boolean }) {
  const { data, isFetching } = useTools();
  const qc = useQueryClient();
  if (!data) return null;
  if (compact && data.missing === 0) return null;
  return (
    <Panel className="flex flex-col gap-4 p-5">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <SectionTitle>{t("Ferramentas")}</SectionTitle>
          <div className="mt-1 text-sm text-ax-text-2">
            {data.missing === 0
              ? t("Tudo instalado.")
              : data.missing > 1
                ? t("Faltam {n}. Instale no PowerShell e clique em Verificar de novo.", { n: data.missing })
                : t("Falta 1. Instale no PowerShell e clique em Verificar de novo.")}
          </div>
        </div>
        <Button
          variant="outline"
          size="sm"
          disabled={isFetching}
          onClick={() => void qc.invalidateQueries({ queryKey: queryKeys.tools })}
        >
          <RefreshCw className="size-4" />
          {isFetching ? t("Verificando…") : t("Verificar de novo")}
        </Button>
      </div>
      <ul className="m-0 flex list-none flex-col gap-3 p-0">
        {data.tools
          .filter((tool) => !compact || !tool.version)
          .map((tool) => (
            <li
              key={tool.id}
              className="flex flex-col gap-1 rounded-lg border border-ax-line bg-ax-field px-4 py-3"
            >
              <div className="flex flex-wrap items-center gap-2">
                <span className="font-semibold">{tool.label}</span>
                <span className="text-[13px] text-ax-faint">· {tool.purpose}</span>
                <StatusPill
                  className="ml-auto"
                  status={tool.version ? { label: t("Instalado"), tone: "ok" } : { label: t("Não encontrado"), tone: "bad" }}
                />
              </div>
              {tool.version ? (
                <div className="font-mono text-[12.5px] text-ax-text-code">{tool.version}</div>
              ) : (
                <div className="flex flex-col gap-1 text-[13px] text-ax-text-2">
                  <div>
                    {t("Sem ele não funcionam: {list}.", { list: tool.needed_for })}{" "}
                    {t("Instale com")} <Code>{tool.install}</Code>{" "}
                    {t("ou baixe em")}{" "}
                    <a href={tool.url} target="_blank" rel="noreferrer">
                      {tool.url.replace(/^https:\/\//, "")}
                    </a>
                    .
                  </div>
                </div>
              )}
            </li>
          ))}
      </ul>
    </Panel>
  );
}
