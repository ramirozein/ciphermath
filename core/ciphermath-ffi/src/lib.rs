use ciphermath_core::{ToolError, ToolResult};
use serde_json::json;
use zeroize::Zeroizing;

// A single JSON line followed by the optional raw file. JSON escapes embedded newlines.
fn execute(tool: &[u8], options: &[u8], content: Vec<u8>) -> Zeroizing<Vec<u8>> {
    let dispatch = || {
        let tool = std::str::from_utf8(tool).map_err(|_| ToolError::INVALID_OPTIONS)?;
        let options = std::str::from_utf8(options).map_err(|_| ToolError::INVALID_OPTIONS)?;
        if tool == "settings" {
            return Ok(ToolResult::Data(ciphermath_core::settings::site()));
        }
        ciphermath_core::execute(tool, options, content)
    };
    let result = std::panic::catch_unwind(dispatch).unwrap_or(Err(ToolError::FAILED));
    let (header, bytes) = match result {
        Ok(ToolResult::File(data, bytes, mime)) => (json!({"data":data,"mime":mime}), bytes),
        Ok(ToolResult::Data(data)) => (json!({"data":data}), Vec::new()),
        Err(error) => (json!({"error":error}), Vec::new()),
    };
    let mut output = Zeroizing::new(header.to_string().into_bytes());
    output.push(b'\n');
    output.extend_from_slice(&Zeroizing::new(bytes));
    output
}

#[cfg(not(target_os = "ios"))]
mod java {
    use super::*;
    use jni::{
        JNIEnv,
        objects::{JByteArray, JObject},
        sys::jbyteArray,
    };
    #[unsafe(no_mangle)]
    pub extern "system" fn Java_org_ciphermath_app_RustBridge_invoke(
        env: JNIEnv,
        _receiver: JObject,
        tool: JByteArray,
        options: JByteArray,
        content: JByteArray,
    ) -> jbyteArray {
        let run = || -> jni::errors::Result<jbyteArray> {
            let tool = env.convert_byte_array(tool)?;
            let options = Zeroizing::new(env.convert_byte_array(options)?);
            let bytes = env.convert_byte_array(content)?;
            Ok(env
                .byte_array_from_slice(&execute(&tool, &options, bytes))?
                .into_raw())
        };
        run().unwrap_or(std::ptr::null_mut())
    }
}

#[cfg(any(target_os = "ios", test))]
mod apple {
    use super::*;
    use std::{
        ffi::{CStr, c_char},
        slice,
    };

    #[unsafe(no_mangle)]
    unsafe extern "C" fn cm_execute(
        tool: *const c_char,
        options: *const c_char,
        input: *const u8,
        len: usize,
        size: *mut usize,
    ) -> *mut u8 {
        if tool.is_null()
            || options.is_null()
            || size.is_null()
            || (len != 0 && input.is_null())
            || len > ciphermath_core::MAX_BASE64_DECODE_INPUT_BYTES
        {
            return std::ptr::null_mut();
        }
        // Kotlin pins the input for this call. Only the owned result crosses back.
        let data = if len == 0 {
            Vec::new()
        } else {
            unsafe { slice::from_raw_parts(input, len) }.to_vec()
        };
        let output = execute(
            unsafe { CStr::from_ptr(tool) }.to_bytes(),
            unsafe { CStr::from_ptr(options) }.to_bytes(),
            data,
        );
        let bytes = output.to_vec().into_boxed_slice();
        unsafe { *size = bytes.len() };
        Box::into_raw(bytes).cast()
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn cm_free(data: *mut u8, size: usize) {
        if !data.is_null() {
            let mut bytes =
                unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(data, size)) };
            zeroize::Zeroize::zeroize(&mut *bytes);
        }
    }

    #[test]
    fn c_buffer_round_trip() {
        let mut size = 0;
        unsafe {
            let bytes = cm_execute(
                c"base64".as_ptr(),
                c"{\"mode\":\"decode\"}".as_ptr(),
                b"AAo=".as_ptr(),
                4,
                &mut size,
            );
            assert!(!bytes.is_null());
            assert!(slice::from_raw_parts(bytes, size).ends_with(&[10, 0, 10]));
            cm_free(bytes, size);
        }
    }
}
