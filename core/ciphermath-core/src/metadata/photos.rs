use super::{INVALID, LIMIT, Scan, ToolError, xml};
use flate2::read::ZlibDecoder;
use std::io::{Cursor, Read};

const EXIF: &[u8] = b"Exif\0\0";
const XMP: &[u8] = b"http://ns.adobe.com/xap/1.0/\0";

pub(super) fn process(ext: &str, data: &[u8], scan: &mut Scan) -> Result<Vec<u8>, ToolError> {
    if ext == "jpg" {
        return jpeg(data, scan);
    }
    let png = ext == "png";
    let mut pos = if png { 8 } else { 12 };
    let mut out = data.get(..pos).ok_or(INVALID)?.to_vec();
    let mut flags = 0;
    let mut vp8x = None;
    let mut image = false;
    let mut ended = false;
    for _ in 0..4096 {
        if pos == data.len() {
            break;
        }
        let header = data.get(pos..pos + 8).ok_or(INVALID)?;
        let (name, size) = if png {
            (
                &header[4..],
                u32::from_be_bytes(header[..4].try_into().unwrap()),
            )
        } else {
            (
                &header[..4],
                u32::from_le_bytes(header[4..].try_into().unwrap()),
            )
        };
        let size = size as usize;
        let end = (pos + 8).checked_add(size).ok_or(INVALID)?;
        let body = data.get(pos + 8..end).ok_or(INVALID)?;
        let next = end
            .checked_add(if png { 4 } else { size % 2 })
            .ok_or(INVALID)?;
        let original = data.get(pos..next).ok_or(INVALID)?;
        if png && crc32fast::hash(&data[pos + 4..end]).to_be_bytes() != data[end..next] {
            return Err(INVALID);
        }
        if png && name == b"IEND" {
            if size != 0 || next != data.len() {
                return Err(INVALID);
            }
            ended = true;
        }
        let result = match (png, name) {
            (true, b"eXIf") | (false, b"EXIF") => Some(exif(body, scan)?),
            (false, b"XMP ") => Some(xml::properties(body, "XMP", scan)?),
            (false, b"VP8X") if size == 10 => {
                vp8x = Some(out.len() + 8);
                None
            }
            (true, b"tEXt" | b"iTXt" | b"zTXt") => Some(text_chunk(name, body, scan)?),
            (true, b"tIME") if size == 7 => {
                let date = format!(
                    "{}-{:02}-{:02} {:02}:{:02}:{:02}",
                    u16::from_be_bytes([body[0], body[1]]),
                    body[2],
                    body[3],
                    body[4],
                    body[5],
                    body[6]
                );
                scan.field("PNG", "Modification time", date)?.then(Vec::new)
            }
            (true, b"IDAT") | (false, b"VP8 " | b"VP8L" | b"ANMF") => {
                image = true;
                None
            }
            _ => None,
        };
        pos = next;
        if let Some(bytes) = result {
            if bytes.is_empty() {
                continue;
            }
            if png {
                out.extend((bytes.len() as u32).to_be_bytes());
                let start = out.len();
                out.extend(name);
                out.extend(bytes);
                out.extend(crc32fast::hash(&out[start..]).to_be_bytes());
            } else {
                flags |= if name == b"EXIF" { 8 } else { 4 };
                out.extend(name);
                out.extend((bytes.len() as u32).to_le_bytes());
                out.extend(bytes);
                if out.len() % 2 == 1 {
                    out.push(0);
                }
            }
        } else {
            out.extend(original);
        }
    }
    if pos != data.len() || !image || (png && !ended) {
        return Err(INVALID);
    }
    if !png {
        let len = (out.len() - 8) as u32;
        out[4..8].copy_from_slice(&len.to_le_bytes());
        if let Some(at) = vp8x {
            out[at] = (out[at] & !12) | flags;
        }
    }
    Ok(out)
}

fn split_zero(data: &[u8]) -> Result<(&[u8], &[u8]), ToolError> {
    let n = data.iter().position(|v| *v == 0).ok_or(INVALID)?;
    Ok((&data[..n], &data[n + 1..]))
}

fn text_chunk(name: &[u8], body: &[u8], scan: &mut Scan) -> Result<Vec<u8>, ToolError> {
    let (key, payload) = split_zero(body)?;
    let (compressed, text) = match name {
        b"iTXt" => {
            let (_, rest) = split_zero(payload.get(2..).ok_or(INVALID)?)?;
            (payload[0] != 0, split_zero(rest)?.1)
        }
        b"zTXt" => (true, payload.get(1..).ok_or(INVALID)?),
        _ => (false, payload),
    };
    let mut decoded = Vec::new();
    let bytes = if compressed {
        ZlibDecoder::new(text)
            .take(LIMIT as u64 + 1)
            .read_to_end(&mut decoded)
            .map_err(|_| INVALID)?;
        &decoded[..]
    } else {
        text
    };
    if bytes.len() > LIMIT {
        return Err(INVALID);
    }
    if key == b"XML:com.adobe.xmp" && name == b"iTXt" {
        let updated = xml::properties(bytes, "XMP", scan)?;
        if updated != bytes {
            let mut result = body[..body.len() - text.len()].to_vec();
            result[key.len() + 1] = 0;
            result.extend(updated);
            return Ok(result);
        }
    } else if scan.field(
        "PNG",
        &String::from_utf8_lossy(key),
        String::from_utf8_lossy(bytes),
    )? {
        return Ok(vec![]);
    }
    Ok(body.to_vec())
}

fn jpeg(data: &[u8], scan: &mut Scan) -> Result<Vec<u8>, ToolError> {
    let mut out = vec![255, 216];
    let mut pos = 2;
    for _ in 0..4096 {
        if data.get(pos) != Some(&255) {
            return Err(INVALID);
        }
        while data.get(pos + 1) == Some(&255) {
            pos += 1;
        }
        let marker = *data.get(pos + 1).ok_or(INVALID)?;
        if marker == 0xda {
            if !data[pos..].windows(2).any(|bytes| bytes == [255, 217]) {
                return Err(INVALID);
            }
            out.extend(&data[pos..]);
            return Ok(out);
        }
        let size = u16::from_be_bytes(
            data.get(pos + 2..pos + 4)
                .ok_or(INVALID)?
                .try_into()
                .unwrap(),
        ) as usize;
        let body = data.get(pos + 4..pos + 2 + size).ok_or(INVALID)?;
        let bytes = match marker {
            0xe1 if body.starts_with(EXIF) => exif(body, scan)?,
            0xe1 if body.starts_with(XMP) => {
                [XMP, &xml::properties(&body[XMP.len()..], "XMP", scan)?].concat()
            }
            0xed if body.starts_with(b"Photoshop 3.0\0") => photoshop(body, scan)?,
            0xfe if scan.field("JPEG", "Comment", String::from_utf8_lossy(body))? => vec![],
            _ => body.to_vec(),
        };
        pos += size + 2;
        if bytes.is_empty() && !body.is_empty() {
            continue;
        }
        out.extend([255, marker]);
        out.extend(
            u16::try_from(bytes.len() + 2)
                .map_err(|_| INVALID)?
                .to_be_bytes(),
        );
        out.extend(bytes);
    }
    Err(INVALID)
}

fn exif(body: &[u8], scan: &mut Scan) -> Result<Vec<u8>, ToolError> {
    if body.len() > LIMIT {
        return Err(INVALID);
    }
    let bytes = body.strip_prefix(EXIF).unwrap_or(body);
    let info = exif::Reader::new()
        .read_raw(bytes.to_vec())
        .map_err(|_| INVALID)?;
    let mut writer = exif::experimental::Writer::new();
    let mut changed = false;
    let mut kept = false;
    let mut thumbnail = [None, None];
    for field in info.fields() {
        match field.tag {
            exif::Tag::JPEGInterchangeFormat => {
                thumbnail[0] = field.value.get_uint(0);
                continue;
            }
            exif::Tag::JPEGInterchangeFormatLength => {
                thumbnail[1] = field.value.get_uint(0);
                continue;
            }
            _ => {}
        }
        let source = if field.ifd_num == exif::In::PRIMARY {
            "EXIF"
        } else {
            "Thumbnail EXIF"
        };
        let value = match &field.value {
            exif::Value::Undefined(data, _) if data.len() > 128 => format!("{} bytes", data.len()),
            _ => field.display_value().with_unit(&info).to_string(),
        };
        if scan.field(source, &field.tag.to_string(), value)? {
            changed = true;
        } else {
            writer.push_field(field);
            kept = true;
        }
    }
    if let [Some(offset), Some(size)] = thumbnail {
        let start = offset as usize;
        let jpeg = bytes
            .get(start..start.checked_add(size as usize).ok_or(INVALID)?)
            .ok_or(INVALID)?;
        if scan.field("EXIF", "Thumbnail", format!("{size} bytes"))? {
            changed = true;
        } else {
            writer.set_jpeg(jpeg, exif::In::THUMBNAIL);
            kept = true;
        }
    }
    if !changed {
        return Ok(body.to_vec());
    }
    if !kept {
        return Ok(vec![]);
    }
    let mut encoded = Cursor::new(Vec::new());
    writer
        .write(&mut encoded, info.little_endian())
        .map_err(|_| INVALID)?;
    let mut out = body[..body.len() - bytes.len()].to_vec();
    out.extend(encoded.into_inner());
    Ok(out)
}

fn photoshop(body: &[u8], scan: &mut Scan) -> Result<Vec<u8>, ToolError> {
    let mut out = body[..14].to_vec();
    let mut pos = 14;
    while pos < body.len() {
        let header = body.get(pos..pos + 7).ok_or(INVALID)?;
        if &header[..4] != b"8BIM" {
            return Err(INVALID);
        }
        let at = pos + 6 + (1 + header[6] as usize).next_multiple_of(2);
        let size =
            u32::from_be_bytes(body.get(at..at + 4).ok_or(INVALID)?.try_into().unwrap()) as usize;
        let end = (at + 4).checked_add(size).ok_or(INVALID)?;
        let data = body.get(at + 4..end).ok_or(INVALID)?;
        let next = end.checked_add(size % 2).ok_or(INVALID)?;
        if &header[4..6] == b"\x04\x04" {
            let mut fields = Vec::new();
            let mut rest = data;
            while !rest.is_empty() {
                let tag = rest.get(..5).ok_or(INVALID)?;
                if tag[0] != 28 {
                    return Err(INVALID);
                }
                let len = u16::from_be_bytes([tag[3], tag[4]]) as usize;
                let value = rest.get(5..5 + len).ok_or(INVALID)?;
                let name = match (tag[1], tag[2]) {
                    (2, 80) => "By-line".into(),
                    (2, 55) => "Date created".into(),
                    (2, 90) => "City".into(),
                    (2, 101) => "Country".into(),
                    (2, 116) => "Copyright".into(),
                    (2, 120) => "Caption".into(),
                    (r, d) => format!("Dataset {r}:{d}"),
                };
                if !scan.field("IPTC", &name, String::from_utf8_lossy(value))? {
                    fields.extend_from_slice(&rest[..5 + len]);
                }
                rest = &rest[5 + len..];
            }
            if !fields.is_empty() {
                out.extend(&body[pos..at]);
                out.extend((fields.len() as u32).to_be_bytes());
                out.extend(fields);
                if out.len() % 2 == 1 {
                    out.push(0);
                }
            }
        } else {
            out.extend(body.get(pos..next).ok_or(INVALID)?);
        }
        pos = next;
    }
    Ok(out)
}
