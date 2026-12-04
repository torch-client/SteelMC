use crate :: pig_sound_variant :: {PigSoundVariant ,
PigSoundVariantRegistry ,
PigAge } ;
use steel_utils :: Identifier ;
pub static BIG : PigSoundVariant = PigSoundVariant {key : Identifier :: vanilla_static ("big" ) ,
adult_sounds : PigAge {ambient_sound : & crate :: sound_events :: ENTITY_PIG_BIG_AMBIENT ,
death_sound : & crate :: sound_events :: ENTITY_PIG_BIG_DEATH ,
hurt_sound : & crate :: sound_events :: ENTITY_PIG_BIG_HURT ,
step_sound : & crate :: sound_events :: ENTITY_PIG_STEP ,
eat_sound : & crate :: sound_events :: ENTITY_PIG_BIG_EAT } ,
baby_sounds : PigAge {ambient_sound : & crate :: sound_events :: ENTITY_BABY_PIG_AMBIENT ,
death_sound : & crate :: sound_events :: ENTITY_BABY_PIG_DEATH ,
hurt_sound : & crate :: sound_events :: ENTITY_BABY_PIG_HURT ,
step_sound : & crate :: sound_events :: ENTITY_BABY_PIG_STEP ,
eat_sound : & crate :: sound_events :: ENTITY_BABY_PIG_EAT ,
} } ;
pub static CLASSIC : PigSoundVariant = PigSoundVariant {key : Identifier :: vanilla_static ("classic" ) ,
adult_sounds : PigAge {ambient_sound : & crate :: sound_events :: ENTITY_PIG_AMBIENT ,
death_sound : & crate :: sound_events :: ENTITY_PIG_DEATH ,
hurt_sound : & crate :: sound_events :: ENTITY_PIG_HURT ,
step_sound : & crate :: sound_events :: ENTITY_PIG_STEP ,
eat_sound : & crate :: sound_events :: ENTITY_PIG_EAT } ,
baby_sounds : PigAge {ambient_sound : & crate :: sound_events :: ENTITY_BABY_PIG_AMBIENT ,
death_sound : & crate :: sound_events :: ENTITY_BABY_PIG_DEATH ,
hurt_sound : & crate :: sound_events :: ENTITY_BABY_PIG_HURT ,
step_sound : & crate :: sound_events :: ENTITY_BABY_PIG_STEP ,
eat_sound : & crate :: sound_events :: ENTITY_BABY_PIG_EAT ,
} } ;
pub static MINI : PigSoundVariant = PigSoundVariant {key : Identifier :: vanilla_static ("mini" ) ,
adult_sounds : PigAge {ambient_sound : & crate :: sound_events :: ENTITY_PIG_MINI_AMBIENT ,
death_sound : & crate :: sound_events :: ENTITY_PIG_MINI_DEATH ,
hurt_sound : & crate :: sound_events :: ENTITY_PIG_MINI_HURT ,
step_sound : & crate :: sound_events :: ENTITY_PIG_STEP ,
eat_sound : & crate :: sound_events :: ENTITY_PIG_MINI_EAT } ,
baby_sounds : PigAge {ambient_sound : & crate :: sound_events :: ENTITY_BABY_PIG_AMBIENT ,
death_sound : & crate :: sound_events :: ENTITY_BABY_PIG_DEATH ,
hurt_sound : & crate :: sound_events :: ENTITY_BABY_PIG_HURT ,
step_sound : & crate :: sound_events :: ENTITY_BABY_PIG_STEP ,
eat_sound : & crate :: sound_events :: ENTITY_BABY_PIG_EAT ,
} } ;
pub fn register_pig_sound_variants (registry : & mut PigSoundVariantRegistry ) {registry . register (& BIG ) ;
registry . register (& CLASSIC ) ;
registry . register (& MINI ) ;
} 