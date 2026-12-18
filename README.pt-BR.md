# AxChemy Asset Pipeline

[English](README.md) · **Português**

Ferramenta desktop + CLI (`axp`) para gerenciar projetos com código em qualquer remoto Git
(GitHub, GitLab, Forgejo/Gitea, Azure DevOps, servidor próprio),
binários num backend Git LFS plugável e backups em três camadas. Qualquer repositório Git serve;
projetos Unreal (com `.uproject`) ganham também a leitura da versão da engine.

A interface está em português e inglês; as mensagens do núcleo e da CLI são em inglês.

## Instalar

Baixe o instalador (`-setup.exe` ou `.msi`, os dois com a CLI `axp`) ou o zip só da CLI em
[GitHub Releases](https://github.com/marciocamello/axchemy-asset-pipeline/releases) e confira
com o `SHA256SUMS.txt`. O instalador ainda não é assinado: o SmartScreen do Windows avisa na
primeira vez (**Mais informações → Executar assim mesmo**).

## Site e guias

O site, com screenshots, guias e a referência do CLI (em inglês), fica em
<https://marciocamello.github.io/axchemy-asset-pipeline/> (código em [site/](site/README.md)).

Tutoriais passo a passo (app e CLI lado a lado, em inglês) em
[docs/guides](docs/guides/README.md). Comece pela receita de uma página
[Git + Google Drive + Restic](docs/guides/recipe-git-gdrive-restic.md).

## Stack

| Camada | Tecnologia |
| --- | --- |
| App desktop | Tauri 2 |
| Núcleo | Rust (`crates/axp-core`), usado pelo app e pela CLI |
| CLI | Rust + clap (`crates/axp-cli`), o mesmo caminho que os agentes usam |
| Frontend | React, Vite, TypeScript, Tailwind, shadcn/ui, TanStack Query, Zod |
| Tipos Rust → TS | tauri-specta |
| Dados locais | SQLite (sqlx) para inventário e cache, JSON versionado para configuração |
| Segredos | Gerenciador de Credenciais do Windows (crate `keyring`) |
| Ferramentas externas | git, git-lfs, rclone (`rclone rcd`), restic (`--json`), como sidecars |
| Agendamento | Agendador de Tarefas do Windows chamando `axp` |
| Unreal | Script Python via `UnrealEditor-Cmd` para ler o Asset Registry |

## Estrutura

```
crates/axp-core   lógica: projetos, backends LFS, remotes, backups, regras
crates/axp-cli    binário `axp`
apps/desktop      app Tauri (src-tauri + frontend)
scripts/unreal    scripts Python executados dentro da Unreal
docs/             especificações e decisões
```

## Conceitos

- **Projeto**: código no GitHub + backend LFS + rotinas de backup.
- **Backend LFS**: um `lfs.url` mais uma credencial (store local `file://`, Forgejo/Gitea,
  GitHub LFS, Azure DevOps, ou qualquer servidor com a Batch API do Git LFS).
- **Backups em três camadas**:
  1. Store LFS local (original), por exemplo `X:\LFSStore`.
  2. Restic do store para o Drive (histórico de tudo que foi commitado).
  3. Pasta do projeto para o Drive no fim do dia (Restic ou zip), inclusive o que não foi commitado.

## Escopo da V1

Git + store LFS local + Google Drive via rclone + Restic. Perforce (V2) e Lore (V3)
só entram quando forem implementados de verdade.

## Como rodar

Pré-requisitos: Rust 1.93+, Node 22+ com pnpm, git-lfs, MSVC Build Tools e WebView2.

```powershell
cd apps/desktop
pnpm install
pnpm tauri dev        # abre o app
```

```powershell
cargo build --workspace
cargo test --workspace
cargo run -p axp-cli -- --help    # a CLI axp
```

### CLI `axp` (spec 002)

```powershell
axp home                                   # pasta de dados em uso
axp tools                                  # git, git-lfs, rclone, restic: versão ou como instalar
axp project create meujogo --path X:\Projetos\MeuJogo --remote git@git.exemplo.com:time/meujogo.git
axp project create site --path X:\Projetos\site     # qualquer repositório Git (--kind generic|unreal)
#   --remote aceita a URL de clone de qualquer servidor Git (https://, ssh://, git@host:..., file://)
#   e o formato antigo dono/nome (vira https://github.com/dono/nome.git)
axp project list
axp project show meujogo --json
axp project remove meujogo                    # só tira do registro, não apaga a pasta
axp project open meujogo                      # abre a pasta no Explorer
axp project check meujogo [--quick]           # integridade do LFS (só lê); --quick pula o SHA-256
axp project sync meujogo --dry-run            # o que falta no backend e estado do código
axp project sync meujogo                      # git lfs push --all para o backend e confere
axp project history meujogo --limit 20        # commits e ações do app no projeto
axp project restore meujogo --rev v1.2 --to X:\Restauracao\MeuJogo-v1   # só pasta nova ou vazia
axp project agents meujogo                    # texto para o AGENTS.md
axp activity list --limit 20
```

Toda saída `--json` é `{"ok":true,"data":...}` ou `{"ok":false,"error":{"code","message"}}`.

Pasta de dados (`config.json` e `axchemy.db`), D-033:

1. `--home <pasta>` ou `AXP_HOME`;
2. a pasta escolhida no app (Configurações) ou com `axp home set <pasta>`;
3. em build de desenvolvimento não há padrão: o app pede a pasta na primeira abertura e a CLI
   explica como escolher; no app instalado, `%APPDATA%\AxChemy`.

A escolha fica em `AXP_LOCATION_FILE`, ou em `axp-location.json` ao lado do executável
(desenvolvimento; some com o `cargo clean`, os dados não), ou em
`%APPDATA%\AxChemy\location.json` (app instalado). Pasta dentro de uma `target/` do Cargo é
recusada.

```powershell
axp home                       # pasta em uso e de onde veio
axp home set "X:\AxChemyDados"  # passa a usar esta pasta (não move nada)
axp settings show              # senhas, agendador e axp.exe das tarefas
axp settings set --secrets windows|file|auto --scheduler windows|folder|auto --axp auto
axp settings set --debug on     # log detalhado (saída inteira e GIT_TRACE)
axp settings set --theme light --language en   # tema (dark|light|system) e idioma (pt-BR|en)
axp config export X:\Backups\axchemy.axpbackup          # projetos, backends, backups, histórico
axp config import X:\Backups\axchemy.axpbackup          # prévia; --apply importa, --overwrite troca
                                # registro do dia: <pasta de dados>\logs\app_AAAA-MM-DD.log
axp lfs use meujogo casa --verbose --log-file migracao.log   # fases e progresso no terminal
```

### Backends LFS (spec 003)

```powershell
axp lfs backend add casa --kind local --path X:\LFSStore --init   # pasta do store; cada projeto ganha X:\LFSStore\<repo>.git
axp lfs backend add gh --kind github --repo dono                # um repositório por projeto (dono/nome = um só)
axp lfs backend add forja --kind forgejo --server https://git.local --repo org
axp lfs backend add az --kind azure --repo org/projeto
axp lfs backend add outro --kind http --url "https://lfs.exemplo/{repo}.git/info/lfs"
axp lfs backend list
axp lfs backend test casa                   # ok, credencial, fora do ar, não é bare...
axp lfs backend remove casa                 # só tira do cadastro; recusa se estiver em uso
axp lfs status meujogo                         # lfs.url, backend, objetos e bytes
axp lfs use meujogo casa --dry-run             # simula
axp lfs use meujogo casa                       # migra, confere SHA-256 e grava o .lfsconfig
axp lfs use meujogo casa --repo MeuJogo        # nome do repositório do projeto no backend
axp lfs use meujogo casa --from-local          # origem bloqueada: só os objetos da pasta
axp lfs use meujogo casa --from-local --accept-missing   # troca mesmo faltando objetos (lista antes)
```

`axp lfs use` baixa tudo da origem (`git lfs fetch --all`; pulado quando todos os objetos já
estão na pasta), confere cada objeto por SHA-256,
envia para o destino (`git lfs push --all`), baixa de novo do destino num clone limpo e confere
outra vez. Só então reescreve o `.lfsconfig` (UTF-8 sem BOM). Se qualquer passo falhar, o
`.lfsconfig` fica como estava. Não reescreve histórico, não apaga nada no backend antigo e não
faz commit: o app mostra os dois comandos `git` para registrar a mudança.

Um store local precisa ser um repositório **bare** (`--init` cria). Credenciais ficam no
gerenciador de credenciais do Git; o app não guarda senha nem token.

### Remotes do rclone (spec 004)

Precisa do rclone no PATH (`winget install Rclone.Rclone`).

```powershell
axp remote info                                   # versão e qual rclone.conf está em uso
axp remote add gdrive --kind drive --set client_id=XXX.apps.googleusercontent.com `
  --secret-stdin client_secret --root AxChemyBackups --oauth-test-mode
axp remote authorize gdrive                       # abre o navegador e grava o token
axp remote add gdrive2 --kind drive               # sem client próprio: cliente compartilhado do
                                                  # rclone (funciona, mas bem mais lento)
axp remote add box --kind sftp --set host=sftp.example.com --set port=23 `
  --set user=backup --secret-stdin pass --root AxChemyBackups
axp remote add r2 --kind s3 --set provider=Cloudflare --set access_key_id=XXX `
  --secret-stdin secret_access_key --set endpoint=https://CONTA.r2.cloudflarestorage.com
axp remote add disco --kind local --set remote=X:\Backups
axp remote set gdrive --transfers 4 --bwlimit "08:00,5M 23:00,off" --daily-cap 700G
axp remote list | show | test | status <nome>
axp remote copy <pasta> gdrive --to projeto --dry-run
axp remote remove box                             # só tira do rclone.conf
```

- **rclone.conf**: `AXP_RCLONE_CONFIG`, ou `<pasta de dados>\rclone.conf` quando a pasta de
  dados não é a padrão (`AXP_HOME`, desenvolvimento), ou o padrão do rclone (D-018). O app lê e
  escreve o mesmo arquivo da linha de comando.
- **Segredos** (`--secret-stdin`) nunca aparecem em saída, tela ou histórico. A senha SFTP é
  cifrada pelo rclone; o rclone guarda `client_secret` e `secret_access_key` como texto.
- **Só copy, nunca sync**: nada é apagado no destino. O teto de 24 h soma o que o app enviou
  (`--max-transfer` + `--cutoff-mode soft`); o Drive aceita ~750 GB/dia.
- **OAuth em modo Teste**: o Google invalida o token a cada 7 dias. O app avisa 2 dias antes
  (Visão geral e Remotes) e recusa cópias com o token vencido.

### Backups com Restic (spec 005)

Precisa do restic no PATH (`winget install restic.restic`) e de um remote cadastrado.

```powershell
axp backup info                                   # versão do restic, cofre das senhas, cache
axp backup repo add drive-restic --remote gdrive --path restic --init --password-stdin
axp backup repo add drive-restic --remote gdrive --path restic --password-file X:\caminho\senha.txt
axp backup repo set drive-restic --keep-daily 7 --keep-weekly 4 --keep-monthly 12
axp backup job add --store casa --repo drive-restic          # camada 2: store LFS
axp backup job add --project meujogo --repo drive-restic        # camada 3: Restic
axp backup job add --project meujogo --zip-remote box --zip-path zip   # camada 3: Zip por dia
axp backup run proj-meujogo [--dry-run]
axp backup snapshots drive-restic --project meujogo --layer 3
axp backup check drive-restic --subset 5%
axp backup restore drive-restic latest --to X:\Restaurado\meujogo
axp backup restore-test drive-restic
axp backup forget drive-restic                    # só simula a retenção
```

- **Senha**: no Gerenciador de Credenciais do Windows (`axp/restic/<id>`). Em
  `<pasta de dados>\secrets.json` só se você escolher em Configurações (`axp settings set
  --secrets file`), e sempre com `AXP_HOME` (testes). Guarde uma cópia fora do
  PC: sem ela o backup não abre.
- **Restauração** só para pasta nova ou vazia, nunca por cima de um projeto.
- **Retenção** é simulada por padrão. Aplicar (`forget --apply --confirm <id>`) exige
  `--allow-prune true` no repositório; deixe desligado nos repositórios reais.

### Agendamentos (spec 006)

Cada agendamento vira a tarefa `\AxChemy\<id>` no Agendador de Tarefas do Windows, que roda
`axp schedule exec <id>` mesmo com o app fechado.

```powershell
axp schedule info                                       # agendador em uso e caminho do axp
axp schedule add --backup proj-meujogo --daily 03:00
axp schedule add --check drive-restic --weekly sun --at 05:00 --ac-only true
axp schedule add --copy "X:\Entregas" --remote box --daily 22:30
axp schedule list
axp schedule set <id> --daily 02:00 --run-if-missed false
axp schedule disable <id>       # e enable
axp schedule run <id>           # "Executar agora"
axp schedule runs [<id>]        # execuções gravadas no SQLite
axp schedule remove <id>        # tira só a tarefa que o app criou; o histórico fica
```

- No app instalado as tarefas vão para o Agendador do Windows. Em desenvolvimento e com
  `AXP_HOME` o padrão é "só arquivos": o XML fica em `<pasta de dados>\scheduler` e nada vai
  para o Windows (D-028, D-034); dá para trocar em Configurações.
- O `axp.exe` das tarefas é detectado ao lado do app; para outro, use Configurações ou
  `axp schedule config --axp "<caminho>"`.
- Opções: executar assim que possível se o horário passou (padrão ligado), só na tomada, só
  com rede (padrão ligado).

## Contribuir, licença e segurança

- Como contribuir: [CONTRIBUTING.md](CONTRIBUTING.md) · conduta: [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)
- Falhas de segurança: [SECURITY.md](SECURITY.md) (não abra issue pública)
- Licença: MIT ou Apache-2.0, à sua escolha ([LICENSE-MIT](LICENSE-MIT),
  [LICENSE-APACHE](LICENSE-APACHE)). Toda contribuição enviada para inclusão no projeto,
  salvo aviso explícito, é licenciada da mesma forma (MIT ou Apache-2.0), sem termos extras.
- O que falta para a v0.1.0: [docs/ROADMAP.md](docs/ROADMAP.md)
- Autor: Marcio Vale ([@marciocamello](https://github.com/marciocamello)) ·
  https://github.com/marciocamello/axchemy-asset-pipeline

## Desenvolvimento orientado a specs

O projeto usa o [Spec Kit](https://github.com/github/spec-kit). Princípios em
`.specify/memory/constitution.md`, cada feature em `specs/NNN-nome/`, decisões em
`docs/DECISIONS.md` e entregas em `docs/CHANGELOG.md`. No Claude Code: `/speckit-specify`,
`/speckit-plan`, `/speckit-tasks`, `/speckit-implement`.
