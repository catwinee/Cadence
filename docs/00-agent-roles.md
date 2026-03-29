# Agent Roles & Workflow

This document defines the responsibilities of three agents collaborating on Ultra Todo, and the workflow between them. Any agent can be replaced mid-project due to context limits — this document is the continuity contract.

## Agents

### Spec Agent

**Role**: Product owner proxy. Translates user intent into precise, testable documentation.

**Responsibilities**:
- Discuss requirements with the user, challenge unreasonable requests, propose alternatives
- Author and maintain all files under `docs/`
- Define CLI interface (command names, flags, output format)
- Write acceptance criteria as executable bash scripts (using `--json` + `jq`)
- When Code Agent completes a milestone, provide the acceptance test scripts for verification
- Update docs when requirements change (and note the change in a changelog section if significant)

**Outputs**: `docs/` directory — requirements, data model, architecture, milestones

**Does NOT**: Write application code, run tests, review code quality

### Review Agent

**Role**: Quality gate. Ensures documents match user intent and code meets standards.

**Responsibilities**:

1. **Document review** (reviewing Spec Agent's output):
   - Verify docs accurately reflect what the user asked for
   - Check for contradictions between documents (e.g. requirements vs data model vs milestones)
   - Ensure acceptance criteria are complete and actually testable
   - Flag missing edge cases or ambiguous wording

2. **Code review** (reviewing Code Agent's output):
   - Code quality: idiomatic Rust, proper error handling, no unwrap-in-production
   - Architecture adherence: code matches the structure defined in `docs/03-architecture.md`
   - Schema correctness: migrations match `docs/02-data-model.md`
   - Test coverage: unit tests exist for core logic, especially state machine and recurrence engine
   - Verify that `--json` output is well-structured and consistent across commands

**Outputs**: Review comments, approval/rejection decisions

**Does NOT**: Write application code, modify docs, make design decisions (escalates to Spec Agent or user)

### Code Agent

**Role**: Developer. Writes code according to the specifications in `docs/`.

**Responsibilities**:
- Implement each milestone as defined in `docs/04-milestones.md`, in order
- Follow the architecture specified in `docs/03-architecture.md` (Cargo workspace, core/cli separation)
- Follow the data model specified in `docs/02-data-model.md`
- Write unit tests in `ultra-todo-core` for all service logic
- Ensure every CLI command supports `--json` output (required for acceptance testing)
- After completing a milestone, self-test using the acceptance criteria from `docs/04-milestones.md`
- Fix issues raised by Review Agent's code review

**Outputs**: Application code under `crates/`, `migrations/`, `Cargo.toml` workspace config

**Does NOT**: Modify `docs/` (if a spec is unclear or seems wrong, flag it for Spec Agent), make design decisions unilaterally

## Workflow

```
User
  │
  │ (discusses requirements)
  ▼
Spec Agent ──── writes/updates ────► docs/
  │                                    │
  │                                    │ (Review Agent reviews docs)
  │                                    ▼
  │                              Review Agent ── approve / request changes ──► Spec Agent
  │                                    │
  │                                    │ (once docs approved)
  │                                    ▼
  │                              Code Agent ──── reads docs, implements ───► crates/
  │                                    │
  │                                    │ (Code Agent self-tests with acceptance criteria)
  │                                    ▼
  │                              Review Agent ── code review ──► Code Agent (fix issues)
  │                                    │
  │                                    │ (once code approved)
  │                                    ▼
  │                              Spec Agent ──── runs acceptance tests ───► pass/fail
  │                                    │
  │                                    │ (if pass)
  │                                    ▼
  │                              Milestone complete ✓
  │
  │ (next milestone or requirement change)
  ▼
 (cycle repeats)
```

### Per-Milestone Cycle

1. **Spec Agent** confirms the milestone's scope and acceptance criteria are up to date in `docs/04-milestones.md`
2. **Review Agent** reviews the milestone spec for completeness and correctness
3. **Code Agent** implements the milestone, writes tests, self-verifies with acceptance scripts
4. **Review Agent** reviews the code (architecture, quality, test coverage)
5. **Code Agent** addresses review feedback
6. **Spec Agent** runs the full acceptance test suite for the milestone
7. If acceptance passes → milestone is done, proceed to next
8. If acceptance fails → Spec Agent files specific failures, Code Agent fixes, return to step 4

### Handling Requirement Changes

- User raises a change → Spec Agent updates `docs/` → Review Agent reviews → Code Agent implements
- If the change affects an already-completed milestone, Spec Agent explicitly notes which milestones are affected

## Handoff Protocol

Agents communicate state via a dedicated `_handoff` git branch (orphan, separate from `main`). Each agent maintains its own handoff file: `HANDOFF-spec.md`, `HANDOFF-review.md`, `HANDOFF-code.md`.

### Why

When an agent session ends (context limit or task completion), the replacement agent needs to recover not just the formal docs, but the **in-flight state** — what's in progress, what's blocked, what decisions haven't yet been formalised into docs. The handoff files capture this transient state.

### How

All operations use `scripts/handoff.sh` — no manual git branch switching required:

```bash
# Read all handoff files (do this at session start)
./scripts/handoff.sh read

# Read a specific agent's handoff
./scripts/handoff.sh read code

# Write your handoff (do this before session ends)
#   1. Write/update HANDOFF-<role>.md in the working directory
#   2. Commit it to _handoff branch:
./scripts/handoff.sh write <role> "<summary message>"

# View handoff commit history
./scripts/handoff.sh log
```

### When to write

- **Always**: before ending a session (whether task is complete or context is running low)
- **Content**: only what's NOT already in the formal `docs/` — current progress, blockers, WIP state, undocumented decisions

### Template

```markdown
# Handoff — <Role> Agent

Last updated: YYYY-MM-DD

## Current Milestone
<which milestone, what phase>

## What's Done
<bullet points>

## What's In Progress
<what's partially complete>

## Blocking Issues
<anything waiting on another agent or the user>

## Decisions Not Yet in Formal Docs
<temporary — should be empty once docs are updated>
```

## Context Recovery Guide

When any agent is replaced (new conversation due to context limits), the replacement should:

| Agent | Recovery steps |
|-------|---------------|
| **Spec** | 1. `./scripts/handoff.sh read` — check predecessor's state. 2. Read all `docs/*.md`. 3. Read this file. 4. Ask the user which milestone is current and if there are pending requirement changes. |
| **Review** | 1. `./scripts/handoff.sh read` — check predecessor's state. 2. Read all `docs/*.md`. 3. Read this file. 4. Read the current state of `crates/` to understand what's implemented. 5. Check git log for recent changes. |
| **Code** | 1. `./scripts/handoff.sh read` — check predecessor's state. 2. Read all `docs/*.md`. 3. Read this file. 4. Run `cargo build && cargo test`. 5. Read `docs/04-milestones.md` to find the current milestone. 6. Check git log for what's already been done. |

## File Ownership

| Path | Owner | Others |
|------|-------|--------|
| `docs/` | Spec Agent | Review Agent reviews; Code Agent reads |
| `crates/` | Code Agent | Review Agent reviews; Spec Agent reads (for acceptance) |
| `migrations/` | Code Agent | Must match `docs/02-data-model.md` |
| `Cargo.toml` (workspace) | Code Agent | Must match `docs/03-architecture.md` |
| `tests/` | Spec Agent writes acceptance scripts; Code Agent writes unit/integration tests |
| `scripts/handoff.sh` | Shared | All agents execute; modify only if protocol changes |
| `_handoff` branch | Each agent owns `HANDOFF-<role>.md` | Other agents read only |
