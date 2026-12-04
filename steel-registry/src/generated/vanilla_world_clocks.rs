use crate :: world_clock :: {WorldClock ,
WorldClockRegistry } ;
use steel_utils :: Identifier ;
pub static OVERWORLD : WorldClock = WorldClock {key : Identifier :: vanilla_static ("overworld" ) ,
} ;
pub static THE_END : WorldClock = WorldClock {key : Identifier :: vanilla_static ("the_end" ) ,
} ;
pub fn register_world_clocks (registry : & mut WorldClockRegistry ) {registry . register (& OVERWORLD ) ;
registry . register (& THE_END ) ;
} 