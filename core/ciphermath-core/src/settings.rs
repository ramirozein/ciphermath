use crate::{
    catalog::*,
    image::{CompressionQuality, ImageLimits, ProcessingLimits},
    *,
};
use serde_json::{Value, json};

pub fn options(path: &str) -> Value {
    let image = ImageLimits::default();
    let mut props =
        json!({"fileLimitMiB":FILE_LIMIT_MIB, "minPassphraseLength": MIN_PASSPHRASE_LENGTH});
    if matches!(path, CONVERTER | QR | STEGANOGRAPHY) {
        props["maxBytes"] = image.max_input_bytes.into();
        props["maxDimension"] = image.max_dimension.into();
        props["maxPixels"] = ProcessingLimits::default().max_pixels.into();
    }
    match path {
        CONVERTER => {
            props["defaultQuality"] = json!({"jpeg":CompressionQuality::DEFAULT_JPEG.get(),"webp":CompressionQuality::DEFAULT_WEBP.get()});
            props["defaultOutput"] =
                json!({"image/webp":"png","image/png":"webp","image/jpeg":"webp"});
        }
        HASH => props["algorithms"] = json!(HASH_ALGORITHMS),
        ENCRYPTED_FILE => {
            props["maxEncryptedBytes"] = MAX_ENCRYPTED_BYTES.into();
            props["algorithms"] = json!(ENCRYPTION_ALGORITHMS);
        }
        PASSWORD => {
            props["characterGroups"] = json!(PASSWORD_GROUPS);
            props["minLength"] = PASSWORD_MIN_LENGTH.into();
            props["maxLength"] = PASSWORD_MAX_LENGTH.into();
            props["defaultLength"] = PASSWORD_DEFAULT_LENGTH.into();
        }
        BASE64 => props["maxDecodeBytes"] = MAX_BASE64_DECODE_INPUT_BYTES.into(),
        _ => {}
    }
    props
}

pub fn site() -> Value {
    let pages: Vec<_> = TOOLS
        .iter()
        .filter_map(|tool| {
            let page = tool.page.as_ref()?;
            Some(
                json!({"path":page.href, "name":tool.name, "description":tool.description,
            "component":page.component,"keywords":page.keywords,"props":options(page.href)}),
            )
        })
        .collect();
    json!({"appVersion":env!("CARGO_PKG_VERSION"),"pages":pages,"directory":directory(Filters::default())})
}
