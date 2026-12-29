use super::metadata;
use crate::ToolError;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "mode", rename_all = "lowercase")]
pub(crate) enum Options {
    Inspect { filename: String, mime: String },
}

pub(crate) fn inspect(
    Options::Inspect { filename, mime }: Options,
    data: Vec<u8>,
) -> Result<Value, ToolError> {
    let mut counts = [0usize; 256];
    for b in &data {
        counts[*b as usize] += 1;
    }
    let entropy = counts
        .iter()
        .filter(|&&n| n > 0)
        .map(|&n| {
            let p = n as f64 / data.len() as f64;
            -p * p.log2()
        })
        .sum::<f64>();
    let kind = metadata::format(&data);
    let (ext, detected) = kind.unwrap_or_default();
    let suffix = filename.rsplit_once('.').map(|(_, s)| s.to_lowercase());
    let mismatch = kind.is_some()
        && suffix.is_some_and(|s| {
            s != ext
                && !matches!(
                    (ext, s.as_str()),
                    ("jpg", "jpeg" | "jpe") | ("tif", "tiff") | ("gz", "gzip")
                )
        });
    let mime_mismatch = kind.is_some()
        && !mime.is_empty()
        && mime != "application/octet-stream"
        && !mime.eq_ignore_ascii_case(detected);
    let fields = metadata::inspect(ext, &data).ok();
    let header = &data[..data.len().min(256)];
    let mut lines = Vec::new();
    for (i, row) in header.chunks(16).enumerate() {
        let hex = row
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<Vec<_>>()
            .join(" ");
        let ascii: String = row
            .iter()
            .map(|&b| {
                if (32..=126).contains(&b) {
                    char::from(b)
                } else {
                    '.'
                }
            })
            .collect();
        lines.push(format!("{:04x}  {hex:47}  {ascii}", i * 16));
    }
    Ok(json!({
        "extension":ext,"mime":detected,"extensionMismatch":mismatch,"mimeMismatch":mime_mismatch,
        "bytes":data.len(),"entropy":entropy,"header":header,"hexDump":lines.join("\n"),"fields":fields
    }))
}
