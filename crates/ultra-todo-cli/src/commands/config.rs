use clap::{Args, Subcommand};
use ultra_todo_core::App;

use crate::output;

#[derive(Subcommand)]
pub enum ConfigCommand {
    /// Get a setting value
    Get(ConfigGetArgs),
    /// Set a setting value
    Set(ConfigSetArgs),
    /// List all settings
    List,
}

#[derive(Args)]
pub struct ConfigGetArgs {
    /// Setting key
    pub key: String,
}

#[derive(Args)]
pub struct ConfigSetArgs {
    /// Setting key
    pub key: String,
    /// Setting value
    pub value: String,
}

pub fn cmd_config(
    app: &App,
    command: ConfigCommand,
    json: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    match command {
        ConfigCommand::Get(args) => {
            let value = app.get_setting(&args.key)?;
            if json {
                output::print_json(&serde_json::json!({
                    "key": args.key,
                    "value": value,
                }))?;
            } else {
                match value {
                    Some(v) => println!("{} = {}", args.key, v),
                    None => println!("{}: (not set)", args.key),
                }
            }
        }
        ConfigCommand::Set(args) => {
            app.set_setting(&args.key, &args.value)?;
            if json {
                output::print_json(&serde_json::json!({
                    "key": args.key,
                    "value": args.value,
                }))?;
            } else {
                println!("Set {} = {}", args.key, args.value);
            }
        }
        ConfigCommand::List => {
            let settings = app.list_settings()?;
            if json {
                output::print_json(&settings)?;
            } else {
                if settings.is_empty() {
                    println!("No settings configured.");
                } else {
                    for (key, value) in &settings {
                        println!("{key} = {value}");
                    }
                }
            }
        }
    }
    Ok(())
}
