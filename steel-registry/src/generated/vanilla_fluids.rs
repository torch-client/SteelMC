use crate :: fluid :: {Fluid ,
FluidRegistry } ;
use steel_utils :: Identifier ;
pub static EMPTY : Fluid = Fluid {key : Identifier :: vanilla_static ("empty" ) ,
is_empty : true ,
is_source : false ,
is_randomly_ticking : false ,
block : Identifier :: vanilla_static ("air" ) ,
source_fluid : None ,
flowing_fluid : None ,
tick_delay : 0u32 ,
explosion_resistance : 0f32 ,
} ;
pub static FLOWING_WATER : Fluid = Fluid {key : Identifier :: vanilla_static ("flowing_water" ) ,
is_empty : false ,
is_source : false ,
is_randomly_ticking : false ,
block : Identifier :: vanilla_static ("water" ) ,
source_fluid : Some (Identifier :: vanilla_static ("water" ) ) ,
flowing_fluid : Some (Identifier :: vanilla_static ("flowing_water" ) ) ,
tick_delay : 5u32 ,
explosion_resistance : 100f32 ,
} ;
pub static WATER : Fluid = Fluid {key : Identifier :: vanilla_static ("water" ) ,
is_empty : false ,
is_source : true ,
is_randomly_ticking : false ,
block : Identifier :: vanilla_static ("water" ) ,
source_fluid : Some (Identifier :: vanilla_static ("water" ) ) ,
flowing_fluid : Some (Identifier :: vanilla_static ("flowing_water" ) ) ,
tick_delay : 5u32 ,
explosion_resistance : 100f32 ,
} ;
pub static FLOWING_LAVA : Fluid = Fluid {key : Identifier :: vanilla_static ("flowing_lava" ) ,
is_empty : false ,
is_source : false ,
is_randomly_ticking : true ,
block : Identifier :: vanilla_static ("lava" ) ,
source_fluid : Some (Identifier :: vanilla_static ("lava" ) ) ,
flowing_fluid : Some (Identifier :: vanilla_static ("flowing_lava" ) ) ,
tick_delay : 30u32 ,
explosion_resistance : 100f32 ,
} ;
pub static LAVA : Fluid = Fluid {key : Identifier :: vanilla_static ("lava" ) ,
is_empty : false ,
is_source : true ,
is_randomly_ticking : true ,
block : Identifier :: vanilla_static ("lava" ) ,
source_fluid : Some (Identifier :: vanilla_static ("lava" ) ) ,
flowing_fluid : Some (Identifier :: vanilla_static ("flowing_lava" ) ) ,
tick_delay : 30u32 ,
explosion_resistance : 100f32 ,
} ;
pub fn register_fluids (registry : & mut FluidRegistry ) {registry . register (& EMPTY ) ;
registry . register (& FLOWING_WATER ) ;
registry . register (& WATER ) ;
registry . register (& FLOWING_LAVA ) ;
registry . register (& LAVA ) ;
} 