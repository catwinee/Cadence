use clap::{Args, Subcommand};
use ultra_todo_core::models::{CreateGroupInput, UpdateGroupInput};
use ultra_todo_core::App;

use crate::output;

#[derive(Subcommand)]
pub enum GroupCommand {
    /// Create a new group
    Add(GroupAddArgs),
    /// List all groups
    List,
    /// Edit a group
    Edit(GroupEditArgs),
    /// Delete a group (tasks move to Ungrouped)
    Delete(GroupDeleteArgs),
}

#[derive(Args)]
pub struct GroupAddArgs {
    /// Group name
    pub name: String,

    /// Color hex code (e.g. #4A90D9)
    #[arg(long)]
    pub color: String,

    /// Optional icon
    #[arg(long)]
    pub icon: Option<String>,
}

#[derive(Args)]
pub struct GroupEditArgs {
    /// Group ID
    pub id: String,

    /// New name
    #[arg(long)]
    pub name: Option<String>,

    /// New color
    #[arg(long)]
    pub color: Option<String>,

    /// New icon
    #[arg(long)]
    pub icon: Option<String>,
}

#[derive(Args)]
pub struct GroupDeleteArgs {
    /// Group ID
    pub id: String,

    /// Skip confirmation
    #[arg(long)]
    pub yes: bool,
}

pub fn cmd_group(
    app: &App,
    command: GroupCommand,
    json: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    match command {
        GroupCommand::Add(args) => {
            let input = CreateGroupInput {
                name: args.name,
                color: args.color,
                icon: args.icon,
            };
            let group = app.create_group(input)?;
            if json {
                output::print_json(&group)?;
            } else {
                println!("Created group: {} ({})", group.name, group.id);
            }
        }
        GroupCommand::List => {
            let groups = app.list_groups()?;
            if json {
                output::print_json(&groups)?;
            } else {
                output::print_group_table(&groups);
            }
        }
        GroupCommand::Edit(args) => {
            let id = app.resolve_group_id(&args.id)?;
            let input = UpdateGroupInput {
                name: args.name,
                color: args.color,
                icon: args.icon,
            };
            let group = app.update_group(&id, input)?;
            if json {
                output::print_json(&group)?;
            } else {
                println!("Updated group: {} ({})", group.name, group.id);
            }
        }
        GroupCommand::Delete(args) => {
            let id = app.resolve_group_id(&args.id)?;
            if !args.yes {
                return Err(ultra_todo_core::error::AppError::Validation(
                    "This will move tasks to Ungrouped and delete the group. Use --yes to confirm."
                        .into(),
                )
                .into());
            }
            app.delete_group(&id)?;
            if json {
                output::print_json(&serde_json::json!({"deleted": true, "id": id}))?;
            } else {
                println!("Deleted group: {}", id);
            }
        }
    }
    Ok(())
}
