CREATE TABLE IF NOT EXISTS task_templates (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT,
    group_id TEXT REFERENCES task_groups(id) ON DELETE SET NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS task_template_items (
    id TEXT PRIMARY KEY,
    template_id TEXT NOT NULL REFERENCES task_templates(id) ON DELETE CASCADE,
    parent_item_id TEXT REFERENCES task_template_items(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    description TEXT,
    relative_due_offset_days INTEGER,
    priority TEXT NOT NULL DEFAULT 'none',
    tags TEXT,
    notes TEXT,
    custom_fields TEXT,
    sort_order INTEGER NOT NULL DEFAULT 0
);
