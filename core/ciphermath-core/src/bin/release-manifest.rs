use serde_json::json;
use sha2::{Digest, Sha512};
use std::{
    fs::{self, File},
    io::{self, Read},
    path::Path,
};

const PACKAGES: &[(&str, &str, &str)] = &[
    ("Linux", "x64", "linux-x64.deb"),
    ("Linux", "x64", "linux-x64.rpm"),
    ("Windows", "x64", "windows-x64.msi"),
    ("macOS", "Apple Silicon", "macos-arm64.dmg"),
    ("macOS", "Intel", "macos-x64.dmg"),
    ("Android", "ARM64 · x86_64", "android.apk"),
];

fn main() -> io::Result<()> {
    let root = std::env::args_os()
        .nth(1)
        .unwrap_or_else(|| "releases".into());
    let config = fs::read_to_string("app/Version.xcconfig")?;
    publish(Path::new(&root), native_version(&config)?)
}

fn native_version(config: &str) -> io::Result<&str> {
    let mut versions = config
        .lines()
        .filter_map(|line| line.strip_prefix("MARKETING_VERSION="));
    if let Some(version) = versions.next()
        && versions.next().is_none()
        && version.split('.').count() == 3
        && version
            .split('.')
            .all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    {
        return Ok(version);
    }
    Err(io::Error::other(
        "Invalid MARKETING_VERSION in app/Version.xcconfig",
    ))
}

fn checksum(mut reader: impl Read) -> io::Result<(String, u64)> {
    let mut sha512 = Sha512::new();
    let mut size = 0;
    let mut buf = [0; 65536];
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        size += n as u64;
        sha512.update(&buf[..n]);
    }
    if size == 0 {
        return Err(io::Error::other("Empty installer"));
    }
    Ok((ciphermath_core::hexadecimal(&sha512.finalize()), size))
}

fn publish(root: &Path, version: &str) -> io::Result<()> {
    let dir = root.join(version);
    let mut files = Vec::new();
    let mut sha512s = String::new();
    for (platform, arch, suffix) in PACKAGES {
        let filename = format!("ciphermath-{version}-{suffix}");
        let path = dir.join(&filename);
        if !path.try_exists()? {
            continue;
        }
        if !path.symlink_metadata()?.is_file() {
            return Err(io::Error::other("Expected a regular installer file"));
        }
        let (sha512, size) = checksum(File::open(path)?)?;
        sha512s.push_str(&format!("{sha512}  {filename}\n"));
        files.push(json!({ "platform":platform,"arch":arch,"filename":filename,"size":size,"sha512":sha512 }));
    }
    if files.is_empty() {
        return Err(io::Error::other(format!(
            "No installers under {}",
            dir.display()
        )));
    }
    let date = chrono::Utc::now().date_naive().to_string();
    let manifest =
        serde_json::to_vec_pretty(&json!({"version":version,"date":date,"files":files}))?;
    fs::write(dir.join("SHA512SUMS"), sha512s)?;
    fs::write(dir.join("manifest.json"), &manifest)?;
    let temp = root.join("manifest.json.tmp");
    fs::write(&temp, manifest)?;
    fs::rename(temp, root.join("manifest.json"))
}

#[test]
fn reads_only_the_native_release_version() {
    assert_eq!(
        native_version("MARKETING_VERSION=3.2.1\r\nCURRENT_PROJECT_VERSION=17").unwrap(),
        "3.2.1"
    );
    assert!(native_version("MARKETING_VERSION=../1.2.3").is_err());
    assert!(native_version("CURRENT_PROJECT_VERSION=17").is_err());
}

#[test]
fn checksum_large_file_without_tool_size_limit() {
    let size = 26 * 1024 * 1024;
    let (digest, bytes) = checksum(io::repeat(1).take(size)).unwrap();
    assert_eq!((digest.len(), bytes), (128, size));
    assert!(checksum(io::empty()).is_err());
}
