use assert_cmd::Command;
use serde_json::Value;
use tempfile::NamedTempFile;

fn utd(db: &str) -> Command {
    let mut cmd = Command::cargo_bin("utd").unwrap();
    cmd.arg("--db").arg(db).arg("--json");
    cmd
}

fn run_ok(db: &str, args: &[&str]) -> Value {
    let output = utd(db)
        .args(args)
        .output()
        .expect("failed to run utd");
    assert!(output.status.success(), "utd {args:?} failed: {}", String::from_utf8_lossy(&output.stdout));
    serde_json::from_slice(&output.stdout).expect("invalid JSON output")
}

fn run_err(db: &str, args: &[&str]) -> Value {
    let output = utd(db)
        .args(args)
        .output()
        .expect("failed to run utd");
    assert!(!output.status.success(), "expected failure for utd {args:?}");
    serde_json::from_slice(&output.stdout).expect("invalid JSON error output")
}

fn fresh_db() -> (NamedTempFile, String) {
    let f = NamedTempFile::new().unwrap();
    let path = f.path().to_str().unwrap().to_string();
    (f, path)
}

// ── Subtasks ─────────────────────────────────────────────────────────

#[test]
fn subtask_create_and_group_inheritance() {
    let (_f, db) = fresh_db();
    run_ok(&db, &["group", "add", "Health", "--color", "#00FF00"]);

    let parent = run_ok(&db, &["add", "Annual Checkup", "--group", "Health", "--due", "2026-05-01"]);
    let parent_id = parent["id"].as_str().unwrap();

    let c1 = run_ok(&db, &["add", "Eye Exam", "--parent", parent_id, "--due", "2026-05-01"]);
    assert_eq!(c1["group"]["name"].as_str().unwrap(), "Health");
    assert_eq!(c1["parent_id"].as_str().unwrap(), parent_id);
}

#[test]
fn subtask_group_override() {
    let (_f, db) = fresh_db();
    run_ok(&db, &["group", "add", "Health", "--color", "#00FF00"]);
    run_ok(&db, &["group", "add", "Work", "--color", "#0000FF"]);

    let parent = run_ok(&db, &["add", "Parent", "--group", "Health"]);
    let pid = parent["id"].as_str().unwrap();

    let child = run_ok(&db, &["add", "Child", "--parent", pid, "--group", "Work"]);
    assert_eq!(child["group"]["name"].as_str().unwrap(), "Work");
}

#[test]
fn tree_command_shows_children() {
    let (_f, db) = fresh_db();
    let parent = run_ok(&db, &["add", "Parent"]);
    let pid = parent["id"].as_str().unwrap();
    run_ok(&db, &["add", "C1", "--parent", pid]);
    run_ok(&db, &["add", "C2", "--parent", pid]);
    run_ok(&db, &["add", "C3", "--parent", pid]);

    let tree = run_ok(&db, &["tree", pid]);
    assert_eq!(tree["children"].as_array().unwrap().len(), 3);
}

#[test]
fn nested_tree_structure() {
    let (_f, db) = fresh_db();
    let parent = run_ok(&db, &["add", "Parent"]);
    let pid = parent["id"].as_str().unwrap();

    let c1 = run_ok(&db, &["add", "Eye Exam", "--parent", pid]);
    let c1_id = c1["id"].as_str().unwrap();

    run_ok(&db, &["add", "Retinal Scan", "--parent", c1_id]);

    let tree = run_ok(&db, &["tree", pid]);
    let children = tree["children"].as_array().unwrap();
    assert_eq!(children.len(), 1);
    assert_eq!(children[0]["children"].as_array().unwrap().len(), 1);
    assert_eq!(children[0]["children"][0]["title"].as_str().unwrap(), "Retinal Scan");
}

#[test]
fn list_tree_flag() {
    let (_f, db) = fresh_db();
    let parent = run_ok(&db, &["add", "Parent"]);
    let pid = parent["id"].as_str().unwrap();
    run_ok(&db, &["add", "C1", "--parent", pid]);
    run_ok(&db, &["add", "C2", "--parent", pid]);
    run_ok(&db, &["add", "Standalone"]);

    let trees: Vec<Value> = serde_json::from_value(run_ok(&db, &["list", "--tree"])).unwrap();

    let parent_tree = trees.iter().find(|t| t["id"].as_str().unwrap() == pid).unwrap();
    assert_eq!(parent_tree["children"].as_array().unwrap().len(), 2);

    assert!(!trees.iter().any(|t| t["title"].as_str().map_or(false, |s| s == "C1")));
}

#[test]
fn cascading_delete() {
    let (_f, db) = fresh_db();
    let parent = run_ok(&db, &["add", "Parent"]);
    let pid = parent["id"].as_str().unwrap();
    let c1 = run_ok(&db, &["add", "C1", "--parent", pid]);
    let c1_id = c1["id"].as_str().unwrap();
    let gc = run_ok(&db, &["add", "GC", "--parent", c1_id]);
    let gc_id = gc["id"].as_str().unwrap();

    let result = run_ok(&db, &["delete", pid, "--yes"]);
    assert_eq!(result["deleted"].as_bool().unwrap(), true);

    let err1 = run_err(&db, &["show", c1_id]);
    assert_eq!(err1["code"].as_str().unwrap(), "NOT_FOUND");

    let err2 = run_err(&db, &["show", gc_id]);
    assert_eq!(err2["code"].as_str().unwrap(), "NOT_FOUND");
}

#[test]
fn delete_parent_without_yes_requires_confirm() {
    let (_f, db) = fresh_db();
    let parent = run_ok(&db, &["add", "Parent"]);
    let pid = parent["id"].as_str().unwrap();
    run_ok(&db, &["add", "Child", "--parent", pid]);

    let err = run_err(&db, &["delete", pid]);
    assert_eq!(err["code"].as_str().unwrap(), "DELETE_REQUIRES_CONFIRM");
}

#[test]
fn delete_leaf_without_yes_succeeds() {
    let (_f, db) = fresh_db();
    let leaf = run_ok(&db, &["add", "Leaf"]);
    let lid = leaf["id"].as_str().unwrap();

    let result = run_ok(&db, &["delete", lid]);
    assert_eq!(result["deleted"].as_bool().unwrap(), true);
}

// ── ID Prefix Matching ──────────────────────────────────────────────

#[test]
fn prefix_resolves_to_full_id() {
    let (_f, db) = fresh_db();
    let task = run_ok(&db, &["add", "Prefix test"]);
    let full_id = task["id"].as_str().unwrap();
    let prefix = &full_id[..8];

    let shown = run_ok(&db, &["show", prefix]);
    assert_eq!(shown["id"].as_str().unwrap(), full_id);
}

#[test]
fn full_id_still_works() {
    let (_f, db) = fresh_db();
    let task = run_ok(&db, &["add", "Full ID test"]);
    let full_id = task["id"].as_str().unwrap();

    let shown = run_ok(&db, &["show", full_id]);
    assert_eq!(shown["id"].as_str().unwrap(), full_id);
}

#[test]
fn nonexistent_prefix_returns_not_found() {
    let (_f, db) = fresh_db();
    let err = run_err(&db, &["show", "zzzzz"]);
    assert_eq!(err["code"].as_str().unwrap(), "NOT_FOUND");
}

#[test]
fn prefix_works_with_edit() {
    let (_f, db) = fresh_db();
    let task = run_ok(&db, &["add", "Edit me"]);
    let full_id = task["id"].as_str().unwrap();
    let prefix = &full_id[..8];

    let edited = run_ok(&db, &["edit", prefix, "--title", "Edited"]);
    assert_eq!(edited["title"].as_str().unwrap(), "Edited");
    assert_eq!(edited["id"].as_str().unwrap(), full_id);
}

#[test]
fn prefix_works_with_complete() {
    let (_f, db) = fresh_db();
    let task = run_ok(&db, &["add", "Complete me"]);
    let full_id = task["id"].as_str().unwrap();
    let prefix = &full_id[..8];

    let completed = run_ok(&db, &["complete", prefix]);
    assert_eq!(completed["status"].as_str().unwrap(), "completed");
    assert_eq!(completed["id"].as_str().unwrap(), full_id);
}

#[test]
fn prefix_works_with_delete() {
    let (_f, db) = fresh_db();
    let task = run_ok(&db, &["add", "Delete me"]);
    let full_id = task["id"].as_str().unwrap();
    let prefix = &full_id[..8];

    let result = run_ok(&db, &["delete", prefix]);
    assert_eq!(result["deleted"].as_bool().unwrap(), true);
    assert_eq!(result["id"].as_str().unwrap(), full_id);
}

#[test]
fn prefix_works_with_tree() {
    let (_f, db) = fresh_db();
    let parent = run_ok(&db, &["add", "Tree parent"]);
    let pid = parent["id"].as_str().unwrap();
    let prefix = &pid[..8];
    run_ok(&db, &["add", "Child", "--parent", pid]);

    let tree = run_ok(&db, &["tree", prefix]);
    assert_eq!(tree["id"].as_str().unwrap(), pid);
    assert_eq!(tree["children"].as_array().unwrap().len(), 1);
}

#[test]
fn prefix_works_with_history() {
    let (_f, db) = fresh_db();
    let task = run_ok(&db, &["add", "History test"]);
    let full_id = task["id"].as_str().unwrap();
    let prefix = &full_id[..8];

    run_ok(&db, &["complete", full_id]);
    let history: Vec<Value> =
        serde_json::from_value(run_ok(&db, &["history", "--task", prefix])).unwrap();
    assert!(!history.is_empty());
    assert_eq!(history.last().unwrap()["action"].as_str().unwrap(), "completed");
}

#[test]
fn prefix_works_with_group_edit() {
    let (_f, db) = fresh_db();
    let group = run_ok(&db, &["group", "add", "TestGroup", "--color", "#FF0000"]);
    let gid = group["id"].as_str().unwrap();
    let prefix = &gid[..8];

    let edited = run_ok(&db, &["group", "edit", prefix, "--name", "Renamed"]);
    assert_eq!(edited["name"].as_str().unwrap(), "Renamed");
    assert_eq!(edited["id"].as_str().unwrap(), gid);
}

// ── Combined: prefix + subtask ──────────────────────────────────────

#[test]
fn prefix_works_with_parent_flag() {
    let (_f, db) = fresh_db();
    let parent = run_ok(&db, &["add", "Parent"]);
    let pid = parent["id"].as_str().unwrap();
    let prefix = &pid[..8];

    let child = run_ok(&db, &["add", "Child via prefix", "--parent", prefix]);
    assert_eq!(child["parent_id"].as_str().unwrap(), pid);
}

// ── Recurrence ──────────────────────────────────────────────────────

#[test]
fn create_floating_recurring_task() {
    let (_f, db) = fresh_db();
    let task = run_ok(&db, &[
        "add", "Change sheets", "--due", "2026-04-01",
        "--recur", "2 weeks", "--anchor", "floating",
    ]);
    assert!(task["recurrence"].is_object());
    assert_eq!(task["recurrence"]["anchor_mode"].as_str().unwrap(), "floating");
    assert_eq!(task["recurrence"]["pattern"]["type"].as_str().unwrap(), "simple");
    assert_eq!(task["recurrence"]["pattern"]["value"].as_u64().unwrap(), 2);
    assert_eq!(task["recurrence"]["pattern"]["unit"].as_str().unwrap(), "week");
}

#[test]
fn create_fixed_recurring_task() {
    let (_f, db) = fresh_db();
    let task = run_ok(&db, &[
        "add", "Eye exam", "--due", "2026-03-01",
        "--recur", "1 year", "--anchor", "fixed",
    ]);
    assert_eq!(task["recurrence"]["anchor_mode"].as_str().unwrap(), "fixed");
    assert_eq!(task["recurrence"]["pattern"]["type"].as_str().unwrap(), "simple");
    assert_eq!(task["recurrence"]["pattern"]["value"].as_u64().unwrap(), 1);
    assert_eq!(task["recurrence"]["pattern"]["unit"].as_str().unwrap(), "year");
}

#[test]
fn complete_generates_next_instance() {
    let (_f, db) = fresh_db();
    let task = run_ok(&db, &[
        "add", "Change sheets", "--due", "2026-04-01",
        "--recur", "2 weeks", "--anchor", "fixed",
    ]);
    let tid = task["id"].as_str().unwrap();

    let completed = run_ok(&db, &["complete", tid]);
    assert_eq!(completed["status"].as_str().unwrap(), "completed");

    let list: Vec<Value> = serde_json::from_value(run_ok(&db, &["list"])).unwrap();
    let next = list.iter().find(|t| {
        t["title"].as_str() == Some("Change sheets") && t["status"].as_str() == Some("pending")
    });
    assert!(next.is_some(), "Next instance should exist");
    assert!(next.unwrap()["recurrence"].is_object());
}

#[test]
fn skip_fixed_generates_correct_next_due() {
    let (_f, db) = fresh_db();
    let task = run_ok(&db, &[
        "add", "Eye exam", "--due", "2026-03-01",
        "--recur", "1 year", "--anchor", "fixed",
    ]);
    let tid = task["id"].as_str().unwrap();

    run_ok(&db, &["skip", tid]);

    let list: Vec<Value> = serde_json::from_value(run_ok(&db, &["list"])).unwrap();
    let next = list.iter().find(|t| {
        t["title"].as_str() == Some("Eye exam") && t["status"].as_str() == Some("pending")
    }).unwrap();
    assert_eq!(next["due_at"].as_str().unwrap(), "2027-03-01T00:00:00Z");
}

#[test]
fn postpone_does_not_create_new_instance() {
    let (_f, db) = fresh_db();
    let task = run_ok(&db, &[
        "add", "Quarterly review", "--due", "2026-04-01",
        "--recur", "3 months", "--anchor", "fixed",
    ]);
    let tid = task["id"].as_str().unwrap();

    let all_before: Vec<Value> = serde_json::from_value(
        run_ok(&db, &["list", "--all"])
    ).unwrap();
    let count_before = all_before.len();

    run_ok(&db, &["postpone", tid, "--to", "2026-04-15"]);

    let all_after: Vec<Value> = serde_json::from_value(
        run_ok(&db, &["list", "--all"])
    ).unwrap();
    assert_eq!(all_after.len(), count_before);
}

#[test]
fn upcoming_returns_virtual_projections() {
    let (_f, db) = fresh_db();
    run_ok(&db, &[
        "add", "Bi-weekly", "--due", "2026-04-01",
        "--recur", "2 weeks", "--anchor", "fixed",
    ]);

    let projections: Vec<Value> = serde_json::from_value(
        run_ok(&db, &["upcoming", "--from", "2026-04-01", "--to", "2026-06-30"])
    ).unwrap();
    assert!(!projections.is_empty());
    assert!(projections.iter().all(|p| p["virtual"].as_bool() == Some(true)));
}

#[test]
fn show_pattern_has_type_discriminator() {
    let (_f, db) = fresh_db();
    let task = run_ok(&db, &[
        "add", "Sheets", "--due", "2026-04-01",
        "--recur", "2 weeks", "--anchor", "fixed",
    ]);

    let tid = task["id"].as_str().unwrap();
    let shown = run_ok(&db, &["show", tid]);
    assert!(shown["recurrence"]["pattern"].get("type").is_some());
}

#[test]
fn non_recurring_task_has_no_recurrence() {
    let (_f, db) = fresh_db();
    let task = run_ok(&db, &["add", "Plain"]);
    assert!(
        task.get("recurrence").is_none() || task["recurrence"].is_null()
    );
}

// ── A5b: Extended Recurrence Patterns ────────────────────────────────

#[test]
fn create_weekly_on_days_task() {
    let (_f, db) = fresh_db();
    let task = run_ok(&db, &[
        "add", "Gym", "--due", "2026-04-13",
        "--recur", "weekly mon,wed,fri",
    ]);
    assert_eq!(task["recurrence"]["pattern"]["type"].as_str().unwrap(), "weekly_on_days");
    let days: Vec<&str> = task["recurrence"]["pattern"]["days"]
        .as_array().unwrap().iter()
        .map(|d| d.as_str().unwrap()).collect();
    assert_eq!(days, vec!["mon", "wed", "fri"]);
    assert_eq!(task["recurrence"]["anchor_mode"].as_str().unwrap(), "fixed");
}

#[test]
fn weekly_complete_monday_generates_wednesday() {
    let (_f, db) = fresh_db();
    let task = run_ok(&db, &[
        "add", "Gym", "--due", "2026-04-13",
        "--recur", "weekly mon,wed,fri",
    ]);
    let tid = task["id"].as_str().unwrap();

    run_ok(&db, &["complete", tid]);

    let list: Vec<Value> = serde_json::from_value(run_ok(&db, &["list"])).unwrap();
    let next = list.iter().find(|t| {
        t["title"].as_str() == Some("Gym") && t["status"].as_str() == Some("pending")
    }).unwrap();
    assert_eq!(next["due_at"].as_str().unwrap(), "2026-04-15T00:00:00Z");
}

#[test]
fn create_monthly_on_day_task() {
    let (_f, db) = fresh_db();
    let task = run_ok(&db, &[
        "add", "Payday", "--due", "2026-04-15",
        "--recur", "monthly 15",
    ]);
    assert_eq!(task["recurrence"]["pattern"]["type"].as_str().unwrap(), "monthly_on_day");
    assert_eq!(task["recurrence"]["pattern"]["day"].as_u64().unwrap(), 15);
}

#[test]
fn monthly_complete_generates_next_month() {
    let (_f, db) = fresh_db();
    let task = run_ok(&db, &[
        "add", "Payday", "--due", "2026-04-15",
        "--recur", "monthly 15",
    ]);
    let tid = task["id"].as_str().unwrap();

    run_ok(&db, &["complete", tid]);

    let list: Vec<Value> = serde_json::from_value(run_ok(&db, &["list"])).unwrap();
    let next = list.iter().find(|t| {
        t["title"].as_str() == Some("Payday") && t["status"].as_str() == Some("pending")
    }).unwrap();
    assert_eq!(next["due_at"].as_str().unwrap(), "2026-05-15T00:00:00Z");
}

#[test]
fn monthly_31_clamps_to_february() {
    let (_f, db) = fresh_db();
    let task = run_ok(&db, &[
        "add", "Month end review", "--due", "2026-01-31",
        "--recur", "monthly 31",
    ]);
    let tid = task["id"].as_str().unwrap();

    run_ok(&db, &["complete", tid]);

    let list: Vec<Value> = serde_json::from_value(run_ok(&db, &["list"])).unwrap();
    let next = list.iter().find(|t| {
        t["title"].as_str() == Some("Month end review") && t["status"].as_str() == Some("pending")
    }).unwrap();
    assert_eq!(next["due_at"].as_str().unwrap(), "2026-02-28T00:00:00Z");
}

#[test]
fn create_monthly_nth_weekday_task() {
    let (_f, db) = fresh_db();
    let task = run_ok(&db, &[
        "add", "Monthly review", "--due", "2026-04-06",
        "--recur", "monthly first mon",
    ]);
    assert_eq!(task["recurrence"]["pattern"]["type"].as_str().unwrap(), "monthly_on_nth_weekday");
    assert_eq!(task["recurrence"]["pattern"]["nth"].as_str().unwrap(), "first");
    assert_eq!(task["recurrence"]["pattern"]["weekday"].as_str().unwrap(), "mon");
}

#[test]
fn monthly_first_mon_generates_next_month() {
    let (_f, db) = fresh_db();
    let task = run_ok(&db, &[
        "add", "Monthly review", "--due", "2026-04-06",
        "--recur", "monthly first mon",
    ]);
    let tid = task["id"].as_str().unwrap();

    run_ok(&db, &["complete", tid]);

    let list: Vec<Value> = serde_json::from_value(run_ok(&db, &["list"])).unwrap();
    let next = list.iter().find(|t| {
        t["title"].as_str() == Some("Monthly review") && t["status"].as_str() == Some("pending")
    }).unwrap();
    assert_eq!(next["due_at"].as_str().unwrap(), "2026-05-04T00:00:00Z");
}

#[test]
fn create_yearly_lunar_task() {
    let (_f, db) = fresh_db();
    let task = run_ok(&db, &[
        "add", "中秋节", "--due", "2026-10-04",
        "--recur", "yearly lunar 8-15",
    ]);
    assert_eq!(task["recurrence"]["pattern"]["type"].as_str().unwrap(), "yearly_lunar");
    assert_eq!(task["recurrence"]["pattern"]["month"].as_u64().unwrap(), 8);
    assert_eq!(task["recurrence"]["pattern"]["day"].as_u64().unwrap(), 15);
}

#[test]
fn lunar_complete_generates_next_year() {
    let (_f, db) = fresh_db();
    let task = run_ok(&db, &[
        "add", "中秋节", "--due", "2026-10-04",
        "--recur", "yearly lunar 8-15",
    ]);
    let tid = task["id"].as_str().unwrap();

    run_ok(&db, &["complete", tid]);

    let list: Vec<Value> = serde_json::from_value(run_ok(&db, &["list"])).unwrap();
    let next = list.iter().find(|t| {
        t["title"].as_str() == Some("中秋节") && t["status"].as_str() == Some("pending")
    });
    assert!(next.is_some(), "Next lunar instance should exist");
    let due = next.unwrap()["due_at"].as_str().unwrap();
    assert!(due.starts_with("2027-"), "Expected 2027 date, got {due}");
}

#[test]
fn lunar_leap_flag_works() {
    let (_f, db) = fresh_db();
    let task = run_ok(&db, &[
        "add", "Lunar leap test", "--due", "2026-10-04",
        "--recur", "yearly lunar 8-15", "--lunar-leap",
    ]);
    assert_eq!(task["recurrence"]["pattern"]["leap_month"].as_bool().unwrap(), true);
}

#[test]
fn upcoming_with_weekly_pattern() {
    let (_f, db) = fresh_db();
    run_ok(&db, &[
        "add", "Gym", "--due", "2026-04-13",
        "--recur", "weekly mon,wed,fri",
    ]);

    let projections: Vec<Value> = serde_json::from_value(
        run_ok(&db, &["upcoming", "--from", "2026-04-01", "--to", "2026-04-30"])
    ).unwrap();
    let gym: Vec<_> = projections.iter().filter(|p| p["title"].as_str() == Some("Gym")).collect();
    assert!(gym.len() >= 7, "Expected >=7 weekly projections, got {}", gym.len());
}

#[test]
fn upcoming_with_monthly_pattern() {
    let (_f, db) = fresh_db();
    run_ok(&db, &[
        "add", "Payday", "--due", "2026-04-15",
        "--recur", "monthly 15",
    ]);

    let projections: Vec<Value> = serde_json::from_value(
        run_ok(&db, &["upcoming", "--from", "2026-04-01", "--to", "2026-12-31"])
    ).unwrap();
    let payday: Vec<_> = projections.iter().filter(|p| p["title"].as_str() == Some("Payday")).collect();
    assert_eq!(payday.len(), 8, "Expected 8 monthly projections (May-Dec)");
}

// ── A6: History & Statistics ─────────────────────────────────────────

#[test]
fn history_shows_all_events() {
    let (_f, db) = fresh_db();
    run_ok(&db, &["group", "add", "Health", "--color", "#00ff00"]);
    let t1 = run_ok(&db, &["add", "Task X", "--group", "Health", "--due", "2026-04-01"]);
    let t1_id = t1["id"].as_str().unwrap();
    run_ok(&db, &["complete", t1_id]);
    let t2 = run_ok(&db, &["add", "Task Y", "--group", "Health", "--due", "2026-04-05"]);
    let t2_id = t2["id"].as_str().unwrap();
    run_ok(&db, &["postpone", t2_id, "--to", "2026-04-10", "--reason", "busy"]);
    run_ok(&db, &["skip", t2_id]);

    let history: Vec<Value> = serde_json::from_value(run_ok(&db, &["history"])).unwrap();
    assert!(history.len() >= 5, "expected >= 5 events, got {}", history.len());
}

#[test]
fn history_filter_by_action() {
    let (_f, db) = fresh_db();
    let t = run_ok(&db, &["add", "Act", "--due", "2026-04-01"]);
    let tid = t["id"].as_str().unwrap();
    run_ok(&db, &["complete", tid]);

    let completed: Vec<Value> = serde_json::from_value(
        run_ok(&db, &["history", "--action", "completed"])
    ).unwrap();
    assert!(completed.len() >= 1);
    assert!(completed.iter().all(|e| e["action"] == "completed"));

    let postponed: Vec<Value> = serde_json::from_value(
        run_ok(&db, &["history", "--action", "postponed"])
    ).unwrap();
    assert_eq!(postponed.len(), 0);
}

#[test]
fn history_filter_by_task() {
    let (_f, db) = fresh_db();
    let t1 = run_ok(&db, &["add", "TX", "--due", "2026-04-01"]);
    let t1_id = t1["id"].as_str().unwrap();
    run_ok(&db, &["complete", t1_id]);
    let t2 = run_ok(&db, &["add", "TY", "--due", "2026-04-05"]);
    let t2_id = t2["id"].as_str().unwrap();
    run_ok(&db, &["postpone", t2_id, "--to", "2026-04-10", "--reason", "busy"]);
    run_ok(&db, &["skip", t2_id]);

    let t2_hist: Vec<Value> = serde_json::from_value(
        run_ok(&db, &["history", "--task", t2_id])
    ).unwrap();
    assert!(t2_hist.len() >= 3, "expected >= 3, got {}", t2_hist.len());
}

#[test]
fn history_filter_by_group() {
    let (_f, db) = fresh_db();
    run_ok(&db, &["group", "add", "Health", "--color", "#00ff00"]);
    run_ok(&db, &["add", "H1", "--group", "Health", "--due", "2026-04-01"]);

    let health: Vec<Value> = serde_json::from_value(
        run_ok(&db, &["history", "--group", "Health"])
    ).unwrap();
    assert!(health.len() >= 1);
}

#[test]
fn history_filter_by_date_range() {
    let (_f, db) = fresh_db();
    run_ok(&db, &["add", "DR", "--due", "2026-04-01"]);

    let ranged: Vec<Value> = serde_json::from_value(
        run_ok(&db, &["history", "--from", "2026-01-01", "--to", "2026-12-31"])
    ).unwrap();
    assert!(ranged.len() >= 1);
}

#[test]
fn stats_basic() {
    let (_f, db) = fresh_db();
    let t1 = run_ok(&db, &["add", "S1", "--due", "2026-04-01"]);
    run_ok(&db, &["complete", t1["id"].as_str().unwrap()]);
    let t2 = run_ok(&db, &["add", "S2", "--due", "2026-04-05"]);
    run_ok(&db, &["skip", t2["id"].as_str().unwrap()]);
    let t3 = run_ok(&db, &["add", "S3", "--due", "2026-04-10"]);
    run_ok(&db, &["postpone", t3["id"].as_str().unwrap(), "--to", "2026-04-15"]);

    let stats = run_ok(&db, &["stats"]);
    assert!(stats["total_completed"].as_i64().unwrap() >= 1);
    assert!(stats["total_skipped"].as_i64().unwrap() >= 1);
    assert!(stats["total_postponed"].as_i64().unwrap() >= 1);
    assert!(stats["avg_postpone_duration_minutes"].as_f64().unwrap() > 0.0);
}

#[test]
fn stats_filter_by_group() {
    let (_f, db) = fresh_db();
    run_ok(&db, &["group", "add", "Health", "--color", "#00ff00"]);
    let t = run_ok(&db, &["add", "HS", "--group", "Health", "--due", "2026-04-01"]);
    run_ok(&db, &["complete", t["id"].as_str().unwrap()]);

    let stats = run_ok(&db, &["stats", "--group", "Health"]);
    assert!(stats["total_completed"].as_i64().unwrap() >= 1);
}

#[test]
fn show_includes_history() {
    let (_f, db) = fresh_db();
    let t = run_ok(&db, &["add", "SH", "--due", "2026-04-05"]);
    let tid = t["id"].as_str().unwrap();
    run_ok(&db, &["postpone", tid, "--to", "2026-04-10", "--reason", "busy"]);
    run_ok(&db, &["skip", tid]);

    let detail = run_ok(&db, &["show", tid]);
    let history = detail["history"].as_array().expect("history should be array");
    assert!(history.len() >= 3, "expected >= 3 history entries, got {}", history.len());
}

// ── A7: Templates ────────────────────────────────────────────────────

#[test]
fn template_create_and_show() {
    let (_f, db) = fresh_db();
    run_ok(&db, &["group", "add", "Health", "--color", "#00ff00"]);
    let tpl = run_ok(&db, &["template", "create", "Annual Health Checkup", "--group", "Health"]);
    let tpl_id = tpl["id"].as_str().unwrap();

    let shown = run_ok(&db, &["template", "show", tpl_id]);
    assert_eq!(shown["name"].as_str().unwrap(), "Annual Health Checkup");
    assert_eq!(shown["group"]["name"].as_str().unwrap(), "Health");
}

#[test]
fn template_add_items_with_hierarchy() {
    let (_f, db) = fresh_db();
    run_ok(&db, &["group", "add", "Health", "--color", "#00ff00"]);
    let tpl = run_ok(&db, &["template", "create", "Annual Health Checkup", "--group", "Health"]);
    let tpl_id = tpl["id"].as_str().unwrap();

    let root = run_ok(&db, &["template", "add-item", tpl_id, "Annual Checkup", "--offset", "0"]);
    let root_id = root["id"].as_str().unwrap();
    run_ok(&db, &["template", "add-item", tpl_id, "Eye Exam", "--parent-item", root_id, "--offset", "0"]);
    run_ok(&db, &["template", "add-item", tpl_id, "Dental", "--parent-item", root_id, "--offset", "14"]);
    run_ok(&db, &["template", "add-item", tpl_id, "Blood Work", "--parent-item", root_id, "--offset", "30", "--priority", "high"]);

    let shown = run_ok(&db, &["template", "show", tpl_id]);
    assert_eq!(shown["items"].as_array().unwrap().len(), 4);
}

#[test]
fn template_activate_creates_tasks() {
    let (_f, db) = fresh_db();
    run_ok(&db, &["group", "add", "Health", "--color", "#00ff00"]);
    let tpl = run_ok(&db, &["template", "create", "Annual Health Checkup", "--group", "Health"]);
    let tpl_id = tpl["id"].as_str().unwrap();

    let root = run_ok(&db, &["template", "add-item", tpl_id, "Annual Checkup", "--offset", "0"]);
    let root_id = root["id"].as_str().unwrap();
    run_ok(&db, &["template", "add-item", tpl_id, "Eye Exam", "--parent-item", root_id, "--offset", "0"]);
    run_ok(&db, &["template", "add-item", tpl_id, "Dental", "--parent-item", root_id, "--offset", "14"]);
    run_ok(&db, &["template", "add-item", tpl_id, "Blood Work", "--parent-item", root_id, "--offset", "30", "--priority", "high"]);

    let activated: Vec<Value> = serde_json::from_value(
        run_ok(&db, &["template", "activate", tpl_id, "--date", "2026-05-01"])
    ).unwrap();
    assert_eq!(activated.len(), 4);

    let checkup = activated.iter().find(|t| t["title"] == "Annual Checkup").unwrap();
    assert_eq!(checkup["due_at"].as_str().unwrap(), "2026-05-01T00:00:00Z");

    let dental = activated.iter().find(|t| t["title"] == "Dental").unwrap();
    assert_eq!(dental["due_at"].as_str().unwrap(), "2026-05-15T00:00:00Z");

    let blood = activated.iter().find(|t| t["title"] == "Blood Work").unwrap();
    assert_eq!(blood["due_at"].as_str().unwrap(), "2026-05-31T00:00:00Z");
    assert_eq!(blood["priority"].as_str().unwrap(), "high");
}

#[test]
fn template_activate_preserves_tree() {
    let (_f, db) = fresh_db();
    run_ok(&db, &["group", "add", "Health", "--color", "#00ff00"]);
    let tpl = run_ok(&db, &["template", "create", "Health", "--group", "Health"]);
    let tpl_id = tpl["id"].as_str().unwrap();

    let root = run_ok(&db, &["template", "add-item", tpl_id, "Root", "--offset", "0"]);
    let root_id = root["id"].as_str().unwrap();
    run_ok(&db, &["template", "add-item", tpl_id, "C1", "--parent-item", root_id, "--offset", "0"]);
    run_ok(&db, &["template", "add-item", tpl_id, "C2", "--parent-item", root_id, "--offset", "7"]);
    run_ok(&db, &["template", "add-item", tpl_id, "C3", "--parent-item", root_id, "--offset", "14"]);

    let activated: Vec<Value> = serde_json::from_value(
        run_ok(&db, &["template", "activate", tpl_id, "--date", "2026-05-01"])
    ).unwrap();
    let task_root_id = activated.iter().find(|t| t["title"] == "Root").unwrap()["id"].as_str().unwrap();

    let tree = run_ok(&db, &["tree", task_root_id]);
    assert_eq!(tree["children"].as_array().unwrap().len(), 3);
}

#[test]
fn template_activate_inherits_group() {
    let (_f, db) = fresh_db();
    run_ok(&db, &["group", "add", "Health", "--color", "#00ff00"]);
    let tpl = run_ok(&db, &["template", "create", "Grp", "--group", "Health"]);
    let tpl_id = tpl["id"].as_str().unwrap();
    run_ok(&db, &["template", "add-item", tpl_id, "Item", "--offset", "0"]);

    let activated: Vec<Value> = serde_json::from_value(
        run_ok(&db, &["template", "activate", tpl_id, "--date", "2026-05-01"])
    ).unwrap();
    assert_eq!(activated[0]["group"]["name"].as_str().unwrap(), "Health");
}

#[test]
fn template_list() {
    let (_f, db) = fresh_db();
    run_ok(&db, &["template", "create", "Tpl A"]);
    run_ok(&db, &["template", "create", "Tpl B"]);

    let list: Vec<Value> = serde_json::from_value(run_ok(&db, &["template", "list"])).unwrap();
    assert!(list.len() >= 2);
}

#[test]
fn template_delete_does_not_affect_tasks() {
    let (_f, db) = fresh_db();
    let tpl = run_ok(&db, &["template", "create", "Del"]);
    let tpl_id = tpl["id"].as_str().unwrap();
    run_ok(&db, &["template", "add-item", tpl_id, "Item", "--offset", "0"]);

    let activated: Vec<Value> = serde_json::from_value(
        run_ok(&db, &["template", "activate", tpl_id, "--date", "2026-05-01"])
    ).unwrap();
    let task_id = activated[0]["id"].as_str().unwrap();

    run_ok(&db, &["template", "delete", tpl_id, "--yes"]);

    let task = run_ok(&db, &["show", task_id]);
    assert_eq!(task["title"].as_str().unwrap(), "Item");
}

// ── A8: Export & Settings ────────────────────────────────────────────

#[test]
fn config_set_and_get() {
    let (_f, db) = fresh_db();
    run_ok(&db, &["config", "set", "day_start_hour", "4"]);
    let val = run_ok(&db, &["config", "get", "day_start_hour"]);
    assert_eq!(val["value"].as_str().unwrap(), "4");
}

#[test]
fn config_list_includes_setting() {
    let (_f, db) = fresh_db();
    run_ok(&db, &["config", "set", "day_start_hour", "4"]);
    let settings = run_ok(&db, &["config", "list"]);
    assert_eq!(settings["day_start_hour"].as_str().unwrap(), "4");
}

#[test]
fn export_json_contains_all_data() {
    let (_f, db) = fresh_db();
    run_ok(&db, &["add", "Export Task", "--due", "2026-04-01"]);

    let export = run_ok(&db, &["export", "json"]);
    assert!(export["tasks"].as_array().unwrap().len() > 0);
    assert!(export["groups"].as_array().unwrap().len() > 0);
    assert!(export["history"].as_array().unwrap().len() > 0);
    assert!(export["settings"].as_object().unwrap().len() > 0);
}

#[test]
fn export_json_to_file() {
    let (_f, db) = fresh_db();
    run_ok(&db, &["add", "File Export"]);

    let tmp = tempfile::NamedTempFile::new().unwrap();
    let path = tmp.path().to_str().unwrap().to_string();

    utd(&db)
        .args(["export", "json", "--output", &path])
        .assert()
        .success();

    let content = std::fs::read_to_string(&path).unwrap();
    let parsed: Value = serde_json::from_str(&content).unwrap();
    assert!(parsed["tasks"].as_array().unwrap().len() > 0);
}

#[test]
fn export_ical_valid_format() {
    let (_f, db) = fresh_db();
    run_ok(&db, &["add", "ICal Task", "--due", "2026-05-01"]);

    let output = utd(&db)
        .args(["export", "ical"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let content = String::from_utf8_lossy(&output.stdout);
    assert!(content.contains("BEGIN:VCALENDAR"));
    assert!(content.contains("BEGIN:VTODO"));
    assert!(content.contains("SUMMARY:ICal Task"));
}

#[test]
fn export_ical_to_file() {
    let (_f, db) = fresh_db();
    run_ok(&db, &["add", "ICalFile", "--due", "2026-05-01"]);

    let tmp = tempfile::NamedTempFile::new().unwrap();
    let path = tmp.path().to_str().unwrap().to_string();

    utd(&db)
        .args(["export", "ical", "--output", &path])
        .assert()
        .success();

    let content = std::fs::read_to_string(&path).unwrap();
    assert!(content.contains("BEGIN:VCALENDAR"));
    assert!(content.contains("BEGIN:VTODO"));
}
