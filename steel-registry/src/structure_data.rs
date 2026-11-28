//! Structure template files read at runtime.
//!
//! With the `external-structure-data` feature the vanilla structure templates
//! (`data/minecraft/structure/**/*.nbt` in the server jar) are not embedded in
//! the binary. The build still reads them for what the code needs at compile
//! time, the size and jigsaw blocks of each template
//! ([`vanilla_templates`](crate::vanilla_template_pools::vanilla_templates)),
//! and records the SHA-256 of every file in [`TEMPLATE_FILES`].
//!
//! [`install`] is given the folder that holds the files. None of them is read
//! or kept in memory then: a template's file is read the first
//! time the template is placed ([`read_template`]) and refused unless its
//! digest still matches, so the blocks placed always agree with the jigsaw
//! data compiled in.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use sha2::{Digest, Sha256};
use steel_utils::{Identifier, MC_VERSION};

pub use crate::vanilla_template_pools::TEMPLATE_FILES;

/// Environment variable [`install_for_tests`] reads the structure folder from.
pub const TEST_DATA_ENV: &str = "STEEL_STRUCTURE_DATA";

/// The vanilla structure folder in this repository, relative to a crate
/// directory of the workspace (where cargo runs tests and benches).
const WORKSPACE_DATA: &str = "../steel-utils/build_assets/builtin_datapacks/minecraft/structure";

static DIR: OnceLock<PathBuf> = OnceLock::new();

/// Makes the structure template files in `structure_dir` available to world
/// generation. `structure_dir` is the `structure` folder of the Minecraft
/// vanilla datapack (`data/minecraft/structure` in the server jar), of the
/// version this build was made for.
///
/// Reads no file: the host is trusted to supply the files it verified when it
/// obtained them, and each one is checked against the digest recorded at
/// build time when it is first read ([`read_template`]). Must succeed before
/// any chunk is generated. Once it
/// has succeeded, later calls return `Ok` without reading anything: the
/// templates are the same for every world in the process.
///
/// # Errors
/// If `structure_dir` is not a folder.
pub fn install(structure_dir: &Path) -> Result<(), String> {
    if is_installed() {
        return Ok(());
    }
    if !structure_dir.is_dir() {
        return Err(format!("{}: not a folder", structure_dir.display()));
    }
    let _ = DIR.set(structure_dir.to_path_buf());
    Ok(())
}

/// Whether [`install`] has succeeded in this process.
#[must_use]
pub fn is_installed() -> bool {
    DIR.get().is_some()
}

/// Reads the file of the vanilla structure template `key` and checks it
/// against the digest recorded at build time.
///
/// # Errors
/// If [`install`] has not succeeded, the template is not a vanilla one this
/// build knows, or its file cannot be read or differs from the one the build
/// was made from.
pub fn read_template(key: &Identifier) -> Result<Vec<u8>, String> {
    let dir = DIR.get().ok_or_else(|| {
        format!(
            "structure data is not installed: call steel_registry::structure_data::install \
             with the Minecraft {MC_VERSION} structure folder before generating chunks"
        )
    })?;
    let path: &str = &key.path;
    let entry = if key.namespace == Identifier::VANILLA_NAMESPACE {
        TEMPLATE_FILES
            .binary_search_by(|(name, _)| (*name).cmp(path))
            .ok()
            .map(|index| &TEMPLATE_FILES[index])
    } else {
        None
    };
    let Some((name, digest)) = entry else {
        return Err(format!("vanilla structure template {key} is not bundled"));
    };
    read_checked(dir, name, digest)
}

/// The content of the file of template `name` in `dir`, if it has `digest`.
fn read_checked(dir: &Path, name: &str, digest: &[u8; 32]) -> Result<Vec<u8>, String> {
    let file = dir.join(format!("{name}.nbt"));
    let bytes = fs::read(&file).map_err(|err| format!("{}: {err}", file.display()))?;
    let mut actual = [0; 32];
    actual.copy_from_slice(&Sha256::digest(&bytes));
    if actual != *digest {
        return Err(format!(
            "{}: content differs from the Minecraft {MC_VERSION} structure template this \
             build was made for",
            file.display()
        ));
    }
    Ok(bytes)
}

/// Installs the structure data for tests and benches, from the folder named by
/// [`TEST_DATA_ENV`] or else from the vanilla datapack in this repository.
///
/// # Panics
/// If the data cannot be installed.
#[doc(hidden)]
pub fn install_for_tests() {
    if is_installed() {
        return;
    }
    let dir =
        env::var_os(TEST_DATA_ENV).map_or_else(|| PathBuf::from(WORKSPACE_DATA), PathBuf::from);
    if let Err(err) = install(&dir) {
        panic!("failed to install structure data from {}: {err}", dir.display());
    }
}
