#![forbid(unsafe_code)]
use ciphermath_core::ToolResult;
use js_sys::{Array, Uint8Array};
use wasm_bindgen::prelude::*;
use zeroize::Zeroizing;

#[wasm_bindgen]
pub fn execute(tool: &str, options: String, content: Vec<u8>) -> Result<Array, JsValue> {
    let result = ciphermath_core::execute(tool, &Zeroizing::new(options), content)
        .map_err(|err| JsValue::from_str(&serde_json::json!(err).to_string()))?;
    let response = Array::new();
    match result {
        ToolResult::Data(value) => {
            response.push(&value.to_string().into());
        }
        ToolResult::File(metadata, bytes, mime) => {
            response.push(&metadata.to_string().into());
            response.push(&Uint8Array::from(bytes.as_slice()));
            response.push(&mime.into());
        }
    }
    Ok(response)
}
