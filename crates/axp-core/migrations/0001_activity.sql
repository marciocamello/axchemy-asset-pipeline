-- Histórico de ações do AxChemy (app e CLI).
-- Cada linha guarda o comando `axp` equivalente (constituição, princípio II).
CREATE TABLE activity (
    id      INTEGER PRIMARY KEY AUTOINCREMENT,
    at      TEXT    NOT NULL,              -- UTC, RFC 3339
    status  TEXT    NOT NULL CHECK (status IN ('ok', 'error', 'info')),
    action  TEXT    NOT NULL,
    detail  TEXT    NOT NULL DEFAULT '',
    cli     TEXT    NOT NULL DEFAULT ''
);

CREATE INDEX activity_at ON activity (at DESC);
