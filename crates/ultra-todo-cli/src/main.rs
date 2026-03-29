mod commands;
mod output;

use std::path::PathBuf;
use std::process;

use clap::{Parser, Subcommand};

use commands::{config, export, group, history, list, recurrence, state, stats, task, template};

#[derive(Parser)]
#[command(name = "utd", about = "Ultra Todo — Personal Life Tracker")]
struct Cli {
    /// Path to the database file
    #[arg(long = "db", global = true, env = "ULTRA_TODO_DB")]
    db_path: Option<PathBuf>,

    /// Output in JSON format
    #[arg(long, global = true)]
    json: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a new task
    Add(task::AddArgs),
    /// Show task details
    Show(task::ShowArgs),
    /// Edit a task
    Edit(task::EditArgs),
    /// Permanently delete a task (not undoable)
    Delete(task::DeleteArgs),
    /// List tasks
    List(list::ListArgs),
    /// Show subtask tree for a task
    Tree(task::TreeArgs),
    /// Mark a task as completed
    Complete(state::CompleteArgs),
    /// Skip a task (recurring tasks)
    Skip(state::SkipArgs),
    /// Cancel a task (soft-delete, preserves history)
    Cancel(state::CancelArgs),
    /// Postpone a task to a new due date
    Postpone(state::PostponeArgs),
    /// Undo the last operation
    Undo,
    /// Show upcoming recurring task projections
    Upcoming(recurrence::UpcomingArgs),
    /// Show task history
    History(history::HistoryArgs),
    /// Show aggregate statistics
    Stats(stats::StatsArgs),
    /// Manage task groups
    Group {
        #[command(subcommand)]
        command: group::GroupCommand,
    },
    /// Export data (json or ical)
    Export {
        #[command(subcommand)]
        command: export::ExportCommand,
    },
    /// Manage task templates
    Template {
        #[command(subcommand)]
        command: template::TemplateCommand,
    },
    /// Manage settings
    Config {
        #[command(subcommand)]
        command: config::ConfigCommand,
    },
}

fn default_db_path() -> PathBuf {
    let data_dir = dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("ultra-todo");
    data_dir.join("ultra-todo.db")
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let db_path = cli.db_path.unwrap_or_else(default_db_path);
    let app = ultra_todo_core::App::new(&db_path)?;
    let json = cli.json;

    match cli.command {
        Commands::Add(args) => task::cmd_add(&app, args, json)?,
        Commands::Show(args) => task::cmd_show(&app, args, json)?,
        Commands::Edit(args) => task::cmd_edit(&app, args, json)?,
        Commands::Delete(args) => task::cmd_delete(&app, args, json)?,
        Commands::List(args) => list::cmd_list(&app, args, json)?,
        Commands::Tree(args) => task::cmd_tree(&app, args, json)?,
        Commands::Complete(args) => state::cmd_complete(&app, args, json)?,
        Commands::Skip(args) => state::cmd_skip(&app, args, json)?,
        Commands::Cancel(args) => state::cmd_cancel(&app, args, json)?,
        Commands::Postpone(args) => state::cmd_postpone(&app, args, json)?,
        Commands::Undo => state::cmd_undo(&app, json)?,
        Commands::Upcoming(args) => recurrence::cmd_upcoming(&app, args, json)?,
        Commands::History(args) => history::cmd_history(&app, args, json)?,
        Commands::Stats(args) => stats::cmd_stats(&app, args, json)?,
        Commands::Export { command } => export::cmd_export(&app, command, json)?,
        Commands::Group { command } => group::cmd_group(&app, command, json)?,
        Commands::Template { command } => template::cmd_template(&app, command, json)?,
        Commands::Config { command } => config::cmd_config(&app, command, json)?,
    }

    Ok(())
}

fn main() {
    let is_json = std::env::args().any(|a| a == "--json");

    if let Err(e) = run() {
        if is_json {
            let (message, code) =
                if let Some(app_err) = e.downcast_ref::<ultra_todo_core::error::AppError>() {
                    (app_err.to_string(), app_err.error_code())
                } else {
                    (e.to_string(), "INTERNAL")
                };
            output::print_json_error(&message, code);
        } else {
            eprintln!("Error: {e}");
        }
        process::exit(1);
    }
}
