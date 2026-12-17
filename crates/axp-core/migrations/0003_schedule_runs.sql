-- Execuções dos agendamentos (spec 006, D-030).
CREATE TABLE schedule_runs (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    schedule    TEXT    NOT NULL,
    started_at  TEXT    NOT NULL,              -- UTC, RFC 3339
    finished_at TEXT    NOT NULL,
    seconds     INTEGER NOT NULL CHECK (seconds >= 0),
    origin      TEXT    NOT NULL,              -- agendador | manual
    ok          INTEGER NOT NULL,              -- 0 | 1
    message     TEXT    NOT NULL
);

CREATE INDEX schedule_runs_schedule_started ON schedule_runs (schedule, started_at);
