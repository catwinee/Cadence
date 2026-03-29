use clap::Args;
use ultra_todo_core::models::TaskFilter;
use ultra_todo_core::App;

use crate::output;

#[derive(Args)]
pub struct ListArgs {
    /// Filter by status
    #[arg(long)]
    pub status: Option<String>,

    /// Filter by group name
    #[arg(long)]
    pub group: Option<String>,

    /// Filter by tag
    #[arg(long)]
    pub tag: Option<String>,

    /// Filter by priority
    #[arg(long)]
    pub priority: Option<String>,

    /// Filter: due before date
    #[arg(long)]
    pub due_before: Option<String>,

    /// Filter: due after date
    #[arg(long)]
    pub due_after: Option<String>,

    /// Show only overdue tasks
    #[arg(long)]
    pub overdue: bool,

    /// Include completed/skipped/cancelled tasks
    #[arg(long)]
    pub all: bool,

    /// Sort by: due, priority, created, group
    #[arg(long)]
    pub sort: Option<String>,

    /// Show tasks as a tree
    #[arg(long)]
    pub tree: bool,
}

pub fn cmd_list(
    app: &App,
    args: ListArgs,
    json: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let is_tree = args.tree;
    let filter = TaskFilter {
        status: args.status,
        group: args.group,
        tag: args.tag,
        priority: args.priority,
        due_before: args.due_before,
        due_after: args.due_after,
        overdue_only: args.overdue,
        include_all: args.all,
        sort_by: args.sort,
        tree: is_tree,
    };
    if is_tree {
        let trees = app.list_tasks_tree(filter)?;
        if json {
            output::print_json(&trees)?;
        } else {
            for tree in &trees {
                output::print_task_tree(tree, 0);
            }
        }
    } else {
        let tasks = app.list_tasks(filter)?;
        if json {
            output::print_json(&tasks)?;
        } else {
            output::print_task_table(&tasks);
        }
    }
    Ok(())
}
