use crate :: potion :: PotionRegistry ;
use crate :: TaggedRegistryExt ;
use steel_utils :: Identifier ;
static DOUSES_FIRE_TAG_LIST : & [& str ] = & ["water" ] ;
static EXTINGUISHES_ENTITIES_TAG_LIST : & [& str ] = & ["water" ] ;
static HURTS_WATER_SENSITIVE_ENTITIES_TAG_LIST : & [& str ] = & ["water" ] ;
static REHYDRATES_AXOLOTLS_TAG_LIST : & [& str ] = & ["water" ] ;
static TRADEABLE_TAG_LIST : & [& str ] = & ["wind_charged" ,
"oozing" ,
"infested" ,
"weaving" ,
"night_vision" ,
"long_night_vision" ,
"invisibility" ,
"long_invisibility" ,
"fire_resistance" ,
"long_fire_resistance" ,
"leaping" ,
"long_leaping" ,
"strong_leaping" ,
"slowness" ,
"long_slowness" ,
"strong_slowness" ,
"turtle_master" ,
"long_turtle_master" ,
"strong_turtle_master" ,
"swiftness" ,
"long_swiftness" ,
"strong_swiftness" ,
"water_breathing" ,
"long_water_breathing" ,
"healing" ,
"strong_healing" ,
"harming" ,
"strong_harming" ,
"poison" ,
"long_poison" ,
"strong_poison" ,
"regeneration" ,
"long_regeneration" ,
"strong_regeneration" ,
"strength" ,
"long_strength" ,
"strong_strength" ,
"weakness" ,
"long_weakness" ,
"slow_falling" ,
"long_slow_falling" ] ;
pub struct PotionTag {} impl PotionTag {pub const DOUSES_FIRE : Identifier = Identifier :: vanilla_static ("douses_fire" ) ;
pub const EXTINGUISHES_ENTITIES : Identifier = Identifier :: vanilla_static ("extinguishes_entities" ) ;
pub const HURTS_WATER_SENSITIVE_ENTITIES : Identifier = Identifier :: vanilla_static ("hurts_water_sensitive_entities" ) ;
pub const REHYDRATES_AXOLOTLS : Identifier = Identifier :: vanilla_static ("rehydrates_axolotls" ) ;
pub const TRADEABLE : Identifier = Identifier :: vanilla_static ("tradeable" ) ;
pub fn register_potion_tags (registry : & mut PotionRegistry ) {registry . register_tag (Self :: DOUSES_FIRE ,
DOUSES_FIRE_TAG_LIST ) ;
registry . register_tag (Self :: EXTINGUISHES_ENTITIES ,
EXTINGUISHES_ENTITIES_TAG_LIST ) ;
registry . register_tag (Self :: HURTS_WATER_SENSITIVE_ENTITIES ,
HURTS_WATER_SENSITIVE_ENTITIES_TAG_LIST ) ;
registry . register_tag (Self :: REHYDRATES_AXOLOTLS ,
REHYDRATES_AXOLOTLS_TAG_LIST ) ;
registry . register_tag (Self :: TRADEABLE ,
TRADEABLE_TAG_LIST ) ;
} } 