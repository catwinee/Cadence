# View Layout Specification

This document describes the view layouts, information density rules, and navigation flows implemented in the TUI. Phase C (GUI) uses this as its UI specification.

## View Architecture

```
┌─────────────────────────────────────────────┐
│ Main Content Area (view-dependent)          │
│                                             │
│  ┌─────────────────────────────────────┐    │
│  │  Week / Month / Day / List / Detail │    │
│  │                                     │    │
│  └─────────────────────────────────────┘    │
├─────────────────────────────────────────────┤
│ Status Bar (2 lines)                        │
│  [VIEW] YYYY-MM-DD [FILTER: ...] message    │
│  keybinding hints                           │
└─────────────────────────────────────────────┘
```

The application consists of a **main content area** (flexible height) and a **fixed 3-line status bar** at the bottom.

## Views

### 1. Week View (default, primary daily-use view)

```
┌─ Week: Mar 23 — Mar 29, 2026 ─────────────────────────────────┐
│┌──Mon 23──┐┌──Tue 24──┐┌──Wed 25──┐┌──Thu 26──┐┌──Fri 27──┐...│
││ Task A   ││ Task D   ││  —       ││ ! OverD  ││ Task E   │   │
││ Task B   ││          ││          ││ Task F   ││ ◇ proj   │   │
││ ◇ proj   ││          ││          ││          ││          │   │
│└──────────┘└──────────┘└──────────┘└──────────┘└──────────┘   │
└────────────────────────────────────────────────────────────────┘
```

**Layout**: 7 equal-width columns using `Constraint::Ratio(1, 7)`.

**Information per cell**:
- Task title (truncated with `…` if exceeding column width)
- Overdue tasks: prefixed with `!` in red, sorted to top
- Virtual projections: shown in dimmed italic text with `◇` prefix
- Empty days: show `—` in gray

**Visual indicators**:
- **Today's column**: cyan border + cyan header background
- **Focus date column**: yellow border + yellow header background
- **Weekend columns**: gray header text
- **Group colors**: task title uses the group's hex color
- **Overdue tasks float to today**: tasks past due appear in today's column regardless of original due date

**Navigation**:
- `h`/`l` shifts the entire week ±7 days
- `Enter` switches to Day view for the focus date
- Focus date tracks the same weekday when navigating weeks

### 2. Month View

```
┌─ March 2026 ──────────────────────────────────┐
│  Mon   Tue   Wed   Thu   Fri   Sat   Sun      │
│  23    24    25    26    27    28     1        │
│   2     3     4     5     6     7     8        │
│   9    10    11    12    13    14    15        │
│  16    17    18    19    20    21    22        │
│  23    24 3t  25    26    27 1t  28    29      │
│  30    31                                      │
└────────────────────────────────────────────────┘
```

**Layout**: 7 columns × 6 rows grid. Each cell shows:
- Day number (right-aligned, 2 digits)
- Task count indicator: `Nt` for N tasks, `Np` for N projections

**Visual indicators**:
- **Today**: cyan background
- **Focus date**: yellow background
- **Out-of-month days**: dark gray text
- **Days with tasks**: white text (vs gray for empty)
- **Task count**: green text for real tasks, gray for projections

**Navigation**:
- `h`/`l` shifts ±1 month
- `j`/`k` shifts focus ±7 days (row navigation)
- `Enter` opens Day view for focus date

### 3. Day View

```
┌─ Thursday, March 26, 2026 (today) ────────────────────┐
│  ▶ Annual Eye Exam [OVERDUE] (2× postponed)            │
│      [high]  Health  #a1b2c3d4                         │
│      Check insurance coverage first                    │
│                                                        │
│    Blood Work                                          │
│      [medium]  Health  #d4e5f6a7                       │
│                                                        │
│  ── Projected (recurring) ──                           │
│    ◇ Change Sheets                                     │
│    ◇ Gym                                               │
└────────────────────────────────────────────────────────┘
```

**Information per task**:
- Line 1: `▶` selection indicator, title, `[OVERDUE]` tag (red), postpone count
- Line 2: `[priority]` (color-coded), group name (group color), short ID hash
- Line 3 (optional): notes excerpt (truncated to 60 chars)
- Blank line separator between tasks

**Projected tasks**: shown in a separate section below real tasks, dimmed italic.

**Visual indicators**:
- `▶` marker on selected task (cyan)
- Overdue title in bold red
- Priority color: urgent=red, high=light-red, medium=yellow, low=blue, none=gray
- Group name in group's hex color

**Navigation**:
- `h`/`l` shifts ±1 day
- `j`/`k` selects previous/next task
- `Enter` opens Detail view for selected task
- Task actions (`c`/`s`/`p`/`x`/`u`) operate on selected task

### 4. List View

```
┌─ Tasks (12 [filter: group:Health]) ────────────────────┐
│  ID       Title                Due        Priority ... │
│  a1b2c3d4 Annual Eye Exam     2026-03-15  high    ... │
│▸ d4e5f6a7 Blood Work (2x)     2026-03-26  medium  ... │
│  f7a8b9c0 Dental Checkup      2026-04-01  low     ... │
│  ...                                                   │
└────────────────────────────────────────────────────────┘
```

**Columns**:
| Column | Width | Content |
|--------|-------|---------|
| ID | 10 chars | First 8 chars of UUID |
| Title | Flexible (min 20) | Title + postpone count indicator `(Nx)` |
| Due | 12 chars | `YYYY-MM-DD` or `—` |
| Priority | 10 chars | Color-coded priority level |
| Status | 12 chars | `pending`/`done`/`skipped`/`cancelled`/`[OVERDUE]` |
| Group | 14 chars | Group name in group color |

**Visual indicators**:
- Selected row: dark gray background + bold text
- Overdue status: red `[OVERDUE]`
- Priority colors: same as Day view
- Status colors: completed=green, skipped/cancelled=dark gray
- Header row: yellow bold

**Filter indicator**: shown in title bar when filter is active.

### 5. Detail View

Full-screen task information panel showing all fields:
- Title, ID, Status (colored), Priority (colored)
- Due date, Group name
- Postpone count and total duration
- Description, Notes, External URL
- Tags, Recurrence pattern + anchor mode
- Custom fields
- Created/Updated timestamps

Back navigation hint at bottom.

## Status Bar

Fixed 3-line area at the bottom of every view:

```
│ [VIEW] YYYY-MM-DD [FILTER: group:Health] Completed: Task A  │
│ h/l:±week  t:today  Enter:day  /:filter  ?:help  q:quit     │
```

**Line 1**: View badge (cyan bg), focus date (yellow), filter indicator (magenta bg), last action message
**Line 2**: Context-sensitive keybinding hints (dark gray)

The filter indicator only appears when a filter is active. Messages auto-display after actions (complete, skip, etc.) in green for success, red for errors.

## Overlay Dialogs

### Postpone Dialog (centered modal)

```
┌─ Postpone ───────────────────────┐
│ New due date (YYYY-MM-DD):       │
│ 2026-04-15_                      │
│ Enter to confirm, Esc to cancel  │
└──────────────────────────────────┘
```

Fixed width (44 chars), centered horizontally and vertically. Cyan border. Input limited to 10 characters.

### Filter Dialog (centered modal)

```
┌─ Filter ─────────────────────────────────┐
│ Syntax: g:Group p:priority s:status      │
│ Example: g:Health p:high                 │
│                                          │
│ >g:Health_                               │
│ Enter to apply (empty=clear), Esc cancel │
└──────────────────────────────────────────┘
```

Fixed width (56 chars), magenta border. Supports free-form text input.

### Help Overlay (centered modal)

Full keybinding reference organized by category: Views, Navigation, Actions, Other. Yellow border. Dismissed by any keypress.

## Navigation Flow

```
                    ┌──────────┐
          1 ┌──────│ Week     │──────┐ 2
            ▼      └──────────┘      ▼
      ┌──────────┐   Enter    ┌──────────┐
      │ Week     │──────────▶│  Day      │
      └──────────┘            └──────────┘
            ▲                      │
            │ 1                    │ Enter
            │      ┌──────────┐   ▼
            ├──────│ Month    │  ┌──────────┐
            │  2   └──────────┘  │ Detail   │
            │         │ Enter    └──────────┘
            │         ▼              │ Esc
            │    ┌──────────┐       │
            ├────│  Day      │◀─────┘
            │ 3  └──────────┘
            │
            │      ┌──────────┐
            └──────│ List     │
               4   └──────────┘
                       │ Enter
                       ▼
                  ┌──────────┐
                  │ Detail   │
                  └──────────┘
```

- Number keys (`1-4`) switch between views from anywhere
- `Enter` drills down: Week→Day, Month→Day, Day→Detail, List→Detail
- `Esc`/`Backspace` goes back from Detail to the previous view
- Filter (`/`) and Help (`?`) are available from any view as modal overlays

## Edge Cases

### Long Titles
- **Week view**: truncated with `…` to fit column width (column width = terminal width ÷ 7 - borders)
- **Day view**: full title shown (wraps naturally)
- **List view**: title column uses `Min(20)` constraint, fills available space
- **Detail view**: full title shown

### Many Tasks Per Day
- **Week view**: tasks overflow below visible area (Paragraph with wrap). Only the first N visible rows show.
- **Day view**: all tasks listed with scroll potential; selected task tracked by index.
- **Month view**: only task count shown (not individual tasks).

### Narrow Terminals (< 80 cols)
- **Week view**: columns shrink proportionally. Task titles truncate aggressively. Below ~60 cols, titles may show only 1-2 characters + `…`.
- **Month view**: day numbers still fit. Count indicators may be clipped.
- **Status bar**: keybinding hints may be clipped at right edge (acceptable).
- **Dialogs**: centered with `min(dialog_width, terminal_width)` to avoid overflow.

### Tall Terminals
- **Week view**: extra vertical space shows more tasks per day column.
- **List view**: more task rows visible.
- **Month view**: extra space below the 6-week grid is empty.

## Color Palette

| Element | Color | Context |
|---------|-------|---------|
| View badge | Cyan bg, Black fg | Status bar |
| Focus date | Yellow bg, Black fg | Week/Month column headers |
| Today | Cyan bg, Black fg | Week/Month column headers |
| Overdue task | Red, Bold | All views |
| Selected item | Dark Gray bg | List view rows |
| Selection marker | Cyan `▶` | Day view |
| Priority: urgent | Red | All views |
| Priority: high | Light Red | All views |
| Priority: medium | Yellow | All views |
| Priority: low | Blue | All views |
| Priority: none | Dark Gray | All views |
| Completed status | Green | List view |
| Skipped/Cancelled | Dark Gray | List view |
| Virtual projection | Dark Gray, Italic | Week/Day views |
| Group name | Group's hex color | All views |
| Filter indicator | Magenta bg, Black fg | Status bar |
| Keybinding hints | Dark Gray | Status bar, Help overlay |
| Dialog border | Cyan (Postpone), Magenta (Filter), Yellow (Help) | Overlay dialogs |
