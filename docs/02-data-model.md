# Data Model

## Overview

All data is stored in a single SQLite database file. This schema is defined in `ultra-todo-core` and shared by both the CLI and future GUI adapters.

- **Primary keys**: UUIDs stored as TEXT for portability
- **Timestamps**: ISO 8601 strings in UTC
- **Default location**: `~/.local/share/ultra-todo/ultra-todo.db` (XDG compliant)
- **Override**: `--db <path>` CLI flag or `ULTRA_TODO_DB` environment variable

## Entity Relationships

- `task_groups` 1:N `tasks` (via `tasks.group_id`)
- `tasks` self-referencing 1:N (via `tasks.parent_id`, tree structure)
- `tasks` 1:N `postpone_records`, `task_history` (via `task_id`, cascade delete)
- `tasks` N:1 `recurrence_rules` (via `tasks.recurrence_rule_id`)
- `task_templates` 1:N `task_template_items` (via `template_id`, cascade delete)
- `task_template_items` self-referencing (via `parent_item_id`, tree structure)
- `settings` — standalone key-value store, no FKs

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
| status | TEXT | NOT NULL DEFAULT 'pending' | `pending` \| `completed` \| `skipped` \| `cancelled` (overdue is computed at query time, not stored) |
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
- `idx_tasks_status` on `(status)` — filter by stored status (pending, completed, etc.)
- `idx_tasks_due_at` on `(due_at)` — calendar queries
- `idx_tasks_parent_id` on `(parent_id)` — subtask lookups
- `idx_tasks_group_id` on `(group_id)` — group filtering
- `idx_tasks_status_due` on `(status, due_at)` — "what's due today" queries

### recurrence_rules

Defines the repeat pattern for a recurring task. The `pattern` column stores a JSON object whose `type` field determines the pattern variant. This extensible design allows new pattern types to be added without schema migrations.

| Column | Type | Constraints | Description |
|--------|------|-------------|-------------|
| id | TEXT | PK | UUID |
| pattern | TEXT | NOT NULL | JSON object defining the recurrence pattern (see below) |
| anchor_mode | TEXT | NOT NULL | `fixed` \| `floating` (calendar-pattern types are always `fixed`) |
| anchor_date | TEXT | NOT NULL | The reference start date (ISO 8601) |
| created_at | TEXT | NOT NULL | ISO 8601 UTC |

#### Pattern JSON Schema

Each pattern type has a `type` discriminator and type-specific fields:

```json
// Simple Interval (A5)
{"type": "simple", "value": 2, "unit": "week"}
// units: "day" | "week" | "month" | "year"

// Weekly on Specific Days (A5b)
{"type": "weekly_on_days", "days": ["mon", "wed", "fri"]}

// Monthly on Day (A5b)
{"type": "monthly_on_day", "day": 15}

// Monthly on Nth Weekday (A5b)
{"type": "monthly_on_nth_weekday", "nth": "first", "weekday": "mon"}
// nth: "first" | "second" | "third" | "fourth" | "last"

// Yearly on Lunar Date (A5b)
{"type": "yearly_lunar", "month": 8, "day": 15, "leap_month": false}
```

#### How next instance is calculated

**Simple Interval:**
```
if anchor_mode == "fixed":
    next_due = anchor_date + N * interval
    where N is the smallest integer such that next_due > now

if anchor_mode == "floating":
    next_due = last_completed_or_skipped_at + interval
```

**Weekly on Days:** next occurrence of any specified weekday after the current instance's date.

**Monthly on Day:** same day of the next month. If the day exceeds the month's length, use the last day of that month.

**Monthly on Nth Weekday:** the Nth occurrence of the specified weekday in the next month.

**Yearly Lunar Date:** convert the lunar date to Gregorian for the next year. If `leap_month` is false (default), use the regular month; if true, prefer the leap month variant when it exists in a given year, falling back to the regular month otherwise.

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

| Key | Default | Phase | Description |
|-----|---------|-------|-------------|
| `day_start_hour` | `0` | A | Hour (0-6) at which a new "day" begins (affects overdue computation) |
| `default_list_sort` | `"due"` | A | Default sort field for `utd list` |
| `default_view` | `"week"` | B | Default GUI view on launch: `week` \| `month` \| `day` \| `list` |
| `notification_enabled` | `true` | B | Master notification toggle |
| `notification_advance_minutes` | `60` | B | How far in advance to send notification |

Phase B+C keys are defined in the schema from the start but unused by the CLI. This avoids a migration when later phases begin.

## Design Notes

### Custom Fields

Custom fields use a JSON column (`custom_fields TEXT`) rather than an EAV (Entity-Attribute-Value) pattern. Trade-offs:

- **Pros**: simple to implement, no extra tables/joins, flexible schema, SQLite has JSON functions (`json_extract`) for querying
- **Cons**: no type enforcement, no cross-task field schema consistency
- **Sufficient for personal use** where the user defines their own conventions

### Denormalized Postpone Counters

`tasks.postpone_count` and `tasks.total_postpone_minutes` are denormalized from `postpone_records`. They exist for quick display without aggregation queries. They are updated transactionally alongside `postpone_records` inserts.

### Cancel vs Delete

Two distinct operations exist:

- **Cancel** (`utd cancel`): Sets `status = 'cancelled'`. Task stays in the database. History is preserved. This is the **default way to dismiss a task** — it shows up in `utd list --all` and `utd history`.
- **Delete** (`utd delete`): Hard-removes the task row from the database. `ON DELETE CASCADE` removes children and associated `postpone_records` and `task_history` entries. This is a **destructive escape hatch** for removing test data, duplicates, or mistakes. Not reversible via `utd undo`.

In normal usage, tasks should be cancelled, not deleted. Delete is reserved for data hygiene.

### Tree Integrity

`parent_id` uses `ON DELETE CASCADE` — deleting a parent deletes all descendants. The CLI prompts for confirmation (with a `--yes` flag to skip); the future GUI shows a confirmation dialog.
