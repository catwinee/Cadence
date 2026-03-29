# Requirements Specification

## 1. Overview

Ultra Todo is a personal life tracker for managing recurring and one-off life events. It focuses purely on **temporal task management** — tracking what needs to be done and when, with full history of completions, postponements, and skips.

It is **not** a document manager, financial tracker, or collaboration tool. External tools handle those concerns; Ultra Todo links to them via URL references.

### 1.1 Development Strategy

The project follows a **three-phase adapter strategy** over a shared core library:

- **Phase A (CLI)**: A complete command-line application. All business logic lives in a shared Rust core library (`ultra-todo-core`), with a CLI binary (`ultra-todo-cli`) as the first adapter. All acceptance testing is automated via CLI commands.
- **Phase B (TUI)**: A terminal user interface built with `ratatui` + `crossterm`. Primarily an **exploratory and design-validation exercise**: serves as a functional wireframe that validates information architecture, view layouts, and keyboard shortcuts before committing to the GUI. Provides a usable keyboard-driven interface with calendar views, though it is expected to be superseded by the GUI in Phase C.
- **Phase C (GUI)**: A desktop GUI application built with Tauri + React, consuming the same core library. Adds mouse interaction, system tray, macOS notifications, and drag-and-drop. Inherits keyboard shortcuts and view design from Phase B.

This document covers the full product vision. Features are tagged with their phase:
- **(A)** = CLI phase (MVP)
- **(B)** = TUI phase
- **(C)** = GUI phase (future)
- Combinations like **(A+B)**, **(B+C)** indicate features relevant to multiple phases

## 2. Core Concepts

### 2.1 Task (A)

The fundamental entity. A task represents something that needs attention at a point in time.

Properties:
- **Title** (required)
- **Description** (optional)
- **Due date** (optional — not all tasks are time-bound)
- **Priority**: none / low / medium / high / urgent
- **Tags**: freeform labels for filtering
- **Notes**: additional context
- **External URL**: link to related resources in other tools
- **Custom fields**: user-defined key-value pairs (e.g. `{"doctor": "Dr. Smith", "location": "Room 302"}`)

### 2.2 Task Tree / Subtasks (A)

Tasks form a **tree structure** (parent-child). A task can have multiple children but only one parent.

Use cases:
- Annual checkup → Eye exam, Dental, Blood work
- Home maintenance → Fix faucet, Buy supplies

Depth is unlimited but practically 2-3 levels should suffice.

### 2.3 Task Groups (A)

Tasks belong to a **group** (one-to-one relationship). Groups provide:
- **Color coding** for visual distinction (used in both CLI colorized output and GUI)
- **Logical categorization** (e.g. Health, Household, Personal)
- A default "Ungrouped" group exists for tasks without explicit assignment

### 2.4 Status and State Machine (A)

#### Stored States (in DB)

Four stored states:
- **pending**: task exists and has not been resolved
- **completed**: user marked as done
- **skipped**: user intentionally skipped this cycle (recurring tasks)
- **cancelled**: user dismissed the task permanently

#### Computed Display Status

- **overdue**: any `pending` task whose `due_at < now` (adjusted for `day_start_hour` setting). This is **not stored in the database** — it is computed at query time. In listings and `utd show`, overdue tasks display with an `[OVERDUE]` marker.

This lazy evaluation approach is chosen because the CLI has no background process to eagerly update statuses. Every CLI invocation computes the effective display status from `(stored_status, due_at, now)`.

#### State Transitions

- **pending → completed**: user runs `utd complete`
- **pending → skipped**: user runs `utd skip` (recurring tasks only)
- **pending → cancelled**: user runs `utd cancel`
- **postpone**: not a state change — modifies `due_at` and logs a postpone record; task remains `pending`

Terminal states (`completed`, `skipped`, `cancelled`) cannot be transitioned out of, except via `utd undo`.

#### Phase C Note

The GUI phase may introduce an `active` display state (e.g. "due within the next N hours") for notification triggering. This would also be computed, not stored, and would not affect the core state machine.

### 2.5 Three Core Operations (A)

| Operation | Semantics | History Record | Next Recurrence |
|-----------|-----------|----------------|-----------------|
| **Complete** | Task was done | `completed` event with timestamp | Generated per anchor mode |
| **Postpone** | Task deferred, still needs doing | `postponed` event with old/new dates, reason, duration | No new instance; same task, new date |
| **Skip** | This cycle intentionally not done | `skipped` event with timestamp | Generated per anchor mode |

### 2.6 Postpone Tracking (A)

Each postpone operation records:
- Original due date
- New due date
- Reason (optional)
- Duration (computed)

Aggregated on the task: total postpone count and cumulative postpone duration.

## 3. Recurrence Engine (A)

### 3.1 Recurrence Patterns

A task can have a recurrence rule defining its repeat pattern. The engine supports an extensible set of pattern types:

#### Simple Interval (A5)

Repeat every N units. The most common pattern.
- **Syntax**: `"<N> <unit>"` where unit is `days` / `weeks` / `months` / `years`
- Examples:
  - Change bed sheets: `"2 weeks"`
  - Annual eye exam: `"1 year"`
  - Quarterly review: `"3 months"`

#### Weekly on Specific Days (A5b)

Repeat on specified days of the week.
- **Syntax**: `"weekly <day>,<day>,..."`
- Days: `mon`, `tue`, `wed`, `thu`, `fri`, `sat`, `sun`
- Examples:
  - Gym days: `"weekly mon,wed,fri"`
  - Weekend chores: `"weekly sat,sun"`

#### Monthly on Day (A5b)

Repeat on a specific day of each month.
- **Syntax**: `"monthly <day>"`
- If the day exceeds the month's length (e.g. 31 in February), the task falls on the last day of that month.
- Examples:
  - Payday: `"monthly 15"`
  - Rent due: `"monthly 1"`

#### Monthly on Nth Weekday (A5b)

Repeat on the Nth occurrence of a weekday each month.
- **Syntax**: `"monthly <ordinal> <day>"`
- Ordinals: `first`, `second`, `third`, `fourth`, `last`
- Examples:
  - Monthly review: `"monthly first mon"`
  - Team dinner: `"monthly last fri"`

#### Yearly on Lunar Date (A5b)

Repeat on a specific date in the Chinese lunar (农历) calendar. The system converts the lunar date to the corresponding Gregorian date each year.
- **Syntax**: `"yearly lunar <month>-<day>"`
- Leap month handling: by default, if the specified month has a leap variant in a given year, the task fires on the **regular** (non-leap) month only. Tasks whose original date falls in a leap month can be marked with `--lunar-leap` to prefer the leap month when it exists.
- A lunar calendar conversion library is required (e.g. `chinese-lunisolar-calendar` crate).
- Examples:
  - Mom's birthday: `"yearly lunar 8-15"` (农历八月十五)
  - Spring Festival: `"yearly lunar 1-1"` (农历正月初一)

### 3.2 Anchor Mode

| Mode | Behavior | Best For |
|------|----------|----------|
| **fixed** | Next instance calculated from original anchor date, regardless of completion date | Externally scheduled events (checkups, renewals) |
| **floating** | Next instance calculated from actual completion/skip date | State-driven tasks (cleaning, maintenance) |

Example with "every 2 weeks", anchor March 1:
- Fixed: Mar 1 → Mar 15 → Mar 29 → ... (regardless of when completed)
- Floating: complete on Mar 18 → next due Apr 1 (2 weeks from completion)

**Anchor mode applicability by pattern type:**

| Pattern | Fixed | Floating | Notes |
|---------|-------|----------|-------|
| Simple Interval | Yes | Yes | Both modes make sense |
| Weekly on Days | Fixed only | — | Days of week are inherently calendar-anchored |
| Monthly on Day | Fixed only | — | Calendar date is inherently fixed |
| Monthly on Nth Weekday | Fixed only | — | Calendar position is inherently fixed |
| Yearly Lunar Date | Fixed only | — | Lunar date is inherently calendar-anchored |

Calendar-pattern types (everything except Simple Interval) are implicitly `fixed` — the `--anchor` flag is ignored for these patterns, and they default to `fixed`.

### 3.3 Instance Generation Strategy

- **Storage**: only the current/next instance exists as an actual task record
- **Projection**: `upcoming` command (CLI) and calendar views (GUI) show **virtual projections** of future instances based on the recurrence rule
- **Generation trigger**: when an instance is completed or skipped, the system generates the next instance
- Virtual projections are clearly distinguished from real task instances in output

### 3.4 Recurrence + Postpone Interaction

- Postponing a recurring task **does not** affect the recurrence rule
- For **fixed** anchor: postponing delays this instance, but the next instance still follows the original schedule
- For **floating** anchor: the next instance is calculated from when the task is eventually completed/skipped, not from the postponed due date

## 4. CLI Interface (A)

### 4.0 ID Prefix Matching (A4+)

All commands that accept a task, group, or template `<id>` support **prefix matching**: the user may type the first few characters of the UUID instead of the full value. The system matches if exactly one entity has an ID starting with the given prefix. If the prefix matches zero or multiple entities, an error is returned with code `NOT_FOUND` or `AMBIGUOUS_ID` respectively.

Examples:
```
utd show 550e8400-e29b-41d4-a716-446655440000   # full UUID — always works
utd show 550e                                     # prefix — works if unique
utd show 5                                        # too short / ambiguous → error
```

The `AMBIGUOUS_ID` error code is added to the standard error codes (§4.9.2).

### 4.1 Task Commands

```
utd add <title> [options]          Create a task
  --due <date>                     Due date (ISO 8601 or YYYY-MM-DD)
  --priority <p>                   none | low | medium | high | urgent
  --group <name>                   Assign to a group
  --tags <t1,t2,...>               Comma-separated tags
  --notes <text>                   Freeform notes
  --url <url>                      External URL reference
  --custom-field <key=value>       User-defined field (repeatable)
  --parent <id>                    Create as subtask of <id>
  --recur <pattern>                Recurrence pattern (see §3.1 and §4.5 for syntax)
  --anchor <fixed|floating>        Anchor mode (only for simple interval; see §3.2)
  --lunar-leap                     Lunar date refers to a leap month (see §3.1)
utd edit <id> [options]            Edit a task's fields (same options as add)
utd show <id>                      Show full task detail including history
utd complete <id>                  Mark task as completed
utd skip <id>                      Skip this instance (recurring tasks)
utd cancel <id>                    Soft-delete: set status to cancelled (preserves history)
utd delete <id>                    Hard-delete: permanently remove from DB (for data hygiene)
utd postpone <id> --to <date> [--reason <text>]
utd undo                           Undo the last operation
```

**`cancel` vs `delete`**: These are distinct operations.
- **`cancel`** sets `status = 'cancelled'`. The task remains in the database and its history is preserved. Use for tasks you've decided not to do. Visible in `utd list --all` and `utd history`. This is the normal way to dismiss a task.
- **`delete`** permanently removes the task and its children (`ON DELETE CASCADE`) from the database. History entries for the task are also removed. Use only for erroneous entries, test data, or duplicates. Requires `--yes` confirmation if the task has children.

### 4.2 List & Filter Commands

```
utd list [options]                 List tasks (default: active + overdue)
  --status <s>                     Filter by status
  --group <name>                   Filter by group
  --tag <tag>                      Filter by tag
  --priority <p>                   Filter by priority
  --due-before <date>              Due before date
  --due-after <date>               Due after date
  --overdue                        Show only overdue tasks
  --all                            Include completed/skipped/cancelled
  --sort <field>                   Sort by: due, priority, created, group
  --tree                           Show tasks with subtask tree
```

### 4.3 Subtask Commands

```
utd add <title> --parent <id>      Create a subtask
utd tree <id>                      Show subtask tree for a task
```

### 4.4 Group Commands

```
utd group add <name> --color <hex>
utd group list
utd group edit <id> [--name <n>] [--color <hex>]
utd group delete <id>
```

### 4.5 Recurrence Commands

```
utd add <title> --recur <pattern> --anchor <fixed|floating> [--lunar-leap]
    Simple:       utd add "换床单" --due 2026-04-12 --recur "2 weeks" --anchor floating
    Weekly days:  utd add "健身" --due 2026-04-14 --recur "weekly mon,wed,fri"
    Monthly day:  utd add "发工资" --due 2026-04-15 --recur "monthly 15"
    Monthly nth:  utd add "月度回顾" --due 2026-04-07 --recur "monthly first mon"
    Lunar yearly: utd add "妈妈生日" --due 2026-09-27 --recur "yearly lunar 8-15"
utd upcoming --from <date> --to <date>
    Show real + projected recurring tasks in a date range
```

Note: `--anchor` is only meaningful for Simple Interval patterns. Calendar-pattern types (weekly/monthly/lunar) are implicitly `fixed` (see §3.2). `--lunar-leap` indicates the lunar date refers to a leap month variant.

### 4.6 Template Commands

```
utd template create <name> [--group <name>]
utd template add-item <template-id> <title> [--parent-item <id>] [--offset <days>] [--priority <p>]
utd template list
utd template show <id>
utd template activate <id> --date <date>
utd template delete <id>
```

### 4.7 History & Statistics Commands

```
utd history [--task <id>] [--group <name>] [--action <type>] [--from <date>] [--to <date>]
utd stats [--group <name>] [--from <date>] [--to <date>]
    Shows: completion rate, postpone count/avg duration, per-group breakdown
```

### 4.8 Data & Config Commands

```
utd export json [--output <path>]
utd export ical [--output <path>]
utd config set <key> <value>
utd config get <key>
utd config list
```

### 4.9 Output Formatting

- Default: human-readable, colorized (group colors, overdue in red, priority indicators)
- `--json` flag on any command: machine-readable JSON output (for scripting and testing)
- Overdue tasks are always shown first in listings, with a distinct marker

#### 4.9.1 JSON Output Schema

All `--json` output MUST be valid JSON on every code path, including errors. This is the contract that acceptance tests depend on.

**Task object** (returned by `utd add`, `utd show`, `utd edit`, `utd complete`, `utd cancel`, `utd postpone`; array of these for `utd list`):

```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "title": "Annual Eye Exam",
  "description": "Full eye checkup at City Eye Clinic",
  "parent_id": "optional-parent-uuid",
  "group": {
    "id": "group-uuid",
    "name": "Health",
    "color": "#e74c3c",
    "icon": null,
    "sort_order": 1,
    "created_at": "2026-03-29T12:00:00Z",
    "updated_at": "2026-03-29T12:00:00Z"
  },
  "status": "pending",
  "priority": "medium",
  "tags": ["checkup", "annual"],
  "notes": "Bring insurance card",
  "external_url": "https://example.com/appointment",
  "custom_fields": {"doctor": "Dr. Smith", "location": "Room 302"},
  "due_at": "2026-04-15T00:00:00Z",
  "completed_at": null,
  "postpone_count": 2,
  "total_postpone_minutes": 20160,
  "recurrence": {
    "id": "rule-uuid",
    "pattern": {"type": "simple", "value": 1, "unit": "year"},
    "anchor_mode": "fixed",
    "anchor_date": "2026-04-15T00:00:00Z"
  },
  "is_overdue": true,
  "created_at": "2026-03-01T08:00:00Z",
  "updated_at": "2026-03-29T10:00:00Z"
}
```

Key conventions:
- `group` is **always a nested object** (not just a name string). Tasks without explicit group assignment belong to the built-in "Ungrouped" group, which is serialized like any other group — never `null`.
- `recurrence` is a nested object when the task has a recurrence rule, `null` otherwise. The `pattern` sub-object uses a `type` discriminator (see `02-data-model.md` for all pattern schemas).
- `due_at`, `completed_at`, `created_at`, `updated_at`: ISO 8601 UTC strings. Date-only user input (e.g. `2026-04-15`) is normalized to `2026-04-15T00:00:00Z` on storage.
- `custom_fields` values are JSON values (typically strings, but the schema does not restrict type)
- Optional fields absent from the object use `null` (or are omitted via `skip_serializing_if`)
- `is_overdue` is computed at query time; never stored

**TaskGroup object** (returned by `utd group add`, `utd group edit`; array for `utd group list`):

```json
{
  "id": "group-uuid",
  "name": "Health",
  "color": "#e74c3c",
  "icon": null,
  "sort_order": 1,
  "created_at": "2026-03-29T12:00:00Z",
  "updated_at": "2026-03-29T12:00:00Z"
}
```

**DeleteResult object** (returned by `utd delete`):

```json
{
  "id": "uuid-of-deleted-task",
  "title": "Task title",
  "deleted": true
}
```

**Settings** — `utd config list` returns a flat object: `{"day_start_hour": "0", ...}`. `utd config get` returns the value as a plain JSON string.

#### 4.9.2 JSON Error Format

When `--json` is active and an operation fails, the output MUST still be valid JSON (written to **stdout**, not stderr), following this envelope:

```json
{
  "error": "Human-readable error message",
  "code": "ERROR_CODE"
}
```

Standard error codes:

| Code | When |
|------|------|
| `NOT_FOUND` | Task, group, template, or setting not found |
| `AMBIGUOUS_ID` | ID prefix matches multiple entities |
| `VALIDATION` | Invalid input (bad priority, missing required field, invalid date format) |
| `ALREADY_COMPLETED` | Attempting to complete/skip/cancel a task in a terminal state |
| `DELETE_REQUIRES_CONFIRM` | `utd delete` on a task with children, without `--yes` |
| `NOTHING_TO_UNDO` | `utd undo` with no undoable operation |
| `DATABASE` | SQLite error (should be rare) |
| `INTERNAL` | Unexpected error |

The process exit code MUST be non-zero for errors, regardless of `--json` mode.

Without `--json`, errors are printed to stderr as plain text (current behavior).

## 5. TUI Interface (B)

The TUI is a persistent, keyboard-driven terminal interface for daily use. It also serves as a **functional wireframe** for the GUI phase — validating view layouts, navigation flows, and keyboard shortcuts before committing to a frontend framework.

### 5.1 Views (B)

All views shared between TUI and GUI are defined here. The GUI (Phase C) renders the same views with richer styling and mouse interaction.

- **Week view** (primary): 7-day grid, tasks on due dates, overdue floats to today. Group colors rendered via terminal ANSI colors.
- **Month view**: calendar grid showing task counts/indicators per day. Navigate into a day to see details.
- **Day view**: single-day detailed task list with full task info.
- **List view**: filterable, sortable task list (equivalent to `utd list` but navigable with keyboard).

### 5.2 Keyboard Navigation (B)

The TUI defines the canonical keyboard shortcut set. The GUI (Phase C) inherits these bindings.

- **View switching**: `1` week / `2` month / `3` day / `4` list (or Tab to cycle)
- **Navigation**: arrow keys / `h`/`j`/`k`/`l` to move between days and tasks
- **Actions on selected task**: `c` complete / `s` skip / `p` postpone / `x` cancel / `d` delete / `e` edit / `Enter` show detail
- **Global**: `/` search/filter, `?` help, `q` quit
- **Undo**: `u` (equivalent to `utd undo`)

The exact bindings are finalized during Phase B implementation. The above are initial proposals.

### 5.3 Overdue Task Handling (B+C)

- Overdue tasks **float to today** in all calendar views (not left on their original date)
- They appear at the **top** of the day, visually distinct (red/bold in TUI, red accent in GUI)
- **Batch operations**: select multiple overdue tasks → batch postpone/skip

### 5.4 Design Artifact

Phase B produces a **keyboard shortcut reference** and **view layout specification** document as input for Phase C. This captures:
- Finalized key bindings
- Information density decisions (what fits in each cell/row)
- Navigation flow diagram (view → view transitions)
- Edge cases discovered during TUI use (e.g. long titles, many tasks in one day)

## 6. GUI Interface (C) — Future Phase

These requirements are deferred to the GUI phase. They are documented here for completeness and to ensure the core library API supports them. The GUI inherits the view structure and keyboard shortcuts established in Phase B (TUI).

> **Phase A/B notification gap**: Neither the CLI nor the TUI has a background process for push notifications. Proactive notifications (system tray, macOS Notification Center) arrive in Phase C with the GUI.

### 6.1 GUI-Specific Features

Features that the TUI cannot provide and are exclusive to the GUI:

- **Drag-and-drop** reordering in list and calendar views
- **Mouse interaction** for all operations (click, hover, right-click context menu)
- **System tray** — app runs as tray-resident, showing badge/indicator for due/overdue tasks
- **macOS notifications** triggered when a task becomes due or overdue, advance notice time configurable
- **Undo toast** — notification with undo button, ~10 second window
- **History / Statistics view** — visual charts with date range selector (TUI shows tabular stats; GUI adds graphical charts)
- **Responsive layout** — window resizing, adaptive views

## 7. Overdue Task Handling (A+B+C)

Core behavior (applies to all phases):
- A task is **overdue** when `status == "pending"` and `due_at < now` (adjusted for `day_start_hour`)
- Overdue is a **computed display property**, not a stored status (see §2.4)
- Overdue tasks sort to the top in all listings
- Batch processing: `utd list --overdue` shows all overdue tasks; batch skip/postpone via scripting or TUI

CLI-specific (A):
- `utd list` always shows overdue tasks first with a red `[OVERDUE]` marker
- `utd list --overdue` filters to overdue only

TUI + GUI (Phase B+C):
- Overdue tasks float to today in calendar views (see §5.3)
- Batch action bar for visual batch processing

## 8. Undo (A)

- `utd undo` reverts the last reversible operation (complete, skip, cancel, postpone)
- **`delete` is NOT undoable** — it hard-removes data from the DB. The CLI warns before executing.
- Only the single most recent operation is undoable (not a full undo stack)
- Undo restores the task's previous state and removes the corresponding history entry
- If no undoable operation exists, prints a message

## 9. Task Templates (A)

- A template defines a **tree of task items** with relative properties
- Manually triggered: `utd template activate <id> --date <date>`
- Each template item can specify:
  - Title, description, priority, tags, notes, custom fields
  - Relative due date offset (e.g. "+0 days", "+7 days" from activation date)
  - Parent-child relationships (preserved when instantiated)
- Template belongs to a group (applied to instantiated tasks)

Use case: "Annual Health Checkup" template creates:
```
Annual Checkup (day 0)
├── Eye Exam (day 0)
├── Dental Checkup (day +14)
└── Blood Work Follow-up (day +30)
```

**Templates and recurrence**: Templates create **one-shot task instances**, not recurring tasks. If the user wants an annual checkup every year, they activate the template manually each year. Combining templates with automatic recurrence (e.g. "activate this template every 12 months") is a potential future enhancement but is out of scope for Phase A.

## 10. Settings (A)

Stored in the `settings` table as key-value pairs.

| Key | Default | Phase | Description |
|-----|---------|-------|-------------|
| `day_start_hour` | `0` | A | Hour (0-6) at which a new "day" begins |
| `default_list_sort` | `"due"` | A | Default sort field for `utd list` |
| `default_view` | `"week"` | B+C | Default view on launch: `week` \| `month` \| `day` \| `list` |
| `notification_enabled` | `true` | C | Master notification toggle |
| `notification_advance_minutes` | `60` | C | How far in advance to send notification |

Managed via:
```
utd config set day_start_hour 4
utd config get day_start_hour
utd config list
```

## 11. Data Management (A)

### 11.1 Storage
- Local SQLite database
- Single file, portable
- Default location: `~/.local/share/ultra-todo/ultra-todo.db` (XDG compliant)

### 11.2 Export
- **JSON**: `utd export json` — full data export for backup and migration. This is the **user-required** export format (user asked for "standard format" backup).
- **iCal (.ics)**: `utd export ical` — tasks mapped to VTODO entries for calendar import. This is a **Spec Agent recommendation** accepted by the user as a nice-to-have; lower priority than JSON.

### 11.3 Backup
- SQLite file can be directly copied for backup
- `utd export json` produces a complete snapshot at any time

## 12. Non-Goals (Explicitly Out of Scope)

- Document/attachment management (use Paperless-ngx)
- Full-text search
- Financial tracking / subscription cost analysis
- Multi-user / collaboration / sharing
- Mobile app (Phase A; future via Tauri Mobile)
- Kanban view (Phase A; may add in future)
- Quick capture / global hotkey
- Natural language input parsing
- Calendar sync (Google Calendar / Apple Calendar)
- Email / Telegram notifications (future, behind server component)
- Habit tracking / streak mechanisms (different product concern)
- Task dependencies / blocking relationships (project management, not life tracking)
