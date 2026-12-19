#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

use std::error::Error;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::{env, fs};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use ed25519_dalek::{Signature, VerifyingKey, pkcs8::DecodePublicKey};
use serde::Deserialize;
use sha2::{Digest as _, Sha256};

const PUBLIC_KEY_PEM: &str = include_str!("assets/launcher-catalog-public-key.pem");
const MAX_CATALOG_BYTES: usize = 1 << 20;
const MAX_SIGNATURE_BYTES: usize = 128;
const MAX_ICON_BYTES: usize = 256 << 10;

#[derive(Deserialize)]
struct Manifest {
    apps: Vec<App>,
}

#[derive(Deserialize)]
struct App {
    id: String,
    name: String,
    tagline: String,
    color: [u8; 3],
    ink_light: [u8; 3],
    ink_dark: [u8; 3],
    repo: String,
    former_repo: Option<String>,
    #[serde(default)]
    former_ids: Vec<String>,
    #[serde(default)]
    former_names: Vec<String>,
    kind: String,
    publisher: String,
    msi_publisher: Option<String>,
    bundle: Option<String>,
    #[serde(default)]
    former_bundles: Vec<String>,
    site: Option<String>,
    mac_team: Option<String>,
    mac_bundle_name: Option<String>,
    icon_sha256: String,
    details: Option<Details>,
}

#[derive(Deserialize)]
struct Details {
    headline: String,
    about: String,
    platforms: String,
    #[serde(default)]
    features: Vec<Feature>,
    #[serde(default)]
    shots: Vec<Shot>,
}

#[derive(Deserialize)]
struct Feature {
    title: String,
    text: String,
}

#[derive(Deserialize)]
struct Shot {
    key: String,
    caption: String,
}

fn optional(s: &Option<String>) -> String {
    s.as_ref().map_or_else(|| "None".to_owned(), |v| format!("Some({v:?})"))
}

fn slice(items: &[String]) -> String {
    format!("&{items:?}")
}

fn verify_signature(bytes: &[u8], signature: &[u8], key: &VerifyingKey) -> Result<(), String> {
    if bytes.len() > MAX_CATALOG_BYTES || signature.len() > MAX_SIGNATURE_BYTES {
        return Err("catalog or signature exceeds byte limit".into());
    }
    let encoded = std::str::from_utf8(signature).map_err(|_| "signature is not UTF-8")?.trim();
    let decoded = STANDARD.decode(encoded).map_err(|_| "invalid base64 signature")?;
    let sig = Signature::from_slice(&decoded).map_err(|_| "invalid Ed25519 signature length")?;
    key.verify_strict(bytes, &sig).map_err(|_| "catalog signature does not match the pinned key".into())
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        let _ = write!(out, "{b:02x}");
    }
    out
}

/// The catalog and icons checked into this repository: Gradespace Suite's app list is built in,
/// and the build reads nothing from the network.
fn catalog_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets").join("catalog")
}

/// Upstream's app list, for upstream's tests only (feature `upstream-test-catalog`, which only
/// dev-dependencies enable). Signed with its own throwaway test key.
fn test_catalog_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("fixtures").join("upstream-catalog")
}

fn read_capped(path: &Path, max_bytes: usize) -> Result<Vec<u8>, String> {
    let bytes = fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    if bytes.len() > max_bytes {
        return Err(format!("{} exceeds {max_bytes} bytes", path.display()));
    }
    Ok(bytes)
}

fn load_verified_catalog(dir: &Path, key: &VerifyingKey) -> Result<(Vec<u8>, Vec<u8>), Box<dyn Error>> {
    let toml = read_capped(&dir.join("launcher-catalog.toml"), MAX_CATALOG_BYTES)?;
    let sig = read_capped(&dir.join("launcher-catalog.toml.sig"), MAX_SIGNATURE_BYTES)?;
    verify_signature(&toml, &sig, key).map_err(|e| format!("{e}; re-sign with scripts/gs-sign-catalog.sh"))?;
    Ok((toml, sig))
}

fn load_verified_icon(dir: &Path, app: &App) -> Result<Vec<u8>, Box<dyn Error>> {
    let bytes = read_capped(&dir.join("app-icons").join(format!("{}.png", app.id)), MAX_ICON_BYTES)?;
    if sha256_hex(&bytes) != app.icon_sha256 {
        return Err(format!("icon SHA-256 mismatch for {}: update icon_sha256 and re-sign the catalog", app.id).into());
    }
    Ok(bytes)
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed=assets/launcher-catalog-public-key.pem");
    println!("cargo:rerun-if-changed=assets/catalog");
    println!("cargo:rerun-if-changed=tests/fixtures/upstream-catalog");

    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or("OUT_DIR missing")?);

    // Gradespace's own catalog is checked and kept in every build, so a test build can still
    // check it and the installers always list our apps.
    let gradespace_key = VerifyingKey::from_public_key_pem(PUBLIC_KEY_PEM)?;
    let (gradespace_bytes, gradespace_sig) = load_verified_catalog(&catalog_dir(), &gradespace_key)?;
    let gradespace: Manifest = toml::from_str(std::str::from_utf8(&gradespace_bytes)?)?;
    fs::write(out.join("gradespace-catalog.toml"), &gradespace_bytes)?;
    fs::write(out.join("gradespace-catalog.toml.sig"), &gradespace_sig)?;
    // Installer artwork uses the same verified catalog order, with no hard-coded app list.
    let installer_apps = gradespace.apps.iter().filter(|app| app.kind == "official").map(|app| app.id.as_str()).collect::<Vec<_>>().join("\n");
    fs::write(out.join("installer-apps.txt"), installer_apps)?;

    // The catalog this build runs on: ours, or upstream's test fixture for upstream's tests.
    let (dir, key_pem) = if env::var_os("CARGO_FEATURE_UPSTREAM_TEST_CATALOG").is_some() {
        let dir = test_catalog_dir();
        let pem = fs::read_to_string(dir.join("test-catalog-public-key.pem"))?;
        (dir, pem)
    } else {
        (catalog_dir(), PUBLIC_KEY_PEM.to_owned())
    };
    let key = VerifyingKey::from_public_key_pem(&key_pem)?;
    fs::write(out.join("catalog-public-key.pem"), &key_pem)?;

    let (catalog_bytes, sig_bytes) = load_verified_catalog(&dir, &key)?;
    let catalog_text = std::str::from_utf8(&catalog_bytes)?;
    let manifest: Manifest = toml::from_str(catalog_text)?;

    fs::write(out.join("catalog.toml"), &catalog_bytes)?;
    fs::write(out.join("catalog.toml.sig"), &sig_bytes)?;

    let out_icons = out.join("app-icons");
    fs::create_dir_all(&out_icons)?;
    let mut apps = format!("pub const SUITE: [CraftApp; {}] = [\n", manifest.apps.len());
    let count = manifest.apps.iter().filter(|a| a.details.is_some()).count();
    let mut details = format!("pub const DETAILS: [AppDetails; {count}] = [\n");
    let mut icons = String::from("fn bundled_app_icon_png(id: &str) -> Option<&'static [u8]> {\n    Some(match id {\n");

    for app in &manifest.apps {
        let kind = match app.kind.as_str() {
            "official" => "Official",
            "community" => "Community",
            _ => return Err(format!("unknown app kind for {}", app.id).into()),
        };
        let icon_bytes = load_verified_icon(&dir, app)?;
        let icon_file = format!("{}.png", app.id);
        fs::write(out_icons.join(&icon_file), &icon_bytes)?;
        writeln!(icons, "        {:?} => include_bytes!(concat!(env!(\"OUT_DIR\"), \"/app-icons/{icon_file}\")),", app.id)?;

        writeln!(
            apps,
            "CraftApp {{ id: {:?}, name: {:?}, tagline: {:?}, color: {:?}, ink_light: {:?}, ink_dark: {:?}, repo: {:?}, former_repo: {}, former_ids: {}, former_names: {}, kind: AppKind::{kind}, publisher: {:?}, msi_publisher: {}, bundle: {}, former_bundles: {}, site: {}, mac_team: {}, mac_bundle_name: {} }},",
            app.id,
            app.name,
            app.tagline,
            app.color,
            app.ink_light,
            app.ink_dark,
            app.repo,
            optional(&app.former_repo),
            slice(&app.former_ids),
            slice(&app.former_names),
            app.publisher,
            optional(&app.msi_publisher),
            optional(&app.bundle),
            slice(&app.former_bundles),
            optional(&app.site),
            optional(&app.mac_team),
            optional(&app.mac_bundle_name)
        )?;
        if let Some(d) = &app.details {
            write!(
                details,
                "AppDetails {{ id: {:?}, headline: {:?}, about: {:?}, platforms: {:?}, features: &[",
                app.id, d.headline, d.about, d.platforms
            )?;
            for f in &d.features {
                write!(details, "Feature {{ title: {:?}, text: {:?} }},", f.title, f.text)?;
            }
            write!(details, "], shots: &[")?;
            for s in &d.shots {
                write!(details, "Shot {{ key: {:?}, caption: {:?} }},", s.key, s.caption)?;
            }
            writeln!(details, "] }},")?;
        }
    }
    apps.push_str("];\n");
    details.push_str("];\n");
    icons.push_str("        _ => return None,\n    })\n}\n");

    fs::write(out.join("catalog.rs"), apps)?;
    fs::write(out.join("details.rs"), details)?;
    fs::write(out.join("app_icons.rs"), icons)?;
    Ok(())
}
