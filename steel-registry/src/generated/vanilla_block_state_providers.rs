use crate :: {feature :: * ,
vanilla_blocks ,
vanilla_fluids } ;
use steel_utils :: Identifier ;
use steel_utils :: value_providers :: IntProvider ;
use std :: sync :: {LazyLock ,
OnceLock } ;
use simdnbt :: owned :: {NbtCompound ,
NbtList ,
NbtTag } ;
use glam :: IVec3 ;
fn cave_vines_body_nbt () -> NbtCompound {let NbtTag :: Compound (compound ) = ({let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:weighted" ) ;
compound . insert ("entries" ,
NbtTag :: List (NbtList :: from (vec ! [{let mut compound = NbtCompound :: new () ;
compound . insert ("data" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:cave_vines_plant" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("weight" ,
4i32 ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("data" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:cave_vines_plant" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("berries" ,
"true" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("weight" ,
1i32 ) ;
NbtTag :: Compound (compound ) } ] ) ) ) ;
NbtTag :: Compound (compound ) } ) else {unreachable ! ("block state provider registry entries always encode as a compound" ) } ;
compound } pub static CAVE_VINES_BODY : LazyLock < BlockStateProvider > = LazyLock :: new (|| {BlockStateProvider {key : Identifier :: vanilla_static ("cave_vines_body" ) ,
kind : BlockStateProviderKind :: Weighted {entries : vec ! [WeightedBlockState {data : BlockStateData {block : & vanilla_blocks :: CAVE_VINES_PLANT ,
properties : & [] ,
} ,
weight : 4i32 } ,
WeightedBlockState {data : BlockStateData {block : & vanilla_blocks :: CAVE_VINES_PLANT ,
properties : & [("berries" ,
"true" ) ] ,
} ,
weight : 1i32 } ] } ,
nbt : cave_vines_body_nbt ,
id : OnceLock :: new () ,
} } ) ;
fn cave_vines_head_nbt () -> NbtCompound {let NbtTag :: Compound (compound ) = ({let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:randomized_int" ) ;
compound . insert ("property" ,
"age" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:weighted" ) ;
compound . insert ("entries" ,
NbtTag :: List (NbtList :: from (vec ! [{let mut compound = NbtCompound :: new () ;
compound . insert ("data" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:cave_vines" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("weight" ,
4i32 ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("data" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:cave_vines" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("age" ,
"0" ) ;
properties . insert ("berries" ,
"true" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("weight" ,
1i32 ) ;
NbtTag :: Compound (compound ) } ] ) ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("values" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:uniform" ) ;
compound . insert ("min_inclusive" ,
23i32 ) ;
compound . insert ("max_inclusive" ,
25i32 ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) else {unreachable ! ("block state provider registry entries always encode as a compound" ) } ;
compound } pub static CAVE_VINES_HEAD : LazyLock < BlockStateProvider > = LazyLock :: new (|| {BlockStateProvider {key : Identifier :: vanilla_static ("cave_vines_head" ) ,
kind : BlockStateProviderKind :: RandomizedInt {property : "age" . to_string () ,
source : Box :: new (BlockStateProviderKind :: Weighted {entries : vec ! [WeightedBlockState {data : BlockStateData {block : & vanilla_blocks :: CAVE_VINES ,
properties : & [] ,
} ,
weight : 4i32 } ,
WeightedBlockState {data : BlockStateData {block : & vanilla_blocks :: CAVE_VINES ,
properties : & [("age" ,
"0" ) ,
("berries" ,
"true" ) ] ,
} ,
weight : 1i32 } ] } ) ,
values : IntProvider :: Uniform {min_inclusive : 23i32 ,
max_inclusive : 25i32 ,
} ,
} ,
nbt : cave_vines_head_nbt ,
id : OnceLock :: new () ,
} } ) ;
fn flower_flower_forest_nbt () -> NbtCompound {let NbtTag :: Compound (compound ) = ({let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:noise" ) ;
compound . insert ("noise" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("base_amplitude" ,
0.955388882960065f64 ) ;
compound . insert ("base_octave" ,
0i32 ) ;
compound . insert ("octave_count" ,
1i32 ) ;
compound . insert ("normalize" ,
NbtTag :: Byte (1i8 ) ) ;
compound . insert ("amplitude_modifiers" ,
NbtTag :: List (NbtList :: Empty ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("scale" ,
0.020833334f32 ) ;
compound . insert ("seed" ,
2345i64 ) ;
compound . insert ("states" ,
NbtTag :: List (NbtList :: from (vec ! [{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:dandelion" . into () ) ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:poppy" . into () ) ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:allium" . into () ) ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:azure_bluet" . into () ) ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:red_tulip" . into () ) ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:orange_tulip" . into () ) ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:white_tulip" . into () ) ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:pink_tulip" . into () ) ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:oxeye_daisy" . into () ) ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:cornflower" . into () ) ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:lily_of_the_valley" . into () ) ) ;
NbtTag :: Compound (compound ) } ] ) ) ) ;
NbtTag :: Compound (compound ) } ) else {unreachable ! ("block state provider registry entries always encode as a compound" ) } ;
compound } pub static FLOWER_FLOWER_FOREST : LazyLock < BlockStateProvider > = LazyLock :: new (|| {BlockStateProvider {key : Identifier :: vanilla_static ("flower_flower_forest" ) ,
kind : BlockStateProviderKind :: Noise (NoiseProvider {noise : FeatureNoiseParameters {base_amplitude : 0.955388882960065f64 ,
base_octave : 0i32 ,
octave_count : 1i32 ,
normalize : true ,
amplitude_modifiers : vec ! [] ,
} ,
scale : 0.020833334f32 ,
seed : 2345i64 ,
states : vec ! [BlockStateData {block : & vanilla_blocks :: DANDELION ,
properties : & [] ,
} ,
BlockStateData {block : & vanilla_blocks :: POPPY ,
properties : & [] ,
} ,
BlockStateData {block : & vanilla_blocks :: ALLIUM ,
properties : & [] ,
} ,
BlockStateData {block : & vanilla_blocks :: AZURE_BLUET ,
properties : & [] ,
} ,
BlockStateData {block : & vanilla_blocks :: RED_TULIP ,
properties : & [] ,
} ,
BlockStateData {block : & vanilla_blocks :: ORANGE_TULIP ,
properties : & [] ,
} ,
BlockStateData {block : & vanilla_blocks :: WHITE_TULIP ,
properties : & [] ,
} ,
BlockStateData {block : & vanilla_blocks :: PINK_TULIP ,
properties : & [] ,
} ,
BlockStateData {block : & vanilla_blocks :: OXEYE_DAISY ,
properties : & [] ,
} ,
BlockStateData {block : & vanilla_blocks :: CORNFLOWER ,
properties : & [] ,
} ,
BlockStateData {block : & vanilla_blocks :: LILY_OF_THE_VALLEY ,
properties : & [] ,
} ] ,
} ) ,
nbt : flower_flower_forest_nbt ,
id : OnceLock :: new () ,
} } ) ;
fn flower_meadow_nbt () -> NbtCompound {let NbtTag :: Compound (compound ) = ({let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:dual_noise" ) ;
compound . insert ("noise" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("base_amplitude" ,
0.955388882960065f64 ) ;
compound . insert ("base_octave" ,
- 3i32 ) ;
compound . insert ("octave_count" ,
1i32 ) ;
compound . insert ("normalize" ,
NbtTag :: Byte (1i8 ) ) ;
compound . insert ("amplitude_modifiers" ,
NbtTag :: List (NbtList :: Empty ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("scale" ,
1f32 ) ;
compound . insert ("seed" ,
2345i64 ) ;
compound . insert ("slow_noise" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("base_amplitude" ,
0.955388882960065f64 ) ;
compound . insert ("base_octave" ,
- 10i32 ) ;
compound . insert ("octave_count" ,
1i32 ) ;
compound . insert ("normalize" ,
NbtTag :: Byte (1i8 ) ) ;
compound . insert ("amplitude_modifiers" ,
NbtTag :: List (NbtList :: Empty ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("slow_scale" ,
1f32 ) ;
compound . insert ("states" ,
NbtTag :: List (NbtList :: from (vec ! [{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:tall_grass" . into () ) ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:allium" . into () ) ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:poppy" . into () ) ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:azure_bluet" . into () ) ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:dandelion" . into () ) ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:cornflower" . into () ) ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:oxeye_daisy" . into () ) ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:short_grass" . into () ) ) ;
NbtTag :: Compound (compound ) } ] ) ) ) ;
compound . insert ("variety" ,
NbtTag :: IntArray (vec ! [1i32 ,
3i32 ] ) ) ;
NbtTag :: Compound (compound ) } ) else {unreachable ! ("block state provider registry entries always encode as a compound" ) } ;
compound } pub static FLOWER_MEADOW : LazyLock < BlockStateProvider > = LazyLock :: new (|| {BlockStateProvider {key : Identifier :: vanilla_static ("flower_meadow" ) ,
kind : BlockStateProviderKind :: DualNoise (DualNoiseProvider {noise : FeatureNoiseParameters {base_amplitude : 0.955388882960065f64 ,
base_octave : - 3i32 ,
octave_count : 1i32 ,
normalize : true ,
amplitude_modifiers : vec ! [] ,
} ,
scale : 1f32 ,
seed : 2345i64 ,
slow_noise : FeatureNoiseParameters {base_amplitude : 0.955388882960065f64 ,
base_octave : - 10i32 ,
octave_count : 1i32 ,
normalize : true ,
amplitude_modifiers : vec ! [] ,
} ,
slow_scale : 1f32 ,
states : vec ! [BlockStateData {block : & vanilla_blocks :: TALL_GRASS ,
properties : & [] ,
} ,
BlockStateData {block : & vanilla_blocks :: ALLIUM ,
properties : & [] ,
} ,
BlockStateData {block : & vanilla_blocks :: POPPY ,
properties : & [] ,
} ,
BlockStateData {block : & vanilla_blocks :: AZURE_BLUET ,
properties : & [] ,
} ,
BlockStateData {block : & vanilla_blocks :: DANDELION ,
properties : & [] ,
} ,
BlockStateData {block : & vanilla_blocks :: CORNFLOWER ,
properties : & [] ,
} ,
BlockStateData {block : & vanilla_blocks :: OXEYE_DAISY ,
properties : & [] ,
} ,
BlockStateData {block : & vanilla_blocks :: SHORT_GRASS ,
properties : & [] ,
} ] ,
variety : [1i32 ,
3i32 ] ,
} ) ,
nbt : flower_meadow_nbt ,
id : OnceLock :: new () ,
} } ) ;
fn flower_plain_nbt () -> NbtCompound {let NbtTag :: Compound (compound ) = ({let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:noise_threshold" ) ;
compound . insert ("noise" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("base_amplitude" ,
0.955388882960065f64 ) ;
compound . insert ("base_octave" ,
0i32 ) ;
compound . insert ("octave_count" ,
1i32 ) ;
compound . insert ("normalize" ,
NbtTag :: Byte (1i8 ) ) ;
compound . insert ("amplitude_modifiers" ,
NbtTag :: List (NbtList :: Empty ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("scale" ,
0.005f32 ) ;
compound . insert ("seed" ,
2345i64 ) ;
compound . insert ("threshold" ,
- 0.8f32 ) ;
compound . insert ("high_chance" ,
0.33333334f32 ) ;
compound . insert ("default_state" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:dandelion" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("low_states" ,
NbtTag :: List (NbtList :: from (vec ! [{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:orange_tulip" . into () ) ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:red_tulip" . into () ) ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:pink_tulip" . into () ) ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:white_tulip" . into () ) ) ;
NbtTag :: Compound (compound ) } ] ) ) ) ;
compound . insert ("high_states" ,
NbtTag :: List (NbtList :: from (vec ! [{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:poppy" . into () ) ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:azure_bluet" . into () ) ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:oxeye_daisy" . into () ) ) ;
NbtTag :: Compound (compound ) } ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:cornflower" . into () ) ) ;
NbtTag :: Compound (compound ) } ] ) ) ) ;
NbtTag :: Compound (compound ) } ) else {unreachable ! ("block state provider registry entries always encode as a compound" ) } ;
compound } pub static FLOWER_PLAIN : LazyLock < BlockStateProvider > = LazyLock :: new (|| {BlockStateProvider {key : Identifier :: vanilla_static ("flower_plain" ) ,
kind : BlockStateProviderKind :: NoiseThreshold (NoiseThresholdProvider {noise : FeatureNoiseParameters {base_amplitude : 0.955388882960065f64 ,
base_octave : 0i32 ,
octave_count : 1i32 ,
normalize : true ,
amplitude_modifiers : vec ! [] ,
} ,
scale : 0.005f32 ,
seed : 2345i64 ,
threshold : - 0.8f32 ,
high_chance : 0.33333334f32 ,
default_state : BlockStateData {block : & vanilla_blocks :: DANDELION ,
properties : & [] ,
} ,
low_states : vec ! [BlockStateData {block : & vanilla_blocks :: ORANGE_TULIP ,
properties : & [] ,
} ,
BlockStateData {block : & vanilla_blocks :: RED_TULIP ,
properties : & [] ,
} ,
BlockStateData {block : & vanilla_blocks :: PINK_TULIP ,
properties : & [] ,
} ,
BlockStateData {block : & vanilla_blocks :: WHITE_TULIP ,
properties : & [] ,
} ] ,
high_states : vec ! [BlockStateData {block : & vanilla_blocks :: POPPY ,
properties : & [] ,
} ,
BlockStateData {block : & vanilla_blocks :: AZURE_BLUET ,
properties : & [] ,
} ,
BlockStateData {block : & vanilla_blocks :: OXEYE_DAISY ,
properties : & [] ,
} ,
BlockStateData {block : & vanilla_blocks :: CORNFLOWER ,
properties : & [] ,
} ] ,
} ) ,
nbt : flower_plain_nbt ,
id : OnceLock :: new () ,
} } ) ;
fn mangrove_propagule_nbt () -> NbtCompound {let NbtTag :: Compound (compound ) = ({let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:randomized_int" ) ;
compound . insert ("property" ,
"age" ) ;
compound . insert ("source" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:mangrove_propagule" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("age" ,
"0" ) ;
properties . insert ("hanging" ,
"true" ) ;
properties . insert ("stage" ,
"0" ) ;
properties . insert ("waterlogged" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("values" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:uniform" ) ;
compound . insert ("min_inclusive" ,
0i32 ) ;
compound . insert ("max_inclusive" ,
4i32 ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) else {unreachable ! ("block state provider registry entries always encode as a compound" ) } ;
compound } pub static MANGROVE_PROPAGULE : LazyLock < BlockStateProvider > = LazyLock :: new (|| {BlockStateProvider {key : Identifier :: vanilla_static ("mangrove_propagule" ) ,
kind : BlockStateProviderKind :: RandomizedInt {property : "age" . to_string () ,
source : Box :: new (BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: MANGROVE_PROPAGULE ,
properties : & [("age" ,
"0" ) ,
("hanging" ,
"true" ) ,
("stage" ,
"0" ) ,
("waterlogged" ,
"false" ) ] ,
} } ) ,
values : IntProvider :: Uniform {min_inclusive : 0i32 ,
max_inclusive : 4i32 ,
} ,
} ,
nbt : mangrove_propagule_nbt ,
id : OnceLock :: new () ,
} } ) ;
fn podzol_beneath_tree_nbt () -> NbtCompound {let NbtTag :: Compound (compound ) = ({let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:rule_based" ) ;
compound . insert ("rules" ,
NbtTag :: List (NbtList :: from (vec ! [{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_block_tag" ) ;
compound . insert ("tag" ,
"minecraft:beneath_tree_podzol_replaceable" ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:podzol" . into () ) ) ;
let mut properties = NbtCompound :: new () ;
properties . insert ("snowy" ,
"false" ) ;
compound . insert ("properties" ,
NbtTag :: Compound (properties ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ] ) ) ) ;
NbtTag :: Compound (compound ) } ) else {unreachable ! ("block state provider registry entries always encode as a compound" ) } ;
compound } pub static PODZOL_BENEATH_TREE : LazyLock < BlockStateProvider > = LazyLock :: new (|| {BlockStateProvider {key : Identifier :: vanilla_static ("podzol_beneath_tree" ) ,
kind : BlockStateProviderKind :: RuleBased {fallback : None ,
rules : vec ! [RuleBasedStateProviderRule {if_true : BlockPredicate :: MatchingBlockTag {tag : Identifier :: vanilla_static ("beneath_tree_podzol_replaceable" ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ,
then : BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: PODZOL ,
properties : & [("snowy" ,
"false" ) ] ,
} } ,
} ] ,
} ,
nbt : podzol_beneath_tree_nbt ,
id : OnceLock :: new () ,
} } ) ;
fn soil_beneath_tree_nbt () -> NbtCompound {let NbtTag :: Compound (compound ) = ({let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:rule_based" ) ;
compound . insert ("rules" ,
NbtTag :: List (NbtList :: from (vec ! [{let mut compound = NbtCompound :: new () ;
compound . insert ("if_true" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:not" ) ;
compound . insert ("predicate" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("type" ,
"minecraft:matching_block_tag" ) ;
compound . insert ("tag" ,
"minecraft:cannot_replace_below_tree_trunk" ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ) ;
compound . insert ("then" ,
{let mut compound = NbtCompound :: new () ;
compound . insert ("id" ,
NbtTag :: String ("minecraft:dirt" . into () ) ) ;
NbtTag :: Compound (compound ) } ) ;
NbtTag :: Compound (compound ) } ] ) ) ) ;
NbtTag :: Compound (compound ) } ) else {unreachable ! ("block state provider registry entries always encode as a compound" ) } ;
compound } pub static SOIL_BENEATH_TREE : LazyLock < BlockStateProvider > = LazyLock :: new (|| {BlockStateProvider {key : Identifier :: vanilla_static ("soil_beneath_tree" ) ,
kind : BlockStateProviderKind :: RuleBased {fallback : None ,
rules : vec ! [RuleBasedStateProviderRule {if_true : BlockPredicate :: Not {predicate : Box :: new (BlockPredicate :: MatchingBlockTag {tag : Identifier :: vanilla_static ("cannot_replace_below_tree_trunk" ) ,
offset : IVec3 :: new (0i32 ,
0i32 ,
0i32 ) } ) } ,
then : BlockStateProviderKind :: Simple {state : BlockStateData {block : & vanilla_blocks :: DIRT ,
properties : & [] ,
} } ,
} ] ,
} ,
nbt : soil_beneath_tree_nbt ,
id : OnceLock :: new () ,
} } ) ;
pub fn register_block_state_providers (registry : & mut BlockStateProviderRegistry ) {registry . register (& CAVE_VINES_BODY ) ;
registry . register (& CAVE_VINES_HEAD ) ;
registry . register (& FLOWER_FLOWER_FOREST ) ;
registry . register (& FLOWER_MEADOW ) ;
registry . register (& FLOWER_PLAIN ) ;
registry . register (& MANGROVE_PROPAGULE ) ;
registry . register (& PODZOL_BENEATH_TREE ) ;
registry . register (& SOIL_BENEATH_TREE ) ;
} 