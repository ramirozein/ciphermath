use crate::ToolError;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::HashSet, sync::LazyLock};
use zeroize::Zeroizing;
use zxcvbn::matching::patterns::MatchPattern;

// The same ranked Spanish dictionary used by the former browser analyzer.
// most-common-words-by-language 3.0.14, oprogramador (MIT).
static SPANISH: LazyLock<Vec<&str>> =
    LazyLock::new(|| include_str!("spanish.txt").split_whitespace().collect());

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Input {
    password: Zeroizing<String>,
}

pub(crate) fn analyze(Input { password }: Input) -> Result<Value, ToolError> {
    let length = password.chars().count();
    if !(1..=100).contains(&length) {
        return Err(ToolError::invalid(
            "INVALID_LENGTH",
            "Enter a password with 1 to 100 characters.",
        ));
    }
    let mut extra = HashSet::new();
    let mut classes = [0; 4];
    for ch in password.chars() {
        match ch {
            'a'..='z' => classes[0] = 26,
            'A'..='Z' => classes[1] = 26,
            '0'..='9' => classes[2] = 10,
            ' '..='~' => classes[3] = 33,
            _ => {
                extra.insert(ch);
            }
        }
    }
    let alphabet = classes.iter().sum::<usize>() + extra.len();
    let result = zxcvbn::zxcvbn(&password, &SPANISH);
    let times = result.crack_times();
    let mut patterns = Vec::new();
    for part in result.sequence() {
        let pattern = match part.pattern {
            MatchPattern::Dictionary(_) => "dictionary",
            MatchPattern::Repeat(_) => "repeat",
            MatchPattern::Sequence(_) => "sequence",
            MatchPattern::Spatial(_) => "spatial",
            MatchPattern::Regex(_) => "regex",
            MatchPattern::Date(_) => "date",
            MatchPattern::BruteForce => continue,
        };
        if !patterns.contains(&pattern) {
            patterns.push(pattern);
        }
    }
    let feedback = result.feedback();
    let warning = feedback.and_then(|f| f.warning()).map(|w| w.to_string());
    let suggestions: Vec<_> = feedback
        .into_iter()
        .flat_map(|f| f.suggestions())
        .map(ToString::to_string)
        .collect();
    Ok(json!({
        "length":length, "score":u8::from(result.score()),"patterns":patterns,
        "theoretical": length as f64 * (alphabet as f64).log2(),
        "bits": result.guesses_log10()*std::f64::consts::LOG2_10,
        "feedback":{"warning":warning,"suggestions":suggestions},
        "estimates":[
            ["Online · 100/hour",times.online_throttling_100_per_hour().to_string()],
            ["Online · 10/second",times.online_no_throttling_10_per_second().to_string()],
            ["Offline, slow hash · 10⁴/second",times.offline_slow_hashing_1e4_per_second().to_string()],
            ["Offline, fast hash · 10¹⁰/second",times.offline_fast_hashing_1e10_per_second().to_string()]
        ]
    }))
}
