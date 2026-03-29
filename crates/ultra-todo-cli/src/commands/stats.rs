use clap::Args;
use ultra_todo_core::App;

use crate::output;

#[derive(Args)]
pub struct StatsArgs {
    /// Filter by group name
    #[arg(long)]
    pub group: Option<String>,
}

pub fn cmd_stats(
    app: &App,
    args: StatsArgs,
    json: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let stats = app.get_stats(args.group.as_deref())?;

    if json {
        output::print_json(&stats)?;
    } else {
        println!("Statistics:");
        println!("  Completed:  {}", stats.total_completed);
        println!("  Skipped:    {}", stats.total_skipped);
        println!("  Postponed:  {}", stats.total_postponed);
        println!(
            "  Avg postpone duration: {:.0} minutes",
            stats.avg_postpone_duration_minutes
        );
    }
    Ok(())
}
