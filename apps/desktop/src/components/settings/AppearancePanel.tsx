/**
 * Configurações → Aparência (spec 010): tema e idioma. Valem na hora; no app ficam gravados
 * em Configurações (e a CLI usa `axp settings set --theme/--language`).
 */
import { Monitor, Moon, Sun } from "lucide-react";
import { toast } from "sonner";
import { inTauri } from "@/data/api";
import { queryKeys, useSetSettings } from "@/data/queries";
import { useQueryClient } from "@tanstack/react-query";
import { getTheme, setTheme, type ThemeChoice } from "@/data/theme";
import { settingsCommand } from "@/data/settings";
import type { SettingsView } from "@/data/schemas";
import { CodeBlock, Panel, SectionTitle, SelectField } from "@/components/common";
import { LANGS, setLang, t, useLang, type Lang } from "@/i18n";
import { cn } from "@/lib/utils";
import { useState } from "react";

export function AppearancePanel({ settings }: { settings: SettingsView }) {
  const save = useSetSettings();
  const qc = useQueryClient();
  const lang = useLang();
  const [theme, setThemeState] = useState<ThemeChoice>(inTauri ? settings.theme : getTheme());
  const themes: { id: ThemeChoice; label: string; icon: typeof Moon }[] = [
    { id: "dark", label: t("Escuro"), icon: Moon },
    { id: "light", label: t("Claro"), icon: Sun },
    { id: "system", label: t("Seguir o sistema"), icon: Monitor },
  ];

  function persist(u: { theme?: ThemeChoice; language?: Lang }) {
    if (!inTauri) return;
    // Já vale no cache: o app redesenha ao trocar o idioma e não pode voltar ao valor antigo.
    qc.setQueryData<SettingsView>(queryKeys.settings, (old) => (old ? { ...old, ...u } : old));
    save.mutate(u, {
      onError: (e) => toast.error(t("Não salvou"), { description: String((e as Error).message ?? e) }),
    });
  }

  return (
    <Panel className="flex flex-col gap-4 p-5">
      <SectionTitle>{t("Aparência")}</SectionTitle>
      <div className="flex flex-col gap-1.5">
        <div className="ax-label">{t("Tema")}</div>
        <div role="radiogroup" aria-label={t("Tema")} className="flex flex-wrap gap-2">
          {themes.map((o) => {
            const Icon = o.icon;
            const on = theme === o.id;
            return (
              <button
                key={o.id}
                type="button"
                role="radio"
                aria-checked={on}
                onClick={() => {
                  setThemeState(o.id);
                  setTheme(o.id);
                  persist({ theme: o.id });
                }}
                className={cn(
                  "flex h-10 items-center gap-2 rounded-lg border px-4 text-sm font-medium",
                  on
                    ? "border-2 border-ax-accent bg-ax-selected text-ax-text"
                    : "border-ax-control-line bg-ax-control text-ax-text-2 hover:bg-ax-control-hover hover:text-ax-text",
                )}
              >
                <Icon className="size-4" aria-hidden />
                {o.label}
              </button>
            );
          })}
        </div>
      </div>
      <SelectField
        id="app-language"
        label={t("Idioma")}
        value={lang}
        placeholder={null}
        options={LANGS.map((l) => ({ value: l.value, label: l.label }))}
        onChange={(v) => {
          const next = v as Lang;
          persist({ language: next });
          setLang(next);
        }}
        hint={t("Mensagens que vêm do núcleo (erros e saída da linha de comando) continuam em português por enquanto.")}
        className="max-w-sm"
      />
      <CodeBlock>{settingsCommand({ theme, language: lang })}</CodeBlock>
    </Panel>
  );
}
