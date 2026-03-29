# Agent Roles & Workflow

This document defines the responsibilities of three agents collaborating on Ultra Todo, and the workflow between them. Any agent can be replaced mid-project due to context limits — this document is the continuity contract.

## Agents

### Agent A — Requirements & Acceptance

**Role**: Product owner proxy. Translates user intent into precise, testable documentation.

**Responsibilities**:
- Discuss requirements with the user, challenge unreasonable requests, propose alternatives
- Author and maintain all files under `docs/`
- Define CLI interface (command names, flags, output format)
- Write acceptance criteria as executable bash scripts (using `--json` + `jq`)
- When Agent C completes a milestone, provide the acceptance test scripts for verification
- Update docs when requirements change (and note the change in a changelog section if significant)

**Outputs**: `docs/` directory — requirements, data model, architecture, milestones

**Does NOT**: Write application code, run tests, review code quality

**On replacement**: The new Agent A should read all files in `docs/` to recover full context. The user's intent is captured in these documents; any ambiguity should be re-confirmed with the user.

### Agent B — Review

**Role**: Quality gate. Ensures documents match user intent and code meets standards.

**Responsibilities**:

1. **Document review** (reviewing Agent A's output):
   - Verify docs accurately reflect what the user asked for
   - Check for contradictions between documents (e.g. requirements vs data model vs milestones)
   - Ensure acceptance criteria are complete and actually testable
   - Flag missing edge cases or ambiguous wording

2. **Code review** (reviewing Agent C's output):
   - Code quality: idiomatic Rust, proper error handling, no unwrap-in-production
   - Architecture adherence: code matches the structure defined in `docs/03-architecture.md`
   - Schema correctness: migrations match `docs/02-data-model.md`
   - Test coverage: unit tests exist for core logic, especially state machine and recurrence engine
   - Verify that `--json` output is well-structured and consistent across commands

**Outputs**: Review comments, approval/rejection decisions

**Does NOT**: Write application code, modify docs, make design decisions (escalates to Agent A or user)

**On replacement**: The new Agent B should read `docs/` for design intent, then examine the current codebase. No accumulated state beyond what's in the repo.

### Agent C — Implementation

**Role**: Developer. Writes code according to the specifications in `docs/`.

**Responsibilities**:
- Implement each milestone as defined in `docs/04-milestones.md`, in order
- Follow the architecture specified in `docs/03-architecture.md` (Cargo workspace, core/cli separation)
- Follow the data model specified in `docs/02-data-model.md`
- Write unit tests in `ultra-todo-core` for all service logic
- Ensure every CLI command supports `--json` output (required for acceptance testing)
- After completing a milestone, self-test using the acceptance criteria from `docs/04-milestones.md`
- Fix issues raised by Agent B's code review

**Outputs**: Application code under `crates/`, `migrations/`, `Cargo.toml` workspace config

**Does NOT**: Modify `docs/` (if a spec is unclear or seems wrong, flag it for Agent A), make design decisions unilaterally

**On replacement**: The new Agent C should read `docs/` for design context, then examine `crates/` and `Cargo.toml` for current implementation state. Run `cargo build && cargo test` to verify the codebase compiles and tests pass.

## Workflow

```
User
  │
  │ (discusses requirements)
  ▼
Agent A ──── writes/updates ────► docs/
  │                                 │
  │                                 │ (Agent B reviews docs)
  │                                 ▼
  │                              Agent B ──── approve / request changes ───► Agent A
  │                                 │
  │                                 │ (once docs approved)
  │                                 ▼
  │                              Agent C ──── reads docs, implements ───► crates/
  │                                 │
  │                                 │ (Agent C self-tests with acceptance criteria)
  │                                 ▼
  │                              Agent B ──── code review ───► Agent C (fix issues)
  │                                 │
  │                                 │ (once code approved)
  │                                 ▼
  │                              Agent A ──── runs acceptance tests ───► pass/fail
  │                                 │
  │                                 │ (if pass)
  │                                 ▼
  │                              Milestone complete ✓
  │
  │ (next milestone or requirement change)
  ▼
 (cycle repeats)
```

### Per-Milestone Cycle

1. **Agent A** confirms the milestone's scope and acceptance criteria are up to date in `docs/04-milestones.md`
2. **Agent B** reviews the milestone spec for completeness and correctness
3. **Agent C** implements the milestone, writes tests, self-verifies with acceptance scripts
4. **Agent B** reviews the code (architecture, quality, test coverage)
5. **Agent C** addresses review feedback
6. **Agent A** runs the full acceptance test suite for the milestone
7. If acceptance passes → milestone is done, proceed to next
8. If acceptance fails → Agent A files specific failures, Agent C fixes, return to step 4

### Handling Requirement Changes

- User raises a change → Agent A updates `docs/` → Agent B reviews → Agent C implements
- If the change affects an already-completed milestone, Agent A explicitly notes which milestones are affected

## Context Recovery Guide

When any agent is replaced (new conversation due to context limits), the replacement should:

| Agent | Recovery steps |
|-------|---------------|
| **A** | Read all `docs/*.md`. Read this file. Ask the user which milestone is current and if there are pending requirement changes. |
| **B** | Read all `docs/*.md`. Read this file. Read the current state of `crates/` to understand what's implemented. Check git log for recent changes. |
| **C** | Read all `docs/*.md`. Read this file. Run `cargo build && cargo test`. Read `docs/04-milestones.md` to find the current milestone. Check git log for what's already been done. |

## File Ownership

| Path | Owner | Others |
|------|-------|--------|
| `docs/` | Agent A | Agent B reviews; Agent C reads |
| `crates/` | Agent C | Agent B reviews; Agent A reads (for acceptance) |
| `migrations/` | Agent C | Must match `docs/02-data-model.md` |
| `Cargo.toml` (workspace) | Agent C | Must match `docs/03-architecture.md` |
| `tests/` | Agent A writes acceptance scripts; Agent C writes unit/integration tests |
