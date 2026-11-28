//! Build script for steel-utils that generates translation constants.
//!
//! The vanilla data and lang files are unpacked from the server jar into `build_assets/`.
//! The jar is read from `STEEL_SERVER_JAR` when that is set, otherwise it is downloaded
//! from Mojang, which needs the `fetch-server-jar` feature.

#[cfg(feature = "fetch-server-jar")]
use reqwest::blocking::{self, Response};
#[cfg(feature = "fetch-server-jar")]
use serde::Deserialize;
use sha1::{Digest, Sha1};
use std::{
    env,
    fmt::Write as _,
    fs,
    fs::OpenOptions,
    io::{Cursor, ErrorKind, Read, copy},
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::{Duration, Instant},
};

use text_components::build::build_translations;

mod entity_events;
mod translations;

const FMT: bool = cfg!(feature = "fmt");

const OUT_DIR: &str = "src/generated";
const IDS: &str = "vanilla_translations/ids";
const REGISTRY: &str = "vanilla_translations/registry";
const ENTITY_EVENTS: &str = "entity_events";
const VERSION: &str = "version";
const ASSET_LOCK_TIMEOUT: Duration = Duration::from_mins(5);
/// Path of a local server jar to unpack instead of downloading one.
const SERVER_JAR_ENV: &str = "STEEL_SERVER_JAR";
/// Expected SHA-1 of the jar in `STEEL_SERVER_JAR`, checked when set.
const SERVER_JAR_SHA1_ENV: &str = "STEEL_SERVER_JAR_SHA1";

#[cfg(feature = "fetch-server-jar")]
#[derive(Deserialize)]
struct VersionManifest {
    versions: Vec<VersionEntry>,
}

#[cfg(feature = "fetch-server-jar")]
#[derive(Deserialize)]
struct VersionEntry {
    id: String,
    url: String,
}

#[cfg(feature = "fetch-server-jar")]
#[derive(Deserialize)]
struct VersionDetails {
    downloads: Downloads,
}

#[cfg(feature = "fetch-server-jar")]
#[derive(Deserialize)]
struct Downloads {
    server: DownloadEntry,
}

#[cfg(feature = "fetch-server-jar")]
#[derive(Deserialize)]
struct DownloadEntry {
    sha1: String,
    size: u64,
    url: String,
}

fn get_target_mc_version() -> String {
    let pkg_version = env::var("CARGO_PKG_VERSION")
        .expect("Something is wrong with your env, can't find the var CARGO_PKG_VERSION");
    if let Some(pos) = pkg_version.find("+mc") {
        pkg_version[pos + 3..].to_string()
    } else {
        panic!("CARGO_PKG_VERSION does not contain +mc suffix: {pkg_version}");
    }
}

#[cfg(feature = "fetch-server-jar")]
fn fetch_version_manifest() -> VersionManifest {
    let manifest_url = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
    blocking::get(manifest_url)
        .unwrap_or_else(|e| panic!("Failed to fetch version manifest from {manifest_url}: {e}"))
        .json::<VersionManifest>()
        .expect("Failed to parse version manifest JSON")
}

#[cfg(feature = "fetch-server-jar")]
fn fetch_version_details(version_url: &str, target_ver: &str) -> VersionDetails {
    blocking::get(version_url)
        .unwrap_or_else(|e| panic!("Failed to fetch version details for {target_ver}: {e}"))
        .json::<VersionDetails>()
        .expect("Failed to parse version details JSON")
}

struct AssetLock {
    path: PathBuf,
}

impl Drop for AssetLock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

fn try_acquire_asset_lock(path: &Path) -> Result<Option<AssetLock>, String> {
    match OpenOptions::new().write(true).create_new(true).open(path) {
        Ok(_) => Ok(Some(AssetLock {
            path: path.to_path_buf(),
        })),
        Err(err) if err.kind() == ErrorKind::AlreadyExists => Ok(None),
        Err(err) => Err(format!(
            "Failed to create asset extraction lock {}: {err}",
            path.display()
        )),
    }
}

fn assets_are_valid(
    version_file: &Path,
    en_us_dest: &Path,
    deprecated_dest: &Path,
    target_ver: &str,
) -> bool {
    version_file.exists()
        && en_us_dest.exists()
        && deprecated_dest.exists()
        && fs::read_to_string(version_file).is_ok_and(|v| v.trim() == target_ver)
}

fn acquire_asset_lock(
    lock_file: &Path,
    version_file: &Path,
    en_us_dest: &Path,
    deprecated_dest: &Path,
    target_ver: &str,
) -> Option<AssetLock> {
    let start = Instant::now();
    loop {
        match try_acquire_asset_lock(lock_file) {
            Ok(Some(lock)) => return Some(lock),
            Ok(None) => {
                if assets_are_valid(version_file, en_us_dest, deprecated_dest, target_ver) {
                    return None;
                }
                assert!(
                    start.elapsed() <= ASSET_LOCK_TIMEOUT,
                    "Timed out waiting for asset extraction lock {}",
                    lock_file.display()
                );
                thread::sleep(Duration::from_millis(250));
            }
            Err(err) => panic!("{err}"),
        }
    }
}

fn sha1_hex(data: &[u8]) -> String {
    let mut hasher = Sha1::new();
    hasher.update(data);
    let mut out = String::with_capacity(40);
    for byte in hasher.finalize() {
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}

#[cfg(feature = "fetch-server-jar")]
fn validate_downloaded_server_jar(
    data: &[u8],
    download: &DownloadEntry,
    target_ver: &str,
) -> Result<(), String> {
    let actual_size =
        u64::try_from(data.len()).expect("Downloaded server jar is too large to validate");
    if actual_size != download.size {
        return Err(format!(
            "Downloaded server jar for {target_ver} has size {actual_size}, expected {}",
            download.size
        ));
    }

    let actual_sha1 = sha1_hex(data);
    if !actual_sha1.eq_ignore_ascii_case(&download.sha1) {
        return Err(format!(
            "Downloaded server jar for {target_ver} has SHA-1 {actual_sha1}, expected {}",
            download.sha1
        ));
    }

    Ok(())
}

#[cfg(feature = "fetch-server-jar")]
fn download_server_jar(download: &DownloadEntry, target_ver: &str) -> Vec<u8> {
    println!("cargo:warning=Downloading server jar for {target_ver}...");
    let mut jar_resp = blocking::get(&download.url)
        .and_then(Response::error_for_status)
        .unwrap_or_else(|e| panic!("Failed to download server jar from {}: {e}", download.url));

    let mut jar_data = Vec::new();
    jar_resp
        .read_to_end(&mut jar_data)
        .expect("Failed to read server jar response");
    if let Err(err) = validate_downloaded_server_jar(&jar_data, download, target_ver) {
        panic!("{err}");
    }
    jar_data
}

#[cfg(feature = "fetch-server-jar")]
fn download_server_jar_for_version(target_ver: &str) -> Vec<u8> {
    let manifest = fetch_version_manifest();
    let version_entry = manifest
        .versions
        .iter()
        .find(|v| v.id == target_ver)
        .unwrap_or_else(|| panic!("Minecraft version {target_ver} not found in version manifest"));

    let details = fetch_version_details(&version_entry.url, target_ver);
    download_server_jar(&details.downloads.server, target_ver)
}

#[cfg(not(feature = "fetch-server-jar"))]
fn download_server_jar_for_version(target_ver: &str) -> Vec<u8> {
    panic!(
        "The Minecraft {target_ver} assets in steel-utils/build_assets are missing or outdated, \
         and this build cannot download them. The translation source generated from them \
         ({OUT_DIR}/vanilla_translations in steel-utils) is missing too. Either enable the \
         `fetch-server-jar` feature of steel-utils, or set {SERVER_JAR_ENV} to the path of the \
         {target_ver} server jar (and optionally {SERVER_JAR_SHA1_ENV} to its SHA-1)."
    )
}

/// Whether this build can get a server jar: from `STEEL_SERVER_JAR`, or by
/// downloading it.
fn server_jar_available() -> bool {
    cfg!(feature = "fetch-server-jar") || env::var_os(SERVER_JAR_ENV).is_some()
}

/// Whether the translation tables generated from the lang files are present,
/// as they are in the repository.
fn committed_translations_present() -> bool {
    [IDS, REGISTRY]
        .iter()
        .all(|file| Path::new(&format!("{OUT_DIR}/{file}.rs")).is_file())
}

fn read_local_server_jar(path: &Path, target_ver: &str) -> Vec<u8> {
    println!(
        "cargo:warning=Reading server jar for {target_ver} from {}...",
        path.display()
    );
    let jar_data = fs::read(path).unwrap_or_else(|e| {
        panic!(
            "Failed to read server jar {} from {SERVER_JAR_ENV}: {e}",
            path.display()
        )
    });
    if let Ok(expected_sha1) = env::var(SERVER_JAR_SHA1_ENV) {
        let actual_sha1 = sha1_hex(&jar_data);
        assert!(
            actual_sha1.eq_ignore_ascii_case(expected_sha1.trim()),
            "Server jar {} has SHA-1 {actual_sha1}, but {SERVER_JAR_SHA1_ENV} expects {}",
            path.display(),
            expected_sha1.trim()
        );
    }
    jar_data
}

/// Reads the jar named by `STEEL_SERVER_JAR`, or downloads it when that is unset.
fn server_jar_for_version(target_ver: &str) -> Vec<u8> {
    if let Some(path) = env::var_os(SERVER_JAR_ENV) {
        return read_local_server_jar(Path::new(&path), target_ver);
    }
    download_server_jar_for_version(target_ver)
}

fn get_server_archive(jar_data: Vec<u8>) -> zip::ZipArchive<Cursor<Vec<u8>>> {
    let outer_cursor = Cursor::new(jar_data);
    let mut outer_archive = zip::ZipArchive::new(outer_cursor)
        .unwrap_or_else(|e| panic!("Failed to read server jar ZIP: {e}"));

    let mut nested_entry_name = None;
    for i in 0..outer_archive.len() {
        if let Ok(file) = outer_archive.by_index(i) {
            let name = file.name();
            if name.starts_with("META-INF/versions/")
                && Path::new(name)
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("jar"))
            {
                nested_entry_name = Some(name.to_string());
                break;
            }
        }
    }

    if let Some(entry_name) = nested_entry_name {
        println!("cargo:warning=Detected bootstrap jar. Extracting nested jar {entry_name}...");
        let mut nested_file = outer_archive
            .by_name(&entry_name)
            .unwrap_or_else(|e| panic!("Failed to locate nested jar {entry_name}: {e}"));
        let mut nested_data = Vec::new();
        nested_file
            .read_to_end(&mut nested_data)
            .unwrap_or_else(|e| panic!("Failed to read nested jar {entry_name}: {e}"));
        let cursor = Cursor::new(nested_data);
        zip::ZipArchive::new(cursor)
            .unwrap_or_else(|e| panic!("Failed to read nested server jar ZIP {entry_name}: {e}"))
    } else {
        outer_archive
    }
}

/// Makes sure `build_assets/` holds the assets of the targeted version,
/// unpacking them from the server jar when it does not. Returns `false`, and
/// unpacks nothing, when there is no jar to unpack but the translation tables
/// generated from the assets are present: the build then uses those as they
/// are.
fn download_and_extract_assets(manifest_dir: &str) -> bool {
    let target_ver = get_target_mc_version();
    let build_assets = Path::new(manifest_dir).join("build_assets");
    let datapack_base = build_assets.join("builtin_datapacks");
    let datapack_dir = datapack_base.join("minecraft");
    let version_file = datapack_dir.join(".version");
    let en_us_dest = build_assets.join("en_us.json");
    let deprecated_dest = build_assets.join("deprecated.json");
    let lock_file = build_assets.join(".asset-extract.lock");

    if assets_are_valid(&version_file, &en_us_dest, &deprecated_dest, &target_ver) {
        return true;
    }
    if !server_jar_available() && committed_translations_present() {
        return false;
    }

    let Some(_lock) = acquire_asset_lock(
        &lock_file,
        &version_file,
        &en_us_dest,
        &deprecated_dest,
        &target_ver,
    ) else {
        return true;
    };
    if assets_are_valid(&version_file, &en_us_dest, &deprecated_dest, &target_ver) {
        return true;
    }

    println!(
        "cargo:warning=Assets not found or version mismatch for Minecraft {target_ver}. Fetching..."
    );

    let jar_data = server_jar_for_version(&target_ver);

    if datapack_dir.exists() {
        fs::remove_dir_all(&datapack_dir).expect("Failed to clear old datapack directory");
    }
    fs::create_dir_all(&datapack_dir).expect("Failed to create datapack directory");

    if let Some(parent) = en_us_dest.parent() {
        fs::create_dir_all(parent).expect("Failed to create parent directory for en_us.json");
    }

    let mut archive = get_server_archive(jar_data);
    let mut extracted_en_us = false;
    let mut extracted_deprecated = false;

    for i in 0..archive.len() {
        let mut file = archive
            .by_index(i)
            .expect("Failed to read file in server jar");
        let name = file.name();

        if name.starts_with("data/minecraft/") {
            let rel_path = name
                .strip_prefix("data/")
                .expect("Name must start with data/");
            let dest_path = datapack_base.join(rel_path);

            if file.is_dir() {
                fs::create_dir_all(&dest_path).expect("Failed to create directory");
            } else {
                if let Some(parent) = dest_path.parent() {
                    fs::create_dir_all(parent).expect("Failed to create parent directory");
                }
                let mut out_file = fs::File::create(&dest_path).unwrap_or_else(|e| {
                    panic!("Failed to create file {}: {e}", dest_path.display())
                });
                copy(&mut file, &mut out_file).expect("Failed to extract file");
            }
        } else if name == "assets/minecraft/lang/en_us.json" {
            let mut out_file = fs::File::create(&en_us_dest)
                .unwrap_or_else(|e| panic!("Failed to create file {}: {e}", en_us_dest.display()));
            copy(&mut file, &mut out_file).expect("Failed to extract en_us.json");
            extracted_en_us = true;
        } else if name == "assets/minecraft/lang/deprecated.json" {
            let mut out_file = fs::File::create(&deprecated_dest).unwrap_or_else(|e| {
                panic!("Failed to create file {}: {e}", deprecated_dest.display())
            });
            copy(&mut file, &mut out_file).expect("Failed to extract deprecated.json");
            extracted_deprecated = true;
        }
    }

    assert!(
        extracted_en_us,
        "Failed to find assets/minecraft/lang/en_us.json in server jar"
    );
    assert!(
        extracted_deprecated,
        "Failed to find assets/minecraft/lang/deprecated.json in server jar"
    );
    fs::write(&version_file, &target_ver).expect("Failed to write version file");
    println!(
        "cargo:warning=Successfully extracted datapack and translation files for Minecraft {target_ver}."
    );
    true
}

fn build_version_constant() -> String {
    let target_version = get_target_mc_version();
    format!(
        "/// The targeted Minecraft version.\npub const MINECRAFT_VERSION: &str = {target_version:?};\n"
    )
}

/// Main build script entry point that generates translation constants.
pub fn main() {
    println!("cargo:rerun-if-changed=build/");
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=../Cargo.toml");
    println!("cargo:rerun-if-env-changed={SERVER_JAR_ENV}");
    println!("cargo:rerun-if-env-changed={SERVER_JAR_SHA1_ENV}");

    let manifest_dir = env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set");

    // Download and extract datapack and translation assets under steel-utils
    let have_assets = download_and_extract_assets(&manifest_dir);

    if !Path::new(&format!("{OUT_DIR}/vanilla_translations")).exists() {
        fs::create_dir_all(format!("{OUT_DIR}/vanilla_translations"))
            .expect("Failed to create output directory");
    }

    if have_assets {
        let processed_translations =
            PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set for translation generation"))
                .join("en_us.json");
        translations::prepare(&processed_translations);
        let processed_translations = processed_translations
            .to_str()
            .expect("Translation output path is not valid UTF-8");

        let content = build_translations(processed_translations);
        write_if_changed(format!("{OUT_DIR}/{IDS}.rs"), content.to_string());

        let content = translations::build(processed_translations);
        write_if_changed(format!("{OUT_DIR}/{REGISTRY}.rs"), content.to_string());
    } else {
        // The committed translation tables are used as they are. Generate them
        // again once the assets are unpacked.
        println!("cargo:rerun-if-changed=build_assets");
    }

    let content = entity_events::build();
    write_if_changed(format!("{OUT_DIR}/{ENTITY_EVENTS}.rs"), content.to_string());

    let content = build_version_constant();
    write_if_changed(format!("{OUT_DIR}/{VERSION}.rs"), content);

    if FMT && let Ok(entries) = fs::read_dir(OUT_DIR) {
        for entry in entries.flatten() {
            let _ = Command::new("rustfmt").arg(entry.path()).output();
        }
    }
}

fn write_if_changed(path: impl AsRef<Path>, content: String) {
    let path = path.as_ref();
    if let Ok(existing) = fs::read_to_string(path)
        && existing == content
    {
        return;
    }

    if let Err(error) = fs::write(path, content) {
        panic!("Failed to write {}: {error}", path.display());
    }
}
