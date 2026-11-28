//! Worldgen datapack numbers read at runtime.
//!
//! With the `external-worldgen-data` feature the code generated from
//! Minecraft's worldgen datapack JSON keeps its compiled structure but holds
//! none of the numbers from those files. Each number it needs is a slot in
//! [`Slots`], filled by [`install`] from the files listed in [`FILES`].
//!
//! The build records, for every slot, which number token of which file it
//! comes from, and a SHA-256 digest of every file. [`install`] refuses files
//! whose digest differs, so the data always matches the structure the code was
//! compiled for.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use rustc_hash::FxHashMap;

use crate::density::NoiseParameters;

mod scan;

#[rustfmt::skip]
#[path = "../generated_external/data_tables.rs"]
mod tables;

pub use tables::{F32_SLOTS, F64_SLOTS, FILES, I32_SLOTS};
use tables::{DIGESTS, F32_SOURCES, F64_SOURCES, I32_SOURCES};

/// Minecraft version whose worldgen data the generated code was built from.
pub const MINECRAFT_VERSION: &str = "26.3";

/// Environment variable [`install_for_tests`] reads the worldgen folder from.
pub const TEST_DATA_ENV: &str = "STEEL_WORLDGEN_DATA";

/// The vanilla worldgen folder in this repository, relative to a crate
/// directory of the workspace (where cargo runs tests and benches).
const WORKSPACE_DATA: &str = "../steel-utils/build_assets/builtin_datapacks/minecraft/worldgen";

/// Datapack numbers used by the generated worldgen code.
#[derive(Debug, Clone, Copy)]
pub struct Slots {
    /// `f64` values.
    pub f64: [f64; F64_SLOTS],
    /// `f32` values (spline points).
    pub f32: [f32; F32_SLOTS],
    /// `i32` values.
    pub i32: [i32; I32_SLOTS],
}

struct Store {
    slots: Slots,
    noise_parameters: FxHashMap<String, NoiseParameters>,
}

static STORE: OnceLock<Store> = OnceLock::new();

/// Reads the worldgen data from `worldgen_dir`, the `worldgen` folder of the
/// Minecraft 26.3 vanilla datapack (`data/minecraft/worldgen` in the server
/// jar), and makes it available to world generation.
///
/// Every file in [`FILES`] is read and checked against the digest recorded at
/// build time. Must succeed before any generator, biome source or climate
/// sampler is created. Once it has succeeded, later calls return `Ok` without
/// reading anything: the data is the same for every world in the process.
///
/// # Errors
/// If a file is missing or unreadable, or its content is not Minecraft 26.3's.
pub fn install(worldgen_dir: &Path) -> Result<(), String> {
    if is_installed() {
        return Ok(());
    }
    let store = load(worldgen_dir)?;
    let _ = STORE.set(store);
    Ok(())
}

/// Whether [`install`] has succeeded in this process.
#[must_use]
pub fn is_installed() -> bool {
    STORE.get().is_some()
}

/// The installed datapack numbers.
///
/// # Panics
/// If [`install`] has not been called.
#[must_use]
pub fn slots() -> &'static Slots {
    &store().slots
}

/// Noise parameters from `noise/*.json`, keyed by namespaced noise ID (e.g.
/// `"minecraft:temperature"`).
///
/// # Panics
/// If [`install`] has not been called.
#[must_use]
pub fn noise_parameters() -> FxHashMap<String, NoiseParameters> {
    store().noise_parameters.clone()
}

/// Installs the worldgen data for tests and benches, from the folder named by
/// [`TEST_DATA_ENV`] or else from the vanilla datapack in this repository.
///
/// # Panics
/// If the data cannot be installed.
#[doc(hidden)]
pub fn install_for_tests() {
    if is_installed() {
        return;
    }
    let dir = env::var_os(TEST_DATA_ENV).map_or_else(|| PathBuf::from(WORKSPACE_DATA), PathBuf::from);
    if let Err(err) = install(&dir) {
        panic!("failed to install worldgen data from {}: {err}", dir.display());
    }
}

fn store() -> &'static Store {
    STORE.get().unwrap_or_else(|| {
        panic!(
            "worldgen data is not installed: call steel_worldgen::data::install with the \
             Minecraft {MINECRAFT_VERSION} worldgen folder before creating generators"
        )
    })
}

fn normalize_disabled(text: &str) -> bool {
    text.split_once("\"normalize\"").is_some_and(|(_, rest)| {
        rest.trim_start()
            .strip_prefix(':')
            .is_some_and(|value| value.trim_start().starts_with("false"))
    })
}

fn load(dir: &Path) -> Result<Store, String> {
    let mut texts = Vec::with_capacity(FILES.len());
    for file in FILES {
        let path = dir.join(file);
        let text = fs::read_to_string(&path).map_err(|err| format!("{}: {err}", path.display()))?;
        texts.push(text);
    }

    let mut numbers = Vec::with_capacity(FILES.len());
    for ((file, text), digest) in FILES.iter().zip(&texts).zip(DIGESTS) {
        let scanned = scan::scan(text).map_err(|err| format!("{file}: {err}"))?;
        if scanned.digest != *digest {
            return Err(format!(
                "{file}: content differs from the Minecraft {MINECRAFT_VERSION} worldgen data \
                 this build was made for"
            ));
        }
        numbers.push(scanned.numbers);
    }

    let token = |&(file, ordinal): &(u32, u32)| -> Result<&str, String> {
        numbers
            .get(file as usize)
            .and_then(|tokens| tokens.get(ordinal as usize))
            .map(|token| token.text)
            .ok_or_else(|| format!("{}: number token {ordinal} missing", FILES[file as usize]))
    };
    let bad = |text: &str| format!("number token {text:?} does not parse");

    let mut slots = Slots {
        f64: [0.0; F64_SLOTS],
        f32: [0.0; F32_SLOTS],
        i32: [0; I32_SLOTS],
    };
    for (slot, source) in slots.f64.iter_mut().zip(F64_SOURCES) {
        let text = token(source)?;
        *slot = text.parse().map_err(|_| bad(text))?;
    }
    for (slot, source) in slots.f32.iter_mut().zip(F32_SOURCES) {
        let text = token(source)?;
        // serde reads an `f32` field as `f64` and then narrows it.
        *slot = text.parse::<f64>().map_err(|_| bad(text))? as f32;
    }
    for (slot, source) in slots.i32.iter_mut().zip(I32_SOURCES) {
        let text = token(source)?;
        *slot = text.parse().map_err(|_| bad(text))?;
    }

    let mut noise_parameters = FxHashMap::default();
    for ((file, tokens), text) in FILES.iter().zip(&numbers).zip(&texts) {
        let Some(name) = file
            .strip_prefix("noise/")
            .and_then(|name| name.strip_suffix(".json"))
        else {
            continue;
        };
        let mut base_amplitude = 1.0;
        let mut base_octave = None;
        let mut octave_count = 1;
        let mut amplitude_modifiers = Vec::new();
        for token in tokens {
            match token.key {
                "base_amplitude" => base_amplitude = token.text.parse().map_err(|_| bad(token.text))?,
                "base_octave" => base_octave = Some(token.text.parse().map_err(|_| bad(token.text))?),
                "octave_count" => octave_count = token.text.parse().map_err(|_| bad(token.text))?,
                "amplitude_modifiers" => {
                    amplitude_modifiers.push(token.text.parse().map_err(|_| bad(token.text))?);
                }
                _ => return Err(format!("{file}: unexpected number under {:?}", token.key)),
            }
        }
        let base_octave = base_octave.ok_or_else(|| format!("{file}: no base_octave"))?;
        noise_parameters.insert(
            format!("minecraft:{name}"),
            NoiseParameters::new(
                base_amplitude,
                base_octave,
                octave_count,
                !normalize_disabled(text),
                amplitude_modifiers,
            ),
        );
    }

    Ok(Store {
        slots,
        noise_parameters,
    })
}

#[cfg(test)]
mod tests {
    use std::env;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process;

    use super::{FILES, WORKSPACE_DATA, install, load, scan};

    /// Copies the vanilla worldgen files to a fresh temporary folder.
    fn copy_data(name: &str) -> PathBuf {
        let dir = env::temp_dir().join(format!("steel-worldgen-{name}-{}", process::id()));
        let _ = fs::remove_dir_all(&dir);
        for file in FILES {
            let target = dir.join(file);
            fs::create_dir_all(target.parent().expect("file has a parent"))
                .expect("create temp dir");
            fs::copy(Path::new(WORKSPACE_DATA).join(file), &target).expect("copy worldgen file");
        }
        dir
    }

    #[test]
    fn loads_vanilla_data() {
        let dir = copy_data("vanilla");
        let result = load(&dir);
        let _ = fs::remove_dir_all(&dir);
        let store = result.expect("vanilla data loads");
        assert!(store.noise_parameters.contains_key("minecraft:temperature"));
    }

    #[test]
    fn rejects_changed_digit() {
        let dir = copy_data("changed");
        let file = FILES
            .iter()
            .find(|file| file.starts_with("noise/"))
            .expect("a noise file");
        let path = dir.join(file);
        let text = fs::read_to_string(&path).expect("read copy");
        let token = scan::scan(&text).expect("scan").numbers[0];
        let at = token.text.as_ptr() as usize - text.as_ptr() as usize + token.text.len() - 1;
        let mut bytes = text.into_bytes();
        bytes[at] = if bytes[at] == b'1' { b'2' } else { b'1' };
        fs::write(&path, bytes).expect("write copy");

        // `load`, not `install`: another test may have installed real data already.
        let result = load(&dir).map(drop);
        let _ = fs::remove_dir_all(&dir);
        let Err(err) = result else {
            panic!("changed data was accepted");
        };
        assert!(err.contains(file) && err.contains("26.3"), "{err}");
    }
}
