use serde::{Deserialize, Serialize};
pub const CONVERTER: &str = "/converter";
pub const HASH: &str = "/tools/hash";
pub const PASSWORD: &str = "/tools/password-generator";
pub const ENCRYPTED_FILE: &str = "/tools/file-encryption";
pub const BASE64: &str = "/tools/base64";

pub const QR: &str = "/tools/qr";
pub const METADATA: &str = "/tools/metadata";
pub const SIGNATURES: &str = "/tools/signatures";
pub const FILE_INSPECTOR: &str = "/tools/file-inspector";
pub const STEGANOGRAPHY: &str = "/tools/steganography";
pub const PASSWORD_STRENGTH: &str = "/tools/password-strength";

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub enum Category {
    Images,
    Security,
    Development,
}

#[derive(Serialize)]
pub struct Tool {
    pub name: &'static str,
    pub description: &'static str,
    icon: &'static str,
    pub category: Category,
    pub page: Option<ToolPage>,
}

#[derive(Serialize)]
pub struct ToolPage {
    pub href: &'static str,
    #[serde(skip)]
    pub component: &'static str,
    #[serde(skip)]
    pub keywords: &'static str,
}

pub const TOOLS: &[Tool] = &[
    Tool {
        name: "Image Converter",
        description: "Convert and compress JPEG, PNG and WebP images.",
        icon: "image",
        category: Category::Images,
        page: Some(ToolPage {
            href: CONVERTER,
            component: "Converter",
            keywords: "image converter, image compressor, JPG to WebP, PNG to JPG, WebP converter",
        }),
    },
    Tool {
        name: "QR Generator & Reader",
        description: "Create and scan QR codes, including password-protected messages.",
        icon: "qr",
        category: Category::Images,
        page: Some(ToolPage {
            href: QR,
            component: "Qr",
            keywords: "QR code generator, QR code reader, QR scanner, password-protected QR codes",
        }),
    },
    Tool {
        name: "Metadata Remover",
        description: "Review and remove EXIF, GPS, camera, date and author details from photos, PDFs and Office files.",
        icon: "metadata",
        category: Category::Images,
        page: Some(ToolPage {
            href: METADATA,
            component: "Metadata",
            keywords: "metadata remover, EXIF remover, remove GPS metadata, PDF metadata, Office document metadata",
        }),
    },
    Tool {
        name: "Image Steganography",
        description: "Hide an encrypted message in a photo or recover it from a PNG.",
        icon: "steganography",
        category: Category::Images,
        page: Some(ToolPage {
            href: STEGANOGRAPHY,
            component: "Steganography",
            keywords: "image steganography, hide text in images, PNG steganography, extract hidden messages",
        }),
    },
    Tool {
        name: "Hash Generator",
        description: "Generate and verify SHA-2 hashes for text and files.",
        icon: "file",
        category: Category::Security,
        page: Some(ToolPage {
            href: HASH,
            component: "Hash",
            keywords: "hash generator, SHA-256 calculator, SHA-512 calculator, file checksum verifier",
        }),
    },
    Tool {
        name: "Password Generator",
        description: "Generate a secure random password with the length and characters you choose.",
        icon: "file",
        category: Category::Security,
        page: Some(ToolPage {
            href: PASSWORD,
            component: "PasswordGenerator",
            keywords: "password generator, random passwords, secure password generator",
        }),
    },
    Tool {
        name: "Password Strength Analyzer",
        description: "Estimate password strength, entropy and guessing time.",
        icon: "password-strength",
        category: Category::Security,
        page: Some(ToolPage {
            href: PASSWORD_STRENGTH,
            component: "PasswordStrength",
            keywords: "password strength checker, password entropy, password guessing time",
        }),
    },
    Tool {
        name: "File Encryption",
        description: "Encrypt and decrypt files with AES-256-GCM or XChaCha20-Poly1305.",
        icon: "file",
        category: Category::Security,
        page: Some(ToolPage {
            href: ENCRYPTED_FILE,
            component: "FileEncryption",
            keywords: "file encryption, file decryption, AES-256-GCM, XChaCha20-Poly1305",
        }),
    },
    Tool {
        name: "Digital Signatures",
        description: "Sign and verify files or text with Ed25519.",
        icon: "signatures",
        category: Category::Security,
        page: Some(ToolPage {
            href: SIGNATURES,
            component: "Signatures",
            keywords: "digital signatures, sign files, verify signatures, Ed25519",
        }),
    },
    Tool {
        name: "Base64 Converter",
        description: "Encode text and files to Base64 or decode them back to text or a file.",
        icon: "format",
        category: Category::Development,
        page: Some(ToolPage {
            href: BASE64,
            component: "Base64",
            keywords: "Base64 converter, Base64 encoder, Base64 decoder, file to Base64",
        }),
    },
    Tool {
        name: "File Inspector",
        description: "Check magic bytes, hexadecimal headers, entropy and file metadata.",
        icon: "file-inspector",
        category: Category::Development,
        page: Some(ToolPage {
            href: FILE_INSPECTOR,
            component: "FileInspector",
            keywords: "file inspector, magic bytes, file entropy, hexadecimal header, file metadata",
        }),
    },
    Tool {
        name: "JWT Decoder",
        description: "Decode a JSON Web Token and inspect its header, claims and timestamps.",
        icon: "jwt",
        category: Category::Development,
        page: Some(ToolPage {
            href: "/tools/jwt",
            component: "Jwt",
            keywords: "JWT decoder, JSON Web Token, JWT claims, JWT expiration",
        }),
    },
    Tool {
        name: "Base64, Hex & URL",
        description: "Encode or decode UTF-8 text using Base64, hexadecimal and URL components.",
        icon: "encoding",
        category: Category::Development,
        page: Some(ToolPage {
            href: "/tools/encoding",
            component: "Encoding",
            keywords: "text encoding converter, UTF-8, Base64 encoding, hexadecimal encoding, URL encoding",
        }),
    },
    Tool {
        name: "UUID & ULID Generator",
        description: "Generate random UUID v4 or time-sortable ULID identifiers in batches.",
        icon: "identifiers",
        category: Category::Development,
        page: Some(ToolPage {
            href: "/tools/identifiers",
            component: "Identifiers",
            keywords: "UUID generator, UUID v4, ULID generator, batch identifiers",
        }),
    },
    Tool {
        name: "Cron Tester",
        description: "Validate a cron expression and preview upcoming runs in your time zone.",
        icon: "cron",
        category: Category::Development,
        page: Some(ToolPage {
            href: "/tools/cron",
            component: "CronTester",
            keywords: "cron tester, cron expression validator, cron schedule preview, cron time zone",
        }),
    },
    Tool {
        name: "Regex Tester",
        description: "Test regular expressions and inspect matches and capture groups.",
        icon: "regex",
        category: Category::Development,
        page: Some(ToolPage {
            href: "/tools/regex",
            component: "RegexTester",
            keywords: "regex tester, regular expression tester, regex matches, regex capture groups",
        }),
    },
    Tool {
        name: "Format Converter",
        description: "Transform files from one format to another.",
        icon: "format",
        category: Category::Development,
        page: None,
    },
];

pub const CATEGORIES: [Category; 3] = [Category::Images, Category::Security, Category::Development];

#[derive(Clone, Copy, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Availability {
    Available,
    Upcoming,
}

#[derive(Default, Deserialize)]
pub struct Filters {
    #[serde(default)]
    q: String,
    category: Option<Category>,
    availability: Option<Availability>,
}

#[derive(Serialize)]
pub struct Directory {
    tools: Vec<&'static Tool>,
    categories: [Category; 3],
    counts: serde_json::Value,
    query: String,
    category: Option<Category>,
    availability: Option<Availability>,
    upcoming: Option<&'static str>,
}

pub fn directory(filters: Filters) -> Directory {
    let filters = if filters.q.chars().count() > 100 {
        Filters::default()
    } else {
        filters
    };
    use Category::{Development, Images, Security};
    let query = searchable(&filters.q);
    let matches = |value: &str| {
        let text = searchable(value);
        query.split_whitespace().all(|term| text.contains(term))
    };
    let mut tools: Vec<_> = TOOLS
        .iter()
        .filter(|tool| {
            let status = if tool.page.is_some() {
                Availability::Available
            } else {
                Availability::Upcoming
            };
            filters.availability.is_none_or(|a| a == status)
                && matches(&format!(
                    "{} {} {:?}",
                    tool.name, tool.description, tool.category
                ))
        })
        .collect();
    let count = |category| {
        tools
            .iter()
            .filter(|tool| tool.category == category)
            .count()
    };
    let counts = serde_json::json!({
        "All tools": tools.len(),
        "Images": count(Images),
        "Security": count(Security),
        "Development": count(Development)
    });
    if let Some(category) = filters.category {
        tools.retain(|tool| tool.category == category);
    }
    let upcoming = (filters.category.is_none()
        && filters.availability != Some(Availability::Available)
        && matches("Post-Quantum Tools coming soon"))
    .then_some("Post-Quantum Tools");
    Directory {
        tools,
        categories: CATEGORIES,
        counts,
        query: filters.q,
        category: filters.category,
        availability: filters.availability,
        upcoming,
    }
}

fn searchable(text: &str) -> String {
    text.to_lowercase()
        .replace("post-quantum", "post quantum")
        .replace("postquantum", "post quantum")
        .replace("jpg", "jpeg")
        .replace("developer", "development")
}
