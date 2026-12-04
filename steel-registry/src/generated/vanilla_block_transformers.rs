use std :: sync :: LazyLock ;
use steel_utils :: Identifier ;
use crate :: block_transformer :: {BlockTransformer ,
BlockTransformerRegistry } ;
use crate :: {feature :: * ,
vanilla_blocks ,
vanilla_fluids } ;
use steel_utils :: value_providers :: IntProvider ;
use simdnbt :: owned :: {NbtCompound ,
NbtList ,
NbtTag } ;
use glam :: IVec3 ;
fn axe_nbt () -> NbtList {NbtList :: Compound (vec ! [{let mut compound = NbtCompound :: new () ;
compound . insert ("block_state_provider" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:rule_based" ) ;
compound . insert ("rules" ,
NbtTag :: List (NbtList :: from (vec ! [{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:oak_wood" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:stripped_oak_wood" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("axis" ,
"y" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:oak_log" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:stripped_oak_log" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("axis" ,
"y" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:dark_oak_wood" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:stripped_dark_oak_wood" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("axis" ,
"y" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:dark_oak_log" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:stripped_dark_oak_log" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("axis" ,
"y" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:pale_oak_wood" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:stripped_pale_oak_wood" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("axis" ,
"y" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:pale_oak_log" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:stripped_pale_oak_log" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("axis" ,
"y" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:poplar_wood" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:stripped_poplar_wood" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("axis" ,
"y" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:poplar_log" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:stripped_poplar_log" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("axis" ,
"y" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:acacia_wood" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:stripped_acacia_wood" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("axis" ,
"y" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:acacia_log" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:stripped_acacia_log" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("axis" ,
"y" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:cherry_wood" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:stripped_cherry_wood" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("axis" ,
"y" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:cherry_log" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:stripped_cherry_log" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("axis" ,
"y" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:birch_wood" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:stripped_birch_wood" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("axis" ,
"y" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:birch_log" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:stripped_birch_log" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("axis" ,
"y" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:jungle_wood" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:stripped_jungle_wood" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("axis" ,
"y" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:jungle_log" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:stripped_jungle_log" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("axis" ,
"y" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:spruce_wood" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:stripped_spruce_wood" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("axis" ,
"y" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:spruce_log" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:stripped_spruce_log" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("axis" ,
"y" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:warped_stem" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:stripped_warped_stem" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("axis" ,
"y" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:warped_hyphae" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:stripped_warped_hyphae" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("axis" ,
"y" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:crimson_stem" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:stripped_crimson_stem" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("axis" ,
"y" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:crimson_hyphae" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:stripped_crimson_hyphae" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("axis" ,
"y" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:mangrove_wood" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:stripped_mangrove_wood" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("axis" ,
"y" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:mangrove_log" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:stripped_mangrove_log" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("axis" ,
"y" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:bamboo_block" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:stripped_bamboo_block" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("axis" ,
"y" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ] ) ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("item_damage_per_use" ,
1i32 ) ;
compound . insert ("sound" ,
"minecraft:item.axe.strip" ) ;
compound } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("block_state_provider" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:rule_based" ) ;
compound . insert ("rules" ,
NbtTag :: List (NbtList :: from (vec ! [{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:exposed_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:copper_block" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:weathered_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:exposed_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:oxidized_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:weathered_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:exposed_cut_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:cut_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:weathered_cut_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:exposed_cut_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:oxidized_cut_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:weathered_cut_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:exposed_chiseled_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:chiseled_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:weathered_chiseled_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:exposed_chiseled_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:oxidized_chiseled_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:weathered_chiseled_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:exposed_cut_copper_slab" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:cut_copper_slab" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("type" ,
"bottom" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:weathered_cut_copper_slab" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:exposed_cut_copper_slab" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("type" ,
"bottom" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:oxidized_cut_copper_slab" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:weathered_cut_copper_slab" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("type" ,
"bottom" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:exposed_cut_copper_stairs" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:cut_copper_stairs" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("facing" ,
"north" ) ;
properties . insert ("half" ,
"bottom" ) ;
properties . insert ("shape" ,
"straight" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:weathered_cut_copper_stairs" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:exposed_cut_copper_stairs" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("facing" ,
"north" ) ;
properties . insert ("half" ,
"bottom" ) ;
properties . insert ("shape" ,
"straight" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:oxidized_cut_copper_stairs" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:weathered_cut_copper_stairs" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("facing" ,
"north" ) ;
properties . insert ("half" ,
"bottom" ) ;
properties . insert ("shape" ,
"straight" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:exposed_copper_trapdoor" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:copper_trapdoor" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("facing" ,
"north" ) ;
properties . insert ("half" ,
"bottom" ) ;
properties . insert ("open" ,
"false" ) ;
properties . insert ("powered" ,
"false" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:weathered_copper_trapdoor" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:exposed_copper_trapdoor" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("facing" ,
"north" ) ;
properties . insert ("half" ,
"bottom" ) ;
properties . insert ("open" ,
"false" ) ;
properties . insert ("powered" ,
"false" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:oxidized_copper_trapdoor" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:weathered_copper_trapdoor" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("facing" ,
"north" ) ;
properties . insert ("half" ,
"bottom" ) ;
properties . insert ("open" ,
"false" ) ;
properties . insert ("powered" ,
"false" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:exposed_copper_bars" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:copper_bars" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("east" ,
"false" ) ;
properties . insert ("north" ,
"false" ) ;
properties . insert ("south" ,
"false" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
properties . insert ("west" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:weathered_copper_bars" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:exposed_copper_bars" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("east" ,
"false" ) ;
properties . insert ("north" ,
"false" ) ;
properties . insert ("south" ,
"false" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
properties . insert ("west" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:oxidized_copper_bars" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:weathered_copper_bars" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("east" ,
"false" ) ;
properties . insert ("north" ,
"false" ) ;
properties . insert ("south" ,
"false" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
properties . insert ("west" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:exposed_copper_grate" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:copper_grate" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:weathered_copper_grate" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:exposed_copper_grate" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:oxidized_copper_grate" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:weathered_copper_grate" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:exposed_copper_bulb" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:copper_bulb" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("lit" ,
"false" ) ;
properties . insert ("powered" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:weathered_copper_bulb" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:exposed_copper_bulb" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("lit" ,
"false" ) ;
properties . insert ("powered" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:oxidized_copper_bulb" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:weathered_copper_bulb" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("lit" ,
"false" ) ;
properties . insert ("powered" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:exposed_copper_lantern" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:copper_lantern" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("hanging" ,
"false" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:weathered_copper_lantern" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:exposed_copper_lantern" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("hanging" ,
"false" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:oxidized_copper_lantern" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:weathered_copper_lantern" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("hanging" ,
"false" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:exposed_copper_golem_statue" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:copper_golem_statue" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("copper_golem_pose" ,
"standing" ) ;
properties . insert ("facing" ,
"north" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:weathered_copper_golem_statue" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:exposed_copper_golem_statue" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("copper_golem_pose" ,
"standing" ) ;
properties . insert ("facing" ,
"north" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:oxidized_copper_golem_statue" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:weathered_copper_golem_statue" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("copper_golem_pose" ,
"standing" ) ;
properties . insert ("facing" ,
"north" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:exposed_lightning_rod" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:lightning_rod" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("facing" ,
"up" ) ;
properties . insert ("powered" ,
"false" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:weathered_lightning_rod" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:exposed_lightning_rod" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("facing" ,
"up" ) ;
properties . insert ("powered" ,
"false" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:oxidized_lightning_rod" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:weathered_lightning_rod" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("facing" ,
"up" ) ;
properties . insert ("powered" ,
"false" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:exposed_copper_chain" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:copper_chain" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("axis" ,
"y" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:weathered_copper_chain" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:exposed_copper_chain" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("axis" ,
"y" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:oxidized_copper_chain" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:weathered_copper_chain" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("axis" ,
"y" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ] ) ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("item_damage_per_use" ,
1i32 ) ;
compound . insert ("particle" ,
"scrape" ) ;
compound . insert ("sound" ,
"minecraft:item.axe.scrape" ) ;
compound } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("block_state_provider" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:rule_based" ) ;
compound . insert ("rules" ,
NbtTag :: List (NbtList :: from (vec ! [{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:exposed_copper_chest" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:copper_chest" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("facing" ,
"north" ) ;
properties . insert ("type" ,
"single" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:weathered_copper_chest" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:exposed_copper_chest" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("facing" ,
"north" ) ;
properties . insert ("type" ,
"single" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:oxidized_copper_chest" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:weathered_copper_chest" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("facing" ,
"north" ) ;
properties . insert ("type" ,
"single" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ] ) ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("item_damage_per_use" ,
1i32 ) ;
compound . insert ("particle" ,
"scrape" ) ;
compound . insert ("sound" ,
"minecraft:item.axe.scrape" ) ;
compound . insert ("transform_type" ,
"copper_chest" ) ;
compound . insert ("update_from_neighbors" ,
0i8 ) ;
compound } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("block_state_provider" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:rule_based" ) ;
compound . insert ("rules" ,
NbtTag :: List (NbtList :: from (vec ! [{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:exposed_copper_door" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:copper_door" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("facing" ,
"north" ) ;
properties . insert ("half" ,
"lower" ) ;
properties . insert ("hinge" ,
"left" ) ;
properties . insert ("open" ,
"false" ) ;
properties . insert ("powered" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:weathered_copper_door" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:exposed_copper_door" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("facing" ,
"north" ) ;
properties . insert ("half" ,
"lower" ) ;
properties . insert ("hinge" ,
"left" ) ;
properties . insert ("open" ,
"false" ) ;
properties . insert ("powered" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:oxidized_copper_door" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:weathered_copper_door" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("facing" ,
"north" ) ;
properties . insert ("half" ,
"lower" ) ;
properties . insert ("hinge" ,
"left" ) ;
properties . insert ("open" ,
"false" ) ;
properties . insert ("powered" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ] ) ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("item_damage_per_use" ,
1i32 ) ;
compound . insert ("particle" ,
"scrape" ) ;
compound . insert ("sound" ,
"minecraft:item.axe.scrape" ) ;
compound . insert ("update_from_neighbors" ,
0i8 ) ;
compound } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("block_state_provider" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:rule_based" ) ;
compound . insert ("rules" ,
NbtTag :: List (NbtList :: from (vec ! [{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_copper_block" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:copper_block" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_exposed_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:exposed_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_weathered_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:weathered_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_oxidized_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:oxidized_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_cut_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:cut_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_exposed_cut_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:exposed_cut_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_weathered_cut_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:weathered_cut_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_oxidized_cut_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:oxidized_cut_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_cut_copper_slab" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:cut_copper_slab" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("type" ,
"bottom" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_exposed_cut_copper_slab" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:exposed_cut_copper_slab" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("type" ,
"bottom" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_weathered_cut_copper_slab" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:weathered_cut_copper_slab" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("type" ,
"bottom" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_oxidized_cut_copper_slab" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:oxidized_cut_copper_slab" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("type" ,
"bottom" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_cut_copper_stairs" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:cut_copper_stairs" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("facing" ,
"north" ) ;
properties . insert ("half" ,
"bottom" ) ;
properties . insert ("shape" ,
"straight" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_exposed_cut_copper_stairs" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:exposed_cut_copper_stairs" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("facing" ,
"north" ) ;
properties . insert ("half" ,
"bottom" ) ;
properties . insert ("shape" ,
"straight" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_weathered_cut_copper_stairs" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:weathered_cut_copper_stairs" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("facing" ,
"north" ) ;
properties . insert ("half" ,
"bottom" ) ;
properties . insert ("shape" ,
"straight" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_oxidized_cut_copper_stairs" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:oxidized_cut_copper_stairs" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("facing" ,
"north" ) ;
properties . insert ("half" ,
"bottom" ) ;
properties . insert ("shape" ,
"straight" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_chiseled_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:chiseled_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_exposed_chiseled_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:exposed_chiseled_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_weathered_chiseled_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:weathered_chiseled_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_oxidized_chiseled_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:oxidized_chiseled_copper" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_copper_trapdoor" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:copper_trapdoor" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("facing" ,
"north" ) ;
properties . insert ("half" ,
"bottom" ) ;
properties . insert ("open" ,
"false" ) ;
properties . insert ("powered" ,
"false" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_exposed_copper_trapdoor" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:exposed_copper_trapdoor" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("facing" ,
"north" ) ;
properties . insert ("half" ,
"bottom" ) ;
properties . insert ("open" ,
"false" ) ;
properties . insert ("powered" ,
"false" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_weathered_copper_trapdoor" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:weathered_copper_trapdoor" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("facing" ,
"north" ) ;
properties . insert ("half" ,
"bottom" ) ;
properties . insert ("open" ,
"false" ) ;
properties . insert ("powered" ,
"false" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_oxidized_copper_trapdoor" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:oxidized_copper_trapdoor" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("facing" ,
"north" ) ;
properties . insert ("half" ,
"bottom" ) ;
properties . insert ("open" ,
"false" ) ;
properties . insert ("powered" ,
"false" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_copper_bars" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:copper_bars" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("east" ,
"false" ) ;
properties . insert ("north" ,
"false" ) ;
properties . insert ("south" ,
"false" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
properties . insert ("west" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_exposed_copper_bars" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:exposed_copper_bars" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("east" ,
"false" ) ;
properties . insert ("north" ,
"false" ) ;
properties . insert ("south" ,
"false" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
properties . insert ("west" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_weathered_copper_bars" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:weathered_copper_bars" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("east" ,
"false" ) ;
properties . insert ("north" ,
"false" ) ;
properties . insert ("south" ,
"false" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
properties . insert ("west" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_oxidized_copper_bars" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:oxidized_copper_bars" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("east" ,
"false" ) ;
properties . insert ("north" ,
"false" ) ;
properties . insert ("south" ,
"false" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
properties . insert ("west" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_copper_grate" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:copper_grate" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_exposed_copper_grate" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:exposed_copper_grate" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_weathered_copper_grate" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:weathered_copper_grate" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_oxidized_copper_grate" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:oxidized_copper_grate" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_copper_bulb" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:copper_bulb" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("lit" ,
"false" ) ;
properties . insert ("powered" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_exposed_copper_bulb" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:exposed_copper_bulb" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("lit" ,
"false" ) ;
properties . insert ("powered" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_weathered_copper_bulb" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:weathered_copper_bulb" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("lit" ,
"false" ) ;
properties . insert ("powered" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_oxidized_copper_bulb" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:oxidized_copper_bulb" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("lit" ,
"false" ) ;
properties . insert ("powered" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_copper_golem_statue" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:copper_golem_statue" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("copper_golem_pose" ,
"standing" ) ;
properties . insert ("facing" ,
"north" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_exposed_copper_golem_statue" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:exposed_copper_golem_statue" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("copper_golem_pose" ,
"standing" ) ;
properties . insert ("facing" ,
"north" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_weathered_copper_golem_statue" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:weathered_copper_golem_statue" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("copper_golem_pose" ,
"standing" ) ;
properties . insert ("facing" ,
"north" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_oxidized_copper_golem_statue" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:oxidized_copper_golem_statue" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("copper_golem_pose" ,
"standing" ) ;
properties . insert ("facing" ,
"north" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_lightning_rod" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:lightning_rod" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("facing" ,
"up" ) ;
properties . insert ("powered" ,
"false" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_exposed_lightning_rod" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:exposed_lightning_rod" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("facing" ,
"up" ) ;
properties . insert ("powered" ,
"false" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_weathered_lightning_rod" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:weathered_lightning_rod" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("facing" ,
"up" ) ;
properties . insert ("powered" ,
"false" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_oxidized_lightning_rod" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:oxidized_lightning_rod" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("facing" ,
"up" ) ;
properties . insert ("powered" ,
"false" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_copper_lantern" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:copper_lantern" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("hanging" ,
"false" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_exposed_copper_lantern" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:exposed_copper_lantern" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("hanging" ,
"false" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_weathered_copper_lantern" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:weathered_copper_lantern" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("hanging" ,
"false" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_oxidized_copper_lantern" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:oxidized_copper_lantern" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("hanging" ,
"false" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_copper_chain" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:copper_chain" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("axis" ,
"y" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_exposed_copper_chain" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:exposed_copper_chain" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("axis" ,
"y" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_weathered_copper_chain" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:weathered_copper_chain" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("axis" ,
"y" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_oxidized_copper_chain" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:oxidized_copper_chain" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("axis" ,
"y" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ] ) ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("item_damage_per_use" ,
1i32 ) ;
compound . insert ("particle" ,
"wax_off" ) ;
compound . insert ("sound" ,
"minecraft:item.axe.wax_off" ) ;
compound } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("block_state_provider" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:rule_based" ) ;
compound . insert ("rules" ,
NbtTag :: List (NbtList :: from (vec ! [{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_copper_chest" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:copper_chest" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("facing" ,
"north" ) ;
properties . insert ("type" ,
"single" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_exposed_copper_chest" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:exposed_copper_chest" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("facing" ,
"north" ) ;
properties . insert ("type" ,
"single" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_weathered_copper_chest" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:weathered_copper_chest" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("facing" ,
"north" ) ;
properties . insert ("type" ,
"single" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_oxidized_copper_chest" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:oxidized_copper_chest" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("facing" ,
"north" ) ;
properties . insert ("type" ,
"single" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ] ) ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("item_damage_per_use" ,
1i32 ) ;
compound . insert ("particle" ,
"wax_off" ) ;
compound . insert ("sound" ,
"minecraft:item.axe.wax_off" ) ;
compound . insert ("transform_type" ,
"copper_chest" ) ;
compound . insert ("update_from_neighbors" ,
0i8 ) ;
compound } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("block_state_provider" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:rule_based" ) ;
compound . insert ("rules" ,
NbtTag :: List (NbtList :: from (vec ! [{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_copper_door" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:copper_door" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("facing" ,
"north" ) ;
properties . insert ("half" ,
"lower" ) ;
properties . insert ("hinge" ,
"left" ) ;
properties . insert ("open" ,
"false" ) ;
properties . insert ("powered" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_exposed_copper_door" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:exposed_copper_door" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("facing" ,
"north" ) ;
properties . insert ("half" ,
"lower" ) ;
properties . insert ("hinge" ,
"left" ) ;
properties . insert ("open" ,
"false" ) ;
properties . insert ("powered" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_weathered_copper_door" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:weathered_copper_door" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("facing" ,
"north" ) ;
properties . insert ("half" ,
"lower" ) ;
properties . insert ("hinge" ,
"left" ) ;
properties . insert ("open" ,
"false" ) ;
properties . insert ("powered" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:waxed_oxidized_copper_door" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:copy_properties" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:oxidized_copper_door" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("facing" ,
"north" ) ;
properties . insert ("half" ,
"lower" ) ;
properties . insert ("hinge" ,
"left" ) ;
properties . insert ("open" ,
"false" ) ;
properties . insert ("powered" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ] ) ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("item_damage_per_use" ,
1i32 ) ;
compound . insert ("particle" ,
"wax_off" ) ;
compound . insert ("sound" ,
"minecraft:item.axe.wax_off" ) ;
compound . insert ("update_from_neighbors" ,
0i8 ) ;
compound } ] ) } pub static AXE : LazyLock < BlockTransformer > = LazyLock :: new (|| BlockTransformer {key : Identifier :: vanilla_static ("axe" ) ,
transforms : vec ! [crate :: block_transformer :: BlockTransformData {block_state_provider : BlockStateProviderKind :: RuleBased {fallback : None ,
rules : vec ! [RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: OAK_WOOD ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: STRIPPED_OAK_WOOD ,
properties : & [("axis" ,
"y" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: OAK_LOG ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: STRIPPED_OAK_LOG ,
properties : & [("axis" ,
"y" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: DARK_OAK_WOOD ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: STRIPPED_DARK_OAK_WOOD ,
properties : & [("axis" ,
"y" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: DARK_OAK_LOG ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: STRIPPED_DARK_OAK_LOG ,
properties : & [("axis" ,
"y" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: PALE_OAK_WOOD ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: STRIPPED_PALE_OAK_WOOD ,
properties : & [("axis" ,
"y" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: PALE_OAK_LOG ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: STRIPPED_PALE_OAK_LOG ,
properties : & [("axis" ,
"y" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: POPLAR_WOOD ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: STRIPPED_POPLAR_WOOD ,
properties : & [("axis" ,
"y" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: POPLAR_LOG ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: STRIPPED_POPLAR_LOG ,
properties : & [("axis" ,
"y" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: ACACIA_WOOD ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: STRIPPED_ACACIA_WOOD ,
properties : & [("axis" ,
"y" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: ACACIA_LOG ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: STRIPPED_ACACIA_LOG ,
properties : & [("axis" ,
"y" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: CHERRY_WOOD ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: STRIPPED_CHERRY_WOOD ,
properties : & [("axis" ,
"y" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: CHERRY_LOG ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: STRIPPED_CHERRY_LOG ,
properties : & [("axis" ,
"y" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: BIRCH_WOOD ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: STRIPPED_BIRCH_WOOD ,
properties : & [("axis" ,
"y" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: BIRCH_LOG ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: STRIPPED_BIRCH_LOG ,
properties : & [("axis" ,
"y" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: JUNGLE_WOOD ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: STRIPPED_JUNGLE_WOOD ,
properties : & [("axis" ,
"y" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: JUNGLE_LOG ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: STRIPPED_JUNGLE_LOG ,
properties : & [("axis" ,
"y" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: SPRUCE_WOOD ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: STRIPPED_SPRUCE_WOOD ,
properties : & [("axis" ,
"y" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: SPRUCE_LOG ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: STRIPPED_SPRUCE_LOG ,
properties : & [("axis" ,
"y" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WARPED_STEM ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: STRIPPED_WARPED_STEM ,
properties : & [("axis" ,
"y" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WARPED_HYPHAE ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: STRIPPED_WARPED_HYPHAE ,
properties : & [("axis" ,
"y" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: CRIMSON_STEM ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: STRIPPED_CRIMSON_STEM ,
properties : & [("axis" ,
"y" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: CRIMSON_HYPHAE ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: STRIPPED_CRIMSON_HYPHAE ,
properties : & [("axis" ,
"y" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: MANGROVE_WOOD ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: STRIPPED_MANGROVE_WOOD ,
properties : & [("axis" ,
"y" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: MANGROVE_LOG ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: STRIPPED_MANGROVE_LOG ,
properties : & [("axis" ,
"y" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: BAMBOO_BLOCK ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: STRIPPED_BAMBOO_BLOCK ,
properties : & [("axis" ,
"y" ) ] ,
} } ) } ,
} ] ,
} ,
sound : crate :: sound_event :: SoundEventHolder :: Registry (& crate :: sound_events :: ITEM_AXE_STRIP ) ,
particle : crate :: block_transformer :: TransformParticle :: None ,
disallowed_faces : vec ! [] ,
loot : None ,
drop_strategy : crate :: block_transformer :: DropStrategy :: FromMiddle ,
update_from_neighbors : true ,
transform_type : crate :: block_transformer :: TransformType :: SingleBlock ,
consume_on_use : true ,
item_damage_per_use : 1i32 ,
} ,
crate :: block_transformer :: BlockTransformData {block_state_provider : BlockStateProviderKind :: RuleBased {fallback : None ,
rules : vec ! [RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: EXPOSED_COPPER ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: COPPER_BLOCK ,
properties : & [] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WEATHERED_COPPER ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: EXPOSED_COPPER ,
properties : & [] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: OXIDIZED_COPPER ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: WEATHERED_COPPER ,
properties : & [] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: EXPOSED_CUT_COPPER ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: CUT_COPPER ,
properties : & [] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WEATHERED_CUT_COPPER ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: EXPOSED_CUT_COPPER ,
properties : & [] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: OXIDIZED_CUT_COPPER ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: WEATHERED_CUT_COPPER ,
properties : & [] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: EXPOSED_CHISELED_COPPER ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: CHISELED_COPPER ,
properties : & [] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WEATHERED_CHISELED_COPPER ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: EXPOSED_CHISELED_COPPER ,
properties : & [] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: OXIDIZED_CHISELED_COPPER ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: WEATHERED_CHISELED_COPPER ,
properties : & [] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: EXPOSED_CUT_COPPER_SLAB ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: CUT_COPPER_SLAB ,
properties : & [("type" ,
"bottom" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WEATHERED_CUT_COPPER_SLAB ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: EXPOSED_CUT_COPPER_SLAB ,
properties : & [("type" ,
"bottom" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: OXIDIZED_CUT_COPPER_SLAB ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: WEATHERED_CUT_COPPER_SLAB ,
properties : & [("type" ,
"bottom" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: EXPOSED_CUT_COPPER_STAIRS ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: CUT_COPPER_STAIRS ,
properties : & [("facing" ,
"north" ) ,
("half" ,
"bottom" ) ,
("shape" ,
"straight" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WEATHERED_CUT_COPPER_STAIRS ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: EXPOSED_CUT_COPPER_STAIRS ,
properties : & [("facing" ,
"north" ) ,
("half" ,
"bottom" ) ,
("shape" ,
"straight" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: OXIDIZED_CUT_COPPER_STAIRS ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: WEATHERED_CUT_COPPER_STAIRS ,
properties : & [("facing" ,
"north" ) ,
("half" ,
"bottom" ) ,
("shape" ,
"straight" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: EXPOSED_COPPER_TRAPDOOR ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: COPPER_TRAPDOOR ,
properties : & [("facing" ,
"north" ) ,
("half" ,
"bottom" ) ,
("open" ,
"false" ) ,
("powered" ,
"false" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WEATHERED_COPPER_TRAPDOOR ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: EXPOSED_COPPER_TRAPDOOR ,
properties : & [("facing" ,
"north" ) ,
("half" ,
"bottom" ) ,
("open" ,
"false" ) ,
("powered" ,
"false" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: OXIDIZED_COPPER_TRAPDOOR ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: WEATHERED_COPPER_TRAPDOOR ,
properties : & [("facing" ,
"north" ) ,
("half" ,
"bottom" ) ,
("open" ,
"false" ) ,
("powered" ,
"false" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: EXPOSED_COPPER_BARS ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: COPPER_BARS ,
properties : & [("east" ,
"false" ) ,
("north" ,
"false" ) ,
("south" ,
"false" ) ,
("waterlogged" ,
"false" ) ,
("west" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WEATHERED_COPPER_BARS ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: EXPOSED_COPPER_BARS ,
properties : & [("east" ,
"false" ) ,
("north" ,
"false" ) ,
("south" ,
"false" ) ,
("waterlogged" ,
"false" ) ,
("west" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: OXIDIZED_COPPER_BARS ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: WEATHERED_COPPER_BARS ,
properties : & [("east" ,
"false" ) ,
("north" ,
"false" ) ,
("south" ,
"false" ) ,
("waterlogged" ,
"false" ) ,
("west" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: EXPOSED_COPPER_GRATE ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: COPPER_GRATE ,
properties : & [("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WEATHERED_COPPER_GRATE ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: EXPOSED_COPPER_GRATE ,
properties : & [("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: OXIDIZED_COPPER_GRATE ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: WEATHERED_COPPER_GRATE ,
properties : & [("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: EXPOSED_COPPER_BULB ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: COPPER_BULB ,
properties : & [("lit" ,
"false" ) ,
("powered" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WEATHERED_COPPER_BULB ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: EXPOSED_COPPER_BULB ,
properties : & [("lit" ,
"false" ) ,
("powered" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: OXIDIZED_COPPER_BULB ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: WEATHERED_COPPER_BULB ,
properties : & [("lit" ,
"false" ) ,
("powered" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: EXPOSED_COPPER_LANTERN ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: COPPER_LANTERN ,
properties : & [("hanging" ,
"false" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WEATHERED_COPPER_LANTERN ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: EXPOSED_COPPER_LANTERN ,
properties : & [("hanging" ,
"false" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: OXIDIZED_COPPER_LANTERN ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: WEATHERED_COPPER_LANTERN ,
properties : & [("hanging" ,
"false" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: EXPOSED_COPPER_GOLEM_STATUE ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: COPPER_GOLEM_STATUE ,
properties : & [("copper_golem_pose" ,
"standing" ) ,
("facing" ,
"north" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WEATHERED_COPPER_GOLEM_STATUE ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: EXPOSED_COPPER_GOLEM_STATUE ,
properties : & [("copper_golem_pose" ,
"standing" ) ,
("facing" ,
"north" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: OXIDIZED_COPPER_GOLEM_STATUE ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: WEATHERED_COPPER_GOLEM_STATUE ,
properties : & [("copper_golem_pose" ,
"standing" ) ,
("facing" ,
"north" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: EXPOSED_LIGHTNING_ROD ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: LIGHTNING_ROD ,
properties : & [("facing" ,
"up" ) ,
("powered" ,
"false" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WEATHERED_LIGHTNING_ROD ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: EXPOSED_LIGHTNING_ROD ,
properties : & [("facing" ,
"up" ) ,
("powered" ,
"false" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: OXIDIZED_LIGHTNING_ROD ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: WEATHERED_LIGHTNING_ROD ,
properties : & [("facing" ,
"up" ) ,
("powered" ,
"false" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: EXPOSED_COPPER_CHAIN ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: COPPER_CHAIN ,
properties : & [("axis" ,
"y" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WEATHERED_COPPER_CHAIN ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: EXPOSED_COPPER_CHAIN ,
properties : & [("axis" ,
"y" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: OXIDIZED_COPPER_CHAIN ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: WEATHERED_COPPER_CHAIN ,
properties : & [("axis" ,
"y" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ] ,
} ,
sound : crate :: sound_event :: SoundEventHolder :: Registry (& crate :: sound_events :: ITEM_AXE_SCRAPE ) ,
particle : crate :: block_transformer :: TransformParticle :: Scrape ,
disallowed_faces : vec ! [] ,
loot : None ,
drop_strategy : crate :: block_transformer :: DropStrategy :: FromMiddle ,
update_from_neighbors : true ,
transform_type : crate :: block_transformer :: TransformType :: SingleBlock ,
consume_on_use : true ,
item_damage_per_use : 1i32 ,
} ,
crate :: block_transformer :: BlockTransformData {block_state_provider : BlockStateProviderKind :: RuleBased {fallback : None ,
rules : vec ! [RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: EXPOSED_COPPER_CHEST ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: COPPER_CHEST ,
properties : & [("facing" ,
"north" ) ,
("type" ,
"single" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WEATHERED_COPPER_CHEST ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: EXPOSED_COPPER_CHEST ,
properties : & [("facing" ,
"north" ) ,
("type" ,
"single" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: OXIDIZED_COPPER_CHEST ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: WEATHERED_COPPER_CHEST ,
properties : & [("facing" ,
"north" ) ,
("type" ,
"single" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ] ,
} ,
sound : crate :: sound_event :: SoundEventHolder :: Registry (& crate :: sound_events :: ITEM_AXE_SCRAPE ) ,
particle : crate :: block_transformer :: TransformParticle :: Scrape ,
disallowed_faces : vec ! [] ,
loot : None ,
drop_strategy : crate :: block_transformer :: DropStrategy :: FromMiddle ,
update_from_neighbors : false ,
transform_type : crate :: block_transformer :: TransformType :: CopperChest ,
consume_on_use : true ,
item_damage_per_use : 1i32 ,
} ,
crate :: block_transformer :: BlockTransformData {block_state_provider : BlockStateProviderKind :: RuleBased {fallback : None ,
rules : vec ! [RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: EXPOSED_COPPER_DOOR ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: COPPER_DOOR ,
properties : & [("facing" ,
"north" ) ,
("half" ,
"lower" ) ,
("hinge" ,
"left" ) ,
("open" ,
"false" ) ,
("powered" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WEATHERED_COPPER_DOOR ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: EXPOSED_COPPER_DOOR ,
properties : & [("facing" ,
"north" ) ,
("half" ,
"lower" ) ,
("hinge" ,
"left" ) ,
("open" ,
"false" ) ,
("powered" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: OXIDIZED_COPPER_DOOR ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: WEATHERED_COPPER_DOOR ,
properties : & [("facing" ,
"north" ) ,
("half" ,
"lower" ) ,
("hinge" ,
"left" ) ,
("open" ,
"false" ) ,
("powered" ,
"false" ) ] ,
} } ) } ,
} ] ,
} ,
sound : crate :: sound_event :: SoundEventHolder :: Registry (& crate :: sound_events :: ITEM_AXE_SCRAPE ) ,
particle : crate :: block_transformer :: TransformParticle :: Scrape ,
disallowed_faces : vec ! [] ,
loot : None ,
drop_strategy : crate :: block_transformer :: DropStrategy :: FromMiddle ,
update_from_neighbors : false ,
transform_type : crate :: block_transformer :: TransformType :: SingleBlock ,
consume_on_use : true ,
item_damage_per_use : 1i32 ,
} ,
crate :: block_transformer :: BlockTransformData {block_state_provider : BlockStateProviderKind :: RuleBased {fallback : None ,
rules : vec ! [RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_COPPER_BLOCK ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: COPPER_BLOCK ,
properties : & [] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_EXPOSED_COPPER ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: EXPOSED_COPPER ,
properties : & [] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_WEATHERED_COPPER ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: WEATHERED_COPPER ,
properties : & [] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_OXIDIZED_COPPER ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: OXIDIZED_COPPER ,
properties : & [] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_CUT_COPPER ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: CUT_COPPER ,
properties : & [] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_EXPOSED_CUT_COPPER ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: EXPOSED_CUT_COPPER ,
properties : & [] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_WEATHERED_CUT_COPPER ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: WEATHERED_CUT_COPPER ,
properties : & [] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_OXIDIZED_CUT_COPPER ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: OXIDIZED_CUT_COPPER ,
properties : & [] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_CUT_COPPER_SLAB ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: CUT_COPPER_SLAB ,
properties : & [("type" ,
"bottom" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_EXPOSED_CUT_COPPER_SLAB ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: EXPOSED_CUT_COPPER_SLAB ,
properties : & [("type" ,
"bottom" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_WEATHERED_CUT_COPPER_SLAB ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: WEATHERED_CUT_COPPER_SLAB ,
properties : & [("type" ,
"bottom" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_OXIDIZED_CUT_COPPER_SLAB ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: OXIDIZED_CUT_COPPER_SLAB ,
properties : & [("type" ,
"bottom" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_CUT_COPPER_STAIRS ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: CUT_COPPER_STAIRS ,
properties : & [("facing" ,
"north" ) ,
("half" ,
"bottom" ) ,
("shape" ,
"straight" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_EXPOSED_CUT_COPPER_STAIRS ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: EXPOSED_CUT_COPPER_STAIRS ,
properties : & [("facing" ,
"north" ) ,
("half" ,
"bottom" ) ,
("shape" ,
"straight" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_WEATHERED_CUT_COPPER_STAIRS ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: WEATHERED_CUT_COPPER_STAIRS ,
properties : & [("facing" ,
"north" ) ,
("half" ,
"bottom" ) ,
("shape" ,
"straight" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_OXIDIZED_CUT_COPPER_STAIRS ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: OXIDIZED_CUT_COPPER_STAIRS ,
properties : & [("facing" ,
"north" ) ,
("half" ,
"bottom" ) ,
("shape" ,
"straight" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_CHISELED_COPPER ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: CHISELED_COPPER ,
properties : & [] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_EXPOSED_CHISELED_COPPER ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: EXPOSED_CHISELED_COPPER ,
properties : & [] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_WEATHERED_CHISELED_COPPER ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: WEATHERED_CHISELED_COPPER ,
properties : & [] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_OXIDIZED_CHISELED_COPPER ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: OXIDIZED_CHISELED_COPPER ,
properties : & [] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_COPPER_TRAPDOOR ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: COPPER_TRAPDOOR ,
properties : & [("facing" ,
"north" ) ,
("half" ,
"bottom" ) ,
("open" ,
"false" ) ,
("powered" ,
"false" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_EXPOSED_COPPER_TRAPDOOR ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: EXPOSED_COPPER_TRAPDOOR ,
properties : & [("facing" ,
"north" ) ,
("half" ,
"bottom" ) ,
("open" ,
"false" ) ,
("powered" ,
"false" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_WEATHERED_COPPER_TRAPDOOR ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: WEATHERED_COPPER_TRAPDOOR ,
properties : & [("facing" ,
"north" ) ,
("half" ,
"bottom" ) ,
("open" ,
"false" ) ,
("powered" ,
"false" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_OXIDIZED_COPPER_TRAPDOOR ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: OXIDIZED_COPPER_TRAPDOOR ,
properties : & [("facing" ,
"north" ) ,
("half" ,
"bottom" ) ,
("open" ,
"false" ) ,
("powered" ,
"false" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_COPPER_BARS ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: COPPER_BARS ,
properties : & [("east" ,
"false" ) ,
("north" ,
"false" ) ,
("south" ,
"false" ) ,
("waterlogged" ,
"false" ) ,
("west" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_EXPOSED_COPPER_BARS ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: EXPOSED_COPPER_BARS ,
properties : & [("east" ,
"false" ) ,
("north" ,
"false" ) ,
("south" ,
"false" ) ,
("waterlogged" ,
"false" ) ,
("west" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_WEATHERED_COPPER_BARS ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: WEATHERED_COPPER_BARS ,
properties : & [("east" ,
"false" ) ,
("north" ,
"false" ) ,
("south" ,
"false" ) ,
("waterlogged" ,
"false" ) ,
("west" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_OXIDIZED_COPPER_BARS ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: OXIDIZED_COPPER_BARS ,
properties : & [("east" ,
"false" ) ,
("north" ,
"false" ) ,
("south" ,
"false" ) ,
("waterlogged" ,
"false" ) ,
("west" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_COPPER_GRATE ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: COPPER_GRATE ,
properties : & [("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_EXPOSED_COPPER_GRATE ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: EXPOSED_COPPER_GRATE ,
properties : & [("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_WEATHERED_COPPER_GRATE ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: WEATHERED_COPPER_GRATE ,
properties : & [("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_OXIDIZED_COPPER_GRATE ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: OXIDIZED_COPPER_GRATE ,
properties : & [("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_COPPER_BULB ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: COPPER_BULB ,
properties : & [("lit" ,
"false" ) ,
("powered" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_EXPOSED_COPPER_BULB ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: EXPOSED_COPPER_BULB ,
properties : & [("lit" ,
"false" ) ,
("powered" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_WEATHERED_COPPER_BULB ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: WEATHERED_COPPER_BULB ,
properties : & [("lit" ,
"false" ) ,
("powered" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_OXIDIZED_COPPER_BULB ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: OXIDIZED_COPPER_BULB ,
properties : & [("lit" ,
"false" ) ,
("powered" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_COPPER_GOLEM_STATUE ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: COPPER_GOLEM_STATUE ,
properties : & [("copper_golem_pose" ,
"standing" ) ,
("facing" ,
"north" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_EXPOSED_COPPER_GOLEM_STATUE ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: EXPOSED_COPPER_GOLEM_STATUE ,
properties : & [("copper_golem_pose" ,
"standing" ) ,
("facing" ,
"north" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_WEATHERED_COPPER_GOLEM_STATUE ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: WEATHERED_COPPER_GOLEM_STATUE ,
properties : & [("copper_golem_pose" ,
"standing" ) ,
("facing" ,
"north" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_OXIDIZED_COPPER_GOLEM_STATUE ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: OXIDIZED_COPPER_GOLEM_STATUE ,
properties : & [("copper_golem_pose" ,
"standing" ) ,
("facing" ,
"north" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_LIGHTNING_ROD ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: LIGHTNING_ROD ,
properties : & [("facing" ,
"up" ) ,
("powered" ,
"false" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_EXPOSED_LIGHTNING_ROD ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: EXPOSED_LIGHTNING_ROD ,
properties : & [("facing" ,
"up" ) ,
("powered" ,
"false" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_WEATHERED_LIGHTNING_ROD ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: WEATHERED_LIGHTNING_ROD ,
properties : & [("facing" ,
"up" ) ,
("powered" ,
"false" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_OXIDIZED_LIGHTNING_ROD ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: OXIDIZED_LIGHTNING_ROD ,
properties : & [("facing" ,
"up" ) ,
("powered" ,
"false" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_COPPER_LANTERN ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: COPPER_LANTERN ,
properties : & [("hanging" ,
"false" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_EXPOSED_COPPER_LANTERN ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: EXPOSED_COPPER_LANTERN ,
properties : & [("hanging" ,
"false" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_WEATHERED_COPPER_LANTERN ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: WEATHERED_COPPER_LANTERN ,
properties : & [("hanging" ,
"false" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_OXIDIZED_COPPER_LANTERN ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: OXIDIZED_COPPER_LANTERN ,
properties : & [("hanging" ,
"false" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_COPPER_CHAIN ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: COPPER_CHAIN ,
properties : & [("axis" ,
"y" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_EXPOSED_COPPER_CHAIN ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: EXPOSED_COPPER_CHAIN ,
properties : & [("axis" ,
"y" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_WEATHERED_COPPER_CHAIN ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: WEATHERED_COPPER_CHAIN ,
properties : & [("axis" ,
"y" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_OXIDIZED_COPPER_CHAIN ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: OXIDIZED_COPPER_CHAIN ,
properties : & [("axis" ,
"y" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ] ,
} ,
sound : crate :: sound_event :: SoundEventHolder :: Registry (& crate :: sound_events :: ITEM_AXE_WAX_OFF ) ,
particle : crate :: block_transformer :: TransformParticle :: WaxOff ,
disallowed_faces : vec ! [] ,
loot : None ,
drop_strategy : crate :: block_transformer :: DropStrategy :: FromMiddle ,
update_from_neighbors : true ,
transform_type : crate :: block_transformer :: TransformType :: SingleBlock ,
consume_on_use : true ,
item_damage_per_use : 1i32 ,
} ,
crate :: block_transformer :: BlockTransformData {block_state_provider : BlockStateProviderKind :: RuleBased {fallback : None ,
rules : vec ! [RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_COPPER_CHEST ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: COPPER_CHEST ,
properties : & [("facing" ,
"north" ) ,
("type" ,
"single" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_EXPOSED_COPPER_CHEST ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: EXPOSED_COPPER_CHEST ,
properties : & [("facing" ,
"north" ) ,
("type" ,
"single" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_WEATHERED_COPPER_CHEST ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: WEATHERED_COPPER_CHEST ,
properties : & [("facing" ,
"north" ) ,
("type" ,
"single" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_OXIDIZED_COPPER_CHEST ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: OXIDIZED_COPPER_CHEST ,
properties : & [("facing" ,
"north" ) ,
("type" ,
"single" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) } ,
} ] ,
} ,
sound : crate :: sound_event :: SoundEventHolder :: Registry (& crate :: sound_events :: ITEM_AXE_WAX_OFF ) ,
particle : crate :: block_transformer :: TransformParticle :: WaxOff ,
disallowed_faces : vec ! [] ,
loot : None ,
drop_strategy : crate :: block_transformer :: DropStrategy :: FromMiddle ,
update_from_neighbors : false ,
transform_type : crate :: block_transformer :: TransformType :: CopperChest ,
consume_on_use : true ,
item_damage_per_use : 1i32 ,
} ,
crate :: block_transformer :: BlockTransformData {block_state_provider : BlockStateProviderKind :: RuleBased {fallback : None ,
rules : vec ! [RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_COPPER_DOOR ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: COPPER_DOOR ,
properties : & [("facing" ,
"north" ) ,
("half" ,
"lower" ) ,
("hinge" ,
"left" ) ,
("open" ,
"false" ) ,
("powered" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_EXPOSED_COPPER_DOOR ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: EXPOSED_COPPER_DOOR ,
properties : & [("facing" ,
"north" ) ,
("half" ,
"lower" ) ,
("hinge" ,
"left" ) ,
("open" ,
"false" ) ,
("powered" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_WEATHERED_COPPER_DOOR ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: WEATHERED_COPPER_DOOR ,
properties : & [("facing" ,
"north" ) ,
("half" ,
"lower" ) ,
("hinge" ,
"left" ) ,
("open" ,
"false" ) ,
("powered" ,
"false" ) ] ,
} } ) } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: WAXED_OXIDIZED_COPPER_DOOR ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: CopyProperties {source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: OXIDIZED_COPPER_DOOR ,
properties : & [("facing" ,
"north" ) ,
("half" ,
"lower" ) ,
("hinge" ,
"left" ) ,
("open" ,
"false" ) ,
("powered" ,
"false" ) ] ,
} } ) } ,
} ] ,
} ,
sound : crate :: sound_event :: SoundEventHolder :: Registry (& crate :: sound_events :: ITEM_AXE_WAX_OFF ) ,
particle : crate :: block_transformer :: TransformParticle :: WaxOff ,
disallowed_faces : vec ! [] ,
loot : None ,
drop_strategy : crate :: block_transformer :: DropStrategy :: FromMiddle ,
update_from_neighbors : false ,
transform_type : crate :: block_transformer :: TransformType :: SingleBlock ,
consume_on_use : true ,
item_damage_per_use : 1i32 ,
} ] ,
nbt : axe_nbt ,
} ) ;
fn hoe_nbt () -> NbtList {NbtList :: Compound (vec ! [{let mut compound = NbtCompound :: new () ;
compound . insert ("block_state_provider" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:rule_based" ) ;
compound . insert ("rules" ,
NbtTag :: List (NbtList :: from (vec ! [{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:all_of" ) ;
compound . insert ("predicates" ,
NbtTag :: List (NbtList :: from (vec ! [{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_block_tag" ) ;
compound . insert ("tag" ,
"minecraft:turns_into_farmland" ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_block_tag" ) ;
compound . insert ("tag" ,
"minecraft:air" ) ;
compound . insert ("offset" ,
NbtTag :: IntArray (vec ! [0i32 ,
1i32 ,
0i32 ] ) ) ;
NbtTag :: Compound (compound ) } ] ) ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:farmland" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("moisture" ,
"0" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:all_of" ) ;
compound . insert ("predicates" ,
NbtTag :: List (NbtList :: from (vec ! [{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:coarse_dirt" . into () ) ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_block_tag" ) ;
compound . insert ("tag" ,
"minecraft:air" ) ;
compound . insert ("offset" ,
NbtTag :: IntArray (vec ! [0i32 ,
1i32 ,
0i32 ] ) ) ;
NbtTag :: Compound (compound ) } ] ) ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:dirt" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ] ) ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("disallowed_faces" ,
NbtList :: String (vec ! ["down" . into () ] ) ) ;
compound . insert ("item_damage_per_use" ,
1i32 ) ;
compound . insert ("sound" ,
"minecraft:item.hoe.till" ) ;
compound } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("block_state_provider" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:rule_based" ) ;
compound . insert ("rules" ,
NbtTag :: List (NbtList :: from (vec ! [{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_blocks" ) ;
compound . insert ("blocks" ,
NbtTag :: String ("minecraft:rooted_dirt" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:dirt" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ] ) ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("drop_strategy" ,
"clicked_face" ) ;
compound . insert ("item_damage_per_use" ,
1i32 ) ;
compound . insert ("loot" ,
"minecraft:till/rooted_dirt" ) ;
compound . insert ("sound" ,
"minecraft:item.hoe.till" ) ;
compound } ] ) } pub static HOE : LazyLock < BlockTransformer > = LazyLock :: new (|| BlockTransformer {key : Identifier :: vanilla_static ("hoe" ) ,
transforms : vec ! [crate :: block_transformer :: BlockTransformData {block_state_provider : BlockStateProviderKind :: RuleBased {fallback : None ,
rules : vec ! [RuleBasedStateProviderRule {if_true : BlockPredicate :: AllOf {predicates : vec ! [BlockPredicate :: MatchingBlockTag {tag : Identifier :: vanilla_static ("turns_into_farmland" ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
BlockPredicate :: MatchingBlockTag {tag : Identifier :: vanilla_static ("air" ) ,
offset : IVec3 :: new (0i32 ,
1i32 ,
0i32 ) } ] } ,
then : BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: FARMLAND ,
properties : & [("moisture" ,
"0" ) ] ,
} } ,
} ,
RuleBasedStateProviderRule {if_true : BlockPredicate :: AllOf {predicates : vec ! [BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: COARSE_DIRT ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
BlockPredicate :: MatchingBlockTag {tag : Identifier :: vanilla_static ("air" ) ,
offset : IVec3 :: new (0i32 ,
1i32 ,
0i32 ) } ] } ,
then : BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: DIRT ,
properties : & [] ,
} } ,
} ] ,
} ,
sound : crate :: sound_event :: SoundEventHolder :: Registry (& crate :: sound_events :: ITEM_HOE_TILL ) ,
particle : crate :: block_transformer :: TransformParticle :: None ,
disallowed_faces : vec ! [steel_utils :: Direction :: Down ] ,
loot : None ,
drop_strategy : crate :: block_transformer :: DropStrategy :: FromMiddle ,
update_from_neighbors : true ,
transform_type : crate :: block_transformer :: TransformType :: SingleBlock ,
consume_on_use : true ,
item_damage_per_use : 1i32 ,
} ,
crate :: block_transformer :: BlockTransformData {block_state_provider : BlockStateProviderKind :: RuleBased {fallback : None ,
rules : vec ! [RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlocks {blocks : BlockRefList (vec ! [& vanilla_blocks :: ROOTED_DIRT ] ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: DIRT ,
properties : & [] ,
} } ,
} ] ,
} ,
sound : crate :: sound_event :: SoundEventHolder :: Registry (& crate :: sound_events :: ITEM_HOE_TILL ) ,
particle : crate :: block_transformer :: TransformParticle :: None ,
disallowed_faces : vec ! [] ,
loot : Some (Identifier :: new_static ("minecraft" ,
"till/rooted_dirt" ) ) ,
drop_strategy : crate :: block_transformer :: DropStrategy :: ClickedFace ,
update_from_neighbors : true ,
transform_type : crate :: block_transformer :: TransformType :: SingleBlock ,
consume_on_use : true ,
item_damage_per_use : 1i32 ,
} ] ,
nbt : hoe_nbt ,
} ) ;
fn shovel_nbt () -> NbtList {NbtList :: Compound (vec ! [{let mut compound = NbtCompound :: new () ;
compound . insert ("block_state_provider" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:rule_based" ) ;
compound . insert ("rules" ,
NbtTag :: List (NbtList :: from (vec ! [{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:all_of" ) ;
compound . insert ("predicates" ,
NbtTag :: List (NbtList :: from (vec ! [{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_block_tag" ) ;
compound . insert ("tag" ,
"minecraft:turns_into_dirt_path" ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_block_tag" ) ;
compound . insert ("tag" ,
"minecraft:air" ) ;
compound . insert ("offset" ,
NbtTag :: IntArray (vec ! [0i32 ,
1i32 ,
0i32 ] ) ) ;
NbtTag :: Compound (compound ) } ] ) ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:dirt_path" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ] ) ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("disallowed_faces" ,
NbtList :: String (vec ! ["down" . into () ] ) ) ;
compound . insert ("item_damage_per_use" ,
1i32 ) ;
compound . insert ("sound" ,
"minecraft:item.shovel.flatten" ) ;
compound } ] ) } pub static SHOVEL : LazyLock < BlockTransformer > = LazyLock :: new (|| BlockTransformer {key : Identifier :: vanilla_static ("shovel" ) ,
transforms : vec ! [crate :: block_transformer :: BlockTransformData {block_state_provider : BlockStateProviderKind :: RuleBased {fallback : None ,
rules : vec ! [RuleBasedStateProviderRule {if_true : BlockPredicate :: AllOf {predicates : vec ! [BlockPredicate :: MatchingBlockTag {tag : Identifier :: vanilla_static ("turns_into_dirt_path" ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
BlockPredicate :: MatchingBlockTag {tag : Identifier :: vanilla_static ("air" ) ,
offset : IVec3 :: new (0i32 ,
1i32 ,
0i32 ) } ] } ,
then : BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: DIRT_PATH ,
properties : & [] ,
} } ,
} ] ,
} ,
sound : crate :: sound_event :: SoundEventHolder :: Registry (& crate :: sound_events :: ITEM_SHOVEL_FLATTEN ) ,
particle : crate :: block_transformer :: TransformParticle :: None ,
disallowed_faces : vec ! [steel_utils :: Direction :: Down ] ,
loot : None ,
drop_strategy : crate :: block_transformer :: DropStrategy :: FromMiddle ,
update_from_neighbors : true ,
transform_type : crate :: block_transformer :: TransformType :: SingleBlock ,
consume_on_use : true ,
item_damage_per_use : 1i32 ,
} ] ,
nbt : shovel_nbt ,
} ) ;
pub fn register_block_transformers (registry : & mut BlockTransformerRegistry ) {registry . register (& * AXE ) ;
registry . register (& * HOE ) ;
registry . register (& * SHOVEL ) ;
} 