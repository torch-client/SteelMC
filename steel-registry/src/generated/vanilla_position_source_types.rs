use crate :: position_source :: {BlockPositionSource ,
EntityPositionSource ,
PositionSourceType ,
PositionSourceTypeRegistry ,
} ;
use std :: borrow :: Cow ;
use steel_utils :: Identifier ;
pub static BLOCK : PositionSourceType = PositionSourceType :: of :: < BlockPositionSource > (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("block" ) } ) ;
pub static ENTITY : PositionSourceType = PositionSourceType :: of :: < EntityPositionSource > (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("entity" ) } ) ;
pub fn register_position_source_types (registry : & mut PositionSourceTypeRegistry ) {registry . register (& BLOCK ) ;
registry . register (& ENTITY ) ;
} 