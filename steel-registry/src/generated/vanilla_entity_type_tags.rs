use crate :: entity_type :: EntityTypeRegistry ;
use crate :: TaggedRegistryExt ;
use steel_utils :: Identifier ;
static ACCEPTS_IRON_GOLEM_GIFT_TAG_LIST : & [& str ] = & ["copper_golem" ] ;
static AQUATIC_TAG_LIST : & [& str ] = & ["turtle" ,
"axolotl" ,
"guardian" ,
"elder_guardian" ,
"cod" ,
"pufferfish" ,
"salmon" ,
"tropical_fish" ,
"dolphin" ,
"squid" ,
"glow_squid" ,
"tadpole" ,
"nautilus" ,
"zombie_nautilus" ] ;
static ARROWS_TAG_LIST : & [& str ] = & ["arrow" ,
"spectral_arrow" ] ;
static ARTHROPOD_TAG_LIST : & [& str ] = & ["bee" ,
"endermite" ,
"silverfish" ,
"spider" ,
"cave_spider" ] ;
static AXOLOTL_ALWAYS_HOSTILES_TAG_LIST : & [& str ] = & ["drowned" ,
"guardian" ,
"elder_guardian" ] ;
static AXOLOTL_HUNT_TARGETS_TAG_LIST : & [& str ] = & ["tropical_fish" ,
"pufferfish" ,
"salmon" ,
"cod" ,
"squid" ,
"glow_squid" ,
"tadpole" ] ;
static BEEHIVE_INHABITORS_TAG_LIST : & [& str ] = & ["bee" ] ;
static BOAT_TAG_LIST : & [& str ] = & ["oak_boat" ,
"spruce_boat" ,
"birch_boat" ,
"jungle_boat" ,
"acacia_boat" ,
"cherry_boat" ,
"dark_oak_boat" ,
"pale_oak_boat" ,
"mangrove_boat" ,
"bamboo_raft" ,
"poplar_boat" ] ;
static BURN_IN_DAYLIGHT_TAG_LIST : & [& str ] = & ["skeleton" ,
"stray" ,
"wither_skeleton" ,
"bogged" ,
"zombie" ,
"zombie_horse" ,
"zombie_villager" ,
"drowned" ,
"zombie_nautilus" ,
"phantom" ] ;
static CAN_BREATHE_UNDER_WATER_TAG_LIST : & [& str ] = & ["skeleton" ,
"stray" ,
"wither_skeleton" ,
"skeleton_horse" ,
"bogged" ,
"parched" ,
"zombie_horse" ,
"camel_husk" ,
"zombie" ,
"zombie_villager" ,
"zombified_piglin" ,
"zoglin" ,
"drowned" ,
"husk" ,
"zombie_nautilus" ,
"wither" ,
"phantom" ,
"axolotl" ,
"frog" ,
"guardian" ,
"elder_guardian" ,
"turtle" ,
"glow_squid" ,
"cod" ,
"pufferfish" ,
"salmon" ,
"squid" ,
"tropical_fish" ,
"tadpole" ,
"armor_stand" ,
"copper_golem" ,
"nautilus" ] ;
static CAN_EQUIP_HARNESS_TAG_LIST : & [& str ] = & ["happy_ghast" ] ;
static CAN_EQUIP_SADDLE_TAG_LIST : & [& str ] = & ["horse" ,
"skeleton_horse" ,
"zombie_horse" ,
"donkey" ,
"mule" ,
"pig" ,
"strider" ,
"camel" ,
"camel_husk" ,
"nautilus" ,
"zombie_nautilus" ] ;
static CAN_FLOAT_WHILE_RIDDEN_TAG_LIST : & [& str ] = & ["horse" ,
"zombie_horse" ,
"mule" ,
"donkey" ,
"camel" ,
"camel_husk" ] ;
static CAN_TURN_IN_BOATS_TAG_LIST : & [& str ] = & ["breeze" ] ;
static CAN_WEAR_HORSE_ARMOR_TAG_LIST : & [& str ] = & ["horse" ,
"zombie_horse" ] ;
static CAN_WEAR_NAUTILUS_ARMOR_TAG_LIST : & [& str ] = & ["nautilus" ,
"zombie_nautilus" ] ;
static CANDIDATE_FOR_IRON_GOLEM_GIFT_TAG_LIST : & [& str ] = & ["villager" ,
"copper_golem" ] ;
static CANNOT_BE_AGE_LOCKED_TAG_LIST : & [& str ] = & ["zombie_horse" ,
"skeleton_horse" ,
"villager" ] ;
static CANNOT_BE_DISMOUNTED_BY_ITEM_USAGE_TAG_LIST : & [& str ] = & ["interaction" ] ;
static CANNOT_BE_PUSHED_ONTO_BOATS_TAG_LIST : & [& str ] = & ["player" ,
"elder_guardian" ,
"cod" ,
"pufferfish" ,
"salmon" ,
"tropical_fish" ,
"dolphin" ,
"squid" ,
"glow_squid" ,
"tadpole" ,
"creaking" ,
"nautilus" ,
"zombie_nautilus" ,
"sulfur_cube" ] ;
static DEFLECTS_PROJECTILES_TAG_LIST : & [& str ] = & ["breeze" ] ;
static DISMOUNTS_UNDERWATER_TAG_LIST : & [& str ] = & ["camel" ,
"chicken" ,
"donkey" ,
"happy_ghast" ,
"horse" ,
"llama" ,
"mule" ,
"pig" ,
"ravager" ,
"spider" ,
"strider" ,
"trader_llama" ,
"zombie_horse" ] ;
static FALL_DAMAGE_IMMUNE_TAG_LIST : & [& str ] = & ["copper_golem" ,
"iron_golem" ,
"snow_golem" ,
"shulker" ,
"allay" ,
"bat" ,
"bee" ,
"blaze" ,
"cat" ,
"chicken" ,
"ghast" ,
"happy_ghast" ,
"phantom" ,
"magma_cube" ,
"ocelot" ,
"parrot" ,
"wither" ,
"breeze" ] ;
static FOLLOWABLE_FRIENDLY_MOBS_TAG_LIST : & [& str ] = & ["armadillo" ,
"bee" ,
"camel" ,
"cat" ,
"chicken" ,
"cow" ,
"donkey" ,
"fox" ,
"goat" ,
"happy_ghast" ,
"horse" ,
"skeleton_horse" ,
"llama" ,
"mule" ,
"ocelot" ,
"panda" ,
"parrot" ,
"pig" ,
"polar_bear" ,
"rabbit" ,
"sheep" ,
"sniffer" ,
"strider" ,
"villager" ,
"wolf" ] ;
static FREEZE_HURTS_EXTRA_TYPES_TAG_LIST : & [& str ] = & ["strider" ,
"blaze" ,
"magma_cube" ] ;
static FREEZE_IMMUNE_ENTITY_TYPES_TAG_LIST : & [& str ] = & ["stray" ,
"polar_bear" ,
"snow_golem" ,
"wither" ] ;
static FROG_FOOD_TAG_LIST : & [& str ] = & ["slime" ,
"magma_cube" ] ;
static IGNORES_POISON_AND_REGEN_TAG_LIST : & [& str ] = & ["skeleton" ,
"stray" ,
"wither_skeleton" ,
"skeleton_horse" ,
"bogged" ,
"parched" ,
"zombie_horse" ,
"camel_husk" ,
"zombie" ,
"zombie_villager" ,
"zombified_piglin" ,
"zoglin" ,
"drowned" ,
"husk" ,
"zombie_nautilus" ,
"wither" ,
"phantom" ] ;
static ILLAGER_TAG_LIST : & [& str ] = & ["evoker" ,
"illusioner" ,
"pillager" ,
"vindicator" ] ;
static ILLAGER_FRIENDS_TAG_LIST : & [& str ] = & ["evoker" ,
"illusioner" ,
"pillager" ,
"vindicator" ] ;
static IMMUNE_TO_INFESTED_TAG_LIST : & [& str ] = & ["silverfish" ] ;
static IMMUNE_TO_OOZING_TAG_LIST : & [& str ] = & ["slime" ] ;
static IMPACT_PROJECTILES_TAG_LIST : & [& str ] = & ["arrow" ,
"spectral_arrow" ,
"firework_rocket" ,
"snowball" ,
"fireball" ,
"small_fireball" ,
"egg" ,
"trident" ,
"dragon_fireball" ,
"wither_skull" ,
"wind_charge" ,
"breeze_wind_charge" ] ;
static INVERTED_HEALING_AND_HARM_TAG_LIST : & [& str ] = & ["skeleton" ,
"stray" ,
"wither_skeleton" ,
"skeleton_horse" ,
"bogged" ,
"parched" ,
"zombie_horse" ,
"camel_husk" ,
"zombie" ,
"zombie_villager" ,
"zombified_piglin" ,
"zoglin" ,
"drowned" ,
"husk" ,
"zombie_nautilus" ,
"wither" ,
"phantom" ] ;
static NAUTILUS_HOSTILES_TAG_LIST : & [& str ] = & ["pufferfish" ] ;
static NO_ANGER_FROM_WIND_CHARGE_TAG_LIST : & [& str ] = & ["breeze" ,
"skeleton" ,
"bogged" ,
"stray" ,
"zombie" ,
"husk" ,
"spider" ,
"cave_spider" ,
"slime" ] ;
static NON_CONTROLLING_RIDER_TAG_LIST : & [& str ] = & ["slime" ,
"magma_cube" ,
"sulfur_cube" ] ;
static NOT_AFFECTED_BY_GEYSERS_TAG_LIST : & [& str ] = & ["ender_dragon" ] ;
static NOT_SCARY_FOR_PUFFERFISH_TAG_LIST : & [& str ] = & ["turtle" ,
"guardian" ,
"elder_guardian" ,
"cod" ,
"pufferfish" ,
"salmon" ,
"tropical_fish" ,
"dolphin" ,
"squid" ,
"glow_squid" ,
"tadpole" ,
"nautilus" ,
"zombie_nautilus" ,
"sulfur_cube" ] ;
static POWDER_SNOW_WALKABLE_MOBS_TAG_LIST : & [& str ] = & ["rabbit" ,
"endermite" ,
"silverfish" ,
"fox" ] ;
static RAIDERS_TAG_LIST : & [& str ] = & ["evoker" ,
"pillager" ,
"ravager" ,
"vindicator" ,
"illusioner" ,
"witch" ] ;
static REDIRECTABLE_PROJECTILE_TAG_LIST : & [& str ] = & ["fireball" ,
"wind_charge" ,
"breeze_wind_charge" ] ;
static SENSITIVE_TO_BANE_OF_ARTHROPODS_TAG_LIST : & [& str ] = & ["bee" ,
"endermite" ,
"silverfish" ,
"spider" ,
"cave_spider" ] ;
static SENSITIVE_TO_IMPALING_TAG_LIST : & [& str ] = & ["turtle" ,
"axolotl" ,
"guardian" ,
"elder_guardian" ,
"cod" ,
"pufferfish" ,
"salmon" ,
"tropical_fish" ,
"dolphin" ,
"squid" ,
"glow_squid" ,
"tadpole" ,
"nautilus" ,
"zombie_nautilus" ] ;
static SENSITIVE_TO_SMITE_TAG_LIST : & [& str ] = & ["skeleton" ,
"stray" ,
"wither_skeleton" ,
"skeleton_horse" ,
"bogged" ,
"parched" ,
"zombie_horse" ,
"camel_husk" ,
"zombie" ,
"zombie_villager" ,
"zombified_piglin" ,
"zoglin" ,
"drowned" ,
"husk" ,
"zombie_nautilus" ,
"wither" ,
"phantom" ] ;
static SKELETONS_TAG_LIST : & [& str ] = & ["skeleton" ,
"stray" ,
"wither_skeleton" ,
"skeleton_horse" ,
"bogged" ,
"parched" ] ;
static UNDEAD_TAG_LIST : & [& str ] = & ["skeleton" ,
"stray" ,
"wither_skeleton" ,
"skeleton_horse" ,
"bogged" ,
"parched" ,
"zombie_horse" ,
"camel_husk" ,
"zombie" ,
"zombie_villager" ,
"zombified_piglin" ,
"zoglin" ,
"drowned" ,
"husk" ,
"zombie_nautilus" ,
"wither" ,
"phantom" ] ;
static WITHER_FRIENDS_TAG_LIST : & [& str ] = & ["skeleton" ,
"stray" ,
"wither_skeleton" ,
"skeleton_horse" ,
"bogged" ,
"parched" ,
"zombie_horse" ,
"camel_husk" ,
"zombie" ,
"zombie_villager" ,
"zombified_piglin" ,
"zoglin" ,
"drowned" ,
"husk" ,
"zombie_nautilus" ,
"wither" ,
"phantom" ] ;
static ZOMBIES_TAG_LIST : & [& str ] = & ["zombie_horse" ,
"camel_husk" ,
"zombie" ,
"zombie_villager" ,
"zombified_piglin" ,
"zoglin" ,
"drowned" ,
"husk" ,
"zombie_nautilus" ] ;
pub struct EntityTypeTag {} impl EntityTypeTag {pub const ACCEPTS_IRON_GOLEM_GIFT : Identifier = Identifier :: vanilla_static ("accepts_iron_golem_gift" ) ;
pub const AQUATIC : Identifier = Identifier :: vanilla_static ("aquatic" ) ;
pub const ARROWS : Identifier = Identifier :: vanilla_static ("arrows" ) ;
pub const ARTHROPOD : Identifier = Identifier :: vanilla_static ("arthropod" ) ;
pub const AXOLOTL_ALWAYS_HOSTILES : Identifier = Identifier :: vanilla_static ("axolotl_always_hostiles" ) ;
pub const AXOLOTL_HUNT_TARGETS : Identifier = Identifier :: vanilla_static ("axolotl_hunt_targets" ) ;
pub const BEEHIVE_INHABITORS : Identifier = Identifier :: vanilla_static ("beehive_inhabitors" ) ;
pub const BOAT : Identifier = Identifier :: vanilla_static ("boat" ) ;
pub const BURN_IN_DAYLIGHT : Identifier = Identifier :: vanilla_static ("burn_in_daylight" ) ;
pub const CAN_BREATHE_UNDER_WATER : Identifier = Identifier :: vanilla_static ("can_breathe_under_water" ) ;
pub const CAN_EQUIP_HARNESS : Identifier = Identifier :: vanilla_static ("can_equip_harness" ) ;
pub const CAN_EQUIP_SADDLE : Identifier = Identifier :: vanilla_static ("can_equip_saddle" ) ;
pub const CAN_FLOAT_WHILE_RIDDEN : Identifier = Identifier :: vanilla_static ("can_float_while_ridden" ) ;
pub const CAN_TURN_IN_BOATS : Identifier = Identifier :: vanilla_static ("can_turn_in_boats" ) ;
pub const CAN_WEAR_HORSE_ARMOR : Identifier = Identifier :: vanilla_static ("can_wear_horse_armor" ) ;
pub const CAN_WEAR_NAUTILUS_ARMOR : Identifier = Identifier :: vanilla_static ("can_wear_nautilus_armor" ) ;
pub const CANDIDATE_FOR_IRON_GOLEM_GIFT : Identifier = Identifier :: vanilla_static ("candidate_for_iron_golem_gift" ) ;
pub const CANNOT_BE_AGE_LOCKED : Identifier = Identifier :: vanilla_static ("cannot_be_age_locked" ) ;
pub const CANNOT_BE_DISMOUNTED_BY_ITEM_USAGE : Identifier = Identifier :: vanilla_static ("cannot_be_dismounted_by_item_usage" ) ;
pub const CANNOT_BE_PUSHED_ONTO_BOATS : Identifier = Identifier :: vanilla_static ("cannot_be_pushed_onto_boats" ) ;
pub const DEFLECTS_PROJECTILES : Identifier = Identifier :: vanilla_static ("deflects_projectiles" ) ;
pub const DISMOUNTS_UNDERWATER : Identifier = Identifier :: vanilla_static ("dismounts_underwater" ) ;
pub const FALL_DAMAGE_IMMUNE : Identifier = Identifier :: vanilla_static ("fall_damage_immune" ) ;
pub const FOLLOWABLE_FRIENDLY_MOBS : Identifier = Identifier :: vanilla_static ("followable_friendly_mobs" ) ;
pub const FREEZE_HURTS_EXTRA_TYPES : Identifier = Identifier :: vanilla_static ("freeze_hurts_extra_types" ) ;
pub const FREEZE_IMMUNE_ENTITY_TYPES : Identifier = Identifier :: vanilla_static ("freeze_immune_entity_types" ) ;
pub const FROG_FOOD : Identifier = Identifier :: vanilla_static ("frog_food" ) ;
pub const IGNORES_POISON_AND_REGEN : Identifier = Identifier :: vanilla_static ("ignores_poison_and_regen" ) ;
pub const ILLAGER : Identifier = Identifier :: vanilla_static ("illager" ) ;
pub const ILLAGER_FRIENDS : Identifier = Identifier :: vanilla_static ("illager_friends" ) ;
pub const IMMUNE_TO_INFESTED : Identifier = Identifier :: vanilla_static ("immune_to_infested" ) ;
pub const IMMUNE_TO_OOZING : Identifier = Identifier :: vanilla_static ("immune_to_oozing" ) ;
pub const IMPACT_PROJECTILES : Identifier = Identifier :: vanilla_static ("impact_projectiles" ) ;
pub const INVERTED_HEALING_AND_HARM : Identifier = Identifier :: vanilla_static ("inverted_healing_and_harm" ) ;
pub const NAUTILUS_HOSTILES : Identifier = Identifier :: vanilla_static ("nautilus_hostiles" ) ;
pub const NO_ANGER_FROM_WIND_CHARGE : Identifier = Identifier :: vanilla_static ("no_anger_from_wind_charge" ) ;
pub const NON_CONTROLLING_RIDER : Identifier = Identifier :: vanilla_static ("non_controlling_rider" ) ;
pub const NOT_AFFECTED_BY_GEYSERS : Identifier = Identifier :: vanilla_static ("not_affected_by_geysers" ) ;
pub const NOT_SCARY_FOR_PUFFERFISH : Identifier = Identifier :: vanilla_static ("not_scary_for_pufferfish" ) ;
pub const POWDER_SNOW_WALKABLE_MOBS : Identifier = Identifier :: vanilla_static ("powder_snow_walkable_mobs" ) ;
pub const RAIDERS : Identifier = Identifier :: vanilla_static ("raiders" ) ;
pub const REDIRECTABLE_PROJECTILE : Identifier = Identifier :: vanilla_static ("redirectable_projectile" ) ;
pub const SENSITIVE_TO_BANE_OF_ARTHROPODS : Identifier = Identifier :: vanilla_static ("sensitive_to_bane_of_arthropods" ) ;
pub const SENSITIVE_TO_IMPALING : Identifier = Identifier :: vanilla_static ("sensitive_to_impaling" ) ;
pub const SENSITIVE_TO_SMITE : Identifier = Identifier :: vanilla_static ("sensitive_to_smite" ) ;
pub const SKELETONS : Identifier = Identifier :: vanilla_static ("skeletons" ) ;
pub const UNDEAD : Identifier = Identifier :: vanilla_static ("undead" ) ;
pub const WITHER_FRIENDS : Identifier = Identifier :: vanilla_static ("wither_friends" ) ;
pub const ZOMBIES : Identifier = Identifier :: vanilla_static ("zombies" ) ;
pub fn register_entity_type_tags (registry : & mut EntityTypeRegistry ) {registry . register_tag (Self :: ACCEPTS_IRON_GOLEM_GIFT ,
ACCEPTS_IRON_GOLEM_GIFT_TAG_LIST ) ;
registry . register_tag (Self :: AQUATIC ,
AQUATIC_TAG_LIST ) ;
registry . register_tag (Self :: ARROWS ,
ARROWS_TAG_LIST ) ;
registry . register_tag (Self :: ARTHROPOD ,
ARTHROPOD_TAG_LIST ) ;
registry . register_tag (Self :: AXOLOTL_ALWAYS_HOSTILES ,
AXOLOTL_ALWAYS_HOSTILES_TAG_LIST ) ;
registry . register_tag (Self :: AXOLOTL_HUNT_TARGETS ,
AXOLOTL_HUNT_TARGETS_TAG_LIST ) ;
registry . register_tag (Self :: BEEHIVE_INHABITORS ,
BEEHIVE_INHABITORS_TAG_LIST ) ;
registry . register_tag (Self :: BOAT ,
BOAT_TAG_LIST ) ;
registry . register_tag (Self :: BURN_IN_DAYLIGHT ,
BURN_IN_DAYLIGHT_TAG_LIST ) ;
registry . register_tag (Self :: CAN_BREATHE_UNDER_WATER ,
CAN_BREATHE_UNDER_WATER_TAG_LIST ) ;
registry . register_tag (Self :: CAN_EQUIP_HARNESS ,
CAN_EQUIP_HARNESS_TAG_LIST ) ;
registry . register_tag (Self :: CAN_EQUIP_SADDLE ,
CAN_EQUIP_SADDLE_TAG_LIST ) ;
registry . register_tag (Self :: CAN_FLOAT_WHILE_RIDDEN ,
CAN_FLOAT_WHILE_RIDDEN_TAG_LIST ) ;
registry . register_tag (Self :: CAN_TURN_IN_BOATS ,
CAN_TURN_IN_BOATS_TAG_LIST ) ;
registry . register_tag (Self :: CAN_WEAR_HORSE_ARMOR ,
CAN_WEAR_HORSE_ARMOR_TAG_LIST ) ;
registry . register_tag (Self :: CAN_WEAR_NAUTILUS_ARMOR ,
CAN_WEAR_NAUTILUS_ARMOR_TAG_LIST ) ;
registry . register_tag (Self :: CANDIDATE_FOR_IRON_GOLEM_GIFT ,
CANDIDATE_FOR_IRON_GOLEM_GIFT_TAG_LIST ) ;
registry . register_tag (Self :: CANNOT_BE_AGE_LOCKED ,
CANNOT_BE_AGE_LOCKED_TAG_LIST ) ;
registry . register_tag (Self :: CANNOT_BE_DISMOUNTED_BY_ITEM_USAGE ,
CANNOT_BE_DISMOUNTED_BY_ITEM_USAGE_TAG_LIST ) ;
registry . register_tag (Self :: CANNOT_BE_PUSHED_ONTO_BOATS ,
CANNOT_BE_PUSHED_ONTO_BOATS_TAG_LIST ) ;
registry . register_tag (Self :: DEFLECTS_PROJECTILES ,
DEFLECTS_PROJECTILES_TAG_LIST ) ;
registry . register_tag (Self :: DISMOUNTS_UNDERWATER ,
DISMOUNTS_UNDERWATER_TAG_LIST ) ;
registry . register_tag (Self :: FALL_DAMAGE_IMMUNE ,
FALL_DAMAGE_IMMUNE_TAG_LIST ) ;
registry . register_tag (Self :: FOLLOWABLE_FRIENDLY_MOBS ,
FOLLOWABLE_FRIENDLY_MOBS_TAG_LIST ) ;
registry . register_tag (Self :: FREEZE_HURTS_EXTRA_TYPES ,
FREEZE_HURTS_EXTRA_TYPES_TAG_LIST ) ;
registry . register_tag (Self :: FREEZE_IMMUNE_ENTITY_TYPES ,
FREEZE_IMMUNE_ENTITY_TYPES_TAG_LIST ) ;
registry . register_tag (Self :: FROG_FOOD ,
FROG_FOOD_TAG_LIST ) ;
registry . register_tag (Self :: IGNORES_POISON_AND_REGEN ,
IGNORES_POISON_AND_REGEN_TAG_LIST ) ;
registry . register_tag (Self :: ILLAGER ,
ILLAGER_TAG_LIST ) ;
registry . register_tag (Self :: ILLAGER_FRIENDS ,
ILLAGER_FRIENDS_TAG_LIST ) ;
registry . register_tag (Self :: IMMUNE_TO_INFESTED ,
IMMUNE_TO_INFESTED_TAG_LIST ) ;
registry . register_tag (Self :: IMMUNE_TO_OOZING ,
IMMUNE_TO_OOZING_TAG_LIST ) ;
registry . register_tag (Self :: IMPACT_PROJECTILES ,
IMPACT_PROJECTILES_TAG_LIST ) ;
registry . register_tag (Self :: INVERTED_HEALING_AND_HARM ,
INVERTED_HEALING_AND_HARM_TAG_LIST ) ;
registry . register_tag (Self :: NAUTILUS_HOSTILES ,
NAUTILUS_HOSTILES_TAG_LIST ) ;
registry . register_tag (Self :: NO_ANGER_FROM_WIND_CHARGE ,
NO_ANGER_FROM_WIND_CHARGE_TAG_LIST ) ;
registry . register_tag (Self :: NON_CONTROLLING_RIDER ,
NON_CONTROLLING_RIDER_TAG_LIST ) ;
registry . register_tag (Self :: NOT_AFFECTED_BY_GEYSERS ,
NOT_AFFECTED_BY_GEYSERS_TAG_LIST ) ;
registry . register_tag (Self :: NOT_SCARY_FOR_PUFFERFISH ,
NOT_SCARY_FOR_PUFFERFISH_TAG_LIST ) ;
registry . register_tag (Self :: POWDER_SNOW_WALKABLE_MOBS ,
POWDER_SNOW_WALKABLE_MOBS_TAG_LIST ) ;
registry . register_tag (Self :: RAIDERS ,
RAIDERS_TAG_LIST ) ;
registry . register_tag (Self :: REDIRECTABLE_PROJECTILE ,
REDIRECTABLE_PROJECTILE_TAG_LIST ) ;
registry . register_tag (Self :: SENSITIVE_TO_BANE_OF_ARTHROPODS ,
SENSITIVE_TO_BANE_OF_ARTHROPODS_TAG_LIST ) ;
registry . register_tag (Self :: SENSITIVE_TO_IMPALING ,
SENSITIVE_TO_IMPALING_TAG_LIST ) ;
registry . register_tag (Self :: SENSITIVE_TO_SMITE ,
SENSITIVE_TO_SMITE_TAG_LIST ) ;
registry . register_tag (Self :: SKELETONS ,
SKELETONS_TAG_LIST ) ;
registry . register_tag (Self :: UNDEAD ,
UNDEAD_TAG_LIST ) ;
registry . register_tag (Self :: WITHER_FRIENDS ,
WITHER_FRIENDS_TAG_LIST ) ;
registry . register_tag (Self :: ZOMBIES ,
ZOMBIES_TAG_LIST ) ;
} } 