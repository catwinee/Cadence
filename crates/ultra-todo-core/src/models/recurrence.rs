use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RecurrencePattern {
    Simple { value: u32, unit: String },
    WeeklyOnDays { days: Vec<String> },
    MonthlyOnDay { day: u32 },
    MonthlyOnNthWeekday { nth: String, weekday: String },
    YearlyLunar { month: u32, day: u32, leap_month: bool },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecurrenceRule {
    pub id: String,
    pub pattern: RecurrencePattern,
    pub anchor_mode: String,
    pub anchor_date: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProjectedTask {
    pub title: String,
    pub due_at: String,
    pub recurrence_rule_id: String,
    pub virtual_instance: bool,
}

pub fn parse_recurrence_pattern(input: &str) -> Result<RecurrencePattern, String> {
    let input = input.trim();

    if let Some(days_str) = input.strip_prefix("weekly ") {
        let days: Vec<String> = days_str.split(',').map(|d| d.trim().to_lowercase()).collect();
        let valid = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
        for d in &days {
            if !valid.contains(&d.as_str()) {
                return Err(format!("Invalid day '{d}'. Use: mon, tue, wed, thu, fri, sat, sun"));
            }
        }
        return Ok(RecurrencePattern::WeeklyOnDays { days });
    }

    if let Some(rest) = input.strip_prefix("monthly ") {
        let ordinals = ["first", "second", "third", "fourth", "last"];
        let first_word = rest.split_whitespace().next().unwrap_or("");
        if ordinals.contains(&first_word) {
            let weekday = rest.split_whitespace().nth(1)
                .ok_or("Missing weekday after ordinal")?
                .to_lowercase();
            let valid = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
            if !valid.contains(&weekday.as_str()) {
                return Err(format!("Invalid weekday '{weekday}'. Use: mon, tue, wed, thu, fri, sat, sun"));
            }
            return Ok(RecurrencePattern::MonthlyOnNthWeekday {
                nth: first_word.into(),
                weekday,
            });
        }
        let day: u32 = rest.parse().map_err(|_| format!("Invalid monthly day: '{rest}'"))?;
        if !(1..=31).contains(&day) {
            return Err(format!("Monthly day must be 1-31, got {day}"));
        }
        return Ok(RecurrencePattern::MonthlyOnDay { day });
    }

    if let Some(rest) = input.strip_prefix("yearly lunar ") {
        let parts: Vec<&str> = rest.split('-').collect();
        if parts.len() != 2 {
            return Err(format!("Invalid lunar date format: '{rest}'. Use: <month>-<day>"));
        }
        let month: u32 = parts[0].parse().map_err(|_| format!("Invalid lunar month: '{}'", parts[0]))?;
        let day: u32 = parts[1].parse().map_err(|_| format!("Invalid lunar day: '{}'", parts[1]))?;
        return Ok(RecurrencePattern::YearlyLunar { month, day, leap_month: false });
    }

    // Simple interval: "<N> <unit>"
    let parts: Vec<&str> = input.split_whitespace().collect();
    if parts.len() != 2 {
        return Err(format!("Invalid recurrence pattern: '{input}'. Use e.g. '2 weeks', 'weekly mon,wed'"));
    }
    let value: u32 = parts[0].parse().map_err(|_| format!("Invalid interval value: '{}'", parts[0]))?;
    let unit = match parts[1].trim_end_matches('s') {
        "day" => "day",
        "week" => "week",
        "month" => "month",
        "year" => "year",
        other => return Err(format!("Invalid interval unit: '{other}'. Use: days, weeks, months, years")),
    };
    Ok(RecurrencePattern::Simple { value, unit: unit.into() })
}
