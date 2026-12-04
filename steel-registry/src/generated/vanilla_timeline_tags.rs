use crate :: timeline :: TimelineRegistry ;
use crate :: TaggedRegistryExt ;
use steel_utils :: Identifier ;
static IN_END_TAG_LIST : & [& str ] = & ["villager_schedule" ] ;
static IN_NETHER_TAG_LIST : & [& str ] = & ["villager_schedule" ] ;
static IN_OVERWORLD_TAG_LIST : & [& str ] = & ["villager_schedule" ,
"day" ,
"moon" ,
"early_game" ] ;
static UNIVERSAL_TAG_LIST : & [& str ] = & ["villager_schedule" ] ;
pub struct TimelineTag {} impl TimelineTag {pub const IN_END : Identifier = Identifier :: vanilla_static ("in_end" ) ;
pub const IN_NETHER : Identifier = Identifier :: vanilla_static ("in_nether" ) ;
pub const IN_OVERWORLD : Identifier = Identifier :: vanilla_static ("in_overworld" ) ;
pub const UNIVERSAL : Identifier = Identifier :: vanilla_static ("universal" ) ;
pub fn register_timeline_tags (registry : & mut TimelineRegistry ) {registry . register_tag (Self :: IN_END ,
IN_END_TAG_LIST ) ;
registry . register_tag (Self :: IN_NETHER ,
IN_NETHER_TAG_LIST ) ;
registry . register_tag (Self :: IN_OVERWORLD ,
IN_OVERWORLD_TAG_LIST ) ;
registry . register_tag (Self :: UNIVERSAL ,
UNIVERSAL_TAG_LIST ) ;
} } 