use crate :: structure :: StructureRegistry ;
use crate :: TaggedRegistryExt ;
use steel_utils :: Identifier ;
static ABANDONED_CAMP_TAG_LIST : & [& str ] = & ["abandoned_camp_bamboo_jungle" ,
"abandoned_camp_birch_forest" ,
"abandoned_camp_cherry_grove" ,
"abandoned_camp_dappled_forest" ,
"abandoned_camp_flower_forest" ,
"abandoned_camp_forest" ,
"abandoned_camp_meadow" ,
"abandoned_camp_old_growth_birch_forest" ,
"abandoned_camp_old_growth_pine_taiga" ,
"abandoned_camp_old_growth_spruce_taiga" ,
"abandoned_camp_pale_garden" ,
"abandoned_camp_savanna" ,
"abandoned_camp_snowy_taiga" ,
"abandoned_camp_sparse_jungle" ,
"abandoned_camp_swamp" ,
"abandoned_camp_taiga" ,
"abandoned_camp_windswept_forest" ,
"abandoned_camp_wooded_badlands" ] ;
static CATS_SPAWN_AS_BLACK_TAG_LIST : & [& str ] = & ["swamp_hut" ] ;
static CATS_SPAWN_IN_TAG_LIST : & [& str ] = & ["swamp_hut" ] ;
static DOLPHIN_LOCATED_TAG_LIST : & [& str ] = & ["ocean_ruin_cold" ,
"ocean_ruin_warm" ,
"shipwreck" ,
"shipwreck_beached" ] ;
static EYE_OF_ENDER_LOCATED_TAG_LIST : & [& str ] = & ["stronghold" ] ;
static MINESHAFT_TAG_LIST : & [& str ] = & ["mineshaft" ,
"mineshaft_mesa" ] ;
static OCEAN_RUIN_TAG_LIST : & [& str ] = & ["ocean_ruin_cold" ,
"ocean_ruin_warm" ] ;
static ON_ABANDONED_CAMP_BAMBOO_JUNGLE_TAG_LIST : & [& str ] = & ["abandoned_camp_bamboo_jungle" ] ;
static ON_ABANDONED_CAMP_BIRCH_FOREST_TAG_LIST : & [& str ] = & ["abandoned_camp_birch_forest" ] ;
static ON_ABANDONED_CAMP_CHERRY_GROVE_TAG_LIST : & [& str ] = & ["abandoned_camp_cherry_grove" ] ;
static ON_ABANDONED_CAMP_DAPPLED_FOREST_TAG_LIST : & [& str ] = & ["abandoned_camp_dappled_forest" ] ;
static ON_ABANDONED_CAMP_FLOWER_FOREST_TAG_LIST : & [& str ] = & ["abandoned_camp_flower_forest" ] ;
static ON_ABANDONED_CAMP_PALE_GARDEN_TAG_LIST : & [& str ] = & ["abandoned_camp_pale_garden" ] ;
static ON_ABANDONED_CAMP_SWAMP_TAG_LIST : & [& str ] = & ["abandoned_camp_swamp" ] ;
static ON_ABANDONED_CAMP_WINDSWEPT_FOREST_TAG_LIST : & [& str ] = & ["abandoned_camp_windswept_forest" ] ;
static ON_ANCIENT_CITY_MAPS_TAG_LIST : & [& str ] = & ["ancient_city" ] ;
static ON_BURIED_TRIAL_CHAMBERS_MAPS_TAG_LIST : & [& str ] = & ["trial_chambers" ] ;
static ON_DESERT_PYRAMID_MAPS_TAG_LIST : & [& str ] = & ["desert_pyramid" ] ;
static ON_DESERT_VILLAGE_MAPS_TAG_LIST : & [& str ] = & ["village_desert" ] ;
static ON_JUNGLE_PYRAMID_MAPS_TAG_LIST : & [& str ] = & ["jungle_pyramid" ] ;
static ON_MINESHAFT_MAPS_TAG_LIST : & [& str ] = & ["mineshaft" ] ;
static ON_OCEAN_MONUMENT_MAPS_TAG_LIST : & [& str ] = & ["monument" ] ;
static ON_OCEAN_RUIN_WARM_MAPS_TAG_LIST : & [& str ] = & ["ocean_ruin_warm" ] ;
static ON_PLAINS_VILLAGE_MAPS_TAG_LIST : & [& str ] = & ["village_plains" ] ;
static ON_SAVANNA_VILLAGE_MAPS_TAG_LIST : & [& str ] = & ["village_savanna" ] ;
static ON_SNOWY_VILLAGE_MAPS_TAG_LIST : & [& str ] = & ["village_snowy" ] ;
static ON_SWAMP_HUT_MAPS_TAG_LIST : & [& str ] = & ["swamp_hut" ] ;
static ON_TAIGA_VILLAGE_MAPS_TAG_LIST : & [& str ] = & ["village_taiga" ] ;
static ON_TREASURE_MAPS_TAG_LIST : & [& str ] = & ["buried_treasure" ] ;
static ON_WOODLAND_MANSION_MAPS_TAG_LIST : & [& str ] = & ["mansion" ] ;
static RUINED_PORTAL_TAG_LIST : & [& str ] = & ["ruined_portal_desert" ,
"ruined_portal_jungle" ,
"ruined_portal_mountain" ,
"ruined_portal_nether" ,
"ruined_portal_ocean" ,
"ruined_portal" ,
"ruined_portal_swamp" ] ;
static SHIPWRECK_TAG_LIST : & [& str ] = & ["shipwreck" ,
"shipwreck_beached" ] ;
static VILLAGE_TAG_LIST : & [& str ] = & ["village_plains" ,
"village_desert" ,
"village_savanna" ,
"village_snowy" ,
"village_taiga" ] ;
pub struct StructureTag {} impl StructureTag {pub const ABANDONED_CAMP : Identifier = Identifier :: vanilla_static ("abandoned_camp" ) ;
pub const CATS_SPAWN_AS_BLACK : Identifier = Identifier :: vanilla_static ("cats_spawn_as_black" ) ;
pub const CATS_SPAWN_IN : Identifier = Identifier :: vanilla_static ("cats_spawn_in" ) ;
pub const DOLPHIN_LOCATED : Identifier = Identifier :: vanilla_static ("dolphin_located" ) ;
pub const EYE_OF_ENDER_LOCATED : Identifier = Identifier :: vanilla_static ("eye_of_ender_located" ) ;
pub const MINESHAFT : Identifier = Identifier :: vanilla_static ("mineshaft" ) ;
pub const OCEAN_RUIN : Identifier = Identifier :: vanilla_static ("ocean_ruin" ) ;
pub const ON_ABANDONED_CAMP_BAMBOO_JUNGLE : Identifier = Identifier :: vanilla_static ("on_abandoned_camp_bamboo_jungle" ) ;
pub const ON_ABANDONED_CAMP_BIRCH_FOREST : Identifier = Identifier :: vanilla_static ("on_abandoned_camp_birch_forest" ) ;
pub const ON_ABANDONED_CAMP_CHERRY_GROVE : Identifier = Identifier :: vanilla_static ("on_abandoned_camp_cherry_grove" ) ;
pub const ON_ABANDONED_CAMP_DAPPLED_FOREST : Identifier = Identifier :: vanilla_static ("on_abandoned_camp_dappled_forest" ) ;
pub const ON_ABANDONED_CAMP_FLOWER_FOREST : Identifier = Identifier :: vanilla_static ("on_abandoned_camp_flower_forest" ) ;
pub const ON_ABANDONED_CAMP_PALE_GARDEN : Identifier = Identifier :: vanilla_static ("on_abandoned_camp_pale_garden" ) ;
pub const ON_ABANDONED_CAMP_SWAMP : Identifier = Identifier :: vanilla_static ("on_abandoned_camp_swamp" ) ;
pub const ON_ABANDONED_CAMP_WINDSWEPT_FOREST : Identifier = Identifier :: vanilla_static ("on_abandoned_camp_windswept_forest" ) ;
pub const ON_ANCIENT_CITY_MAPS : Identifier = Identifier :: vanilla_static ("on_ancient_city_maps" ) ;
pub const ON_BURIED_TRIAL_CHAMBERS_MAPS : Identifier = Identifier :: vanilla_static ("on_buried_trial_chambers_maps" ) ;
pub const ON_DESERT_PYRAMID_MAPS : Identifier = Identifier :: vanilla_static ("on_desert_pyramid_maps" ) ;
pub const ON_DESERT_VILLAGE_MAPS : Identifier = Identifier :: vanilla_static ("on_desert_village_maps" ) ;
pub const ON_JUNGLE_PYRAMID_MAPS : Identifier = Identifier :: vanilla_static ("on_jungle_pyramid_maps" ) ;
pub const ON_MINESHAFT_MAPS : Identifier = Identifier :: vanilla_static ("on_mineshaft_maps" ) ;
pub const ON_OCEAN_MONUMENT_MAPS : Identifier = Identifier :: vanilla_static ("on_ocean_monument_maps" ) ;
pub const ON_OCEAN_RUIN_WARM_MAPS : Identifier = Identifier :: vanilla_static ("on_ocean_ruin_warm_maps" ) ;
pub const ON_PLAINS_VILLAGE_MAPS : Identifier = Identifier :: vanilla_static ("on_plains_village_maps" ) ;
pub const ON_SAVANNA_VILLAGE_MAPS : Identifier = Identifier :: vanilla_static ("on_savanna_village_maps" ) ;
pub const ON_SNOWY_VILLAGE_MAPS : Identifier = Identifier :: vanilla_static ("on_snowy_village_maps" ) ;
pub const ON_SWAMP_HUT_MAPS : Identifier = Identifier :: vanilla_static ("on_swamp_hut_maps" ) ;
pub const ON_TAIGA_VILLAGE_MAPS : Identifier = Identifier :: vanilla_static ("on_taiga_village_maps" ) ;
pub const ON_TREASURE_MAPS : Identifier = Identifier :: vanilla_static ("on_treasure_maps" ) ;
pub const ON_WOODLAND_MANSION_MAPS : Identifier = Identifier :: vanilla_static ("on_woodland_mansion_maps" ) ;
pub const RUINED_PORTAL : Identifier = Identifier :: vanilla_static ("ruined_portal" ) ;
pub const SHIPWRECK : Identifier = Identifier :: vanilla_static ("shipwreck" ) ;
pub const VILLAGE : Identifier = Identifier :: vanilla_static ("village" ) ;
pub fn register_structure_tags (registry : & mut StructureRegistry ) {registry . register_tag (Self :: ABANDONED_CAMP ,
ABANDONED_CAMP_TAG_LIST ) ;
registry . register_tag (Self :: CATS_SPAWN_AS_BLACK ,
CATS_SPAWN_AS_BLACK_TAG_LIST ) ;
registry . register_tag (Self :: CATS_SPAWN_IN ,
CATS_SPAWN_IN_TAG_LIST ) ;
registry . register_tag (Self :: DOLPHIN_LOCATED ,
DOLPHIN_LOCATED_TAG_LIST ) ;
registry . register_tag (Self :: EYE_OF_ENDER_LOCATED ,
EYE_OF_ENDER_LOCATED_TAG_LIST ) ;
registry . register_tag (Self :: MINESHAFT ,
MINESHAFT_TAG_LIST ) ;
registry . register_tag (Self :: OCEAN_RUIN ,
OCEAN_RUIN_TAG_LIST ) ;
registry . register_tag (Self :: ON_ABANDONED_CAMP_BAMBOO_JUNGLE ,
ON_ABANDONED_CAMP_BAMBOO_JUNGLE_TAG_LIST ) ;
registry . register_tag (Self :: ON_ABANDONED_CAMP_BIRCH_FOREST ,
ON_ABANDONED_CAMP_BIRCH_FOREST_TAG_LIST ) ;
registry . register_tag (Self :: ON_ABANDONED_CAMP_CHERRY_GROVE ,
ON_ABANDONED_CAMP_CHERRY_GROVE_TAG_LIST ) ;
registry . register_tag (Self :: ON_ABANDONED_CAMP_DAPPLED_FOREST ,
ON_ABANDONED_CAMP_DAPPLED_FOREST_TAG_LIST ) ;
registry . register_tag (Self :: ON_ABANDONED_CAMP_FLOWER_FOREST ,
ON_ABANDONED_CAMP_FLOWER_FOREST_TAG_LIST ) ;
registry . register_tag (Self :: ON_ABANDONED_CAMP_PALE_GARDEN ,
ON_ABANDONED_CAMP_PALE_GARDEN_TAG_LIST ) ;
registry . register_tag (Self :: ON_ABANDONED_CAMP_SWAMP ,
ON_ABANDONED_CAMP_SWAMP_TAG_LIST ) ;
registry . register_tag (Self :: ON_ABANDONED_CAMP_WINDSWEPT_FOREST ,
ON_ABANDONED_CAMP_WINDSWEPT_FOREST_TAG_LIST ) ;
registry . register_tag (Self :: ON_ANCIENT_CITY_MAPS ,
ON_ANCIENT_CITY_MAPS_TAG_LIST ) ;
registry . register_tag (Self :: ON_BURIED_TRIAL_CHAMBERS_MAPS ,
ON_BURIED_TRIAL_CHAMBERS_MAPS_TAG_LIST ) ;
registry . register_tag (Self :: ON_DESERT_PYRAMID_MAPS ,
ON_DESERT_PYRAMID_MAPS_TAG_LIST ) ;
registry . register_tag (Self :: ON_DESERT_VILLAGE_MAPS ,
ON_DESERT_VILLAGE_MAPS_TAG_LIST ) ;
registry . register_tag (Self :: ON_JUNGLE_PYRAMID_MAPS ,
ON_JUNGLE_PYRAMID_MAPS_TAG_LIST ) ;
registry . register_tag (Self :: ON_MINESHAFT_MAPS ,
ON_MINESHAFT_MAPS_TAG_LIST ) ;
registry . register_tag (Self :: ON_OCEAN_MONUMENT_MAPS ,
ON_OCEAN_MONUMENT_MAPS_TAG_LIST ) ;
registry . register_tag (Self :: ON_OCEAN_RUIN_WARM_MAPS ,
ON_OCEAN_RUIN_WARM_MAPS_TAG_LIST ) ;
registry . register_tag (Self :: ON_PLAINS_VILLAGE_MAPS ,
ON_PLAINS_VILLAGE_MAPS_TAG_LIST ) ;
registry . register_tag (Self :: ON_SAVANNA_VILLAGE_MAPS ,
ON_SAVANNA_VILLAGE_MAPS_TAG_LIST ) ;
registry . register_tag (Self :: ON_SNOWY_VILLAGE_MAPS ,
ON_SNOWY_VILLAGE_MAPS_TAG_LIST ) ;
registry . register_tag (Self :: ON_SWAMP_HUT_MAPS ,
ON_SWAMP_HUT_MAPS_TAG_LIST ) ;
registry . register_tag (Self :: ON_TAIGA_VILLAGE_MAPS ,
ON_TAIGA_VILLAGE_MAPS_TAG_LIST ) ;
registry . register_tag (Self :: ON_TREASURE_MAPS ,
ON_TREASURE_MAPS_TAG_LIST ) ;
registry . register_tag (Self :: ON_WOODLAND_MANSION_MAPS ,
ON_WOODLAND_MANSION_MAPS_TAG_LIST ) ;
registry . register_tag (Self :: RUINED_PORTAL ,
RUINED_PORTAL_TAG_LIST ) ;
registry . register_tag (Self :: SHIPWRECK ,
SHIPWRECK_TAG_LIST ) ;
registry . register_tag (Self :: VILLAGE ,
VILLAGE_TAG_LIST ) ;
} } 