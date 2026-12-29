use crate::ToolError;
use fancy_regex::RegexBuilder;
use serde::Deserialize;
use serde_json::{Value, json};
use web_time::{Duration, Instant};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Input {
    pattern: String,
    flags: String,
    subject: String,
}

pub(crate) fn preview(text: &str) -> String {
    match text.char_indices().nth(256) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.to_owned(),
    }
}

pub(crate) fn evaluate(
    Input {
        pattern,
        flags,
        subject,
    }: Input,
) -> Result<Value, ToolError> {
    if pattern.is_empty()
        || pattern.encode_utf16().count() > 4096
        || subject.encode_utf16().count() > 250_000
        || flags.len() > 6
        || flags
            .char_indices()
            .any(|(i, c)| !"gimsuy".contains(c) || flags[..i].contains(c))
    {
        return Err(ToolError::INVALID_OPTIONS);
    }
    let started = Instant::now();
    let regex = RegexBuilder::new(&pattern)
        .case_insensitive(flags.contains('i'))
        .multi_line(flags.contains('m'))
        .dot_matches_new_line(flags.contains('s'))
        .backtrack_limit(100_000)
        .delegate_size_limit(2 * 1024 * 1024)
        .max_prog_size(16_384)
        .build()
        .map_err(|_| {
            ToolError::invalid(
                "INVALID_REGEX",
                "Invalid or overly complex Rust regular expression.",
            )
        })?;
    let mut matches = Vec::new();
    let mut truncated = false;
    let mut sticky_start = 0;
    let mut previous = 0;
    let mut offset = 0;
    for capture in regex.captures_iter(subject.as_str()) {
        let capture = capture.map_err(|_| ToolError::TIMEOUT)?;
        if started.elapsed() > Duration::from_millis(1500) {
            return Err(ToolError::TIMEOUT);
        }
        let whole = capture.get(0).ok_or(ToolError::FAILED)?;
        if flags.contains('y') && whole.start() != sticky_start {
            break;
        }
        if matches.len() == 200 {
            truncated = true;
            break;
        }
        let start = offset + subject[previous..whole.start()].encode_utf16().count();
        let end = start + whole.as_str().encode_utf16().count();
        previous = whole.end();
        offset = end;
        if flags.contains('y') {
            sticky_start = if whole.as_str().is_empty() {
                subject[previous..]
                    .chars()
                    .next()
                    .map_or(previous, |c| previous + c.len_utf8())
            } else {
                previous
            };
        }
        let group = |index| capture.get(index).map(|m| preview(m.as_str()));
        let groups: Vec<_> = (1..capture.len()).take(20).map(group).collect();
        let named: Vec<_> = regex
            .capture_names()
            .enumerate()
            .filter_map(|(i, name)| name.map(|n| (n, group(i))))
            .take(20)
            .collect();
        matches.push(json!({
            "start": start, "end": end, "groups": groups, "named": named,
            "clipped": capture.len() > 21
        }));
        if !flags.contains('g') {
            break;
        }
    }
    Ok(json!({"matches":matches,"truncated":truncated}))
}
