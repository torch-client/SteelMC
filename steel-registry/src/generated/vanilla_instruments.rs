use crate :: instrument :: {Instrument ,
InstrumentRegistry ,
InstrumentValue ,
} ;
use crate :: sound_event :: SoundEventHolder ;
use steel_utils :: Identifier ;
use text_components :: {TextComponent ,
translation :: TranslatedMessage } ;
pub static ADMIRE_GOAT_HORN : Instrument = Instrument :: new (Identifier :: vanilla_static ("admire_goat_horn" ) ,
InstrumentValue :: from_validated_parts (SoundEventHolder :: registry (& crate :: sound_events :: ITEM_GOAT_HORN_SOUND_4 ) ,
7f32 ,
256f32 ,
TextComponent :: translated (TranslatedMessage :: new ("instrument.minecraft.admire_goat_horn" ,
None ) ) ,
) ,
) ;
pub static CALL_GOAT_HORN : Instrument = Instrument :: new (Identifier :: vanilla_static ("call_goat_horn" ) ,
InstrumentValue :: from_validated_parts (SoundEventHolder :: registry (& crate :: sound_events :: ITEM_GOAT_HORN_SOUND_5 ) ,
7f32 ,
256f32 ,
TextComponent :: translated (TranslatedMessage :: new ("instrument.minecraft.call_goat_horn" ,
None ) ) ,
) ,
) ;
pub static DREAM_GOAT_HORN : Instrument = Instrument :: new (Identifier :: vanilla_static ("dream_goat_horn" ) ,
InstrumentValue :: from_validated_parts (SoundEventHolder :: registry (& crate :: sound_events :: ITEM_GOAT_HORN_SOUND_7 ) ,
7f32 ,
256f32 ,
TextComponent :: translated (TranslatedMessage :: new ("instrument.minecraft.dream_goat_horn" ,
None ) ) ,
) ,
) ;
pub static FEEL_GOAT_HORN : Instrument = Instrument :: new (Identifier :: vanilla_static ("feel_goat_horn" ) ,
InstrumentValue :: from_validated_parts (SoundEventHolder :: registry (& crate :: sound_events :: ITEM_GOAT_HORN_SOUND_3 ) ,
7f32 ,
256f32 ,
TextComponent :: translated (TranslatedMessage :: new ("instrument.minecraft.feel_goat_horn" ,
None ) ) ,
) ,
) ;
pub static PONDER_GOAT_HORN : Instrument = Instrument :: new (Identifier :: vanilla_static ("ponder_goat_horn" ) ,
InstrumentValue :: from_validated_parts (SoundEventHolder :: registry (& crate :: sound_events :: ITEM_GOAT_HORN_SOUND_0 ) ,
7f32 ,
256f32 ,
TextComponent :: translated (TranslatedMessage :: new ("instrument.minecraft.ponder_goat_horn" ,
None ) ) ,
) ,
) ;
pub static SEEK_GOAT_HORN : Instrument = Instrument :: new (Identifier :: vanilla_static ("seek_goat_horn" ) ,
InstrumentValue :: from_validated_parts (SoundEventHolder :: registry (& crate :: sound_events :: ITEM_GOAT_HORN_SOUND_2 ) ,
7f32 ,
256f32 ,
TextComponent :: translated (TranslatedMessage :: new ("instrument.minecraft.seek_goat_horn" ,
None ) ) ,
) ,
) ;
pub static SING_GOAT_HORN : Instrument = Instrument :: new (Identifier :: vanilla_static ("sing_goat_horn" ) ,
InstrumentValue :: from_validated_parts (SoundEventHolder :: registry (& crate :: sound_events :: ITEM_GOAT_HORN_SOUND_1 ) ,
7f32 ,
256f32 ,
TextComponent :: translated (TranslatedMessage :: new ("instrument.minecraft.sing_goat_horn" ,
None ) ) ,
) ,
) ;
pub static YEARN_GOAT_HORN : Instrument = Instrument :: new (Identifier :: vanilla_static ("yearn_goat_horn" ) ,
InstrumentValue :: from_validated_parts (SoundEventHolder :: registry (& crate :: sound_events :: ITEM_GOAT_HORN_SOUND_6 ) ,
7f32 ,
256f32 ,
TextComponent :: translated (TranslatedMessage :: new ("instrument.minecraft.yearn_goat_horn" ,
None ) ) ,
) ,
) ;
pub fn register_instruments (registry : & mut InstrumentRegistry ) {registry . register (& ADMIRE_GOAT_HORN ) ;
registry . register (& CALL_GOAT_HORN ) ;
registry . register (& DREAM_GOAT_HORN ) ;
registry . register (& FEEL_GOAT_HORN ) ;
registry . register (& PONDER_GOAT_HORN ) ;
registry . register (& SEEK_GOAT_HORN ) ;
registry . register (& SING_GOAT_HORN ) ;
registry . register (& YEARN_GOAT_HORN ) ;
} 