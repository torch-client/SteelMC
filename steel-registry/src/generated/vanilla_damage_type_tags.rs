use crate :: damage_type :: DamageTypeRegistry ;
use crate :: TaggedRegistryExt ;
use steel_utils :: Identifier ;
static ALWAYS_HURTS_ENDER_DRAGONS_TAG_LIST : & [& str ] = & ["fireworks" ,
"explosion" ,
"player_explosion" ,
"bad_respawn_point" ] ;
static ALWAYS_KILLS_ARMOR_STANDS_TAG_LIST : & [& str ] = & ["arrow" ,
"trident" ,
"fireball" ,
"wither_skull" ,
"wind_charge" ] ;
static ALWAYS_MOST_SIGNIFICANT_FALL_TAG_LIST : & [& str ] = & ["out_of_world" ] ;
static ALWAYS_TRIGGERS_SILVERFISH_TAG_LIST : & [& str ] = & ["magic" ] ;
static AVOIDS_GUARDIAN_THORNS_TAG_LIST : & [& str ] = & ["magic" ,
"thorns" ,
"fireworks" ,
"explosion" ,
"player_explosion" ,
"bad_respawn_point" ] ;
static BURN_FROM_STEPPING_TAG_LIST : & [& str ] = & ["campfire" ,
"hot_floor" ,
"sulfur_cube_hot" ] ;
static BURNS_ARMOR_STANDS_TAG_LIST : & [& str ] = & ["on_fire" ] ;
static BYPASSES_ARMOR_TAG_LIST : & [& str ] = & ["on_fire" ,
"in_wall" ,
"cramming" ,
"drown" ,
"fly_into_wall" ,
"generic" ,
"wither" ,
"dragon_breath" ,
"starve" ,
"fall" ,
"ender_pearl" ,
"freeze" ,
"stalagmite" ,
"magic" ,
"indirect_magic" ,
"out_of_world" ,
"generic_kill" ,
"sonic_boom" ,
"outside_border" ] ;
static BYPASSES_COOLDOWN_TAG_LIST : & [& str ] = & [] ;
static BYPASSES_EFFECTS_TAG_LIST : & [& str ] = & ["starve" ] ;
static BYPASSES_ENCHANTMENTS_TAG_LIST : & [& str ] = & ["sonic_boom" ] ;
static BYPASSES_INVULNERABILITY_TAG_LIST : & [& str ] = & ["out_of_world" ,
"generic_kill" ] ;
static BYPASSES_RESISTANCE_TAG_LIST : & [& str ] = & ["out_of_world" ,
"generic_kill" ] ;
static BYPASSES_SHIELD_TAG_LIST : & [& str ] = & ["on_fire" ,
"in_wall" ,
"cramming" ,
"drown" ,
"fly_into_wall" ,
"generic" ,
"wither" ,
"dragon_breath" ,
"starve" ,
"fall" ,
"ender_pearl" ,
"freeze" ,
"stalagmite" ,
"magic" ,
"indirect_magic" ,
"out_of_world" ,
"generic_kill" ,
"sonic_boom" ,
"outside_border" ,
"cactus" ,
"campfire" ,
"dry_out" ,
"falling_anvil" ,
"falling_stalactite" ,
"hot_floor" ,
"sulfur_cube_hot" ,
"in_fire" ,
"lava" ,
"lightning_bolt" ,
"sweet_berry_bush" ] ;
static BYPASSES_WOLF_ARMOR_TAG_LIST : & [& str ] = & ["out_of_world" ,
"generic_kill" ,
"cramming" ,
"drown" ,
"dry_out" ,
"freeze" ,
"in_wall" ,
"indirect_magic" ,
"magic" ,
"outside_border" ,
"starve" ,
"thorns" ,
"wither" ] ;
static CAN_BREAK_ARMOR_STAND_TAG_LIST : & [& str ] = & ["player_explosion" ,
"player_attack" ,
"spear" ,
"mace_smash" ] ;
static DAMAGES_HELMET_TAG_LIST : & [& str ] = & ["falling_anvil" ,
"falling_block" ,
"falling_stalactite" ] ;
static IGNITES_ARMOR_STANDS_TAG_LIST : & [& str ] = & ["in_fire" ,
"campfire" ] ;
static IS_DROWNING_TAG_LIST : & [& str ] = & ["drown" ] ;
static IS_EXPLOSION_TAG_LIST : & [& str ] = & ["fireworks" ,
"explosion" ,
"player_explosion" ,
"bad_respawn_point" ] ;
static IS_FALL_TAG_LIST : & [& str ] = & ["fall" ,
"ender_pearl" ,
"stalagmite" ] ;
static IS_FIRE_TAG_LIST : & [& str ] = & ["in_fire" ,
"campfire" ,
"on_fire" ,
"lava" ,
"hot_floor" ,
"sulfur_cube_hot" ,
"unattributed_fireball" ,
"fireball" ] ;
static IS_FREEZING_TAG_LIST : & [& str ] = & ["freeze" ] ;
static IS_LIGHTNING_TAG_LIST : & [& str ] = & ["lightning_bolt" ] ;
static IS_PLAYER_ATTACK_TAG_LIST : & [& str ] = & ["player_attack" ,
"spear" ,
"mace_smash" ] ;
static IS_PROJECTILE_TAG_LIST : & [& str ] = & ["arrow" ,
"trident" ,
"mob_projectile" ,
"unattributed_fireball" ,
"fireball" ,
"wither_skull" ,
"thrown" ,
"wind_charge" ] ;
static MACE_SMASH_TAG_LIST : & [& str ] = & ["mace_smash" ] ;
static NO_ANGER_TAG_LIST : & [& str ] = & ["mob_attack_no_aggro" ] ;
static NO_IMPACT_TAG_LIST : & [& str ] = & ["drown" ] ;
static NO_KNOCKBACK_TAG_LIST : & [& str ] = & ["explosion" ,
"player_explosion" ,
"bad_respawn_point" ,
"in_fire" ,
"lightning_bolt" ,
"on_fire" ,
"lava" ,
"hot_floor" ,
"sulfur_cube_hot" ,
"in_wall" ,
"cramming" ,
"drown" ,
"starve" ,
"cactus" ,
"fall" ,
"ender_pearl" ,
"fly_into_wall" ,
"out_of_world" ,
"generic" ,
"magic" ,
"wither" ,
"dragon_breath" ,
"dry_out" ,
"sweet_berry_bush" ,
"freeze" ,
"stalagmite" ,
"outside_border" ,
"generic_kill" ,
"campfire" ,
"spear" ] ;
static NO_WOLF_RETALIATION_TAG_LIST : & [& str ] = & ["sulfur_cube_hot" ] ;
static PANIC_CAUSES_TAG_LIST : & [& str ] = & ["cactus" ,
"freeze" ,
"hot_floor" ,
"sulfur_cube_hot" ,
"in_fire" ,
"lava" ,
"lightning_bolt" ,
"on_fire" ,
"arrow" ,
"dragon_breath" ,
"explosion" ,
"fireball" ,
"fireworks" ,
"indirect_magic" ,
"magic" ,
"mob_attack" ,
"mob_projectile" ,
"player_explosion" ,
"sonic_boom" ,
"sting" ,
"thrown" ,
"trident" ,
"unattributed_fireball" ,
"wind_charge" ,
"wither" ,
"wither_skull" ,
"player_attack" ,
"spear" ,
"mace_smash" ] ;
static PANIC_ENVIRONMENTAL_CAUSES_TAG_LIST : & [& str ] = & ["cactus" ,
"freeze" ,
"hot_floor" ,
"sulfur_cube_hot" ,
"in_fire" ,
"lava" ,
"lightning_bolt" ,
"on_fire" ] ;
static SULFUR_CUBE_WITH_BLOCK_IMMUNE_TO_TAG_LIST : & [& str ] = & ["arrow" ,
"cactus" ,
"dry_out" ,
"fall" ,
"falling_anvil" ,
"falling_block" ,
"falling_stalactite" ,
"freeze" ,
"mace_smash" ,
"hot_floor" ,
"mob_attack" ,
"mob_attack_no_aggro" ,
"mob_projectile" ,
"player_attack" ,
"spear" ,
"spit" ,
"stalagmite" ,
"sting" ,
"sulfur_cube_hot" ,
"sweet_berry_bush" ,
"thrown" ,
"trident" ,
"wind_charge" ,
"fireworks" ,
"explosion" ,
"player_explosion" ,
"bad_respawn_point" ] ;
static WITCH_RESISTANT_TO_TAG_LIST : & [& str ] = & ["magic" ,
"indirect_magic" ,
"sonic_boom" ,
"thorns" ] ;
static WITHER_IMMUNE_TO_TAG_LIST : & [& str ] = & ["drown" ] ;
pub struct DamageTypeTag {} impl DamageTypeTag {pub const ALWAYS_HURTS_ENDER_DRAGONS : Identifier = Identifier :: vanilla_static ("always_hurts_ender_dragons" ) ;
pub const ALWAYS_KILLS_ARMOR_STANDS : Identifier = Identifier :: vanilla_static ("always_kills_armor_stands" ) ;
pub const ALWAYS_MOST_SIGNIFICANT_FALL : Identifier = Identifier :: vanilla_static ("always_most_significant_fall" ) ;
pub const ALWAYS_TRIGGERS_SILVERFISH : Identifier = Identifier :: vanilla_static ("always_triggers_silverfish" ) ;
pub const AVOIDS_GUARDIAN_THORNS : Identifier = Identifier :: vanilla_static ("avoids_guardian_thorns" ) ;
pub const BURN_FROM_STEPPING : Identifier = Identifier :: vanilla_static ("burn_from_stepping" ) ;
pub const BURNS_ARMOR_STANDS : Identifier = Identifier :: vanilla_static ("burns_armor_stands" ) ;
pub const BYPASSES_ARMOR : Identifier = Identifier :: vanilla_static ("bypasses_armor" ) ;
pub const BYPASSES_COOLDOWN : Identifier = Identifier :: vanilla_static ("bypasses_cooldown" ) ;
pub const BYPASSES_EFFECTS : Identifier = Identifier :: vanilla_static ("bypasses_effects" ) ;
pub const BYPASSES_ENCHANTMENTS : Identifier = Identifier :: vanilla_static ("bypasses_enchantments" ) ;
pub const BYPASSES_INVULNERABILITY : Identifier = Identifier :: vanilla_static ("bypasses_invulnerability" ) ;
pub const BYPASSES_RESISTANCE : Identifier = Identifier :: vanilla_static ("bypasses_resistance" ) ;
pub const BYPASSES_SHIELD : Identifier = Identifier :: vanilla_static ("bypasses_shield" ) ;
pub const BYPASSES_WOLF_ARMOR : Identifier = Identifier :: vanilla_static ("bypasses_wolf_armor" ) ;
pub const CAN_BREAK_ARMOR_STAND : Identifier = Identifier :: vanilla_static ("can_break_armor_stand" ) ;
pub const DAMAGES_HELMET : Identifier = Identifier :: vanilla_static ("damages_helmet" ) ;
pub const IGNITES_ARMOR_STANDS : Identifier = Identifier :: vanilla_static ("ignites_armor_stands" ) ;
pub const IS_DROWNING : Identifier = Identifier :: vanilla_static ("is_drowning" ) ;
pub const IS_EXPLOSION : Identifier = Identifier :: vanilla_static ("is_explosion" ) ;
pub const IS_FALL : Identifier = Identifier :: vanilla_static ("is_fall" ) ;
pub const IS_FIRE : Identifier = Identifier :: vanilla_static ("is_fire" ) ;
pub const IS_FREEZING : Identifier = Identifier :: vanilla_static ("is_freezing" ) ;
pub const IS_LIGHTNING : Identifier = Identifier :: vanilla_static ("is_lightning" ) ;
pub const IS_PLAYER_ATTACK : Identifier = Identifier :: vanilla_static ("is_player_attack" ) ;
pub const IS_PROJECTILE : Identifier = Identifier :: vanilla_static ("is_projectile" ) ;
pub const MACE_SMASH : Identifier = Identifier :: vanilla_static ("mace_smash" ) ;
pub const NO_ANGER : Identifier = Identifier :: vanilla_static ("no_anger" ) ;
pub const NO_IMPACT : Identifier = Identifier :: vanilla_static ("no_impact" ) ;
pub const NO_KNOCKBACK : Identifier = Identifier :: vanilla_static ("no_knockback" ) ;
pub const NO_WOLF_RETALIATION : Identifier = Identifier :: vanilla_static ("no_wolf_retaliation" ) ;
pub const PANIC_CAUSES : Identifier = Identifier :: vanilla_static ("panic_causes" ) ;
pub const PANIC_ENVIRONMENTAL_CAUSES : Identifier = Identifier :: vanilla_static ("panic_environmental_causes" ) ;
pub const SULFUR_CUBE_WITH_BLOCK_IMMUNE_TO : Identifier = Identifier :: vanilla_static ("sulfur_cube_with_block_immune_to" ) ;
pub const WITCH_RESISTANT_TO : Identifier = Identifier :: vanilla_static ("witch_resistant_to" ) ;
pub const WITHER_IMMUNE_TO : Identifier = Identifier :: vanilla_static ("wither_immune_to" ) ;
pub fn register_damage_type_tags (registry : & mut DamageTypeRegistry ) {registry . register_tag (Self :: ALWAYS_HURTS_ENDER_DRAGONS ,
ALWAYS_HURTS_ENDER_DRAGONS_TAG_LIST ) ;
registry . register_tag (Self :: ALWAYS_KILLS_ARMOR_STANDS ,
ALWAYS_KILLS_ARMOR_STANDS_TAG_LIST ) ;
registry . register_tag (Self :: ALWAYS_MOST_SIGNIFICANT_FALL ,
ALWAYS_MOST_SIGNIFICANT_FALL_TAG_LIST ) ;
registry . register_tag (Self :: ALWAYS_TRIGGERS_SILVERFISH ,
ALWAYS_TRIGGERS_SILVERFISH_TAG_LIST ) ;
registry . register_tag (Self :: AVOIDS_GUARDIAN_THORNS ,
AVOIDS_GUARDIAN_THORNS_TAG_LIST ) ;
registry . register_tag (Self :: BURN_FROM_STEPPING ,
BURN_FROM_STEPPING_TAG_LIST ) ;
registry . register_tag (Self :: BURNS_ARMOR_STANDS ,
BURNS_ARMOR_STANDS_TAG_LIST ) ;
registry . register_tag (Self :: BYPASSES_ARMOR ,
BYPASSES_ARMOR_TAG_LIST ) ;
registry . register_tag (Self :: BYPASSES_COOLDOWN ,
BYPASSES_COOLDOWN_TAG_LIST ) ;
registry . register_tag (Self :: BYPASSES_EFFECTS ,
BYPASSES_EFFECTS_TAG_LIST ) ;
registry . register_tag (Self :: BYPASSES_ENCHANTMENTS ,
BYPASSES_ENCHANTMENTS_TAG_LIST ) ;
registry . register_tag (Self :: BYPASSES_INVULNERABILITY ,
BYPASSES_INVULNERABILITY_TAG_LIST ) ;
registry . register_tag (Self :: BYPASSES_RESISTANCE ,
BYPASSES_RESISTANCE_TAG_LIST ) ;
registry . register_tag (Self :: BYPASSES_SHIELD ,
BYPASSES_SHIELD_TAG_LIST ) ;
registry . register_tag (Self :: BYPASSES_WOLF_ARMOR ,
BYPASSES_WOLF_ARMOR_TAG_LIST ) ;
registry . register_tag (Self :: CAN_BREAK_ARMOR_STAND ,
CAN_BREAK_ARMOR_STAND_TAG_LIST ) ;
registry . register_tag (Self :: DAMAGES_HELMET ,
DAMAGES_HELMET_TAG_LIST ) ;
registry . register_tag (Self :: IGNITES_ARMOR_STANDS ,
IGNITES_ARMOR_STANDS_TAG_LIST ) ;
registry . register_tag (Self :: IS_DROWNING ,
IS_DROWNING_TAG_LIST ) ;
registry . register_tag (Self :: IS_EXPLOSION ,
IS_EXPLOSION_TAG_LIST ) ;
registry . register_tag (Self :: IS_FALL ,
IS_FALL_TAG_LIST ) ;
registry . register_tag (Self :: IS_FIRE ,
IS_FIRE_TAG_LIST ) ;
registry . register_tag (Self :: IS_FREEZING ,
IS_FREEZING_TAG_LIST ) ;
registry . register_tag (Self :: IS_LIGHTNING ,
IS_LIGHTNING_TAG_LIST ) ;
registry . register_tag (Self :: IS_PLAYER_ATTACK ,
IS_PLAYER_ATTACK_TAG_LIST ) ;
registry . register_tag (Self :: IS_PROJECTILE ,
IS_PROJECTILE_TAG_LIST ) ;
registry . register_tag (Self :: MACE_SMASH ,
MACE_SMASH_TAG_LIST ) ;
registry . register_tag (Self :: NO_ANGER ,
NO_ANGER_TAG_LIST ) ;
registry . register_tag (Self :: NO_IMPACT ,
NO_IMPACT_TAG_LIST ) ;
registry . register_tag (Self :: NO_KNOCKBACK ,
NO_KNOCKBACK_TAG_LIST ) ;
registry . register_tag (Self :: NO_WOLF_RETALIATION ,
NO_WOLF_RETALIATION_TAG_LIST ) ;
registry . register_tag (Self :: PANIC_CAUSES ,
PANIC_CAUSES_TAG_LIST ) ;
registry . register_tag (Self :: PANIC_ENVIRONMENTAL_CAUSES ,
PANIC_ENVIRONMENTAL_CAUSES_TAG_LIST ) ;
registry . register_tag (Self :: SULFUR_CUBE_WITH_BLOCK_IMMUNE_TO ,
SULFUR_CUBE_WITH_BLOCK_IMMUNE_TO_TAG_LIST ) ;
registry . register_tag (Self :: WITCH_RESISTANT_TO ,
WITCH_RESISTANT_TO_TAG_LIST ) ;
registry . register_tag (Self :: WITHER_IMMUNE_TO ,
WITHER_IMMUNE_TO_TAG_LIST ) ;
} } 