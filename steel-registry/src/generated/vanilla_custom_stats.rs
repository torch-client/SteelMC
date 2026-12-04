use crate :: stat :: custom :: {CustomStat ,
CustomStatRegistry } ;
use std :: borrow :: Cow ;
use steel_utils :: Identifier ;
pub static LEAVE_GAME : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("leave_game" ) } ,
} ;
pub static PLAY_TIME : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("play_time" ) } ,
} ;
pub static TOTAL_WORLD_TIME : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("total_world_time" ) } ,
} ;
pub static TIME_SINCE_DEATH : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("time_since_death" ) } ,
} ;
pub static TIME_SINCE_REST : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("time_since_rest" ) } ,
} ;
pub static SNEAK_TIME : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("sneak_time" ) } ,
} ;
pub static WALK_ONE_CM : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("walk_one_cm" ) } ,
} ;
pub static CROUCH_ONE_CM : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("crouch_one_cm" ) } ,
} ;
pub static SPRINT_ONE_CM : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("sprint_one_cm" ) } ,
} ;
pub static WALK_ON_WATER_ONE_CM : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("walk_on_water_one_cm" ) } ,
} ;
pub static FALL_ONE_CM : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("fall_one_cm" ) } ,
} ;
pub static CLIMB_ONE_CM : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("climb_one_cm" ) } ,
} ;
pub static FLY_ONE_CM : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("fly_one_cm" ) } ,
} ;
pub static WALK_UNDER_WATER_ONE_CM : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("walk_under_water_one_cm" ) } ,
} ;
pub static MINECART_ONE_CM : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("minecart_one_cm" ) } ,
} ;
pub static BOAT_ONE_CM : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("boat_one_cm" ) } ,
} ;
pub static PIG_ONE_CM : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("pig_one_cm" ) } ,
} ;
pub static HAPPY_GHAST_ONE_CM : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("happy_ghast_one_cm" ) } ,
} ;
pub static HORSE_ONE_CM : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("horse_one_cm" ) } ,
} ;
pub static AVIATE_ONE_CM : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("aviate_one_cm" ) } ,
} ;
pub static SWIM_ONE_CM : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("swim_one_cm" ) } ,
} ;
pub static STRIDER_ONE_CM : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("strider_one_cm" ) } ,
} ;
pub static NAUTILUS_ONE_CM : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("nautilus_one_cm" ) } ,
} ;
pub static JUMP : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("jump" ) } ,
} ;
pub static DROP : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("drop" ) } ,
} ;
pub static DAMAGE_DEALT : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("damage_dealt" ) } ,
} ;
pub static DAMAGE_DEALT_ABSORBED : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("damage_dealt_absorbed" ) } ,
} ;
pub static DAMAGE_DEALT_RESISTED : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("damage_dealt_resisted" ) } ,
} ;
pub static DAMAGE_TAKEN : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("damage_taken" ) } ,
} ;
pub static DAMAGE_BLOCKED_BY_SHIELD : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("damage_blocked_by_shield" ) } ,
} ;
pub static DAMAGE_ABSORBED : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("damage_absorbed" ) } ,
} ;
pub static DAMAGE_RESISTED : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("damage_resisted" ) } ,
} ;
pub static DEATHS : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("deaths" ) } ,
} ;
pub static MOB_KILLS : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("mob_kills" ) } ,
} ;
pub static ANIMALS_BRED : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("animals_bred" ) } ,
} ;
pub static PLAYER_KILLS : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("player_kills" ) } ,
} ;
pub static FISH_CAUGHT : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("fish_caught" ) } ,
} ;
pub static TALKED_TO_VILLAGER : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("talked_to_villager" ) } ,
} ;
pub static TRADED_WITH_VILLAGER : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("traded_with_villager" ) } ,
} ;
pub static EAT_CAKE_SLICE : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("eat_cake_slice" ) } ,
} ;
pub static FILL_CAULDRON : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("fill_cauldron" ) } ,
} ;
pub static USE_CAULDRON : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("use_cauldron" ) } ,
} ;
pub static CLEAN_ARMOR : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("clean_armor" ) } ,
} ;
pub static CLEAN_BANNER : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("clean_banner" ) } ,
} ;
pub static CLEAN_SHULKER_BOX : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("clean_shulker_box" ) } ,
} ;
pub static INTERACT_WITH_BREWINGSTAND : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("interact_with_brewingstand" ) } ,
} ;
pub static INTERACT_WITH_BEACON : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("interact_with_beacon" ) } ,
} ;
pub static INSPECT_DROPPER : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("inspect_dropper" ) } ,
} ;
pub static INSPECT_HOPPER : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("inspect_hopper" ) } ,
} ;
pub static INSPECT_DISPENSER : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("inspect_dispenser" ) } ,
} ;
pub static PLAY_NOTEBLOCK : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("play_noteblock" ) } ,
} ;
pub static TUNE_NOTEBLOCK : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("tune_noteblock" ) } ,
} ;
pub static POT_FLOWER : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("pot_flower" ) } ,
} ;
pub static TRIGGER_TRAPPED_CHEST : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("trigger_trapped_chest" ) } ,
} ;
pub static OPEN_ENDERCHEST : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("open_enderchest" ) } ,
} ;
pub static ENCHANT_ITEM : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("enchant_item" ) } ,
} ;
pub static PLAY_RECORD : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("play_record" ) } ,
} ;
pub static INTERACT_WITH_FURNACE : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("interact_with_furnace" ) } ,
} ;
pub static INTERACT_WITH_CRAFTING_TABLE : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("interact_with_crafting_table" ) } ,
} ;
pub static OPEN_CHEST : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("open_chest" ) } ,
} ;
pub static SLEEP_IN_BED : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("sleep_in_bed" ) } ,
} ;
pub static SLEEP_IN_STRAW_BED : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("sleep_in_straw_bed" ) } ,
} ;
pub static OPEN_SHULKER_BOX : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("open_shulker_box" ) } ,
} ;
pub static OPEN_BARREL : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("open_barrel" ) } ,
} ;
pub static INTERACT_WITH_BLAST_FURNACE : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("interact_with_blast_furnace" ) } ,
} ;
pub static INTERACT_WITH_SMOKER : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("interact_with_smoker" ) } ,
} ;
pub static INTERACT_WITH_LECTERN : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("interact_with_lectern" ) } ,
} ;
pub static INTERACT_WITH_CAMPFIRE : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("interact_with_campfire" ) } ,
} ;
pub static INTERACT_WITH_CARTOGRAPHY_TABLE : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("interact_with_cartography_table" ) } ,
} ;
pub static INTERACT_WITH_LOOM : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("interact_with_loom" ) } ,
} ;
pub static INTERACT_WITH_STONECUTTER : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("interact_with_stonecutter" ) } ,
} ;
pub static BELL_RING : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("bell_ring" ) } ,
} ;
pub static RAID_TRIGGER : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("raid_trigger" ) } ,
} ;
pub static RAID_WIN : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("raid_win" ) } ,
} ;
pub static INTERACT_WITH_ANVIL : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("interact_with_anvil" ) } ,
} ;
pub static INTERACT_WITH_GRINDSTONE : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("interact_with_grindstone" ) } ,
} ;
pub static TARGET_HIT : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("target_hit" ) } ,
} ;
pub static INTERACT_WITH_SMITHING_TABLE : CustomStat = CustomStat {key : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("interact_with_smithing_table" ) } ,
} ;
pub fn register_custom_stats (registry : & mut CustomStatRegistry ) {registry . register (& LEAVE_GAME ) ;
registry . register (& PLAY_TIME ) ;
registry . register (& TOTAL_WORLD_TIME ) ;
registry . register (& TIME_SINCE_DEATH ) ;
registry . register (& TIME_SINCE_REST ) ;
registry . register (& SNEAK_TIME ) ;
registry . register (& WALK_ONE_CM ) ;
registry . register (& CROUCH_ONE_CM ) ;
registry . register (& SPRINT_ONE_CM ) ;
registry . register (& WALK_ON_WATER_ONE_CM ) ;
registry . register (& FALL_ONE_CM ) ;
registry . register (& CLIMB_ONE_CM ) ;
registry . register (& FLY_ONE_CM ) ;
registry . register (& WALK_UNDER_WATER_ONE_CM ) ;
registry . register (& MINECART_ONE_CM ) ;
registry . register (& BOAT_ONE_CM ) ;
registry . register (& PIG_ONE_CM ) ;
registry . register (& HAPPY_GHAST_ONE_CM ) ;
registry . register (& HORSE_ONE_CM ) ;
registry . register (& AVIATE_ONE_CM ) ;
registry . register (& SWIM_ONE_CM ) ;
registry . register (& STRIDER_ONE_CM ) ;
registry . register (& NAUTILUS_ONE_CM ) ;
registry . register (& JUMP ) ;
registry . register (& DROP ) ;
registry . register (& DAMAGE_DEALT ) ;
registry . register (& DAMAGE_DEALT_ABSORBED ) ;
registry . register (& DAMAGE_DEALT_RESISTED ) ;
registry . register (& DAMAGE_TAKEN ) ;
registry . register (& DAMAGE_BLOCKED_BY_SHIELD ) ;
registry . register (& DAMAGE_ABSORBED ) ;
registry . register (& DAMAGE_RESISTED ) ;
registry . register (& DEATHS ) ;
registry . register (& MOB_KILLS ) ;
registry . register (& ANIMALS_BRED ) ;
registry . register (& PLAYER_KILLS ) ;
registry . register (& FISH_CAUGHT ) ;
registry . register (& TALKED_TO_VILLAGER ) ;
registry . register (& TRADED_WITH_VILLAGER ) ;
registry . register (& EAT_CAKE_SLICE ) ;
registry . register (& FILL_CAULDRON ) ;
registry . register (& USE_CAULDRON ) ;
registry . register (& CLEAN_ARMOR ) ;
registry . register (& CLEAN_BANNER ) ;
registry . register (& CLEAN_SHULKER_BOX ) ;
registry . register (& INTERACT_WITH_BREWINGSTAND ) ;
registry . register (& INTERACT_WITH_BEACON ) ;
registry . register (& INSPECT_DROPPER ) ;
registry . register (& INSPECT_HOPPER ) ;
registry . register (& INSPECT_DISPENSER ) ;
registry . register (& PLAY_NOTEBLOCK ) ;
registry . register (& TUNE_NOTEBLOCK ) ;
registry . register (& POT_FLOWER ) ;
registry . register (& TRIGGER_TRAPPED_CHEST ) ;
registry . register (& OPEN_ENDERCHEST ) ;
registry . register (& ENCHANT_ITEM ) ;
registry . register (& PLAY_RECORD ) ;
registry . register (& INTERACT_WITH_FURNACE ) ;
registry . register (& INTERACT_WITH_CRAFTING_TABLE ) ;
registry . register (& OPEN_CHEST ) ;
registry . register (& SLEEP_IN_BED ) ;
registry . register (& SLEEP_IN_STRAW_BED ) ;
registry . register (& OPEN_SHULKER_BOX ) ;
registry . register (& OPEN_BARREL ) ;
registry . register (& INTERACT_WITH_BLAST_FURNACE ) ;
registry . register (& INTERACT_WITH_SMOKER ) ;
registry . register (& INTERACT_WITH_LECTERN ) ;
registry . register (& INTERACT_WITH_CAMPFIRE ) ;
registry . register (& INTERACT_WITH_CARTOGRAPHY_TABLE ) ;
registry . register (& INTERACT_WITH_LOOM ) ;
registry . register (& INTERACT_WITH_STONECUTTER ) ;
registry . register (& BELL_RING ) ;
registry . register (& RAID_TRIGGER ) ;
registry . register (& RAID_WIN ) ;
registry . register (& INTERACT_WITH_ANVIL ) ;
registry . register (& INTERACT_WITH_GRINDSTONE ) ;
registry . register (& TARGET_HIT ) ;
registry . register (& INTERACT_WITH_SMITHING_TABLE ) ;
} 