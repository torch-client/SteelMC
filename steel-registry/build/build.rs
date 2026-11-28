#![expect(
    missing_docs,
    reason = "registry build-script helpers are internal code generation plumbing"
)]
#![expect(
    clippy::absolute_paths,
    clippy::float_cmp,
    clippy::items_after_statements,
    clippy::many_single_char_names,
    clippy::match_same_arms,
    clippy::match_wild_err_arm,
    clippy::nonminimal_bool,
    clippy::redundant_else,
    clippy::ref_option,
    clippy::similar_names,
    clippy::too_many_lines,
    clippy::trivially_copy_pass_by_ref,
    clippy::unnecessary_debug_formatting,
    clippy::unreadable_literal,
    clippy::unwrap_used,
    reason = "registry build scripts transform extracted vanilla data and favor direct generation code over pedantic reshaping"
)]

use std::{
    env, fs,
    path::{Path, PathBuf},
};

use proc_macro2::TokenStream;

#[path = "../../build/codegen.rs"]
mod codegen;
use codegen::write_tokens_if_changed;

/// Structure-processor codec types, shared by `structure::processors` and
/// `features` (inline `TemplateFeature` processors). Deserialize derives
/// live in `src/`, so build script and library use the same file.
#[expect(
    dead_code,
    reason = "imported processor data contains variants not emitted by current vanilla assets"
)]
#[path = "../src/structure/processor/data.rs"]
mod structure_processor_data;

mod attributes;
mod banner_patterns;
mod biomes;
mod block_entity_types;
mod block_transformers;
mod blocks;
mod carvers;
mod cat_variants;
mod chat_types;
mod chicken_variants;
mod cow_variants;
mod damage_types;
mod decorated_pot_patterns;
mod dialogs;
mod dimension_types;
mod entities;
mod entity_data;
mod features;
mod fluids;

mod cat_sound_variants;
mod chicken_sound_variants;
mod cow_sound_variants;
mod custom_stats;
mod frog_variants;
mod game_events;
mod game_rules;
mod instruments;
mod items;
mod jukebox_songs;
mod level_events;
mod map_decoration_types;
mod menu_types;
mod mob_effects;
mod packets;
mod painting_variants;
mod particle_types;
mod pig_sound_variants;
mod pig_variants;
mod poi_types;
mod position_source_types;
mod potions;
mod recipes;
mod sound_events;
mod sound_types;
mod structure;
mod suspicious_stew_effects;
mod timelines;
mod trim_materials;
mod trim_patterns;
mod villager_professions;
mod villager_types;
mod wolf_sound_variants;
mod wolf_variants;
mod world_clocks;
mod zombie_nautilus_variants;

mod enchantments;

mod advancements;
mod generator_functions;
mod shared_structs;
mod tags;

const ADVANCEMENTS: &str = "advancements";
const ATTRIBUTES: &str = "attributes";
const BLOCKS: &str = "blocks";
const BLOCK_TAGS: &str = "block_tags";
const ITEMS: &str = "items";
const ITEM_TAGS: &str = "item_tags";
const PACKETS: &str = "packets";
const BANNER_PATTERNS: &str = "banner_patterns";
const BIOMES: &str = "biomes";
const BIOME_TAGS: &str = "biome_tags";
const CHAT_TYPES: &str = "chat_types";
const TRIM_PATTERNS: &str = "trim_patterns";
const TRIM_MATERIALS: &str = "trim_materials";
const DECORATED_POT_PATTERNS: &str = "decorated_pot_patterns";
const WOLF_VARIANTS: &str = "wolf_variants";
const WOLF_SOUNDS: &str = "wolf_sound_variants";
const PIG_VARIANTS: &str = "pig_variants";
const PIG_SOUNDS: &str = "pig_sound_variants";
const CHICKEN_SOUNDS: &str = "chicken_sound_variants";
const CAT_SOUNDS: &str = "cat_sound_variants";
const COW_SOUNDS: &str = "cow_sound_variants";
const FROG_VARIANTS: &str = "frog_variants";
const CAT_VARIANTS: &str = "cat_variants";
const COW_VARIANTS: &str = "cow_variants";
const CHICKEN_VARIANTS: &str = "chicken_variants";
const PAINTING_VARIANTS: &str = "painting_variants";
const PARTICLE_TYPES: &str = "particle_types";
const POSITION_SOURCE_TYPES: &str = "position_source_types";
const VILLAGER_TYPES: &str = "villager_types";
const VILLAGER_PROFESSIONS: &str = "villager_professions";
const DIMENSIONS: &str = "dimension_types";
const DAMAGE_TYPES: &str = "damage_types";
const BLOCK_TRANSFORMERS: &str = "block_transformers";
const DAMAGE_TYPE_TAGS: &str = "damage_type_tags";
const BANNER_PATTERN_TAGS: &str = "banner_pattern_tags";
const ENTITY_TYPE_TAGS: &str = "entity_type_tags";
const INSTRUMENT_TAGS: &str = "instrument_tags";
const PAINTING_VARIANT_TAGS: &str = "painting_variant_tags";
const POI_TYPE_TAGS: &str = "poi_type_tags";
const JUKEBOX_SONGS: &str = "jukebox_songs";
const INSTRUMENTS: &str = "instruments";
const DIALOGS: &str = "dialogs";
const DIALOG_TAGS: &str = "dialog_tags";
const MENU_TYPES: &str = "menu_types";
const MOB_EFFECTS: &str = "mob_effects";
const MAP_DECORATION_TYPES: &str = "map_decoration_types";
const POTIONS: &str = "potions";
const POTION_TAGS: &str = "potion_tags";
const TIMELINES: &str = "timelines";
const TIMELINE_TAGS: &str = "timeline_tags";
const ZOMBIE_NAUTILUS_VARIANTS: &str = "zombie_nautilus_variants";
const RECIPES: &str = "recipes";
const VANILLA_ENTITIES: &str = "entities";
const ENTITY_DATA: &str = "entity_data";
const FLUIDS: &str = "fluids";
const FLUID_TAGS: &str = "fluid_tags";
const POI_TYPES: &str = "poi_types";

const ENCHANTMENT_TAGS: &str = "enchantment_tags";
const ENCHANTMENTS: &str = "enchantments";
const BLOCK_ENTITY_TYPES: &str = "block_entity_types";
const GAME_RULES: &str = "game_rules";
const GAME_EVENTS: &str = "game_events";
const LEVEL_EVENTS: &str = "level_events";
const SOUND_EVENTS: &str = "sound_events";
const SOUND_TYPES: &str = "sound_types";
const STRUCTURE_SETS: &str = "structure_sets";
const STRUCTURE_TAGS: &str = "structure_tags";
const STRUCTURES: &str = "structures";
const STRUCTURE_PROCESSORS: &str = "structure_processors";
const TEMPLATE_POOLS: &str = "template_pools";
const WORLD_CLOCKS: &str = "world_clocks";
const CARVERS: &str = "configured_carvers";
const BLOCK_STATE_PROVIDERS: &str = "block_state_providers";
const CONFIGURED_FEATURES: &str = "configured_features";
const PLACED_FEATURES: &str = "placed_features";
const CUSTOM_STATS: &str = "custom_stats";
const SUSPICIOUS_STEW_EFFECTS: &str = "suspicious_stew_effects";

/// The vanilla datapack the steel-utils build script unpacks from the server
/// jar, relative to this crate.
const DATAPACK_DIR: &str = "../steel-utils/build_assets/builtin_datapacks/minecraft";

/// With this feature the structure template files are not embedded (see
/// `structure_data`). The template pool file then differs, so it is written to
/// `src/generated_external/` and builds with and without the feature never
/// overwrite each other.
const EXTERNAL_STRUCTURES: bool = cfg!(feature = "external-structure-data");

/// A generator and the name of the file it writes, `vanilla_{name}.rs`.
type Build = (fn() -> TokenStream, &'static str);

/// Generators that read only the JSON files in `build_assets/`, which are part
/// of this repository. They always run.
const TRACKED_BUILDS: &[Build] = &[
    (attributes::build, ATTRIBUTES),
    (items::build, ITEMS),
    (packets::build, PACKETS),
    (particle_types::build, PARTICLE_TYPES),
    (position_source_types::build, POSITION_SOURCE_TYPES),
    (villager_types::build, VILLAGER_TYPES),
    (villager_professions::build, VILLAGER_PROFESSIONS),
    (menu_types::build, MENU_TYPES),
    (mob_effects::build, MOB_EFFECTS),
    (map_decoration_types::build, MAP_DECORATION_TYPES),
    (potions::build, POTIONS),
    (entities::build, VANILLA_ENTITIES),
    (entity_data::build, ENTITY_DATA),
    (fluids::build, FLUIDS),
    (block_entity_types::build, BLOCK_ENTITY_TYPES),
    (game_rules::build, GAME_RULES),
    (game_events::build, GAME_EVENTS),
    (level_events::build, LEVEL_EVENTS),
    (sound_events::build, SOUND_EVENTS),
    (sound_types::build, SOUND_TYPES),
    (poi_types::build, POI_TYPES),
    (custom_stats::build, CUSTOM_STATS),
    (suspicious_stew_effects::build, SUSPICIOUS_STEW_EFFECTS),
];

/// Generators that read the vanilla datapack. Without it their files are used
/// as they are (see `use_committed_datapack_source`). The template pools are
/// generated separately, because their file depends on `EXTERNAL_STRUCTURES`.
const DATAPACK_BUILDS: &[Build] = &[
    (blocks::build, BLOCKS),
    (tags::block, BLOCK_TAGS),
    (tags::item, ITEM_TAGS),
    (banner_patterns::build, BANNER_PATTERNS),
    (biomes::build, BIOMES),
    (tags::biome, BIOME_TAGS),
    (chat_types::build, CHAT_TYPES),
    (trim_patterns::build, TRIM_PATTERNS),
    (trim_materials::build, TRIM_MATERIALS),
    (decorated_pot_patterns::build, DECORATED_POT_PATTERNS),
    (wolf_variants::build, WOLF_VARIANTS),
    (wolf_sound_variants::build, WOLF_SOUNDS),
    (pig_variants::build, PIG_VARIANTS),
    (pig_sound_variants::build, PIG_SOUNDS),
    (chicken_sound_variants::build, CHICKEN_SOUNDS),
    (cat_sound_variants::build, CAT_SOUNDS),
    (cow_sound_variants::build, COW_SOUNDS),
    (frog_variants::build, FROG_VARIANTS),
    (cat_variants::build, CAT_VARIANTS),
    (cow_variants::build, COW_VARIANTS),
    (chicken_variants::build, CHICKEN_VARIANTS),
    (painting_variants::build, PAINTING_VARIANTS),
    (dimension_types::build, DIMENSIONS),
    (damage_types::build, DAMAGE_TYPES),
    (block_transformers::build, BLOCK_TRANSFORMERS),
    (tags::damage_type, DAMAGE_TYPE_TAGS),
    (jukebox_songs::build, JUKEBOX_SONGS),
    (instruments::build, INSTRUMENTS),
    (dialogs::build, DIALOGS),
    (tags::dialog, DIALOG_TAGS),
    (timelines::build, TIMELINES),
    (tags::timeline, TIMELINE_TAGS),
    (zombie_nautilus_variants::build, ZOMBIE_NAUTILUS_VARIANTS),
    (recipes::build, RECIPES),
    (tags::fluid, FLUID_TAGS),
    (world_clocks::build, WORLD_CLOCKS),
    (structure::structures, STRUCTURES),
    (structure::processors, STRUCTURE_PROCESSORS),
    (tags::structure, STRUCTURE_TAGS),
    (structure::sets, STRUCTURE_SETS),
    (tags::banner_pattern, BANNER_PATTERN_TAGS),
    (tags::entity_type, ENTITY_TYPE_TAGS),
    (tags::instrument, INSTRUMENT_TAGS),
    (tags::painting_variant, PAINTING_VARIANT_TAGS),
    (tags::poi_type, POI_TYPE_TAGS),
    (tags::potion, POTION_TAGS),
    (tags::enchantment, ENCHANTMENT_TAGS),
    (enchantments::build, ENCHANTMENTS),
    (carvers::build, CARVERS),
    (features::build_block_state_providers, BLOCK_STATE_PROVIDERS),
    (features::build_configured, CONFIGURED_FEATURES),
    (features::build_placed, PLACED_FEATURES),
    (advancements::build, ADVANCEMENTS),
];

pub fn main() {
    // Rerun build script when any file in the build/ directory changes
    println!("cargo:rerun-if-changed=build/");
    println!("cargo:rerun-if-changed=../build/codegen.rs");

    // Use CARGO_MANIFEST_DIR to get the absolute path to the crate directory
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set");

    let out_dir = Path::new(&manifest_dir).join("src/generated");

    // Create the generated directory if it doesn't exist
    if !out_dir.exists() {
        fs::create_dir(&out_dir).unwrap();
    }

    let template_pools_dir = if EXTERNAL_STRUCTURES {
        Path::new(&manifest_dir).join("src/generated_external")
    } else {
        out_dir.clone()
    };
    let template_pools_path = template_pools_dir.join(format!("vanilla_{TEMPLATE_POOLS}.rs"));

    // Track which files we're generating this run
    let mut generated_files: Vec<PathBuf> = Vec::new();

    for &(build, file_name) in TRACKED_BUILDS {
        let path = out_dir.join(format!("vanilla_{file_name}.rs"));
        write_tokens_if_changed(&path, build());
        generated_files.push(path);
    }

    let datapack_files: Vec<PathBuf> = DATAPACK_BUILDS
        .iter()
        .map(|(_, file_name)| out_dir.join(format!("vanilla_{file_name}.rs")))
        .chain([template_pools_path.clone()])
        .collect();
    if datapack_is_current() {
        for (&(build, _), path) in DATAPACK_BUILDS.iter().zip(&datapack_files) {
            write_tokens_if_changed(path, build());
        }
        fs::create_dir_all(&template_pools_dir).unwrap();
        write_tokens_if_changed(&template_pools_path, structure::template_pools());
    } else {
        use_committed_datapack_source(&datapack_files);
    }
    generated_files.extend(datapack_files);
    if EXTERNAL_STRUCTURES {
        // The template pool file of builds without the feature is theirs to keep.
        generated_files.push(out_dir.join(format!("vanilla_{TEMPLATE_POOLS}.rs")));
    }

    // Remove any stale files not generated this run
    if let Ok(entries) = fs::read_dir(&out_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !generated_files.contains(&path) {
                let _ = fs::remove_file(&path);
            }
        }
    }
}

/// The Minecraft version in this crate's version (`...+mc26.3`).
fn target_mc_version() -> String {
    let version = env::var("CARGO_PKG_VERSION").expect("CARGO_PKG_VERSION not set");
    version
        .split_once("+mc")
        .map(|(_, mc)| mc.to_owned())
        .unwrap_or_else(|| panic!("CARGO_PKG_VERSION does not contain +mc suffix: {version}"))
}

/// Whether steel-utils has unpacked the datapack of the targeted version.
fn datapack_is_current() -> bool {
    fs::read_to_string(format!("{DATAPACK_DIR}/.version"))
        .is_ok_and(|version| version.trim() == target_mc_version())
}

/// Without the datapack, the files generated from it are used as they are:
/// the repository carries them so it builds without the server jar. Panics
/// when they are missing too, or when the build would have to embed the
/// structure template files.
fn use_committed_datapack_source(files: &[PathBuf]) {
    let version = target_mc_version();
    assert!(
        EXTERNAL_STRUCTURES,
        "steel-registry embeds the vanilla structure template files unless its \
         `external-structure-data` feature is on, and the Minecraft {version} datapack in \
         steel-utils/build_assets is missing or outdated. Either enable the `fetch-server-jar` \
         feature, set STEEL_SERVER_JAR to the path of the {version} server jar, or enable \
         `external-structure-data`."
    );
    let missing: Vec<&PathBuf> = files.iter().filter(|path| !path.is_file()).collect();
    if let Some(first) = missing.first() {
        panic!(
            "The Minecraft {version} datapack in steel-utils/build_assets is missing or outdated, \
             and the source generated from it is missing too ({} files, such as {}). Either \
             enable the `fetch-server-jar` feature, or set STEEL_SERVER_JAR to the path of the \
             {version} server jar (and optionally STEEL_SERVER_JAR_SHA1 to its SHA-1).",
            missing.len(),
            first.display()
        );
    }
    // Generate again once steel-utils unpacks a datapack.
    println!("cargo:rerun-if-changed=../steel-utils/build_assets");
}
