/**
 * Apoio à tela Configurações (spec 007): rótulos e exemplo para o navegador.
 * Os rótulos ficam em português e são traduzidos ao desenhar (`t(m.label)`); as chaves estão
 * no dicionário `i18n/en/common.ts`.
 */
import type { HomeInfo, SchedulerMode, SecretMode, SettingsView, ToolsInfo } from "./schemas";

export const HOME_SOURCE: Record<HomeInfo["source"], string> = {
  env: "definida por --home / AXP_HOME",
  chosen: "escolhida por você",
  app_data: "padrão do Windows (%APPDATA%\\AxChemy)",
  explicit: "definida pelo código",
};

export const SECRET_MODES: { id: SecretMode; label: string; hint: string }[] = [
  {
    id: "windows",
    label: "Gerenciador de Credenciais do Windows",
    hint: "Recomendado: a senha fica protegida pela sua conta do Windows.",
  },
  {
    id: "file",
    label: "Arquivo secrets.json na pasta de dados",
    hint: "Texto simples; só para testes ou uma pasta que você protege.",
  },
];

export const SCHEDULER_MODES: { id: SchedulerMode; label: string; hint: string }[] = [
  {
    id: "windows",
    label: "Agendador de Tarefas do Windows",
    hint: "As tarefas rodam sozinhas, com o app fechado, na pasta \\AxChemy\\.",
  },
  {
    id: "folder",
    label: "Só arquivos (pasta de tarefas)",
    hint: "Para testes: grava o XML das tarefas na pasta de dados e nada roda sozinho.",
  },
];

/** Comando `axp settings set` equivalente. */
export function settingsCommand(u: {
  secrets?: string;
  scheduler?: string;
  axp_path?: string;
  debug?: boolean;
  theme?: string;
  language?: string;
}): string {
  let cmd = "axp settings set";
  if (u.secrets) cmd += ` --secrets ${u.secrets}`;
  if (u.scheduler) cmd += ` --scheduler ${u.scheduler}`;
  if (u.axp_path) cmd += ` --axp ${u.axp_path === "auto" ? "auto" : `"${u.axp_path}"`}`;
  if (u.debug !== undefined) cmd += ` --debug ${u.debug ? "on" : "off"}`;
  if (u.theme) cmd += ` --theme ${u.theme}`;
  if (u.language) cmd += ` --language ${u.language}`;
  return cmd;
}

export const exampleSettings: SettingsView = {
  home: {
    root: "X:\\AxChemyDados",
    source: "chosen",
    config: "X:\\AxChemyDados\\config.json",
    db: "X:\\AxChemyDados\\axchemy.db",
  },
  dev: false,
  secrets: {
    configured: null,
    automatic: "windows",
    effective: "windows",
    label: "Gerenciador de Credenciais do Windows",
  },
  scheduler: {
    configured: null,
    automatic: "windows",
    effective: "windows",
    label: "Agendador de Tarefas do Windows",
  },
  axp: {
    configured: null,
    detected: "X:\\Apps\\AxChemy\\axp.exe",
    effective: "X:\\Apps\\AxChemy\\axp.exe",
    found: true,
  },
  debug: false,
  logs_dir: "X:\\AxChemyDados\\logs",
  theme: "dark",
  language: "pt-BR",
};

export const exampleTools: ToolsInfo = {
  missing: 1,
  tools: [
    {
      id: "git",
      label: "Git",
      purpose: "controle de versão do código",
      version: "git version 2.54.0.windows.1",
      install: "winget install --id Git.Git -e",
      url: "https://git-scm.com/download/win",
      needed_for: "projetos, backends LFS e migração",
    },
    {
      id: "git-lfs",
      label: "Git LFS",
      purpose: "arquivos grandes (assets) fora do Git",
      version: "git-lfs/3.7.1 (GitHub; windows amd64; go 1.25)",
      install: "winget install --id GitHub.GitLFS -e",
      url: "https://git-lfs.com",
      needed_for: "backends LFS, teste de conexão e migração",
    },
    {
      id: "rclone",
      label: "rclone",
      purpose: "transporte para Drive, SFTP, S3 e pastas",
      version: "rclone v1.76.0",
      install: "winget install --id Rclone.Rclone -e",
      url: "https://rclone.org/downloads/",
      needed_for: "remotes, cópias e backups",
    },
    {
      id: "restic",
      label: "restic",
      purpose: "backups com histórico, criptografados",
      install: "winget install --id restic.restic -e",
      url: "https://restic.net",
      needed_for: "backups das camadas 2 e 3",
    },
  ],
};
