use clap::Args;
use ultra_todo_core::App;

use crate::output;

#[derive(Args)]
pub struct UpcomingArgs {
    /// Start date (YYYY-MM-DD or ISO 8601)
    #[arg(long)]
    pub from: String,

    /// End date (YYYY-MM-DD or ISO 8601)
    #[arg(long)]
    pub to: String,
}

pub fn cmd_upcoming(
    app: &App,
    args: UpcomingArgs,
    json: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let projections = app.project_recurrences(&args.from, &args.to)?;
    if json {
        let json_val: Vec<serde_json::Value> = projections
            .iter()
            .map(|p| {
                serde_json::json!({
                    "title": p.title,
                    "due_at": p.due_at,
                    "recurrence_rule_id": p.recurrence_rule_id,
                    "virtual": p.virtual_instance,
                })
            })
            .collect();
        output::print_json(&json_val)?;
    } else {
        if projections.is_empty() {
            println!("No upcoming recurring tasks in the given range.");
        } else {
            for p in &projections {
                let marker = if p.virtual_instance { " [virtual]" } else { "" };
                println!("  {} — {}{}", p.due_at, p.title, marker);
            }
        }
    }
    Ok(())
}
