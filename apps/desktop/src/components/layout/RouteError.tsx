/**
 * Tela de erro das rotas (B-008): no lugar do erro cru do React Router, uma mensagem em
 * português, o detalhe para copiar e o caminho de volta. Cobre rota que não existe e erro
 * inesperado ao desenhar uma tela.
 */
import { isRouteErrorResponse, Link, useRouteError } from "react-router";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import { appLog } from "@/data/api";
import { useEffect } from "react";
import { t } from "@/i18n";

export function RouteError() {
  const err = useRouteError();
  const notFound = isRouteErrorResponse(err) && err.status === 404;
  const detail = isRouteErrorResponse(err)
    ? `${err.status} ${err.statusText}`
    : err instanceof Error
      ? `${err.message}\n${err.stack ?? ""}`
      : String(err);
  useEffect(() => {
    appLog(notFound ? "warn" : "error", `tela de erro em ${location.hash}: ${detail.split("\n")[0]}`);
  }, [notFound, detail]);
  return (
    <div className="flex min-h-screen items-center justify-center bg-ax-bg p-8 text-ax-text">
      <div className="flex w-[min(640px,100%)] flex-col gap-4 rounded-2xl border border-ax-line bg-ax-card p-6">
        <h1 className="m-0 text-xl font-semibold">
          {notFound ? t("Esta tela não existe") : t("Algo deu errado nesta tela")}
        </h1>
        <p className="m-0 text-sm leading-relaxed text-ax-text-2">
          {notFound
            ? t("O endereço não corresponde a nenhuma tela do app.")
            : t("O app encontrou um erro inesperado ao montar a tela. Nada foi alterado nos seus projetos. Volte ao início e tente de novo; se repetir, copie o detalhe abaixo.")}
        </p>
        {notFound ? null : (
          <pre className="m-0 max-h-60 overflow-auto rounded-lg bg-ax-field p-3 font-mono text-[12px] whitespace-pre-wrap text-ax-text-code">
            {detail}
          </pre>
        )}
        <div className="flex flex-wrap gap-2">
          <Button asChild>
            <Link to="/">{t("Voltar à visão geral")}</Link>
          </Button>
          {notFound ? null : (
            <Button
              variant="outline"
              onClick={() =>
                void navigator.clipboard
                  .writeText(detail)
                  .then(() => toast.success(t("Detalhe copiado")))
                  .catch(() => {})
              }
            >
              {t("Copiar o detalhe")}
            </Button>
          )}
          <Button variant="outline" onClick={() => location.reload()}>
            {t("Recarregar")}
          </Button>
        </div>
      </div>
    </div>
  );
}
