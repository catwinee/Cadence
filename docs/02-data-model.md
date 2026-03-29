# Data Model

## Overview

All data is stored in a single SQLite database file. This schema is defined in `ultra-todo-core` and shared by both the CLI and future GUI adapters.

- **Primary keys**: UUIDs stored as TEXT for portability
- **Timestamps**: ISO 8601 strings in UTC
- **Default location**: `~/.local/share/ultra-todo/ultra-todo.db` (XDG compliant)
- **Override**: `--db <path>` CLI flag or `ULTRA_TODO_DB` environment variable

## Entity Relationship Diagram

```
┌──────────────┐     ┌──────────────────┐
│ task_groups   │◄────│ tasks            │
└──────────────┘  1:N └───────┬──────────┘
                              │ 1:N (self-ref, parent_id)
                              │
                  ┌───────────┼───────────┐
                  │           │           │
           ┌──────▼───┐ ┌────▼─────┐ ┌───▼────────────┐
           │ postpone  │ │ task     │ │ recurrence     │
           │ _records  │ │ _history │ │ _rules         │
           └──────────┘ └──────────┘ └────────────────┘

┌──────────────────┐     ┌──────────────────────┐
│ task_templates    │◄────│ task_template_items   │
└──────────────────┘ 1:N └──────────────────────┘
                              │ (self-ref, parent_item_id)

┌──────────────┐
│ settings     │  (key-value store)
└──────────────┘
```

## Tables

### task_groups

Color-coded categories for visual organization.

| Column | Type | Constraints | Description |
|--------|------|-------------|-------------|
| id | TEXT | PK | UUID |
| name | TEXT | NOT NULL, UNIQUE | Display name |
| color | TEXT | NOT NULL | Hex color code (e.g. `#4A90D9`) |
| icon | TEXT | | Optional icon identifier |
| sort_order | INTEGER | NOT NULL DEFAULT 0 | Display ordering |
| created_at | TEXT | NOT NULL | ISO 8601 UTC |
| updated_at | TEXT | NOT NULL | ISO 8601 UTC |

A built-in "Ungrouped" group (with a neutral color) is seeded on first launch.

### tasks

Core entity representing a single task or task instance.

| Column | Type | Constraints | Description |
|--------|------|-------------|-------------|
| id | TEXT | PK | UUID |
| title | TEXT | NOT NULL | Task title |
| description | TEXT | | Optional longer description |
| parent_id | TEXT | FK → tasks(id) ON DELETE CASCADE | Parent task (tree structure) |
| group_id | TEXT | FK → task_groups(id) ON DELETE SET NULL | Color-coded group |
| status | TEXT | NOT NULL DEFAULT 'pending' | `pending` \| `active` \| `overdue` \| `completed` \| `skipped` \| `cancelled` |
| priority | TEXT | NOT NULL DEFAULT 'none' | `none` \| `low` \| `medium` \| `high` \| `urgent` |
| tags | TEXT | | JSON array of strings, e.g. `["health","eyes"]` |
| notes | TEXT | | Freeform notes |
| external_url | TEXT | | Link to external resource |
| custom_fields | TEXT | | JSON object, e.g. `{"doctor":"Dr. Smith"}` |
| due_at | TEXT | | ISO 8601 UTC, nullable for non-time-bound tasks |
| completed_at | TEXT | | When the task was completed/skipped |
| recurrence_rule_id | TEXT | FK → recurrence_rules(id) ON DELETE SET NULL | Linked recurrence rule |
| postpone_count | INTEGER | NOT NULL DEFAULT 0 | Denormalized: total times postponed |
| total_postpone_minutes | INTEGER | NOT NULL DEFAULT 0 | Denormalized: cumulative postpone duration |
| sort_order | INTEGER | NOT NULL DEFAULT 0 | Manual ordering within siblings |
| created_at | TEXT | NOT NULL | ISO 8601 UTC |
| updated_at | TEXT | NOT NULL | ISO 8601 UTC |

**Indexes:**
- `idx_tasks_status` on `(status)` — filter active/overdue tasks
- `idx_tasks_due_at` on `(due_at)` — calendar queries
- `idx_tasks_parent_id` on `(parent_id)` — subtask lookups
- `idx_tasks_group_id` on `(group_id)` — group filtering
- `idx_tasks_status_due` on `(status, due_at)` — "what's due today" queries

### recurrence_rules

Defines the repeat pattern for a recurring task.

| Column | Type | Constraints | Description |
|--------|------|-------------|-------------|
| id | TEXT | PK | UUID |
| interval_value | INTEGER | NOT NULL | Repeat every N units |
| interval_unit | TEXT | NOT NULL | `day` \| `week` \| `month` \| `year` |
| anchor_mode | TEXT | NOT NULL | `fixed` \| `floating` |
| anchor_date | TEXT | NOT NULL | The reference start date (ISO 8601) |
| created_at | TEXT | NOT NULL | ISO 8601 UTC |

**How next instance is calculated:**

```
if anchor_mode == "fixed":
    next_due = anchor_date + N * interval
    where N is the smallest integer such that next_due > now

if anchor_mode == "floating":
    next_due = last_completed_or_skipped_at + interval
```

### postpone_records

Immutable audit log of every postpone action.

| Column | Type | Constraints | Description |
|--------|------|-------------|-------------|
| id | TEXT | PK | UUID |
| task_id | TEXT | NOT NULL, FK → tasks(id) ON DELETE CASCADE | Which task |
| postponed_at | TEXT | NOT NULL | When the user postponed |
| original_due | TEXT | NOT NULL | Due date before postpone |
| new_due | TEXT | NOT NULL | Due date after postpone |
| reason | TEXT | | User-provided reason |
| duration_minutes | INTEGER | NOT NULL | `new_due - original_due` in minutes |

**Index:** `idx_postpone_task_id` on `(task_id)`

### task_history

Immutable audit log of all state changes. Powers the history/statistics view.

| Column | Type | Constraints | Description |
|--------|------|-------------|-------------|
| id | TEXT | PK | UUID |
| task_id | TEXT | NOT NULL, FK → tasks(id) ON DELETE CASCADE | Which task |
| action | TEXT | NOT NULL | `created` \| `completed` \| `skipped` \| `cancelled` \| `postponed` \| `reactivated` \| `updated` |
| details | TEXT | | JSON object with action-specific data |
| created_at | TEXT | NOT NULL | When this event occurred |

The `details` field contains context per action type:
- `completed`: `{ "completed_at": "..." }`
- `postponed`: `{ "from": "...", "to": "...", "reason": "..." }`
- `updated`: `{ "changed_fields": { "title": { "old": "...", "new": "..." } } }`

**Index:** `idx_history_task_id` on `(task_id)`, `idx_history_created_at` on `(created_at)`

### task_templates

Reusable templates for creating task trees.

| Column | Type | Constraints | Description |
|--------|------|-------------|-------------|
| id | TEXT | PK | UUID |
| name | TEXT | NOT NULL | Template name |
| description | TEXT | | What this template is for |
| group_id | TEXT | FK → task_groups(id) ON DELETE SET NULL | Default group for instantiated tasks |
| created_at | TEXT | NOT NULL | ISO 8601 UTC |
| updated_at | TEXT | NOT NULL | ISO 8601 UTC |

### task_template_items

Individual items within a template, forming a tree.

| Column | Type | Constraints | Description |
|--------|------|-------------|-------------|
| id | TEXT | PK | UUID |
| template_id | TEXT | NOT NULL, FK → task_templates(id) ON DELETE CASCADE | Parent template |
| parent_item_id | TEXT | FK → task_template_items(id) ON DELETE CASCADE | Parent item (tree structure) |
| title | TEXT | NOT NULL | Task title when instantiated |
| description | TEXT | | |
| relative_due_offset_days | INTEGER | | Days from activation date (0 = same day, 14 = two weeks later) |
| priority | TEXT | NOT NULL DEFAULT 'none' | |
| tags | TEXT | | JSON array |
| notes | TEXT | | |
| custom_fields | TEXT | | JSON object |
| sort_order | INTEGER | NOT NULL DEFAULT 0 | Order among siblings |

### settings

Application settings as key-value pairs.

| Column | Type | Constraints | Description |
|--------|------|-------------|-------------|
| key | TEXT | PK | Setting identifier |
| value | TEXT | NOT NULL | JSON-encoded value |

**Predefined keys:**

| Key | Default | Description |
|-----|---------|-------------|
| `day_start_hour` | `0` | Hour (0-6) at which a new "day" begins |
| `default_view` | `"week"` | View shown on launch: `week` \| `month` \| `day` \| `list` |
| `notification_enabled` | `true` | Master notification toggle |
| `notification_advance_minutes` | `60` | How far in advance to notify |

## Design Notes

### Custom Fields

Custom fields use a JSON column (`custom_fields TEXT`) rather than an EAV (Entity-Attribute-Value) pattern. Trade-offs:

- **Pros**: simple to implement, no extra tables/joins, flexible schema, SQLite has JSON functions (`json_extract`) for querying
- **Cons**: no type enforcement, no cross-task field schema consistency
- **Sufficient for personal use** where the user defines their own conventions

### Denormalized Postpone Counters

`tasks.postpone_count` and `tasks.total_postpone_minutes` are denormalized from `postpone_records`. They exist for quick display without aggregation queries. They are updated transactionally alongside `postpone_records` inserts.

### Soft Delete vs Hard Delete

Tasks are **never hard-deleted** by default. Cancellation sets `status = 'cancelled'`. A periodic cleanup or explicit "purge" action can remove very old cancelled tasks if needed.

### Tree Integrity

`parent_id` uses `ON DELETE CASCADE` — deleting a parent deletes all descendants. The CLI prompts for confirmation (with a `--yes` flag to skip); the future GUI shows a confirmation dialog.
