# TUI Keybindings Reference

This document defines the keyboard shortcuts used in the Ultra Todo TUI (`utd-tui`). Phase C (GUI) inherits these bindings as the baseline keyboard interaction model.

## Global Keys (available in all views)

| Key | Action |
|-----|--------|
| `1` | Switch to Week view |
| `2` | Switch to Month view |
| `3` | Switch to Day view |
| `4` | Switch to List view |
| `/` | Open filter panel |
| `?` | Toggle help overlay |
| `Ctrl-C` | Quit immediately |
| `q` | Quit (all views except Detail) |

## View-Specific Navigation

### Week View (`1`)

| Key | Action |
|-----|--------|
| `h` / `←` | Previous week |
| `l` / `→` | Next week |
| `t` | Jump to today's week |
| `Enter` | Open Day view for focused date |

### Month View (`2`)

| Key | Action |
|-----|--------|
| `h` / `←` | Previous month |
| `l` / `→` | Next month |
| `j` / `↓` | Move focus forward 1 week |
| `k` / `↑` | Move focus backward 1 week |
| `t` | Jump to today |
| `Enter` | Open Day view for focused date |

### Day View (`3`)

| Key | Action |
|-----|--------|
| `h` / `←` | Previous day |
| `l` / `→` | Next day |
| `j` / `↓` | Select next task in day |
| `k` / `↑` | Select previous task in day |
| `t` | Jump to today |
| `Enter` | Open Detail view for selected task |

### List View (`4`)

| Key | Action |
|-----|--------|
| `j` / `↓` | Select next task |
| `k` / `↑` | Select previous task |
| `g` / `Home` | Jump to first task |
| `G` / `End` | Jump to last task |
| `Enter` | Open Detail view for selected task |
| `r` | Refresh task list |

### Detail View

| Key | Action |
|-----|--------|
| `Esc` / `Backspace` / `q` | Return to previous view |

## Task Actions (context-sensitive)

Available in **List**, **Day**, **Week**, and **Detail** views when a task is selected:

| Key | Action | Applies to |
|-----|--------|------------|
| `c` | Complete selected task | Pending tasks |
| `s` | Skip selected task | Pending tasks |
| `x` | Cancel selected task | Pending tasks |
| `p` | Postpone selected task (opens date input dialog) | Pending tasks with due date |
| `u` | Undo last action | Any undoable action |

### Postpone Dialog

| Key | Action |
|-----|--------|
| `0-9`, `-` | Type date characters (YYYY-MM-DD) |
| `Enter` | Confirm and postpone |
| `Esc` | Cancel input |
| `Backspace` | Delete last character |

## Filter Panel

Opened with `/`. Filter syntax uses space-separated tokens:

| Token | Meaning | Example |
|-------|---------|---------|
| `g:<name>` or `group:<name>` | Filter by group name | `g:Health` |
| `p:<level>` or `priority:<level>` | Filter by priority | `p:high` |
| `s:<status>` or `status:<status>` | Filter by status | `s:pending` |
| `overdue` | Show only overdue tasks | `overdue` |

Tokens can be combined: `g:Health p:high` shows high-priority Health tasks.

| Key | Action |
|-----|--------|
| Type | Enter filter expression |
| `Enter` | Apply filter (empty = clear filter) |
| `Esc` | Cancel without changing filter |

## Help Overlay

Toggled with `?`. Press any key to dismiss.

## Design Notes for Phase C (GUI)

1. **Vim-style navigation** (`h/j/k/l`) should be preserved as keyboard shortcuts in the GUI alongside arrow keys
2. **Number keys for view switching** (`1-4`) map naturally to tab navigation in a GUI
3. **Single-key actions** (`c/s/x/p/u`) should be preserved as keyboard shortcuts; the GUI adds mouse equivalents (right-click context menu, toolbar buttons)
4. **Filter panel** (`/`) maps to a search/filter bar component in the GUI
5. **Help overlay** (`?`) maps to a keyboard shortcut reference sheet (modal or sidebar)
6. The `t` (today) shortcut should be a prominent button in the GUI calendar views
