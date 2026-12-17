//! Histórico de ações em SQLite (`<home>/axchemy.db`). Ver DECISIONS D-007.

use serde::{Deserialize, Serialize};
use sqlx::Row;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions};

use crate::error::Result;
use crate::home::Home;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ActivityStatus {
    Ok,
    Error,
    Info,
}

impl ActivityStatus {
    fn as_str(self) -> &'static str {
        match self {
            ActivityStatus::Ok => "ok",
            ActivityStatus::Error => "error",
            ActivityStatus::Info => "info",
        }
    }

    fn parse(s: &str) -> Self {
        match s {
            "ok" => ActivityStatus::Ok,
            "error" => ActivityStatus::Error,
            _ => ActivityStatus::Info,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Activity {
    pub id: i64,
    pub at: String,
    pub status: ActivityStatus,
    pub action: String,
    pub detail: String,
    pub cli: String,
}

#[derive(Debug, Clone)]
pub struct NewActivity {
    pub status: ActivityStatus,
    pub action: String,
    pub detail: String,
    pub cli: String,
}

/// Uma execução de agendamento (spec 006, D-030).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScheduleRun {
    pub id: i64,
    pub schedule: String,
    pub started_at: String,
    pub finished_at: String,
    pub seconds: u64,
    pub origin: String,
    pub ok: bool,
    pub message: String,
}

/// Linhas do histórico por tabela (exportar/importar, spec 010).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, serde::Deserialize)]
pub struct HistoryCounts {
    pub activity: u64,
    pub transfers: u64,
    pub schedule_runs: u64,
}

pub struct ActivityStore {
    pool: SqlitePool,
}

static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("./migrations");

impl ActivityStore {
    /// Abre (ou cria) o banco e aplica as migrações pendentes.
    pub async fn open(home: &Home) -> Result<Self> {
        home.ensure()?;
        let options = SqliteConnectOptions::new()
            .filename(home.db_path())
            .create_if_missing(true);
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(options)
            .await?;
        MIGRATOR.run(&pool).await?;
        Ok(ActivityStore { pool })
    }

    pub async fn record(&self, entry: NewActivity, at: &str) -> Result<Activity> {
        let row = sqlx::query(
            "INSERT INTO activity (at, status, action, detail, cli) VALUES (?, ?, ?, ?, ?) RETURNING id",
        )
        .bind(at)
        .bind(entry.status.as_str())
        .bind(&entry.action)
        .bind(&entry.detail)
        .bind(&entry.cli)
        .fetch_one(&self.pool)
        .await?;
        Ok(Activity {
            id: row.try_get("id")?,
            at: at.to_string(),
            status: entry.status,
            action: entry.action,
            detail: entry.detail,
            cli: entry.cli,
        })
    }

    /// As `limit` ações mais recentes, da mais nova para a mais antiga.
    pub async fn list(&self, limit: u32) -> Result<Vec<Activity>> {
        let rows = sqlx::query(
            "SELECT id, at, status, action, detail, cli FROM activity ORDER BY at DESC, id DESC LIMIT ?",
        )
        .bind(i64::from(limit))
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter()
            .map(|r| {
                Ok(Activity {
                    id: r.try_get("id")?,
                    at: r.try_get("at")?,
                    status: ActivityStatus::parse(r.try_get::<&str, _>("status")?),
                    action: r.try_get("action")?,
                    detail: r.try_get("detail")?,
                    cli: r.try_get("cli")?,
                })
            })
            .collect()
    }

    /// Registra bytes enviados para um remote.
    pub async fn record_transfer(&self, remote: &str, bytes: u64, at: &str) -> Result<()> {
        sqlx::query("INSERT INTO transfers (at, remote, bytes) VALUES (?, ?, ?)")
            .bind(at)
            .bind(remote)
            .bind(i64::try_from(bytes).unwrap_or(i64::MAX))
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// Bytes enviados para o remote desde `since` (RFC 3339 UTC, mesmo formato de `at`).
    pub async fn uploaded_since(&self, remote: &str, since: &str) -> Result<u64> {
        let row = sqlx::query(
            "SELECT COALESCE(SUM(bytes), 0) AS total FROM transfers WHERE remote = ? AND at > ?",
        )
        .bind(remote)
        .bind(since)
        .fetch_one(&self.pool)
        .await?;
        Ok(u64::try_from(row.try_get::<i64, _>("total")?).unwrap_or(0))
    }

    pub async fn record_schedule_run(&self, r: &ScheduleRun) -> Result<i64> {
        let row = sqlx::query(
            "INSERT INTO schedule_runs (schedule, started_at, finished_at, seconds, origin, ok, message) \
             VALUES (?, ?, ?, ?, ?, ?, ?) RETURNING id",
        )
        .bind(&r.schedule)
        .bind(&r.started_at)
        .bind(&r.finished_at)
        .bind(i64::try_from(r.seconds).unwrap_or(i64::MAX))
        .bind(&r.origin)
        .bind(i64::from(r.ok))
        .bind(&r.message)
        .fetch_one(&self.pool)
        .await?;
        Ok(row.try_get("id")?)
    }

    /// Execuções mais recentes (de um agendamento ou de todos).
    pub async fn schedule_runs(
        &self,
        schedule: Option<&str>,
        limit: u32,
    ) -> Result<Vec<ScheduleRun>> {
        let rows = sqlx::query(
            "SELECT id, schedule, started_at, finished_at, seconds, origin, ok, message \
             FROM schedule_runs WHERE (? IS NULL OR schedule = ?) \
             ORDER BY started_at DESC, id DESC LIMIT ?",
        )
        .bind(schedule)
        .bind(schedule)
        .bind(i64::from(limit))
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter()
            .map(|r| {
                Ok(ScheduleRun {
                    id: r.try_get("id")?,
                    schedule: r.try_get("schedule")?,
                    started_at: r.try_get("started_at")?,
                    finished_at: r.try_get("finished_at")?,
                    seconds: u64::try_from(r.try_get::<i64, _>("seconds")?).unwrap_or(0),
                    origin: r.try_get("origin")?,
                    ok: r.try_get::<i64, _>("ok")? != 0,
                    message: r.try_get("message")?,
                })
            })
            .collect()
    }

    /// Cópia consistente do banco num arquivo novo (`VACUUM INTO`), para exportar (spec 010).
    pub async fn export_to(&self, dest: &std::path::Path) -> Result<()> {
        sqlx::query("VACUUM INTO ?")
            .bind(dest.to_string_lossy().to_string())
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// Quantas linhas um banco exportado traz, por tabela (prévia da importação).
    pub async fn count_in(file: &std::path::Path) -> Result<HistoryCounts> {
        let options = SqliteConnectOptions::new().filename(file).read_only(true);
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(options)
            .await?;
        let mut n = HistoryCounts::default();
        for (table, slot) in [
            ("activity", &mut n.activity),
            ("transfers", &mut n.transfers),
            ("schedule_runs", &mut n.schedule_runs),
        ] {
            // Tabela ausente (banco de versão antiga): conta zero.
            let q = format!("SELECT COUNT(*) AS n FROM {table}");
            if let Ok(row) = sqlx::query(&q).fetch_one(&pool).await {
                *slot = row.try_get::<i64, _>("n").unwrap_or(0).max(0) as u64;
            }
        }
        pool.close().await;
        Ok(n)
    }

    /// Acrescenta as linhas de outro banco que ainda não existem neste (nada é apagado nem
    /// trocado). Devolve quantas linhas entraram em cada tabela.
    pub async fn merge_from(&self, file: &std::path::Path) -> Result<HistoryCounts> {
        let mut conn = self.pool.acquire().await?;
        sqlx::query("ATTACH DATABASE ? AS imp")
            .bind(file.to_string_lossy().to_string())
            .execute(&mut *conn)
            .await?;
        let mut n = HistoryCounts::default();
        let steps: [(&str, &mut u64); 3] = [
            (
                "INSERT INTO activity (at, status, action, detail, cli) \
                 SELECT i.at, i.status, i.action, i.detail, i.cli FROM imp.activity i \
                 WHERE NOT EXISTS (SELECT 1 FROM activity a WHERE a.at = i.at \
                 AND a.action = i.action AND a.detail = i.detail)",
                &mut n.activity,
            ),
            (
                "INSERT INTO transfers (at, remote, bytes) \
                 SELECT i.at, i.remote, i.bytes FROM imp.transfers i \
                 WHERE NOT EXISTS (SELECT 1 FROM transfers t WHERE t.at = i.at \
                 AND t.remote = i.remote AND t.bytes = i.bytes)",
                &mut n.transfers,
            ),
            (
                "INSERT INTO schedule_runs (schedule, started_at, finished_at, seconds, origin, ok, message) \
                 SELECT i.schedule, i.started_at, i.finished_at, i.seconds, i.origin, i.ok, i.message \
                 FROM imp.schedule_runs i WHERE NOT EXISTS (SELECT 1 FROM schedule_runs r \
                 WHERE r.schedule = i.schedule AND r.started_at = i.started_at)",
                &mut n.schedule_runs,
            ),
        ];
        let mut result = Ok(());
        for (sql, slot) in steps {
            match sqlx::query(sql).execute(&mut *conn).await {
                Ok(r) => *slot = r.rows_affected(),
                // Tabela que o arquivo não tem: segue com as outras.
                Err(e) if e.to_string().contains("no such table") => {}
                Err(e) => {
                    result = Err(e.into());
                    break;
                }
            }
        }
        let _ = sqlx::query("DETACH DATABASE imp").execute(&mut *conn).await;
        result.map(|_| n)
    }

    /// Fecha o banco (libera o arquivo no Windows).
    pub async fn close(self) {
        self.pool.close().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::temp_home;

    fn entry(action: &str) -> NewActivity {
        NewActivity {
            status: ActivityStatus::Ok,
            action: action.into(),
            detail: "detalhe".into(),
            cli: format!("axp {action}"),
        }
    }

    #[tokio::test]
    async fn grava_e_lista_do_mais_novo_ao_mais_antigo() {
        let (_d, home) = temp_home();
        let store = ActivityStore::open(&home).await.unwrap();
        store
            .record(entry("a"), "2026-12-15T10:00:00Z")
            .await
            .unwrap();
        store
            .record(entry("b"), "2026-12-15T11:00:00Z")
            .await
            .unwrap();
        let list = store.list(10).await.unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].action, "b");
        assert_eq!(list[0].cli, "axp b");
        assert_eq!(store.list(1).await.unwrap().len(), 1);
        store.close().await;
    }

    #[tokio::test]
    async fn reabrir_mantem_os_dados() {
        let (_d, home) = temp_home();
        let s = ActivityStore::open(&home).await.unwrap();
        s.record(entry("a"), "2026-12-15T10:00:00Z").await.unwrap();
        s.close().await;
        let s = ActivityStore::open(&home).await.unwrap();
        assert_eq!(s.list(10).await.unwrap().len(), 1);
        s.close().await;
    }

    #[tokio::test]
    async fn soma_uploads_por_janela() {
        let (_d, home) = temp_home();
        let store = ActivityStore::open(&home).await.unwrap();
        store
            .record_transfer("gdrive", 100, "2026-12-14T10:00:00Z")
            .await
            .unwrap();
        store
            .record_transfer("gdrive", 50, "2026-12-15T09:00:00Z")
            .await
            .unwrap();
        store
            .record_transfer("box", 999, "2026-12-15T09:00:00Z")
            .await
            .unwrap();
        assert_eq!(
            store
                .uploaded_since("gdrive", "2026-12-14T12:00:00Z")
                .await
                .unwrap(),
            50
        );
        assert_eq!(
            store
                .uploaded_since("gdrive", "2026-12-01T00:00:00Z")
                .await
                .unwrap(),
            150
        );
        assert_eq!(
            store
                .uploaded_since("nenhum", "2026-12-01T00:00:00Z")
                .await
                .unwrap(),
            0
        );
        store.close().await;
    }
}
