use crate :: data_components :: components :: {SuspiciousStewEffect ,
SuspiciousStewEffects } ;
use crate :: items :: ItemRef ;
use crate :: {vanilla_items ,
vanilla_mob_effects } ;
# [doc = r" Returns the suspicious stew effects supplied by a flower item." ] # [must_use ] pub fn from_item (item : ItemRef ) -> Option < SuspiciousStewEffects > {if std :: ptr :: eq (item ,
& * vanilla_items :: DANDELION ) {return Some (SuspiciousStewEffects :: new (vec ! [SuspiciousStewEffect :: new (& vanilla_mob_effects :: SATURATION ,
7i32 ) ] ) ) ;
} if std :: ptr :: eq (item ,
& * vanilla_items :: GOLDEN_DANDELION ) {return Some (SuspiciousStewEffects :: new (vec ! [SuspiciousStewEffect :: new (& vanilla_mob_effects :: SATURATION ,
7i32 ) ] ) ) ;
} if std :: ptr :: eq (item ,
& * vanilla_items :: OPEN_EYEBLOSSOM ) {return Some (SuspiciousStewEffects :: new (vec ! [SuspiciousStewEffect :: new (& vanilla_mob_effects :: BLINDNESS ,
220i32 ) ] ) ) ;
} if std :: ptr :: eq (item ,
& * vanilla_items :: CLOSED_EYEBLOSSOM ) {return Some (SuspiciousStewEffects :: new (vec ! [SuspiciousStewEffect :: new (& vanilla_mob_effects :: NAUSEA ,
140i32 ) ] ) ) ;
} if std :: ptr :: eq (item ,
& * vanilla_items :: POPPY ) {return Some (SuspiciousStewEffects :: new (vec ! [SuspiciousStewEffect :: new (& vanilla_mob_effects :: NIGHT_VISION ,
100i32 ) ] ) ) ;
} if std :: ptr :: eq (item ,
& * vanilla_items :: BLUE_ORCHID ) {return Some (SuspiciousStewEffects :: new (vec ! [SuspiciousStewEffect :: new (& vanilla_mob_effects :: SATURATION ,
7i32 ) ] ) ) ;
} if std :: ptr :: eq (item ,
& * vanilla_items :: ALLIUM ) {return Some (SuspiciousStewEffects :: new (vec ! [SuspiciousStewEffect :: new (& vanilla_mob_effects :: FIRE_RESISTANCE ,
60i32 ) ] ) ) ;
} if std :: ptr :: eq (item ,
& * vanilla_items :: AZURE_BLUET ) {return Some (SuspiciousStewEffects :: new (vec ! [SuspiciousStewEffect :: new (& vanilla_mob_effects :: BLINDNESS ,
220i32 ) ] ) ) ;
} if std :: ptr :: eq (item ,
& * vanilla_items :: RED_TULIP ) {return Some (SuspiciousStewEffects :: new (vec ! [SuspiciousStewEffect :: new (& vanilla_mob_effects :: WEAKNESS ,
140i32 ) ] ) ) ;
} if std :: ptr :: eq (item ,
& * vanilla_items :: ORANGE_TULIP ) {return Some (SuspiciousStewEffects :: new (vec ! [SuspiciousStewEffect :: new (& vanilla_mob_effects :: WEAKNESS ,
140i32 ) ] ) ) ;
} if std :: ptr :: eq (item ,
& * vanilla_items :: WHITE_TULIP ) {return Some (SuspiciousStewEffects :: new (vec ! [SuspiciousStewEffect :: new (& vanilla_mob_effects :: WEAKNESS ,
140i32 ) ] ) ) ;
} if std :: ptr :: eq (item ,
& * vanilla_items :: PINK_TULIP ) {return Some (SuspiciousStewEffects :: new (vec ! [SuspiciousStewEffect :: new (& vanilla_mob_effects :: WEAKNESS ,
140i32 ) ] ) ) ;
} if std :: ptr :: eq (item ,
& * vanilla_items :: OXEYE_DAISY ) {return Some (SuspiciousStewEffects :: new (vec ! [SuspiciousStewEffect :: new (& vanilla_mob_effects :: REGENERATION ,
140i32 ) ] ) ) ;
} if std :: ptr :: eq (item ,
& * vanilla_items :: CORNFLOWER ) {return Some (SuspiciousStewEffects :: new (vec ! [SuspiciousStewEffect :: new (& vanilla_mob_effects :: JUMP_BOOST ,
100i32 ) ] ) ) ;
} if std :: ptr :: eq (item ,
& * vanilla_items :: LILY_OF_THE_VALLEY ) {return Some (SuspiciousStewEffects :: new (vec ! [SuspiciousStewEffect :: new (& vanilla_mob_effects :: POISON ,
220i32 ) ] ) ) ;
} if std :: ptr :: eq (item ,
& * vanilla_items :: WITHER_ROSE ) {return Some (SuspiciousStewEffects :: new (vec ! [SuspiciousStewEffect :: new (& vanilla_mob_effects :: WITHER ,
140i32 ) ] ) ) ;
} if std :: ptr :: eq (item ,
& * vanilla_items :: TORCHFLOWER ) {return Some (SuspiciousStewEffects :: new (vec ! [SuspiciousStewEffect :: new (& vanilla_mob_effects :: NIGHT_VISION ,
100i32 ) ] ) ) ;
} None } 