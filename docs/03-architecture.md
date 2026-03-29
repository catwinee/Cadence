# Technical Architecture

## Strategy: CLI → TUI → GUI

The project follows a **Hexagonal Architecture** (Ports and Adapters) with three adapter phases:

1. **`ultra-todo-core`** — Rust library crate containing all business logic, data access, and models. No I/O assumptions (no CLI formatting, no TUI/GUI framework dependencies).
2. **`ultra-todo-cli`** — (Phase A) Rust binary crate. Thin adapter that parses CLI args (via `clap`) and calls core functions. First consumer of core.
3. **`ultra-todo-tui`** — (Phase B) Rust binary crate. Terminal user interface via `ratatui` + `crossterm`. Primarily exploratory: validates view design and keyboard shortcuts for Phase C. Usable as a terminal interface but expected to be superseded by the GUI.
4. **`ultra-todo-gui`** — (Phase C, future) Tauri application. Thin adapter that exposes core functions as Tauri commands. Third consumer of core.

Layering: all three adapters depend on `ultra-todo-core` (Rust library: services, models, repository, migrations). Core owns the SQLite DB connection.

## Cargo Workspace Layout

```
ultra-todo/
├── Cargo.toml                    # Workspace root
├── docs/                         # Project documentation
├── crates/
│   ├── ultra-todo-core/          # Library crate
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs            # Public API re-exports
│   │       ├── models/
│   │       │   ├── mod.rs
│   │       │   ├── task.rs       # Task, CreateTaskInput, UpdateTaskInput, TaskFilter
│   │       │   ├── group.rs      # TaskGroup, CreateGroupInput
│   │       │   ├── recurrence.rs # RecurrencePattern (enum), RecurrenceRule, AnchorMode, ProjectedTask
│   │       │   ├── template.rs   # TaskTemplate, TaskTemplateItem
│   │       │   ├── history.rs    # TaskHistoryEntry, PostponeRecord
│   │       │   └── settings.rs   # Settings keys and types
│   │       ├── services/
│   │       │   ├── mod.rs
│   │       │   ├── task_service.rs       # CRUD, state transitions, tree ops
│   │       │   ├── recurrence_engine.rs  # Next instance calc, projection
│   │       │   ├── history_service.rs    # Audit log, statistics
│   │       │   ├── template_service.rs   # Template CRUD, activation
│   │       │   ├── export_service.rs     # JSON and iCal export
│   │       │   ├── undo_service.rs       # Capture + revert operations
│   │       │   └── settings_service.rs   # Config get/set
│   │       ├── repo/
│   │       │   ├── mod.rs
│   │       │   ├── task_repo.rs
│   │       │   ├── group_repo.rs
│   │       │   ├── recurrence_repo.rs
│   │       │   ├── history_repo.rs
│   │       │   ├── template_repo.rs
│   │       │   └── settings_repo.rs
│   │       ├── db.rs             # Database initialization, connection pool
│   │       ├── migrations.rs     # Migration runner
│   │       └── error.rs          # Error types
│   │
│   ├── ultra-todo-cli/           # Binary crate (Phase A)
│   │   ├── Cargo.toml            # Depends on ultra-todo-core, clap, colored
│   │   └── src/
│   │       ├── main.rs           # Entry point, clap setup
│   │       ├── commands/
│   │       │   ├── mod.rs
│   │       │   ├── task.rs       # add, edit, delete, show, complete, skip, cancel, postpone
│   │       │   ├── list.rs       # list with filters and sorting
│   │       │   ├── group.rs      # group add/list/edit/delete
│   │       │   ├── recurrence.rs # upcoming
│   │       │   ├── template.rs   # template create/add-item/list/show/activate/delete
│   │       │   ├── history.rs    # history, stats
│   │       │   ├── export.rs     # export json/ical
│   │       │   ├── config.rs     # config get/set/list
│   │       │   └── undo.rs       # undo
│   │       └── output.rs         # Formatting: table, tree, colorized, --json
│   │
│   └── ultra-todo-tui/           # Binary crate (Phase B)
│       ├── Cargo.toml            # Depends on ultra-todo-core, ratatui, crossterm
│       └── src/
│           ├── main.rs           # Entry point, event loop
│           ├── app.rs            # TUI application state, view routing
│           ├── views/
│           │   ├── mod.rs
│           │   ├── week.rs       # Week calendar grid
│           │   ├── month.rs      # Month overview grid
│           │   ├── day.rs        # Day detail view
│           │   ├── list.rs       # Filterable task list
│           │   └── detail.rs     # Task detail panel
│           ├── widgets/          # Reusable ratatui widgets
│           │   ├── mod.rs
│           │   ├── task_row.rs   # Single task row with group color
│           │   └── calendar.rs   # Calendar grid widget
│           └── keybindings.rs    # Keyboard shortcut definitions
│
├── migrations/                   # SQL migration files (embedded in core at compile time)
│   ├── 001_initial_schema.sql
│   ├── 002_add_templates.sql
│   └── ...
│
└── tests/                        # Integration tests (invoke CLI binary)
    ├── test_task_crud.sh
    ├── test_recurrence.sh
    ├── test_postpone.sh
    └── ...
```

## Core Library API Design

The core library exposes a high-level `App` struct that owns the database connection and provides all operations:

```rust
pub struct App {
    db: Connection,
}

impl App {
    pub fn new(db_path: &Path) -> Result<Self>;
    pub fn new_in_memory() -> Result<Self>;  // for testing

    /// Resolve an ID prefix to a full UUID.
    /// Returns AppError::NotFound if no match, AppError::AmbiguousId if multiple matches.
    pub fn resolve_task_id(&self, prefix: &str) -> Result<String>;
    pub fn resolve_group_id(&self, prefix: &str) -> Result<String>;
    pub fn resolve_template_id(&self, prefix: &str) -> Result<String>;
}
```

### Task Operations

```rust
impl App {
    pub fn create_task(&self, input: CreateTaskInput) -> Result<Task>;
    pub fn update_task(&self, id: &str, input: UpdateTaskInput) -> Result<Task>;
    pub fn delete_task(&self, id: &str) -> Result<DeleteResult>;
    pub fn get_task(&self, id: &str) -> Result<Task>;
    pub fn list_tasks(&self, filter: TaskFilter) -> Result<Vec<Task>>;
    pub fn get_task_tree(&self, id: &str) -> Result<TaskTree>;

    pub fn complete_task(&self, id: &str) -> Result<CompleteResult>;
    pub fn skip_task(&self, id: &str) -> Result<SkipResult>;
    pub fn cancel_task(&self, id: &str) -> Result<Task>;
    pub fn postpone_task(&self, id: &str, new_due: DateTime, reason: Option<&str>) -> Result<Task>;
    pub fn undo(&self) -> Result<UndoResult>;
}
```

### Group Operations

```rust
impl App {
    pub fn create_group(&self, input: CreateGroupInput) -> Result<TaskGroup>;
    pub fn update_group(&self, id: &str, input: UpdateGroupInput) -> Result<TaskGroup>;
    pub fn delete_group(&self, id: &str) -> Result<()>;
    pub fn list_groups(&self) -> Result<Vec<TaskGroup>>;
}
```

### Recurrence & Projection

```rust
impl App {
    pub fn project_recurrences(&self, from: DateTime, to: DateTime) -> Result<Vec<ProjectedTask>>;
}
```

### History & Stats

```rust
impl App {
    pub fn get_task_history(&self, filter: HistoryFilter) -> Result<Vec<TaskHistoryEntry>>;
    pub fn get_stats(&self, filter: StatsFilter) -> Result<Stats>;
}
```

### Templates

```rust
impl App {
    pub fn create_template(&self, input: CreateTemplateInput) -> Result<TaskTemplate>;
    pub fn add_template_item(&self, input: CreateTemplateItemInput) -> Result<TaskTemplateItem>;
    pub fn list_templates(&self) -> Result<Vec<TaskTemplate>>;
    pub fn get_template(&self, id: &str) -> Result<TemplateWithItems>;
    pub fn activate_template(&self, id: &str, target_date: DateTime) -> Result<Vec<Task>>;
    pub fn delete_template(&self, id: &str) -> Result<()>;
}
```

### Export & Settings

```rust
impl App {
    pub fn export_json(&self) -> Result<String>;
    pub fn export_ical(&self) -> Result<String>;

    pub fn get_setting(&self, key: &str) -> Result<Option<String>>;
    pub fn set_setting(&self, key: &str, value: &str) -> Result<()>;
    pub fn list_settings(&self) -> Result<HashMap<String, String>>;
}
```

## CLI Adapter Design

The CLI is a thin translation layer:

```
User input (args) → clap parses → calls App method → formats output → stdout
```

Key crate dependencies:
- **clap** (derive): argument parsing with subcommands
- **colored**: terminal colorization (group colors, overdue highlighting)
- **tabled** or **comfy-table**: table formatting for list output
- **serde_json**: `--json` output mode
- **chrono**: date parsing from user input

### Output Modes

Every command supports two output modes:
1. **Human-readable** (default): colorized, formatted tables/trees
2. **JSON** (`--json` flag): structured JSON for scripting and automated testing

```bash
# Human-readable
$ utd list --group Health
 ID       Title              Due         Priority  Status    Postponed
 a1b2c3   Annual Eye Exam    2026-04-15  medium    [OVERDUE] 2x (+14d)
 d4e5f6   Blood Work         2026-04-20  high      pending   —

# Machine-readable
$ utd list --group Health --json
[{"id":"a1b2c3","title":"Annual Eye Exam","due_at":"2026-04-15T00:00:00Z","status":"pending","is_overdue":true,...}]
```

## Database

### SQLite with rusqlite

- Single-threaded access (adequate for CLI and single-user desktop)
- WAL mode enabled for read concurrency (useful when GUI phase adds background polling)
- Connection managed by `App` struct (created on CLI invocation, held for the command's lifetime)

### Migration Strategy

- SQL files in `migrations/` directory, embedded via `include_str!` at compile time
- A `_migrations` table tracks applied migrations
- On `App::new()`, pending migrations are applied in order within a transaction
- Migrations are forward-only (no down migrations for simplicity)

### Data Location

Default: `~/.local/share/ultra-todo/ultra-todo.db` (XDG Base Directory Specification)

Overridable via:
- `--db <path>` CLI flag
- `ULTRA_TODO_DB` environment variable

## Testing Strategy

### Unit Tests (in core)

Each service and repo module has `#[cfg(test)]` modules using `App::new_in_memory()`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_complete_generates_next_floating_instance() {
        let app = App::new_in_memory().unwrap();
        // create recurring task, complete it, verify next instance
    }
}
```

### Integration Tests (CLI)

Shell scripts or Rust integration tests that invoke the `utd` binary and verify JSON output:

```bash
# Create a task, verify it appears in list
TASK_ID=$(utd add "Test task" --due 2026-04-15 --json | jq -r '.id')
utd show "$TASK_ID" --json | jq -e '.title == "Test task"'
utd complete "$TASK_ID"
utd show "$TASK_ID" --json | jq -e '.status == "completed"'
```

The `--json` flag on every command is critical for automated acceptance testing.

## Key Technical Decisions

### Why a Cargo workspace (not a single crate)

- Clean separation between library and binary
- Core can be tested independently without CLI concerns
- Adding the GUI later is just adding another crate to the workspace
- Enforces that no CLI-specific logic leaks into business rules

### Why rusqlite (not sqlx or diesel)

- Synchronous API matches CLI usage (no async runtime needed)
- Minimal dependencies
- Direct control over SQL (important for migration system)
- Easy to switch to sqlx if async is needed in GUI phase

### Why clap derive (not manual arg parsing)

- Type-safe argument definitions
- Auto-generated help text
- Subcommand support matches our command structure perfectly
- Widely used, well-maintained

## Coding Standards

These are explicit requirements. Review Agent uses them as a checklist; Code Agent must satisfy all before requesting review.

### Build & Lint

| Requirement | Rationale |
|-------------|-----------|
| `cargo build` succeeds with zero errors | Obvious |
| `cargo clippy` produces **zero warnings** | Keeps codebase clean; warnings accumulate fast |
| `cargo test` — **all tests pass** | Pre-commit gate; no "known failures" allowed |

### Code Quality

| Requirement | Rationale |
|-------------|-----------|
| No `.unwrap()` in production code (`crates/*/src/**`, excluding `#[cfg(test)]` blocks) | All errors must propagate via `Result` / `AppError` |
| Prefer `thiserror` for error types, `?` for propagation | Consistent error handling |
| Functions that can fail return `Result<T, AppError>` | Uniform error contract |

### Architectural Boundaries

| Layer | Rule |
|-------|------|
| **Repo** (`repo/*.rs`) | Pure data access — SQL queries, row mapping. No business logic, no validation. |
| **Service / App** (`lib.rs`, `services/*.rs`) | Business logic only. No raw SQL, no `rusqlite` types in signatures. Calls repo methods. |
| **CLI** (`ultra-todo-cli/src/`) | Arg parsing + output formatting only. No business logic. Calls `App` methods. |

### JSON Output

| Requirement | Rationale |
|-------------|-----------|
| `--json` output is valid JSON on **every code path**, including errors | Acceptance tests parse JSON; invalid JSON breaks the pipeline |
| Error responses in `--json` mode follow the envelope defined in `01-requirements.md` §4.9.2 | Consistent structure for automated error-path testing |
| Non-zero exit code on errors, regardless of output mode | Scripts use `$?` to detect failure |

### Test Expectations

| Requirement | Rationale |
|-------------|-----------|
| Unit tests for all core business logic (state transitions, recurrence engine, postpone tracking) | These are correctness-critical; manual testing is insufficient |
| Use `App::new_in_memory()` for unit tests | Fast, isolated, no filesystem side effects |
| All acceptance criteria from `docs/04-milestones.md` must pass before requesting review | The milestone isn't done until the spec says it's done |

## TUI Adapter Design (Phase B)

The TUI runs a persistent event loop, rendering views and handling keyboard input:

```
Event loop: render view → wait for key event → dispatch action → call App method → re-render
```

Key crate dependencies:
- **ratatui**: terminal UI framework (widgets, layout, rendering)
- **crossterm**: cross-platform terminal input/output (raw mode, events, colors)
- **chrono**: date calculations for calendar views

### Architecture Pattern

The TUI follows a lightweight **Elm-like** pattern:

```
State (current view, selected task, filters)
  → render(state) → terminal frame
  → handle_event(key) → update state or call App method → loop
```

The `App` struct from core is held as shared state. Each view (week/month/day/list) is a function that takes `&App` + view state and renders a ratatui `Frame`.

### Design Artifact Output

Phase B produces a **keyboard shortcut reference** and **view layout spec** (committed to `docs/`) that Phase C uses as its UI specification. This bridges the TUI and GUI design.

## Future: GUI Phase Architecture (Phase C)

When the GUI phase begins, add `crates/ultra-todo-gui/`:

```rust
// Tauri command = one-line wrapper around core
#[tauri::command]
fn create_task(app: State<App>, input: CreateTaskInput) -> Result<Task, String> {
    app.create_task(input).map_err(|e| e.to_string())
}
```

The GUI phase adds:
- **Tauri 2.x** shell
- **React + TypeScript** frontend (week/month/day/list views — structure matches TUI views)
- **Zustand** for frontend state
- **System tray** with badge count
- **macOS notifications** via Tauri notification API
- **Tailwind CSS** for styling

The GUI inherits keyboard shortcuts and view structure from Phase B (TUI). None of this requires changes to `ultra-todo-core`. The core library's API is the stable contract between all three adapters.
