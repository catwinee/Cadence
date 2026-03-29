use clap::{Args, Subcommand};
use ultra_todo_core::App;

#[derive(Subcommand)]
pub enum ExportCommand {
    /// Export all data as JSON
    Json(ExportOutputArgs),
    /// Export tasks as iCal (.ics)
    Ical(ExportOutputArgs),
}

#[derive(Args)]
pub struct ExportOutputArgs {
    /// Output file path (prints to stdout if omitted)
    #[arg(long)]
    pub output: Option<String>,
}

pub fn cmd_export(
    app: &App,
    command: ExportCommand,
    _json: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    match command {
        ExportCommand::Json(args) => {
            let data = app.export_json()?;
            let content = serde_json::to_string_pretty(&data)?;
            write_output(&content, args.output.as_deref())?;
        }
        ExportCommand::Ical(args) => {
            let content = app.export_ical()?;
            write_output(&content, args.output.as_deref())?;
        }
    }
    Ok(())
}

fn write_output(content: &str, path: Option<&str>) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(path) = path {
        std::fs::write(path, content)?;
    } else {
        println!("{content}");
    }
    Ok(())
}
