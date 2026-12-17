/**
 * Apoio à tela Remotes (spec 004): catálogo dos tipos, rótulos dos campos, estados e exemplos
 * para a revisão visual no navegador. Nenhum formulário vem com caminho real preenchido.
 */
import type {
  Alert,
  NewRemote,
  RcloneInfo,
  RemoteKind,
  RemoteStatus,
  RemoteTestStatus,
  RemoteView,
  Status,
  TokenInfo,
} from "./schemas";
import { locale, t } from "@/i18n";

export type FieldInfo = {
  key: string;
  label: string;
  hint?: string;
  /** Exemplo genérico mostrado dentro do campo vazio. */
  placeholder?: string;
  secret?: boolean;
  required?: boolean;
  options?: string[];
};

export const REMOTE_KINDS: Record<
  Exclude<RemoteKind, "other">,
  { label: string; description: string; fields: FieldInfo[] }
> = {
  drive: {
    label: "Google Drive",
    description: "Token autorizado pelo navegador; client OAuth próprio recomendado",
    fields: [
      {
        key: "client_id",
        label: "Client ID",
        placeholder: "123456789-abc.apps.googleusercontent.com",
        hint: "Recomendado: do seu client OAuth no Google Cloud (passo a passo abaixo). Em branco, usa o cliente compartilhado do rclone, bem mais lento",
      },
      {
        key: "client_secret",
        label: "Client secret",
        secret: true,
        placeholder: "GOCSPX-…",
        hint: "Vem junto com o Client ID; preencha os dois ou nenhum",
      },
      {
        key: "scope",
        label: "Escopo",
        hint: "drive: vê todo o Drive. drive.file: só o que o app criar. Padrão: drive",
        options: ["drive", "drive.file"],
      },
    ],
  },
  sftp: {
    label: "SFTP",
    description: "NAS, Storage Box ou qualquer servidor SSH",
    fields: [
      {
        key: "host",
        label: "Host",
        required: true,
        placeholder: "nas.exemplo.com",
        hint: "Endereço do servidor SSH",
      },
      {
        key: "port",
        label: "Porta",
        placeholder: "22",
        hint: "Vazio usa 22. Algumas Storage Box usam 23",
      },
      {
        key: "user",
        label: "Usuário",
        required: true,
        placeholder: "backup",
        hint: "Login no servidor",
      },
      {
        key: "pass",
        label: "Senha",
        secret: true,
        placeholder: "senha do servidor",
        hint: "Cifrada pelo rclone no rclone.conf. Ou use a chave SSH",
      },
      {
        key: "key_file",
        label: "Chave SSH (arquivo)",
        placeholder: "%USERPROFILE%\\.ssh\\id_ed25519",
        hint: "Arquivo da chave privada; use no lugar da senha",
      },
    ],
  },
  s3: {
    label: "S3 / R2 / B2",
    description: "AWS S3, Cloudflare R2, Backblaze B2 e outros compatíveis",
    fields: [
      {
        key: "provider",
        label: "Provedor",
        required: true,
        hint: "Quem guarda os dados",
        options: ["AWS", "Cloudflare", "Backblaze", "Wasabi", "Minio", "Other"],
      },
      {
        key: "access_key_id",
        label: "Access key ID",
        required: true,
        placeholder: "AKIAXXXXXXXXXXXXXXXX",
        hint: "Gerada no painel do provedor",
      },
      {
        key: "secret_access_key",
        label: "Secret access key",
        required: true,
        secret: true,
        placeholder: "chave secreta",
        hint: "Aparece uma vez só, ao criar a chave",
      },
      {
        key: "endpoint",
        label: "Endpoint",
        placeholder: "https://s3.exemplo.com",
        hint: "Vazio na AWS. R2: https://<conta>.r2.cloudflarestorage.com",
      },
      {
        key: "region",
        label: "Região",
        placeholder: "us-east-1",
        hint: "auto no R2; vazio usa o padrão do provedor",
      },
    ],
  },
  local: {
    label: "Pasta local",
    description: "Pasta neste PC ou num disco externo (alias do rclone)",
    fields: [
      {
        key: "remote",
        label: "Pasta",
        required: true,
        placeholder: "X:\\Backups",
        hint: "Caminho completo da pasta",
      },
    ],
  },
};

export const KIND_ORDER = Object.keys(REMOTE_KINDS) as Exclude<RemoteKind, "other">[];

export function kindLabel(k: RemoteKind, rcloneType?: string): string {
  return k === "other" ? `rclone ${rcloneType ?? ""}`.trim() : t(REMOTE_KINDS[k].label);
}

export const REMOTE_TEST_PILL: Record<RemoteTestStatus, Status> = {
  ok: { label: "OK", tone: "ok" },
  ok_empty: { label: "OK · pasta nova", tone: "ok" },
  auth: { label: "Credencial", tone: "warn" },
  unreachable: { label: "Fora do ar", tone: "bad" },
  error: { label: "Erro", tone: "bad" },
};

/** Pílula do resultado de um teste, no idioma atual (os rótulos acima são as chaves). */
export function remoteTestPill(s: RemoteTestStatus): Status {
  const p = REMOTE_TEST_PILL[s];
  return { label: t(p.label), tone: p.tone };
}

export function tokenPill(tok: TokenInfo): Status | null {
  switch (tok.state) {
    case "not_tracked":
      return null;
    case "unknown":
      return { label: t("Token sem data"), tone: "warn" };
    case "ok":
      return { label: t("Token OK"), tone: "ok" };
    case "expiring":
      return {
        label: tok.message.charAt(0).toUpperCase() + tok.message.slice(1),
        tone: "warn",
      };
    case "expired":
      return { label: t("Token vencido"), tone: "bad" };
  }
}

/** Pílula da lista: token primeiro (é o que trava backup), depois o último teste. */
export function remotePill(r: RemoteView): Status {
  if (r.kind === "drive" && !r.secrets.token) return { label: t("Não autorizado"), tone: "warn" };
  const tok = tokenPill(r.token);
  if (tok && r.token.state !== "ok") return tok;
  if (r.settings.last_test) return remoteTestPill(r.settings.last_test.status);
  return { label: t("Não testado"), tone: "mut" };
}

/** Versão local do `remote::add_command`, usada só fora do app. */
export function exampleAddCommand(n: NewRemote): string {
  const q = (s: string) => (/\s/.test(s) ? `"${s}"` : s);
  const secret = new Set(REMOTE_KINDS[n.kind].fields.filter((f) => f.secret).map((f) => f.key));
  let cmd = `axp remote add ${n.name || "<nome>"} --kind ${n.kind}`;
  for (const [k, v] of Object.entries(n.fields).sort()) {
    if (!v.trim()) continue;
    cmd += ` --set ${k}=${secret.has(k) ? "***" : q(v.trim())}`;
  }
  if (n.root?.trim()) cmd += ` --root ${q(n.root.trim())}`;
  if (n.oauth_test_mode) cmd += " --oauth-test-mode";
  return cmd;
}

/** Bytes no estilo do app ("5,4 GB"). */
export function bytes(n: number | null | undefined): string {
  if (n == null) return "—";
  const units = ["B", "KB", "MB", "GB", "TB", "PB"];
  let v = n;
  let i = 0;
  while (v >= 1024 && i < units.length - 1) {
    v /= 1024;
    i++;
  }
  const fmt = v.toLocaleString(locale(), { minimumFractionDigits: 1, maximumFractionDigits: 1 });
  return i === 0 ? `${n} B` : `${fmt} ${units[i]}`;
}

/**
 * Alertas da Visão geral: token do Drive vencendo ou vencido e Drive ainda sem autorização.
 * Os vencidos vêm primeiro.
 */
export function remoteAlerts(remotes: RemoteView[]): Alert[] {
  const out: (Alert & { rank: number })[] = [];
  for (const r of remotes) {
    if (r.kind !== "drive") continue;
    const action = { label: t("Reautorizar"), to: "/remotes" };
    if (r.token.state === "expired") {
      out.push({
        rank: 0,
        id: `${r.name}-token`,
        title: t("O token do remote {name} venceu.", { name: r.name }),
        detail: t(
          "Cópias para ele ficam paradas até uma nova autorização no navegador (client OAuth em modo Teste: 7 dias).",
        ),
        action,
      });
    } else if (r.token.state === "expiring") {
      out.push({
        rank: 1,
        id: `${r.name}-token`,
        title: t("O {message} no remote {name}.", { message: r.token.message, name: r.name }),
        detail: t(
          "O client OAuth está em modo Teste, então o Google pede nova autorização a cada 7 dias. Depois disso as cópias param.",
        ),
        action,
      });
    } else if (!r.secrets.token) {
      out.push({
        rank: 2,
        id: `${r.name}-token`,
        title: t("O remote {name} ainda não foi autorizado.", { name: r.name }),
        detail: t("Autorize no navegador para o app poder copiar para o Google Drive."),
        action: { label: t("Autorizar"), to: "/remotes" },
      });
    } else if (r.token.state === "unknown") {
      out.push({
        rank: 2,
        id: `${r.name}-token`,
        title: t("Não sei quando o token do remote {name} vence.", { name: r.name }),
        detail: t(
          "Ele foi autorizado fora do app. Reautorize pelo app para o prazo de 7 dias ser acompanhado.",
        ),
        action,
      });
    }
  }
  return out.sort((a, b) => a.rank - b.rank).map(({ rank: _rank, ...a }) => a);
}

/* ------------------------- exemplos (navegador) ------------------------- */

const settings = (name: string, extra: Partial<RemoteView["settings"]> = {}) => ({
  name,
  transfers: 4,
  bwlimit: "off",
  daily_cap: "off",
  oauth_test_mode: false,
  ...extra,
});

export const exampleRemotes: RemoteView[] = [
  {
    name: "gdrive",
    kind: "drive",
    rclone_type: "drive",
    fields: {
      client_id: "123456789-abc.apps.googleusercontent.com",
      scope: "drive",
    },
    secrets: { client_secret: true, token: true },
    settings: settings("gdrive", {
      root: "AxChemyBackups",
      bwlimit: "08:00,5M 23:00,off",
      daily_cap: "700G",
      oauth_test_mode: true,
      authorized_at: "2026-12-10T12:00:00Z",
      last_test: { at: "2026-12-15T10:00:00Z", status: "ok", ms: 340 },
    }),
    token: {
      state: "expiring",
      expires_at: "2026-12-17T12:00:00Z",
      hours_left: 48,
      message: "token expira em 2 dias",
    },
    base: "gdrive:AxChemyBackups",
    editable: true,
    own_client: true,
  },
  {
    name: "sftp-box",
    kind: "sftp",
    rclone_type: "sftp",
    fields: { host: "sftp.example.com", port: "23", user: "backup" },
    secrets: { pass: false },
    settings: settings("sftp-box", { root: "AxChemyBackups" }),
    token: { state: "not_tracked", message: "sem prazo acompanhado" },
    base: "sftp-box:AxChemyBackups",
    editable: true,
    own_client: false,
  },
];

export const exampleRcloneInfo: RcloneInfo = {
  version: "rclone v1.76.0",
  config: null,
};

export function exampleRemoteStatus(name: string): RemoteStatus {
  const remote = exampleRemotes.find((r) => r.name === name) ?? exampleRemotes[0];
  return {
    remote,
    usage:
      remote.kind === "drive"
        ? {
            total: 5 * 1024 ** 4,
            used: 5.4 * 1024 ** 3,
            free: 5 * 1024 ** 4 - 5.4 * 1024 ** 3,
          }
        : undefined,
    usage_note: remote.kind === "drive" ? undefined : "o serviço não informa espaço",
    uploaded_24h: remote.kind === "drive" ? 212 * 1024 ** 2 : 0,
    cap: remote.kind === "drive" ? 700 * 1024 ** 3 : undefined,
  };
}
