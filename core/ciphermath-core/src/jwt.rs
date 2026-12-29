use crate::ToolError;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, SecondsFormat, Utc};
use serde::Deserialize;
use serde_json::{Value, json};
use zeroize::Zeroizing;

const INVALID: ToolError = ToolError::invalid(
    "INVALID_JWT",
    "Enter a compact JWT with a Base64URL JSON header and payload.",
);
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Input {
    token: Zeroizing<String>,
}

fn object(segment: &str) -> Result<Value, ToolError> {
    let bytes = Zeroizing::new(URL_SAFE_NO_PAD.decode(segment).map_err(|_| INVALID)?);
    let value: Value = serde_json::from_slice(&bytes).map_err(|_| INVALID)?;
    if !value.is_object() {
        return Err(INVALID);
    }
    Ok(value)
}

pub(crate) fn decode(Input { token }: Input) -> Result<Value, ToolError> {
    if token.len() > 65_536 {
        return Err(INVALID);
    }
    let token = token.trim();
    let token = match token.split_once(char::is_whitespace) {
        Some((prefix, rest)) if prefix.eq_ignore_ascii_case("Bearer") => rest.trim_start(),
        _ => token,
    };
    let mut parts = token.split('.');
    let header = object(parts.next().ok_or(INVALID)?)?;
    let claims = object(parts.next().ok_or(INVALID)?)?;
    let signature = parts.next().ok_or(INVALID)?;
    if parts.next().is_some() || URL_SAFE_NO_PAD.decode(signature).is_err() {
        return Err(INVALID);
    }
    let now = Utc::now();
    let mut dates = Vec::new();
    for (key, label) in [
        ("iat", "Issued at"),
        ("nbf", "Not before"),
        ("exp", "Expires"),
    ] {
        let Some(value) = claims.get(key) else {
            continue;
        };
        let detail = if let Some(date) = value
            .as_f64()
            .and_then(|n| DateTime::from_timestamp_millis((n * 1000.) as i64))
        {
            let mut text = date.to_rfc3339_opts(SecondsFormat::Millis, true);
            if key == "exp" && date <= now {
                text.push_str(" · expired");
            }
            if key == "nbf" && date > now {
                text.push_str(" · not yet active");
            }
            text
        } else {
            "Invalid timestamp".into()
        };
        dates.push(json!({"label":label,"detail":detail}));
    }
    Ok(
        json!({"header":header,"claims":claims,"signature":signature,"dates":dates,"verified":false}),
    )
}
