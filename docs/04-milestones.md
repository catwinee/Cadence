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

### A4: Subtasks (Tree Structure) + ID Prefix Matching

**Goal**: Parent-child task relationships, tree display, cascading delete. Also: ID prefix matching for all commands.

#### Deliverables

1. `--parent <id>` flag on `utd add`
2. `utd tree <id>` command showing subtask tree
3. `utd list --tree` for tree-structured listing
4. Cascading delete with confirmation
5. Subtasks inherit group from parent (overridable)
6. **ID prefix matching**: all commands accepting a task/group/template ID resolve prefixes (see `01-requirements.md` §4.0). New `AMBIGUOUS_ID` error code.

#### Acceptance Criteria

```bash
# --- Subtasks ---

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

# --- ID Prefix Matching ---

# Create a task and get its full ID
T_FULL=$(utd add "Prefix test" --json | jq -r '.id')
T_PREFIX=${T_FULL:0:8}  # first 8 characters

# Prefix resolves correctly
utd show "$T_PREFIX" --json | jq -e ".id == \"$T_FULL\""

# Full ID still works
utd show "$T_FULL" --json | jq -e ".id == \"$T_FULL\""

# Non-existent prefix returns NOT_FOUND with correct error code
utd show "zzzzz" --json | jq -e '.code == "NOT_FOUND"'; [ ${PIPESTATUS[0]} -ne 0 ]

# Ambiguous prefix returns AMBIGUOUS_ID
T_FULL2=$(utd add "Prefix test 2" --json | jq -r '.id')
utd show "${T_FULL:0:1}" --json | jq -e '.code == "AMBIGUOUS_ID"' || true  # 1-char prefix likely ambiguous
```

---

### A5: Recurrence Engine (Simple Intervals)

**Goal**: Recurring tasks with fixed/floating anchor modes, rolling generation, and virtual projection. Uses an **extensible JSON pattern format** in the `recurrence_rules` table so that A5b can add new pattern types without schema migration.

#### Deliverables

1. `recurrence_rules` table with JSON `pattern` column (see `02-data-model.md`)
2. `RecurrencePattern` enum in core with `SimpleInterval` variant (other variants defined but unimplemented — return "unsupported pattern" error)
3. RecurrenceEngine: next instance calculation for both anchor modes (fixed/floating)
4. `--recur` and `--anchor` flags on `utd add` (parses simple interval syntax: `"2 weeks"`, `"1 year"`, etc.)
5. Auto-generation of next instance on complete/skip
6. `utd upcoming` command for virtual projection of future instances
7. Recurrence info included in `utd show` JSON output as nested `recurrence` object

#### Acceptance Criteria

```bash
# Create floating recurring task
T1=$(utd add "Change sheets" --due 2026-04-01 --recur "2 weeks" --anchor floating --json | jq -r '.id')
utd show "$T1" --json | jq -e '.recurrence != null'
utd show "$T1" --json | jq -e '.recurrence.anchor_mode == "floating"'
utd show "$T1" --json | jq -e '.recurrence.pattern.type == "simple"'
utd show "$T1" --json | jq -e '.recurrence.pattern.value == 2'
utd show "$T1" --json | jq -e '.recurrence.pattern.unit == "week"'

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

# Pattern stored as JSON (verify extensible format)
utd show "$T1_NEXT" --json | jq -e '.recurrence.pattern | has("type")'
```

---

### A5b: Extended Recurrence Patterns + Lunar Calendar

**Goal**: Implement the remaining recurrence pattern types defined in `01-requirements.md` §3.1: weekly on specific days, monthly on day, monthly on Nth weekday, and yearly on lunar date. These build on the extensible `RecurrencePattern` enum from A5 with zero schema migration.

#### Deliverables

1. **Weekly on Days**: `RecurrencePattern::WeeklyOnDays` — repeat on specified weekdays
2. **Monthly on Day**: `RecurrencePattern::MonthlyOnDay` — repeat on a specific day of month
3. **Monthly on Nth Weekday**: `RecurrencePattern::MonthlyOnNthWeekday` — repeat on Nth occurrence of a weekday
4. **Yearly Lunar Date**: `RecurrencePattern::YearlyLunarDate` — repeat on a Chinese lunar calendar date, with leap month handling
5. CLI pattern parsing for all new syntaxes (see `01-requirements.md` §4.5)
6. Virtual projection (`utd upcoming`) supports all pattern types
7. Lunar calendar conversion via external crate (e.g. `chinese-lunisolar-calendar`)

#### Acceptance Criteria

```bash
# --- Weekly on Days ---

T1=$(utd add "Gym" --due 2026-04-13 --recur "weekly mon,wed,fri" --json | jq -r '.id')
utd show "$T1" --json | jq -e '.recurrence.pattern.type == "weekly_on_days"'
utd show "$T1" --json | jq -e '.recurrence.pattern.days == ["mon","wed","fri"]'
utd show "$T1" --json | jq -e '.recurrence.anchor_mode == "fixed"'

# Complete Monday → next instance is Wednesday
utd complete "$T1"
T1_NEXT=$(utd list --json | jq -r '.[] | select(.status=="pending" and .title=="Gym") | .id')
utd show "$T1_NEXT" --json | jq -e '.due_at == "2026-04-15T00:00:00Z"'  # Wednesday

# --- Monthly on Day ---

T2=$(utd add "Payday" --due 2026-04-15 --recur "monthly 15" --json | jq -r '.id')
utd show "$T2" --json | jq -e '.recurrence.pattern.type == "monthly_on_day"'
utd complete "$T2"
T2_NEXT=$(utd list --json | jq -r '.[] | select(.status=="pending" and .title=="Payday") | .id')
utd show "$T2_NEXT" --json | jq -e '.due_at == "2026-05-15T00:00:00Z"'

# Monthly on 31 → February clamps to last day
T2B=$(utd add "Month end review" --due 2026-01-31 --recur "monthly 31" --json | jq -r '.id')
utd complete "$T2B"
T2B_NEXT=$(utd list --json | jq -r '.[] | select(.status=="pending" and .title=="Month end review") | .id')
utd show "$T2B_NEXT" --json | jq -e '.due_at == "2026-02-28T00:00:00Z"'

# --- Monthly on Nth Weekday ---

T3=$(utd add "Monthly review" --due 2026-04-06 --recur "monthly first mon" --json | jq -r '.id')
utd show "$T3" --json | jq -e '.recurrence.pattern.type == "monthly_on_nth_weekday"'
utd complete "$T3"
T3_NEXT=$(utd list --json | jq -r '.[] | select(.status=="pending" and .title=="Monthly review") | .id')
utd show "$T3_NEXT" --json | jq -e '.due_at == "2026-05-04T00:00:00Z"'  # First Monday of May 2026

# --- Yearly Lunar Date ---

# 农历八月十五 in 2026 falls on a specific Gregorian date
T4=$(utd add "中秋节" --due 2026-10-04 --recur "yearly lunar 8-15" --json | jq -r '.id')
utd show "$T4" --json | jq -e '.recurrence.pattern.type == "yearly_lunar"'
utd show "$T4" --json | jq -e '.recurrence.pattern.month == 8'
utd show "$T4" --json | jq -e '.recurrence.pattern.day == 15'

# Complete → next instance calculated via lunar calendar conversion for next year
utd complete "$T4"
T4_NEXT=$(utd list --json | jq -r '.[] | select(.status=="pending" and .title=="中秋节") | .id')
[ -n "$T4_NEXT" ]  # next year's instance exists
# Due date is the Gregorian equivalent of lunar 8-15 in 2027
utd show "$T4_NEXT" --json | jq -e '.due_at != null'

# --- Virtual Projection with mixed patterns ---

utd upcoming --from 2026-04-01 --to 2026-06-30 --json | jq -e 'length > 0'
# Weekly pattern generates many projections
utd upcoming --from 2026-04-01 --to 2026-04-30 --json \
  | jq -e '[.[] | select(.title=="Gym")] | length >= 10'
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

## Phase B: TUI Application

The TUI is primarily an **exploratory and design-validation exercise**. It serves as a functional wireframe — validating view layouts, navigation flows, and keyboard shortcuts before committing to the GUI. While usable as a terminal interface, it is expected to be superseded by the GUI in Phase C. All Phase A core features must be complete before starting Phase B.

### B1: TUI Framework + List View

**Goal**: Scaffold the TUI binary, event loop, and a navigable list view as the first interactive screen.

#### Deliverables

1. `ultra-todo-tui` crate added to Cargo workspace (depends on `ultra-todo-core`, `ratatui`, `crossterm`)
2. Event loop: raw terminal mode, render loop, keyboard input handling, graceful quit
3. **List view**: scrollable task list with columns (title, due, priority, status, group), group color via ANSI
4. Keyboard navigation: `j`/`k` or arrow keys to select, `Enter` to show detail, `q` to quit
5. **Task actions on selected task**: `c` complete, `s` skip, `p` postpone (prompts for date), `x` cancel, `u` undo
6. Status bar showing current view name, task count, keybinding hints

### B2: Week View + Day View

**Goal**: Calendar views — the primary daily-use screens.

#### Deliverables

1. **Week view**: 7-column grid for current week, tasks rendered in their due-date column. Overdue tasks float to today. Group colors applied.
2. **Day view**: single-day expanded view with full task details, action keys available
3. Navigation: left/right to change week (week view) or day (day view), `1`/`3` to switch between week/day views
4. Virtual recurrence projections shown in dimmed/italic style
5. View switching: `1` week / `2` month / `3` day / `4` list (month view placeholder until B3)

### B3: Month View + Search/Filter

**Goal**: Month overview and interactive filtering.

#### Deliverables

1. **Month view**: calendar grid with task count indicators per day. Enter on a day opens day view.
2. Navigation: left/right to change month, up/down to select day
3. **Search/filter panel**: `/` opens a filter bar — filter by group, tag, priority, status. Applied across all views.
4. `?` opens a help overlay showing all keybindings

### B4: Polish + Design Artifact

**Goal**: Refine UX, produce the design specification for Phase C.

#### Deliverables

1. Overdue batch operations: select multiple tasks → batch postpone/skip
2. Resize handling: views adapt to terminal dimensions
3. Visual polish: consistent spacing, truncation with ellipsis, unicode box drawing
4. **Design artifact** committed to `docs/`:
   - `docs/06-tui-keybindings.md`: finalized keyboard shortcut reference
   - `docs/07-view-layout-spec.md`: view layouts, information density rules, navigation flow diagram
   - Edge cases documented (long titles, many tasks per day, narrow terminals)

---

## Phase C: GUI Application (Future)

These milestones are deferred. They are listed here for planning purposes only. The GUI inherits keyboard shortcuts and view structure from Phase B (TUI).

### C1: Tauri Shell + List View
- Add `ultra-todo-gui` crate to workspace
- Tauri commands wrapping core API
- React + TypeScript frontend
- Basic list view consuming same data
- Keyboard shortcuts from Phase B `docs/06-tui-keybindings.md`

### C2: Calendar Views
- Week view (primary), month view, day view — layout from Phase B `docs/07-view-layout-spec.md`
- Virtual recurrence projections (dimmed/dashed)
- Overdue tasks float to today
- Mouse interaction: click to select, hover for detail

### C3: System Tray + Notifications
- Tray-resident with badge count
- macOS Notification Center integration
- Configurable advance notice

### C4: Visual Polish
- Batch overdue actions (GUI bar)
- Undo toast (10s window)
- Drag-and-drop reordering
- Group color coding in all views
- Responsive layout

---

## Phase Summary

| Phase | Scope | Complexity | Testable via |
|-------|-------|------------|-------------|
| A1 | Skeleton + Task CRUD | ★★☆☆☆ | CLI + JSON |
| A2 | Task Groups | ★☆☆☆☆ | CLI + JSON |
| A3 | State Machine + Operations + Undo | ★★★☆☆ | CLI + JSON |
| A4 | Subtasks (Tree) + ID Prefix Matching | ★★☆☆☆ | CLI + JSON |
| A5 | Recurrence Engine (Simple Intervals) | ★★★★☆ | CLI + JSON |
| A5b | Extended Recurrence Patterns + Lunar Calendar | ★★★☆☆ | CLI + JSON |
| A6 | History & Statistics | ★★☆☆☆ | CLI + JSON |
| A7 | Templates | ★★☆☆☆ | CLI + JSON |
| A8 | Export & Settings | ★★☆☆☆ | CLI + JSON |
| B1 | TUI Framework + List View | ★★★☆☆ | Manual |
| B2 | Week View + Day View | ★★★☆☆ | Manual |
| B3 | Month View + Search/Filter | ★★☆☆☆ | Manual |
| B4 | Polish + Design Artifact | ★★☆☆☆ | Manual |
| C1-C4 | GUI (Tauri + React) | ★★★★☆ | Manual + E2E |

The CLI is fully usable from Phase A1. Each subsequent phase adds a distinguishing feature. The app's unique value proposition (postpone tracking, anchor modes, skip) lands in A3 + A5. Extended recurrence patterns and lunar calendar support (A5b) complete the recurrence engine's coverage of real-world life cycles. Phase B (TUI) provides the daily-use terminal interface and produces the design specification that Phase C (GUI) inherits.
