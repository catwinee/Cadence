use clap::{Args, Subcommand};
use ultra_todo_core::models::{AddTemplateItemInput, CreateTemplateInput};
use ultra_todo_core::App;

use crate::output;

#[derive(Subcommand)]
pub enum TemplateCommand {
    /// Create a new template
    Create(TemplateCreateArgs),
    /// Show template details with items
    Show(TemplateShowArgs),
    /// List all templates
    List,
    /// Delete a template
    Delete(TemplateDeleteArgs),
    /// Add an item to a template
    AddItem(TemplateAddItemArgs),
    /// Activate a template (create tasks from it)
    Activate(TemplateActivateArgs),
}

#[derive(Args)]
pub struct TemplateCreateArgs {
    /// Template name
    pub name: String,

    /// Description
    #[arg(long)]
    pub description: Option<String>,

    /// Default group for activated tasks
    #[arg(long)]
    pub group: Option<String>,
}

#[derive(Args)]
pub struct TemplateShowArgs {
    /// Template ID (or prefix)
    pub id: String,
}

#[derive(Args)]
pub struct TemplateDeleteArgs {
    /// Template ID (or prefix)
    pub id: String,

    /// Skip confirmation
    #[arg(long)]
    pub yes: bool,
}

#[derive(Args)]
pub struct TemplateAddItemArgs {
    /// Template ID (or prefix)
    pub template_id: String,

    /// Item title
    pub title: String,

    /// Parent item ID (for sub-items)
    #[arg(long = "parent-item")]
    pub parent_item: Option<String>,

    /// Due date offset in days from activation date
    #[arg(long)]
    pub offset: Option<i32>,

    /// Priority
    #[arg(long)]
    pub priority: Option<String>,

    /// Notes
    #[arg(long)]
    pub notes: Option<String>,
}

#[derive(Args)]
pub struct TemplateActivateArgs {
    /// Template ID (or prefix)
    pub id: String,

    /// Base date for due date calculation
    #[arg(long)]
    pub date: String,
}

pub fn cmd_template(
    app: &App,
    command: TemplateCommand,
    json: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    match command {
        TemplateCommand::Create(args) => {
            let input = CreateTemplateInput {
                name: args.name,
                description: args.description,
                group_name: args.group,
            };
            let tpl = app.create_template(input)?;
            if json {
                output::print_json(&tpl)?;
            } else {
                println!("Created template: {} ({})", tpl.name, tpl.id);
            }
        }
        TemplateCommand::Show(args) => {
            let id = app.resolve_template_id(&args.id)?;
            let tpl = app.get_template(&id)?;
            if json {
                output::print_json(&tpl)?;
            } else {
                println!("Template: {} ({})", tpl.name, tpl.id);
                if let Some(ref desc) = tpl.description {
                    println!("Description: {desc}");
                }
                if let Some(ref group) = tpl.group {
                    println!("Group: {}", group.name);
                }
                if let Some(ref items) = tpl.items {
                    println!("Items ({}):", items.len());
                    for item in items {
                        let offset = item
                            .relative_due_offset_days
                            .map(|d| format!("+{d}d"))
                            .unwrap_or_else(|| "—".into());
                        println!("  [{}] {} (offset: {}, priority: {})", &item.id[..6.min(item.id.len())], item.title, offset, item.priority);
                    }
                }
            }
        }
        TemplateCommand::List => {
            let templates = app.list_templates()?;
            if json {
                output::print_json(&templates)?;
            } else if templates.is_empty() {
                println!("No templates found.");
            } else {
                for tpl in &templates {
                    println!("{} — {}", &tpl.id[..6.min(tpl.id.len())], tpl.name);
                }
            }
        }
        TemplateCommand::Delete(args) => {
            let id = app.resolve_template_id(&args.id)?;
            if !args.yes {
                return Err(ultra_todo_core::error::AppError::Validation(
                    "This will permanently delete the template. Use --yes to confirm.".into(),
                )
                .into());
            }
            app.delete_template(&id)?;
            if json {
                output::print_json(&serde_json::json!({"deleted": true, "id": id}))?;
            } else {
                println!("Deleted template: {id}");
            }
        }
        TemplateCommand::AddItem(args) => {
            let tpl_id = app.resolve_template_id(&args.template_id)?;
            let input = AddTemplateItemInput {
                template_id: tpl_id,
                parent_item_id: args.parent_item,
                title: args.title,
                description: None,
                relative_due_offset_days: args.offset,
                priority: args.priority,
                tags: None,
                notes: args.notes,
                custom_fields: None,
            };
            let item = app.add_template_item(input)?;
            if json {
                output::print_json(&item)?;
            } else {
                println!("Added item: {} ({})", item.title, item.id);
            }
        }
        TemplateCommand::Activate(args) => {
            let id = app.resolve_template_id(&args.id)?;
            let tasks = app.activate_template(&id, &args.date)?;
            if json {
                output::print_json(&tasks)?;
            } else {
                println!("Activated {} tasks:", tasks.len());
                for task in &tasks {
                    let due = task.due_at.as_deref().unwrap_or("—");
                    println!("  [{}] {} (due: {})", &task.id[..6.min(task.id.len())], task.title, due);
                }
            }
        }
    }
    Ok(())
}
