# Ultra Todo — Personal Life Tracker

A CLI-first personal life tracker built in Rust, designed to manage recurring life events (health checkups, household chores, etc.) with full history tracking, postpone accountability, and flexible scheduling.

## Philosophy

- **Unix principle**: do one thing well — manage *when* to do things, not *how*
- **CLI-first**: core library + CLI as the first consumer; GUI layered on top later via Tauri
- **Hexagonal architecture**: business logic lives in a shared Rust library (`ultra-todo-core`), adapters (CLI, GUI) are thin shells
- Attachments, documents, and financial tracking are delegated to specialized tools
- External references (URLs) connect tasks to other systems

## What makes Ultra Todo different from Taskwarrior

| Capability | Taskwarrior | Ultra Todo |
|------------|-------------|------------|
| Postpone accountability | No tracking — just changes the due date | First-class: count, cumulative duration, reason, full history |
| Skip vs Complete | No distinction | `skip` is a separate operation with its own semantics |
| Recurrence anchor modes | Single mode (≈ floating) | `fixed` (schedule-driven) and `floating` (completion-driven) |
| Future recurrence projection | Not visible | Virtual projection of future instances for date-range queries |
| Task templates | Not built-in | Template system for recurring task trees |

## Document Index

| Document | Description |
|----------|-------------|
| [00-agent-roles.md](./00-agent-roles.md) | Agent responsibilities (A: requirements, B: review, C: coding) and workflow |
| [01-requirements.md](./01-requirements.md) | Complete requirements specification |
| [02-data-model.md](./02-data-model.md) | Database schema and entity relationships |
| [03-architecture.md](./03-architecture.md) | Technical architecture: Cargo workspace, core library, CLI, future GUI |
| [04-milestones.md](./04-milestones.md) | Incremental milestones with CLI-testable acceptance criteria |
| [05-user-requirements-raw.md](./05-user-requirements-raw.md) | 用户原始需求记录（中文），供 Agent B 对比审核 |

## Key Design Decisions

1. **CLI-first, GUI-second**: Build the complete core + CLI first. GUI (Tauri + React) is a separate future phase that imports the same core library — zero migration cost.
2. **Recurrence model**: Rolling generation (only the next instance exists in DB) + virtual projection for date-range queries
3. **Anchor modes**: `fixed` (schedule-driven, e.g. annual checkup) vs `floating` (completion-driven, e.g. bed sheets)
4. **Three distinct actions**: Complete / Postpone (tracked) / Skip — each with different semantics and history impact
5. **Custom fields**: JSON column per task for user-defined key-value metadata
6. **Task groups**: Color-coded grouping for visual organization (one group per task)
7. **Templates**: Manually triggered, create a full subtask tree from a predefined template

## Development Phases (High Level)

```
Phase A: CLI Application (current focus)
  └── Cargo workspace: ultra-todo-core (library) + ultra-todo-cli (binary)
  └── All business logic, fully testable via command line

Phase B: GUI Application (future)
  └── Add ultra-todo-gui crate (Tauri + React)
  └── Tauri commands = thin wrappers calling ultra-todo-core
  └── Calendar views, system tray, macOS notifications
```
