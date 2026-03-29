use clap::Args;
use ultra_todo_core::App;

use crate::output;

#[derive(Args)]
pub struct HistoryArgs {
    /// Filter by task ID
    #[arg(long)]
    pub task: Option<String>,
}

pub fn cmd_history(
    app: &App,
    args: HistoryArgs,
    json: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let raw_id = args.task.ok_or_else(|| {
        ultra_todo_core::error::AppError::Validation(
            "The --task <id> flag is required for history queries".into(),
        )
    })?;

    let task_id = app.resolve_task_id(&raw_id)?;
    let entries = app.get_task_history(&task_id)?;

    if json {
        output::print_json(&entries)?;
    } else {
        output::print_history_table(&entries);
    }
    Ok(())
}
