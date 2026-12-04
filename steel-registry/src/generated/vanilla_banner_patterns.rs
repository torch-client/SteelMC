use crate :: banner_pattern :: {BannerPattern ,
BannerPatternRegistry ,
BannerPatternValue } ;
use steel_utils :: Identifier ;
use std :: borrow :: Cow ;
pub static BASE : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("base" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("base" ) } ,
Cow :: Borrowed ("block.minecraft.banner.base" ) ) ,
) ;
pub static SQUARE_BOTTOM_LEFT : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("square_bottom_left" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("square_bottom_left" ) } ,
Cow :: Borrowed ("block.minecraft.banner.square_bottom_left" ) ) ,
) ;
pub static SQUARE_BOTTOM_RIGHT : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("square_bottom_right" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("square_bottom_right" ) } ,
Cow :: Borrowed ("block.minecraft.banner.square_bottom_right" ) ) ,
) ;
pub static SQUARE_TOP_LEFT : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("square_top_left" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("square_top_left" ) } ,
Cow :: Borrowed ("block.minecraft.banner.square_top_left" ) ) ,
) ;
pub static SQUARE_TOP_RIGHT : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("square_top_right" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("square_top_right" ) } ,
Cow :: Borrowed ("block.minecraft.banner.square_top_right" ) ) ,
) ;
pub static STRIPE_BOTTOM : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("stripe_bottom" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("stripe_bottom" ) } ,
Cow :: Borrowed ("block.minecraft.banner.stripe_bottom" ) ) ,
) ;
pub static STRIPE_TOP : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("stripe_top" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("stripe_top" ) } ,
Cow :: Borrowed ("block.minecraft.banner.stripe_top" ) ) ,
) ;
pub static STRIPE_LEFT : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("stripe_left" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("stripe_left" ) } ,
Cow :: Borrowed ("block.minecraft.banner.stripe_left" ) ) ,
) ;
pub static STRIPE_RIGHT : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("stripe_right" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("stripe_right" ) } ,
Cow :: Borrowed ("block.minecraft.banner.stripe_right" ) ) ,
) ;
pub static STRIPE_CENTER : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("stripe_center" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("stripe_center" ) } ,
Cow :: Borrowed ("block.minecraft.banner.stripe_center" ) ) ,
) ;
pub static STRIPE_MIDDLE : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("stripe_middle" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("stripe_middle" ) } ,
Cow :: Borrowed ("block.minecraft.banner.stripe_middle" ) ) ,
) ;
pub static STRIPE_DOWNRIGHT : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("stripe_downright" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("stripe_downright" ) } ,
Cow :: Borrowed ("block.minecraft.banner.stripe_downright" ) ) ,
) ;
pub static STRIPE_DOWNLEFT : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("stripe_downleft" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("stripe_downleft" ) } ,
Cow :: Borrowed ("block.minecraft.banner.stripe_downleft" ) ) ,
) ;
pub static SMALL_STRIPES : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("small_stripes" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("small_stripes" ) } ,
Cow :: Borrowed ("block.minecraft.banner.small_stripes" ) ) ,
) ;
pub static CROSS : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("cross" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("cross" ) } ,
Cow :: Borrowed ("block.minecraft.banner.cross" ) ) ,
) ;
pub static STRAIGHT_CROSS : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("straight_cross" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("straight_cross" ) } ,
Cow :: Borrowed ("block.minecraft.banner.straight_cross" ) ) ,
) ;
pub static TRIANGLE_BOTTOM : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("triangle_bottom" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("triangle_bottom" ) } ,
Cow :: Borrowed ("block.minecraft.banner.triangle_bottom" ) ) ,
) ;
pub static TRIANGLE_TOP : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("triangle_top" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("triangle_top" ) } ,
Cow :: Borrowed ("block.minecraft.banner.triangle_top" ) ) ,
) ;
pub static TRIANGLES_BOTTOM : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("triangles_bottom" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("triangles_bottom" ) } ,
Cow :: Borrowed ("block.minecraft.banner.triangles_bottom" ) ) ,
) ;
pub static TRIANGLES_TOP : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("triangles_top" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("triangles_top" ) } ,
Cow :: Borrowed ("block.minecraft.banner.triangles_top" ) ) ,
) ;
pub static DIAGONAL_LEFT : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("diagonal_left" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("diagonal_left" ) } ,
Cow :: Borrowed ("block.minecraft.banner.diagonal_left" ) ) ,
) ;
pub static DIAGONAL_UP_RIGHT : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("diagonal_up_right" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("diagonal_up_right" ) } ,
Cow :: Borrowed ("block.minecraft.banner.diagonal_up_right" ) ) ,
) ;
pub static DIAGONAL_UP_LEFT : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("diagonal_up_left" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("diagonal_up_left" ) } ,
Cow :: Borrowed ("block.minecraft.banner.diagonal_up_left" ) ) ,
) ;
pub static DIAGONAL_RIGHT : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("diagonal_right" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("diagonal_right" ) } ,
Cow :: Borrowed ("block.minecraft.banner.diagonal_right" ) ) ,
) ;
pub static CIRCLE : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("circle" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("circle" ) } ,
Cow :: Borrowed ("block.minecraft.banner.circle" ) ) ,
) ;
pub static RHOMBUS : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("rhombus" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("rhombus" ) } ,
Cow :: Borrowed ("block.minecraft.banner.rhombus" ) ) ,
) ;
pub static HALF_VERTICAL : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("half_vertical" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("half_vertical" ) } ,
Cow :: Borrowed ("block.minecraft.banner.half_vertical" ) ) ,
) ;
pub static HALF_HORIZONTAL : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("half_horizontal" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("half_horizontal" ) } ,
Cow :: Borrowed ("block.minecraft.banner.half_horizontal" ) ) ,
) ;
pub static HALF_VERTICAL_RIGHT : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("half_vertical_right" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("half_vertical_right" ) } ,
Cow :: Borrowed ("block.minecraft.banner.half_vertical_right" ) ) ,
) ;
pub static HALF_HORIZONTAL_BOTTOM : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("half_horizontal_bottom" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("half_horizontal_bottom" ) } ,
Cow :: Borrowed ("block.minecraft.banner.half_horizontal_bottom" ) ) ,
) ;
pub static BORDER : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("border" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("border" ) } ,
Cow :: Borrowed ("block.minecraft.banner.border" ) ) ,
) ;
pub static GRADIENT : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("gradient" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("gradient" ) } ,
Cow :: Borrowed ("block.minecraft.banner.gradient" ) ) ,
) ;
pub static GRADIENT_UP : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("gradient_up" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("gradient_up" ) } ,
Cow :: Borrowed ("block.minecraft.banner.gradient_up" ) ) ,
) ;
pub static BRICKS : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("bricks" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("bricks" ) } ,
Cow :: Borrowed ("block.minecraft.banner.bricks" ) ) ,
) ;
pub static CURLY_BORDER : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("curly_border" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("curly_border" ) } ,
Cow :: Borrowed ("block.minecraft.banner.curly_border" ) ) ,
) ;
pub static GLOBE : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("globe" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("globe" ) } ,
Cow :: Borrowed ("block.minecraft.banner.globe" ) ) ,
) ;
pub static CREEPER : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("creeper" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("creeper" ) } ,
Cow :: Borrowed ("block.minecraft.banner.creeper" ) ) ,
) ;
pub static SKULL : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("skull" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("skull" ) } ,
Cow :: Borrowed ("block.minecraft.banner.skull" ) ) ,
) ;
pub static FLOWER : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("flower" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("flower" ) } ,
Cow :: Borrowed ("block.minecraft.banner.flower" ) ) ,
) ;
pub static MOJANG : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("mojang" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("mojang" ) } ,
Cow :: Borrowed ("block.minecraft.banner.mojang" ) ) ,
) ;
pub static PIGLIN : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("piglin" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("piglin" ) } ,
Cow :: Borrowed ("block.minecraft.banner.piglin" ) ) ,
) ;
pub static FLOW : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("flow" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("flow" ) } ,
Cow :: Borrowed ("block.minecraft.banner.flow" ) ) ,
) ;
pub static GUSTER : BannerPattern = BannerPattern :: new (Identifier :: vanilla_static ("guster" ) ,
BannerPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("guster" ) } ,
Cow :: Borrowed ("block.minecraft.banner.guster" ) ) ,
) ;
pub fn register_banner_patterns (registry : & mut BannerPatternRegistry ) {registry . register (& BASE ) ;
registry . register (& SQUARE_BOTTOM_LEFT ) ;
registry . register (& SQUARE_BOTTOM_RIGHT ) ;
registry . register (& SQUARE_TOP_LEFT ) ;
registry . register (& SQUARE_TOP_RIGHT ) ;
registry . register (& STRIPE_BOTTOM ) ;
registry . register (& STRIPE_TOP ) ;
registry . register (& STRIPE_LEFT ) ;
registry . register (& STRIPE_RIGHT ) ;
registry . register (& STRIPE_CENTER ) ;
registry . register (& STRIPE_MIDDLE ) ;
registry . register (& STRIPE_DOWNRIGHT ) ;
registry . register (& STRIPE_DOWNLEFT ) ;
registry . register (& SMALL_STRIPES ) ;
registry . register (& CROSS ) ;
registry . register (& STRAIGHT_CROSS ) ;
registry . register (& TRIANGLE_BOTTOM ) ;
registry . register (& TRIANGLE_TOP ) ;
registry . register (& TRIANGLES_BOTTOM ) ;
registry . register (& TRIANGLES_TOP ) ;
registry . register (& DIAGONAL_LEFT ) ;
registry . register (& DIAGONAL_UP_RIGHT ) ;
registry . register (& DIAGONAL_UP_LEFT ) ;
registry . register (& DIAGONAL_RIGHT ) ;
registry . register (& CIRCLE ) ;
registry . register (& RHOMBUS ) ;
registry . register (& HALF_VERTICAL ) ;
registry . register (& HALF_HORIZONTAL ) ;
registry . register (& HALF_VERTICAL_RIGHT ) ;
registry . register (& HALF_HORIZONTAL_BOTTOM ) ;
registry . register (& BORDER ) ;
registry . register (& GRADIENT ) ;
registry . register (& GRADIENT_UP ) ;
registry . register (& BRICKS ) ;
registry . register (& CURLY_BORDER ) ;
registry . register (& GLOBE ) ;
registry . register (& CREEPER ) ;
registry . register (& SKULL ) ;
registry . register (& FLOWER ) ;
registry . register (& MOJANG ) ;
registry . register (& PIGLIN ) ;
registry . register (& FLOW ) ;
registry . register (& GUSTER ) ;
} 