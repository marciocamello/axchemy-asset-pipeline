//! Remotes do rclone (spec 004): tipos que o app cadastra, configurações do app por remote
//! (`config.json` v3, D-019), limites e estado do token OAuth (D-021).
//!
//! O que é do rclone (tipo, host, credenciais) fica no `rclone.conf`; ver `rclone.rs`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

use crate::config::Config;
use crate::error::{Error, Result};

/// Prazo do refresh token de um client OAuth do Google em modo Teste.
pub const TEST_MODE_DAYS: i64 = 7;
/// A partir de quantos dias antes do vencimento o app avisa.
pub const WARN_DAYS: i64 = 2;
pub const DEFAULT_TRANSFERS: u32 = 4;

/// Tipos que o app cadastra e edita. Outros tipos do rclone aparecem como `Other`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RemoteKind {
    /// Google Drive (`drive`).
    Drive,
    /// SFTP, por exemplo um NAS ou servidor SSH (`sftp`).
    Sftp,
    /// S3 compatível: AWS, Cloudflare R2, Backblaze B2... (`s3`).
    S3,
    /// Pasta local, como `alias` do rclone.
    Local,
    /// Qualquer outro tipo do rclone: só leitura no app.
    Other,
}

impl RemoteKind {
    pub fn parse(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "drive" | "gdrive" => Ok(Self::Drive),
            "sftp" => Ok(Self::Sftp),
            "s3" | "r2" | "b2" => Ok(Self::S3),
            "local" | "alias" => Ok(Self::Local),
            other => Err(Error::InvalidRemote(format!(
                "tipo '{other}' não suportado; use drive, sftp, s3 ou local"
            ))),
        }
    }

    /// Tipo do rclone gravado no `rclone.conf`.
    pub fn rclone_type(self) -> &'static str {
        match self {
            Self::Drive => "drive",
            Self::Sftp => "sftp",
            Self::S3 => "s3",
            Self::Local => "alias",
            Self::Other => "",
        }
    }

    pub fn from_rclone_type(t: &str) -> Self {
        match t {
            "drive" => Self::Drive,
            "sftp" => Self::Sftp,
            "s3" => Self::S3,
            "alias" => Self::Local,
            _ => Self::Other,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Drive => "drive",
            Self::Sftp => "sftp",
            Self::S3 => "s3",
            Self::Local => "local",
            Self::Other => "other",
        }
    }

    /// Campos editáveis, na ordem em que aparecem; o segundo valor diz se é segredo.
    pub fn fields(self) -> &'static [(&'static str, bool)] {
        match self {
            Self::Drive => &[
                ("client_id", false),
                ("client_secret", true),
                ("scope", false),
            ],
            Self::Sftp => &[
                ("host", false),
                ("port", false),
                ("user", false),
                ("pass", true),
                ("key_file", false),
            ],
            Self::S3 => &[
                ("provider", false),
                ("access_key_id", false),
                ("secret_access_key", true),
                ("endpoint", false),
                ("region", false),
            ],
            Self::Local => &[("remote", false)],
            Self::Other => &[],
        }
    }

    /// Campos obrigatórios no cadastro.
    fn required(self) -> &'static [&'static str] {
        match self {
            // Client próprio é opcional: sem ele vale o cliente compartilhado do rclone (D-038).
            Self::Drive => &[],
            Self::Sftp => &["host", "user"],
            Self::S3 => &["provider", "access_key_id", "secret_access_key"],
            Self::Local => &["remote"],
            Self::Other => &[],
        }
    }
}

/// Opções que nunca saem do núcleo, de qualquer tipo de remote.
pub fn is_secret_key(key: &str) -> bool {
    matches!(
        key,
        "token"
            | "pass"
            | "password"
            | "client_secret"
            | "secret_access_key"
            | "session_token"
            | "key_pem"
            | "key_file_pass"
            | "service_account_credentials"
            | "account_key"
            | "sas_url"
            | "key"
            | "bearer_token"
    )
}

/// Configurações do app para um remote, ligadas pelo nome (`config.json` v3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoteSettings {
    pub name: String,
    /// Pasta dentro do remote onde o app grava (ex.: `AxChemyBackups`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub root: Option<String>,
    #[serde(default = "default_transfers")]
    pub transfers: u32,
    /// Formato do `--bwlimit` (`off`, `5M`, `08:00,5M 23:00,off`).
    #[serde(default = "off")]
    pub bwlimit: String,
    /// Teto de upload em 24 h (`700G`, `off`).
    #[serde(default = "off")]
    pub daily_cap: String,
    /// Client OAuth em modo Teste (token vale 7 dias).
    #[serde(default)]
    pub oauth_test_mode: bool,
    /// Quando o app autorizou pela última vez (RFC 3339).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authorized_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_test: Option<LastTest>,
}

fn default_transfers() -> u32 {
    DEFAULT_TRANSFERS
}
fn off() -> String {
    "off".into()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LastTest {
    pub at: String,
    pub status: TestStatus,
    pub ms: u64,
}

impl RemoteSettings {
    pub fn new(name: &str) -> Self {
        RemoteSettings {
            name: name.to_string(),
            root: None,
            transfers: DEFAULT_TRANSFERS,
            bwlimit: off(),
            daily_cap: off(),
            oauth_test_mode: false,
            authorized_at: None,
            last_test: None,
        }
    }

    /// `nome:raiz` (ou `nome:`), o caminho base de cópias e testes.
    pub fn base(&self) -> String {
        match self.root.as_deref().map(|r| r.trim_matches('/')) {
            Some(r) if !r.is_empty() => format!("{}:{r}", self.name),
            _ => format!("{}:", self.name),
        }
    }

    /// Teto em bytes, se houver.
    pub fn cap_bytes(&self) -> Option<u64> {
        parse_size(&self.daily_cap).ok().flatten()
    }
}

/// Configurações do remote (padrão se o app ainda não tem nenhuma).
pub fn settings(config: &Config, name: &str) -> RemoteSettings {
    config
        .remotes
        .iter()
        .find(|r| r.name == name)
        .cloned()
        .unwrap_or_else(|| RemoteSettings::new(name))
}

/// Grava (ou substitui) as configurações de um remote.
pub fn put_settings(config: &mut Config, s: RemoteSettings) {
    match config.remotes.iter_mut().find(|r| r.name == s.name) {
        Some(slot) => *slot = s,
        None => config.remotes.push(s),
    }
}

/// Mesmas regras do rclone para nomes de remote, mais restritas: letras, dígitos, `-`, `_`, `.`.
pub fn validate_name(name: &str) -> Result<()> {
    let ok = !name.is_empty()
        && name.len() <= 40
        && name
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric())
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
    if ok {
        Ok(())
    } else {
        Err(Error::InvalidRemote(format!(
            "nome '{name}' inválido: use até 40 letras, dígitos, '-', '_' ou '.', começando por letra ou dígito"
        )))
    }
}

/// Tamanho no formato do rclone (`700G`, `512M`, `30k`, `1.5T`); `off` = sem teto.
pub fn parse_size(s: &str) -> Result<Option<u64>> {
    let t = s.trim();
    if t.is_empty() || t.eq_ignore_ascii_case("off") {
        return Ok(None);
    }
    let bad = || {
        Error::InvalidRemote(format!(
            "tamanho '{s}' inválido; use por exemplo 700G, 512M ou off"
        ))
    };
    let (num, unit) = match t.char_indices().find(|(_, c)| c.is_ascii_alphabetic()) {
        Some((i, _)) => (&t[..i], &t[i..]),
        None => (t, ""),
    };
    let n: f64 = num.parse().map_err(|_| bad())?;
    if !(n.is_finite() && n >= 0.0) {
        return Err(bad());
    }
    let mult: u64 = match unit
        .to_ascii_lowercase()
        .trim_end_matches('b')
        .trim_end_matches('i')
    {
        "" => 1024, // sem sufixo, o rclone entende KiB
        "k" => 1 << 10,
        "m" => 1 << 20,
        "g" => 1 << 30,
        "t" => 1 << 40,
        "p" => 1 << 50,
        _ => return Err(bad()),
    };
    Ok(Some((n * mult as f64) as u64))
}

/// Valida o `--bwlimit`: `off`, um valor (`5M`, `5M:1M`) ou uma tabela por horário
/// (`08:00,5M 23:00,off`, `Mon-08:00,1M`).
pub fn validate_bwlimit(s: &str) -> Result<()> {
    let bad = || {
        Error::InvalidRemote(format!(
            "limite de banda '{s}' inválido; use off, 5M ou uma tabela como 08:00,5M 23:00,off"
        ))
    };
    let rate = |r: &str| -> Result<()> {
        for part in r.split(':') {
            parse_size(part).map_err(|_| bad())?;
        }
        Ok(())
    };
    let t = s.trim();
    if t.is_empty() {
        return Err(bad());
    }
    let entries: Vec<&str> = t.split_whitespace().collect();
    if entries.len() == 1 && !entries[0].contains(',') {
        // "08:00" sozinho é um horário sem limite, não "8k de subida : 0 de descida".
        let parts: Vec<&str> = entries[0].split(':').collect();
        if parts.len() == 2
            && parts
                .iter()
                .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
        {
            return Err(bad());
        }
        return rate(entries[0]);
    }
    for e in entries {
        let (when, r) = e.split_once(',').ok_or_else(bad)?;
        let hhmm = when.rsplit('-').next().unwrap_or(when);
        let (h, m) = hhmm.split_once(':').ok_or_else(bad)?;
        let (h, m): (u32, u32) = (h.parse().map_err(|_| bad())?, m.parse().map_err(|_| bad())?);
        if h > 23 || m > 59 {
            return Err(bad());
        }
        rate(r)?;
    }
    Ok(())
}

/// Valida as configurações editáveis (limites).
pub fn validate_settings(s: &RemoteSettings) -> Result<()> {
    if !(1..=32).contains(&s.transfers) {
        return Err(Error::InvalidRemote(format!(
            "transferências paralelas devem ficar entre 1 e 32 (veio {})",
            s.transfers
        )));
    }
    validate_bwlimit(&s.bwlimit)?;
    parse_size(&s.daily_cap)?;
    if let Some(root) = &s.root
        && (root.contains("..") || root.contains(':'))
    {
        return Err(Error::InvalidRemote(format!(
            "pasta raiz '{root}' inválida: sem ':' e sem '..'"
        )));
    }
    Ok(())
}

/// Bytes legíveis no estilo do rclone (`700 GiB`), para mensagens.
pub fn human(n: u64) -> String {
    let units = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut v = n as f64;
    let mut i = 0;
    while v >= 1024.0 && i < units.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 {
        format!("{n} B")
    } else {
        format!("{v:.1} {}", units[i])
    }
}

/* ------------------------------ cadastro ------------------------------ */

/// Entrada de `axp remote add` / app. Campos do rclone por nome (`host`, `client_id`...).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewRemote {
    pub name: String,
    pub kind: String,
    #[serde(default)]
    pub fields: BTreeMap<String, String>,
    #[serde(default)]
    pub root: Option<String>,
    #[serde(default)]
    pub oauth_test_mode: bool,
}

/// Valida e devolve o tipo e as opções `k=v` para `rclone config create`.
pub fn create_options(new: &NewRemote) -> Result<(RemoteKind, Vec<(String, String)>)> {
    validate_name(&new.name)?;
    let kind = RemoteKind::parse(&new.kind)?;
    let allowed = kind.fields();
    let mut opts = Vec::new();
    for (k, v) in &new.fields {
        let v = v.trim();
        if v.is_empty() {
            continue;
        }
        if !allowed.iter().any(|(a, _)| a == k) {
            return Err(Error::InvalidRemote(format!(
                "campo '{k}' não existe para o tipo {}",
                kind.as_str()
            )));
        }
        opts.push((k.clone(), v.to_string()));
    }
    for req in kind.required() {
        if !opts.iter().any(|(k, _)| k == req) {
            return Err(Error::InvalidRemote(format!(
                "falta o campo '{req}' para o tipo {}",
                kind.as_str()
            )));
        }
    }
    if kind == RemoteKind::Drive && !opts.iter().any(|(k, _)| k == "scope") {
        opts.push(("scope".into(), "drive".into()));
    }
    if kind == RemoteKind::Sftp
        && let Some((_, port)) = opts.iter().find(|(k, _)| k == "port")
        && port.parse::<u16>().is_err()
    {
        return Err(Error::InvalidRemote(format!("porta '{port}' inválida")));
    }
    if kind == RemoteKind::Local
        && let Some((_, path)) = opts.iter().find(|(k, _)| k == "remote")
        && !std::path::Path::new(path).is_absolute()
    {
        return Err(Error::InvalidRemote(format!(
            "a pasta local '{path}' precisa ser um caminho absoluto"
        )));
    }
    Ok((kind, opts))
}

/// Comando `axp` equivalente, sem segredos (os valores secretos viram `***`).
pub fn add_command(new: &NewRemote) -> String {
    let q = |s: &str| {
        if s.chars().any(char::is_whitespace) {
            format!("\"{s}\"")
        } else {
            s.to_string()
        }
    };
    let mut cmd = format!(
        "axp remote add {} --kind {}",
        if new.name.is_empty() {
            "<nome>"
        } else {
            &new.name
        },
        new.kind
    );
    for (k, v) in &new.fields {
        if v.trim().is_empty() {
            continue;
        }
        let shown = if is_secret_key(k) {
            "***".to_string()
        } else {
            q(v.trim())
        };
        cmd.push_str(&format!(" --set {k}={shown}"));
    }
    if let Some(root) = new.root.as_deref().filter(|r| !r.trim().is_empty()) {
        cmd.push_str(&format!(" --root {}", q(root.trim())));
    }
    if new.oauth_test_mode {
        cmd.push_str(" --oauth-test-mode");
    }
    cmd
}

/* --------------------------- teste e token --------------------------- */

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TestStatus {
    Ok,
    /// Conectou, mas a pasta raiz ainda não existe (é criada na primeira cópia).
    OkEmpty,
    Auth,
    Unreachable,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TestResult {
    pub status: TestStatus,
    pub message: String,
    pub ms: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TokenState {
    /// Não é OAuth em modo Teste: o app não acompanha prazo.
    NotTracked,
    /// Modo Teste, mas o app não sabe quando foi autorizado.
    Unknown,
    Ok,
    Expiring,
    Expired,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TokenInfo {
    pub state: TokenState,
    /// Vencimento estimado (RFC 3339).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    /// Horas que faltam (negativo se venceu).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hours_left: Option<i64>,
    pub message: String,
}

/// Estado do token de um remote Drive em modo Teste, numa data (`now`).
pub fn token_info(kind: RemoteKind, s: &RemoteSettings, now: OffsetDateTime) -> TokenInfo {
    if kind != RemoteKind::Drive || !s.oauth_test_mode {
        return TokenInfo {
            state: TokenState::NotTracked,
            expires_at: None,
            hours_left: None,
            message: "sem prazo acompanhado".into(),
        };
    }
    let Some(at) = s
        .authorized_at
        .as_deref()
        .and_then(|a| OffsetDateTime::parse(a, &Rfc3339).ok())
    else {
        return TokenInfo {
            state: TokenState::Unknown,
            expires_at: None,
            hours_left: None,
            message: "data da autorização desconhecida; reautorize para o app acompanhar o prazo"
                .into(),
        };
    };
    let expires = at + time::Duration::days(TEST_MODE_DAYS);
    let left = (expires - now).whole_hours();
    let (state, message) = if left <= 0 {
        (
            TokenState::Expired,
            "token vencido; reautorize no navegador".to_string(),
        )
    } else if left <= WARN_DAYS * 24 {
        let msg = if left >= 24 {
            // Arredonda para o dia mais próximo: 40 h → 2 dias, 30 h → 1 dia.
            let days = (left + 12) / 24;
            if days == 1 {
                "token expira em 1 dia".to_string()
            } else {
                format!("token expira em {days} dias")
            }
        } else {
            format!("token expira em {left} h")
        };
        (TokenState::Expiring, msg)
    } else {
        (
            TokenState::Ok,
            format!("token válido por mais {} dias", left / 24),
        )
    };
    TokenInfo {
        state,
        expires_at: expires.format(&Rfc3339).ok(),
        hours_left: Some(left),
        message,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(s: &str) -> OffsetDateTime {
        OffsetDateTime::parse(s, &Rfc3339).unwrap()
    }

    #[test]
    fn nomes() {
        for ok in ["gdrive", "sftp-box", "r2_backup", "lfs.store", "A1"] {
            validate_name(ok).unwrap();
        }
        for bad in ["", "-x", "com espaço", "a:b", "ç", &"a".repeat(41)] {
            assert!(validate_name(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn tamanhos() {
        assert_eq!(parse_size("off").unwrap(), None);
        assert_eq!(parse_size("700G").unwrap(), Some(700 << 30));
        assert_eq!(parse_size("30k").unwrap(), Some(30 << 10));
        assert_eq!(parse_size("1.5M").unwrap(), Some(1_572_864));
        assert_eq!(parse_size("2GiB").unwrap(), Some(2 << 30));
        assert!(parse_size("muito").is_err());
        assert!(parse_size("5X").is_err());
    }

    #[test]
    fn bwlimit() {
        for ok in [
            "off",
            "5M",
            "5M:1M",
            "08:00,5M 23:00,off",
            "Mon-08:00,1M Sun-20:00,off",
        ] {
            validate_bwlimit(ok).unwrap();
        }
        for bad in ["", "rapido", "25:00,5M", "08:00", "08:00,xyz"] {
            assert!(validate_bwlimit(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn limites() {
        let mut s = RemoteSettings::new("gdrive");
        validate_settings(&s).unwrap();
        s.transfers = 0;
        assert!(validate_settings(&s).is_err());
        s.transfers = 8;
        s.daily_cap = "700G".into();
        s.root = Some("AxChemyBackups".into());
        validate_settings(&s).unwrap();
        assert_eq!(s.base(), "gdrive:AxChemyBackups");
        assert_eq!(s.cap_bytes(), Some(700 << 30));
        s.root = Some("../fora".into());
        assert!(validate_settings(&s).is_err());
    }

    #[test]
    fn cadastro_valida_campos() {
        let mut new = NewRemote {
            name: "box".into(),
            kind: "sftp".into(),
            fields: BTreeMap::from([("host".into(), "u1.example".into())]),
            ..Default::default()
        };
        assert!(
            create_options(&new)
                .unwrap_err()
                .to_string()
                .contains("user")
        );
        new.fields.insert("user".into(), "u1".into());
        new.fields.insert("pass".into(), "segredo".into());
        new.fields.insert("port".into(), "23".into());
        let (kind, opts) = create_options(&new).unwrap();
        assert_eq!(kind, RemoteKind::Sftp);
        assert_eq!(opts.len(), 4);
        new.fields.insert("bucket".into(), "x".into());
        assert!(create_options(&new).is_err());

        let drive = NewRemote {
            name: "gdrive".into(),
            kind: "drive".into(),
            fields: BTreeMap::from([
                ("client_id".into(), "id".into()),
                ("client_secret".into(), "s".into()),
            ]),
            ..Default::default()
        };
        let (_, opts) = create_options(&drive).unwrap();
        assert!(opts.contains(&("scope".into(), "drive".into())));

        let local = NewRemote {
            name: "pasta".into(),
            kind: "local".into(),
            fields: BTreeMap::from([("remote".into(), "relativa".into())]),
            ..Default::default()
        };
        assert!(create_options(&local).is_err());
    }

    #[test]
    fn comando_nao_mostra_segredo() {
        let new = NewRemote {
            name: "r2".into(),
            kind: "s3".into(),
            fields: BTreeMap::from([
                ("provider".into(), "Cloudflare".into()),
                ("access_key_id".into(), "AKID".into()),
                ("secret_access_key".into(), "SUPERSECRETO".into()),
            ]),
            root: Some("backups".into()),
            ..Default::default()
        };
        let cmd = add_command(&new);
        assert!(!cmd.contains("SUPERSECRETO"), "{cmd}");
        assert!(cmd.contains("--set secret_access_key=***"), "{cmd}");
        assert!(cmd.contains("--root backups"), "{cmd}");
    }

    #[test]
    fn prazo_do_token_em_modo_teste() {
        let mut s = RemoteSettings::new("gdrive");
        let now = at("2026-12-15T12:00:00Z");
        assert_eq!(
            token_info(RemoteKind::Drive, &s, now).state,
            TokenState::NotTracked
        );
        s.oauth_test_mode = true;
        assert_eq!(
            token_info(RemoteKind::Drive, &s, now).state,
            TokenState::Unknown
        );
        assert_eq!(
            token_info(RemoteKind::Sftp, &s, now).state,
            TokenState::NotTracked
        );

        s.authorized_at = Some("2026-12-14T12:00:00Z".into());
        let t = token_info(RemoteKind::Drive, &s, now);
        assert_eq!(t.state, TokenState::Ok);
        assert_eq!(t.expires_at.as_deref(), Some("2026-12-21T12:00:00Z"));

        s.authorized_at = Some("2026-12-10T12:00:00Z".into());
        let t = token_info(RemoteKind::Drive, &s, now);
        assert_eq!(t.state, TokenState::Expiring);
        assert_eq!(t.message, "token expira em 2 dias");

        s.authorized_at = Some("2026-12-08T13:00:00Z".into());
        let t = token_info(RemoteKind::Drive, &s, now);
        assert_eq!(t.state, TokenState::Expiring);
        assert_eq!(t.message, "token expira em 1 h");

        s.authorized_at = Some("2026-12-08T12:00:00Z".into());
        assert_eq!(
            token_info(RemoteKind::Drive, &s, now).state,
            TokenState::Expired
        );
    }
}
