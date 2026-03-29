use chrono::{Datelike, Duration, NaiveDate, Utc};
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Frame;

use crate::app::TuiApp;

pub fn render(f: &mut Frame, app: &TuiApp, area: Rect) {
    let today = Utc::now().date_naive();
    let year = app.focus_date.year();
    let month = app.focus_date.month();

    let month_name = month_name(month);
    let block = Block::default()
        .borders(Borders::ALL)
        .title(Line::from(Span::styled(
            format!(" {month_name} {year} "),
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )));

    let inner = block.inner(area);
    f.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Min(0)])
        .split(inner);

    let header = Line::from(vec![
        Span::styled("  Mon ", Style::default().fg(Color::Yellow)),
        Span::styled("  Tue ", Style::default().fg(Color::Yellow)),
        Span::styled("  Wed ", Style::default().fg(Color::Yellow)),
        Span::styled("  Thu ", Style::default().fg(Color::Yellow)),
        Span::styled("  Fri ", Style::default().fg(Color::Yellow)),
        Span::styled("  Sat ", Style::default().fg(Color::DarkGray)),
        Span::styled("  Sun ", Style::default().fg(Color::DarkGray)),
    ]);
    f.render_widget(Paragraph::new(header), chunks[0]);

    let first_of_month = NaiveDate::from_ymd_opt(year, month, 1).unwrap_or(app.focus_date);
    let days_from_monday = first_of_month.weekday().num_days_from_monday();
    let start_date = first_of_month - Duration::days(days_from_monday as i64);

    let num_weeks = 6;
    let week_constraints: Vec<Constraint> = (0..num_weeks)
        .map(|_| Constraint::Length(2))
        .collect();
    let week_rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints(week_constraints)
        .split(chunks[1]);

    for week_idx in 0..num_weeks {
        let col_constraints: Vec<Constraint> = (0..7).map(|_| Constraint::Ratio(1, 7)).collect();
        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints(col_constraints)
            .split(week_rows[week_idx]);

        for day_idx in 0..7 {
            let date = start_date + Duration::days((week_idx * 7 + day_idx) as i64);
            let in_month = date.month() == month;
            let task_count = app.tasks_for_date(date).len();
            let proj_count = app.projections_for_date(date).len();

            let is_today = date == today;
            let is_focus = date == app.focus_date;

            let day_num = format!("{:>2}", date.day());
            let count_str = if task_count > 0 {
                format!(" {task_count}t")
            } else if proj_count > 0 {
                format!(" {proj_count}p")
            } else {
                String::new()
            };

            let style = if is_focus {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else if is_today {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Cyan)
                    .add_modifier(Modifier::BOLD)
            } else if !in_month {
                Style::default().fg(Color::DarkGray)
            } else if task_count > 0 {
                Style::default().fg(Color::White)
            } else {
                Style::default().fg(Color::Gray)
            };

            let count_style = if is_focus || is_today {
                style
            } else if task_count > 0 {
                Style::default().fg(Color::Green)
            } else {
                Style::default().fg(Color::DarkGray)
            };

            let line = Line::from(vec![
                Span::styled(day_num, style),
                Span::styled(count_str, count_style),
            ]);

            f.render_widget(Paragraph::new(line), cols[day_idx]);
        }
    }
}

fn month_name(m: u32) -> &'static str {
    match m {
        1 => "January",
        2 => "February",
        3 => "March",
        4 => "April",
        5 => "May",
        6 => "June",
        7 => "July",
        8 => "August",
        9 => "September",
        10 => "October",
        11 => "November",
        12 => "December",
        _ => "???",
    }
}
