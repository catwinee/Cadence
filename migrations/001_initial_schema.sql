-- Migration 001: Initial schema
-- Tables: _migrations, task_groups, tasks, settings

CREATE TABLE IF NOT EXISTS _migrations (
    name TEXT PRIMARY KEY,
    applied_at TEXT NOT NULL
);

CREATE TABLE task_groups (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    color TEXT NOT NULL,
    icon TEXT,
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE tasks (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    description TEXT,
    parent_id TEXT REFERENCES tasks(id) ON DELETE CASCADE,
    group_id TEXT REFERENCES task_groups(id) ON DELETE SET NULL,
    status TEXT NOT NULL DEFAULT 'pending',
    priority TEXT NOT NULL DEFAULT 'none',
    tags TEXT,
    notes TEXT,
    external_url TEXT,
    custom_fields TEXT,
    due_at TEXT,
    completed_at TEXT,
    recurrence_rule_id TEXT,
    postpone_count INTEGER NOT NULL DEFAULT 0,
    total_postpone_minutes INTEGER NOT NULL DEFAULT 0,
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX idx_tasks_status ON tasks(status);
CREATE INDEX idx_tasks_due_at ON tasks(due_at);
CREATE INDEX idx_tasks_parent_id ON tasks(parent_id);
CREATE INDEX idx_tasks_group_id ON tasks(group_id);
CREATE INDEX idx_tasks_status_due ON tasks(status, due_at);

CREATE TABLE settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

-- Seed data
INSERT INTO task_groups (id, name, color, icon, sort_order, created_at, updated_at)
VALUES ('00000000-0000-0000-0000-000000000000', 'Ungrouped', '#888888', NULL, 0, datetime('now'), datetime('now'));

INSERT INTO settings (key, value) VALUES ('day_start_hour', '0');
INSERT INTO settings (key, value) VALUES ('default_list_sort', 'due');
