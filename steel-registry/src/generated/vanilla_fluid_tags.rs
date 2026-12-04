use crate :: fluid :: FluidRegistry ;
use crate :: TaggedRegistryExt ;
use steel_utils :: Identifier ;
static AXOLOTL_TRIES_TO_FIND_TAG_LIST : & [& str ] = & ["water" ] ;
static BUBBLE_COLUMN_CAN_OCCUPY_TAG_LIST : & [& str ] = & ["water" ] ;
static DOLPHIN_TRIES_TO_FIND_TAG_LIST : & [& str ] = & ["water" ] ;
static ENTITY_FLOATABLE_TAG_LIST : & [& str ] = & ["water" ,
"flowing_water" ] ;
static FROG_TRIES_TO_FIND_LAND_NEAR_TAG_LIST : & [& str ] = & ["water" ] ;
static LAVA_TAG_LIST : & [& str ] = & ["lava" ,
"flowing_lava" ] ;
static SUPPORTS_FROGSPAWN_TAG_LIST : & [& str ] = & ["water" ] ;
static SUPPORTS_LILY_PAD_TAG_LIST : & [& str ] = & ["water" ] ;
static SUPPORTS_SUGAR_CANE_ADJACENTLY_TAG_LIST : & [& str ] = & ["water" ,
"flowing_water" ] ;
static WATER_TAG_LIST : & [& str ] = & ["water" ,
"flowing_water" ] ;
pub struct FluidTag {} impl FluidTag {pub const AXOLOTL_TRIES_TO_FIND : Identifier = Identifier :: vanilla_static ("axolotl_tries_to_find" ) ;
pub const BUBBLE_COLUMN_CAN_OCCUPY : Identifier = Identifier :: vanilla_static ("bubble_column_can_occupy" ) ;
pub const DOLPHIN_TRIES_TO_FIND : Identifier = Identifier :: vanilla_static ("dolphin_tries_to_find" ) ;
pub const ENTITY_FLOATABLE : Identifier = Identifier :: vanilla_static ("entity_floatable" ) ;
pub const FROG_TRIES_TO_FIND_LAND_NEAR : Identifier = Identifier :: vanilla_static ("frog_tries_to_find_land_near" ) ;
pub const LAVA : Identifier = Identifier :: vanilla_static ("lava" ) ;
pub const SUPPORTS_FROGSPAWN : Identifier = Identifier :: vanilla_static ("supports_frogspawn" ) ;
pub const SUPPORTS_LILY_PAD : Identifier = Identifier :: vanilla_static ("supports_lily_pad" ) ;
pub const SUPPORTS_SUGAR_CANE_ADJACENTLY : Identifier = Identifier :: vanilla_static ("supports_sugar_cane_adjacently" ) ;
pub const WATER : Identifier = Identifier :: vanilla_static ("water" ) ;
pub fn register_fluid_tags (registry : & mut FluidRegistry ) {registry . register_tag (Self :: AXOLOTL_TRIES_TO_FIND ,
AXOLOTL_TRIES_TO_FIND_TAG_LIST ) ;
registry . register_tag (Self :: BUBBLE_COLUMN_CAN_OCCUPY ,
BUBBLE_COLUMN_CAN_OCCUPY_TAG_LIST ) ;
registry . register_tag (Self :: DOLPHIN_TRIES_TO_FIND ,
DOLPHIN_TRIES_TO_FIND_TAG_LIST ) ;
registry . register_tag (Self :: ENTITY_FLOATABLE ,
ENTITY_FLOATABLE_TAG_LIST ) ;
registry . register_tag (Self :: FROG_TRIES_TO_FIND_LAND_NEAR ,
FROG_TRIES_TO_FIND_LAND_NEAR_TAG_LIST ) ;
registry . register_tag (Self :: LAVA ,
LAVA_TAG_LIST ) ;
registry . register_tag (Self :: SUPPORTS_FROGSPAWN ,
SUPPORTS_FROGSPAWN_TAG_LIST ) ;
registry . register_tag (Self :: SUPPORTS_LILY_PAD ,
SUPPORTS_LILY_PAD_TAG_LIST ) ;
registry . register_tag (Self :: SUPPORTS_SUGAR_CANE_ADJACENTLY ,
SUPPORTS_SUGAR_CANE_ADJACENTLY_TAG_LIST ) ;
registry . register_tag (Self :: WATER ,
WATER_TAG_LIST ) ;
} } 