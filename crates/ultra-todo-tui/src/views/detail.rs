use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use ratatui::Frame;

use ultra_todo_core::models::task::Task;

pub fn render(f: &mut Frame, task: &Task, area: Rect) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(Line::from(Span::styled(
            " Task Detail ",
            Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
        )));

    let inner = block.inner(area);
    f.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0)])
        .split(inner);

    let mut lines: Vec<Line> = Vec::new();

    lines.push(Line::from(vec![
        Span::styled("Title: ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        Span::raw(&task.title),
    ]));

    lines.push(Line::from(vec![
        Span::styled("ID:    ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        Span::styled(&task.id, Style::default().fg(Color::DarkGray)),
    ]));

    let status_color = if task.is_overdue {
        Color::Red
    } else {
        match task.status.as_str() {
            "completed" => Color::Green,
            "skipped" | "cancelled" => Color::DarkGray,
            _ => Color::White,
        }
    };
    let status_text = if task.is_overdue {
        format!("{} [OVERDUE]", task.status)
    } else {
        task.status.clone()
    };
    lines.push(Line::from(vec![
        Span::styled("Status:", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        Span::raw(" "),
        Span::styled(status_text, Style::default().fg(status_color)),
    ]));

    let priority_color = match task.priority.as_str() {
        "urgent" => Color::Red,
        "high" => Color::LightRed,
        "medium" => Color::Yellow,
        "low" => Color::Blue,
        _ => Color::DarkGray,
    };
    lines.push(Line::from(vec![
        Span::styled("Priority: ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        Span::styled(&task.priority, Style::default().fg(priority_color)),
    ]));

    if let Some(ref due) = task.due_at {
        let date = due.split('T').next().unwrap_or(due);
        lines.push(Line::from(vec![
            Span::styled("Due:   ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            Span::raw(date),
        ]));
    }

    if let Some(ref group) = task.group {
        lines.push(Line::from(vec![
            Span::styled("Group: ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            Span::raw(&group.name),
        ]));
    }

    lines.push(Line::from(""));

    if task.postpone_count > 0 {
        lines.push(Line::from(vec![
            Span::styled("Postponed: ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            Span::styled(
                format!("{}× (total: {} min)", task.postpone_count, task.total_postpone_minutes),
                Style::default().fg(Color::Red),
            ),
        ]));
    }

    if let Some(ref desc) = task.description {
        lines.push(Line::from(vec![
            Span::styled("Description: ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            Span::raw(desc),
        ]));
    }

    if let Some(ref notes) = task.notes {
        lines.push(Line::from(vec![
            Span::styled("Notes: ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            Span::raw(notes),
        ]));
    }

    if let Some(ref url) = task.external_url {
        lines.push(Line::from(vec![
            Span::styled("URL:   ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            Span::styled(url, Style::default().fg(Color::Blue)),
        ]));
    }

    if let Some(ref tags) = task.tags {
        if !tags.is_empty() {
            lines.push(Line::from(vec![
                Span::styled("Tags:  ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
                Span::raw(tags.join(", ")),
            ]));
        }
    }

    if let Some(ref recurrence) = task.recurrence {
        lines.push(Line::from(vec![
            Span::styled("Recurrence: ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            Span::raw(format!("{} ({})", format_pattern(&recurrence.pattern), recurrence.anchor_mode)),
        ]));
    }

    if let Some(ref custom) = task.custom_fields {
        if !custom.is_empty() {
            lines.push(Line::from(""));
            lines.push(Line::from(Span::styled(
                "Custom Fields:",
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
            )));
            for (k, v) in custom {
                lines.push(Line::from(format!("  {k}: {v}")));
            }
        }
    }

    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled("Created: ", Style::default().fg(Color::DarkGray)),
        Span::styled(&task.created_at, Style::default().fg(Color::DarkGray)),
    ]));
    lines.push(Line::from(vec![
        Span::styled("Updated: ", Style::default().fg(Color::DarkGray)),
        Span::styled(&task.updated_at, Style::default().fg(Color::DarkGray)),
    ]));

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "Press Esc/Backspace to go back",
        Style::default().fg(Color::DarkGray),
    )));

    let detail = Paragraph::new(lines).wrap(Wrap { trim: false });
    f.render_widget(detail, chunks[0]);
}

fn format_pattern(pattern: &ultra_todo_core::models::recurrence::RecurrencePattern) -> String {
    use ultra_todo_core::models::recurrence::RecurrencePattern;
    match pattern {
        RecurrencePattern::Simple { value, unit } => format!("every {value} {unit}(s)"),
        RecurrencePattern::WeeklyOnDays { days } => format!("weekly on {}", days.join(", ")),
        RecurrencePattern::MonthlyOnDay { day } => format!("monthly on day {day}"),
        RecurrencePattern::MonthlyOnNthWeekday { nth, weekday } => {
            format!("monthly {nth} {weekday}")
        }
        RecurrencePattern::YearlyLunar { month, day, leap_month } => {
            let leap = if *leap_month { " (leap)" } else { "" };
            format!("lunar {month}-{day}{leap}")
        }
    }
}
