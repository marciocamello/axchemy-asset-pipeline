/** Textos em inglês: newProject (chave = texto em português, spec 010). */
export const newProject: Record<string, string> = {
  // Passos do assistente (data/mock.ts wizardSteps; traduzidos na hora de desenhar)
  "Origem": "Source",
  "Pasta do projeto Unreal": "Unreal project folder",
  "Código": "Code",
  "Id, nome e remoto Git": "ID, name and Git remote",
  "Backend LFS": "LFS backend",
  "Onde ficam os binários": "Where the binaries live",
  "Regras": "Rules",
  "Modelo de .gitattributes": ".gitattributes template",
  "Backup": "Backup",
  "Repositório Restic e agenda": "Restic repository and schedule",
  "Revisão": "Review",
  "Conferir e criar": "Check and create",
  // Passos ainda não implementados (pendingSteps; traduzidos na hora de desenhar)
  "Regras de armazenamento": "Storage rules",
  "O modelo Unreal 5 padrão gera o .gitattributes e o .gitignore. A gravação das regras fica para uma próxima spec.":
    "The default Unreal 5 template generates the .gitattributes and .gitignore. Writing the rules is left for a future spec.",
  "Os trabalhos de backup (camadas 2 e 3) são criados depois do registro, na tela Backups.":
    "Backup jobs (layers 2 and 3) are created after registration, on the Backups screen.",
  "Na tela Backups, depois do registro": "On the Backups screen, after registration",
  "{nota} · pode avançar": "{nota} · you can continue",
  "Disponível na spec {spec}": "Available in spec {spec}",
  "Numa próxima spec": "In a future spec",

  // Página e navegação
  "Projetos": "Projects",
  "Novo projeto": "New project",
  "Passo {n} de {total}": "Step {n} of {total}",
  "Descartar o que preencheu?": "Discard what you filled in?",
  "Cancelar": "Cancel",
  "Voltar": "Back",
  "Continuar para {etapa}": "Continue to {etapa}",
  "Criando…": "Creating…",
  "Aplicando backend…": "Applying backend…",
  "Criar projeto": "Create project",
  "Concluído": "Done",

  // O que falta para avançar
  "ler a pasta do projeto (Escolher pasta… ou Ler pasta)":
    "read the project folder (Choose folder… or Read folder)",
  "escolher uma pasta ainda não registrada": "choose a folder that is not registered yet",
  "id válido": "valid ID",
  "URL do remoto válida (ou em branco)": "valid remote URL (or blank)",
  "branch": "branch",
  "escolher um backend ou “Registrar sem trocar o backend agora”":
    "choose a backend or “Register without changing the backend now”",
  "nome de repositório válido": "valid repository name",

  // Criação
  "Criar projeto (só no app)": "Create project (app only)",
  "Projeto '{id}' registrado": "Project '{id}' registered",
  "Projeto criado; o .lfsconfig não foi trocado": "Project created; .lfsconfig was not changed",
  "{n} objetos não estão na pasta nem no destino. Veja a lista e decida na aba LFS do projeto.":
    "{n} objects are neither in the folder nor at the destination. See the list and decide in the project's LFS tab.",
  "{n} objetos migrados para '{backend}'": "{n} objects migrated to '{backend}'",
  "Backend '{backend}' aplicado": "Backend '{backend}' applied",
  "Projeto criado, mas o backend não foi aplicado": "Project created, but the backend was not applied",
  "{erro} Tente de novo na aba LFS do projeto.": "{erro} Try again in the project's LFS tab.",
  "Não foi possível criar o projeto": "Could not create the project",

  // Passo Origem
  "De onde vem o projeto?": "Where does the project come from?",
  "Escolha a pasta do projeto: a raiz de qualquer repositório Git, ou a pasta de um projeto Unreal (a que tem o arquivo .uproject). O app lê o remoto e a branch do Git e, no Unreal, o .uproject. Nada é alterado na pasta.":
    "Choose the project folder: the root of any Git repository, or an Unreal project folder (the one with the .uproject file). The app reads the Git remote and branch and, for Unreal, the .uproject. Nothing in the folder is changed.",
  "Projeto Unreal": "Unreal project",
  "Repositório Git (genérico)": "Git repository (generic)",
  "Pasta do projeto": "Project folder",
  "Cole o caminho e tecle Enter, ou use Escolher pasta…":
    "Paste the path and press Enter, or use Choose folder…",
  "Ler pasta": "Read folder",
  "Escolher pasta…": "Choose folder…",
  "Projeto": "Project",
  "Arquivo": "File",
  "Repositório com remoto {remoto}. Preenchido no próximo passo.":
    "Repository with remote {remoto}. Filled in on the next step.",
  "Repositório com remoto {remoto} (checkout atual: {branch}). Preenchido no próximo passo.":
    "Repository with remote {remoto} (current checkout: {branch}). Filled in on the next step.",
  "Repositório com remoto {remoto} (checkout atual: {branch}; branch principal do remoto: {principal}). Preenchido no próximo passo.":
    "Repository with remote {remoto} (current checkout: {branch}; remote's main branch: {principal}). Filled in on the next step.",
  "Repositório Git sem remoto origin: informe a URL no próximo passo, se quiser.":
    "Git repository without an origin remote: enter the URL on the next step if you want.",
  "A pasta ainda não é um repositório Git. Tudo bem: o registro não depende disso.":
    "The folder is not a Git repository yet. That's fine: registration doesn't depend on it.",
  "Esta pasta já está registrada no projeto {projeto}.":
    "This folder is already registered as project {projeto}.",

  // Passo Código
  "Como o projeto se chama e onde fica o código?": "What is the project called and where does the code live?",
  "O código vai para o remoto Git que você quiser: GitHub, GitLab, Forgejo/Gitea, Azure DevOps, Bitbucket, um servidor próprio ou uma pasta. Os arquivos grandes vão para o backend LFS do próximo passo.":
    "The code goes to any Git remote you like: GitHub, GitLab, Forgejo/Gitea, Azure DevOps, Bitbucket, your own server or a folder. Large files go to the LFS backend in the next step.",
  "Id": "ID",
  "meu-jogo": "my-game",
  "Curto e permanente; usado na CLI ({comando}).": "Short and permanent; used in the CLI ({comando}).",
  "Use minúsculas, dígitos e “-”, começando por letra (até 40). Ex.: meu-jogo":
    "Use lowercase letters, digits and “-”, starting with a letter (up to 40). E.g.: my-game",
  "Nome de exibição": "Display name",
  "Meu Jogo": "My Game",
  "Só para exibir no app. Em branco, usa o nome do .uproject ou da pasta.":
    "Only shown in the app. If blank, the .uproject or folder name is used.",
  "URL do remoto Git": "Git remote URL",
  "Lido do origin da pasta": "Read from the folder's origin",
  "Servidor: {servidor}": "Server: {servidor}",
  "vai ser gravado como {url}": "will be saved as {url}",
  "A URL de clone (HTTPS ou SSH) que o servidor mostra no botão Clone. Pode ficar em branco por enquanto.":
    "The clone URL (HTTPS or SSH) the server shows under the Clone button. Can stay blank for now.",
  "Branch principal": "Main branch",
  "A branch principal do remoto (main, master…), não a do checkout de agora. A pasta está agora em {branch}; isso não muda nada.":
    "The remote's main branch (main, master…), not the one currently checked out. The folder is on {branch} right now; that changes nothing.",
  "A branch principal do remoto (main, master, develop…).": "The remote's main branch (main, master, develop…).",
  "Informe a branch (ex.: main).": "Enter the branch (e.g.: main).",
  "Crie um repositório vazio no seu servidor Git (sem README) e copie a URL do botão {clone}.":
    "Create an empty repository on your Git server (no README) and copy the URL from the {clone} button.",
  "{https} é o mais simples no Windows. Com {ssh}, a chave precisa estar cadastrada no servidor.":
    "{https} is the simplest on Windows. With {ssh}, the key must be registered on the server.",
  "https://servidor/time/jogo.git: pede usuário e token na primeira vez e o gerenciador de credenciais do Git guarda.":
    "https://server/team/game.git: asks for a username and token the first time, and Git's credential manager stores them.",
  "git@servidor:time/jogo.git: usa sua chave SSH, cadastrada no servidor.":
    "git@server:team/game.git: uses your SSH key, registered on the server.",
  "Nunca cole senha ou token dentro da URL: o Git pede na primeira vez e guarda no gerenciador de credenciais do Windows.":
    "Never paste a password or token into the URL: Git asks the first time and stores it in the Windows credential manager.",
  "Se a pasta já tem um {origin}, o app preenche sozinho. O formato antigo {dononome} ainda é aceito e vira o endereço do GitHub.":
    "If the folder already has an {origin}, the app fills it in. The old {dononome} format is still accepted and becomes the GitHub address.",
  "dono/nome": "owner/name",

  // Passo Backend LFS
  "Onde ficam os binários?": "Where do the binaries live?",
  "Escolha o backend LFS deste projeto. Cada projeto ganha o próprio repositório dentro do backend (ex.: X:\\LFSStore\\MeuJogo.git); dois projetos nunca dividem um repositório. Dá para trocar depois na aba LFS do projeto.":
    "Choose this project's LFS backend. Each project gets its own repository inside the backend (e.g.: X:\\LFSStore\\MeuJogo.git); two projects never share a repository. You can change it later in the project's LFS tab.",
  "{n} projeto(s) já usam": "{n} project(s) already use it",
  "Cadastro antigo de um repositório só, já usado por {projeto}.":
    "Old single-repository entry, already used by {projeto}.",
  "Registrar sem trocar o backend agora": "Register without changing the backend now",
  "Não mexe no .lfsconfig: se a pasta já aponta para algum LFS (ex.: GitHub), continua igual. Você aplica um backend depois, na aba LFS do projeto.":
    "Leaves .lfsconfig alone: if the folder already points to some LFS (e.g.: GitHub), it stays the same. You can apply a backend later in the project's LFS tab.",
  "+ Novo backend": "+ New backend",
  "O cadastro abre aqui mesmo; o que você preencheu no assistente continua, e o backend novo já volta escolhido.":
    "The form opens right here; what you filled in the wizard is kept, and the new backend comes back already selected.",
  "Repositório deste projeto no backend": "This project's repository on the backend",
  "MeuJogo": "MyGame",
  "Sugerido a partir do nome do projeto. Só letras, dígitos, '.', '_' e '-'.":
    "Suggested from the project name. Only letters, digits, '.', '_' and '-'.",
  "lfs.url deste projeto:": "This project's lfs.url:",
  "Usar só os arquivos desta pasta (não baixar da origem)":
    "Use only the files in this folder (don't download from the source)",
  "Marque se o LFS atual está inacessível (ex.: cota do GitHub estourada). O app envia o que está em .git\\lfs\\objects, confere e, se faltar algum objeto, mostra a lista e não troca o .lfsconfig sem você confirmar. Se tudo já estiver na pasta, a origem nem é consultada, marcado ou não.":
    "Check this if the current LFS is unreachable (e.g.: GitHub quota exceeded). The app uploads what is in .git\\lfs\\objects, verifies it and, if any object is missing, shows the list and doesn't change .lfsconfig without your confirmation. If everything is already in the folder, the source isn't even queried, checked or not.",
  "O que será feito": "What will be done",
  "Mesmo comando que um agente rodaria": "Same command an agent would run",
  "# grava lfs.url = {url} no .lfsconfig depois de copiar e conferir os objetos":
    "# writes lfs.url = {url} to .lfsconfig after copying and verifying the objects",
  "# sem troca de backend: o .lfsconfig fica como está": "# no backend change: .lfsconfig stays as it is",
  "# escolha um backend ou 'Registrar sem trocar o backend agora'":
    "# choose a backend or 'Register without changing the backend now'",
  "Use letras, dígitos, '.', '_' e '-' (ex.: MeuJogo).": "Use letters, digits, '.', '_' and '-' (e.g. MyGame).",
  "Esse repositório já é do projeto '{owner}'. Escolha outro nome.":
    "That repository already belongs to project '{owner}'. Choose another name.",

  // Passo Revisão
  "Nome": "Name",
  "Pasta": "Folder",
  "Engine": "Engine",
  "Remoto Git": "Git remote",
  "nenhum por enquanto": "none for now",
  "Branch": "Branch",
  "só arquivos da pasta": "folder files only",
  "sem troca agora (o .lfsconfig fica como está)": "no change for now (.lfsconfig stays as it is)",
  "configure depois, na tela Backups": "set up later, on the Backups screen",
  "Nada é gravado até você clicar em Criar projeto. Depois do registro, o app escreve o .lfsconfig na pasta do projeto (e migra objetos, se já houver em outro backend).":
    "Nothing is saved until you click Create project. After registration, the app writes .lfsconfig in the project folder (and migrates objects if some already exist in another backend).",
  "Nada é gravado até você clicar em Criar projeto. O registro não altera nenhum arquivo da pasta do projeto.":
    "Nothing is saved until you click Create project. Registration doesn't change any file in the project folder.",
};
