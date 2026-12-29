use crate::ToolError;
use chrono::{NaiveDateTime, SecondsFormat, TimeZone, Utc};
use chrono_tz::Tz;
use croner::parser::{CronParser, Year};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Input {
    expression: String,
    zone: String,
    start: Option<String>,
}

pub(crate) fn preview(
    Input {
        expression,
        zone,
        start,
    }: Input,
) -> Result<Value, ToolError> {
    let invalid = ToolError::invalid(
        "INVALID_CRON",
        "Use five fields, six including seconds, or a shortcut such as @daily.",
    );
    if expression.len() > 512 || !expression.is_ascii() {
        return Err(invalid);
    }
    let schedule = CronParser::builder()
        .year(Year::Disallowed)
        .build()
        .parse(&expression)
        .map_err(|_| invalid)?;
    let zone = zone
        .parse::<Tz>()
        .map_err(|_| ToolError::invalid("INVALID_ZONE", "Select an IANA time zone."))?;
    let from = if let Some(start) = start {
        NaiveDateTime::parse_from_str(&start, "%Y-%m-%dT%H:%M")
            .ok()
            .and_then(|dt| zone.from_local_datetime(&dt).single())
            .ok_or(ToolError::invalid(
                "INVALID_START",
                "Choose an unambiguous local date and time in this zone.",
            ))?
    } else {
        Utc::now().with_timezone(&zone)
    };
    let runs: Vec<_> = schedule
        .iter_after(from)
        .take(10)
        .map(|dt| dt.to_utc().to_rfc3339_opts(SecondsFormat::Secs, true))
        .collect();
    if runs.is_empty() {
        return Err(ToolError::invalid(
            "NO_RUNS",
            "No upcoming runs found. Check the day and month combination.",
        ));
    }
    Ok(json!({"runs":runs}))
}
