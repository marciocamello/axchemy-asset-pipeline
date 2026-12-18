/** Textos em inglês: menu, componentes comuns, visão geral, projetos e configurações. */
export const common: Record<string, string> = {
  // Menu (AppShell; rótulos em constantes, traduzidos com t(item.label))
  "Visão geral": "Overview",
  Projetos: "Projects",
  "Novo projeto": "New project",
  "Remotes (rclone)": "Remotes (rclone)",
  "Backups (Restic)": "Backups (Restic)",
  Agendamentos: "Schedules",
  "Backends LFS": "LFS backends",
  Configurações: "Settings",
  Principal: "Main",
  "Agendador ativo": "Scheduler active",
  "Sem agendamentos": "No schedules",

  // Componentes comuns
  "(opcional)": "(optional)",
  "Nada cadastrado ainda": "Nothing registered yet",
  "Escolha…": "Choose…",
  Confirmar: "Confirm",
  "Aguarde…": "Please wait…",
  "Carregando…": "Loading…",
  "Não foi possível carregar:": "Could not load:",
  "Falta: {items}.": "Missing: {items}.",
  "Como configurar": "How to set up",
  "disponível na spec {spec}": "available in spec {spec}",
  "fica para uma próxima spec": "planned for a future spec",
  "Esta versão mostra só o visual, com dados de exemplo.":
    "This version only shows the interface, with sample data.",
  Exemplo: "Example",
  Cancelar: "Cancel",
  "Ver log": "View log",

  // Tela de erro
  "Esta tela não existe": "This screen does not exist",
  "Algo deu errado nesta tela": "Something went wrong on this screen",
  "O endereço não corresponde a nenhuma tela do app.":
    "The address does not match any screen in the app.",
  "O app encontrou um erro inesperado ao montar a tela. Nada foi alterado nos seus projetos. Volte ao início e tente de novo; se repetir, copie o detalhe abaixo.":
    "The app hit an unexpected error while building this screen. Nothing was changed in your projects. Go back to the start and try again; if it happens again, copy the details below.",
  "Voltar à visão geral": "Back to overview",
  "Detalhe copiado": "Details copied",
  "Copiar o detalhe": "Copy details",
  Recarregar: "Reload",

  // Painel de atividade
  "{done} de {total}": "{done} of {total}",
  "faltam ~{time}": "~{time} left",
  "Log copiado": "Log copied",
  "Não foi possível copiar o log": "Could not copy the log",
  "Sem linhas de log ainda.": "No log lines yet.",
  "Começando…": "Starting…",
  Concluído: "Done",
  Falhou: "Failed",
  "Esconder detalhes": "Hide details",
  "Mostrar detalhes e log": "Show details and log",
  "Copiar log": "Copy log",
  "Não foi possível abrir o log": "Could not open the log",
  "Abrir arquivo de log": "Open log file",
  Atividade: "Activity",
  "Limpar concluídas": "Clear finished",
  Minimizar: "Minimize",
  "{n} em andamento": "{n} running",

  // Primeiros passos
  "Instalar as ferramentas": "Install the tools",
  "git, git-lfs, rclone e restic. Configurações mostra o que falta e o comando.":
    "git, git-lfs, rclone and restic. Settings shows what is missing and the command to install it.",
  "Ver ferramentas": "View tools",
  "Cadastrar onde ficam os arquivos grandes": "Set up where large files are stored",
  "Um backend LFS. O mais simples é um store local numa pasta de outro disco.":
    "An LFS backend. The simplest is a local store in a folder on another drive.",
  "Registrar um projeto": "Register a project",
  "Escolha a pasta; o app lê o remoto Git e, no Unreal, o .uproject.":
    "Choose the folder; the app reads the Git remote and, for Unreal, the .uproject.",
  "Cadastrar um destino de backup": "Add a backup destination",
  "Um remote: Google Drive, NAS por SFTP, S3 ou uma pasta.":
    "A remote: Google Drive, NAS over SFTP, S3 or a folder.",
  Remotes: "Remotes",
  "Criar o backup": "Create the backup",
  "Um repositório Restic no remote (guarde a senha fora do PC) e um trabalho para o projeto.":
    "A Restic repository on the remote (keep the password off this PC) and a backup job for the project.",
  Backups: "Backups",
  Agendar: "Schedule",
  "O backup roda sozinho no horário escolhido.": "The backup runs on its own at the chosen time.",
  "{done} de {total} feitos. Siga na ordem; cada passo abre a tela certa.":
    "{done} of {total} done. Follow them in order; each step opens the right screen.",
  Esconder: "Hide",
  Feito: "Done",

  // Ferramentas
  Ferramentas: "Tools",
  "Tudo instalado.": "Everything is installed.",
  "Faltam {n}. Instale no PowerShell e clique em Verificar de novo.":
    "{n} missing. Install them in PowerShell and click Check again.",
  "Falta 1. Instale no PowerShell e clique em Verificar de novo.":
    "1 missing. Install it in PowerShell and click Check again.",
  "Verificando…": "Checking…",
  "Verificar de novo": "Check again",
  Instalado: "Installed",
  "Não encontrado": "Not found",
  "Sem ele não funcionam: {list}.": "Without it, these do not work: {list}.",
  "Instale com": "Install with",
  "ou baixe em": "or download from",

  // Visão geral
  "Carregando a visão geral…": "Loading the overview…",
  "1 registrado": "1 registered",
  "{n} registrados": "{n} registered",
  "Abrir Backups": "Open Backups",
  "+ Novo projeto": "+ New project",
  Atenção: "Attention",
  "Ver todos": "View all",
  "Nenhum projeto registrado ainda. Escolha a pasta de um repositório Git ou de um projeto Unreal: o app lê o remoto Git (e o .uproject), sem alterar nada.":
    "No projects registered yet. Choose the folder of a Git repository or an Unreal project: the app reads the Git remote (and the .uproject) without changing anything.",
  "Ou pela CLI:": "Or with the CLI:",
  "pasta do projeto": "project folder",
  Projeto: "Project",
  Código: "Code",
  Estado: "Status",
  Destinos: "Destinations",
  "Nenhum repositório de backup. Cadastre em Backups.":
    "No backup repositories. Add one in Backups.",
  "Atividade recente": "Recent activity",
  "Cada ação tem o comando de CLI equivalente para os agentes":
    "Every action has the equivalent CLI command for agents",
  "Nenhuma ação registrada ainda.": "No actions recorded yet.",
  // Indicadores de exemplo (mock), traduzidos com t(s.label)
  "Store LFS local": "Local LFS store",
  "Google Drive": "Google Drive",

  // Projetos
  "Sem backup": "No backup",
  "Nunca rodou": "Never run",
  "Backup ok": "Backup OK",
  "Backup falhou": "Backup failed",
  "Carregando os projetos…": "Loading projects…",
  "Nenhum projeto ainda": "No projects yet",
  "Registre a pasta de um repositório Git ou de um projeto Unreal pelo assistente ou pela CLI:":
    "Register the folder of a Git repository or an Unreal project with the wizard or the CLI:",
  "Repositório Git + LFS": "Git + LFS repository",
  "1 projeto": "1 project",
  "{n} projetos": "{n} projects",
  "Buscar projeto": "Search projects",
  "Buscar por nome, id, pasta, remoto ou backend": "Search by name, id, folder, remote or backend",
  Pasta: "Folder",
  "branch {name}": "branch {name}",
  "Nenhum projeto com “{q}”.": "No projects matching “{q}”.",
  "{n} no total": "{n} in total",

  // Dados montados nas consultas (queries.ts)
  "Unreal (build local)": "Unreal (local build)",
  "sem remoto Git": "no Git remote",
  "Não configurado": "Not configured",
  "backend fora do cadastro": "backend not registered",
  "aplique na aba LFS do projeto": "apply it in the project's LFS tab",
  "LFS aplicado": "LFS applied",
  Registrado: "Registered",
  "ontem {time}": "yesterday {time}",
  Erro: "Error",
  Info: "Info",
  "Trocar de backend…": "Change backend…",
  "Backend LFS": "LFS backend",
  Indisponível: "Unavailable",
  "Não foi possível ler o estado do LFS (o git está instalado?).":
    "Could not read the LFS status (is git installed?).",
  "{n} objetos · {size}": "{n} objects · {size}",
  "a pasta não é um repositório Git": "the folder is not a Git repository",
  "sem .lfsconfig": "no .lfsconfig",
  Pendente: "Pending",
  "Escolher backend…": "Choose backend…",
  "URL não cadastrada": "URL not registered",
  ".lfsconfig com BOM": ".lfsconfig with BOM",
  "Em uso": "In use",
  "Fora do cadastro": "Not registered",
  "Ver backups do projeto…": "View project backups…",
  Backup: "Backup",
  "Crie um trabalho da camada 3 para este projeto na tela Backups.":
    "Create a layer 3 backup job for this project on the Backups screen.",
  "nenhum backup rodou ainda": "no backup has run yet",
  Aguardando: "Waiting",
  "Projeto {engine}": "{engine} project",
  "Sem remoto Git": "No Git remote",
  "Informe a URL do remoto ao registrar o projeto": "Enter the remote URL when registering the project",
  "{n} agendamentos ligados": "{n} schedules on",
  "1 agendamento ligado": "1 schedule on",

  // Configurações
  Aplicativo: "Application",
  "Carregando os ajustes…": "Loading settings…",
  "Salvar ajuste": "Save setting",
  "Não salvou": "Not saved",
  "Trocar a pasta de dados": "Change the data folder",
  "Nova pasta de dados do AxChemy": "New AxChemy data folder",
  "Trocar a pasta de dados?": "Change the data folder?",
  "O app reinicia usando a pasta:": "The app restarts using the folder:",
  "Nada é copiado nem apagado: projetos, backends e backups cadastrados na pasta atual continuam lá, e você pode voltar a ela depois.":
    "Nothing is copied or deleted: projects, backends and backups registered in the current folder stay there, and you can switch back to it later.",
  "Trocar e reiniciar": "Change and restart",
  "Pasta recusada": "Folder rejected",
  "Só no app": "Only in the app",
  "No navegador a tela é só exemplo.": "In the browser this screen is only an example.",
  "O registro de hoje ainda está vazio": "Today's log is still empty",
  "Registro de hoje copiado": "Today's log copied",
  "As últimas 400 linhas.": "The last 400 lines.",
  "Não foi possível copiar": "Could not copy",
  "Escolher o axp.exe": "Choose axp.exe",
  "axp.exe que as tarefas agendadas vão chamar": "axp.exe that scheduled tasks will run",
  "Caminho do axp.exe salvo": "axp.exe path saved",
  "Pasta de dados": "Data folder",
  "build de desenvolvimento": "development build",
  "Configuração, banco local e histórico. Trocar de pasta não move nem apaga nada: o app passa a usar a nova pasta e reinicia.":
    "Configuration, local database and history. Changing the folder does not move or delete anything: the app starts using the new folder and restarts.",
  "A pasta veio de --home / AXP_HOME; tire a variável para escolher outra":
    "The folder comes from --home / AXP_HOME; remove the variable to choose another one",
  "Reiniciando…": "Restarting…",
  "Trocar pasta…": "Change folder…",
  pasta: "folder",
  "Senhas (repositórios Restic)": "Passwords (Restic repositories)",
  "Cofre das senhas salvo": "Password vault saved",
  automático: "automatic",
  "Em uso:": "In use:",
  "Trocar o cofre não copia as senhas já gravadas; informe-as de novo em Backups.":
    "Changing the vault does not copy passwords already saved; enter them again in Backups.",
  Agendador: "Scheduler",
  "Agendador salvo": "Scheduler saved",
  "Trocar o agendador não move as tarefas já criadas: salve cada agendamento de novo em Agendamentos.":
    "Changing the scheduler does not move tasks already created: save each schedule again in Schedules.",
  "axp.exe das tarefas agendadas": "axp.exe for scheduled tasks",
  "Não achei:": "Not found:",
  "Sem ele as tarefas agendadas não rodam. Escolha o axp.exe: ele fica na mesma pasta do aplicativo AxChemy.":
    "Without it, scheduled tasks do not run. Choose axp.exe: it is in the same folder as the AxChemy application.",
  Escolhido: "Chosen",
  "Detectado automaticamente": "Detected automatically",
  "Detecção automática acharia:": "Automatic detection would find:",
  "Escolher arquivo…": "Choose file…",
  "Voltou à detecção automática": "Back to automatic detection",
  Detectar: "Detect",
  "caminho do axp.exe": "path to axp.exe",
  "Logs e depuração": "Logs and debugging",
  "Toda operação demorada (migrar LFS, verificar, sincronizar, restaurar, backup) aparece no painel Atividade, no canto da tela, com a fase, o progresso e o log ao vivo, e grava um arquivo de log com cada comando git, restic e rclone que rodou.":
    "Every long operation (LFS migration, check, sync, restore, backup) appears in the Activity panel in the corner of the screen, with its phase, progress and live log, and writes a log file with every git, restic and rclone command it ran.",
  "Além disso, o app guarda um registro por dia de tudo o que foi feito.":
    "The app also keeps a daily log of everything it did.",
  "Senhas e tokens nunca vão para os logs.": "Passwords and tokens never go into the logs.",
  "Pasta dos logs": "Logs folder",
  "Modo de depuração ligado": "Debug mode on",
  "Modo de depuração desligado": "Debug mode off",
  "Modo de depuração": "Debug mode",
  "O log passa a trazer a saída inteira de cada comando e o rastreio do Git (GIT_TRACE). Ligue para investigar um problema; os arquivos ficam bem maiores.":
    "The log then includes the full output of every command and the Git trace (GIT_TRACE). Turn it on to investigate a problem; the files get much larger.",
  "Não foi possível abrir": "Could not open",
  "Abrir a pasta dos logs": "Open the logs folder",
  "Copiar o registro de hoje": "Copy today's log",
  "O registro do dia ({file}) anota cada ação feita no app, o tempo, os erros e as falhas da tela. Para pedir ajuda, copie e cole na conversa.":
    "The daily log ({file}) records every action taken in the app, its timing, errors and screen failures. To ask for help, copy it and paste it into the conversation.",
  "app_AAAA-MM-DD.log": "app_YYYY-MM-DD.log",
  comando: "command",
  "arquivo.log": "file.log",

  // Configurações: rótulos em constantes de data/settings.ts (traduzidos com t(...))
  "definida por --home / AXP_HOME": "set by --home / AXP_HOME",
  "escolhida por você": "chosen by you",
  "padrão do Windows (%APPDATA%\\AxChemy)": "Windows default (%APPDATA%\\AxChemy)",
  "definida pelo código": "set by the code",
  "Gerenciador de Credenciais do Windows": "Windows Credential Manager",
  "Recomendado: a senha fica protegida pela sua conta do Windows.":
    "Recommended: the password is protected by your Windows account.",
  "Arquivo secrets.json na pasta de dados": "secrets.json file in the data folder",
  "Texto simples; só para testes ou uma pasta que você protege.":
    "Plain text; only for testing or a folder you protect.",
  "Agendador de Tarefas do Windows": "Windows Task Scheduler",
  "As tarefas rodam sozinhas, com o app fechado, na pasta \\AxChemy\\.":
    "Tasks run on their own, with the app closed, in the \\AxChemy\\ folder.",
  "Só arquivos (pasta de tarefas)": "Files only (tasks folder)",
  "Para testes: grava o XML das tarefas na pasta de dados e nada roda sozinho.":
    "For testing: writes the task XML to the data folder and nothing runs on its own.",
};
