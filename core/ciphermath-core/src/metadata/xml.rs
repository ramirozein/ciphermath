use super::{INVALID, LIMIT, Scan, ToolError};
use quick_xml::{Reader, Writer, events::Event};

pub(super) fn properties(data: &[u8], source: &str, scan: &mut Scan) -> Result<Vec<u8>, ToolError> {
    if data.len() > LIMIT {
        return Err(INVALID);
    }
    let xmp = source == "XMP";
    let mut reader = Reader::from_reader(data);
    let mut writer = Writer::new(Vec::new());
    let mut depth = 0usize;
    let mut description = None;
    let mut changed = false;
    loop {
        let event = reader.read_event().map_err(|_| INVALID)?;
        let empty = matches!(event, Event::Empty(_));
        match event {
            Event::Eof => break,
            Event::DocType(_) => return Err(INVALID),
            Event::Start(mut tag) | Event::Empty(mut tag) => {
                let name = tag.name().as_ref().to_owned();
                if xmp && tag.local_name().as_ref() == "Description" && description.is_none() {
                    let mut kept = Vec::new();
                    let mut removed = false;
                    for attr in tag.attributes() {
                        let attr = attr.map_err(|_| INVALID)?;
                        let key = attr.key.as_ref();
                        if !key.starts_with("xmlns")
                            && !key.starts_with("rdf:")
                            && scan.field(
                                source,
                                key,
                                quick_xml::escape::unescape(&attr.value).map_err(|_| INVALID)?,
                            )?
                        {
                            removed = true;
                        } else {
                            kept.push((
                                key.to_owned(),
                                quick_xml::escape::unescape(&attr.value)
                                    .map_err(|_| INVALID)?
                                    .into_owned(),
                            ));
                        }
                    }
                    if removed {
                        changed = true;
                        tag.clear_attributes();
                        for (key, value) in &kept {
                            tag.push_attribute((key.as_str(), value.as_str()));
                        }
                    }
                    if !empty {
                        description = Some(depth + 1);
                    }
                } else if (!xmp && depth == 1) || description == Some(depth) {
                    let label = tag
                        .try_get_attribute("name")
                        .map_err(|_| INVALID)?
                        .map(|a| a.value.into_owned())
                        .unwrap_or(name);
                    let mut raw = &data[..0];
                    let mut value = String::new();
                    if !empty {
                        let start = reader.buffer_position() as usize;
                        let mut nested = 0;
                        loop {
                            match reader.read_event().map_err(|_| INVALID)? {
                                Event::Eof | Event::DocType(_) => return Err(INVALID),
                                Event::Start(_) => nested += 1,
                                Event::Text(text) => value.push_str(&text),
                                Event::CData(text) => value.push_str(&text),
                                Event::GeneralRef(reference) => {
                                    let entity = format!("&{};", &*reference);
                                    value.push_str(
                                        &quick_xml::escape::unescape(&entity)
                                            .map_err(|_| INVALID)?,
                                    );
                                }
                                Event::Empty(element) if value.is_empty() => {
                                    if let Some(attr) = element
                                        .try_get_attribute("rdf:resource")
                                        .map_err(|_| INVALID)?
                                    {
                                        value.push_str(
                                            &quick_xml::escape::unescape(&attr.value)
                                                .map_err(|_| INVALID)?,
                                        );
                                    }
                                }
                                Event::End(_) if nested == 0 => break,
                                Event::End(_) => {
                                    nested -= 1;
                                    value.push(' ')
                                }
                                _ => {}
                            }
                            if nested > 64 {
                                return Err(INVALID);
                            }
                        }
                        raw = &data[start..reader.buffer_position() as usize];
                    }
                    if value.trim().is_empty()
                        && let Some(attr) =
                            tag.try_get_attribute("rdf:resource").map_err(|_| INVALID)?
                    {
                        value = quick_xml::escape::unescape(&attr.value)
                            .map_err(|_| INVALID)?
                            .into_owned();
                    }
                    if scan.field(source, &label, value.trim())? {
                        changed = true;
                        continue;
                    }
                    writer
                        .write_event(if empty {
                            Event::Empty(tag)
                        } else {
                            Event::Start(tag)
                        })
                        .map_err(|_| INVALID)?;
                    writer.get_mut().extend_from_slice(raw);
                    continue;
                }
                if !empty {
                    depth += 1;
                }
                if depth > 64 {
                    return Err(INVALID);
                }
                writer
                    .write_event(if empty {
                        Event::Empty(tag)
                    } else {
                        Event::Start(tag)
                    })
                    .map_err(|_| INVALID)?;
            }
            other => {
                if matches!(other, Event::End(_)) {
                    if description == Some(depth) {
                        description = None;
                    }
                    depth = depth.checked_sub(1).ok_or(INVALID)?;
                }
                writer.write_event(other).map_err(|_| INVALID)?;
            }
        }
    }
    if depth != 0 {
        return Err(INVALID);
    }
    Ok(if changed {
        writer.into_inner()
    } else {
        data.to_vec()
    })
}
