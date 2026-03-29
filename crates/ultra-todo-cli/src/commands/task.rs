use std::collections::HashMap;

use clap::Args;
use ultra_todo_core::models::{CreateTaskInput, UpdateTaskInput};
use ultra_todo_core::App;

use crate::output;

#[derive(Args)]
pub struct AddArgs {
    /// Task title
    pub title: String,

    /// Due date (YYYY-MM-DD or ISO 8601)
    #[arg(long)]
    pub due: Option<String>,

    /// Priority: none, low, medium, high, urgent
    #[arg(long)]
    pub priority: Option<String>,

    /// Group name
    #[arg(long)]
    pub group: Option<String>,

    /// Comma-separated tags
    #[arg(long)]
    pub tags: Option<String>,

    /// Freeform notes
    #[arg(long)]
    pub notes: Option<String>,

    /// External URL reference
    #[arg(long)]
    pub url: Option<String>,

    /// Custom field as key=value (repeatable)
    #[arg(long = "custom-field")]
    pub custom_fields: Vec<String>,

    /// Parent task ID (create as subtask)
    #[arg(long)]
    pub parent: Option<String>,

    /// Recurrence pattern (e.g. "2 weeks", "1 year")
    #[arg(long)]
    pub recur: Option<String>,

    /// Anchor mode for recurrence: fixed or floating
    #[arg(long)]
    pub anchor: Option<String>,

    /// Lunar date refers to a leap month (for yearly lunar recurrence)
    #[arg(long)]
    pub lunar_leap: bool,
}

#[derive(Args)]
pub struct ShowArgs {
    /// Task ID
    pub id: String,
}

#[derive(Args)]
pub struct EditArgs {
    /// Task ID
    pub id: String,

    /// New title
    #[arg(long)]
    pub title: Option<String>,

    /// New due date
    #[arg(long)]
    pub due: Option<String>,

    /// New priority
    #[arg(long)]
    pub priority: Option<String>,

    /// New group name
    #[arg(long)]
    pub group: Option<String>,

    /// New comma-separated tags
    #[arg(long)]
    pub tags: Option<String>,

    /// New notes
    #[arg(long)]
    pub notes: Option<String>,

    /// New external URL
    #[arg(long)]
    pub url: Option<String>,

    /// Custom field as key=value (repeatable, merged with existing)
    #[arg(long = "custom-field")]
    pub custom_fields: Vec<String>,
}

#[derive(Args)]
pub struct TreeArgs {
    /// Task ID (or prefix)
    pub id: String,
}

#[derive(Args)]
pub struct DeleteArgs {
    /// Task ID
    pub id: String,

    /// Skip confirmation
    #[arg(long)]
    pub yes: bool,
}

fn parse_custom_fields(raw: &[String]) -> Option<HashMap<String, String>> {
    if raw.is_empty() {
        return None;
    }
    let mut map = HashMap::new();
    for entry in raw {
        if let Some((k, v)) = entry.split_once('=') {
            map.insert(k.to_string(), v.to_string());
        }
    }
    Some(map)
}

fn parse_tags(raw: &Option<String>) -> Option<Vec<String>> {
    raw.as_ref().map(|t| {
        t.split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    })
}

pub fn cmd_add(
    app: &App,
    args: AddArgs,
    json: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let parent_id = args
        .parent
        .map(|p| app.resolve_task_id(&p))
        .transpose()?;
    let input = CreateTaskInput {
        title: args.title,
        due_at: args.due,
        priority: args.priority,
        group_name: args.group,
        tags: parse_tags(&args.tags),
        notes: args.notes,
        external_url: args.url,
        custom_fields: parse_custom_fields(&args.custom_fields),
        parent_id,
        recurrence_pattern: args.recur,
        anchor_mode: args.anchor,
        lunar_leap: args.lunar_leap,
        ..Default::default()
    };
    let task = app.create_task(input)?;
    if json {
        output::print_json(&task)?;
    } else {
        output::print_task_detail(&task);
    }
    Ok(())
}

pub fn cmd_show(
    app: &App,
    args: ShowArgs,
    json: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let id = app.resolve_task_id(&args.id)?;
    let task = app.get_task_with_history(&id)?;
    if json {
        output::print_json(&task)?;
    } else {
        output::print_task_detail(&task);
    }
    Ok(())
}

pub fn cmd_edit(
    app: &App,
    args: EditArgs,
    json: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let id = app.resolve_task_id(&args.id)?;
    let input = UpdateTaskInput {
        title: args.title,
        due_at: args.due,
        priority: args.priority,
        group_name: args.group,
        tags: parse_tags(&args.tags),
        notes: args.notes,
        external_url: args.url,
        custom_fields: parse_custom_fields(&args.custom_fields),
        ..Default::default()
    };
    let task = app.update_task(&id, input)?;
    if json {
        output::print_json(&task)?;
    } else {
        output::print_task_detail(&task);
    }
    Ok(())
}

pub fn cmd_delete(
    app: &App,
    args: DeleteArgs,
    json: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let id = app.resolve_task_id(&args.id)?;
    let result = app.delete_task(&id, args.yes)?;
    if json {
        output::print_json(&result)?;
    } else {
        println!("Deleted task: {} ({})", result.title, result.id);
    }
    Ok(())
}

pub fn cmd_tree(
    app: &App,
    args: TreeArgs,
    json: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let id = app.resolve_task_id(&args.id)?;
    let tree = app.get_task_tree(&id)?;
    if json {
        output::print_json(&tree)?;
    } else {
        output::print_task_tree(&tree, 0);
    }
    Ok(())
}
