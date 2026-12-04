use crate :: chicken_sound_variant :: {ChickenSoundVariant ,
ChickenSoundVariantRegistry ,
ChickenAge ,
} ;
use steel_utils :: Identifier ;
pub static CLASSIC : ChickenSoundVariant = ChickenSoundVariant {key : Identifier :: vanilla_static ("classic" ) ,
adult_sounds : ChickenAge {ambient_sound : & crate :: sound_events :: ENTITY_CHICKEN_AMBIENT ,
death_sound : & crate :: sound_events :: ENTITY_CHICKEN_DEATH ,
hurt_sound : & crate :: sound_events :: ENTITY_CHICKEN_HURT ,
step_sound : & crate :: sound_events :: ENTITY_CHICKEN_STEP ,
} ,
baby_sounds : ChickenAge {ambient_sound : & crate :: sound_events :: ENTITY_BABY_CHICKEN_AMBIENT ,
death_sound : & crate :: sound_events :: ENTITY_BABY_CHICKEN_DEATH ,
hurt_sound : & crate :: sound_events :: ENTITY_BABY_CHICKEN_HURT ,
step_sound : & crate :: sound_events :: ENTITY_BABY_CHICKEN_STEP ,
} } ;
pub static PICKY : ChickenSoundVariant = ChickenSoundVariant {key : Identifier :: vanilla_static ("picky" ) ,
adult_sounds : ChickenAge {ambient_sound : & crate :: sound_events :: ENTITY_CHICKEN_PICKY_AMBIENT ,
death_sound : & crate :: sound_events :: ENTITY_CHICKEN_PICKY_DEATH ,
hurt_sound : & crate :: sound_events :: ENTITY_CHICKEN_PICKY_HURT ,
step_sound : & crate :: sound_events :: ENTITY_CHICKEN_STEP ,
} ,
baby_sounds : ChickenAge {ambient_sound : & crate :: sound_events :: ENTITY_BABY_CHICKEN_AMBIENT ,
death_sound : & crate :: sound_events :: ENTITY_BABY_CHICKEN_DEATH ,
hurt_sound : & crate :: sound_events :: ENTITY_BABY_CHICKEN_HURT ,
step_sound : & crate :: sound_events :: ENTITY_BABY_CHICKEN_STEP ,
} } ;
pub fn register_chicken_sound_variants (registry : & mut ChickenSoundVariantRegistry ) {registry . register (& CLASSIC ) ;
registry . register (& PICKY ) ;
} 