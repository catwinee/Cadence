use chrono::{Datelike, Duration, NaiveDate, Utc, Weekday};
use ultra_todo_core::models::recurrence::ProjectedTask;
use ultra_todo_core::models::task::{Task, TaskFilter};
use ultra_todo_core::App;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveView {
    List,
    Week,
    Month,
    Day,
    Detail,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    Normal,
    PostponeDate,
    Filter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageKind {
    Info,
    Error,
}

#[derive(Debug, Default, Clone)]
pub struct FilterState {
    pub group: Option<String>,
    pub priority: Option<String>,
    pub status: Option<String>,
    pub overdue_only: bool,
}

impl FilterState {
    pub fn is_active(&self) -> bool {
        self.group.is_some() || self.priority.is_some() || self.status.is_some() || self.overdue_only
    }

    pub fn summary(&self) -> String {
        let mut parts = Vec::new();
        if let Some(ref g) = self.group {
            parts.push(format!("group:{g}"));
        }
        if let Some(ref p) = self.priority {
            parts.push(format!("priority:{p}"));
        }
        if let Some(ref s) = self.status {
            parts.push(format!("status:{s}"));
        }
        if self.overdue_only {
            parts.push("overdue".into());
        }
        if parts.is_empty() {
            "none".into()
        } else {
            parts.join(" ")
        }
    }

    pub fn matches(&self, task: &Task) -> bool {
        if let Some(ref g) = self.group {
            let task_group = task.group.as_ref().map(|gr| gr.name.as_str()).unwrap_or("");
            if !task_group.eq_ignore_ascii_case(g) {
                return false;
            }
        }
        if let Some(ref p) = self.priority {
            if !task.priority.eq_ignore_ascii_case(p) {
                return false;
            }
        }
        if let Some(ref s) = self.status {
            if !task.status.eq_ignore_ascii_case(s) {
                return false;
            }
        }
        if self.overdue_only && !task.is_overdue {
            return false;
        }
        true
    }
}

pub struct TuiApp {
    pub core: App,
    pub active_view: ActiveView,
    pub tasks: Vec<Task>,
    pub projections: Vec<ProjectedTask>,
    pub selected: usize,
    pub input_mode: InputMode,
    pub input_buffer: String,
    pub message: Option<(String, MessageKind)>,
    pub should_quit: bool,
    pub show_help: bool,

    pub focus_date: NaiveDate,
    pub week_start: NaiveDate,
    pub day_selected_idx: usize,

    pub filter: FilterState,
}

impl TuiApp {
    pub fn new(core: App) -> Self {
        let today = Utc::now().date_naive();
        let week_start = monday_of_week(today);
        let mut app = Self {
            core,
            active_view: ActiveView::Week,
            tasks: Vec::new(),
            projections: Vec::new(),
            selected: 0,
            input_mode: InputMode::Normal,
            input_buffer: String::new(),
            message: None,
            should_quit: false,
            show_help: false,
            focus_date: today,
            week_start,
            day_selected_idx: 0,
            filter: FilterState::default(),
        };
        app.refresh_tasks();
        app.refresh_projections();
        app
    }

    pub fn refresh_tasks(&mut self) {
        let filter = TaskFilter {
            include_all: true,
            ..Default::default()
        };
        match self.core.list_tasks(filter) {
            Ok(tasks) => {
                self.tasks = tasks;
                if self.selected >= self.tasks.len() && !self.tasks.is_empty() {
                    self.selected = self.tasks.len() - 1;
                }
            }
            Err(e) => {
                self.set_message(format!("Error loading tasks: {e}"), MessageKind::Error);
            }
        }
    }

    pub fn refresh_projections(&mut self) {
        let from = self.week_start;
        let to = from + Duration::days(90);
        let from_str = format!("{from}T00:00:00Z");
        let to_str = format!("{to}T00:00:00Z");
        match self.core.project_recurrences(&from_str, &to_str) {
            Ok(p) => self.projections = p,
            Err(_) => self.projections.clear(),
        }
    }

    pub fn tasks_for_date(&self, date: NaiveDate) -> Vec<&Task> {
        let today = Utc::now().date_naive();
        self.tasks
            .iter()
            .filter(|t| t.status == "pending")
            .filter(|t| self.filter.matches(t))
            .filter(|t| {
                if let Some(ref due) = t.due_at {
                    let task_date = parse_date(due).unwrap_or(today);
                    if task_date < today && t.is_overdue {
                        date == today
                    } else {
                        task_date == date
                    }
                } else {
                    false
                }
            })
            .collect()
    }

    pub fn filtered_tasks(&self) -> Vec<&Task> {
        self.tasks.iter().filter(|t| self.filter.matches(t)).collect()
    }

    pub fn projections_for_date(&self, date: NaiveDate) -> Vec<&ProjectedTask> {
        self.projections
            .iter()
            .filter(|p| {
                parse_date(&p.due_at)
                    .map(|d| d == date)
                    .unwrap_or(false)
            })
            .collect()
    }

    pub fn selected_task(&self) -> Option<&Task> {
        self.tasks.get(self.selected)
    }

    pub fn selected_task_id(&self) -> Option<String> {
        self.selected_task().map(|t| t.id.clone())
    }

    pub fn tasks_for_focus_date(&self) -> Vec<&Task> {
        self.tasks_for_date(self.focus_date)
    }

    pub fn day_selected_task(&self) -> Option<&Task> {
        let day_tasks = self.tasks_for_focus_date();
        day_tasks.get(self.day_selected_idx).copied()
    }

    pub fn day_selected_task_id(&self) -> Option<String> {
        self.day_selected_task().map(|t| t.id.clone())
    }

    // ── Navigation ─────────────────────────────────────────────────

    pub fn move_selection_up(&mut self) {
        if self.selected > 0 {
            self.selected -= 1;
        }
    }

    pub fn move_selection_down(&mut self) {
        if !self.tasks.is_empty() && self.selected < self.tasks.len() - 1 {
            self.selected += 1;
        }
    }

    pub fn navigate_week_left(&mut self) {
        self.week_start -= Duration::days(7);
        self.focus_date -= Duration::days(7);
        self.refresh_projections();
    }

    pub fn navigate_week_right(&mut self) {
        self.week_start += Duration::days(7);
        self.focus_date += Duration::days(7);
        self.refresh_projections();
    }

    pub fn navigate_day_left(&mut self) {
        self.focus_date -= Duration::days(1);
        self.week_start = monday_of_week(self.focus_date);
        self.day_selected_idx = 0;
        self.refresh_projections();
    }

    pub fn navigate_day_right(&mut self) {
        self.focus_date += Duration::days(1);
        self.week_start = monday_of_week(self.focus_date);
        self.day_selected_idx = 0;
        self.refresh_projections();
    }

    pub fn navigate_month_left(&mut self) {
        let (y, m) = if self.focus_date.month() == 1 {
            (self.focus_date.year() - 1, 12)
        } else {
            (self.focus_date.year(), self.focus_date.month() - 1)
        };
        let max_day = days_in_month(y, m);
        let day = self.focus_date.day().min(max_day);
        self.focus_date = NaiveDate::from_ymd_opt(y, m, day).unwrap_or(self.focus_date);
        self.week_start = monday_of_week(self.focus_date);
        self.refresh_projections();
    }

    pub fn navigate_month_right(&mut self) {
        let (y, m) = if self.focus_date.month() == 12 {
            (self.focus_date.year() + 1, 1)
        } else {
            (self.focus_date.year(), self.focus_date.month() + 1)
        };
        let max_day = days_in_month(y, m);
        let day = self.focus_date.day().min(max_day);
        self.focus_date = NaiveDate::from_ymd_opt(y, m, day).unwrap_or(self.focus_date);
        self.week_start = monday_of_week(self.focus_date);
        self.refresh_projections();
    }

    pub fn go_to_today(&mut self) {
        let today = Utc::now().date_naive();
        self.focus_date = today;
        self.week_start = monday_of_week(today);
        self.day_selected_idx = 0;
        self.refresh_projections();
    }

    pub fn switch_view(&mut self, view: ActiveView) {
        self.active_view = view;
        self.day_selected_idx = 0;
        if view == ActiveView::Week || view == ActiveView::Month {
            self.refresh_projections();
        }
    }

    // ── Messages ───────────────────────────────────────────────────

    pub fn set_message(&mut self, msg: String, kind: MessageKind) {
        self.message = Some((msg, kind));
    }

    pub fn clear_message(&mut self) {
        self.message = None;
    }

    // ── Task Actions ──────────────────────────────────────────────

    fn resolve_action_task_id(&self) -> Option<String> {
        match self.active_view {
            ActiveView::Day => self.day_selected_task_id(),
            _ => self.selected_task_id(),
        }
    }

    pub fn action_complete(&mut self) {
        let Some(id) = self.resolve_action_task_id() else { return };
        match self.core.complete_task(&id) {
            Ok(task) => {
                self.set_message(format!("Completed: {}", task.title), MessageKind::Info);
                self.refresh_tasks();
                self.refresh_projections();
            }
            Err(e) => self.set_message(format!("Error: {e}"), MessageKind::Error),
        }
    }

    pub fn action_skip(&mut self) {
        let Some(id) = self.resolve_action_task_id() else { return };
        match self.core.skip_task(&id) {
            Ok(task) => {
                self.set_message(format!("Skipped: {}", task.title), MessageKind::Info);
                self.refresh_tasks();
                self.refresh_projections();
            }
            Err(e) => self.set_message(format!("Error: {e}"), MessageKind::Error),
        }
    }

    pub fn action_cancel(&mut self) {
        let Some(id) = self.resolve_action_task_id() else { return };
        match self.core.cancel_task(&id) {
            Ok(task) => {
                self.set_message(format!("Cancelled: {}", task.title), MessageKind::Info);
                self.refresh_tasks();
                self.refresh_projections();
            }
            Err(e) => self.set_message(format!("Error: {e}"), MessageKind::Error),
        }
    }

    pub fn action_undo(&mut self) {
        match self.core.undo() {
            Ok(result) => {
                self.set_message(
                    format!("Undone: {} — {}", result.action, result.task.title),
                    MessageKind::Info,
                );
                self.refresh_tasks();
                self.refresh_projections();
            }
            Err(e) => self.set_message(format!("Error: {e}"), MessageKind::Error),
        }
    }

    pub fn begin_postpone(&mut self) {
        if self.resolve_action_task_id().is_none() {
            return;
        }
        self.input_mode = InputMode::PostponeDate;
        self.input_buffer.clear();
    }

    pub fn confirm_postpone(&mut self) {
        let Some(id) = self.resolve_action_task_id() else { return };
        let date = self.input_buffer.trim().to_string();
        self.input_mode = InputMode::Normal;
        self.input_buffer.clear();

        if date.is_empty() {
            self.set_message("Postpone cancelled".into(), MessageKind::Info);
            return;
        }

        match self.core.postpone_task(&id, &date, None) {
            Ok(task) => {
                self.set_message(
                    format!("Postponed: {} → {}", task.title, date),
                    MessageKind::Info,
                );
                self.refresh_tasks();
                self.refresh_projections();
            }
            Err(e) => self.set_message(format!("Error: {e}"), MessageKind::Error),
        }
    }

    pub fn cancel_input(&mut self) {
        self.input_mode = InputMode::Normal;
        self.input_buffer.clear();
        self.clear_message();
    }

    pub fn day_move_up(&mut self) {
        if self.day_selected_idx > 0 {
            self.day_selected_idx -= 1;
        }
    }

    pub fn day_move_down(&mut self) {
        let count = self.tasks_for_focus_date().len();
        if count > 0 && self.day_selected_idx < count - 1 {
            self.day_selected_idx += 1;
        }
    }

    // ── Filter ──────────────────────────────────────────────────────

    pub fn begin_filter(&mut self) {
        self.input_mode = InputMode::Filter;
        self.input_buffer.clear();
    }

    pub fn apply_filter(&mut self) {
        let input = self.input_buffer.trim().to_string();
        self.input_mode = InputMode::Normal;
        self.input_buffer.clear();

        if input.is_empty() {
            self.filter = FilterState::default();
            self.set_message("Filter cleared".into(), MessageKind::Info);
            return;
        }

        let mut new_filter = FilterState::default();
        for token in input.split_whitespace() {
            if let Some(val) = token.strip_prefix("g:").or_else(|| token.strip_prefix("group:")) {
                new_filter.group = Some(val.to_string());
            } else if let Some(val) = token.strip_prefix("p:").or_else(|| token.strip_prefix("priority:")) {
                new_filter.priority = Some(val.to_string());
            } else if let Some(val) = token.strip_prefix("s:").or_else(|| token.strip_prefix("status:")) {
                new_filter.status = Some(val.to_string());
            } else if token == "overdue" {
                new_filter.overdue_only = true;
            }
        }

        self.filter = new_filter.clone();
        self.selected = 0;
        self.day_selected_idx = 0;
        self.set_message(
            format!("Filter: {}", new_filter.summary()),
            MessageKind::Info,
        );
    }

    pub fn toggle_help(&mut self) {
        self.show_help = !self.show_help;
    }
}

// ── Helpers ──────────────────────────────────────────────────────────

pub fn monday_of_week(date: NaiveDate) -> NaiveDate {
    let days_from_monday = date.weekday().num_days_from_monday();
    date - Duration::days(days_from_monday as i64)
}

pub fn parse_date(iso: &str) -> Option<NaiveDate> {
    let date_part = iso.split('T').next().unwrap_or(iso);
    NaiveDate::parse_from_str(date_part, "%Y-%m-%d").ok()
}

fn days_in_month(year: i32, month: u32) -> u32 {
    if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)
    }
    .and_then(|d| d.pred_opt())
    .map(|d| d.day())
    .unwrap_or(28)
}

pub fn weekday_short(w: Weekday) -> &'static str {
    match w {
        Weekday::Mon => "Mon",
        Weekday::Tue => "Tue",
        Weekday::Wed => "Wed",
        Weekday::Thu => "Thu",
        Weekday::Fri => "Fri",
        Weekday::Sat => "Sat",
        Weekday::Sun => "Sun",
    }
}
