-- Bytes enviados por remote (spec 004): base do teto de upload em 24 h (D-020).
CREATE TABLE transfers (
    id      INTEGER PRIMARY KEY AUTOINCREMENT,
    at      TEXT    NOT NULL,              -- UTC, RFC 3339
    remote  TEXT    NOT NULL,
    bytes   INTEGER NOT NULL CHECK (bytes >= 0)
);

CREATE INDEX transfers_remote_at ON transfers (remote, at);
