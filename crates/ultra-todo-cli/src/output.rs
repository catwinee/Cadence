use colored::Colorize;
use comfy_table::{Cell, Color, Table};
use serde::Serialize;
use ultra_todo_core::models::{Task, TaskGroup, TaskHistoryEntry, TaskTree, UndoResult};

pub fn print_json<T: Serialize>(value: &T) -> Result<(), Box<dyn std::error::Error>> {
    println!("{}", serde_json::to_string_pretty(value)?);
    Ok(())
}

pub fn print_json_error(message: &str, code: &str) {
    let envelope = serde_json::json!({
        "error": message,
        "code": code,
    });
    println!("{}", serde_json::to_string_pretty(&envelope).unwrap_or_else(|_| {
        format!(r#"{{"error":"{}","code":"INTERNAL"}}"#, message)
    }));
}

pub fn print_task_detail(task: &Task) {
    let status_display = if task.is_overdue {
        format!("{} {}", task.status, "[OVERDUE]".red().bold())
    } else {
        task.status.clone()
    };

    let priority_display = match task.priority.as_str() {
        "urgent" => task.priority.red().bold().to_string(),
        "high" => task.priority.red().to_string(),
        "medium" => task.priority.yellow().to_string(),
        "low" => task.priority.blue().to_string(),
        _ => task.priority.clone(),
    };

    println!("{}: {}", "ID".dimmed(), task.id);
    println!("{}: {}", "Title".dimmed(), task.title.bold());
    println!("{}: {}", "Status".dimmed(), status_display);
    println!("{}: {}", "Priority".dimmed(), priority_display);

    if let Some(ref group) = task.group {
        println!("{}: {}", "Group".dimmed(), group.name);
    }
    if let Some(ref due) = task.due_at {
        let due_display = if task.is_overdue {
            due.red().to_string()
        } else {
            due.to_string()
        };
        println!("{}: {}", "Due".dimmed(), due_display);
    }
    if let Some(ref tags) = task.tags {
        if !tags.is_empty() {
            println!("{}: {}", "Tags".dimmed(), tags.join(", "));
        }
    }
    if let Some(ref notes) = task.notes {
        println!("{}: {}", "Notes".dimmed(), notes);
    }
    if let Some(ref url) = task.external_url {
        println!("{}: {}", "URL".dimmed(), url);
    }
    if let Some(ref cf) = task.custom_fields {
        if !cf.is_empty() {
            println!("{}:", "Custom Fields".dimmed());
            for (k, v) in cf {
                println!("  {} = {}", k, v);
            }
        }
    }
    if let Some(ref desc) = task.description {
        println!("{}: {}", "Description".dimmed(), desc);
    }
    println!("{}: {}", "Created".dimmed(), task.created_at);
}

pub fn print_task_table(tasks: &[Task]) {
    if tasks.is_empty() {
        println!("No tasks found.");
        return;
    }

    let mut table = Table::new();
    table.set_header(vec!["ID", "Title", "Due", "Priority", "Status", "Group"]);

    for task in tasks {
        let id_short = if task.id.len() > 6 {
            &task.id[..6]
        } else {
            &task.id
        };

        let status_display = if task.is_overdue {
            format!("{} [OVERDUE]", task.status)
        } else {
            task.status.clone()
        };

        let due_display = task.due_at.as_deref().unwrap_or("—").to_string();
        let group_name = task
            .group
            .as_ref()
            .map(|g| g.name.clone())
            .unwrap_or_default();

        let priority_color = match task.priority.as_str() {
            "urgent" | "high" => Color::Red,
            "medium" => Color::Yellow,
            "low" => Color::Blue,
            _ => Color::White,
        };

        let status_color = if task.is_overdue {
            Color::Red
        } else {
            Color::White
        };

        table.add_row(vec![
            Cell::new(id_short),
            Cell::new(&task.title),
            Cell::new(&due_display),
            Cell::new(&task.priority).fg(priority_color),
            Cell::new(&status_display).fg(status_color),
            Cell::new(&group_name),
        ]);
    }

    println!("{table}");
}

pub fn print_task_tree(tree: &TaskTree, depth: usize) {
    let indent = "  ".repeat(depth);
    let prefix = if depth > 0 { "└─ " } else { "" };
    let id_short = if tree.task.id.len() > 6 {
        &tree.task.id[..6]
    } else {
        &tree.task.id
    };

    let status_display = if tree.task.is_overdue {
        format!("{} [OVERDUE]", tree.task.status)
    } else {
        tree.task.status.clone()
    };

    let due = tree
        .task
        .due_at
        .as_deref()
        .unwrap_or("—");

    println!(
        "{indent}{prefix}[{id}] {title}  ({status}, due: {due})",
        indent = indent,
        prefix = prefix,
        id = id_short,
        title = tree.task.title,
        status = status_display,
        due = due,
    );

    for child in &tree.children {
        print_task_tree(child, depth + 1);
    }
}

pub fn print_group_table(groups: &[TaskGroup]) {
    if groups.is_empty() {
        println!("No groups found.");
        return;
    }

    let mut table = Table::new();
    table.set_header(vec!["ID", "Name", "Color"]);

    for group in groups {
        let id_short = if group.id.len() > 6 {
            &group.id[..6]
        } else {
            &group.id
        };
        table.add_row(vec![
            Cell::new(id_short),
            Cell::new(&group.name),
            Cell::new(&group.color),
        ]);
    }

    println!("{table}");
}

pub fn print_undo_result(result: &UndoResult) {
    println!(
        "Undone: {} → task '{}' is now '{}'",
        result.action, result.task.title, result.task.status
    );
}

pub fn print_history_table(entries: &[TaskHistoryEntry]) {
    if entries.is_empty() {
        println!("No history entries found.");
        return;
    }

    let mut table = Table::new();
    table.set_header(vec!["Time", "Action", "Details"]);

    for entry in entries {
        let details_display = entry
            .details
            .as_ref()
            .map(|d| d.to_string())
            .unwrap_or_else(|| "—".into());

        let action_color = match entry.action.as_str() {
            "completed" => Color::Green,
            "skipped" => Color::Yellow,
            "cancelled" => Color::Red,
            "postponed" => Color::Cyan,
            _ => Color::White,
        };

        table.add_row(vec![
            Cell::new(&entry.created_at),
            Cell::new(&entry.action).fg(action_color),
            Cell::new(&details_display),
        ]);
    }

    println!("{table}");
}
