use super::{INVALID, LIMIT, LOCKED, Scan, ToolError, xml};
use lopdf::{Document, LoadOptions, Object};
use std::io::{Cursor, Read, Write};
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

pub(super) fn office_type(data: &[u8]) -> Option<(&'static str, &'static str)> {
    let archive = ZipArchive::new(Cursor::new(data)).ok()?;
    archive.index_for_name("[Content_Types].xml")?;
    [
        (
            "word/document.xml",
            "docx",
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        ),
        (
            "xl/workbook.xml",
            "xlsx",
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        ),
        (
            "ppt/presentation.xml",
            "pptx",
            "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        ),
    ]
    .into_iter()
    .find(|(path, _, _)| archive.index_for_name(path).is_some())
    .map(|(_, ext, mime)| (ext, mime))
}

pub(super) fn office(data: &[u8], scan: &mut Scan) -> Result<Vec<u8>, ToolError> {
    let mut archive = ZipArchive::new(Cursor::new(data)).map_err(|_| INVALID)?;
    if archive.len() > 4096 || office_type(data).is_none() {
        return Err(INVALID);
    }
    let mut output = ZipWriter::new(Cursor::new(Vec::new()));
    let mut total = 0u64;
    let mut compressed = 0u64;
    for i in 0..archive.len() {
        let file = archive.by_index(i).map_err(|_| INVALID)?;
        total = total.saturating_add(file.size());
        compressed = compressed.saturating_add(file.compressed_size());
        if compressed > data.len() as u64
            || total > 128 * 1024 * 1024
            || file.enclosed_name().is_none()
        {
            return Err(INVALID);
        }
        let name = file.name().to_owned();
        let lower = name.to_ascii_lowercase();
        if file.encrypted()
            || (scan.editing()
                && (lower.starts_with("_xmlsignatures/") || lower.ends_with("vbaproject.bin")))
        {
            return Err(LOCKED);
        }
        let source = match lower.as_str() {
            "docprops/core.xml" => "Office core",
            "docprops/app.xml" => "Office app",
            "docprops/custom.xml" => "Office custom",
            _ => {
                if scan.editing() {
                    output.raw_copy_file(file).map_err(|_| INVALID)?;
                }
                continue;
            }
        };
        let mut bytes = Vec::new();
        file.take(LIMIT as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| INVALID)?;
        let updated = xml::properties(&bytes, source, scan)?;
        if scan.editing() {
            output
                .start_file(name, SimpleFileOptions::default())
                .map_err(|_| INVALID)?;
            output.write_all(&updated).map_err(|_| INVALID)?;
        }
    }
    Ok(output.finish().map_err(|_| INVALID)?.into_inner())
}

pub(super) fn pdf(data: &[u8], scan: &mut Scan) -> Result<Vec<u8>, ToolError> {
    let mut doc = Document::load_mem_with_options(
        data,
        LoadOptions::with_max_decompressed_size(8 * 1024 * 1024),
    )
    .map_err(|_| INVALID)?;
    if doc.was_encrypted() || doc.is_encrypted() {
        return Err(LOCKED);
    }
    if doc.objects.len() > 100_000 {
        return Err(INVALID);
    }
    if let Ok(info) = doc.trailer.get(b"Info") {
        let (id, object) = doc.dereference(info).map_err(|_| INVALID)?;
        let mut entries = object.as_dict().map_err(|_| INVALID)?.clone();
        let mut remove = Vec::new();
        for (key, entry) in entries.iter() {
            let (_, value) = doc.dereference(entry).map_err(|_| INVALID)?;
            let value = match value {
                Object::String(..) => lopdf::decode_text_string(value).map_err(|_| INVALID)?,
                Object::Name(name) => String::from_utf8_lossy(name).into_owned(),
                Object::Integer(n) => n.to_string(),
                _ => continue,
            };
            if scan.field("PDF Info", &String::from_utf8_lossy(key), value)? {
                remove.push(key.clone());
            }
        }
        if !remove.is_empty() {
            for key in remove {
                entries.remove(&key);
            }
            if let Some(id) = id {
                doc.objects.insert(id, Object::Dictionary(entries));
            } else {
                doc.trailer.set("Info", entries);
            }
        }
    }
    for obj in doc.objects.values_mut() {
        if scan.editing()
            && let Ok(dict) = obj.as_dict()
            && (dict.has(b"ByteRange")
                || dict
                    .get(b"FT")
                    .and_then(Object::as_name)
                    .is_ok_and(|n| n == b"Sig"))
        {
            return Err(LOCKED);
        }
        if let Object::Stream(stream) = obj
            && stream
                .dict
                .get(b"Type")
                .and_then(Object::as_name)
                .is_ok_and(|v| v == b"Metadata")
        {
            let bytes = stream
                .get_plain_content_with_limit(LIMIT)
                .map_err(|_| INVALID)?;
            let updated = xml::properties(&bytes, "XMP", scan)?;
            if updated != bytes {
                stream.set_plain_content(updated);
            }
        }
    }
    let mut output = Vec::new();
    if scan.editing() {
        doc.prune_objects();
        doc.save_to(&mut output).map_err(|_| INVALID)?;
    }
    Ok(output)
}
