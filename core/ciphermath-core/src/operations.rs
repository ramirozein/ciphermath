#[cfg(any(feature = "utilities", feature = "privacy"))]
pub(crate) fn file_name(name: &str) -> &str {
    name.rsplit(['/', '\\'])
        .next()
        .filter(|name| !matches!(*name, "." | "..") && !name.chars().any(char::is_control))
        .unwrap_or_default()
}

#[cfg(any(feature = "signatures", feature = "utilities", feature = "privacy"))]
pub(crate) fn trim_text(text: &str) -> &str {
    // Match the browser tool's String.trim, including its handling of the BOM and NEL.
    text.trim_matches(|c: char| c == '\u{feff}' || (c.is_whitespace() && c != '\u{0085}'))
}

#[derive(Debug)]
pub enum ToolResult {
    Data(serde_json::Value),
    File(serde_json::Value, Vec<u8>, &'static str),
}

#[cfg(any(feature = "signatures", feature = "utilities"))]
pub fn hexadecimal(bytes: &[u8]) -> String {
    const DIGITS: &[u8] = b"0123456789abcdef";
    let mut hexadecimal = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        hexadecimal.push(char::from(DIGITS[usize::from(byte >> 4)]));
        hexadecimal.push(char::from(DIGITS[usize::from(byte & 0xf)]));
    }
    hexadecimal
}
