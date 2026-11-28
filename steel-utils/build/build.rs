//! Build script for steel-utils that generates translation constants.
//!
//! The vanilla data and lang files are unpacked from the server jar into `build_assets/`.
//! The jar is read from `STEEL_SERVER_JAR` when that is set, otherwise it is downloaded
//! from Mojang, which needs the `fetch-server-jar` feature.

use chrono::{DateTime, Utc};
use proc_macro2::TokenStream;
use quote::quote;
#[cfg(feature = "fetch-server-jar")]
use reqwest::blocking::{self, Response};
use serde::Deserialize;
use sha1::{Digest, Sha1};
use std::{
    env,
    fmt::Write as _,
    fs,
    fs::OpenOptions,
    io::{Cursor, ErrorKind, Read, copy},
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};

use text_components::build::build_translations;

#[path = "../../build/codegen.rs"]
mod codegen;
use codegen::write_tokens_if_changed;

mod entity_events;
mod translations;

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

/// Matches the `version.json` vanilla bundles at the server jar root - the
/// same file `DetectedVersion.tryDetectVersion` reads at runtime.
#[derive(Deserialize)]
struct VersionInfo {
    id: String,
    name: String,
    world_version: i32,
    #[serde(default = "default_series_id")]
    series_id: String,
    build_time: String,
    pack_version: PackVersionInfo,
    stable: bool,
}

fn default_series_id() -> String {
    "main".to_owned()
}

#[derive(Deserialize)]
struct PackVersionInfo {
    resource_major: i32,
    resource_minor: i32,
    data_major: i32,
    data_minor: i32,
}

/// Formats a pack format the way vanilla's `PackFormat#toString` does.
fn format_pack_version(major: i32, minor: i32) -> String {
    format!("{major}.{minor}")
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
    version_json_dest: &Path,
    target_ver: &str,
) -> bool {
    version_file.exists()
        && en_us_dest.exists()
        && deprecated_dest.exists()
        && version_json_dest.exists()
        && fs::read_to_string(version_file).is_ok_and(|v| v.trim() == target_ver)
}

fn acquire_asset_lock(
    lock_file: &Path,
    version_file: &Path,
    en_us_dest: &Path,
    deprecated_dest: &Path,
    version_json_dest: &Path,
    target_ver: &str,
) -> Option<AssetLock> {
    let start = Instant::now();
    loop {
        match try_acquire_asset_lock(lock_file) {
            Ok(Some(lock)) => return Some(lock),
            Ok(None) => {
                if assets_are_valid(
                    version_file,
                    en_us_dest,
                    deprecated_dest,
                    version_json_dest,
                    target_ver,
                ) {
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
    [IDS, REGISTRY, VERSION]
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
        if let Ok(file) = outer_archive.by_index(i)
            && let Ok(name) = file.name()
            && name.starts_with("META-INF/versions/")
            && Path::new(&*name)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("jar"))
        {
            nested_entry_name = Some(name.into_owned());
            break;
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

fn extract_file(file: &mut impl Read, dest: &Path, label: &str) {
    let mut out_file = fs::File::create(dest)
        .unwrap_or_else(|e| panic!("Failed to create file {}: {e}", dest.display()));
    copy(file, &mut out_file).unwrap_or_else(|e| panic!("Failed to extract {label}: {e}"));
}

/// Makes sure `build_assets/` holds the assets of the targeted version,
/// unpacking them from the server jar when it does not. Returns `false`, and
/// unpacks nothing, when there is no jar to unpack but the translation tables
/// and version constants generated from the assets are present: the build then
/// uses those as they are.
fn download_and_extract_assets(manifest_dir: &str) -> bool {
    let target_ver = get_target_mc_version();
    let build_assets = Path::new(manifest_dir).join("build_assets");
    let datapack_base = build_assets.join("builtin_datapacks");
    let datapack_dir = datapack_base.join("minecraft");
    let version_file = datapack_dir.join(".version");
    let en_us_dest = build_assets.join("en_us.json");
    let deprecated_dest = build_assets.join("deprecated.json");
    let version_json_dest = build_assets.join("version.json");
    let lock_file = build_assets.join(".asset-extract.lock");

    if assets_are_valid(
        &version_file,
        &en_us_dest,
        &deprecated_dest,
        &version_json_dest,
        &target_ver,
    ) {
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
        &version_json_dest,
        &target_ver,
    ) else {
        return true;
    };
    if assets_are_valid(
        &version_file,
        &en_us_dest,
        &deprecated_dest,
        &version_json_dest,
        &target_ver,
    ) {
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
    let mut extracted_version_json = false;

    for i in 0..archive.len() {
        let mut file = archive
            .by_index(i)
            .expect("Failed to read file in server jar");
        let name = file.name().expect("Failed to read file name in server jar");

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
            extract_file(&mut file, &en_us_dest, "en_us.json");
            extracted_en_us = true;
        } else if name == "assets/minecraft/lang/deprecated.json" {
            extract_file(&mut file, &deprecated_dest, "deprecated.json");
            extracted_deprecated = true;
        } else if name == "version.json" {
            extract_file(&mut file, &version_json_dest, "version.json");
            extracted_version_json = true;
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
    assert!(
        extracted_version_json,
        "Failed to find version.json in server jar"
    );
    fs::write(&version_file, &target_ver).expect("Failed to write version file");
    println!(
        "cargo:warning=Successfully extracted datapack and translation files for Minecraft {target_ver}."
    );
    true
}

/// Generates the version constants from the `version.json` extracted from
/// the target server jar, mirroring `DetectedVersion.tryDetectVersion`.
fn build_version_constants(manifest_dir: &str) -> TokenStream {
    println!("cargo:rerun-if-changed=build_assets/version.json");
    let target_version = get_target_mc_version();
    let version_json_path = Path::new(manifest_dir)
        .join("build_assets")
        .join("version.json");
    let version_json = fs::read_to_string(&version_json_path)
        .unwrap_or_else(|e| panic!("Failed to read {}: {e}", version_json_path.display()));
    let info: VersionInfo = serde_json::from_str(&version_json)
        .unwrap_or_else(|e| panic!("Failed to parse {}: {e}", version_json_path.display()));
    let resource_pack_version = format_pack_version(
        info.pack_version.resource_major,
        info.pack_version.resource_minor,
    );
    let data_pack_version =
        format_pack_version(info.pack_version.data_major, info.pack_version.data_minor);
    let build_time = DateTime::parse_from_rfc3339(&info.build_time)
        .unwrap_or_else(|e| panic!("Failed to parse build_time {:?}: {e}", info.build_time))
        .with_timezone(&Utc)
        .format("%a %b %d %H:%M:%S UTC %Y")
        .to_string();

    let VersionInfo {
        id,
        name,
        world_version,
        series_id,
        stable,
        ..
    } = info;

    quote! {
        /// The targeted Minecraft version.
        pub const MINECRAFT_VERSION: &str = #target_version;
        /// Vanilla `WorldVersion.id`.
        pub const VERSION_ID: &str = #id;
        /// Vanilla `WorldVersion.name`.
        pub const VERSION_NAME: &str = #name;
        /// Vanilla `DataVersion.version`.
        pub const DATA_VERSION: i32 = #world_version;
        /// Vanilla `DataVersion.series`.
        pub const DATA_VERSION_SERIES: &str = #series_id;
        /// Vanilla `WorldVersion.buildTime`, formatted like Java's `Date.toString` in UTC.
        pub const BUILD_TIME: &str = #build_time;
        /// Vanilla `WorldVersion.packVersion(PackType.CLIENT_RESOURCES)`, formatted like `PackFormat::toString`.
        pub const RESOURCE_PACK_VERSION: &str = #resource_pack_version;
        /// Vanilla `WorldVersion.packVersion(PackType.SERVER_DATA)`, formatted like `PackFormat::toString`.
        pub const DATA_PACK_VERSION: &str = #data_pack_version;
        /// Vanilla `WorldVersion.stable`.
        pub const STABLE: bool = #stable;
    }
}

/// Main build script entry point that generates translation constants.
pub fn main() {
    println!("cargo:rerun-if-changed=build/");
    println!("cargo:rerun-if-changed=../build/codegen.rs");
    println!("cargo:rerun-if-changed=build_assets/");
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
        write_tokens_if_changed(format!("{OUT_DIR}/{IDS}.rs"), content);

        let content = translations::build(processed_translations);
        write_tokens_if_changed(format!("{OUT_DIR}/{REGISTRY}.rs"), content);

        let content = build_version_constants(&manifest_dir);
        write_tokens_if_changed(format!("{OUT_DIR}/{VERSION}.rs"), content);
    } else {
        // The committed translation tables and version constants are used as
        // they are. Generate them again once the assets are unpacked.
        println!("cargo:rerun-if-changed=build_assets");
    }

    let content = entity_events::build();
    write_tokens_if_changed(format!("{OUT_DIR}/{ENTITY_EVENTS}.rs"), content);
}
