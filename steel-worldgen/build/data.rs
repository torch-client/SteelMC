//! Datapack input files and, with `external-worldgen-data`, the literal table.
//!
//! [`Datapack`] holds every worldgen file the generators read, so the build
//! reads each file once and the self-check can feed the generators a modified
//! copy.
//!
//! With the feature on, [`install`] scans every file and maps each number
//! value to the first token that spells it. Codegen then asks for a slot
//! instead of writing a literal ([`f64_lit`] and friends); the slot records
//! `(file, token ordinal)` so the runtime store can read the value from the
//! same token. A value that no token spells (a number derived from data) fails
//! the build. With the feature off no table is installed and the same helpers
//! return the literals the generators always emitted.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::Path;

use proc_macro2::{Literal, TokenStream};
use quote::quote;
use rustc_hash::FxHashMap;

#[path = "../src/data/scan.rs"]
mod scan;

pub use scan::scan;

/// Worldgen folder of the vanilla datapack, relative to the crate.
pub const DATAPACK_BASE: &str = "../steel-utils/build_assets/builtin_datapacks/minecraft/worldgen";

/// Noise settings the generators read.
const NOISE_SETTINGS: [&str; 3] = ["overworld", "nether", "end"];

/// Keys whose numbers stay compiled (`NoiseSettings` constants). The
/// self-check leaves them unchanged.
const COMPILED_KEYS: [&str; 5] = ["height", "min_y", "size_horizontal", "size_vertical", "sea_level"];

const COMPILED_CELL_KEYS: [&str; 2] = ["cell_size_xz", "cell_size_y"];

/// The worldgen files read by the generators, keyed by their path relative to
/// the worldgen folder with `/` separators.
pub struct Datapack {
    files: BTreeMap<String, String>,
}

impl Datapack {
    /// Reads `density_function/**`, `noise/**`, `material_rule/**`,
    /// `material_condition/**` and the three noise settings.
    pub fn load() -> Self {
        let base = Path::new(DATAPACK_BASE);
        let mut files = BTreeMap::new();
        for dir in ["density_function", "noise", "material_rule", "material_condition"] {
            let path = base.join(dir);
            println!("cargo:rerun-if-changed={}", path.display());
            if path.is_dir() {
                collect_json_files(base, &path, &mut files);
            }
        }
        for name in NOISE_SETTINGS {
            let path = base.join(format!("noise_settings/{name}.json"));
            println!("cargo:rerun-if-changed={}", path.display());
            let content = fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("Failed to read {}: {e}", path.display()));
            files.insert(format!("noise_settings/{name}.json"), content);
        }
        Self { files }
    }

    /// The content of one file.
    pub fn get(&self, path: &str) -> &str {
        self.files
            .get(path)
            .unwrap_or_else(|| panic!("worldgen file {path} was not loaded"))
    }

    /// Files under `dir/`, as `(path below dir without .json, content)`.
    pub fn under<'a>(&'a self, dir: &'a str) -> impl Iterator<Item = (&'a str, &'a str)> + 'a {
        self.files.iter().filter_map(move |(path, content)| {
            let rest = path.strip_prefix(dir)?.strip_prefix('/')?;
            Some((rest.strip_suffix(".json")?, content.as_str()))
        })
    }

    fn paths(&self) -> impl Iterator<Item = &str> {
        self.files.keys().map(String::as_str)
    }
}

fn collect_json_files(base: &Path, dir: &Path, out: &mut BTreeMap<String, String>) {
    let entries =
        fs::read_dir(dir).unwrap_or_else(|e| panic!("Failed to read {}: {e}", dir.display()));
    for entry in entries {
        let path = entry.expect("Failed to read directory entry").path();
        if path.is_dir() {
            collect_json_files(base, &path, out);
        } else if path.extension().is_some_and(|ext| ext == "json") {
            println!("cargo:rerun-if-changed={}", path.display());
            let relative = path
                .strip_prefix(base)
                .expect("path not under base")
                .components()
                .map(|c| c.as_os_str().to_str().expect("Non-UTF8 path"))
                .collect::<Vec<_>>()
                .join("/");
            let content = fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("Failed to read {}: {e}", path.display()));
            out.insert(relative, content);
        }
    }
}

// ── Literal table ───────────────────────────────────────────────────────────

/// Value type of a slot. The runtime parses a token the same way for each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    /// `str::parse::<f64>`.
    F64,
    /// `str::parse::<f64>` then `as f32`, which is how serde fills `f32`.
    F32,
    /// `str::parse::<i32>`.
    I32,
}

impl Kind {
    const ALL: [Self; 3] = [Self::F64, Self::F32, Self::I32];

    const fn index(self) -> usize {
        match self {
            Self::F64 => 0,
            Self::F32 => 1,
            Self::I32 => 2,
        }
    }
}

/// A token position: index into the sorted file list, and ordinal of the
/// number token within that file.
type Source = (u32, u32);

/// Slots interned during one generation run.
pub struct LitTable {
    /// First token spelling each `(kind, bits)`.
    sources: FxHashMap<(Kind, u64), Source>,
    /// Slot index of each interned `(kind, bits)`.
    slot_of: FxHashMap<(Kind, u64), usize>,
    /// Source of each slot, per kind.
    slots: [Vec<Source>; 3],
    /// Digest of each file, in file-list order.
    digests: Vec<[u8; 32]>,
}

thread_local! {
    static TABLE: RefCell<Option<LitTable>> = const { RefCell::new(None) };
}

/// Scans every file of `datapack`, checks that serde and the std parsers read
/// each number token the same way, and installs the literal table. Panics
/// listing every token they disagree on.
pub fn install(datapack: &Datapack) {
    let mut sources = FxHashMap::default();
    let mut digests = Vec::new();
    let mut disagreements = Vec::new();
    for (file_index, path) in datapack.paths().enumerate() {
        let scanned = scan(datapack.get(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
        digests.push(scanned.digest);
        for (ordinal, token) in scanned.numbers.iter().enumerate() {
            let source = (file_index as u32, ordinal as u32);
            let Ok(value) = token.text.parse::<f64>() else {
                panic!("{path}: number token {:?} does not parse as f64", token.text);
            };
            match serde_json::from_str::<f64>(token.text) {
                Ok(serde) if serde.to_bits() == value.to_bits() => {}
                other => disagreements.push(format!(
                    "{path} token {ordinal} {:?}: std {value:?}, serde_json {other:?}",
                    token.text
                )),
            }
            sources.entry((Kind::F64, value.to_bits())).or_insert(source);
            sources
                .entry((Kind::F32, u64::from((value as f32).to_bits())))
                .or_insert(source);
            if let Ok(int) = token.text.parse::<i32>() {
                if serde_json::from_str::<i32>(token.text).ok() != Some(int) {
                    disagreements.push(format!(
                        "{path} token {ordinal} {:?}: std {int}, serde_json differs",
                        token.text
                    ));
                }
                sources
                    .entry((Kind::I32, u64::from(int as u32)))
                    .or_insert(source);
            }
        }
    }
    assert!(
        disagreements.is_empty(),
        "serde_json and the std parser read these worldgen numbers differently, so the \
         runtime store cannot reproduce them:\n{}",
        disagreements.join("\n")
    );
    TABLE.with(|table| {
        *table.borrow_mut() = Some(LitTable {
            sources,
            slot_of: FxHashMap::default(),
            slots: [Vec::new(), Vec::new(), Vec::new()],
            digests,
        });
    });
}

/// Removes and returns the installed table.
pub fn finish() -> LitTable {
    TABLE
        .with(|table| table.borrow_mut().take())
        .expect("literal table not installed")
}

/// Whether codegen emits slots instead of literals.
pub fn active() -> bool {
    TABLE.with(|table| table.borrow().is_some())
}

/// Slot index for a data value, or `None` when no table is installed.
fn slot(kind: Kind, bits: u64, shown: &dyn Fn() -> String) -> Option<usize> {
    TABLE.with(|table| {
        let mut table = table.borrow_mut();
        let table = table.as_mut()?;
        if let Some(&index) = table.slot_of.get(&(kind, bits)) {
            return Some(index);
        }
        let Some(&source) = table.sources.get(&(kind, bits)) else {
            panic!(
                "{kind:?} value {} is emitted into generated worldgen code but no number token \
                 in the datapack spells it. Derived values must be built from slots in the \
                 generated code, not written as literals.",
                shown()
            );
        };
        let list = &mut table.slots[kind.index()];
        list.push(source);
        table.slot_of.insert((kind, bits), list.len() - 1);
        Some(list.len() - 1)
    })
}

/// The first token spelling a value, if a table is installed and one does.
fn source(kind: Kind, bits: u64) -> Option<Source> {
    TABLE.with(|table| {
        table
            .borrow()
            .as_ref()
            .and_then(|table| table.sources.get(&(kind, bits)).copied())
    })
}

/// `#base.f64[i]` for a data value, or the unsuffixed literal.
pub fn f64_lit(base: &TokenStream, value: f64) -> TokenStream {
    match slot(Kind::F64, value.to_bits(), &|| format!("{value:?}")) {
        Some(index) => {
            let index = Literal::usize_unsuffixed(index);
            quote! { #base.f64[#index] }
        }
        None => {
            let lit = Literal::f64_unsuffixed(value);
            quote! { #lit }
        }
    }
}

/// `#base.f64[i]` for a data value, or the `f64`-suffixed literal.
pub fn f64_suffixed(base: &TokenStream, value: f64) -> TokenStream {
    if active() {
        f64_lit(base, value)
    } else {
        quote! { #value }
    }
}

/// `#base.f32[i]` for a data value, or the unsuffixed literal.
pub fn f32_lit(base: &TokenStream, value: f32) -> TokenStream {
    match slot(Kind::F32, u64::from(value.to_bits()), &|| format!("{value:?}")) {
        Some(index) => {
            let index = Literal::usize_unsuffixed(index);
            quote! { #base.f32[#index] }
        }
        None => {
            let lit = Literal::f32_unsuffixed(value);
            quote! { #lit }
        }
    }
}

/// `#base.i32[i]` for a data value, or the `i32`-suffixed literal.
pub fn i32_lit(base: &TokenStream, value: i32) -> TokenStream {
    match slot(Kind::I32, u64::from(value as u32), &|| value.to_string()) {
        Some(index) => {
            let index = Literal::usize_unsuffixed(index);
            quote! { #base.i32[#index] }
        }
        None => quote! { #value },
    }
}

pub fn f32_suffixed(base: &TokenStream, value: f32) -> TokenStream {
    if active() {
        f32_lit(base, value)
    } else {
        quote! { #value }
    }
}

pub fn i32_as_f64_suffixed(base: &TokenStream, value: i32) -> TokenStream {
    match slot(Kind::I32, u64::from(value as u32), &|| value.to_string()) {
        Some(index) => {
            let index = Literal::usize_unsuffixed(index);
            quote! { f64::from(#base.i32[#index]) }
        }
        None => {
            let lit = Literal::f64_suffixed(f64::from(value));
            quote! { #lit }
        }
    }
}

pub fn i32_as_f32_suffixed(base: &TokenStream, value: i32) -> TokenStream {
    match slot(Kind::I32, u64::from(value as u32), &|| value.to_string()) {
        Some(index) => {
            let index = Literal::usize_unsuffixed(index);
            quote! { (#base.i32[#index] as f32) }
        }
        None => {
            let lit = Literal::f32_suffixed(value as f32);
            quote! { #lit }
        }
    }
}

/// Hashes an `f64` data value for structural fingerprints. With a table
/// installed the token position is hashed instead of the bits, so the order
/// fingerprints induce does not depend on the values themselves.
pub fn hash_f64(value: f64, h: &mut impl Hasher) {
    match source(Kind::F64, value.to_bits()) {
        Some(source) => source.hash(h),
        None => value.to_bits().hash(h),
    }
}

/// `i32` counterpart of [`hash_f64`].
pub fn hash_i32(value: i32, h: &mut impl Hasher) {
    match source(Kind::I32, u64::from(value as u32)) {
        Some(source) => source.hash(h),
        None => value.hash(h),
    }
}

/// The generated `data_tables.rs`: file list, digests and slot sources.
pub fn tables_file(datapack: &Datapack, table: &LitTable) -> TokenStream {
    let files: Vec<&str> = datapack.paths().collect();
    let digests = table.digests.iter().map(|digest| quote! { [#(#digest),*] });
    let [f64_sources, f32_sources, i32_sources] = Kind::ALL.map(|kind| {
        let entries = table.slots[kind.index()]
            .iter()
            .map(|&(file, ordinal)| quote! { (#file, #ordinal) });
        quote! { &[#(#entries),*] }
    });
    let [f64_count, f32_count, i32_count] =
        Kind::ALL.map(|kind| Literal::usize_unsuffixed(table.slots[kind.index()].len()));
    quote! {
        //! Generated by the steel-worldgen build script. Do not edit.

        /// Number of `f64` slots.
        pub const F64_SLOTS: usize = #f64_count;
        /// Number of `f32` slots.
        pub const F32_SLOTS: usize = #f32_count;
        /// Number of `i32` slots.
        pub const I32_SLOTS: usize = #i32_count;

        /// Files read by `install`, relative to the worldgen folder.
        pub const FILES: &[&str] = &[#(#files),*];

        /// SHA-256 of each file in `FILES` with whitespace outside strings removed.
        pub(super) const DIGESTS: &[[u8; 32]] = &[#(#digests),*];

        /// `(file index, number token ordinal)` of each `f64` slot.
        pub(super) const F64_SOURCES: &[(u32, u32)] = #f64_sources;
        /// `(file index, number token ordinal)` of each `f32` slot.
        pub(super) const F32_SOURCES: &[(u32, u32)] = #f32_sources;
        /// `(file index, number token ordinal)` of each `i32` slot.
        pub(super) const I32_SOURCES: &[(u32, u32)] = #i32_sources;
    }
}

// ── Self-check ──────────────────────────────────────────────────────────────

/// A copy of `datapack` with every number token changed, except zeros and the
/// keys in [`COMPILED_KEYS`].
///
/// Each value is doubled. That keeps signs, order, and which tokens are
/// equal, so the generated structure stays the same while every slot value
/// changes. Any number that reaches the generated code outside the slot tables
/// then shows up as a difference. Values whose double overflows (vanilla uses
/// `Double.MAX_VALUE` as an open threshold) become `1e308`, which keeps their
/// order and is read the same way by serde and the std parser.
pub fn perturb(datapack: &Datapack) -> Datapack {
    let mut files = BTreeMap::new();
    for (path, content) in &datapack.files {
        let compiled_keys = path.starts_with("noise_settings/");
        let scanned = scan(content).unwrap_or_else(|e| panic!("{path}: {e}"));
        let mut out = String::with_capacity(content.len());
        let mut last = 0;
        for token in &scanned.numbers {
            let start = token.text.as_ptr() as usize - content.as_ptr() as usize;
            out.push_str(&content[last..start]);
            if (compiled_keys && COMPILED_KEYS.contains(&token.key))
                || COMPILED_CELL_KEYS.contains(&token.key)
            {
                out.push_str(token.text);
            } else {
                out.push_str(&perturb_number(token.text));
            }
            last = start + token.text.len();
        }
        out.push_str(&content[last..]);
        files.insert(path.clone(), out);
    }
    Datapack { files }
}

fn perturb_number(text: &str) -> String {
    if let Ok(int) = text.parse::<i64>() {
        return int.checked_mul(2).unwrap_or(int / 2).to_string();
    }
    let value: f64 = text.parse().expect("number token");
    let doubled = value * 2.0;
    let changed = if doubled.is_finite() {
        doubled
    } else {
        1e308_f64.copysign(value)
    };
    let mut out = String::new();
    let _ = write!(out, "{changed:?}");
    out
}
