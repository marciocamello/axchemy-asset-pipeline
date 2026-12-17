/**
 * Tema do app (spec 010, D-043): escuro, claro ou o do sistema. O valor gravado fica em
 * Configurações (`config.json`); a cópia em `localStorage` deixa o `index.html` pintar a
 * primeira tela já no tema certo.
 */
import { useSyncExternalStore } from "react";

export type ThemeChoice = "dark" | "light" | "system";
const KEY = "axp.theme";
const media = window.matchMedia("(prefers-color-scheme: light)");

function read(): ThemeChoice {
  try {
    const v = localStorage.getItem(KEY);
    return v === "light" || v === "system" ? v : "dark";
  } catch {
    return "dark";
  }
}

let choice: ThemeChoice = read();
const listeners = new Set<() => void>();

function resolved(): "dark" | "light" {
  return choice === "system" ? (media.matches ? "light" : "dark") : choice;
}

function paint() {
  document.documentElement.dataset.theme = resolved();
  listeners.forEach((l) => l());
}

media.addEventListener("change", () => choice === "system" && paint());

export function getTheme(): ThemeChoice {
  return choice;
}

export function setTheme(next: ThemeChoice) {
  choice = next;
  try {
    localStorage.setItem(KEY, next);
  } catch {
    /* só nesta sessão */
  }
  paint();
}

/** O tema efetivo agora ("dark" ou "light"), para quem precisa saber (toasts). */
export function useResolvedTheme(): "dark" | "light" {
  return useSyncExternalStore(
    (l) => {
      listeners.add(l);
      return () => listeners.delete(l);
    },
    resolved,
  );
}
