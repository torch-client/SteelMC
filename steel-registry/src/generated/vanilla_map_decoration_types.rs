use crate :: map_decoration_type :: {MapDecorationType ,
MapDecorationTypeRegistry } ;
use steel_utils :: Identifier ;
pub static PLAYER : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"player" ) ,
Identifier :: new_static ("minecraft" ,
"player" ) ,
false ,
true ,
) ;
pub static FRAME : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"frame" ) ,
Identifier :: new_static ("minecraft" ,
"frame" ) ,
true ,
true ,
) ;
pub static RED_MARKER : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"red_marker" ) ,
Identifier :: new_static ("minecraft" ,
"red_marker" ) ,
false ,
true ,
) ;
pub static BLUE_MARKER : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"blue_marker" ) ,
Identifier :: new_static ("minecraft" ,
"blue_marker" ) ,
false ,
true ,
) ;
pub static TARGET_X : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"target_x" ) ,
Identifier :: new_static ("minecraft" ,
"target_x" ) ,
true ,
false ,
) ;
pub static TARGET_POINT : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"target_point" ) ,
Identifier :: new_static ("minecraft" ,
"target_point" ) ,
true ,
false ,
) ;
pub static PLAYER_OFF_MAP : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"player_off_map" ) ,
Identifier :: new_static ("minecraft" ,
"player_off_map" ) ,
false ,
true ,
) ;
pub static PLAYER_OFF_LIMITS : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"player_off_limits" ) ,
Identifier :: new_static ("minecraft" ,
"player_off_limits" ) ,
false ,
true ,
) ;
pub static MANSION : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"mansion" ) ,
Identifier :: new_static ("minecraft" ,
"woodland_mansion" ) ,
true ,
false ,
) ;
pub static MONUMENT : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"monument" ) ,
Identifier :: new_static ("minecraft" ,
"ocean_monument" ) ,
true ,
false ,
) ;
pub static BANNER_WHITE : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"banner_white" ) ,
Identifier :: new_static ("minecraft" ,
"white_banner" ) ,
true ,
true ,
) ;
pub static BANNER_ORANGE : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"banner_orange" ) ,
Identifier :: new_static ("minecraft" ,
"orange_banner" ) ,
true ,
true ,
) ;
pub static BANNER_MAGENTA : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"banner_magenta" ) ,
Identifier :: new_static ("minecraft" ,
"magenta_banner" ) ,
true ,
true ,
) ;
pub static BANNER_LIGHT_BLUE : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"banner_light_blue" ) ,
Identifier :: new_static ("minecraft" ,
"light_blue_banner" ) ,
true ,
true ,
) ;
pub static BANNER_YELLOW : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"banner_yellow" ) ,
Identifier :: new_static ("minecraft" ,
"yellow_banner" ) ,
true ,
true ,
) ;
pub static BANNER_LIME : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"banner_lime" ) ,
Identifier :: new_static ("minecraft" ,
"lime_banner" ) ,
true ,
true ,
) ;
pub static BANNER_PINK : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"banner_pink" ) ,
Identifier :: new_static ("minecraft" ,
"pink_banner" ) ,
true ,
true ,
) ;
pub static BANNER_GRAY : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"banner_gray" ) ,
Identifier :: new_static ("minecraft" ,
"gray_banner" ) ,
true ,
true ,
) ;
pub static BANNER_LIGHT_GRAY : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"banner_light_gray" ) ,
Identifier :: new_static ("minecraft" ,
"light_gray_banner" ) ,
true ,
true ,
) ;
pub static BANNER_CYAN : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"banner_cyan" ) ,
Identifier :: new_static ("minecraft" ,
"cyan_banner" ) ,
true ,
true ,
) ;
pub static BANNER_PURPLE : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"banner_purple" ) ,
Identifier :: new_static ("minecraft" ,
"purple_banner" ) ,
true ,
true ,
) ;
pub static BANNER_BLUE : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"banner_blue" ) ,
Identifier :: new_static ("minecraft" ,
"blue_banner" ) ,
true ,
true ,
) ;
pub static BANNER_BROWN : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"banner_brown" ) ,
Identifier :: new_static ("minecraft" ,
"brown_banner" ) ,
true ,
true ,
) ;
pub static BANNER_GREEN : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"banner_green" ) ,
Identifier :: new_static ("minecraft" ,
"green_banner" ) ,
true ,
true ,
) ;
pub static BANNER_RED : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"banner_red" ) ,
Identifier :: new_static ("minecraft" ,
"red_banner" ) ,
true ,
true ,
) ;
pub static BANNER_BLACK : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"banner_black" ) ,
Identifier :: new_static ("minecraft" ,
"black_banner" ) ,
true ,
true ,
) ;
pub static RED_X : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"red_x" ) ,
Identifier :: new_static ("minecraft" ,
"red_x" ) ,
true ,
false ,
) ;
pub static VILLAGE_DESERT : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"village_desert" ) ,
Identifier :: new_static ("minecraft" ,
"desert_village" ) ,
true ,
false ,
) ;
pub static VILLAGE_PLAINS : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"village_plains" ) ,
Identifier :: new_static ("minecraft" ,
"plains_village" ) ,
true ,
false ,
) ;
pub static VILLAGE_SAVANNA : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"village_savanna" ) ,
Identifier :: new_static ("minecraft" ,
"savanna_village" ) ,
true ,
false ,
) ;
pub static VILLAGE_SNOWY : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"village_snowy" ) ,
Identifier :: new_static ("minecraft" ,
"snowy_village" ) ,
true ,
false ,
) ;
pub static VILLAGE_TAIGA : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"village_taiga" ) ,
Identifier :: new_static ("minecraft" ,
"taiga_village" ) ,
true ,
false ,
) ;
pub static JUNGLE_TEMPLE : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"jungle_temple" ) ,
Identifier :: new_static ("minecraft" ,
"jungle_temple" ) ,
true ,
false ,
) ;
pub static SWAMP_HUT : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"swamp_hut" ) ,
Identifier :: new_static ("minecraft" ,
"swamp_hut" ) ,
true ,
false ,
) ;
pub static TRIAL_CHAMBERS : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"trial_chambers" ) ,
Identifier :: new_static ("minecraft" ,
"trial_chambers" ) ,
true ,
false ,
) ;
pub static ABANDONED_CAMP : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"abandoned_camp" ) ,
Identifier :: new_static ("minecraft" ,
"abandoned_camp" ) ,
true ,
false ,
) ;
pub static ANCIENT_CITY : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"ancient_city" ) ,
Identifier :: new_static ("minecraft" ,
"ancient_city" ) ,
true ,
false ,
) ;
pub static DESERT_PYRAMID : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"desert_pyramid" ) ,
Identifier :: new_static ("minecraft" ,
"desert_pyramid" ) ,
true ,
false ,
) ;
pub static MINESHAFT : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"mineshaft" ) ,
Identifier :: new_static ("minecraft" ,
"mineshaft" ) ,
true ,
false ,
) ;
pub static OCEAN_RUIN_WARM : MapDecorationType = MapDecorationType :: new (Identifier :: new_static ("minecraft" ,
"ocean_ruin_warm" ) ,
Identifier :: new_static ("minecraft" ,
"warm_ocean_ruins" ) ,
true ,
false ,
) ;
pub fn register_map_decoration_types (registry : & mut MapDecorationTypeRegistry ) {registry . register (& PLAYER ) ;
registry . register (& FRAME ) ;
registry . register (& RED_MARKER ) ;
registry . register (& BLUE_MARKER ) ;
registry . register (& TARGET_X ) ;
registry . register (& TARGET_POINT ) ;
registry . register (& PLAYER_OFF_MAP ) ;
registry . register (& PLAYER_OFF_LIMITS ) ;
registry . register (& MANSION ) ;
registry . register (& MONUMENT ) ;
registry . register (& BANNER_WHITE ) ;
registry . register (& BANNER_ORANGE ) ;
registry . register (& BANNER_MAGENTA ) ;
registry . register (& BANNER_LIGHT_BLUE ) ;
registry . register (& BANNER_YELLOW ) ;
registry . register (& BANNER_LIME ) ;
registry . register (& BANNER_PINK ) ;
registry . register (& BANNER_GRAY ) ;
registry . register (& BANNER_LIGHT_GRAY ) ;
registry . register (& BANNER_CYAN ) ;
registry . register (& BANNER_PURPLE ) ;
registry . register (& BANNER_BLUE ) ;
registry . register (& BANNER_BROWN ) ;
registry . register (& BANNER_GREEN ) ;
registry . register (& BANNER_RED ) ;
registry . register (& BANNER_BLACK ) ;
registry . register (& RED_X ) ;
registry . register (& VILLAGE_DESERT ) ;
registry . register (& VILLAGE_PLAINS ) ;
registry . register (& VILLAGE_SAVANNA ) ;
registry . register (& VILLAGE_SNOWY ) ;
registry . register (& VILLAGE_TAIGA ) ;
registry . register (& JUNGLE_TEMPLE ) ;
registry . register (& SWAMP_HUT ) ;
registry . register (& TRIAL_CHAMBERS ) ;
registry . register (& ABANDONED_CAMP ) ;
registry . register (& ANCIENT_CITY ) ;
registry . register (& DESERT_PYRAMID ) ;
registry . register (& MINESHAFT ) ;
registry . register (& OCEAN_RUIN_WARM ) ;
} 