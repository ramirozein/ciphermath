use crate::ToolError;
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Kind {
    Uuid,
    Ulid,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Input {
    kind: Kind,
    count: usize,
}

pub(crate) fn generate(Input { kind, count }: Input) -> Result<serde_json::Value, ToolError> {
    if !(1..=1000).contains(&count) {
        return Err(ToolError::invalid(
            "INVALID_COUNT",
            "Choose a whole number between 1 and 1,000.",
        ));
    }
    let mut generator = ulid::Generator::new();
    let mut identifiers = Vec::with_capacity(count);
    for _ in 0..count {
        identifiers.push(match kind {
            Kind::Uuid => uuid::Uuid::new_v4().to_string(),
            Kind::Ulid => generator
                .generate()
                .map_err(|_| ToolError::FAILED)?
                .to_string(),
        });
    }
    Ok(json!({"identifiers":identifiers}))
}
