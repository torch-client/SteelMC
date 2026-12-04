use crate :: dialog :: {Dialog ,
DialogVariant ,
DialogRegistry ,
ExitAction } ;
use steel_utils :: Identifier ;
use text_components :: {TextComponent ,
translation :: TranslatedMessage } ;
pub static CUSTOM_OPTIONS : Dialog = Dialog {key : Identifier :: vanilla_static ("custom_options" ) ,
button_width : 310i32 ,
columns : 1i32 ,
exit_action : ExitAction {label : TextComponent :: translated (TranslatedMessage :: new ("gui.back" ,
None ) ) ,
width : 200i32 ,
} ,
external_title : TextComponent :: translated (TranslatedMessage :: new ("menu.custom_options" ,
None ) ) ,
title : TextComponent :: translated (TranslatedMessage :: new ("menu.custom_options.title" ,
None ) ) ,
variant : DialogVariant :: DialogList {dialogs : "#minecraft:pause_screen_additions" } ,
} ;
pub static QUICK_ACTIONS : Dialog = Dialog {key : Identifier :: vanilla_static ("quick_actions" ) ,
button_width : 310i32 ,
columns : 1i32 ,
exit_action : ExitAction {label : TextComponent :: translated (TranslatedMessage :: new ("gui.back" ,
None ) ) ,
width : 200i32 ,
} ,
external_title : TextComponent :: translated (TranslatedMessage :: new ("menu.quick_actions" ,
None ) ) ,
title : TextComponent :: translated (TranslatedMessage :: new ("menu.quick_actions.title" ,
None ) ) ,
variant : DialogVariant :: DialogList {dialogs : "#minecraft:quick_actions" } ,
} ;
pub static SERVER_LINKS : Dialog = Dialog {key : Identifier :: vanilla_static ("server_links" ) ,
button_width : 310i32 ,
columns : 1i32 ,
exit_action : ExitAction {label : TextComponent :: translated (TranslatedMessage :: new ("gui.back" ,
None ) ) ,
width : 200i32 ,
} ,
external_title : TextComponent :: translated (TranslatedMessage :: new ("menu.server_links" ,
None ) ) ,
title : TextComponent :: translated (TranslatedMessage :: new ("menu.server_links.title" ,
None ) ) ,
variant : DialogVariant :: ServerLinks ,
} ;
pub fn register_dialogs (registry : & mut DialogRegistry ) {registry . register (& CUSTOM_OPTIONS ) ;
registry . register (& QUICK_ACTIONS ) ;
registry . register (& SERVER_LINKS ) ;
} 