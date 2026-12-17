/**
 * Idioma da interface (spec 010, D-044).
 *
 * O texto em português é a própria chave: `t("Salvar")`. Em inglês, o texto vem dos
 * dicionários de `i18n/en/*.ts`; sem tradução, aparece o português (nunca uma chave crua).
 * Variáveis entre chaves: `t("Remover o backend {id}?", { id })`.
 *
 * Regras para quem escreve telas:
 * - o primeiro argumento de `t()` é sempre um literal entre aspas duplas (o verificador
 *   `npm run i18n:check` lê o código e confere se toda chave tem tradução);
 * - nada de montar frases juntando pedaços traduzidos: uma frase, uma chave, com variáveis;
 * - `t()` é chamado na hora de desenhar (dentro do componente), nunca no topo de um módulo.
 */
import { useSyncExternalStore } from "react";
import { en } from "./en/index.ts";

export type Lang = "pt-BR" | "en";
export const LANGS: { value: Lang; label: string }[] = [
  { value: "pt-BR", label: "Português (Brasil)" },
  { value: "en", label: "English" },
];

const KEY = "axp.language";

function initial(): Lang {
  try {
    return localStorage.getItem(KEY) === "en" ? "en" : "pt-BR";
  } catch {
    return "pt-BR";
  }
}

let lang: Lang = initial();
const listeners = new Set<() => void>();

export function getLang(): Lang {
  return lang;
}

/** Troca o idioma da interface na hora (e guarda a cópia para a próxima abertura). */
export function setLang(next: Lang) {
  if (next === lang) return;
  lang = next;
  try {
    localStorage.setItem(KEY, next);
  } catch {
    /* sem localStorage: vale só nesta sessão */
  }
  document.documentElement.lang = next;
  listeners.forEach((l) => l());
}

export function useLang(): Lang {
  return useSyncExternalStore(
    (l) => {
      listeners.add(l);
      return () => listeners.delete(l);
    },
    () => lang,
  );
}

/** Locale para datas e números. */
export function locale(): string {
  return lang === "en" ? "en-US" : "pt-BR";
}

/** Texto no idioma atual. */
export function t(pt: string, vars?: Record<string, string | number>): string {
  let s = lang === "en" ? (en[pt] ?? pt) : pt;
  if (vars) s = s.replace(/\{(\w+)\}/g, (m, k: string) => (k in vars ? String(vars[k]) : m));
  return s;
}

/** Número no formato do idioma (1.234 / 1,234). */
export function num(n: number): string {
  return n.toLocaleString(locale());
}
