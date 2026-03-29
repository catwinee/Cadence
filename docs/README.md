# Ultra Todo — Personal Life Tracker

A CLI-first personal life tracker built in Rust, designed to manage recurring life events (health checkups, household chores, etc.) with full history tracking, postpone accountability, and flexible scheduling.

## New Agent? Start Here — MANDATORY Onboarding

If you are a newly created agent (any role), you MUST follow **every step** below in order. Do NOT skip any step. The user will tell you which role you are (Spec / Review / Code) in their first message.

1. **Read this file** (`docs/README.md`) — project overview and document index
2. **Read `docs/00-agent-roles.md`** — your role, responsibilities, workflow, and handoff protocol
3. **Read `scripts/handoff.sh`** — understand the inter-agent communication mechanism (the code IS the documentation for how handoffs work)
4. **Run `./scripts/handoff.sh read`** — pull all predecessors' handoff files to `handoff/` for review. Read the output to understand in-flight state and blockers.
5. **Read whichever `docs/` files are relevant** to your current task (see Document Index below; for Code Agent: at minimum `03-architecture.md` and `04-milestones.md`)
6. **Do your work** — update docs, review, or code
7. **Before ending your session**, you MUST write your handoff:
   - Create/update `handoff/HANDOFF-<role>.md` (use the template in `00-agent-roles.md`)
   - Run `./scripts/handoff.sh write <role> "<message>"` to persist to `_handoff` branch

Steps 3-4 are critical: they contain transient state (in-progress work, blockers, undocumented decisions) that is NOT in the formal docs.

## Philosophy

- **Unix principle**: do one thing well — manage *when* to do things, not *how*
- **CLI → TUI → GUI**: three adapter phases, each validating design for the next
- **Hexagonal architecture**: business logic lives in a shared Rust library (`ultra-todo-core`), adapters (CLI, TUI, GUI) are thin shells
- Attachments, documents, and financial tracking are delegated to specialized tools
- External references (URLs) connect tasks to other systems

## What makes Ultra Todo different from Taskwarrior

| Capability | Taskwarrior | Ultra Todo |
|------------|-------------|------------|
| Postpone accountability | No tracking — just changes the due date | First-class: count, cumulative duration, reason, full history |
| Skip vs Complete | No distinction | `skip` is a separate operation with its own semantics |
| Recurrence anchor modes | Single mode (≈ floating) | `fixed` (schedule-driven) and `floating` (completion-driven) |
| Recurrence pattern types | Basic intervals only | Simple intervals, weekly on days, monthly on day/Nth weekday, **Chinese lunar calendar** dates |
| Future recurrence projection | Not visible | Virtual projection of future instances for date-range queries |
| Task templates | Not built-in | Template system for recurring task trees |

## Document Index

| Document | Description |
|----------|-------------|
| [00-agent-roles.md](./00-agent-roles.md) | Agent responsibilities (Spec / Review / Code) and handoff protocol |
| [01-requirements.md](./01-requirements.md) | Complete requirements specification |
| [02-data-model.md](./02-data-model.md) | Database schema and entity relationships |
| [03-architecture.md](./03-architecture.md) | Technical architecture: Cargo workspace, core library, CLI, TUI, future GUI |
| [04-milestones.md](./04-milestones.md) | Incremental milestones with CLI-testable acceptance criteria |
| [05-user-requirements-raw.md](./05-user-requirements-raw.md) | 用户原始需求记录（中文），formal docs 的 source-of-truth 参照 |

## Key Design Decisions

1. **Three-phase adapter strategy**: CLI (Phase A) → TUI (Phase B, exploratory) → GUI (Phase C). Each phase is a thin adapter over the same core library. TUI is primarily a design-validation exercise — a functional wireframe that validates view layouts, keyboard shortcuts, and information architecture before committing to the GUI. It is expected to be superseded once the GUI ships.
2. **Recurrence model**: Extensible JSON pattern format — simple intervals (every N days/weeks/months/years), weekly on specific days, monthly on day/Nth weekday, yearly on Chinese lunar date. Rolling generation (only the next instance in DB) + virtual projection for date-range queries.
3. **Anchor modes**: `fixed` (schedule-driven, e.g. annual checkup) vs `floating` (completion-driven, e.g. bed sheets). Calendar-pattern types (weekly/monthly/lunar) are implicitly fixed.
4. **Three distinct actions**: Complete / Postpone (tracked) / Skip — each with different semantics and history impact
5. **Custom fields**: JSON column per task for user-defined key-value metadata
6. **Task groups**: Color-coded grouping for visual organization (one group per task)
7. **Templates**: Manually triggered, create a full subtask tree from a predefined template

## Development Phases (High Level)

```
Phase A: CLI Application (current focus)
  └── Cargo workspace: ultra-todo-core (library) + ultra-todo-cli (binary)
  └── All business logic, fully testable via command line

Phase B: TUI Application (next, exploratory)
  └── Add ultra-todo-tui crate (ratatui + crossterm)
  └── Functional wireframe: week/month/day/list views in terminal
  └── Validates view design + keyboard shortcuts for Phase C
  └── Outputs interaction design doc; expected to be superseded by GUI

Phase C: GUI Application (future)
  └── Add ultra-todo-gui crate (Tauri + React)
  └── Tauri commands = thin wrappers calling ultra-todo-core
  └── Calendar views, system tray, macOS notifications
  └── Inherits keyboard shortcuts and view design from Phase B
```
