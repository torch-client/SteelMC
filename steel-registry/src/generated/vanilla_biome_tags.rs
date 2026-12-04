use crate :: biome :: BiomeRegistry ;
use crate :: TaggedRegistryExt ;
use steel_utils :: Identifier ;
static ALLOWS_SURFACE_SLIME_SPAWNS_TAG_LIST : & [& str ] = & ["swamp" ,
"mangrove_swamp" ] ;
static ALLOWS_TROPICAL_FISH_SPAWNS_AT_ANY_HEIGHT_TAG_LIST : & [& str ] = & ["lush_caves" ] ;
static HAS_STRUCTURE_ABANDONED_CAMP_BAMBOO_JUNGLE_TAG_LIST : & [& str ] = & ["bamboo_jungle" ] ;
static HAS_STRUCTURE_ABANDONED_CAMP_BIRCH_FOREST_TAG_LIST : & [& str ] = & ["birch_forest" ] ;
static HAS_STRUCTURE_ABANDONED_CAMP_CHERRY_GROVE_TAG_LIST : & [& str ] = & ["cherry_grove" ] ;
static HAS_STRUCTURE_ABANDONED_CAMP_DAPPLED_FOREST_TAG_LIST : & [& str ] = & ["dappled_forest" ] ;
static HAS_STRUCTURE_ABANDONED_CAMP_FLOWER_FOREST_TAG_LIST : & [& str ] = & ["flower_forest" ] ;
static HAS_STRUCTURE_ABANDONED_CAMP_FOREST_TAG_LIST : & [& str ] = & ["forest" ] ;
static HAS_STRUCTURE_ABANDONED_CAMP_MEADOW_TAG_LIST : & [& str ] = & ["meadow" ] ;
static HAS_STRUCTURE_ABANDONED_CAMP_OLD_GROWTH_BIRCH_FOREST_TAG_LIST : & [& str ] = & ["old_growth_birch_forest" ] ;
static HAS_STRUCTURE_ABANDONED_CAMP_OLD_GROWTH_PINE_TAIGA_TAG_LIST : & [& str ] = & ["old_growth_pine_taiga" ] ;
static HAS_STRUCTURE_ABANDONED_CAMP_OLD_GROWTH_SPRUCE_TAIGA_TAG_LIST : & [& str ] = & ["old_growth_spruce_taiga" ] ;
static HAS_STRUCTURE_ABANDONED_CAMP_PALE_GARDEN_TAG_LIST : & [& str ] = & ["pale_garden" ] ;
static HAS_STRUCTURE_ABANDONED_CAMP_SAVANNA_TAG_LIST : & [& str ] = & ["savanna" ] ;
static HAS_STRUCTURE_ABANDONED_CAMP_SNOWY_TAIGA_TAG_LIST : & [& str ] = & ["snowy_taiga" ] ;
static HAS_STRUCTURE_ABANDONED_CAMP_SPARSE_JUNGLE_TAG_LIST : & [& str ] = & ["sparse_jungle" ] ;
static HAS_STRUCTURE_ABANDONED_CAMP_SWAMP_TAG_LIST : & [& str ] = & ["swamp" ] ;
static HAS_STRUCTURE_ABANDONED_CAMP_TAIGA_TAG_LIST : & [& str ] = & ["taiga" ] ;
static HAS_STRUCTURE_ABANDONED_CAMP_WINDSWEPT_FOREST_TAG_LIST : & [& str ] = & ["windswept_forest" ] ;
static HAS_STRUCTURE_ABANDONED_CAMP_WOODED_BADLANDS_TAG_LIST : & [& str ] = & ["wooded_badlands" ] ;
static HAS_STRUCTURE_ANCIENT_CITY_TAG_LIST : & [& str ] = & ["deep_dark" ] ;
static HAS_STRUCTURE_BASTION_REMNANT_TAG_LIST : & [& str ] = & ["crimson_forest" ,
"nether_wastes" ,
"soul_sand_valley" ,
"warped_forest" ] ;
static HAS_STRUCTURE_BURIED_TREASURE_TAG_LIST : & [& str ] = & ["beach" ,
"snowy_beach" ] ;
static HAS_STRUCTURE_DESERT_PYRAMID_TAG_LIST : & [& str ] = & ["desert" ] ;
static HAS_STRUCTURE_END_CITY_TAG_LIST : & [& str ] = & ["end_highlands" ,
"end_midlands" ] ;
static HAS_STRUCTURE_IGLOO_TAG_LIST : & [& str ] = & ["snowy_taiga" ,
"snowy_plains" ,
"snowy_slopes" ] ;
static HAS_STRUCTURE_JUNGLE_TEMPLE_TAG_LIST : & [& str ] = & ["bamboo_jungle" ,
"jungle" ] ;
static HAS_STRUCTURE_MINESHAFT_TAG_LIST : & [& str ] = & ["deep_frozen_ocean" ,
"deep_cold_ocean" ,
"deep_ocean" ,
"deep_lukewarm_ocean" ,
"frozen_ocean" ,
"ocean" ,
"cold_ocean" ,
"lukewarm_ocean" ,
"warm_ocean" ,
"river" ,
"frozen_river" ,
"beach" ,
"snowy_beach" ,
"meadow" ,
"frozen_peaks" ,
"jagged_peaks" ,
"stony_peaks" ,
"snowy_slopes" ,
"cherry_grove" ,
"windswept_hills" ,
"windswept_forest" ,
"windswept_gravelly_hills" ,
"taiga" ,
"snowy_taiga" ,
"old_growth_pine_taiga" ,
"old_growth_spruce_taiga" ,
"bamboo_jungle" ,
"jungle" ,
"sparse_jungle" ,
"forest" ,
"flower_forest" ,
"birch_forest" ,
"old_growth_birch_forest" ,
"dappled_forest" ,
"dark_forest" ,
"pale_garden" ,
"grove" ,
"stony_shore" ,
"mushroom_fields" ,
"ice_spikes" ,
"windswept_savanna" ,
"desert" ,
"savanna" ,
"snowy_plains" ,
"plains" ,
"sunflower_plains" ,
"swamp" ,
"mangrove_swamp" ,
"savanna_plateau" ,
"dripstone_caves" ,
"lush_caves" ,
"sulfur_caves" ] ;
static HAS_STRUCTURE_MINESHAFT_MESA_TAG_LIST : & [& str ] = & ["badlands" ,
"eroded_badlands" ,
"wooded_badlands" ] ;
static HAS_STRUCTURE_NETHER_FORTRESS_TAG_LIST : & [& str ] = & ["nether_wastes" ,
"soul_sand_valley" ,
"crimson_forest" ,
"warped_forest" ,
"basalt_deltas" ] ;
static HAS_STRUCTURE_NETHER_FOSSIL_TAG_LIST : & [& str ] = & ["soul_sand_valley" ] ;
static HAS_STRUCTURE_OCEAN_MONUMENT_TAG_LIST : & [& str ] = & ["deep_frozen_ocean" ,
"deep_cold_ocean" ,
"deep_ocean" ,
"deep_lukewarm_ocean" ] ;
static HAS_STRUCTURE_OCEAN_RUIN_COLD_TAG_LIST : & [& str ] = & ["frozen_ocean" ,
"cold_ocean" ,
"ocean" ,
"deep_frozen_ocean" ,
"deep_cold_ocean" ,
"deep_ocean" ] ;
static HAS_STRUCTURE_OCEAN_RUIN_WARM_TAG_LIST : & [& str ] = & ["lukewarm_ocean" ,
"warm_ocean" ,
"deep_lukewarm_ocean" ] ;
static HAS_STRUCTURE_PILLAGER_OUTPOST_TAG_LIST : & [& str ] = & ["desert" ,
"plains" ,
"savanna" ,
"snowy_plains" ,
"taiga" ,
"meadow" ,
"frozen_peaks" ,
"jagged_peaks" ,
"stony_peaks" ,
"snowy_slopes" ,
"cherry_grove" ,
"grove" ] ;
static HAS_STRUCTURE_RUINED_PORTAL_DESERT_TAG_LIST : & [& str ] = & ["desert" ] ;
static HAS_STRUCTURE_RUINED_PORTAL_JUNGLE_TAG_LIST : & [& str ] = & ["bamboo_jungle" ,
"jungle" ,
"sparse_jungle" ] ;
static HAS_STRUCTURE_RUINED_PORTAL_MOUNTAIN_TAG_LIST : & [& str ] = & ["badlands" ,
"eroded_badlands" ,
"wooded_badlands" ,
"windswept_hills" ,
"windswept_forest" ,
"windswept_gravelly_hills" ,
"savanna_plateau" ,
"windswept_savanna" ,
"stony_shore" ,
"meadow" ,
"frozen_peaks" ,
"jagged_peaks" ,
"stony_peaks" ,
"snowy_slopes" ,
"cherry_grove" ] ;
static HAS_STRUCTURE_RUINED_PORTAL_NETHER_TAG_LIST : & [& str ] = & ["nether_wastes" ,
"soul_sand_valley" ,
"crimson_forest" ,
"warped_forest" ,
"basalt_deltas" ] ;
static HAS_STRUCTURE_RUINED_PORTAL_OCEAN_TAG_LIST : & [& str ] = & ["deep_frozen_ocean" ,
"deep_cold_ocean" ,
"deep_ocean" ,
"deep_lukewarm_ocean" ,
"frozen_ocean" ,
"ocean" ,
"cold_ocean" ,
"lukewarm_ocean" ,
"warm_ocean" ] ;
static HAS_STRUCTURE_RUINED_PORTAL_STANDARD_TAG_LIST : & [& str ] = & ["beach" ,
"snowy_beach" ,
"river" ,
"frozen_river" ,
"taiga" ,
"snowy_taiga" ,
"old_growth_pine_taiga" ,
"old_growth_spruce_taiga" ,
"forest" ,
"flower_forest" ,
"birch_forest" ,
"old_growth_birch_forest" ,
"dappled_forest" ,
"dark_forest" ,
"pale_garden" ,
"grove" ,
"mushroom_fields" ,
"ice_spikes" ,
"dripstone_caves" ,
"lush_caves" ,
"sulfur_caves" ,
"savanna" ,
"snowy_plains" ,
"plains" ,
"sunflower_plains" ] ;
static HAS_STRUCTURE_RUINED_PORTAL_SWAMP_TAG_LIST : & [& str ] = & ["swamp" ,
"mangrove_swamp" ] ;
static HAS_STRUCTURE_SHIPWRECK_TAG_LIST : & [& str ] = & ["deep_frozen_ocean" ,
"deep_cold_ocean" ,
"deep_ocean" ,
"deep_lukewarm_ocean" ,
"frozen_ocean" ,
"ocean" ,
"cold_ocean" ,
"lukewarm_ocean" ,
"warm_ocean" ] ;
static HAS_STRUCTURE_SHIPWRECK_BEACHED_TAG_LIST : & [& str ] = & ["beach" ,
"snowy_beach" ] ;
static HAS_STRUCTURE_STRONGHOLD_TAG_LIST : & [& str ] = & ["mushroom_fields" ,
"deep_frozen_ocean" ,
"frozen_ocean" ,
"deep_cold_ocean" ,
"cold_ocean" ,
"deep_ocean" ,
"ocean" ,
"deep_lukewarm_ocean" ,
"lukewarm_ocean" ,
"warm_ocean" ,
"stony_shore" ,
"swamp" ,
"mangrove_swamp" ,
"snowy_slopes" ,
"snowy_plains" ,
"snowy_beach" ,
"windswept_gravelly_hills" ,
"grove" ,
"windswept_hills" ,
"snowy_taiga" ,
"windswept_forest" ,
"taiga" ,
"plains" ,
"meadow" ,
"beach" ,
"forest" ,
"old_growth_spruce_taiga" ,
"flower_forest" ,
"birch_forest" ,
"dark_forest" ,
"pale_garden" ,
"savanna_plateau" ,
"savanna" ,
"jungle" ,
"badlands" ,
"desert" ,
"wooded_badlands" ,
"jagged_peaks" ,
"stony_peaks" ,
"frozen_river" ,
"river" ,
"ice_spikes" ,
"dappled_forest" ,
"old_growth_pine_taiga" ,
"sunflower_plains" ,
"old_growth_birch_forest" ,
"sparse_jungle" ,
"bamboo_jungle" ,
"eroded_badlands" ,
"windswept_savanna" ,
"cherry_grove" ,
"frozen_peaks" ,
"dripstone_caves" ,
"lush_caves" ,
"sulfur_caves" ,
"deep_dark" ] ;
static HAS_STRUCTURE_SWAMP_HUT_TAG_LIST : & [& str ] = & ["swamp" ] ;
static HAS_STRUCTURE_TRAIL_RUINS_TAG_LIST : & [& str ] = & ["taiga" ,
"snowy_taiga" ,
"old_growth_pine_taiga" ,
"old_growth_spruce_taiga" ,
"old_growth_birch_forest" ,
"jungle" ] ;
static HAS_STRUCTURE_TRIAL_CHAMBERS_TAG_LIST : & [& str ] = & ["mushroom_fields" ,
"deep_frozen_ocean" ,
"frozen_ocean" ,
"deep_cold_ocean" ,
"cold_ocean" ,
"deep_ocean" ,
"ocean" ,
"deep_lukewarm_ocean" ,
"lukewarm_ocean" ,
"warm_ocean" ,
"stony_shore" ,
"swamp" ,
"mangrove_swamp" ,
"snowy_slopes" ,
"snowy_plains" ,
"snowy_beach" ,
"windswept_gravelly_hills" ,
"grove" ,
"windswept_hills" ,
"snowy_taiga" ,
"windswept_forest" ,
"taiga" ,
"plains" ,
"meadow" ,
"beach" ,
"forest" ,
"old_growth_spruce_taiga" ,
"flower_forest" ,
"birch_forest" ,
"dark_forest" ,
"pale_garden" ,
"savanna_plateau" ,
"savanna" ,
"jungle" ,
"badlands" ,
"desert" ,
"wooded_badlands" ,
"jagged_peaks" ,
"stony_peaks" ,
"frozen_river" ,
"river" ,
"ice_spikes" ,
"dappled_forest" ,
"old_growth_pine_taiga" ,
"sunflower_plains" ,
"old_growth_birch_forest" ,
"sparse_jungle" ,
"bamboo_jungle" ,
"eroded_badlands" ,
"windswept_savanna" ,
"cherry_grove" ,
"frozen_peaks" ,
"dripstone_caves" ,
"lush_caves" ,
"sulfur_caves" ] ;
static HAS_STRUCTURE_VILLAGE_DESERT_TAG_LIST : & [& str ] = & ["desert" ] ;
static HAS_STRUCTURE_VILLAGE_PLAINS_TAG_LIST : & [& str ] = & ["plains" ,
"meadow" ] ;
static HAS_STRUCTURE_VILLAGE_SAVANNA_TAG_LIST : & [& str ] = & ["savanna" ] ;
static HAS_STRUCTURE_VILLAGE_SNOWY_TAG_LIST : & [& str ] = & ["snowy_plains" ] ;
static HAS_STRUCTURE_VILLAGE_TAIGA_TAG_LIST : & [& str ] = & ["taiga" ] ;
static HAS_STRUCTURE_WOODLAND_MANSION_TAG_LIST : & [& str ] = & ["dark_forest" ,
"pale_garden" ] ;
static IS_BADLANDS_TAG_LIST : & [& str ] = & ["badlands" ,
"eroded_badlands" ,
"wooded_badlands" ] ;
static IS_BEACH_TAG_LIST : & [& str ] = & ["beach" ,
"snowy_beach" ] ;
static IS_DEEP_OCEAN_TAG_LIST : & [& str ] = & ["deep_frozen_ocean" ,
"deep_cold_ocean" ,
"deep_ocean" ,
"deep_lukewarm_ocean" ] ;
static IS_END_TAG_LIST : & [& str ] = & ["the_end" ,
"end_highlands" ,
"end_midlands" ,
"small_end_islands" ,
"end_barrens" ] ;
static IS_FOREST_TAG_LIST : & [& str ] = & ["forest" ,
"flower_forest" ,
"birch_forest" ,
"old_growth_birch_forest" ,
"dappled_forest" ,
"dark_forest" ,
"pale_garden" ,
"grove" ] ;
static IS_HILL_TAG_LIST : & [& str ] = & ["windswept_hills" ,
"windswept_forest" ,
"windswept_gravelly_hills" ] ;
static IS_JUNGLE_TAG_LIST : & [& str ] = & ["bamboo_jungle" ,
"jungle" ,
"sparse_jungle" ] ;
static IS_MOUNTAIN_TAG_LIST : & [& str ] = & ["meadow" ,
"frozen_peaks" ,
"jagged_peaks" ,
"stony_peaks" ,
"snowy_slopes" ,
"cherry_grove" ] ;
static IS_NETHER_TAG_LIST : & [& str ] = & ["nether_wastes" ,
"soul_sand_valley" ,
"crimson_forest" ,
"warped_forest" ,
"basalt_deltas" ] ;
static IS_OCEAN_TAG_LIST : & [& str ] = & ["deep_frozen_ocean" ,
"deep_cold_ocean" ,
"deep_ocean" ,
"deep_lukewarm_ocean" ,
"frozen_ocean" ,
"ocean" ,
"cold_ocean" ,
"lukewarm_ocean" ,
"warm_ocean" ] ;
static IS_OVERWORLD_TAG_LIST : & [& str ] = & ["mushroom_fields" ,
"deep_frozen_ocean" ,
"frozen_ocean" ,
"deep_cold_ocean" ,
"cold_ocean" ,
"deep_ocean" ,
"ocean" ,
"deep_lukewarm_ocean" ,
"lukewarm_ocean" ,
"warm_ocean" ,
"stony_shore" ,
"swamp" ,
"mangrove_swamp" ,
"snowy_slopes" ,
"snowy_plains" ,
"snowy_beach" ,
"windswept_gravelly_hills" ,
"grove" ,
"windswept_hills" ,
"snowy_taiga" ,
"windswept_forest" ,
"taiga" ,
"plains" ,
"meadow" ,
"beach" ,
"forest" ,
"old_growth_spruce_taiga" ,
"flower_forest" ,
"birch_forest" ,
"dark_forest" ,
"pale_garden" ,
"savanna_plateau" ,
"savanna" ,
"jungle" ,
"badlands" ,
"desert" ,
"wooded_badlands" ,
"jagged_peaks" ,
"stony_peaks" ,
"frozen_river" ,
"river" ,
"ice_spikes" ,
"dappled_forest" ,
"old_growth_pine_taiga" ,
"sunflower_plains" ,
"old_growth_birch_forest" ,
"sparse_jungle" ,
"bamboo_jungle" ,
"eroded_badlands" ,
"windswept_savanna" ,
"cherry_grove" ,
"frozen_peaks" ,
"dripstone_caves" ,
"lush_caves" ,
"sulfur_caves" ,
"deep_dark" ] ;
static IS_RIVER_TAG_LIST : & [& str ] = & ["river" ,
"frozen_river" ] ;
static IS_SAVANNA_TAG_LIST : & [& str ] = & ["savanna" ,
"savanna_plateau" ,
"windswept_savanna" ] ;
static IS_TAIGA_TAG_LIST : & [& str ] = & ["taiga" ,
"snowy_taiga" ,
"old_growth_pine_taiga" ,
"old_growth_spruce_taiga" ] ;
static MINESHAFT_BLOCKING_TAG_LIST : & [& str ] = & ["deep_dark" ] ;
static MORE_FREQUENT_DROWNED_SPAWNS_TAG_LIST : & [& str ] = & ["river" ,
"frozen_river" ] ;
static POLAR_BEARS_SPAWN_ON_ALTERNATE_BLOCKS_TAG_LIST : & [& str ] = & ["frozen_ocean" ,
"deep_frozen_ocean" ] ;
static PRODUCES_CORALS_FROM_BONEMEAL_TAG_LIST : & [& str ] = & ["warm_ocean" ] ;
static REDUCE_WATER_AMBIENT_SPAWNS_TAG_LIST : & [& str ] = & ["river" ,
"frozen_river" ] ;
static REQUIRED_OCEAN_MONUMENT_SURROUNDING_TAG_LIST : & [& str ] = & ["deep_frozen_ocean" ,
"deep_cold_ocean" ,
"deep_ocean" ,
"deep_lukewarm_ocean" ,
"frozen_ocean" ,
"ocean" ,
"cold_ocean" ,
"lukewarm_ocean" ,
"warm_ocean" ,
"river" ,
"frozen_river" ] ;
static SPAWNS_COLD_VARIANT_FARM_ANIMALS_TAG_LIST : & [& str ] = & ["snowy_plains" ,
"ice_spikes" ,
"frozen_peaks" ,
"jagged_peaks" ,
"snowy_slopes" ,
"frozen_ocean" ,
"deep_frozen_ocean" ,
"grove" ,
"deep_dark" ,
"frozen_river" ,
"snowy_taiga" ,
"snowy_beach" ,
"the_end" ,
"end_highlands" ,
"end_midlands" ,
"small_end_islands" ,
"end_barrens" ,
"cold_ocean" ,
"deep_cold_ocean" ,
"old_growth_pine_taiga" ,
"old_growth_spruce_taiga" ,
"taiga" ,
"windswept_forest" ,
"windswept_gravelly_hills" ,
"windswept_hills" ,
"stony_peaks" ,
"dappled_forest" ] ;
static SPAWNS_COLD_VARIANT_FROGS_TAG_LIST : & [& str ] = & ["snowy_plains" ,
"ice_spikes" ,
"frozen_peaks" ,
"jagged_peaks" ,
"snowy_slopes" ,
"frozen_ocean" ,
"deep_frozen_ocean" ,
"grove" ,
"deep_dark" ,
"frozen_river" ,
"snowy_taiga" ,
"snowy_beach" ,
"the_end" ,
"end_highlands" ,
"end_midlands" ,
"small_end_islands" ,
"end_barrens" ] ;
static SPAWNS_CORAL_VARIANT_ZOMBIE_NAUTILUS_TAG_LIST : & [& str ] = & ["warm_ocean" ] ;
static SPAWNS_GOLD_RABBITS_TAG_LIST : & [& str ] = & ["desert" ] ;
static SPAWNS_SNOW_FOXES_TAG_LIST : & [& str ] = & ["snowy_plains" ,
"ice_spikes" ,
"frozen_ocean" ,
"snowy_taiga" ,
"frozen_river" ,
"snowy_beach" ,
"frozen_peaks" ,
"jagged_peaks" ,
"snowy_slopes" ,
"grove" ] ;
static SPAWNS_WARM_VARIANT_FARM_ANIMALS_TAG_LIST : & [& str ] = & ["desert" ,
"warm_ocean" ,
"bamboo_jungle" ,
"jungle" ,
"sparse_jungle" ,
"savanna" ,
"savanna_plateau" ,
"windswept_savanna" ,
"nether_wastes" ,
"soul_sand_valley" ,
"crimson_forest" ,
"warped_forest" ,
"basalt_deltas" ,
"badlands" ,
"eroded_badlands" ,
"wooded_badlands" ,
"mangrove_swamp" ,
"deep_lukewarm_ocean" ,
"lukewarm_ocean" ] ;
static SPAWNS_WARM_VARIANT_FROGS_TAG_LIST : & [& str ] = & ["desert" ,
"warm_ocean" ,
"bamboo_jungle" ,
"jungle" ,
"sparse_jungle" ,
"savanna" ,
"savanna_plateau" ,
"windswept_savanna" ,
"nether_wastes" ,
"soul_sand_valley" ,
"crimson_forest" ,
"warped_forest" ,
"basalt_deltas" ,
"badlands" ,
"eroded_badlands" ,
"wooded_badlands" ,
"mangrove_swamp" ] ;
static SPAWNS_WHITE_RABBITS_TAG_LIST : & [& str ] = & ["snowy_plains" ,
"ice_spikes" ,
"frozen_ocean" ,
"snowy_taiga" ,
"frozen_river" ,
"snowy_beach" ,
"frozen_peaks" ,
"jagged_peaks" ,
"snowy_slopes" ,
"grove" ] ;
static STRONGHOLD_BIASED_TO_TAG_LIST : & [& str ] = & ["plains" ,
"sunflower_plains" ,
"snowy_plains" ,
"ice_spikes" ,
"desert" ,
"forest" ,
"flower_forest" ,
"birch_forest" ,
"dark_forest" ,
"pale_garden" ,
"old_growth_birch_forest" ,
"old_growth_pine_taiga" ,
"old_growth_spruce_taiga" ,
"taiga" ,
"snowy_taiga" ,
"savanna" ,
"savanna_plateau" ,
"windswept_hills" ,
"windswept_gravelly_hills" ,
"windswept_forest" ,
"windswept_savanna" ,
"jungle" ,
"sparse_jungle" ,
"bamboo_jungle" ,
"badlands" ,
"eroded_badlands" ,
"wooded_badlands" ,
"meadow" ,
"cherry_grove" ,
"grove" ,
"snowy_slopes" ,
"frozen_peaks" ,
"jagged_peaks" ,
"stony_peaks" ,
"mushroom_fields" ,
"dripstone_caves" ,
"lush_caves" ,
"sulfur_caves" ] ;
static WATER_ON_MAP_OUTLINES_TAG_LIST : & [& str ] = & ["deep_frozen_ocean" ,
"deep_cold_ocean" ,
"deep_ocean" ,
"deep_lukewarm_ocean" ,
"frozen_ocean" ,
"ocean" ,
"cold_ocean" ,
"lukewarm_ocean" ,
"warm_ocean" ,
"river" ,
"frozen_river" ,
"swamp" ,
"mangrove_swamp" ] ;
static WITHOUT_WANDERING_TRADER_SPAWNS_TAG_LIST : & [& str ] = & ["the_void" ] ;
static WITHOUT_ZOMBIE_SIEGES_TAG_LIST : & [& str ] = & ["mushroom_fields" ] ;
pub struct BiomeTag {} impl BiomeTag {pub const ALLOWS_SURFACE_SLIME_SPAWNS : Identifier = Identifier :: vanilla_static ("allows_surface_slime_spawns" ) ;
pub const ALLOWS_TROPICAL_FISH_SPAWNS_AT_ANY_HEIGHT : Identifier = Identifier :: vanilla_static ("allows_tropical_fish_spawns_at_any_height" ) ;
pub const HAS_STRUCTURE_ABANDONED_CAMP_BAMBOO_JUNGLE : Identifier = Identifier :: vanilla_static ("has_structure/abandoned_camp_bamboo_jungle" ) ;
pub const HAS_STRUCTURE_ABANDONED_CAMP_BIRCH_FOREST : Identifier = Identifier :: vanilla_static ("has_structure/abandoned_camp_birch_forest" ) ;
pub const HAS_STRUCTURE_ABANDONED_CAMP_CHERRY_GROVE : Identifier = Identifier :: vanilla_static ("has_structure/abandoned_camp_cherry_grove" ) ;
pub const HAS_STRUCTURE_ABANDONED_CAMP_DAPPLED_FOREST : Identifier = Identifier :: vanilla_static ("has_structure/abandoned_camp_dappled_forest" ) ;
pub const HAS_STRUCTURE_ABANDONED_CAMP_FLOWER_FOREST : Identifier = Identifier :: vanilla_static ("has_structure/abandoned_camp_flower_forest" ) ;
pub const HAS_STRUCTURE_ABANDONED_CAMP_FOREST : Identifier = Identifier :: vanilla_static ("has_structure/abandoned_camp_forest" ) ;
pub const HAS_STRUCTURE_ABANDONED_CAMP_MEADOW : Identifier = Identifier :: vanilla_static ("has_structure/abandoned_camp_meadow" ) ;
pub const HAS_STRUCTURE_ABANDONED_CAMP_OLD_GROWTH_BIRCH_FOREST : Identifier = Identifier :: vanilla_static ("has_structure/abandoned_camp_old_growth_birch_forest" ) ;
pub const HAS_STRUCTURE_ABANDONED_CAMP_OLD_GROWTH_PINE_TAIGA : Identifier = Identifier :: vanilla_static ("has_structure/abandoned_camp_old_growth_pine_taiga" ) ;
pub const HAS_STRUCTURE_ABANDONED_CAMP_OLD_GROWTH_SPRUCE_TAIGA : Identifier = Identifier :: vanilla_static ("has_structure/abandoned_camp_old_growth_spruce_taiga" ) ;
pub const HAS_STRUCTURE_ABANDONED_CAMP_PALE_GARDEN : Identifier = Identifier :: vanilla_static ("has_structure/abandoned_camp_pale_garden" ) ;
pub const HAS_STRUCTURE_ABANDONED_CAMP_SAVANNA : Identifier = Identifier :: vanilla_static ("has_structure/abandoned_camp_savanna" ) ;
pub const HAS_STRUCTURE_ABANDONED_CAMP_SNOWY_TAIGA : Identifier = Identifier :: vanilla_static ("has_structure/abandoned_camp_snowy_taiga" ) ;
pub const HAS_STRUCTURE_ABANDONED_CAMP_SPARSE_JUNGLE : Identifier = Identifier :: vanilla_static ("has_structure/abandoned_camp_sparse_jungle" ) ;
pub const HAS_STRUCTURE_ABANDONED_CAMP_SWAMP : Identifier = Identifier :: vanilla_static ("has_structure/abandoned_camp_swamp" ) ;
pub const HAS_STRUCTURE_ABANDONED_CAMP_TAIGA : Identifier = Identifier :: vanilla_static ("has_structure/abandoned_camp_taiga" ) ;
pub const HAS_STRUCTURE_ABANDONED_CAMP_WINDSWEPT_FOREST : Identifier = Identifier :: vanilla_static ("has_structure/abandoned_camp_windswept_forest" ) ;
pub const HAS_STRUCTURE_ABANDONED_CAMP_WOODED_BADLANDS : Identifier = Identifier :: vanilla_static ("has_structure/abandoned_camp_wooded_badlands" ) ;
pub const HAS_STRUCTURE_ANCIENT_CITY : Identifier = Identifier :: vanilla_static ("has_structure/ancient_city" ) ;
pub const HAS_STRUCTURE_BASTION_REMNANT : Identifier = Identifier :: vanilla_static ("has_structure/bastion_remnant" ) ;
pub const HAS_STRUCTURE_BURIED_TREASURE : Identifier = Identifier :: vanilla_static ("has_structure/buried_treasure" ) ;
pub const HAS_STRUCTURE_DESERT_PYRAMID : Identifier = Identifier :: vanilla_static ("has_structure/desert_pyramid" ) ;
pub const HAS_STRUCTURE_END_CITY : Identifier = Identifier :: vanilla_static ("has_structure/end_city" ) ;
pub const HAS_STRUCTURE_IGLOO : Identifier = Identifier :: vanilla_static ("has_structure/igloo" ) ;
pub const HAS_STRUCTURE_JUNGLE_TEMPLE : Identifier = Identifier :: vanilla_static ("has_structure/jungle_temple" ) ;
pub const HAS_STRUCTURE_MINESHAFT : Identifier = Identifier :: vanilla_static ("has_structure/mineshaft" ) ;
pub const HAS_STRUCTURE_MINESHAFT_MESA : Identifier = Identifier :: vanilla_static ("has_structure/mineshaft_mesa" ) ;
pub const HAS_STRUCTURE_NETHER_FORTRESS : Identifier = Identifier :: vanilla_static ("has_structure/nether_fortress" ) ;
pub const HAS_STRUCTURE_NETHER_FOSSIL : Identifier = Identifier :: vanilla_static ("has_structure/nether_fossil" ) ;
pub const HAS_STRUCTURE_OCEAN_MONUMENT : Identifier = Identifier :: vanilla_static ("has_structure/ocean_monument" ) ;
pub const HAS_STRUCTURE_OCEAN_RUIN_COLD : Identifier = Identifier :: vanilla_static ("has_structure/ocean_ruin_cold" ) ;
pub const HAS_STRUCTURE_OCEAN_RUIN_WARM : Identifier = Identifier :: vanilla_static ("has_structure/ocean_ruin_warm" ) ;
pub const HAS_STRUCTURE_PILLAGER_OUTPOST : Identifier = Identifier :: vanilla_static ("has_structure/pillager_outpost" ) ;
pub const HAS_STRUCTURE_RUINED_PORTAL_DESERT : Identifier = Identifier :: vanilla_static ("has_structure/ruined_portal_desert" ) ;
pub const HAS_STRUCTURE_RUINED_PORTAL_JUNGLE : Identifier = Identifier :: vanilla_static ("has_structure/ruined_portal_jungle" ) ;
pub const HAS_STRUCTURE_RUINED_PORTAL_MOUNTAIN : Identifier = Identifier :: vanilla_static ("has_structure/ruined_portal_mountain" ) ;
pub const HAS_STRUCTURE_RUINED_PORTAL_NETHER : Identifier = Identifier :: vanilla_static ("has_structure/ruined_portal_nether" ) ;
pub const HAS_STRUCTURE_RUINED_PORTAL_OCEAN : Identifier = Identifier :: vanilla_static ("has_structure/ruined_portal_ocean" ) ;
pub const HAS_STRUCTURE_RUINED_PORTAL_STANDARD : Identifier = Identifier :: vanilla_static ("has_structure/ruined_portal_standard" ) ;
pub const HAS_STRUCTURE_RUINED_PORTAL_SWAMP : Identifier = Identifier :: vanilla_static ("has_structure/ruined_portal_swamp" ) ;
pub const HAS_STRUCTURE_SHIPWRECK : Identifier = Identifier :: vanilla_static ("has_structure/shipwreck" ) ;
pub const HAS_STRUCTURE_SHIPWRECK_BEACHED : Identifier = Identifier :: vanilla_static ("has_structure/shipwreck_beached" ) ;
pub const HAS_STRUCTURE_STRONGHOLD : Identifier = Identifier :: vanilla_static ("has_structure/stronghold" ) ;
pub const HAS_STRUCTURE_SWAMP_HUT : Identifier = Identifier :: vanilla_static ("has_structure/swamp_hut" ) ;
pub const HAS_STRUCTURE_TRAIL_RUINS : Identifier = Identifier :: vanilla_static ("has_structure/trail_ruins" ) ;
pub const HAS_STRUCTURE_TRIAL_CHAMBERS : Identifier = Identifier :: vanilla_static ("has_structure/trial_chambers" ) ;
pub const HAS_STRUCTURE_VILLAGE_DESERT : Identifier = Identifier :: vanilla_static ("has_structure/village_desert" ) ;
pub const HAS_STRUCTURE_VILLAGE_PLAINS : Identifier = Identifier :: vanilla_static ("has_structure/village_plains" ) ;
pub const HAS_STRUCTURE_VILLAGE_SAVANNA : Identifier = Identifier :: vanilla_static ("has_structure/village_savanna" ) ;
pub const HAS_STRUCTURE_VILLAGE_SNOWY : Identifier = Identifier :: vanilla_static ("has_structure/village_snowy" ) ;
pub const HAS_STRUCTURE_VILLAGE_TAIGA : Identifier = Identifier :: vanilla_static ("has_structure/village_taiga" ) ;
pub const HAS_STRUCTURE_WOODLAND_MANSION : Identifier = Identifier :: vanilla_static ("has_structure/woodland_mansion" ) ;
pub const IS_BADLANDS : Identifier = Identifier :: vanilla_static ("is_badlands" ) ;
pub const IS_BEACH : Identifier = Identifier :: vanilla_static ("is_beach" ) ;
pub const IS_DEEP_OCEAN : Identifier = Identifier :: vanilla_static ("is_deep_ocean" ) ;
pub const IS_END : Identifier = Identifier :: vanilla_static ("is_end" ) ;
pub const IS_FOREST : Identifier = Identifier :: vanilla_static ("is_forest" ) ;
pub const IS_HILL : Identifier = Identifier :: vanilla_static ("is_hill" ) ;
pub const IS_JUNGLE : Identifier = Identifier :: vanilla_static ("is_jungle" ) ;
pub const IS_MOUNTAIN : Identifier = Identifier :: vanilla_static ("is_mountain" ) ;
pub const IS_NETHER : Identifier = Identifier :: vanilla_static ("is_nether" ) ;
pub const IS_OCEAN : Identifier = Identifier :: vanilla_static ("is_ocean" ) ;
pub const IS_OVERWORLD : Identifier = Identifier :: vanilla_static ("is_overworld" ) ;
pub const IS_RIVER : Identifier = Identifier :: vanilla_static ("is_river" ) ;
pub const IS_SAVANNA : Identifier = Identifier :: vanilla_static ("is_savanna" ) ;
pub const IS_TAIGA : Identifier = Identifier :: vanilla_static ("is_taiga" ) ;
pub const MINESHAFT_BLOCKING : Identifier = Identifier :: vanilla_static ("mineshaft_blocking" ) ;
pub const MORE_FREQUENT_DROWNED_SPAWNS : Identifier = Identifier :: vanilla_static ("more_frequent_drowned_spawns" ) ;
pub const POLAR_BEARS_SPAWN_ON_ALTERNATE_BLOCKS : Identifier = Identifier :: vanilla_static ("polar_bears_spawn_on_alternate_blocks" ) ;
pub const PRODUCES_CORALS_FROM_BONEMEAL : Identifier = Identifier :: vanilla_static ("produces_corals_from_bonemeal" ) ;
pub const REDUCE_WATER_AMBIENT_SPAWNS : Identifier = Identifier :: vanilla_static ("reduce_water_ambient_spawns" ) ;
pub const REQUIRED_OCEAN_MONUMENT_SURROUNDING : Identifier = Identifier :: vanilla_static ("required_ocean_monument_surrounding" ) ;
pub const SPAWNS_COLD_VARIANT_FARM_ANIMALS : Identifier = Identifier :: vanilla_static ("spawns_cold_variant_farm_animals" ) ;
pub const SPAWNS_COLD_VARIANT_FROGS : Identifier = Identifier :: vanilla_static ("spawns_cold_variant_frogs" ) ;
pub const SPAWNS_CORAL_VARIANT_ZOMBIE_NAUTILUS : Identifier = Identifier :: vanilla_static ("spawns_coral_variant_zombie_nautilus" ) ;
pub const SPAWNS_GOLD_RABBITS : Identifier = Identifier :: vanilla_static ("spawns_gold_rabbits" ) ;
pub const SPAWNS_SNOW_FOXES : Identifier = Identifier :: vanilla_static ("spawns_snow_foxes" ) ;
pub const SPAWNS_WARM_VARIANT_FARM_ANIMALS : Identifier = Identifier :: vanilla_static ("spawns_warm_variant_farm_animals" ) ;
pub const SPAWNS_WARM_VARIANT_FROGS : Identifier = Identifier :: vanilla_static ("spawns_warm_variant_frogs" ) ;
pub const SPAWNS_WHITE_RABBITS : Identifier = Identifier :: vanilla_static ("spawns_white_rabbits" ) ;
pub const STRONGHOLD_BIASED_TO : Identifier = Identifier :: vanilla_static ("stronghold_biased_to" ) ;
pub const WATER_ON_MAP_OUTLINES : Identifier = Identifier :: vanilla_static ("water_on_map_outlines" ) ;
pub const WITHOUT_WANDERING_TRADER_SPAWNS : Identifier = Identifier :: vanilla_static ("without_wandering_trader_spawns" ) ;
pub const WITHOUT_ZOMBIE_SIEGES : Identifier = Identifier :: vanilla_static ("without_zombie_sieges" ) ;
pub fn register_biome_tags (registry : & mut BiomeRegistry ) {registry . register_tag (Self :: ALLOWS_SURFACE_SLIME_SPAWNS ,
ALLOWS_SURFACE_SLIME_SPAWNS_TAG_LIST ) ;
registry . register_tag (Self :: ALLOWS_TROPICAL_FISH_SPAWNS_AT_ANY_HEIGHT ,
ALLOWS_TROPICAL_FISH_SPAWNS_AT_ANY_HEIGHT_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_ABANDONED_CAMP_BAMBOO_JUNGLE ,
HAS_STRUCTURE_ABANDONED_CAMP_BAMBOO_JUNGLE_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_ABANDONED_CAMP_BIRCH_FOREST ,
HAS_STRUCTURE_ABANDONED_CAMP_BIRCH_FOREST_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_ABANDONED_CAMP_CHERRY_GROVE ,
HAS_STRUCTURE_ABANDONED_CAMP_CHERRY_GROVE_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_ABANDONED_CAMP_DAPPLED_FOREST ,
HAS_STRUCTURE_ABANDONED_CAMP_DAPPLED_FOREST_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_ABANDONED_CAMP_FLOWER_FOREST ,
HAS_STRUCTURE_ABANDONED_CAMP_FLOWER_FOREST_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_ABANDONED_CAMP_FOREST ,
HAS_STRUCTURE_ABANDONED_CAMP_FOREST_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_ABANDONED_CAMP_MEADOW ,
HAS_STRUCTURE_ABANDONED_CAMP_MEADOW_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_ABANDONED_CAMP_OLD_GROWTH_BIRCH_FOREST ,
HAS_STRUCTURE_ABANDONED_CAMP_OLD_GROWTH_BIRCH_FOREST_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_ABANDONED_CAMP_OLD_GROWTH_PINE_TAIGA ,
HAS_STRUCTURE_ABANDONED_CAMP_OLD_GROWTH_PINE_TAIGA_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_ABANDONED_CAMP_OLD_GROWTH_SPRUCE_TAIGA ,
HAS_STRUCTURE_ABANDONED_CAMP_OLD_GROWTH_SPRUCE_TAIGA_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_ABANDONED_CAMP_PALE_GARDEN ,
HAS_STRUCTURE_ABANDONED_CAMP_PALE_GARDEN_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_ABANDONED_CAMP_SAVANNA ,
HAS_STRUCTURE_ABANDONED_CAMP_SAVANNA_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_ABANDONED_CAMP_SNOWY_TAIGA ,
HAS_STRUCTURE_ABANDONED_CAMP_SNOWY_TAIGA_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_ABANDONED_CAMP_SPARSE_JUNGLE ,
HAS_STRUCTURE_ABANDONED_CAMP_SPARSE_JUNGLE_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_ABANDONED_CAMP_SWAMP ,
HAS_STRUCTURE_ABANDONED_CAMP_SWAMP_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_ABANDONED_CAMP_TAIGA ,
HAS_STRUCTURE_ABANDONED_CAMP_TAIGA_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_ABANDONED_CAMP_WINDSWEPT_FOREST ,
HAS_STRUCTURE_ABANDONED_CAMP_WINDSWEPT_FOREST_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_ABANDONED_CAMP_WOODED_BADLANDS ,
HAS_STRUCTURE_ABANDONED_CAMP_WOODED_BADLANDS_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_ANCIENT_CITY ,
HAS_STRUCTURE_ANCIENT_CITY_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_BASTION_REMNANT ,
HAS_STRUCTURE_BASTION_REMNANT_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_BURIED_TREASURE ,
HAS_STRUCTURE_BURIED_TREASURE_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_DESERT_PYRAMID ,
HAS_STRUCTURE_DESERT_PYRAMID_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_END_CITY ,
HAS_STRUCTURE_END_CITY_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_IGLOO ,
HAS_STRUCTURE_IGLOO_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_JUNGLE_TEMPLE ,
HAS_STRUCTURE_JUNGLE_TEMPLE_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_MINESHAFT ,
HAS_STRUCTURE_MINESHAFT_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_MINESHAFT_MESA ,
HAS_STRUCTURE_MINESHAFT_MESA_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_NETHER_FORTRESS ,
HAS_STRUCTURE_NETHER_FORTRESS_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_NETHER_FOSSIL ,
HAS_STRUCTURE_NETHER_FOSSIL_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_OCEAN_MONUMENT ,
HAS_STRUCTURE_OCEAN_MONUMENT_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_OCEAN_RUIN_COLD ,
HAS_STRUCTURE_OCEAN_RUIN_COLD_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_OCEAN_RUIN_WARM ,
HAS_STRUCTURE_OCEAN_RUIN_WARM_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_PILLAGER_OUTPOST ,
HAS_STRUCTURE_PILLAGER_OUTPOST_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_RUINED_PORTAL_DESERT ,
HAS_STRUCTURE_RUINED_PORTAL_DESERT_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_RUINED_PORTAL_JUNGLE ,
HAS_STRUCTURE_RUINED_PORTAL_JUNGLE_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_RUINED_PORTAL_MOUNTAIN ,
HAS_STRUCTURE_RUINED_PORTAL_MOUNTAIN_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_RUINED_PORTAL_NETHER ,
HAS_STRUCTURE_RUINED_PORTAL_NETHER_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_RUINED_PORTAL_OCEAN ,
HAS_STRUCTURE_RUINED_PORTAL_OCEAN_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_RUINED_PORTAL_STANDARD ,
HAS_STRUCTURE_RUINED_PORTAL_STANDARD_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_RUINED_PORTAL_SWAMP ,
HAS_STRUCTURE_RUINED_PORTAL_SWAMP_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_SHIPWRECK ,
HAS_STRUCTURE_SHIPWRECK_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_SHIPWRECK_BEACHED ,
HAS_STRUCTURE_SHIPWRECK_BEACHED_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_STRONGHOLD ,
HAS_STRUCTURE_STRONGHOLD_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_SWAMP_HUT ,
HAS_STRUCTURE_SWAMP_HUT_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_TRAIL_RUINS ,
HAS_STRUCTURE_TRAIL_RUINS_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_TRIAL_CHAMBERS ,
HAS_STRUCTURE_TRIAL_CHAMBERS_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_VILLAGE_DESERT ,
HAS_STRUCTURE_VILLAGE_DESERT_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_VILLAGE_PLAINS ,
HAS_STRUCTURE_VILLAGE_PLAINS_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_VILLAGE_SAVANNA ,
HAS_STRUCTURE_VILLAGE_SAVANNA_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_VILLAGE_SNOWY ,
HAS_STRUCTURE_VILLAGE_SNOWY_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_VILLAGE_TAIGA ,
HAS_STRUCTURE_VILLAGE_TAIGA_TAG_LIST ) ;
registry . register_tag (Self :: HAS_STRUCTURE_WOODLAND_MANSION ,
HAS_STRUCTURE_WOODLAND_MANSION_TAG_LIST ) ;
registry . register_tag (Self :: IS_BADLANDS ,
IS_BADLANDS_TAG_LIST ) ;
registry . register_tag (Self :: IS_BEACH ,
IS_BEACH_TAG_LIST ) ;
registry . register_tag (Self :: IS_DEEP_OCEAN ,
IS_DEEP_OCEAN_TAG_LIST ) ;
registry . register_tag (Self :: IS_END ,
IS_END_TAG_LIST ) ;
registry . register_tag (Self :: IS_FOREST ,
IS_FOREST_TAG_LIST ) ;
registry . register_tag (Self :: IS_HILL ,
IS_HILL_TAG_LIST ) ;
registry . register_tag (Self :: IS_JUNGLE ,
IS_JUNGLE_TAG_LIST ) ;
registry . register_tag (Self :: IS_MOUNTAIN ,
IS_MOUNTAIN_TAG_LIST ) ;
registry . register_tag (Self :: IS_NETHER ,
IS_NETHER_TAG_LIST ) ;
registry . register_tag (Self :: IS_OCEAN ,
IS_OCEAN_TAG_LIST ) ;
registry . register_tag (Self :: IS_OVERWORLD ,
IS_OVERWORLD_TAG_LIST ) ;
registry . register_tag (Self :: IS_RIVER ,
IS_RIVER_TAG_LIST ) ;
registry . register_tag (Self :: IS_SAVANNA ,
IS_SAVANNA_TAG_LIST ) ;
registry . register_tag (Self :: IS_TAIGA ,
IS_TAIGA_TAG_LIST ) ;
registry . register_tag (Self :: MINESHAFT_BLOCKING ,
MINESHAFT_BLOCKING_TAG_LIST ) ;
registry . register_tag (Self :: MORE_FREQUENT_DROWNED_SPAWNS ,
MORE_FREQUENT_DROWNED_SPAWNS_TAG_LIST ) ;
registry . register_tag (Self :: POLAR_BEARS_SPAWN_ON_ALTERNATE_BLOCKS ,
POLAR_BEARS_SPAWN_ON_ALTERNATE_BLOCKS_TAG_LIST ) ;
registry . register_tag (Self :: PRODUCES_CORALS_FROM_BONEMEAL ,
PRODUCES_CORALS_FROM_BONEMEAL_TAG_LIST ) ;
registry . register_tag (Self :: REDUCE_WATER_AMBIENT_SPAWNS ,
REDUCE_WATER_AMBIENT_SPAWNS_TAG_LIST ) ;
registry . register_tag (Self :: REQUIRED_OCEAN_MONUMENT_SURROUNDING ,
REQUIRED_OCEAN_MONUMENT_SURROUNDING_TAG_LIST ) ;
registry . register_tag (Self :: SPAWNS_COLD_VARIANT_FARM_ANIMALS ,
SPAWNS_COLD_VARIANT_FARM_ANIMALS_TAG_LIST ) ;
registry . register_tag (Self :: SPAWNS_COLD_VARIANT_FROGS ,
SPAWNS_COLD_VARIANT_FROGS_TAG_LIST ) ;
registry . register_tag (Self :: SPAWNS_CORAL_VARIANT_ZOMBIE_NAUTILUS ,
SPAWNS_CORAL_VARIANT_ZOMBIE_NAUTILUS_TAG_LIST ) ;
registry . register_tag (Self :: SPAWNS_GOLD_RABBITS ,
SPAWNS_GOLD_RABBITS_TAG_LIST ) ;
registry . register_tag (Self :: SPAWNS_SNOW_FOXES ,
SPAWNS_SNOW_FOXES_TAG_LIST ) ;
registry . register_tag (Self :: SPAWNS_WARM_VARIANT_FARM_ANIMALS ,
SPAWNS_WARM_VARIANT_FARM_ANIMALS_TAG_LIST ) ;
registry . register_tag (Self :: SPAWNS_WARM_VARIANT_FROGS ,
SPAWNS_WARM_VARIANT_FROGS_TAG_LIST ) ;
registry . register_tag (Self :: SPAWNS_WHITE_RABBITS ,
SPAWNS_WHITE_RABBITS_TAG_LIST ) ;
registry . register_tag (Self :: STRONGHOLD_BIASED_TO ,
STRONGHOLD_BIASED_TO_TAG_LIST ) ;
registry . register_tag (Self :: WATER_ON_MAP_OUTLINES ,
WATER_ON_MAP_OUTLINES_TAG_LIST ) ;
registry . register_tag (Self :: WITHOUT_WANDERING_TRADER_SPAWNS ,
WITHOUT_WANDERING_TRADER_SPAWNS_TAG_LIST ) ;
registry . register_tag (Self :: WITHOUT_ZOMBIE_SIEGES ,
WITHOUT_ZOMBIE_SIEGES_TAG_LIST ) ;
} } 