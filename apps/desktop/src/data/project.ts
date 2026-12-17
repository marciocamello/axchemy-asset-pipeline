/**
 * Dados de exemplo das ações da tela do projeto (spec 009), para a revisão no navegador.
 */
import type { IntegrityDone, ProjectHistory, SyncPlan } from "./schemas";

export const exampleIntegrity: IntegrityDone = {
  lfs_url: "file:///X:/LFSStore/meujogo.git",
  objects: 3896,
  bytes: 5_798_205_849,
  local_present: 3896,
  local_missing: 0,
  sha_checked: true,
  corrupt: 0,
  store_checked: true,
  store_missing: 2,
  lost: 0,
  pointer_problems: 0,
  not_checked_out: 0,
  problems: [
    "falta no backend (envie com Sincronizar): Content/Maps/Nova.umap (3f2a9c1b7d4e)",
    "falta no backend (envie com Sincronizar): Content/Chars/Hero.uasset (b81c02aa94f0)",
  ],
  notes: [],
  ok: false,
  summary: "3896 objetos: 2 faltam no backend",
  cli: "axp project check meujogo",
};

export const exampleSyncPlan: SyncPlan = {
  lfs_url: "file:///X:/LFSStore/meujogo.git",
  local_objects: 3896,
  to_push: 2,
  to_push_bytes: 48_234_112,
  code: {
    branch: "main",
    upstream: "origin/main",
    ahead: 1,
    behind: 0,
    changed_files: 3,
    message: "1 commits para enviar a origin/main (git push); 3 arquivos alterados sem commit",
  },
  steps: [
    "git lfs push --all file:///X:/LFSStore/meujogo.git (envia ao backend os objetos que faltam)",
    "confere no backend os objetos enviados (store local)",
    "não faz pull, push do código, checkout, reset nem commit",
  ],
};

export const exampleHistory: ProjectHistory = {
  git_repo: true,
  commits: [
    {
      hash: "a1b2c3d4e5f60718293a4b5c6d7e8f9012345678",
      short: "a1b2c3d",
      date: "2026-12-16T10:12:00-03:00",
      author: "Dono",
      subject: "Mapa novo e herói ajustado",
      refs: "HEAD -> main, origin/main",
    },
    {
      hash: "9f8e7d6c5b4a39281706f5e4d3c2b1a098765432",
      short: "9f8e7d6",
      date: "2026-12-15T18:40:00-03:00",
      author: "Dono",
      subject: "LFS: usa o backend casa",
      refs: "tag: v1.2",
    },
  ],
  activity: [
    {
      id: 2,
      at: "2026-12-16T13:20:00Z",
      status: "ok",
      action: "lfs use",
      detail: "MeuJogo → Store local · .lfsconfig gravado",
      cli: "axp lfs use meujogo casa",
    },
    {
      id: 1,
      at: "2026-12-16T13:19:00Z",
      status: "ok",
      action: "project create",
      detail: "MeuJogo",
      cli: "axp project create meujogo --path X:\\Projetos\\MeuJogo",
    },
  ],
};

export const exampleAgents = `## Arquivos grandes (Git LFS)

Os arquivos grandes deste projeto ficam num store Git LFS local (\`file:///X:/LFSStore/meujogo.git\`) que só existe no PC do dono. Agentes na nuvem não alcançam esse store.

- Clone com \`GIT_LFS_SKIP_SMUDGE=1\`: só o código e os ponteiros LFS são baixados.
- Não rode \`git lfs pull\`, \`git lfs fetch\`, \`git lfs push\` nem \`git lfs migrate\`.
`;
