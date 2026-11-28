#![allow(
    dead_code,
    missing_docs,
    reason = "build-script modules include parser shapes and generated-code helpers"
)]

use std::{env, fs, io, path::Path, process::Command};

mod data;
mod density;
mod multi_noise;
mod noise_parameters;

const FMT: bool = cfg!(feature = "fmt");

/// With this feature the generated code reads datapack numbers from the
/// runtime store (`steel_worldgen::data`) instead of holding them as literals.
const EXTERNAL_DATA: bool = cfg!(feature = "external-worldgen-data");

const MULTI_NOISE: &str = "multi_noise";
const NOISE_PARAMETERS: &str = "noise_parameters";

/// Written by the steel-utils build script once it has unpacked the datapack.
const DATAPACK_VERSION_FILE: &str = "../steel-utils/build_assets/builtin_datapacks/minecraft/.version";

pub fn main() {
    println!("cargo:rerun-if-changed=build/");
    println!("cargo:rerun-if-changed=src/data/scan.rs");

    let manifest_dir = env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set");
    let generated_dir = if EXTERNAL_DATA {
        "src/generated_external"
    } else {
        "src/generated"
    };
    let out_dir = Path::new(&manifest_dir).join(generated_dir);
    fs::create_dir_all(&out_dir).expect("failed to create worldgen generated directory");

    if !datapack_is_current() {
        use_committed_datapack_source(&out_dir, generated_dir);
        // Generated from `build_assets/`, which is part of this repository.
        let path = out_dir.join(format!("vanilla_{MULTI_NOISE}.rs"));
        write_if_changed(&path, &multi_noise::build().to_string());
        return;
    }

    let datapack = data::Datapack::load();
    if EXTERNAL_DATA {
        data::install(&datapack);
    }

    let noise_parameters = noise_parameters::build(&datapack).to_string();
    let generated_files = [
        (multi_noise::build().to_string(), MULTI_NOISE),
        (noise_parameters.clone(), NOISE_PARAMETERS),
    ];

    for (content, file_name) in generated_files {
        let path = out_dir.join(format!("vanilla_{file_name}.rs"));
        write_if_changed(&path, &content);
    }

    if FMT && let Err(err) = format_generated_rust_files(&out_dir) {
        panic!("failed to rustfmt generated worldgen files: {err}");
    }

    let df = density::build(&datapack);
    let df_dir = out_dir.join("vanilla_density_functions");
    fs::create_dir_all(&df_dir).expect("failed to create generated density function directory");

    let df_files = [
        (df.overworld.to_string(), "overworld"),
        (df.nether.to_string(), "nether"),
        (df.end.to_string(), "end"),
        (df.index.to_string(), "mod"),
    ];
    for (content, name) in &df_files {
        write_if_changed(&df_dir.join(format!("{name}.rs")), content);
    }

    if FMT && let Err(err) = format_generated_rust_files(&df_dir) {
        panic!("failed to rustfmt generated density function files: {err}");
    }

    if EXTERNAL_DATA {
        let table = data::finish();
        let tables = data::tables_file(&datapack, &table).to_string();
        write_if_changed(&out_dir.join("data_tables.rs"), &tables);

        println!("cargo:rerun-if-env-changed=STEEL_WORLDGEN_SELFCHECK");
        if env::var("STEEL_WORLDGEN_SELFCHECK").is_ok_and(|value| value == "1") {
            let mut outputs = vec![(noise_parameters, "noise_parameters")];
            outputs.extend(df_files);
            self_check(&datapack, &outputs);
        }
    }
}

/// The Minecraft version in this crate's version (`...+mc26.2`).
fn target_mc_version() -> String {
    let version = env::var("CARGO_PKG_VERSION").expect("CARGO_PKG_VERSION not set");
    version
        .split_once("+mc")
        .map(|(_, mc)| mc.to_owned())
        .unwrap_or_else(|| panic!("CARGO_PKG_VERSION does not contain +mc suffix: {version}"))
}

/// Whether steel-utils has unpacked the datapack of the targeted version.
fn datapack_is_current() -> bool {
    fs::read_to_string(DATAPACK_VERSION_FILE)
        .is_ok_and(|version| version.trim() == target_mc_version())
}

/// Without the datapack, the files generated from it are used as they are:
/// the repository carries them so it builds without the server jar. Panics
/// when they are missing too.
fn use_committed_datapack_source(out_dir: &Path, generated_dir: &str) {
    let mut files = vec![
        out_dir.join(format!("vanilla_{NOISE_PARAMETERS}.rs")),
        out_dir.join("vanilla_density_functions/overworld.rs"),
        out_dir.join("vanilla_density_functions/nether.rs"),
        out_dir.join("vanilla_density_functions/end.rs"),
        out_dir.join("vanilla_density_functions/mod.rs"),
    ];
    if EXTERNAL_DATA {
        files.push(out_dir.join("data_tables.rs"));
    }
    if files.iter().any(|path| !path.is_file()) {
        let version = target_mc_version();
        panic!(
            "The Minecraft {version} datapack in steel-utils/build_assets is missing or outdated, \
             and the source generated from it (steel-worldgen/{generated_dir}) is missing too. \
             Either enable the `fetch-server-jar` feature, or set STEEL_SERVER_JAR to the path of \
             the {version} server jar (and optionally STEEL_SERVER_JAR_SHA1 to its SHA-1)."
        );
    }
    // Generate again once steel-utils unpacks a datapack.
    println!("cargo:rerun-if-changed=../steel-utils/build_assets");
}

fn write_if_changed(path: &Path, content: &str) {
    if fs::read_to_string(path).is_ok_and(|existing| existing == content) {
        return;
    }
    fs::write(path, content).expect("failed to write generated worldgen file");
}

/// Generates again from a copy of the datapack where every number is changed
/// (see [`data::perturb`]) and fails unless the code is identical outside
/// `data_tables.rs`. A difference means a datapack number reached the
/// generated code as a literal.
fn self_check(datapack: &data::Datapack, outputs: &[(String, &str)]) {
    let perturbed = data::perturb(datapack);
    data::install(&perturbed);
    let noise_parameters = noise_parameters::build(&perturbed).to_string();
    let df = density::build(&perturbed);
    let _ = data::finish();

    let again = [
        noise_parameters,
        df.overworld.to_string(),
        df.nether.to_string(),
        df.end.to_string(),
        df.index.to_string(),
    ];
    let mut failures = Vec::new();
    for ((first, name), second) in outputs.iter().zip(&again) {
        if first == second {
            continue;
        }
        let at = first
            .bytes()
            .zip(second.bytes())
            .position(|(a, b)| a != b)
            .unwrap_or_else(|| first.len().min(second.len()));
        failures.push(format!(
            "{name}: first difference at byte {at}\n  original:  {}\n  perturbed: {}",
            excerpt(first, at),
            excerpt(second, at)
        ));
    }
    assert!(
        failures.is_empty(),
        "worldgen self-check failed: generated code changes with the datapack numbers\n{}",
        failures.join("\n")
    );
    println!(
        "cargo:warning=worldgen self-check passed: {} generated files are identical outside data_tables.rs",
        outputs.len()
    );
}

/// Up to 120 bytes of `text` on each side of byte `at`.
fn excerpt(text: &str, at: usize) -> &str {
    let mut start = at.saturating_sub(120);
    while !text.is_char_boundary(start) {
        start -= 1;
    }
    let mut end = (at + 120).min(text.len());
    while !text.is_char_boundary(end) {
        end += 1;
    }
    &text[start..end]
}

fn format_generated_rust_files(dir: &Path) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.extension().is_none_or(|extension| extension != "rs") {
            continue;
        }

        let output = Command::new("rustfmt").arg(&path).output()?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(io::Error::other(format!(
                "rustfmt failed for {}: {stderr}",
                path.display()
            )));
        }
    }

    Ok(())
}
