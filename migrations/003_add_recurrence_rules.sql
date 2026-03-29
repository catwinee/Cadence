-- Migration 003: Add recurrence_rules table
-- Required for A5: Recurrence Engine

CREATE TABLE recurrence_rules (
    id TEXT PRIMARY KEY,
    pattern TEXT NOT NULL,
    anchor_mode TEXT NOT NULL,
    anchor_date TEXT NOT NULL,
    created_at TEXT NOT NULL
);
