use clap::Args;
use ultra_todo_core::models::HistoryFilter;
use ultra_todo_core::App;

use crate::output;

#[derive(Args)]
pub struct HistoryArgs {
    /// Filter by task ID (or prefix)
    #[arg(long)]
    pub task: Option<String>,

    /// Filter by group name
    #[arg(long)]
    pub group: Option<String>,

    /// Filter by action (created, completed, skipped, cancelled, postponed)
    #[arg(long)]
    pub action: Option<String>,

    /// Filter from date (inclusive)
    #[arg(long)]
    pub from: Option<String>,

    /// Filter to date (inclusive)
    #[arg(long)]
    pub to: Option<String>,
}

pub fn cmd_history(
    app: &App,
    args: HistoryArgs,
    json: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let task_id = args
        .task
        .map(|t| app.resolve_task_id(&t))
        .transpose()?;

    let from_norm = args.from.as_deref().map(normalize_filter_date);
    let to_norm = args.to.as_deref().map(normalize_filter_date_end);

    let filter = HistoryFilter {
        task_id,
        group: args.group,
        action: args.action,
        from: from_norm,
        to: to_norm,
    };

    let entries = app.list_history(filter)?;

    if json {
        output::print_json(&entries)?;
    } else {
        output::print_history_table(&entries);
    }
    Ok(())
}

fn normalize_filter_date(s: &str) -> String {
    if s.contains('T') {
        s.to_string()
    } else {
        format!("{s}T00:00:00Z")
    }
}

fn normalize_filter_date_end(s: &str) -> String {
    if s.contains('T') {
        s.to_string()
    } else {
        format!("{s}T23:59:59Z")
    }
}
