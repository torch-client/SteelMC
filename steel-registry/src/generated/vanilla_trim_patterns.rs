use crate :: trim_pattern :: {TrimPattern ,
TrimPatternRegistry ,
TrimPatternValue } ;
use steel_utils :: Identifier ;
use std :: borrow :: Cow ;
use text_components :: {TextComponent ,
translation :: TranslatedMessage } ;
pub static SENTRY : TrimPattern = TrimPattern :: new (Identifier :: vanilla_static ("sentry" ) ,
TrimPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("sentry" ) } ,
TextComponent :: translated (TranslatedMessage :: new ("trim_pattern.minecraft.sentry" ,
None ) ) ,
false ) ,
) ;
pub static DUNE : TrimPattern = TrimPattern :: new (Identifier :: vanilla_static ("dune" ) ,
TrimPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("dune" ) } ,
TextComponent :: translated (TranslatedMessage :: new ("trim_pattern.minecraft.dune" ,
None ) ) ,
false ) ,
) ;
pub static COAST : TrimPattern = TrimPattern :: new (Identifier :: vanilla_static ("coast" ) ,
TrimPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("coast" ) } ,
TextComponent :: translated (TranslatedMessage :: new ("trim_pattern.minecraft.coast" ,
None ) ) ,
false ) ,
) ;
pub static WILD : TrimPattern = TrimPattern :: new (Identifier :: vanilla_static ("wild" ) ,
TrimPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("wild" ) } ,
TextComponent :: translated (TranslatedMessage :: new ("trim_pattern.minecraft.wild" ,
None ) ) ,
false ) ,
) ;
pub static WARD : TrimPattern = TrimPattern :: new (Identifier :: vanilla_static ("ward" ) ,
TrimPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("ward" ) } ,
TextComponent :: translated (TranslatedMessage :: new ("trim_pattern.minecraft.ward" ,
None ) ) ,
false ) ,
) ;
pub static EYE : TrimPattern = TrimPattern :: new (Identifier :: vanilla_static ("eye" ) ,
TrimPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("eye" ) } ,
TextComponent :: translated (TranslatedMessage :: new ("trim_pattern.minecraft.eye" ,
None ) ) ,
false ) ,
) ;
pub static VEX : TrimPattern = TrimPattern :: new (Identifier :: vanilla_static ("vex" ) ,
TrimPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("vex" ) } ,
TextComponent :: translated (TranslatedMessage :: new ("trim_pattern.minecraft.vex" ,
None ) ) ,
false ) ,
) ;
pub static TIDE : TrimPattern = TrimPattern :: new (Identifier :: vanilla_static ("tide" ) ,
TrimPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("tide" ) } ,
TextComponent :: translated (TranslatedMessage :: new ("trim_pattern.minecraft.tide" ,
None ) ) ,
false ) ,
) ;
pub static SNOUT : TrimPattern = TrimPattern :: new (Identifier :: vanilla_static ("snout" ) ,
TrimPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("snout" ) } ,
TextComponent :: translated (TranslatedMessage :: new ("trim_pattern.minecraft.snout" ,
None ) ) ,
false ) ,
) ;
pub static RIB : TrimPattern = TrimPattern :: new (Identifier :: vanilla_static ("rib" ) ,
TrimPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("rib" ) } ,
TextComponent :: translated (TranslatedMessage :: new ("trim_pattern.minecraft.rib" ,
None ) ) ,
false ) ,
) ;
pub static SPIRE : TrimPattern = TrimPattern :: new (Identifier :: vanilla_static ("spire" ) ,
TrimPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("spire" ) } ,
TextComponent :: translated (TranslatedMessage :: new ("trim_pattern.minecraft.spire" ,
None ) ) ,
false ) ,
) ;
pub static WAYFINDER : TrimPattern = TrimPattern :: new (Identifier :: vanilla_static ("wayfinder" ) ,
TrimPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("wayfinder" ) } ,
TextComponent :: translated (TranslatedMessage :: new ("trim_pattern.minecraft.wayfinder" ,
None ) ) ,
false ) ,
) ;
pub static SHAPER : TrimPattern = TrimPattern :: new (Identifier :: vanilla_static ("shaper" ) ,
TrimPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("shaper" ) } ,
TextComponent :: translated (TranslatedMessage :: new ("trim_pattern.minecraft.shaper" ,
None ) ) ,
false ) ,
) ;
pub static SILENCE : TrimPattern = TrimPattern :: new (Identifier :: vanilla_static ("silence" ) ,
TrimPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("silence" ) } ,
TextComponent :: translated (TranslatedMessage :: new ("trim_pattern.minecraft.silence" ,
None ) ) ,
false ) ,
) ;
pub static RAISER : TrimPattern = TrimPattern :: new (Identifier :: vanilla_static ("raiser" ) ,
TrimPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("raiser" ) } ,
TextComponent :: translated (TranslatedMessage :: new ("trim_pattern.minecraft.raiser" ,
None ) ) ,
false ) ,
) ;
pub static HOST : TrimPattern = TrimPattern :: new (Identifier :: vanilla_static ("host" ) ,
TrimPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("host" ) } ,
TextComponent :: translated (TranslatedMessage :: new ("trim_pattern.minecraft.host" ,
None ) ) ,
false ) ,
) ;
pub static FLOW : TrimPattern = TrimPattern :: new (Identifier :: vanilla_static ("flow" ) ,
TrimPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("flow" ) } ,
TextComponent :: translated (TranslatedMessage :: new ("trim_pattern.minecraft.flow" ,
None ) ) ,
false ) ,
) ;
pub static BOLT : TrimPattern = TrimPattern :: new (Identifier :: vanilla_static ("bolt" ) ,
TrimPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("bolt" ) } ,
TextComponent :: translated (TranslatedMessage :: new ("trim_pattern.minecraft.bolt" ,
None ) ) ,
false ) ,
) ;
pub fn register_trim_patterns (registry : & mut TrimPatternRegistry ) {registry . register (& SENTRY ) ;
registry . register (& DUNE ) ;
registry . register (& COAST ) ;
registry . register (& WILD ) ;
registry . register (& WARD ) ;
registry . register (& EYE ) ;
registry . register (& VEX ) ;
registry . register (& TIDE ) ;
registry . register (& SNOUT ) ;
registry . register (& RIB ) ;
registry . register (& SPIRE ) ;
registry . register (& WAYFINDER ) ;
registry . register (& SHAPER ) ;
registry . register (& SILENCE ) ;
registry . register (& RAISER ) ;
registry . register (& HOST ) ;
registry . register (& FLOW ) ;
registry . register (& BOLT ) ;
} 