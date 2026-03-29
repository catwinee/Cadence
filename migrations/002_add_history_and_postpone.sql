-- Migration 002: Add postpone_records and task_history tables
-- Required for A3: State Machine + Core Operations

CREATE TABLE postpone_records (
    id TEXT PRIMARY KEY,
    task_id TEXT NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    postponed_at TEXT NOT NULL,
    original_due TEXT NOT NULL,
    new_due TEXT NOT NULL,
    reason TEXT,
    duration_minutes INTEGER NOT NULL
);

CREATE INDEX idx_postpone_task_id ON postpone_records(task_id);

CREATE TABLE task_history (
    id TEXT PRIMARY KEY,
    task_id TEXT NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    action TEXT NOT NULL,
    details TEXT,
    created_at TEXT NOT NULL
);

CREATE INDEX idx_history_task_id ON task_history(task_id);
CREATE INDEX idx_history_created_at ON task_history(created_at);
