use rusqlite::Connection;

use crate::error::Result;

struct Migration {
    name: &'static str,
    sql: &'static str,
}

const MIGRATIONS: &[Migration] = &[
    Migration {
        name: "001_initial_schema",
        sql: include_str!("../../../migrations/001_initial_schema.sql"),
    },
    Migration {
        name: "002_add_history_and_postpone",
        sql: include_str!("../../../migrations/002_add_history_and_postpone.sql"),
    },
    Migration {
        name: "003_add_recurrence_rules",
        sql: include_str!("../../../migrations/003_add_recurrence_rules.sql"),
    },
    Migration {
        name: "004_add_templates",
        sql: include_str!("../../../migrations/004_add_templates.sql"),
    },
];

pub fn run_pending(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS _migrations (
            name TEXT PRIMARY KEY,
            applied_at TEXT NOT NULL
        );",
    )?;

    for migration in MIGRATIONS {
        let already_applied: bool = conn.query_row(
            "SELECT COUNT(*) > 0 FROM _migrations WHERE name = ?1",
            [migration.name],
            |row| row.get(0),
        )?;

        if !already_applied {
            conn.execute_batch(migration.sql)?;
            conn.execute(
                "INSERT OR IGNORE INTO _migrations (name, applied_at) VALUES (?1, datetime('now'))",
                [migration.name],
            )?;
        }
    }

    Ok(())
}
