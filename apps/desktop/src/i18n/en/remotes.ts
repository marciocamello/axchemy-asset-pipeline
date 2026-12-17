/** Textos em inglês: remotes (chave = texto em português, spec 010). */
export const remotes: Record<string, string> = {
  /* ---------- data/remotes.ts: tipos, campos e dicas (constantes, traduzidas ao desenhar) ---------- */
  "Token autorizado pelo navegador; client OAuth próprio recomendado":
    "Token authorized in the browser; your own OAuth client recommended",
  "Recomendado: do seu client OAuth no Google Cloud (passo a passo abaixo). Em branco, usa o cliente compartilhado do rclone, bem mais lento":
    "Recommended: from your own OAuth client on Google Cloud (step-by-step below). Left blank, rclone's shared client is used, which is much slower",
  "Vem junto com o Client ID; preencha os dois ou nenhum":
    "Comes with the Client ID; fill in both or neither",
  Escopo: "Scope",
  "drive: vê todo o Drive. drive.file: só o que o app criar. Padrão: drive":
    "drive: sees the whole Drive. drive.file: only what the app creates. Default: drive",
  "NAS, Storage Box ou qualquer servidor SSH": "NAS, Storage Box or any SSH server",
  "nas.exemplo.com": "nas.example.com",
  "Endereço do servidor SSH": "SSH server address",
  Porta: "Port",
  "Vazio usa 22. Algumas Storage Box usam 23": "Empty uses 22. Some Storage Boxes use 23",
  Usuário: "User",
  "Login no servidor": "Server login",
  Senha: "Password",
  "senha do servidor": "server password",
  "Cifrada pelo rclone no rclone.conf. Ou use a chave SSH":
    "Encrypted by rclone in rclone.conf. Or use the SSH key",
  "Chave SSH (arquivo)": "SSH key (file)",
  "Arquivo da chave privada; use no lugar da senha": "Private key file; use instead of the password",
  "AWS S3, Cloudflare R2, Backblaze B2 e outros compatíveis":
    "AWS S3, Cloudflare R2, Backblaze B2 and other compatible services",
  Provedor: "Provider",
  "Quem guarda os dados": "Who stores the data",
  "Gerada no painel do provedor": "Generated in the provider's dashboard",
  "chave secreta": "secret key",
  "Aparece uma vez só, ao criar a chave": "Shown only once, when the key is created",
  "https://s3.exemplo.com": "https://s3.example.com",
  "Vazio na AWS. R2: https://<conta>.r2.cloudflarestorage.com":
    "Empty on AWS. R2: https://<account>.r2.cloudflarestorage.com",
  Região: "Region",
  "auto no R2; vazio usa o padrão do provedor": "auto on R2; empty uses the provider's default",
  "Pasta local": "Local folder",
  "Pasta neste PC ou num disco externo (alias do rclone)":
    "Folder on this PC or on an external drive (rclone alias)",
  Pasta: "Folder",
  "Caminho completo da pasta": "Full folder path",
  "OK · pasta nova": "OK · new folder",
  Credencial: "Credentials",
  "Fora do ar": "Unreachable",
  Erro: "Error",

  /* ---------- data/remotes.ts: pílulas e alertas ---------- */
  "Token sem data": "Token without date",
  "Token OK": "Token OK",
  "Token vencido": "Token expired",
  "Não autorizado": "Not authorized",
  "Não testado": "Not tested",
  Reautorizar: "Reauthorize",
  "O token do remote {name} venceu.": "The token for remote {name} has expired.",
  "Cópias para ele ficam paradas até uma nova autorização no navegador (client OAuth em modo Teste: 7 dias).":
    "Copies to it are paused until it is authorized again in the browser (OAuth client in Testing mode: 7 days).",
  "O {message} no remote {name}.": "Remote {name}: {message}.",
  "O client OAuth está em modo Teste, então o Google pede nova autorização a cada 7 dias. Depois disso as cópias param.":
    "The OAuth client is in Testing mode, so Google asks for a new authorization every 7 days. After that, copies stop.",
  "O remote {name} ainda não foi autorizado.": "Remote {name} has not been authorized yet.",
  "Autorize no navegador para o app poder copiar para o Google Drive.":
    "Authorize it in the browser so the app can copy to Google Drive.",
  Autorizar: "Authorize",
  "Não sei quando o token do remote {name} vence.":
    "Unknown expiry for the token of remote {name}.",
  "Ele foi autorizado fora do app. Reautorize pelo app para o prazo de 7 dias ser acompanhado.":
    "It was authorized outside the app. Reauthorize from the app so the 7-day window is tracked.",

  /* ---------- pages/Remotes.tsx ---------- */
  "Carregando os remotes…": "Loading remotes…",
  "Transporte · rclone": "Transport · rclone",
  Fechar: "Close",
  "+ Novo remote": "+ New remote",
  "O que é um remote": "What is a remote",
  "Um remote é um destino do rclone para onde o app copia os backups: Google Drive, um servidor SFTP ou NAS, um bucket S3 (AWS, R2, B2) ou uma pasta num disco.":
    "A remote is an rclone destination where the app copies backups: Google Drive, an SFTP server or NAS, an S3 bucket (AWS, R2, B2) or a folder on a drive.",
  "Clique em Novo remote e escolha o tipo.": "Click New remote and choose the type.",
  "Preencha os campos; cada um traz um exemplo e uma dica.":
    "Fill in the fields; each one comes with an example and a hint.",
  "Cadastre e clique em {test}. No Google Drive, autorize no navegador antes.":
    "Add it and click {test}. For Google Drive, authorize in the browser first.",
  "Testar conexão": "Test connection",
  "Senhas e chaves ficam no {conf} da pasta de dados do app, nunca dentro do projeto. Remover um remote tira só a entrada dele; nada é apagado no destino.":
    "Passwords and keys live in the {conf} in the app's data folder, never inside the project. Removing a remote only removes its entry; nothing is deleted at the destination.",
  "Nenhum remote ainda.": "No remotes yet.",
  "Escolha o tipo no formulário ao lado, preencha e clique em Cadastrar. Depois teste a conexão.":
    "Choose the type in the form alongside, fill it in and click Add. Then test the connection.",
  "O app lê e escreve o mesmo rclone.conf da linha de comando. Senhas SFTP ficam cifradas pelo rclone; segredos nunca aparecem na tela nem no histórico.":
    "The app reads and writes the same rclone.conf as the command line. SFTP passwords are encrypted by rclone; secrets never appear on screen or in the history.",
  "rclone não encontrado": "rclone not found",
  "verificando o rclone…": "checking rclone…",
  "o padrão do rclone (o mesmo da linha de comando)": "rclone's default (same as the command line)",
  "O app precisa do rclone para falar com os remotes.": "The app needs rclone to talk to remotes.",
  "Instale pelo terminal (PowerShell) com:": "Install it from the terminal (PowerShell) with:",
  "Depois feche e abra o terminal, ou o app, e verifique de novo.":
    "Then close and reopen the terminal, or the app, and check again.",
  "Verificando…": "Checking…",
  "Verificar de novo": "Check again",
  "O teste do remote não terminou": "The remote test did not finish",
  "Autorizar no navegador": "Authorize in browser",
  "Abrindo o navegador": "Opening the browser",
  "Entre na conta Google e permita o acesso. O app espera até 5 minutos.":
    "Sign in to your Google account and allow access. The app waits up to 5 minutes.",
  "Token gravado": "Token saved",
  "A autorização não foi concluída": "Authorization was not completed",
  "Remover remote": "Remove remote",
  "'{name}' tirado do rclone.conf": "'{name}' removed from rclone.conf",
  "Nada foi apagado no destino.": "Nothing was deleted at the destination.",
  "Não foi possível remover": "Could not remove",
  "Testando…": "Testing…",
  "Esperando o navegador…": "Waiting for the browser…",
  "Reautorizar no navegador": "Reauthorize in browser",
  "Token vencido.": "Token expired.",
  "Cópias para este remote ficam paradas até reautorizar no navegador.":
    "Copies to this remote are paused until you reauthorize in the browser.",
  "O client OAuth está em {mode}, e o Google invalida o token a cada 7 dias. O app avisa 2 dias antes e recusa cópias com o token vencido em vez de deixá-las falhar. Publicar o app OAuth em produção acaba com isso.":
    "The OAuth client is in {mode}, and Google invalidates the token every 7 days. The app warns you 2 days ahead and refuses copies with an expired token instead of letting them fail. Publishing the OAuth app to production ends this.",
  "modo Teste": "Testing mode",
  "Agora: {message}.": "Now: {message}.",
  "Linha de comando": "Command line",
  "Remover tira só a entrada do rclone.conf. Nada é apagado no destino.":
    "Removing only takes out the rclone.conf entry. Nothing is deleted at the destination.",
  "Remover o remote {name}?": "Remove remote {name}?",
  "Tira a entrada do rclone.conf. Nada é apagado no destino; para usar de novo, cadastre e autorize outra vez.":
    "Removes the entry from rclone.conf. Nothing is deleted at the destination; to use it again, add and authorize it again.",
  Remover: "Remove",
  "Removendo…": "Removing…",
  "Remover do rclone.conf": "Remove from rclone.conf",
  "Consultando…": "Querying…",
  Atualizar: "Refresh",
  Espaço: "Space",
  "{used} de {total}": "{used} of {total}",
  "consultando…": "querying…",
  "Upload em 24 h": "Upload in 24 h",
  "de {cap}": "of {cap}",
  "sem teto": "no cap",
  "Último teste": "Last test",
  nunca: "never",
  "vence {date}": "expires {date}",

  /* ---------- components/remotes/RemoteForm.tsx ---------- */
  "{fill}, ou deixe os dois em branco.": "{fill}, or leave both blank.",
  "Preencha o Client ID e o Client secret juntos": "Fill in the Client ID and Client secret together",
  "{shared} funciona sem configurar nada, mas é bem mais lento por causa dos limites do Google. Recomendado: criar o seu client OAuth (grátis, uns 5 minutos).":
    "{shared} works without any setup, but is much slower because of Google's limits. Recommended: create your own OAuth client (free, about 5 minutes).",
  "Cliente compartilhado do rclone:": "rclone's shared client:",
  "Ver o passo a passo": "See the step-by-step",
  "Como criar o client do Google": "How to create the Google client",
  "O app usa um {term} seu, criado de graça no Google Cloud. Assim o Drive não divide limites com outros usuários do rclone, e as cópias ficam mais rápidas.":
    "The app uses your own {term}, created for free on Google Cloud. That way Drive does not share limits with other rclone users, and copies are faster.",
  "Par Client ID + Client secret que identifica o app junto ao Google":
    "Client ID + Client secret pair that identifies the app to Google",
  "client OAuth": "OAuth client",
  "Abra o {console} (console.cloud.google.com) e crie um projeto (ex.: {example}).":
    "Open the {console} (console.cloud.google.com) and create a project (e.g. {example}).",
  "Em {menu}, ative a {api}.": "In {menu}, enable the {api}.",
  "APIs e serviços → Biblioteca": "APIs & Services → Library",
  "Em {screen}, escolha o tipo {external} e adicione o seu e-mail como {tester}.":
    "In {screen}, choose the {external} type and add your email as a {tester}.",
  "Tela de consentimento OAuth": "OAuth consent screen",
  Externo: "External",
  "usuário de teste": "test user",
  "Em {menu}, escolha o tipo {type}.": "In {menu}, choose the {type} type.",
  "Credenciais → Criar credenciais → ID do cliente OAuth":
    "Credentials → Create credentials → OAuth client ID",
  "App para computador": "Desktop app",
  "Copie o {id} e o {secret} para os campos acima, cadastre e clique em {authorize}.":
    "Copy the {id} and the {secret} into the fields above, add the remote and click {authorize}.",
  "Modo Teste:": "Testing mode:",
  "enquanto o app OAuth não for publicado, o Google faz o token expirar em 7 dias. Deixe marcada a opção de modo Teste para o app avisar antes; quando vencer, reautorize. Para acabar com isso, publique o app OAuth na tela de consentimento.":
    "until the OAuth app is published, Google makes the token expire in 7 days. Keep the Testing mode option checked so the app warns you beforehand; when it expires, reauthorize. To end this, publish the OAuth app on the consent screen.",
  "Sem client próprio (campos em branco), o rclone usa o cliente compartilhado dele: funciona na hora, mas é bem mais lento porque os limites do Google são divididos entre todos os usuários do rclone. Dá para preencher depois, editando o remote, e reautorizar.":
    "Without your own client (fields left blank), rclone uses its shared client: it works right away, but is much slower because Google's limits are shared among all rclone users. You can fill them in later by editing the remote, then reauthorize.",
  "Salvar remote": "Save remote",
  "Cadastrar remote": "Add remote",
  "Remote '{name}' salvo": "Remote '{name}' saved",
  "Não foi possível salvar": "Could not save",
  "Remote '{name}' cadastrado": "Remote '{name}' added",
  "Agora autorize no navegador.": "Now authorize it in the browser.",
  "Não foi possível cadastrar o remote": "Could not add the remote",
  "Escolher no disco": "Choose on disk",
  "nome válido": "valid name",
  "transferências de 1 a 32": "transfers from 1 to 32",
  "Novo remote": "New remote",
  Tipo: "Type",
  "Nome no rclone.conf": "Name in rclone.conf",
  "ex.: gdrive, nas, backup-s3": "e.g. gdrive, nas, backup-s3",
  "Nome curto usado nos comandos: nome:pasta": "Short name used in commands: name:folder",
  "Até 40 caracteres: letras, números, - _ . (começa com letra ou número)":
    "Up to 40 characters: letters, digits, - _ . (starts with a letter or digit)",
  "Remote do tipo {type}: o app ajusta pasta raiz e limites; os campos do rclone se editam com {cmd}.":
    "Remote of type {type}: the app adjusts the root folder and limits; rclone fields are edited with {cmd}.",
  "Escolha…": "Choose…",
  "Padrão do rclone": "rclone default",
  "já definido · em branco mantém": "already set · leave blank to keep",
  Escolher: "Choose",
  "Pasta raiz e limites": "Root folder and limits",
  "Bucket e pasta": "Bucket and folder",
  "Pasta raiz": "Root folder",
  "meu-bucket/AxChemyBackups": "my-bucket/AxChemyBackups",
  "Bucket, depois a pasta onde o app grava": "Bucket, then the folder the app writes to",
  "Onde o app grava dentro do remote. Vazio usa a raiz":
    "Where the app writes inside the remote. Empty uses the root",
  "Transferências paralelas": "Parallel transfers",
  "Quantos arquivos sobem ao mesmo tempo (1 a 32). 4 serve bem":
    "How many files upload at once (1 to 32). 4 works well",
  "Use um número de 1 a 32": "Use a number from 1 to 32",
  "Limite de banda": "Bandwidth limit",
  "{off} sem limite, {m5} = 5 MB/s. Por horário: {sched} = 5 MB/s a partir das 8h, sem limite a partir das 23h":
    "{off} no limit, {m5} = 5 MB/s. By time of day: {sched} = 5 MB/s from 8 AM, no limit from 11 PM",
  "Teto de envio por dia": "Daily upload cap",
  "Máximo enviado em 24 h. O Drive aceita ~750G por dia; use 700G":
    "Maximum uploaded in 24 h. Drive accepts ~750G per day; use 700G",
  "Máximo enviado em 24 h: off ou ex.: 500G": "Maximum uploaded in 24 h: off or e.g. 500G",
  "Client OAuth em modo Teste (o Google invalida o token a cada 7 dias)":
    "OAuth client in Testing mode (Google invalidates the token every 7 days)",
  "Só {copy}, nunca {sync} (nada é apagado no destino)":
    "Only {copy}, never {sync} (nothing is deleted at the destination)",
  "Salvando…": "Saving…",
  Salvar: "Save",
  Cadastrar: "Add",
  Cancelar: "Cancel",

  /* ---------- data/schedules.ts: dias, ações e estados ---------- */
  seg: "Mon",
  ter: "Tue",
  qua: "Wed",
  qui: "Thu",
  sex: "Fri",
  sáb: "Sat",
  dom: "Sun",
  "Rodar um trabalho de backup": "Run a backup job",
  "Verificar um repositório": "Check a repository",
  "Teste de restauração": "Restore test",
  "Copiar uma pasta para um remote": "Copy a folder to a remote",
  desligado: "off",
  Desligado: "Off",
  "Tarefa ausente": "Task missing",
  Aguardando: "Waiting",
  Falhou: "Failed",
  "nunca rodou": "never ran",
  "pelo agendador": "by the scheduler",
  manual: "manual",
  "A tarefa do agendamento {id} não está no agendador.":
    "The task for schedule {id} is not in the scheduler.",
  "A última execução agendada de {action} falhou.": "The last scheduled run of {action} failed.",
  "Salve o agendamento de novo para gravar a tarefa.": "Save the schedule again to write the task.",
  "Abrir agendamentos": "Open schedules",

  /* ---------- pages/Schedules.tsx ---------- */
  Frequência: "Frequency",
  "Todo dia": "Every day",
  "Dias da semana": "Weekdays",
  Horário: "Time",
  Dias: "Days",
  "Executar assim que possível se o horário passou com o PC desligado":
    "Run as soon as possible if the time passed while the PC was off",
  "Só na tomada": "Only on AC power",
  "Só com rede": "Only with network",
  Trabalho: "Job",
  Repositório: "Repository",
  "Nada cadastrado: use “+ Novo trabalho de backup” logo abaixo.":
    "Nothing set up yet: use “+ New backup job” just below.",
  "Nada cadastrado: use “+ Novo remote” logo abaixo.":
    "Nothing set up yet: use “+ New remote” just below.",
  "Nada cadastrado: use “+ Novo repositório” logo abaixo.":
    "Nothing set up yet: use “+ New repository” just below.",
  "pasta de origem": "source folder",
  horário: "time",
  "dias da semana": "weekdays",
  "Criar agendamento": "Create schedule",
  "Agendamento '{id}' criado": "Schedule '{id}' created",
  "Não foi possível agendar": "Could not schedule",
  "Novo agendamento": "New schedule",
  "O que fazer": "What to do",
  "+ Novo trabalho de backup": "+ New backup job",
  "+ Novo repositório": "+ New repository",
  "Pasta de origem": "Source folder",
  "A pasta deste PC que vai ser copiada": "The folder on this PC to be copied",
  "Escolher pasta": "Choose folder",
  "Pasta para copiar": "Folder to copy",
  "Subpasta no remote": "Subfolder on the remote",
  "ex.: meujogo": "e.g. mygame",
  "Vazio usa a raiz do remote": "Empty uses the remote's root",
  "Agendando…": "Scheduling…",
  Agendar: "Schedule",
  Editar: "Edit",
  "Agendamento salvo": "Schedule saved",
  "{trigger} · tarefa {task} gravada": "{trigger} · task {task} written",
  "Não salvou": "Not saved",
  "Salvar agendamento": "Save schedule",
  "se perdido": "if missed",
  "na tomada": "on AC power",
  "com rede": "with network",
  "Executar este agendamento agora?": "Run this schedule now?",
  "Roda o trabalho na hora, sem esperar o horário. O progresso aparece no painel Atividade.":
    "Runs the job right away, without waiting for the scheduled time. Progress shows in the Activity panel.",
  Executar: "Run",
  "Executando…": "Running…",
  "Roda esta ação já, sem esperar o horário": "Runs this action now, without waiting for the scheduled time",
  "Executar agora": "Run now",
  "O agendamento não executou": "The schedule did not run",
  Desligar: "Turn off",
  Ligar: "Turn on",
  "'{id}' desligado": "'{id}' turned off",
  "'{id}' ligado": "'{id}' turned on",
  "Não mudou": "Not changed",
  "Remover este agendamento?": "Remove this schedule?",
  "Tira a tarefa do agendador do Windows. O trabalho de backup continua cadastrado.":
    "Removes the task from Windows Task Scheduler. The backup job stays set up.",
  "Tira o agendamento e a tarefa do agendador; o histórico fica":
    "Removes the schedule and its scheduler task; the history stays",
  "Remover agendamento": "Remove schedule",
  "'{id}' removido": "'{id}' removed",
  "Não removeu": "Not removed",
  Agendador: "Scheduler",
  Agendamentos: "Schedules",
  "+ Agendamento": "+ Schedule",
  'Agendador em modo "só arquivos": as tarefas ficam como XML em {location} e nada roda sozinho. Para rodar de verdade, escolha o Agendador do Windows em Configurações.':
    'Scheduler in "files only" mode: tasks are kept as XML in {location} and nothing runs on its own. To actually run them, choose Windows Task Scheduler in Settings.',
  "Abrir configurações": "Open settings",
  "Configure o caminho do axp: não achei {path}, e sem ele as tarefas não conseguem rodar.":
    "Set the axp path: {path} was not found, and without it tasks cannot run.",
  "Configurar o axp.exe": "Set up axp.exe",
  "O que é um agendamento": "What is a schedule",
  "Um agendamento roda sozinho uma ação (backup, verificação ou cópia) no horário que você escolher, mesmo com o app fechado.":
    "A schedule runs an action (backup, check or copy) on its own at the time you choose, even with the app closed.",
  "Crie antes o que vai rodar: um trabalho ou repositório em {backups}, ou um remote em {remotes}.":
    "First create what will run: a job or repository in {backups}, or a remote in {remotes}.",
  "Use “+ Agendamento”, escolha a ação, os dias e o horário.":
    "Use “+ Schedule”, choose the action, the days and the time.",
  "Neste PC quem dispara a tarefa é o Agendador de Tarefas do Windows. Se em {settings} você escolheu uma pasta de tarefas, elas só ficam gravadas lá e nada roda sozinho.":
    "On this PC, Windows Task Scheduler triggers the task. If you chose a tasks folder in {settings}, tasks are only written there and nothing runs on its own.",
  Configurações: "Settings",
  "Use “Executar agora” para testar sem esperar o horário. O resultado aparece em Execuções recentes.":
    "Use “Run now” to test without waiting for the scheduled time. The result shows in Recent runs.",
  "{n} ligados": "{n} on",
  "{n} no total": "{n} in total",
  "Próxima execução": "Next run",
  "nenhum agendamento ligado": "no schedule turned on",
  "Com falha": "Failing",
  "última execução de cada agendamento": "last run of each schedule",
  "As tarefas executam": "Tasks run",
  "com o id do agendamento, no horário marcado": "with the schedule id, at the scheduled time",
  Agendados: "Scheduled",
  Ação: "Action",
  Quando: "When",
  Próxima: "Next",
  "Última execução": "Last run",
  Ações: "Actions",
  "Nenhum agendamento. Use “+ Agendamento” para rodar backups, verificações e cópias sozinhos, mesmo com o app fechado.":
    "No schedules. Use “+ Schedule” to run backups, checks and copies on their own, even with the app closed.",
  "Execuções recentes": "Recent runs",
  "Nenhuma execução registrada ainda.": "No runs recorded yet.",
  agendador: "scheduler",
};
