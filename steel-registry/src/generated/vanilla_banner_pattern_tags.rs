use crate :: banner_pattern :: BannerPatternRegistry ;
use crate :: TaggedRegistryExt ;
use steel_utils :: Identifier ;
static NO_ITEM_REQUIRED_TAG_LIST : & [& str ] = & ["square_bottom_left" ,
"square_bottom_right" ,
"square_top_left" ,
"square_top_right" ,
"stripe_bottom" ,
"stripe_top" ,
"stripe_left" ,
"stripe_right" ,
"stripe_center" ,
"stripe_middle" ,
"stripe_downright" ,
"stripe_downleft" ,
"small_stripes" ,
"cross" ,
"straight_cross" ,
"triangle_bottom" ,
"triangle_top" ,
"triangles_bottom" ,
"triangles_top" ,
"diagonal_left" ,
"diagonal_up_right" ,
"diagonal_up_left" ,
"diagonal_right" ,
"circle" ,
"rhombus" ,
"half_vertical" ,
"half_horizontal" ,
"half_vertical_right" ,
"half_horizontal_bottom" ,
"border" ,
"gradient" ,
"gradient_up" ] ;
static PATTERN_ITEM_BORDURE_INDENTED_TAG_LIST : & [& str ] = & ["curly_border" ] ;
static PATTERN_ITEM_CREEPER_TAG_LIST : & [& str ] = & ["creeper" ] ;
static PATTERN_ITEM_FIELD_MASONED_TAG_LIST : & [& str ] = & ["bricks" ] ;
static PATTERN_ITEM_FLOW_TAG_LIST : & [& str ] = & ["flow" ] ;
static PATTERN_ITEM_FLOWER_TAG_LIST : & [& str ] = & ["flower" ] ;
static PATTERN_ITEM_GLOBE_TAG_LIST : & [& str ] = & ["globe" ] ;
static PATTERN_ITEM_GUSTER_TAG_LIST : & [& str ] = & ["guster" ] ;
static PATTERN_ITEM_MOJANG_TAG_LIST : & [& str ] = & ["mojang" ] ;
static PATTERN_ITEM_PIGLIN_TAG_LIST : & [& str ] = & ["piglin" ] ;
static PATTERN_ITEM_SKULL_TAG_LIST : & [& str ] = & ["skull" ] ;
pub struct BannerPatternTag {} impl BannerPatternTag {pub const NO_ITEM_REQUIRED : Identifier = Identifier :: vanilla_static ("no_item_required" ) ;
pub const PATTERN_ITEM_BORDURE_INDENTED : Identifier = Identifier :: vanilla_static ("pattern_item/bordure_indented" ) ;
pub const PATTERN_ITEM_CREEPER : Identifier = Identifier :: vanilla_static ("pattern_item/creeper" ) ;
pub const PATTERN_ITEM_FIELD_MASONED : Identifier = Identifier :: vanilla_static ("pattern_item/field_masoned" ) ;
pub const PATTERN_ITEM_FLOW : Identifier = Identifier :: vanilla_static ("pattern_item/flow" ) ;
pub const PATTERN_ITEM_FLOWER : Identifier = Identifier :: vanilla_static ("pattern_item/flower" ) ;
pub const PATTERN_ITEM_GLOBE : Identifier = Identifier :: vanilla_static ("pattern_item/globe" ) ;
pub const PATTERN_ITEM_GUSTER : Identifier = Identifier :: vanilla_static ("pattern_item/guster" ) ;
pub const PATTERN_ITEM_MOJANG : Identifier = Identifier :: vanilla_static ("pattern_item/mojang" ) ;
pub const PATTERN_ITEM_PIGLIN : Identifier = Identifier :: vanilla_static ("pattern_item/piglin" ) ;
pub const PATTERN_ITEM_SKULL : Identifier = Identifier :: vanilla_static ("pattern_item/skull" ) ;
pub fn register_banner_pattern_tags (registry : & mut BannerPatternRegistry ) {registry . register_tag (Self :: NO_ITEM_REQUIRED ,
NO_ITEM_REQUIRED_TAG_LIST ) ;
registry . register_tag (Self :: PATTERN_ITEM_BORDURE_INDENTED ,
PATTERN_ITEM_BORDURE_INDENTED_TAG_LIST ) ;
registry . register_tag (Self :: PATTERN_ITEM_CREEPER ,
PATTERN_ITEM_CREEPER_TAG_LIST ) ;
registry . register_tag (Self :: PATTERN_ITEM_FIELD_MASONED ,
PATTERN_ITEM_FIELD_MASONED_TAG_LIST ) ;
registry . register_tag (Self :: PATTERN_ITEM_FLOW ,
PATTERN_ITEM_FLOW_TAG_LIST ) ;
registry . register_tag (Self :: PATTERN_ITEM_FLOWER ,
PATTERN_ITEM_FLOWER_TAG_LIST ) ;
registry . register_tag (Self :: PATTERN_ITEM_GLOBE ,
PATTERN_ITEM_GLOBE_TAG_LIST ) ;
registry . register_tag (Self :: PATTERN_ITEM_GUSTER ,
PATTERN_ITEM_GUSTER_TAG_LIST ) ;
registry . register_tag (Self :: PATTERN_ITEM_MOJANG ,
PATTERN_ITEM_MOJANG_TAG_LIST ) ;
registry . register_tag (Self :: PATTERN_ITEM_PIGLIN ,
PATTERN_ITEM_PIGLIN_TAG_LIST ) ;
registry . register_tag (Self :: PATTERN_ITEM_SKULL ,
PATTERN_ITEM_SKULL_TAG_LIST ) ;
} } 