/**
 * Dados de exemplo da spec 001, copiados do design de referência.
 * Nada aqui é real: nenhuma ferramenta externa é chamada.
 */
import type { z } from "zod";
import type {
  MachineSchema,
  OverviewSchema,
  ProjectDetailSchema,
  WizardStepSchema,
} from "./schemas";

type In<T extends z.ZodType> = z.input<T>;

export const machine: In<typeof MachineSchema> = {
  name: "WORKSTATION",
  schedulerActive: true,
  schedulerText: "3 agendamentos ligados",
  cli: "axp",
};

export const overview: In<typeof OverviewSchema> = {
  workspace: "WORKSTATION",
  stats: [
    {
      label: "Projetos",
      value: "2",
      hint: "1 no store local · 1 no GitHub LFS",
    },
    {
      label: "Store LFS local",
      value: "5,39 GB",
      hint: "X:\\LFSStore · 1 TB",
      mono: true,
    },
    {
      label: "Google Drive",
      value: "5,4 GB",
      hint: "de 5 TB · upload até 750 GB/dia",
    },
    {
      label: "Último backup",
      value: "Hoje 03:00",
      hint: "Restic → gdrive · OK",
    },
  ],
  projects: [
    {
      id: "meujogo",
      name: "MeuJogo",
      engine: "Unreal 5 · piloto",
      repo: "git.exemplo.com/time/meujogo",
      lfsBackend: "Store local",
      lfsDetail: "3.895 objetos · 5,39 GB",
      status: { label: "Sincronizado", tone: "ok" },
      hasDetail: true,
      path: "X:\\Projetos\\MeuJogo",
      branch: "main",
    },
    {
      id: "outrojogo",
      name: "OutroJogo",
      engine: "Unreal 5.8",
      repo: "git.exemplo.com/time/outrojogo",
      lfsBackend: "GitHub LFS",
      lfsDetail: "6.205 arquivos · 13,3 GB",
      status: { label: "Migração pendente", tone: "warn" },
      hasDetail: false,
      path: "X:\\Projetos\\OutroJogo",
      branch: "main",
    },
  ],
  destinations: [
    {
      name: "X:\\LFSStore",
      detail: "HDD 1 TB (SMR) · store LFS",
      status: { label: "SMR lento", tone: "warn" },
    },
    {
      name: "gdrive:",
      detail: "Google Drive 5 TB · rclone",
      status: { label: "Token 2 dias", tone: "warn" },
    },
    {
      name: "AxChemyBackups/restic",
      detail: "Repositório Restic",
      status: { label: "Íntegro", tone: "ok" },
    },
    {
      name: "sftp-box:",
      detail: "Storage Box · opcional",
      status: { label: "Não configurado", tone: "mut" },
    },
  ],
  activity: [
    {
      when: "03:00",
      status: { label: "OK", tone: "ok" },
      action: "restic backup",
      detail: "LFSStore/MeuJogo.git → gdrive",
      cli: "axp backup run meujogo",
    },
    {
      when: "02:55",
      status: { label: "OK", tone: "ok" },
      action: "restic check",
      detail: "subset 5% dos dados",
      cli: "axp backup verify",
    },
    {
      when: "ontem",
      status: { label: "OK", tone: "ok" },
      action: "git lfs push",
      detail: "MeuJogo · 3.895 objetos",
      cli: "axp lfs push meujogo",
    },
    {
      when: "ontem",
      status: { label: "Info", tone: "inf" },
      action: "rclone about",
      detail: "gdrive: 5,4 GB usados",
      cli: "axp remote status gdrive",
    },
  ],
};

export const projectDetails: Record<string, In<typeof ProjectDetailSchema>> = {
  meujogo: {
    id: "meujogo",
    name: "MeuJogo",
    subtitle: "Projeto Unreal 5 · piloto",
    path: "X:\\Projetos\\MeuJogo",
    cards: [
      {
        label: "Código",
        title: "Git · git.exemplo.com",
        mono: "git@git.exemplo.com:time/meujogo.git",
        detail: "55 MiB · só texto e ponteiros LFS",
        status: { label: "Em dia com origin/main", tone: "ok" },
      },
      {
        label: "Backend LFS",
        title: "Store local em pasta",
        mono: "file:///X:/LFSStore/MeuJogo.git",
        detail: "3.895 objetos · 5,39 GB",
        link: { label: "Trocar de backend…", to: "tab:LFS" },
      },
      {
        label: "Backup",
        title: "Restic → gdrive",
        mono: "rclone:gdrive:AxChemyBackups/restic",
        detail: "Diário 03:00 · 7 diários, 4 semanais, 12 mensais",
        link: { label: "Ver backups do projeto…", to: "tab:Backup" },
      },
    ],
    rulesTemplate: "Unreal 5 padrão",
    rules: [
      {
        pattern: "Source/**, Config/**, *.py, *.md",
        kind: "Código, configs, docs",
        target: "Git",
        note: "Texto, sempre no remoto Git",
      },
      {
        pattern: "*.uasset (Blueprint, Widget)",
        kind: "Blueprints",
        target: "LFS",
        note: "Store local · lock opcional",
      },
      {
        pattern: "*.uasset (StaticMesh > 25 MB)",
        kind: "Static Meshes",
        target: "LFS",
        note: "Limite por classe",
      },
      {
        pattern: "*.umap, __ExternalActors__/**",
        kind: "Mapas e atores externos",
        target: "LFS",
        note: "Store local",
      },
      {
        pattern: "SourceArt/**/*.blend",
        kind: "Fontes Blender aprovadas",
        target: "LFS",
        note: "Versionado com o commit",
      },
      {
        pattern: "Assets/**/*.blend",
        kind: "Blender em andamento",
        target: "Drive",
        note: "rclone copy, fora do Git",
      },
      {
        pattern: "DerivedDataCache/, Intermediate/, Binaries/",
        kind: "Gerados",
        target: "Ignorado",
        note: ".gitignore",
      },
    ],
    lfsconfig: "[lfs]\n  url = file:///X:/LFSStore/MeuJogo.git\n  locksverify = false",
    agentEnv: "GIT_LFS_SKIP_SMUDGE=1",
    restoreRef: "main~3",
  },
};

export const wizardSteps: In<typeof WizardStepSchema>[] = [
  { title: "Origem", hint: "Pasta do projeto Unreal" },
  { title: "Código", hint: "Id, nome e remoto Git" },
  { title: "Backend LFS", hint: "Onde ficam os binários" },
  { title: "Regras", hint: "Modelo de .gitattributes" },
  { title: "Backup", hint: "Repositório Restic e agenda" },
  { title: "Revisão", hint: "Conferir e criar" },
];
