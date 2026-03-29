use ratatui::layout::{Constraint, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Cell, Row, Table, TableState};
use ratatui::Frame;

use crate::app::TuiApp;

pub fn render(f: &mut Frame, app: &TuiApp, area: Rect) {
    let header_cells = ["  ID", "Title", "Due", "Priority", "Status", "Group"]
        .iter()
        .map(|h| Cell::from(*h).style(Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)));
    let header = Row::new(header_cells).height(1);

    let filtered: Vec<&ultra_todo_core::models::task::Task> = app.filtered_tasks();
    let rows: Vec<Row> = filtered
        .iter()
        .enumerate()
        .map(|(i, task)| {
            let is_selected = i == app.selected;

            let id_short = if task.id.len() > 8 {
                &task.id[..8]
            } else {
                &task.id
            };

            let due_str = task
                .due_at
                .as_deref()
                .and_then(|d| d.split('T').next())
                .unwrap_or("—");

            let status_display = if task.is_overdue {
                "[OVERDUE]"
            } else {
                match task.status.as_str() {
                    "pending" => "pending",
                    "completed" => "done",
                    "skipped" => "skipped",
                    "cancelled" => "cancelled",
                    other => other,
                }
            };

            let group_name = task
                .group
                .as_ref()
                .map(|g| g.name.as_str())
                .unwrap_or("—");

            let group_color = task
                .group
                .as_ref()
                .map(|g| parse_hex_color(&g.color))
                .unwrap_or(Color::Gray);

            let status_color = if task.is_overdue {
                Color::Red
            } else {
                match task.status.as_str() {
                    "completed" => Color::Green,
                    "skipped" => Color::DarkGray,
                    "cancelled" => Color::DarkGray,
                    _ => Color::White,
                }
            };

            let priority_color = match task.priority.as_str() {
                "urgent" => Color::Red,
                "high" => Color::LightRed,
                "medium" => Color::Yellow,
                "low" => Color::Blue,
                _ => Color::DarkGray,
            };

            let row_style = if is_selected {
                Style::default().bg(Color::DarkGray)
            } else {
                Style::default()
            };

            let postpone_indicator = if task.postpone_count > 0 {
                format!(" ({}x)", task.postpone_count)
            } else {
                String::new()
            };

            Row::new(vec![
                Cell::from(format!("  {id_short}")),
                Cell::from(format!("{}{}", task.title, postpone_indicator)),
                Cell::from(due_str.to_string()),
                Cell::from(task.priority.clone()).style(Style::default().fg(priority_color)),
                Cell::from(status_display.to_string()).style(Style::default().fg(status_color)),
                Cell::from(group_name.to_string()).style(Style::default().fg(group_color)),
            ])
            .style(row_style)
        })
        .collect();

    let widths = [
        Constraint::Length(10),
        Constraint::Min(20),
        Constraint::Length(12),
        Constraint::Length(10),
        Constraint::Length(12),
        Constraint::Length(14),
    ];

    let filter_indicator = if app.filter.is_active() {
        format!(" [filter: {}]", app.filter.summary())
    } else {
        String::new()
    };
    let title = format!(" Tasks ({}{}) ", filtered.len(), filter_indicator);
    let table = Table::new(rows, widths)
        .header(header)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(Line::from(Span::styled(
                    title,
                    Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
                ))),
        )
        .row_highlight_style(Style::default().add_modifier(Modifier::BOLD));

    let mut state = TableState::default();
    if !app.tasks.is_empty() {
        state.select(Some(app.selected));
    }

    f.render_stateful_widget(table, area, &mut state);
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
