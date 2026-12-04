use crate :: dialog :: DialogRegistry ;
use crate :: TaggedRegistryExt ;
use steel_utils :: Identifier ;
static PAUSE_SCREEN_ADDITIONS_TAG_LIST : & [& str ] = & [] ;
static QUICK_ACTIONS_TAG_LIST : & [& str ] = & [] ;
pub struct DialogTag {} impl DialogTag {pub const PAUSE_SCREEN_ADDITIONS : Identifier = Identifier :: vanilla_static ("pause_screen_additions" ) ;
pub const QUICK_ACTIONS : Identifier = Identifier :: vanilla_static ("quick_actions" ) ;
pub fn register_dialog_tags (registry : & mut DialogRegistry ) {registry . register_tag (Self :: PAUSE_SCREEN_ADDITIONS ,
PAUSE_SCREEN_ADDITIONS_TAG_LIST ) ;
registry . register_tag (Self :: QUICK_ACTIONS ,
QUICK_ACTIONS_TAG_LIST ) ;
} } 