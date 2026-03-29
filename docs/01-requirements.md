# Requirements Specification

## 1. Overview

Ultra Todo is a personal life tracker for managing recurring and one-off life events. It focuses purely on **temporal task management** — tracking what needs to be done and when, with full history of completions, postponements, and skips.

It is **not** a document manager, financial tracker, or collaboration tool. External tools handle those concerns; Ultra Todo links to them via URL references.

### 1.1 Development Strategy

The project follows a **CLI-first** approach:

- **Phase A (CLI)**: A complete command-line application. All business logic lives in a shared Rust core library (`ultra-todo-core`), with a CLI binary (`ultra-todo-cli`) as the first adapter. All acceptance testing is automated via CLI commands.
- **Phase B (GUI)**: A desktop GUI application built with Tauri + React, consuming the same core library. Adds calendar views, system tray, and macOS notifications. No core logic migration required.

This document covers the full product vision. Features are tagged with their phase:
- **(A)** = CLI phase (MVP)
- **(B)** = GUI phase (future)
- **(A+B)** = relevant to both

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

```
                 ┌─────────┐
          ┌──────│ pending  │──────┐
          │      └────┬────┘      │
          │           │ (due date │
          │           │ reached)  │
          │      ┌────▼────┐      │
          │      │  active  │      │
          │      └────┬────┘      │
          │           │ (due date │
          │           │ passed)   │
          │      ┌────▼────┐      │
          ├──────│ overdue  │──────┤
          │      └────┬────┘      │
          │           │           │
    ┌─────▼───┐ ┌────▼────┐ ┌───▼──────┐
    │completed│ │ skipped  │ │cancelled │
    └─────────┘ └─────────┘ └──────────┘
```

State transitions:
- **pending → active**: automatic, when current time enters the "due window"
- **active → overdue**: automatic, when due date passes
- **pending/active/overdue → completed**: user marks as done
- **pending/active/overdue → skipped**: user skips this instance (recurring tasks only)
- **pending/active/overdue → cancelled**: user cancels the task
- **postpone**: not a state change — modifies `due_at` and logs a postpone record; task remains in its current state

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

### 3.1 Recurrence Rules

A task can have a recurrence rule defining its repeat pattern:
- **Interval**: every N `days` / `weeks` / `months` / `years`
- **Anchor date**: the reference start date for the cycle

Examples:
- Change bed sheets: every 2 weeks
- Annual eye exam: every 1 year
- Quarterly review: every 3 months

### 3.2 Anchor Mode

| Mode | Behavior | Best For |
|------|----------|----------|
| **fixed** | Next instance calculated from original anchor date, regardless of completion date | Externally scheduled events (checkups, renewals) |
| **floating** | Next instance calculated from actual completion/skip date | State-driven tasks (cleaning, maintenance) |

Example with "every 2 weeks", anchor March 1:
- Fixed: Mar 1 → Mar 15 → Mar 29 → ... (regardless of when completed)
- Floating: complete on Mar 18 → next due Apr 1 (2 weeks from completion)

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

### 4.1 Task Commands

```
utd add <title> [options]          Create a task
utd edit <id> [options]            Edit a task's fields
utd delete <id>                    Delete a task (with confirmation if it has children)
utd show <id>                      Show full task detail including history
utd complete <id>                  Mark task as completed
utd skip <id>                      Skip this instance
utd cancel <id>                    Cancel a task
utd postpone <id> --to <date> [--reason <text>]
utd undo                           Undo the last operation
```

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
utd add <title> --recur <interval> --anchor <fixed|floating>
    e.g. utd add "换床单" --due 2026-04-12 --recur "2 weeks" --anchor floating
utd upcoming --from <date> --to <date>
    Show real + projected recurring tasks in a date range
```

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

## 5. GUI Interface (B) — Future Phase

These requirements are deferred to the GUI phase. They are documented here for completeness and to ensure the core library API supports them.

### 5.1 Views

- **Week view** (primary): 7-day grid, tasks on due dates, overdue floats to today
- **Month view**: calendar grid with task density per day
- **Day view**: single-day detailed task list
- **List view**: traditional sorted/filtered list (already available via CLI, GUI adds drag-and-drop)
- **History / Statistics view**: visual charts, date range selector

### 5.2 Overdue Task Handling (visual)

- Overdue tasks **float to today** in all views (not left on their original date)
- They appear at the **top** of the day, visually distinct (red accent)
- **Batch operations** via GUI: postpone all to today, skip all, process individually

### 5.3 System Tray & Notifications

- App runs as tray-resident, showing badge/indicator for due/overdue tasks
- macOS notifications triggered when a task becomes due or overdue
- Advance notice time configurable

### 5.4 Undo (GUI)

- Toast notification with undo button, ~10 second window
- (CLI undo is a command: `utd undo`)

## 6. Overdue Task Handling (A+B)

Core behavior (applies to both CLI and GUI):
- Tasks past their `due_at` with status `pending` or `active` are automatically marked `overdue`
- Overdue tasks sort to the top in all listings
- Batch processing: `utd list --overdue` shows all overdue tasks; batch skip/postpone via scripting

CLI-specific:
- `utd list` always shows overdue tasks first with a red `[OVERDUE]` marker
- `utd list --overdue` filters to overdue only

GUI-specific (Phase B):
- Overdue tasks float to today in calendar views
- Batch action bar for visual batch processing

## 7. Undo (A)

- `utd undo` reverts the last destructive operation (complete, skip, cancel, postpone, delete)
- Only the single most recent operation is undoable (not a full undo stack)
- Undo restores the task's previous state and removes the corresponding history entry
- If no undoable operation exists, prints a message

## 8. Task Templates (A)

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

## 9. Settings (A)

Stored in the `settings` table as key-value pairs.

| Key | Default | Description |
|-----|---------|-------------|
| `day_start_hour` | `0` | Hour (0-6) at which a new "day" begins |
| `default_list_sort` | `"due"` | Default sort field for `utd list` |
| `notification_advance_minutes` | `60` | (Used in GUI phase) How far in advance to notify |

Managed via:
```
utd config set day_start_hour 4
utd config get day_start_hour
utd config list
```

## 10. Data Management (A)

### 10.1 Storage
- Local SQLite database
- Single file, portable
- Default location: `~/.local/share/ultra-todo/ultra-todo.db` (XDG compliant)

### 10.2 Export
- **JSON**: `utd export json` — full data export for backup and migration
- **iCal (.ics)**: `utd export ical` — tasks mapped to VTODO entries for calendar import

### 10.3 Backup
- SQLite file can be directly copied for backup
- `utd export json` produces a complete snapshot at any time

## 11. Non-Goals (Explicitly Out of Scope)

- Document/attachment management (use Paperless-ngx)
- Financial tracking / subscription cost analysis
- Multi-user / collaboration / sharing
- Natural language input parsing
- Calendar sync (Google Calendar / Apple Calendar)
- Email / Telegram notifications (future, behind server component)
