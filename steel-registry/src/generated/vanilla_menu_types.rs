use crate :: menu_type :: {MenuType ,
MenuTypeRegistry ,
} ;
use steel_utils :: Identifier ;
pub static GENERIC_9X1 : MenuType = MenuType {key : Identifier :: vanilla_static ("generic_9x1" ) ,
slot_count : 45usize ,
} ;
pub static GENERIC_9X2 : MenuType = MenuType {key : Identifier :: vanilla_static ("generic_9x2" ) ,
slot_count : 54usize ,
} ;
pub static GENERIC_9X3 : MenuType = MenuType {key : Identifier :: vanilla_static ("generic_9x3" ) ,
slot_count : 63usize ,
} ;
pub static GENERIC_9X4 : MenuType = MenuType {key : Identifier :: vanilla_static ("generic_9x4" ) ,
slot_count : 72usize ,
} ;
pub static GENERIC_9X5 : MenuType = MenuType {key : Identifier :: vanilla_static ("generic_9x5" ) ,
slot_count : 81usize ,
} ;
pub static GENERIC_9X6 : MenuType = MenuType {key : Identifier :: vanilla_static ("generic_9x6" ) ,
slot_count : 90usize ,
} ;
pub static GENERIC_3X3 : MenuType = MenuType {key : Identifier :: vanilla_static ("generic_3x3" ) ,
slot_count : 45usize ,
} ;
pub static CRAFTER_3X3 : MenuType = MenuType {key : Identifier :: vanilla_static ("crafter_3x3" ) ,
slot_count : 46usize ,
} ;
pub static ANVIL : MenuType = MenuType {key : Identifier :: vanilla_static ("anvil" ) ,
slot_count : 39usize ,
} ;
pub static BEACON : MenuType = MenuType {key : Identifier :: vanilla_static ("beacon" ) ,
slot_count : 37usize ,
} ;
pub static BLAST_FURNACE : MenuType = MenuType {key : Identifier :: vanilla_static ("blast_furnace" ) ,
slot_count : 39usize ,
} ;
pub static BREWING_STAND : MenuType = MenuType {key : Identifier :: vanilla_static ("brewing_stand" ) ,
slot_count : 41usize ,
} ;
pub static CRAFTING : MenuType = MenuType {key : Identifier :: vanilla_static ("crafting" ) ,
slot_count : 46usize ,
} ;
pub static ENCHANTMENT : MenuType = MenuType {key : Identifier :: vanilla_static ("enchantment" ) ,
slot_count : 38usize ,
} ;
pub static FURNACE : MenuType = MenuType {key : Identifier :: vanilla_static ("furnace" ) ,
slot_count : 39usize ,
} ;
pub static GRINDSTONE : MenuType = MenuType {key : Identifier :: vanilla_static ("grindstone" ) ,
slot_count : 39usize ,
} ;
pub static HOPPER : MenuType = MenuType {key : Identifier :: vanilla_static ("hopper" ) ,
slot_count : 41usize ,
} ;
pub static LECTERN : MenuType = MenuType {key : Identifier :: vanilla_static ("lectern" ) ,
slot_count : 1usize ,
} ;
pub static LOOM : MenuType = MenuType {key : Identifier :: vanilla_static ("loom" ) ,
slot_count : 40usize ,
} ;
pub static MERCHANT : MenuType = MenuType {key : Identifier :: vanilla_static ("merchant" ) ,
slot_count : 39usize ,
} ;
pub static SHULKER_BOX : MenuType = MenuType {key : Identifier :: vanilla_static ("shulker_box" ) ,
slot_count : 63usize ,
} ;
pub static SMITHING : MenuType = MenuType {key : Identifier :: vanilla_static ("smithing" ) ,
slot_count : 40usize ,
} ;
pub static SMOKER : MenuType = MenuType {key : Identifier :: vanilla_static ("smoker" ) ,
slot_count : 39usize ,
} ;
pub static CARTOGRAPHY_TABLE : MenuType = MenuType {key : Identifier :: vanilla_static ("cartography_table" ) ,
slot_count : 39usize ,
} ;
pub static STONECUTTER : MenuType = MenuType {key : Identifier :: vanilla_static ("stonecutter" ) ,
slot_count : 38usize ,
} ;
pub fn register_menu_types (registry : & mut MenuTypeRegistry ) {registry . register (& GENERIC_9X1 ) ;
registry . register (& GENERIC_9X2 ) ;
registry . register (& GENERIC_9X3 ) ;
registry . register (& GENERIC_9X4 ) ;
registry . register (& GENERIC_9X5 ) ;
registry . register (& GENERIC_9X6 ) ;
registry . register (& GENERIC_3X3 ) ;
registry . register (& CRAFTER_3X3 ) ;
registry . register (& ANVIL ) ;
registry . register (& BEACON ) ;
registry . register (& BLAST_FURNACE ) ;
registry . register (& BREWING_STAND ) ;
registry . register (& CRAFTING ) ;
registry . register (& ENCHANTMENT ) ;
registry . register (& FURNACE ) ;
registry . register (& GRINDSTONE ) ;
registry . register (& HOPPER ) ;
registry . register (& LECTERN ) ;
registry . register (& LOOM ) ;
registry . register (& MERCHANT ) ;
registry . register (& SHULKER_BOX ) ;
registry . register (& SMITHING ) ;
registry . register (& SMOKER ) ;
registry . register (& CARTOGRAPHY_TABLE ) ;
registry . register (& STONECUTTER ) ;
} 