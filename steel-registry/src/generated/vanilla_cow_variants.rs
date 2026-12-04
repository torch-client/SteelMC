use crate :: cow_variant :: {CowVariant ,
CowVariantRegistry ,
CowModelType ,
} ;
use steel_utils :: Identifier ;
use std :: borrow :: Cow ;
use crate :: shared_structs :: {SpawnConditionEntry ,
BiomeCondition } ;
pub static COLD : CowVariant = CowVariant {key : Identifier :: vanilla_static ("cold" ) ,
asset_id : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("entity/cow/cow_cold" ) } ,
baby_asset_id : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("entity/cow/cow_cold_baby" ) } ,
model : CowModelType :: Cold ,
spawn_conditions : & [SpawnConditionEntry {priority : 1i32 ,
condition : Some (BiomeCondition {condition_type : "minecraft:biome" ,
biomes : crate :: shared_structs :: BiomeConditionTarget :: Tag (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("spawns_cold_variant_farm_animals" ) } ) ,
} ) ,
} ] ,
} ;
pub static TEMPERATE : CowVariant = CowVariant {key : Identifier :: vanilla_static ("temperate" ) ,
asset_id : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("entity/cow/cow_temperate" ) } ,
baby_asset_id : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("entity/cow/cow_temperate_baby" ) } ,
model : CowModelType :: Normal ,
spawn_conditions : & [SpawnConditionEntry {priority : 0i32 ,
condition : None ,
} ] ,
} ;
pub static WARM : CowVariant = CowVariant {key : Identifier :: vanilla_static ("warm" ) ,
asset_id : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("entity/cow/cow_warm" ) } ,
baby_asset_id : Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("entity/cow/cow_warm_baby" ) } ,
model : CowModelType :: Warm ,
spawn_conditions : & [SpawnConditionEntry {priority : 1i32 ,
condition : Some (BiomeCondition {condition_type : "minecraft:biome" ,
biomes : crate :: shared_structs :: BiomeConditionTarget :: Tag (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("spawns_warm_variant_farm_animals" ) } ) ,
} ) ,
} ] ,
} ;
pub fn register_cow_variants (registry : & mut CowVariantRegistry ) {registry . register (& COLD ) ;
registry . register (& TEMPERATE ) ;
registry . register (& WARM ) ;
} 