use chrono::{Datelike, Duration, NaiveDate, Utc};
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use ratatui::Frame;

use crate::app::{weekday_short, TuiApp};

pub fn render(f: &mut Frame, app: &TuiApp, area: Rect) {
    let today = Utc::now().date_naive();

    let block = Block::default()
        .borders(Borders::ALL)
        .title(Line::from(Span::styled(
            format!(
                " Week: {} — {} ",
                app.week_start.format("%b %d"),
                (app.week_start + Duration::days(6)).format("%b %d, %Y"),
            ),
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )));

    let inner = block.inner(area);
    f.render_widget(block, area);

    let col_constraints: Vec<Constraint> = (0..7).map(|_| Constraint::Ratio(1, 7)).collect();
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(col_constraints)
        .split(inner);

    for i in 0..7 {
        let date = app.week_start + Duration::days(i as i64);
        render_day_column(f, app, date, today, columns[i]);
    }
}

fn render_day_column(f: &mut Frame, app: &TuiApp, date: NaiveDate, today: NaiveDate, area: Rect) {
    let is_today = date == today;
    let is_focus = date == app.focus_date;

    let header_style = if is_today {
        Style::default()
            .fg(Color::Black)
            .bg(Color::Cyan)
            .add_modifier(Modifier::BOLD)
    } else if is_focus {
        Style::default()
            .fg(Color::Black)
            .bg(Color::Yellow)
            .add_modifier(Modifier::BOLD)
    } else if date.weekday() == chrono::Weekday::Sat || date.weekday() == chrono::Weekday::Sun {
        Style::default().fg(Color::DarkGray)
    } else {
        Style::default().fg(Color::White)
    };

    let border_style = if is_focus {
        Style::default().fg(Color::Yellow)
    } else if is_today {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let header = format!("{} {}", weekday_short(date.weekday()), date.format("%d"));

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(border_style)
        .title(Line::from(Span::styled(header, header_style)));

    let inner = block.inner(area);
    f.render_widget(block, area);

    let tasks = app.tasks_for_date(date);
    let projections = app.projections_for_date(date);

    let mut lines: Vec<Line> = Vec::new();

    for task in &tasks {
        let group_color = task
            .group
            .as_ref()
            .map(|g| parse_hex_color(&g.color))
            .unwrap_or(Color::Gray);

        let status_prefix = if task.is_overdue { "! " } else { "  " };
        let prefix_style = if task.is_overdue {
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)
        } else {
            Style::default()
        };

        let title = truncate_str(&task.title, inner.width.saturating_sub(4) as usize);
        let title_style = if task.is_overdue {
            Style::default().fg(Color::Red)
        } else {
            Style::default().fg(group_color)
        };

        lines.push(Line::from(vec![
            Span::styled(status_prefix, prefix_style),
            Span::styled(title, title_style),
        ]));
    }

    for proj in &projections {
        let title = truncate_str(&proj.title, inner.width.saturating_sub(4) as usize);
        lines.push(Line::from(Span::styled(
            format!("  {title}"),
            Style::default()
                .fg(Color::DarkGray)
                .add_modifier(Modifier::ITALIC),
        )));
    }

    if lines.is_empty() {
        lines.push(Line::from(Span::styled(
            "  —",
            Style::default().fg(Color::DarkGray),
        )));
    }

    let content = Paragraph::new(lines).wrap(Wrap { trim: false });
    f.render_widget(content, inner);
}

fn truncate_str(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else if max > 1 {
        let mut result: String = s.chars().take(max - 1).collect();
        result.push('…');
        result
    } else {
        "…".to_string()
    }
}

fn parse_hex_color(hex: &str) -> Color {
    let hex = hex.trim_start_matches('#');
    if hex.len() != 6 {
        return Color::White;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(255);
    let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(255);
    let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(255);
    Color::Rgb(r, g, b)
}
