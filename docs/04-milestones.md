# Milestones & Acceptance Criteria

Each milestone is incremental and shippable. All acceptance criteria are **testable via CLI commands** — no manual UI verification required.

Acceptance tests use the `--json` output flag and `jq` for assertions.

---

## Phase A: CLI Application

### A1: Project Skeleton + Task CRUD

**Goal**: Cargo workspace, SQLite with migrations, basic task create/read/update/delete.

#### Deliverables

1. Cargo workspace with `ultra-todo-core` and `ultra-todo-cli`
2. SQLite database initialization with migration system
3. Initial schema: `tasks`, `task_groups`, `settings` tables
4. `App` struct in core with task CRUD methods
5. CLI commands: `utd add`, `utd show`, `utd edit`, `utd delete`, `utd list`
6. `--json` output mode on all commands
7. Human-readable output with `colored` + table formatting

#### Acceptance Criteria

```bash
# App initializes and creates DB
utd config list --json
# → returns default settings, DB file exists at expected path

# Create a task with all fields
TASK=$(utd add "Buy groceries" --due 2026-04-15 --priority high \
  --tags "shopping,food" --notes "Check fridge first" \
  --url "https://example.com" --json)
echo "$TASK" | jq -e '.title == "Buy groceries"'
echo "$TASK" | jq -e '.priority == "high"'
echo "$TASK" | jq -e '.status == "pending"'

# Show task
ID=$(echo "$TASK" | jq -r '.id')
utd show "$ID" --json | jq -e '.notes == "Check fridge first"'

# Edit task
utd edit "$ID" --title "Buy groceries and snacks" --priority medium
utd show "$ID" --json | jq -e '.title == "Buy groceries and snacks"'
utd show "$ID" --json | jq -e '.priority == "medium"'

# Custom fields
utd edit "$ID" --custom-field "store=Costco" --custom-field "budget=50"
utd show "$ID" --json | jq -e '.custom_fields.store == "Costco"'

# List tasks
utd add "Clean house" --due 2026-04-16 --json > /dev/null
utd list --json | jq -e 'length == 2'
utd list --sort due --json | jq -e '.[0].title == "Buy groceries and snacks"'

# Delete task
utd delete "$ID" --yes
utd list --json | jq -e 'length == 1'

# DB persists (re-run list)
utd list --json | jq -e 'length == 1'
```

---

### A2: Task Groups

**Goal**: Color-coded groups, assign tasks to groups, filter by group.

#### Deliverables

1. `task_groups` CRUD in core + CLI
2. Assign group on task creation and editing
3. Filter `utd list` by group
4. Colorized output: group color applied to task display

#### Acceptance Criteria

```bash
# Create groups
G1=$(utd group add "Health" --color "#4A90D9" --json | jq -r '.id')
G2=$(utd group add "Household" --color "#7ED321" --json | jq -r '.id')
utd group list --json | jq -e 'length >= 3'  # 2 + Ungrouped

# Assign task to group
T1=$(utd add "Eye exam" --group "Health" --due 2026-05-01 --json | jq -r '.id')
utd show "$T1" --json | jq -e '.group.name == "Health"'

# Filter by group
utd add "Change sheets" --group "Household" --due 2026-04-20 --json > /dev/null
utd list --group "Health" --json | jq -e 'length == 1'
utd list --group "Health" --json | jq -e '.[0].title == "Eye exam"'

# Edit group
utd group edit "$G1" --color "#FF5733"
utd group list --json | jq -e '.[] | select(.name=="Health") | .color == "#FF5733"'

# Delete group (tasks move to Ungrouped)
utd group delete "$G2" --yes
utd show "$(utd list --json | jq -r '.[] | select(.title=="Change sheets") | .id')" --json \
  | jq -e '.group.name == "Ungrouped"'
```

---

### A3: State Machine + Core Operations

**Goal**: Complete, skip, cancel, postpone with full tracking, and undo.

#### Deliverables

1. Status transitions enforced in core (state machine)
2. `complete`, `skip`, `cancel`, `postpone` commands
3. `postpone_records` table and denormalized counters
4. `task_history` table — all state changes logged
5. `undo` command (reverts last operation)
6. Overdue detection: tasks past due auto-shown as overdue

#### Acceptance Criteria

```bash
# Complete a task
T1=$(utd add "Task A" --due 2026-04-10 --json | jq -r '.id')
utd complete "$T1"
utd show "$T1" --json | jq -e '.status == "completed"'
utd show "$T1" --json | jq -e '.completed_at != null'

# Undo complete
utd undo --json | jq -e '.action == "undo_complete"'
utd show "$T1" --json | jq -e '.status != "completed"'

# Skip a task
T2=$(utd add "Task B" --due 2026-04-10 --json | jq -r '.id')
utd skip "$T2"
utd show "$T2" --json | jq -e '.status == "skipped"'

# Cancel a task
T3=$(utd add "Task C" --due 2026-04-10 --json | jq -r '.id')
utd cancel "$T3"
utd show "$T3" --json | jq -e '.status == "cancelled"'

# Postpone with tracking
T4=$(utd add "Task D" --due 2026-04-10 --json | jq -r '.id')
utd postpone "$T4" --to 2026-04-15 --reason "Too busy"
utd show "$T4" --json | jq -e '.due_at == "2026-04-15T00:00:00Z"'
utd show "$T4" --json | jq -e '.postpone_count == 1'

# Postpone again
utd postpone "$T4" --to 2026-04-20
utd show "$T4" --json | jq -e '.postpone_count == 2'
utd show "$T4" --json | jq -e '.total_postpone_minutes > 0'

# History shows all events
utd history --task "$T4" --json | jq -e '[.[] | select(.action=="postponed")] | length == 2'

# Overdue detection (computed, not stored)
T5=$(utd add "Overdue task" --due 2020-01-01 --json | jq -r '.id')
utd show "$T5" --json | jq -e '.status == "pending"'       # stored status is still pending
utd show "$T5" --json | jq -e '.is_overdue == true'         # computed flag
utd list --overdue --json | jq -e 'length >= 1'

# Overdue sorts first in list
utd list --json | jq -e '.[0].is_overdue == true'

# Cannot complete an already-completed task
utd complete "$T1"
utd complete "$T1" 2>&1 | grep -qi "already completed\|invalid"
```

---

### A4: Subtasks (Tree Structure)

**Goal**: Parent-child task relationships, tree display, cascading delete.

#### Deliverables

1. `--parent <id>` flag on `utd add`
2. `utd tree <id>` command showing subtask tree
3. `utd list --tree` for tree-structured listing
4. Cascading delete with confirmation
5. Subtasks inherit group from parent (overridable)

#### Acceptance Criteria

```bash
# Create parent with children
PARENT=$(utd add "Annual Checkup" --group "Health" --due 2026-05-01 --json | jq -r '.id')
C1=$(utd add "Eye Exam" --parent "$PARENT" --due 2026-05-01 --json | jq -r '.id')
C2=$(utd add "Dental" --parent "$PARENT" --due 2026-05-15 --json | jq -r '.id')
C3=$(utd add "Blood Work" --parent "$PARENT" --due 2026-05-30 --json | jq -r '.id')

# Children inherit group
utd show "$C1" --json | jq -e '.group.name == "Health"'

# Tree display
utd tree "$PARENT" --json | jq -e '.children | length == 3'

# Nested subtask
GC=$(utd add "Retinal Scan" --parent "$C1" --json | jq -r '.id')
utd tree "$PARENT" --json | jq -e '.children[0].children | length == 1'

# List with tree flag
utd list --tree --json | jq -e '.[] | select(.id == "'"$PARENT"'") | .children | length == 3'

# Cascading delete
utd delete "$PARENT" --yes
utd show "$C1" --json 2>&1 | grep -qi "not found"
utd show "$GC" --json 2>&1 | grep -qi "not found"
```

---

### A5: Recurrence Engine

**Goal**: Recurring tasks with fixed/floating anchor modes, rolling generation, and virtual projection.

#### Deliverables

1. `recurrence_rules` table
2. RecurrenceEngine in core: next instance calculation for both anchor modes
3. `--recur` and `--anchor` flags on `utd add`
4. Auto-generation of next instance on complete/skip
5. `utd upcoming` command for virtual projection of future instances

#### Acceptance Criteria

```bash
# Create floating recurring task
T1=$(utd add "Change sheets" --due 2026-04-01 --recur "2 weeks" --anchor floating --json | jq -r '.id')
utd show "$T1" --json | jq -e '.recurrence != null'
utd show "$T1" --json | jq -e '.recurrence.anchor_mode == "floating"'
utd show "$T1" --json | jq -e '.recurrence.interval_value == 2'
utd show "$T1" --json | jq -e '.recurrence.interval_unit == "week"'

# Complete → generates next instance (floating: from completion time)
utd complete "$T1"
utd show "$T1" --json | jq -e '.status == "completed"'
# Find the newly generated task (same recurrence rule, pending status)
T1_NEXT=$(utd list --json | jq -r '.[] | select(.status=="pending" and .title=="Change sheets") | .id')
[ -n "$T1_NEXT" ]  # next instance exists
utd show "$T1_NEXT" --json | jq -e '.recurrence != null'

# Create fixed recurring task
T2=$(utd add "Eye exam" --due 2026-03-01 --recur "1 year" --anchor fixed --json | jq -r '.id')

# Skip → generates next instance (fixed: from anchor date)
utd skip "$T2"
T2_NEXT=$(utd list --json | jq -r '.[] | select(.status=="pending" and .title=="Eye exam") | .id')
utd show "$T2_NEXT" --json | jq -e '.due_at == "2027-03-01T00:00:00Z"'

# Postpone does NOT generate new instance
T3=$(utd add "Quarterly review" --due 2026-04-01 --recur "3 months" --anchor fixed --json | jq -r '.id')
COUNT_BEFORE=$(utd list --all --json | jq 'length')
utd postpone "$T3" --to 2026-04-15
COUNT_AFTER=$(utd list --all --json | jq 'length')
[ "$COUNT_BEFORE" -eq "$COUNT_AFTER" ]  # no new task created

# Virtual projection
utd upcoming --from 2026-04-01 --to 2026-12-31 --json | jq -e 'length > 0'
# Projected instances are marked as virtual
utd upcoming --from 2026-04-01 --to 2026-12-31 --json | jq -e '[.[] | select(.virtual==true)] | length > 0'
```

---

### A6: History & Statistics

**Goal**: Full audit trail and aggregate statistics queryable via CLI.

#### Deliverables

1. `utd history` command with filters (task, group, action, date range)
2. `utd stats` command with aggregations
3. Per-task history in `utd show` output

#### Acceptance Criteria

```bash
# Setup: create and operate on tasks
T1=$(utd add "Task X" --group "Health" --due 2026-04-01 --json | jq -r '.id')
utd complete "$T1"
T2=$(utd add "Task Y" --group "Health" --due 2026-04-05 --json | jq -r '.id')
utd postpone "$T2" --to 2026-04-10 --reason "busy"
utd skip "$T2"

# History shows all events
utd history --json | jq -e 'length >= 4'  # created x2, completed, postponed, skipped

# Filter by action
utd history --action completed --json | jq -e 'length >= 1'
utd history --action postponed --json | jq -e 'length >= 1'

# Filter by task
utd history --task "$T2" --json | jq -e 'length >= 3'  # created, postponed, skipped

# Filter by group
utd history --group "Health" --json | jq -e 'length >= 4'

# Filter by date range
utd history --from 2026-04-01 --to 2026-04-30 --json | jq -e 'length >= 1'

# Statistics
STATS=$(utd stats --json)
echo "$STATS" | jq -e '.total_completed >= 1'
echo "$STATS" | jq -e '.total_skipped >= 1'
echo "$STATS" | jq -e '.total_postponed >= 1'
echo "$STATS" | jq -e '.avg_postpone_duration_minutes > 0'

# Stats filtered by group
utd stats --group "Health" --json | jq -e '.total_completed >= 1'

# Task show includes history
utd show "$T2" --json | jq -e '.history | length >= 3'
```

---

### A7: Templates

**Goal**: Reusable task tree templates, manually activated.

#### Deliverables

1. Template CRUD: `utd template create/show/list/delete`
2. Template item management: `utd template add-item`
3. Template activation: `utd template activate`

#### Acceptance Criteria

```bash
# Create template
TPL=$(utd template create "Annual Health Checkup" --group "Health" --json | jq -r '.id')

# Add items with hierarchy and offsets
ITEM_ROOT=$(utd template add-item "$TPL" "Annual Checkup" --offset 0 --json | jq -r '.id')
ITEM_EYE=$(utd template add-item "$TPL" "Eye Exam" --parent-item "$ITEM_ROOT" --offset 0 --json | jq -r '.id')
ITEM_DENTAL=$(utd template add-item "$TPL" "Dental" --parent-item "$ITEM_ROOT" --offset 14 --json | jq -r '.id')
ITEM_BLOOD=$(utd template add-item "$TPL" "Blood Work" --parent-item "$ITEM_ROOT" --offset 30 --priority high --json | jq -r '.id')

# Show template structure
utd template show "$TPL" --json | jq -e '.items | length == 4'

# Activate template
ACTIVATED=$(utd template activate "$TPL" --date 2026-05-01 --json)
echo "$ACTIVATED" | jq -e 'length == 4'  # 4 tasks created

# Verify due dates are offset correctly
echo "$ACTIVATED" | jq -e '.[] | select(.title=="Annual Checkup") | .due_at == "2026-05-01T00:00:00Z"'
echo "$ACTIVATED" | jq -e '.[] | select(.title=="Dental") | .due_at == "2026-05-15T00:00:00Z"'
echo "$ACTIVATED" | jq -e '.[] | select(.title=="Blood Work") | .due_at == "2026-05-31T00:00:00Z"'

# Verify tree structure preserved
ROOT_ID=$(echo "$ACTIVATED" | jq -r '.[] | select(.title=="Annual Checkup") | .id')
utd tree "$ROOT_ID" --json | jq -e '.children | length == 3'

# Verify group inherited
echo "$ACTIVATED" | jq -e '.[0].group.name == "Health"'

# Verify priority preserved
echo "$ACTIVATED" | jq -e '.[] | select(.title=="Blood Work") | .priority == "high"'

# List templates
utd template list --json | jq -e 'length >= 1'

# Delete template (does not affect activated tasks)
utd template delete "$TPL" --yes
utd show "$ROOT_ID" --json | jq -e '.title == "Annual Checkup"'
```

---

### A8: Export & Settings

**Goal**: Data export and user configuration.

#### Deliverables

1. `utd export json` and `utd export ical`
2. `utd config set/get/list`
3. Day boundary setting affects overdue calculations

#### Acceptance Criteria

```bash
# Config set/get
utd config set day_start_hour 4
utd config get day_start_hour --json | jq -e '.value == "4"'
utd config list --json | jq -e '.day_start_hour == "4"'

# JSON export contains all data
EXPORT=$(utd export json)
echo "$EXPORT" | jq -e '.tasks | length > 0'
echo "$EXPORT" | jq -e '.groups | length > 0'
echo "$EXPORT" | jq -e '.history | length > 0'
echo "$EXPORT" | jq -e '.settings | length > 0'

# Export to file
utd export json --output /tmp/ultra-todo-backup.json
[ -f /tmp/ultra-todo-backup.json ]
jq -e '.tasks' /tmp/ultra-todo-backup.json > /dev/null

# iCal export is valid
utd export ical --output /tmp/ultra-todo.ics
grep -q "BEGIN:VCALENDAR" /tmp/ultra-todo.ics
grep -q "BEGIN:VTODO" /tmp/ultra-todo.ics
```

---

## Phase B: GUI Application (Future)

These milestones are deferred. They are listed here for planning purposes only.

### B1: Tauri Shell + List View
- Add `ultra-todo-gui` crate to workspace
- Tauri commands wrapping core API
- React + TypeScript frontend
- Basic list view consuming same data

### B2: Calendar Views
- Week view (primary), month view, day view
- Virtual recurrence projections (dimmed/dashed)
- Overdue tasks float to today

### B3: System Tray + Notifications
- Tray-resident with badge count
- macOS Notification Center integration
- Configurable advance notice

### B4: Visual Polish
- Batch overdue actions (GUI bar)
- Undo toast (10s window)
- Drag-and-drop reordering
- Group color coding in all views

---

## Phase Summary

| Phase | Scope | Complexity | Testable via |
|-------|-------|------------|-------------|
| A1 | Skeleton + Task CRUD | ★★☆☆☆ | CLI + JSON |
| A2 | Task Groups | ★☆☆☆☆ | CLI + JSON |
| A3 | State Machine + Operations + Undo | ★★★☆☆ | CLI + JSON |
| A4 | Subtasks (Tree) | ★★☆☆☆ | CLI + JSON |
| A5 | Recurrence Engine | ★★★★☆ | CLI + JSON |
| A6 | History & Statistics | ★★☆☆☆ | CLI + JSON |
| A7 | Templates | ★★☆☆☆ | CLI + JSON |
| A8 | Export & Settings | ★★☆☆☆ | CLI + JSON |
| B1-B4 | GUI (Tauri + React) | ★★★★☆ | Manual + E2E |

The CLI is fully usable from Phase A1. Each subsequent phase adds a distinguishing feature. The app's unique value proposition (postpone tracking, anchor modes, skip) lands in A3 + A5.
