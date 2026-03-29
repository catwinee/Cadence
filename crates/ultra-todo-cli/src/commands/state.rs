use clap::Args;
use ultra_todo_core::App;

use crate::output;

#[derive(Args)]
pub struct CompleteArgs {
    /// Task ID
    pub id: String,
}

#[derive(Args)]
pub struct SkipArgs {
    /// Task ID
    pub id: String,
}

#[derive(Args)]
pub struct CancelArgs {
    /// Task ID
    pub id: String,
}

#[derive(Args)]
pub struct PostponeArgs {
    /// Task ID
    pub id: String,

    /// New due date (YYYY-MM-DD or ISO 8601)
    #[arg(long = "to")]
    pub new_due: String,

    /// Reason for postponing
    #[arg(long)]
    pub reason: Option<String>,
}

pub fn cmd_complete(
    app: &App,
    args: CompleteArgs,
    json: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let id = app.resolve_task_id(&args.id)?;
    let task = app.complete_task(&id)?;
    if json {
        output::print_json(&task)?;
    } else {
        println!("Completed task: {} ({})", task.title, task.id);
    }
    Ok(())
}

pub fn cmd_skip(
    app: &App,
    args: SkipArgs,
    json: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let id = app.resolve_task_id(&args.id)?;
    let task = app.skip_task(&id)?;
    if json {
        output::print_json(&task)?;
    } else {
        println!("Skipped task: {} ({})", task.title, task.id);
    }
    Ok(())
}

pub fn cmd_cancel(
    app: &App,
    args: CancelArgs,
    json: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let id = app.resolve_task_id(&args.id)?;
    let task = app.cancel_task(&id)?;
    if json {
        output::print_json(&task)?;
    } else {
        println!("Cancelled task: {} ({})", task.title, task.id);
    }
    Ok(())
}

pub fn cmd_postpone(
    app: &App,
    args: PostponeArgs,
    json: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let id = app.resolve_task_id(&args.id)?;
    let task = app.postpone_task(&id, &args.new_due, args.reason.as_deref())?;
    if json {
        output::print_json(&task)?;
    } else {
        println!(
            "Postponed task: {} → due {}",
            task.title,
            task.due_at.as_deref().unwrap_or("(none)")
        );
    }
    Ok(())
}

pub fn cmd_undo(app: &App, json: bool) -> Result<(), Box<dyn std::error::Error>> {
    let result = app.undo()?;
    if json {
        output::print_json(&result)?;
    } else {
        output::print_undo_result(&result);
    }
    Ok(())
}
