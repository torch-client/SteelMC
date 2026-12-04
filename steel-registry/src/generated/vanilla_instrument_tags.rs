use crate :: instrument :: InstrumentRegistry ;
use crate :: TaggedRegistryExt ;
use steel_utils :: Identifier ;
static GOAT_HORNS_TAG_LIST : & [& str ] = & ["ponder_goat_horn" ,
"sing_goat_horn" ,
"seek_goat_horn" ,
"feel_goat_horn" ,
"admire_goat_horn" ,
"call_goat_horn" ,
"yearn_goat_horn" ,
"dream_goat_horn" ] ;
static REGULAR_GOAT_HORNS_TAG_LIST : & [& str ] = & ["ponder_goat_horn" ,
"sing_goat_horn" ,
"seek_goat_horn" ,
"feel_goat_horn" ] ;
static SCREAMING_GOAT_HORNS_TAG_LIST : & [& str ] = & ["admire_goat_horn" ,
"call_goat_horn" ,
"yearn_goat_horn" ,
"dream_goat_horn" ] ;
pub struct InstrumentTag {} impl InstrumentTag {pub const GOAT_HORNS : Identifier = Identifier :: vanilla_static ("goat_horns" ) ;
pub const REGULAR_GOAT_HORNS : Identifier = Identifier :: vanilla_static ("regular_goat_horns" ) ;
pub const SCREAMING_GOAT_HORNS : Identifier = Identifier :: vanilla_static ("screaming_goat_horns" ) ;
pub fn register_instrument_tags (registry : & mut InstrumentRegistry ) {registry . register_tag (Self :: GOAT_HORNS ,
GOAT_HORNS_TAG_LIST ) ;
registry . register_tag (Self :: REGULAR_GOAT_HORNS ,
REGULAR_GOAT_HORNS_TAG_LIST ) ;
registry . register_tag (Self :: SCREAMING_GOAT_HORNS ,
SCREAMING_GOAT_HORNS_TAG_LIST ) ;
} } 