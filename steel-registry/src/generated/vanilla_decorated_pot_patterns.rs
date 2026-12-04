use crate :: decorated_pot_pattern :: {DecoratedPotPattern ,
DecoratedPotPatternRegistry ,
DecoratedPotPatternValue ,
} ;
use std :: borrow :: Cow ;
use steel_utils :: Identifier ;
pub static ANGLER : DecoratedPotPattern = DecoratedPotPattern :: new (Identifier :: vanilla_static ("angler" ) ,
DecoratedPotPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("angler_pottery_pattern" ) } ) ,
) ;
pub static ARCHER : DecoratedPotPattern = DecoratedPotPattern :: new (Identifier :: vanilla_static ("archer" ) ,
DecoratedPotPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("archer_pottery_pattern" ) } ) ,
) ;
pub static ARMS_UP : DecoratedPotPattern = DecoratedPotPattern :: new (Identifier :: vanilla_static ("arms_up" ) ,
DecoratedPotPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("arms_up_pottery_pattern" ) } ) ,
) ;
pub static BLADE : DecoratedPotPattern = DecoratedPotPattern :: new (Identifier :: vanilla_static ("blade" ) ,
DecoratedPotPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("blade_pottery_pattern" ) } ) ,
) ;
pub static BREWER : DecoratedPotPattern = DecoratedPotPattern :: new (Identifier :: vanilla_static ("brewer" ) ,
DecoratedPotPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("brewer_pottery_pattern" ) } ) ,
) ;
pub static BURN : DecoratedPotPattern = DecoratedPotPattern :: new (Identifier :: vanilla_static ("burn" ) ,
DecoratedPotPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("burn_pottery_pattern" ) } ) ,
) ;
pub static DANGER : DecoratedPotPattern = DecoratedPotPattern :: new (Identifier :: vanilla_static ("danger" ) ,
DecoratedPotPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("danger_pottery_pattern" ) } ) ,
) ;
pub static EXPLORER : DecoratedPotPattern = DecoratedPotPattern :: new (Identifier :: vanilla_static ("explorer" ) ,
DecoratedPotPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("explorer_pottery_pattern" ) } ) ,
) ;
pub static FLOW : DecoratedPotPattern = DecoratedPotPattern :: new (Identifier :: vanilla_static ("flow" ) ,
DecoratedPotPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("flow_pottery_pattern" ) } ) ,
) ;
pub static FRIEND : DecoratedPotPattern = DecoratedPotPattern :: new (Identifier :: vanilla_static ("friend" ) ,
DecoratedPotPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("friend_pottery_pattern" ) } ) ,
) ;
pub static GUSTER : DecoratedPotPattern = DecoratedPotPattern :: new (Identifier :: vanilla_static ("guster" ) ,
DecoratedPotPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("guster_pottery_pattern" ) } ) ,
) ;
pub static HEART : DecoratedPotPattern = DecoratedPotPattern :: new (Identifier :: vanilla_static ("heart" ) ,
DecoratedPotPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("heart_pottery_pattern" ) } ) ,
) ;
pub static HEARTBREAK : DecoratedPotPattern = DecoratedPotPattern :: new (Identifier :: vanilla_static ("heartbreak" ) ,
DecoratedPotPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("heartbreak_pottery_pattern" ) } ) ,
) ;
pub static HOWL : DecoratedPotPattern = DecoratedPotPattern :: new (Identifier :: vanilla_static ("howl" ) ,
DecoratedPotPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("howl_pottery_pattern" ) } ) ,
) ;
pub static MINER : DecoratedPotPattern = DecoratedPotPattern :: new (Identifier :: vanilla_static ("miner" ) ,
DecoratedPotPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("miner_pottery_pattern" ) } ) ,
) ;
pub static MOURNER : DecoratedPotPattern = DecoratedPotPattern :: new (Identifier :: vanilla_static ("mourner" ) ,
DecoratedPotPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("mourner_pottery_pattern" ) } ) ,
) ;
pub static PLENTY : DecoratedPotPattern = DecoratedPotPattern :: new (Identifier :: vanilla_static ("plenty" ) ,
DecoratedPotPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("plenty_pottery_pattern" ) } ) ,
) ;
pub static PRIZE : DecoratedPotPattern = DecoratedPotPattern :: new (Identifier :: vanilla_static ("prize" ) ,
DecoratedPotPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("prize_pottery_pattern" ) } ) ,
) ;
pub static SCRAPE : DecoratedPotPattern = DecoratedPotPattern :: new (Identifier :: vanilla_static ("scrape" ) ,
DecoratedPotPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("scrape_pottery_pattern" ) } ) ,
) ;
pub static SHEAF : DecoratedPotPattern = DecoratedPotPattern :: new (Identifier :: vanilla_static ("sheaf" ) ,
DecoratedPotPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("sheaf_pottery_pattern" ) } ) ,
) ;
pub static SHELTER : DecoratedPotPattern = DecoratedPotPattern :: new (Identifier :: vanilla_static ("shelter" ) ,
DecoratedPotPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("shelter_pottery_pattern" ) } ) ,
) ;
pub static SKULL : DecoratedPotPattern = DecoratedPotPattern :: new (Identifier :: vanilla_static ("skull" ) ,
DecoratedPotPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("skull_pottery_pattern" ) } ) ,
) ;
pub static SNORT : DecoratedPotPattern = DecoratedPotPattern :: new (Identifier :: vanilla_static ("snort" ) ,
DecoratedPotPatternValue :: new (Identifier {namespace : Cow :: Borrowed ("minecraft" ) ,
path : Cow :: Borrowed ("snort_pottery_pattern" ) } ) ,
) ;
pub fn register_decorated_pot_patterns (registry : & mut DecoratedPotPatternRegistry ) {registry . register (& ANGLER ) ;
registry . register (& ARCHER ) ;
registry . register (& ARMS_UP ) ;
registry . register (& BLADE ) ;
registry . register (& BREWER ) ;
registry . register (& BURN ) ;
registry . register (& DANGER ) ;
registry . register (& EXPLORER ) ;
registry . register (& FLOW ) ;
registry . register (& FRIEND ) ;
registry . register (& GUSTER ) ;
registry . register (& HEART ) ;
registry . register (& HEARTBREAK ) ;
registry . register (& HOWL ) ;
registry . register (& MINER ) ;
registry . register (& MOURNER ) ;
registry . register (& PLENTY ) ;
registry . register (& PRIZE ) ;
registry . register (& SCRAPE ) ;
registry . register (& SHEAF ) ;
registry . register (& SHELTER ) ;
registry . register (& SKULL ) ;
registry . register (& SNORT ) ;
} 