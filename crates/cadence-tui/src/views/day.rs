use chrono::Utc;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use ratatui::Frame;

use crate::app::TuiApp;

pub fn render(f: &mut Frame, app: &TuiApp, area: Rect) {
    let today = Utc::now().date_naive();
    let is_today = app.focus_date == today;

    let date_label = if is_today {
        format!("{} (today)", app.focus_date.format("%A, %B %d, %Y"))
    } else {
        app.focus_date.format("%A, %B %d, %Y").to_string()
    };

    let title_style = if is_today {
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD)
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .title(Line::from(Span::styled(
            format!(" {date_label} "),
            title_style,
        )));

    let inner = block.inner(area);
    f.render_widget(block, area);

    let tasks = app.tasks_for_date(app.focus_date);
    let projections = app.projections_for_date(app.focus_date);

    if tasks.is_empty() && projections.is_empty() {
        let empty = Paragraph::new(Line::from(Span::styled(
            "No tasks for this day",
            Style::default().fg(Color::DarkGray),
        )));
        f.render_widget(empty, inner);
        return;
    }

    let mut lines: Vec<Line> = Vec::new();

    for (idx, task) in tasks.iter().enumerate() {
        let is_selected = idx == app.day_selected_idx;

        let group_color = task
            .group
            .as_ref()
            .map(|g| parse_hex_color(&g.color))
            .unwrap_or(Color::Gray);

        let indicator = if is_selected { "▶ " } else { "  " };
        let indicator_style = if is_selected {
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default()
        };

        let title_style = if task.is_overdue {
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)
        } else if is_selected {
            Style::default()
                .fg(group_color)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(group_color)
        };

        let priority_color = match task.priority.as_str() {
            "urgent" => Color::Red,
            "high" => Color::LightRed,
            "medium" => Color::Yellow,
            "low" => Color::Blue,
            _ => Color::DarkGray,
        };

        let overdue_tag = if task.is_overdue { " [OVERDUE]" } else { "" };
        let postpone_tag = if task.postpone_count > 0 {
            format!(" ({}× postponed)", task.postpone_count)
        } else {
            String::new()
        };

        lines.push(Line::from(vec![
            Span::styled(indicator, indicator_style),
            Span::styled(&task.title, title_style),
            Span::styled(overdue_tag, Style::default().fg(Color::Red)),
            Span::styled(postpone_tag, Style::default().fg(Color::DarkGray)),
        ]));

        let detail_indent = "    ";
        let group_name = task
            .group
            .as_ref()
            .map(|g| g.name.as_str())
            .unwrap_or("—");

        lines.push(Line::from(vec![
            Span::raw(detail_indent),
            Span::styled(
                format!("[{}]", task.priority),
                Style::default().fg(priority_color),
            ),
            Span::raw("  "),
            Span::styled(group_name, Style::default().fg(group_color)),
            Span::raw("  "),
            Span::styled(
                format!("#{}", &task.id[..8.min(task.id.len())]),
                Style::default().fg(Color::DarkGray),
            ),
        ]));

        if let Some(ref notes) = task.notes {
            let truncated = if notes.len() > 60 {
                format!("{}…", &notes[..59])
            } else {
                notes.clone()
            };
            lines.push(Line::from(vec![
                Span::raw(detail_indent),
                Span::styled(truncated, Style::default().fg(Color::DarkGray)),
            ]));
        }

        lines.push(Line::from(""));
    }

    if !projections.is_empty() {
        lines.push(Line::from(Span::styled(
            "── Projected (recurring) ──",
            Style::default()
                .fg(Color::DarkGray)
                .add_modifier(Modifier::ITALIC),
        )));

        for proj in &projections {
            lines.push(Line::from(vec![
                Span::styled("  ◇ ", Style::default().fg(Color::DarkGray)),
                Span::styled(
                    &proj.title,
                    Style::default()
                        .fg(Color::DarkGray)
                        .add_modifier(Modifier::ITALIC),
                ),
            ]));
        }
    }

    let content = Paragraph::new(lines).wrap(Wrap { trim: false });
    f.render_widget(content, inner);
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
