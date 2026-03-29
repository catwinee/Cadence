mod app;
mod views;

use std::io;
use std::path::PathBuf;
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph};
use ratatui::Terminal;

use app::{ActiveView, InputMode, MessageKind, TuiApp};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db_path = resolve_db_path();

    let core = ultra_todo_core::App::new(&db_path)?;

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = TuiApp::new(core);
    let result = run_loop(&mut terminal, &mut app);

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    result
}

fn run_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut TuiApp,
) -> Result<(), Box<dyn std::error::Error>> {
    loop {
        terminal.draw(|f| ui(f, app))?;

        if event::poll(Duration::from_millis(250))? {
            match event::read()? {
                Event::Key(key) => handle_key(app, key),
                Event::Resize(_, _) => {} // ratatui re-renders on next draw()
                _ => {}
            }
        }

        if app.should_quit {
            return Ok(());
        }
    }
}

fn ui(f: &mut ratatui::Frame, app: &TuiApp) {
    let size = f.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(3), Constraint::Length(3)])
        .split(size);

    match app.active_view {
        ActiveView::List => views::list::render(f, app, chunks[0]),
        ActiveView::Week => views::week::render(f, app, chunks[0]),
        ActiveView::Month => views::month::render(f, app, chunks[0]),
        ActiveView::Day => views::day::render(f, app, chunks[0]),
        ActiveView::Detail => {
            if let Some(task) = app.selected_task() {
                views::detail::render(f, task, chunks[0]);
            } else {
                views::list::render(f, app, chunks[0]);
            }
        }
    }

    render_status_bar(f, app, chunks[1]);

    if app.input_mode == InputMode::PostponeDate {
        render_input_dialog(f, app, size);
    }

    if app.input_mode == InputMode::Filter {
        render_filter_dialog(f, app, size);
    }

    if app.show_help {
        render_help_overlay(f, size);
    }
}

fn render_status_bar(f: &mut ratatui::Frame, app: &TuiApp, area: Rect) {
    let (msg_text, msg_color) = match &app.message {
        Some((msg, MessageKind::Error)) => (msg.as_str(), Color::Red),
        Some((msg, MessageKind::Info)) => (msg.as_str(), Color::Green),
        None => ("", Color::DarkGray),
    };

    let view_name = match app.active_view {
        ActiveView::List => "LIST",
        ActiveView::Week => "WEEK",
        ActiveView::Month => "MONTH",
        ActiveView::Day => "DAY",
        ActiveView::Detail => "DETAIL",
    };

    let hints = match app.active_view {
        ActiveView::Week => {
            "h/l:±week  t:today  Enter:day  /:filter  ?:help  1-4:views  c/s/p/x/u:actions  q:quit"
        }
        ActiveView::Month => {
            "h/l:±month  j/k:±week  t:today  Enter:day  /:filter  ?:help  1-4:views  q:quit"
        }
        ActiveView::Day => {
            "h/l:±day  j/k:nav  t:today  /:filter  ?:help  c/s/p/x/u:actions  1-4:views  q:quit"
        }
        ActiveView::List => {
            "j/k:nav  Enter:detail  /:filter  ?:help  c/s/p/x/u:actions  1-4:views  r:refresh  q:quit"
        }
        ActiveView::Detail => "Esc:back  c/s/p/x/u:actions  ?:help",
    };

    let filter_span = if app.filter.is_active() {
        Span::styled(
            format!(" FILTER: {} ", app.filter.summary()),
            Style::default()
                .fg(Color::Black)
                .bg(Color::Magenta)
                .add_modifier(Modifier::BOLD),
        )
    } else {
        Span::raw("")
    };

    let status_line = Line::from(vec![
        Span::styled(
            format!(" {view_name} "),
            Style::default()
                .fg(Color::Black)
                .bg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(" "),
        Span::styled(
            format!("{}", app.focus_date.format("%Y-%m-%d")),
            Style::default().fg(Color::Yellow),
        ),
        Span::raw(" "),
        filter_span,
        Span::raw(" "),
        Span::styled(msg_text, Style::default().fg(msg_color)),
    ]);

    let hints_line = Line::from(Span::styled(
        format!(" {hints}"),
        Style::default().fg(Color::DarkGray),
    ));

    let bar = Paragraph::new(vec![status_line, hints_line]).block(
        Block::default()
            .borders(Borders::TOP)
            .border_style(Style::default().fg(Color::DarkGray)),
    );

    f.render_widget(bar, area);
}

fn render_input_dialog(f: &mut ratatui::Frame, app: &TuiApp, size: Rect) {
    let width = 44u16;
    let height = 5u16;
    let x = size.width.saturating_sub(width) / 2;
    let y = size.height.saturating_sub(height) / 2;
    let dialog_area = Rect::new(x, y, width.min(size.width), height.min(size.height));

    f.render_widget(Clear, dialog_area);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan))
        .title(Line::from(Span::styled(
            " Postpone ",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )));

    let inner = block.inner(dialog_area);
    f.render_widget(block, dialog_area);

    let lines = vec![
        Line::from("New due date (YYYY-MM-DD):"),
        Line::from(Span::styled(
            format!("{}_", app.input_buffer),
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            "Enter to confirm, Esc to cancel",
            Style::default().fg(Color::DarkGray),
        )),
    ];

    let input = Paragraph::new(lines);
    f.render_widget(input, inner);
}

// ── Key Handling ──────────────────────────────────────────────────────

fn handle_key(app: &mut TuiApp, key: KeyEvent) {
    if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
        app.should_quit = true;
        return;
    }

    if app.show_help {
        app.show_help = false;
        return;
    }

    match app.input_mode {
        InputMode::PostponeDate => handle_postpone_input(app, key),
        InputMode::Filter => handle_filter_input(app, key),
        InputMode::Normal => handle_normal_mode(app, key),
    }
}

fn handle_normal_mode(app: &mut TuiApp, key: KeyEvent) {
    if handle_view_switch(app, key) {
        return;
    }

    match app.active_view {
        ActiveView::List => handle_list_keys(app, key),
        ActiveView::Week => handle_week_keys(app, key),
        ActiveView::Month => handle_month_keys(app, key),
        ActiveView::Day => handle_day_keys(app, key),
        ActiveView::Detail => handle_detail_keys(app, key),
    }
}

fn handle_view_switch(app: &mut TuiApp, key: KeyEvent) -> bool {
    match key.code {
        KeyCode::Char('1') => {
            app.switch_view(ActiveView::Week);
            true
        }
        KeyCode::Char('2') => {
            app.switch_view(ActiveView::Month);
            true
        }
        KeyCode::Char('3') => {
            app.switch_view(ActiveView::Day);
            true
        }
        KeyCode::Char('4') => {
            app.switch_view(ActiveView::List);
            true
        }
        KeyCode::Char('/') => {
            app.begin_filter();
            true
        }
        KeyCode::Char('?') => {
            app.toggle_help();
            true
        }
        _ => false,
    }
}

fn handle_list_keys(app: &mut TuiApp, key: KeyEvent) {
    match key.code {
        KeyCode::Char('q') => app.should_quit = true,
        KeyCode::Char('j') | KeyCode::Down => app.move_selection_down(),
        KeyCode::Char('k') | KeyCode::Up => app.move_selection_up(),
        KeyCode::Home | KeyCode::Char('g') => app.selected = 0,
        KeyCode::Char('G') | KeyCode::End => {
            if !app.tasks.is_empty() {
                app.selected = app.tasks.len() - 1;
            }
        }
        KeyCode::Enter => {
            if app.selected_task().is_some() {
                app.active_view = ActiveView::Detail;
            }
        }
        KeyCode::Char('c') => app.action_complete(),
        KeyCode::Char('s') => app.action_skip(),
        KeyCode::Char('x') => app.action_cancel(),
        KeyCode::Char('p') => app.begin_postpone(),
        KeyCode::Char('u') => app.action_undo(),
        KeyCode::Char('t') => app.go_to_today(),
        KeyCode::Char('r') => {
            app.refresh_tasks();
            app.set_message("Refreshed".into(), MessageKind::Info);
        }
        _ => {}
    }
}

fn handle_week_keys(app: &mut TuiApp, key: KeyEvent) {
    match key.code {
        KeyCode::Char('q') => app.should_quit = true,
        KeyCode::Char('h') | KeyCode::Left => app.navigate_week_left(),
        KeyCode::Char('l') | KeyCode::Right => app.navigate_week_right(),
        KeyCode::Char('t') => app.go_to_today(),
        KeyCode::Enter => app.switch_view(ActiveView::Day),
        KeyCode::Char('c') => app.action_complete(),
        KeyCode::Char('s') => app.action_skip(),
        KeyCode::Char('x') => app.action_cancel(),
        KeyCode::Char('p') => app.begin_postpone(),
        KeyCode::Char('u') => app.action_undo(),
        KeyCode::Char('r') => {
            app.refresh_tasks();
            app.refresh_projections();
            app.set_message("Refreshed".into(), MessageKind::Info);
        }
        _ => {}
    }
}

fn handle_month_keys(app: &mut TuiApp, key: KeyEvent) {
    match key.code {
        KeyCode::Char('q') => app.should_quit = true,
        KeyCode::Char('h') | KeyCode::Left => app.navigate_month_left(),
        KeyCode::Char('l') | KeyCode::Right => app.navigate_month_right(),
        KeyCode::Char('j') | KeyCode::Down => {
            app.focus_date += chrono::Duration::days(7);
            app.refresh_projections();
        }
        KeyCode::Char('k') | KeyCode::Up => {
            app.focus_date -= chrono::Duration::days(7);
            app.refresh_projections();
        }
        KeyCode::Char('t') => app.go_to_today(),
        KeyCode::Enter => app.switch_view(ActiveView::Day),
        KeyCode::Char('r') => {
            app.refresh_tasks();
            app.refresh_projections();
            app.set_message("Refreshed".into(), MessageKind::Info);
        }
        _ => {}
    }
}

fn handle_day_keys(app: &mut TuiApp, key: KeyEvent) {
    match key.code {
        KeyCode::Char('q') => app.should_quit = true,
        KeyCode::Char('h') | KeyCode::Left => app.navigate_day_left(),
        KeyCode::Char('l') | KeyCode::Right => app.navigate_day_right(),
        KeyCode::Char('j') | KeyCode::Down => app.day_move_down(),
        KeyCode::Char('k') | KeyCode::Up => app.day_move_up(),
        KeyCode::Char('t') => app.go_to_today(),
        KeyCode::Char('c') => app.action_complete(),
        KeyCode::Char('s') => app.action_skip(),
        KeyCode::Char('x') => app.action_cancel(),
        KeyCode::Char('p') => app.begin_postpone(),
        KeyCode::Char('u') => app.action_undo(),
        KeyCode::Enter => {
            if app.day_selected_task().is_some() {
                app.active_view = ActiveView::Detail;
            }
        }
        KeyCode::Char('r') => {
            app.refresh_tasks();
            app.refresh_projections();
            app.set_message("Refreshed".into(), MessageKind::Info);
        }
        _ => {}
    }
}

fn handle_detail_keys(app: &mut TuiApp, key: KeyEvent) {
    match key.code {
        KeyCode::Esc | KeyCode::Backspace | KeyCode::Char('q') => {
            app.active_view = ActiveView::List;
            app.clear_message();
        }
        KeyCode::Char('c') => {
            app.action_complete();
            app.active_view = ActiveView::List;
        }
        KeyCode::Char('s') => {
            app.action_skip();
            app.active_view = ActiveView::List;
        }
        KeyCode::Char('x') => {
            app.action_cancel();
            app.active_view = ActiveView::List;
        }
        KeyCode::Char('p') => app.begin_postpone(),
        KeyCode::Char('u') => app.action_undo(),
        _ => {}
    }
}

fn handle_filter_input(app: &mut TuiApp, key: KeyEvent) {
    match key.code {
        KeyCode::Esc => app.cancel_input(),
        KeyCode::Enter => app.apply_filter(),
        KeyCode::Backspace => {
            app.input_buffer.pop();
        }
        KeyCode::Char(ch) => {
            app.input_buffer.push(ch);
        }
        _ => {}
    }
}

fn handle_postpone_input(app: &mut TuiApp, key: KeyEvent) {
    match key.code {
        KeyCode::Esc => app.cancel_input(),
        KeyCode::Enter => app.confirm_postpone(),
        KeyCode::Backspace => {
            app.input_buffer.pop();
        }
        KeyCode::Char(ch) => {
            if app.input_buffer.len() < 10 {
                app.input_buffer.push(ch);
            }
        }
        _ => {}
    }
}

fn render_filter_dialog(f: &mut ratatui::Frame, app: &TuiApp, size: Rect) {
    let width = 56u16;
    let height = 7u16;
    let x = size.width.saturating_sub(width) / 2;
    let y = size.height.saturating_sub(height) / 2;
    let dialog_area = Rect::new(x, y, width.min(size.width), height.min(size.height));

    f.render_widget(Clear, dialog_area);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Magenta))
        .title(Line::from(Span::styled(
            " Filter ",
            Style::default()
                .fg(Color::Magenta)
                .add_modifier(Modifier::BOLD),
        )));

    let inner = block.inner(dialog_area);
    f.render_widget(block, dialog_area);

    let lines = vec![
        Line::from("Syntax: g:Group p:priority s:status overdue"),
        Line::from(Span::styled(
            "Example: g:Health p:high",
            Style::default().fg(Color::DarkGray),
        )),
        Line::from(""),
        Line::from(Span::styled(
            format!(">{}_", app.input_buffer),
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            "Enter to apply (empty=clear), Esc to cancel",
            Style::default().fg(Color::DarkGray),
        )),
    ];

    let content = Paragraph::new(lines);
    f.render_widget(content, inner);
}

fn help_key<'a>(key: &str, desc: &str) -> Line<'a> {
    Line::from(vec![
        Span::styled(
            format!("  {key:<12}"),
            Style::default().fg(Color::Yellow),
        ),
        Span::styled(desc.to_string(), Style::default()),
    ])
}

fn render_help_overlay(f: &mut ratatui::Frame, size: Rect) {
    let width = 62u16;
    let height = 28u16;
    let x = size.width.saturating_sub(width) / 2;
    let y = size.height.saturating_sub(height) / 2;
    let dialog_area = Rect::new(x, y, width.min(size.width), height.min(size.height));

    f.render_widget(Clear, dialog_area);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Yellow))
        .title(Line::from(Span::styled(
            " Help — Keybindings ",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )));

    let inner = block.inner(dialog_area);
    f.render_widget(block, dialog_area);

    let lines = vec![
        Line::from(Span::styled("── Views ──", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))),
        help_key("1", "Week view"),
        help_key("2", "Month view"),
        help_key("3", "Day view"),
        help_key("4", "List view"),
        Line::from(""),
        Line::from(Span::styled("── Navigation ──", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))),
        help_key("j / ↓", "Move down / next"),
        help_key("k / ↑", "Move up / previous"),
        help_key("h / ←", "Previous week/day/month"),
        help_key("l / →", "Next week/day/month"),
        help_key("t", "Go to today"),
        help_key("Enter", "Open day/detail view"),
        help_key("Esc", "Go back"),
        Line::from(""),
        Line::from(Span::styled("── Actions ──", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))),
        help_key("c", "Complete selected task"),
        help_key("s", "Skip selected task"),
        help_key("x", "Cancel selected task"),
        help_key("p", "Postpone selected task"),
        help_key("u", "Undo last action"),
        help_key("r", "Refresh tasks"),
        Line::from(""),
        Line::from(Span::styled("── Other ──", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))),
        help_key("/", "Open filter"),
        help_key("?", "Toggle this help"),
        help_key("q / Ctrl-C", "Quit"),
    ];

    let content = Paragraph::new(lines);
    f.render_widget(content, inner);
}

fn resolve_db_path() -> PathBuf {
    if let Ok(path) = std::env::var("ULTRA_TODO_DB") {
        return PathBuf::from(path);
    }

    let data_dir = dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("ultra-todo");

    std::fs::create_dir_all(&data_dir).ok();
    data_dir.join("ultra-todo.db")
}
