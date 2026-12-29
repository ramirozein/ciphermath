use crate::MAX_CONTENT_BYTES;
mod documents;
mod photos;
mod xml;

use super::operations::ToolResult;
use crate::ToolError;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::BTreeSet;

const INVALID: ToolError = ToolError::invalid(
    "METADATA_INVALID",
    "Unsupported, damaged or excessively complex metadata. No changes were made.",
);
const LOCKED: ToolError = ToolError::invalid(
    "DOCUMENT_LOCKED",
    "Encrypted or digitally signed documents cannot be edited.",
);
const LIMIT: usize = 1_000_000;

#[derive(Deserialize)]
#[serde(tag = "mode", rename_all = "lowercase")]
pub(crate) enum Options {
    Inspect,
    Remove {
        #[serde(default)]
        fields: BTreeSet<String>,
        #[serde(default)]
        all: bool,
    },
}

#[derive(Serialize, PartialEq, Debug)]
pub(super) struct Field {
    id: String,
    source: String,
    name: String,
    category: &'static str,
    value: String,
    editable: bool,
}

#[derive(Default)]
struct Scan {
    fields: Vec<Field>,
    selected: BTreeSet<String>,
    all: bool,
    bytes: usize,
}

impl Scan {
    fn editing(&self) -> bool {
        self.all || !self.selected.is_empty()
    }

    fn field(&mut self, source: &str, name: &str, value: impl ToString) -> Result<bool, ToolError> {
        let lower = name.to_lowercase();
        let contains = |words: &[&str]| words.iter().any(|w| lower.contains(w));
        let category = if contains(&[
            "gps",
            "location",
            "latitude",
            "longitude",
            "city",
            "country",
            "province",
        ]) {
            "Location"
        } else if contains(&[
            "author",
            "creator",
            "artist",
            "owner",
            "copyright",
            "by-line",
            "lastmodifiedby",
            "company",
        ]) {
            "Authorship"
        } else if contains(&["date", "time", "created", "modified", "printed"]) {
            "Dates"
        } else if contains(&[
            "make", "model", "camera", "lens", "serial", "exposure", "focal", "iso", "aperture",
        ]) {
            "Camera"
        } else {
            "Other"
        };
        let editable = !matches!(
            lower.as_str(),
            "orientation"
                | "tiff:orientation"
                | "colorspace"
                | "pixelxdimension"
                | "pixelydimension"
        );
        let id = if contains(&["gps", "latitude", "longitude"]) {
            "location:gps".to_owned()
        } else {
            format!("{source}:{name}")
        };
        let value = value.to_string();
        self.bytes += value.len() + name.len() + source.len();
        if self.fields.len() >= 1000 || self.bytes > LIMIT {
            return Err(INVALID);
        }
        if self.all && editable {
            self.selected.insert(id.clone());
        }
        let remove = editable && self.selected.contains(&id);
        self.fields.push(Field {
            id,
            name: name.into(),
            source: source.into(),
            category,
            value,
            editable,
        });
        Ok(remove)
    }
}

pub(super) fn format(data: &[u8]) -> Option<(&'static str, &'static str)> {
    if data.starts_with(b"%PDF-") {
        return Some(("pdf", "application/pdf"));
    }
    if data.starts_with(b"PK\x03\x04")
        && let Some(kind) = documents::office_type(data)
    {
        return Some(kind);
    }
    infer::get(data).map(|kind| (kind.extension(), kind.mime_type()))
}

fn visit(ext: &str, data: &[u8], scan: &mut Scan) -> Result<Vec<u8>, ToolError> {
    match ext {
        "jpg" | "png" | "webp" => photos::process(ext, data, scan),
        "pdf" => documents::pdf(data, scan),
        "docx" | "xlsx" | "pptx" => documents::office(data, scan),
        _ => Err(ToolError::invalid(
            "METADATA_UNSUPPORTED",
            "Choose a JPEG, PNG, WebP, PDF, DOCX, XLSX or PPTX file.",
        )),
    }
}

pub(super) fn inspect(ext: &str, data: &[u8]) -> Result<Vec<Field>, ToolError> {
    let mut scan = Scan::default();
    visit(ext, data, &mut scan)?;
    Ok(scan.fields)
}

pub(crate) fn transform(options: Options, data: Vec<u8>) -> Result<ToolResult, ToolError> {
    let (ext, mime) = format(&data).ok_or(INVALID)?;
    match options {
        Options::Inspect => Ok(ToolResult::Data(json!({"fields":inspect(ext,&data)?}))),
        Options::Remove { fields, all } => {
            if all && !fields.is_empty() {
                return Err(ToolError::INVALID_OPTIONS);
            }
            let mut scan = Scan {
                selected: fields,
                all,
                ..Scan::default()
            };
            let output = visit(ext, &data, &mut scan)?;
            if scan.selected.is_empty()
                || scan
                    .selected
                    .iter()
                    .any(|id| !scan.fields.iter().any(|f| f.editable && f.id == *id))
            {
                return Err(ToolError::invalid(
                    "METADATA_SELECTION",
                    "Select existing editable fields.",
                ));
            }
            if output.len() > MAX_CONTENT_BYTES {
                return Err(INVALID);
            }
            let remaining = inspect(ext, &output)?;
            let mut removed = vec![];
            let mut unverified = vec![];
            for field in &scan.fields {
                if scan.selected.contains(&field.id) {
                    if remaining.iter().any(|f| f.id == field.id) {
                        unverified.push(field);
                    } else {
                        removed.push(field);
                    }
                } else if !remaining.contains(field) {
                    return Err(ToolError::invalid(
                        "METADATA_PRESERVATION",
                        "This selection would change other fields. No copy was created.",
                    ));
                }
            }
            let report = json!({"removed":removed,"remaining":remaining,"unverified":unverified,"filename":format!("cleaned.{ext}")});
            Ok(ToolResult::File(report, output, mime))
        }
    }
}
