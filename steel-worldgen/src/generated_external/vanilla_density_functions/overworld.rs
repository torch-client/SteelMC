use steel_registry :: RegistryExt ;
use steel_registry :: blocks :: block_state_ext :: BlockStateExt ;
use std :: simd :: Simd ;
use std :: simd :: Select ;
use std :: simd :: cmp :: SimdOrd ;
use std :: simd :: cmp :: SimdPartialEq ;
use std :: simd :: cmp :: SimdPartialOrd ;
use std :: simd :: num :: SimdInt ;
use std :: simd :: num :: SimdFloat ;
use steel_worldgen :: density :: spline_eval ;
use steel_worldgen :: density :: RarityValueMapper ;
use steel_math :: {clamp ,
map_clamped } ;
use steel_worldgen :: noise :: NormalNoise ;
use steel_worldgen :: random :: {PositionalRandom ,
RandomSplitter } ;
# [doc = r" All noise generators needed by this dimension's density functions." ] # [doc = r"" ] # [doc = r" Created at runtime from a seed via the `create` method." ] pub struct OverworldNoises {pub n_aquifer_barrier : NormalNoise ,
pub n_aquifer_fluid_level_floodedness : NormalNoise ,
pub n_aquifer_fluid_level_spread : NormalNoise ,
pub n_aquifer_lava : NormalNoise ,
pub n_cave_cheese : NormalNoise ,
pub n_cave_entrance : NormalNoise ,
pub n_cave_layer : NormalNoise ,
pub n_continentalness : NormalNoise ,
pub n_erosion : NormalNoise ,
pub n_jagged : NormalNoise ,
pub n_noodle : NormalNoise ,
pub n_noodle_ridge_a : NormalNoise ,
pub n_noodle_ridge_b : NormalNoise ,
pub n_noodle_thickness : NormalNoise ,
pub n_offset : NormalNoise ,
pub n_ore_gap : NormalNoise ,
pub n_ore_vein_a : NormalNoise ,
pub n_ore_vein_b : NormalNoise ,
pub n_ore_veininess : NormalNoise ,
pub n_pillar : NormalNoise ,
pub n_pillar_rareness : NormalNoise ,
pub n_pillar_thickness : NormalNoise ,
pub n_ridge : NormalNoise ,
pub n_spaghetti_2d : NormalNoise ,
pub n_spaghetti_2d_elevation : NormalNoise ,
pub n_spaghetti_2d_modulator : NormalNoise ,
pub n_spaghetti_2d_thickness : NormalNoise ,
pub n_spaghetti_3d_1 : NormalNoise ,
pub n_spaghetti_3d_2 : NormalNoise ,
pub n_spaghetti_3d_rarity : NormalNoise ,
pub n_spaghetti_3d_thickness : NormalNoise ,
pub n_spaghetti_roughness : NormalNoise ,
pub n_spaghetti_roughness_modulator : NormalNoise ,
pub n_temperature : NormalNoise ,
pub n_vegetation : NormalNoise ,
pub blended_noise : steel_worldgen :: noise :: BlendedNoise ,
# [doc = r" Datapack numbers, copied from the installed worldgen data." ] pub slots : steel_worldgen :: data :: Slots ,
# [doc = r" Values derived from `slots`, see `derived_values`." ] pub derived : [f32 ;
2 ] ,
} impl OverworldNoises {# [doc = r" Create all noise generators from a world seed, positional splitter, and noise parameters." ] # [doc = r"" ] # [doc = r" # Panics" ] # [doc = r" If `steel_worldgen::data::install` has not been called." ] pub fn create (seed : u64 ,
splitter : & RandomSplitter ,
params : & rustc_hash :: FxHashMap < String ,
steel_worldgen :: density :: NoiseParameters > ,
) -> Self {let _ = seed ;
let slots = steel_worldgen :: data :: slots () ;
let blended_noise_parameters = Self :: blended_noise_parameters (slots ) ;
Self {n_aquifer_barrier : {let p = params . get ("minecraft:aquifer_barrier" ) . expect (concat ! ("missing noise params: " ,
"minecraft:aquifer_barrier" ) ) ;
p . create (splitter ,
"minecraft:aquifer_barrier" ) } ,
n_aquifer_fluid_level_floodedness : {let p = params . get ("minecraft:aquifer_fluid_level_floodedness" ) . expect (concat ! ("missing noise params: " ,
"minecraft:aquifer_fluid_level_floodedness" ) ) ;
p . create (splitter ,
"minecraft:aquifer_fluid_level_floodedness" ) } ,
n_aquifer_fluid_level_spread : {let p = params . get ("minecraft:aquifer_fluid_level_spread" ) . expect (concat ! ("missing noise params: " ,
"minecraft:aquifer_fluid_level_spread" ) ) ;
p . create (splitter ,
"minecraft:aquifer_fluid_level_spread" ) } ,
n_aquifer_lava : {let p = params . get ("minecraft:aquifer_lava" ) . expect (concat ! ("missing noise params: " ,
"minecraft:aquifer_lava" ) ) ;
p . create (splitter ,
"minecraft:aquifer_lava" ) } ,
n_cave_cheese : {let p = params . get ("minecraft:cave_cheese" ) . expect (concat ! ("missing noise params: " ,
"minecraft:cave_cheese" ) ) ;
p . create (splitter ,
"minecraft:cave_cheese" ) } ,
n_cave_entrance : {let p = params . get ("minecraft:cave_entrance" ) . expect (concat ! ("missing noise params: " ,
"minecraft:cave_entrance" ) ) ;
p . create (splitter ,
"minecraft:cave_entrance" ) } ,
n_cave_layer : {let p = params . get ("minecraft:cave_layer" ) . expect (concat ! ("missing noise params: " ,
"minecraft:cave_layer" ) ) ;
p . create (splitter ,
"minecraft:cave_layer" ) } ,
n_continentalness : {let p = params . get ("minecraft:continentalness" ) . expect (concat ! ("missing noise params: " ,
"minecraft:continentalness" ) ) ;
p . create (splitter ,
"minecraft:continentalness" ) } ,
n_erosion : {let p = params . get ("minecraft:erosion" ) . expect (concat ! ("missing noise params: " ,
"minecraft:erosion" ) ) ;
p . create (splitter ,
"minecraft:erosion" ) } ,
n_jagged : {let p = params . get ("minecraft:jagged" ) . expect (concat ! ("missing noise params: " ,
"minecraft:jagged" ) ) ;
p . create (splitter ,
"minecraft:jagged" ) } ,
n_noodle : {let p = params . get ("minecraft:noodle" ) . expect (concat ! ("missing noise params: " ,
"minecraft:noodle" ) ) ;
p . create (splitter ,
"minecraft:noodle" ) } ,
n_noodle_ridge_a : {let p = params . get ("minecraft:noodle_ridge_a" ) . expect (concat ! ("missing noise params: " ,
"minecraft:noodle_ridge_a" ) ) ;
p . create (splitter ,
"minecraft:noodle_ridge_a" ) } ,
n_noodle_ridge_b : {let p = params . get ("minecraft:noodle_ridge_b" ) . expect (concat ! ("missing noise params: " ,
"minecraft:noodle_ridge_b" ) ) ;
p . create (splitter ,
"minecraft:noodle_ridge_b" ) } ,
n_noodle_thickness : {let p = params . get ("minecraft:noodle_thickness" ) . expect (concat ! ("missing noise params: " ,
"minecraft:noodle_thickness" ) ) ;
p . create (splitter ,
"minecraft:noodle_thickness" ) } ,
n_offset : {let p = params . get ("minecraft:offset" ) . expect (concat ! ("missing noise params: " ,
"minecraft:offset" ) ) ;
p . create (splitter ,
"minecraft:offset" ) } ,
n_ore_gap : {let p = params . get ("minecraft:ore_gap" ) . expect (concat ! ("missing noise params: " ,
"minecraft:ore_gap" ) ) ;
p . create (splitter ,
"minecraft:ore_gap" ) } ,
n_ore_vein_a : {let p = params . get ("minecraft:ore_vein_a" ) . expect (concat ! ("missing noise params: " ,
"minecraft:ore_vein_a" ) ) ;
p . create (splitter ,
"minecraft:ore_vein_a" ) } ,
n_ore_vein_b : {let p = params . get ("minecraft:ore_vein_b" ) . expect (concat ! ("missing noise params: " ,
"minecraft:ore_vein_b" ) ) ;
p . create (splitter ,
"minecraft:ore_vein_b" ) } ,
n_ore_veininess : {let p = params . get ("minecraft:ore_veininess" ) . expect (concat ! ("missing noise params: " ,
"minecraft:ore_veininess" ) ) ;
p . create (splitter ,
"minecraft:ore_veininess" ) } ,
n_pillar : {let p = params . get ("minecraft:pillar" ) . expect (concat ! ("missing noise params: " ,
"minecraft:pillar" ) ) ;
p . create (splitter ,
"minecraft:pillar" ) } ,
n_pillar_rareness : {let p = params . get ("minecraft:pillar_rareness" ) . expect (concat ! ("missing noise params: " ,
"minecraft:pillar_rareness" ) ) ;
p . create (splitter ,
"minecraft:pillar_rareness" ) } ,
n_pillar_thickness : {let p = params . get ("minecraft:pillar_thickness" ) . expect (concat ! ("missing noise params: " ,
"minecraft:pillar_thickness" ) ) ;
p . create (splitter ,
"minecraft:pillar_thickness" ) } ,
n_ridge : {let p = params . get ("minecraft:ridge" ) . expect (concat ! ("missing noise params: " ,
"minecraft:ridge" ) ) ;
p . create (splitter ,
"minecraft:ridge" ) } ,
n_spaghetti_2d : {let p = params . get ("minecraft:spaghetti_2d" ) . expect (concat ! ("missing noise params: " ,
"minecraft:spaghetti_2d" ) ) ;
p . create (splitter ,
"minecraft:spaghetti_2d" ) } ,
n_spaghetti_2d_elevation : {let p = params . get ("minecraft:spaghetti_2d_elevation" ) . expect (concat ! ("missing noise params: " ,
"minecraft:spaghetti_2d_elevation" ) ) ;
p . create (splitter ,
"minecraft:spaghetti_2d_elevation" ) } ,
n_spaghetti_2d_modulator : {let p = params . get ("minecraft:spaghetti_2d_modulator" ) . expect (concat ! ("missing noise params: " ,
"minecraft:spaghetti_2d_modulator" ) ) ;
p . create (splitter ,
"minecraft:spaghetti_2d_modulator" ) } ,
n_spaghetti_2d_thickness : {let p = params . get ("minecraft:spaghetti_2d_thickness" ) . expect (concat ! ("missing noise params: " ,
"minecraft:spaghetti_2d_thickness" ) ) ;
p . create (splitter ,
"minecraft:spaghetti_2d_thickness" ) } ,
n_spaghetti_3d_1 : {let p = params . get ("minecraft:spaghetti_3d_1" ) . expect (concat ! ("missing noise params: " ,
"minecraft:spaghetti_3d_1" ) ) ;
p . create (splitter ,
"minecraft:spaghetti_3d_1" ) } ,
n_spaghetti_3d_2 : {let p = params . get ("minecraft:spaghetti_3d_2" ) . expect (concat ! ("missing noise params: " ,
"minecraft:spaghetti_3d_2" ) ) ;
p . create (splitter ,
"minecraft:spaghetti_3d_2" ) } ,
n_spaghetti_3d_rarity : {let p = params . get ("minecraft:spaghetti_3d_rarity" ) . expect (concat ! ("missing noise params: " ,
"minecraft:spaghetti_3d_rarity" ) ) ;
p . create (splitter ,
"minecraft:spaghetti_3d_rarity" ) } ,
n_spaghetti_3d_thickness : {let p = params . get ("minecraft:spaghetti_3d_thickness" ) . expect (concat ! ("missing noise params: " ,
"minecraft:spaghetti_3d_thickness" ) ) ;
p . create (splitter ,
"minecraft:spaghetti_3d_thickness" ) } ,
n_spaghetti_roughness : {let p = params . get ("minecraft:spaghetti_roughness" ) . expect (concat ! ("missing noise params: " ,
"minecraft:spaghetti_roughness" ) ) ;
p . create (splitter ,
"minecraft:spaghetti_roughness" ) } ,
n_spaghetti_roughness_modulator : {let p = params . get ("minecraft:spaghetti_roughness_modulator" ) . expect (concat ! ("missing noise params: " ,
"minecraft:spaghetti_roughness_modulator" ) ) ;
p . create (splitter ,
"minecraft:spaghetti_roughness_modulator" ) } ,
n_temperature : {let p = params . get ("minecraft:temperature" ) . expect (concat ! ("missing noise params: " ,
"minecraft:temperature" ) ) ;
p . create (splitter ,
"minecraft:temperature" ) } ,
n_vegetation : {let p = params . get ("minecraft:vegetation" ) . expect (concat ! ("missing noise params: " ,
"minecraft:vegetation" ) ) ;
p . create (splitter ,
"minecraft:vegetation" ) } ,
blended_noise : {use steel_worldgen :: random :: PositionalRandom ;
use steel_worldgen :: random :: name_hash :: NameHash ;
const TERRAIN_HASH : NameHash = NameHash :: new ("minecraft:terrain" ) ;
let mut terrain_random = splitter . with_hash_of (& TERRAIN_HASH ) ;
steel_worldgen :: noise :: BlendedNoise :: new (& mut terrain_random ,
blended_noise_parameters [0 ] ,
blended_noise_parameters [1 ] ,
blended_noise_parameters [2 ] ,
blended_noise_parameters [3 ] ,
blended_noise_parameters [4 ] ,
) } ,
slots : * slots ,
derived : Self :: derived_values (slots ) ,
} } # [doc = r" Values derived from datapack numbers (static bounds used to" ] # [doc = r" skip branches), computed from `slots`." ] # [must_use ] pub fn derived_values (slots : & steel_worldgen :: data :: Slots ) -> [f32 ;
2 ] {let _ = slots ;
[(f32 :: min (slots . f32 [14 ] ,
(slots . f32 [14 ] + (((slots . i32 [3 ] - slots . i32 [2 ] ) as f32 ) * ((slots . f32 [15 ] - slots . f32 [14 ] ) / ((slots . i32 [3 ] - slots . i32 [2 ] ) as f32 ) ) ) ) ) - slots . f32 [4 ] ) ,
(f32 :: min (slots . f32 [14 ] ,
(slots . f32 [14 ] + (((slots . i32 [3 ] - slots . i32 [2 ] ) as f32 ) * ((slots . f32 [15 ] - slots . f32 [14 ] ) / ((slots . i32 [3 ] - slots . i32 [2 ] ) as f32 ) ) ) ) ) - slots . f32 [17 ] ) ] } # [doc = r" `old_blended_noise` parameters: xz scale, y scale, xz factor," ] # [doc = r" y factor, smear scale multiplier." ] # [must_use ] pub fn blended_noise_parameters (slots : & steel_worldgen :: data :: Slots ) -> [f64 ;
5 ] {[slots . f64 [10 ] ,
slots . f64 [18 ] ,
slots . f64 [19 ] ,
slots . f64 [20 ] ,
slots . f64 [12 ] ] } } # [doc = r" Column-level cache for xz-only density function results." ] # [doc = r"" ] # [doc = r" Supports two modes:" ] # [doc = r" - **Grid mode** (`init_grid()` called): Pre-computes a 2D grid of all" ] # [doc = r"   in-chunk quart positions. `ensure()` does O(1) grid lookups for exact" ] # [doc = r"   grid points and evaluates other positions on the fly." ] # [doc = r" - **No-grid mode** (default): Single-entry lazy cache that recomputes" ] # [doc = r"   when the exact coordinates change." ] # [derive (Clone ) ] pub struct OverworldColumnCache {# [doc = r" Raw x block coordinate (for non-flat router functions)." ] pub x : i32 ,
# [doc = r" Raw z block coordinate (for non-flat router functions)." ] pub z : i32 ,
# [doc = r" X coordinate used to evaluate the cached values." ] qx : i32 ,
# [doc = r" Z coordinate used to evaluate the cached values." ] qz : i32 ,
valid : bool ,
grid_first_quart_x : i32 ,
grid_first_quart_z : i32 ,
has_grid : bool ,
pub df_shift_x : f32 ,
pub df_shift_z : f32 ,
pub df_overworld__continents : f32 ,
pub df_overworld__erosion : f32 ,
pub df_overworld__ridges : f32 ,
pub df_overworld__ridges_folded : f32 ,
pub df_overworld__offset : f32 ,
pub df_overworld__factor : f32 ,
pub df_overworld__jaggedness : f32 ,
pub df_overworld__preliminary_surface_level : f32 ,
pub df_overworld__temperature : f32 ,
pub df_overworld__vegetation : f32 ,
pub router_continentalness : f32 ,
pub router_erosion : f32 ,
pub router_preliminary_surface_level : f32 ,
pub router_ridges : f32 ,
pub router_temperature : f32 ,
pub router_vegetation : f32 ,
pub inline_noise_0 : f32 ,
pub inline_noise_1 : f32 ,
grid_df_shift_x : [f32 ;
25 ] ,
grid_df_shift_z : [f32 ;
25 ] ,
grid_df_overworld__continents : [f32 ;
25 ] ,
grid_df_overworld__erosion : [f32 ;
25 ] ,
grid_df_overworld__ridges : [f32 ;
25 ] ,
grid_df_overworld__ridges_folded : [f32 ;
25 ] ,
grid_df_overworld__offset : [f32 ;
25 ] ,
grid_df_overworld__factor : [f32 ;
25 ] ,
grid_df_overworld__jaggedness : [f32 ;
25 ] ,
grid_df_overworld__preliminary_surface_level : [f32 ;
25 ] ,
grid_df_overworld__temperature : [f32 ;
25 ] ,
grid_df_overworld__vegetation : [f32 ;
25 ] ,
grid_router_continentalness : [f32 ;
25 ] ,
grid_router_erosion : [f32 ;
25 ] ,
grid_router_preliminary_surface_level : [f32 ;
25 ] ,
grid_router_ridges : [f32 ;
25 ] ,
grid_router_temperature : [f32 ;
25 ] ,
grid_router_vegetation : [f32 ;
25 ] ,
grid_inline_noise_0 : [f32 ;
25 ] ,
grid_inline_noise_1 : [f32 ;
25 ] } impl OverworldColumnCache {# [doc = r" Grid side length (quart positions per axis)." ] const GRID_SIDE : i32 = 5 ;
# [doc = r" Create a new column cache without a pre-computed grid." ] # [must_use ] pub fn new () -> Self {Self {x : 0 ,
z : 0 ,
qx : i32 :: MIN ,
qz : i32 :: MIN ,
valid : false ,
grid_first_quart_x : 0 ,
grid_first_quart_z : 0 ,
has_grid : false ,
df_shift_x : 0.0 ,
df_shift_z : 0.0 ,
df_overworld__continents : 0.0 ,
df_overworld__erosion : 0.0 ,
df_overworld__ridges : 0.0 ,
df_overworld__ridges_folded : 0.0 ,
df_overworld__offset : 0.0 ,
df_overworld__factor : 0.0 ,
df_overworld__jaggedness : 0.0 ,
df_overworld__preliminary_surface_level : 0.0 ,
df_overworld__temperature : 0.0 ,
df_overworld__vegetation : 0.0 ,
router_continentalness : 0.0 ,
router_erosion : 0.0 ,
router_preliminary_surface_level : 0.0 ,
router_ridges : 0.0 ,
router_temperature : 0.0 ,
router_vegetation : 0.0 ,
inline_noise_0 : 0.0 ,
inline_noise_1 : 0.0 ,
grid_df_shift_x : [0.0 ;
25 ] ,
grid_df_shift_z : [0.0 ;
25 ] ,
grid_df_overworld__continents : [0.0 ;
25 ] ,
grid_df_overworld__erosion : [0.0 ;
25 ] ,
grid_df_overworld__ridges : [0.0 ;
25 ] ,
grid_df_overworld__ridges_folded : [0.0 ;
25 ] ,
grid_df_overworld__offset : [0.0 ;
25 ] ,
grid_df_overworld__factor : [0.0 ;
25 ] ,
grid_df_overworld__jaggedness : [0.0 ;
25 ] ,
grid_df_overworld__preliminary_surface_level : [0.0 ;
25 ] ,
grid_df_overworld__temperature : [0.0 ;
25 ] ,
grid_df_overworld__vegetation : [0.0 ;
25 ] ,
grid_router_continentalness : [0.0 ;
25 ] ,
grid_router_erosion : [0.0 ;
25 ] ,
grid_router_preliminary_surface_level : [0.0 ;
25 ] ,
grid_router_ridges : [0.0 ;
25 ] ,
grid_router_temperature : [0.0 ;
25 ] ,
grid_router_vegetation : [0.0 ;
25 ] ,
grid_inline_noise_0 : [0.0 ;
25 ] ,
grid_inline_noise_1 : [0.0 ;
25 ] } } # [doc = r" Pre-compute flat-cached values for all quart positions in a chunk." ] # [doc = r"" ] # [doc = r" After this call, `ensure()` for matching grid points copies from" ] # [doc = r" the grid (O(1)). Other positions are evaluated at their exact" ] # [doc = r" coordinates." ] pub fn init_grid (& mut self ,
chunk_block_x : i32 ,
chunk_block_z : i32 ,
noises : & OverworldNoises ) {self . grid_first_quart_x = chunk_block_x >> 2 ;
self . grid_first_quart_z = chunk_block_z >> 2 ;
self . has_grid = true ;
self . valid = false ;
for rel_z in 0 .. Self :: GRID_SIDE {for rel_x in 0 .. Self :: GRID_SIDE {let x = ((self . grid_first_quart_x + rel_x ) << 2 ) as f64 ;
let z = ((self . grid_first_quart_z + rel_z ) << 2 ) as f64 ;
let idx = (rel_z * Self :: GRID_SIDE + rel_x ) as usize ;
let val = compute_shift_x (noises ,
& * self ,
x ,
z ) ;
self . df_shift_x = val ;
let val = compute_shift_z (noises ,
& * self ,
x ,
z ) ;
self . df_shift_z = val ;
let val = compute_overworld__continents (noises ,
& * self ,
x ,
z ) ;
self . df_overworld__continents = val ;
let val = compute_overworld__erosion (noises ,
& * self ,
x ,
z ) ;
self . df_overworld__erosion = val ;
let val = compute_overworld__ridges (noises ,
& * self ,
x ,
z ) ;
self . df_overworld__ridges = val ;
let val = compute_overworld__ridges_folded (noises ,
& * self ,
x ,
z ) ;
self . df_overworld__ridges_folded = val ;
let val = compute_overworld__offset (noises ,
& * self ,
x ,
z ) ;
self . df_overworld__offset = val ;
let val = compute_overworld__factor (noises ,
& * self ,
x ,
z ) ;
self . df_overworld__factor = val ;
let val = compute_overworld__jaggedness (noises ,
& * self ,
x ,
z ) ;
self . df_overworld__jaggedness = val ;
let val = compute_overworld__preliminary_surface_level (noises ,
& * self ,
x ,
z ) ;
self . df_overworld__preliminary_surface_level = val ;
let val = compute_overworld__temperature (noises ,
& * self ,
x ,
z ) ;
self . df_overworld__temperature = val ;
let val = compute_overworld__vegetation (noises ,
& * self ,
x ,
z ) ;
self . df_overworld__vegetation = val ;
self . grid_df_shift_x [idx ] = self . df_shift_x ;
self . grid_df_shift_z [idx ] = self . df_shift_z ;
self . grid_df_overworld__continents [idx ] = self . df_overworld__continents ;
self . grid_df_overworld__erosion [idx ] = self . df_overworld__erosion ;
self . grid_df_overworld__ridges [idx ] = self . df_overworld__ridges ;
self . grid_df_overworld__ridges_folded [idx ] = self . df_overworld__ridges_folded ;
self . grid_df_overworld__offset [idx ] = self . df_overworld__offset ;
self . grid_df_overworld__factor [idx ] = self . df_overworld__factor ;
self . grid_df_overworld__jaggedness [idx ] = self . df_overworld__jaggedness ;
self . grid_df_overworld__preliminary_surface_level [idx ] = self . df_overworld__preliminary_surface_level ;
self . grid_df_overworld__temperature [idx ] = self . df_overworld__temperature ;
self . grid_df_overworld__vegetation [idx ] = self . df_overworld__vegetation ;
let val = compute_router_continentalness (noises ,
& * self ,
x ,
z ) ;
self . router_continentalness = val ;
let val = compute_router_erosion (noises ,
& * self ,
x ,
z ) ;
self . router_erosion = val ;
let val = compute_router_preliminary_surface_level (noises ,
& * self ,
x ,
z ) ;
self . router_preliminary_surface_level = val ;
let val = compute_router_ridges (noises ,
& * self ,
x ,
z ) ;
self . router_ridges = val ;
let val = compute_router_temperature (noises ,
& * self ,
x ,
z ) ;
self . router_temperature = val ;
let val = compute_router_vegetation (noises ,
& * self ,
x ,
z ) ;
self . router_vegetation = val ;
self . grid_router_continentalness [idx ] = self . router_continentalness ;
self . grid_router_erosion [idx ] = self . router_erosion ;
self . grid_router_preliminary_surface_level [idx ] = self . router_preliminary_surface_level ;
self . grid_router_ridges [idx ] = self . router_ridges ;
self . grid_router_temperature [idx ] = self . router_temperature ;
self . grid_router_vegetation [idx ] = self . router_vegetation ;
self . inline_noise_0 = noises . n_jagged . get_value_xz (x * noises . slots . f64 [15 ] ,
z * noises . slots . f64 [15 ] ) ;
self . inline_noise_1 = noises . n_spaghetti_2d_elevation . get_value_xz (x * noises . slots . f64 [0 ] ,
z * noises . slots . f64 [0 ] ) ;
self . grid_inline_noise_0 [idx ] = self . inline_noise_0 ;
self . grid_inline_noise_1 [idx ] = self . inline_noise_1 ;
} } } # [doc = r" Ensure the cache is populated for the given `(x, z)` block coordinates." ] # [doc = r"" ] # [doc = r" Grid-aligned in-bounds positions load from the pre-computed grid." ] # [doc = r" Every other position is evaluated at its exact coordinates." ] pub fn ensure (& mut self ,
x : i32 ,
z : i32 ,
noises : & OverworldNoises ) {self . x = x ;
self . z = z ;
let quart_x = x >> 2 ;
let quart_z = z >> 2 ;
if self . has_grid {let rel_x = quart_x - self . grid_first_quart_x ;
let rel_z = quart_z - self . grid_first_quart_z ;
if x & 3 == 0 && z & 3 == 0 && rel_x >= 0 && rel_z >= 0 && rel_x < Self :: GRID_SIDE && rel_z < Self :: GRID_SIDE {let eval_x = quart_x << 2 ;
let eval_z = quart_z << 2 ;
if self . valid && self . qx == eval_x && self . qz == eval_z {return ;
} let idx = (rel_z * Self :: GRID_SIDE + rel_x ) as usize ;
self . df_shift_x = self . grid_df_shift_x [idx ] ;
self . df_shift_z = self . grid_df_shift_z [idx ] ;
self . df_overworld__continents = self . grid_df_overworld__continents [idx ] ;
self . df_overworld__erosion = self . grid_df_overworld__erosion [idx ] ;
self . df_overworld__ridges = self . grid_df_overworld__ridges [idx ] ;
self . df_overworld__ridges_folded = self . grid_df_overworld__ridges_folded [idx ] ;
self . df_overworld__offset = self . grid_df_overworld__offset [idx ] ;
self . df_overworld__factor = self . grid_df_overworld__factor [idx ] ;
self . df_overworld__jaggedness = self . grid_df_overworld__jaggedness [idx ] ;
self . df_overworld__preliminary_surface_level = self . grid_df_overworld__preliminary_surface_level [idx ] ;
self . df_overworld__temperature = self . grid_df_overworld__temperature [idx ] ;
self . df_overworld__vegetation = self . grid_df_overworld__vegetation [idx ] ;
self . router_continentalness = self . grid_router_continentalness [idx ] ;
self . router_erosion = self . grid_router_erosion [idx ] ;
self . router_preliminary_surface_level = self . grid_router_preliminary_surface_level [idx ] ;
self . router_ridges = self . grid_router_ridges [idx ] ;
self . router_temperature = self . grid_router_temperature [idx ] ;
self . router_vegetation = self . grid_router_vegetation [idx ] ;
self . inline_noise_0 = self . grid_inline_noise_0 [idx ] ;
self . inline_noise_1 = self . grid_inline_noise_1 [idx ] ;
self . qx = eval_x ;
self . qz = eval_z ;
self . valid = true ;
return ;
} if self . valid && self . qx == x && self . qz == z {return ;
} self . qx = x ;
self . qz = z ;
let x = x as f64 ;
let z = z as f64 ;
let val = compute_shift_x (noises ,
& * self ,
x ,
z ) ;
self . df_shift_x = val ;
let val = compute_shift_z (noises ,
& * self ,
x ,
z ) ;
self . df_shift_z = val ;
let val = compute_overworld__continents (noises ,
& * self ,
x ,
z ) ;
self . df_overworld__continents = val ;
let val = compute_overworld__erosion (noises ,
& * self ,
x ,
z ) ;
self . df_overworld__erosion = val ;
let val = compute_overworld__ridges (noises ,
& * self ,
x ,
z ) ;
self . df_overworld__ridges = val ;
let val = compute_overworld__ridges_folded (noises ,
& * self ,
x ,
z ) ;
self . df_overworld__ridges_folded = val ;
let val = compute_overworld__offset (noises ,
& * self ,
x ,
z ) ;
self . df_overworld__offset = val ;
let val = compute_overworld__factor (noises ,
& * self ,
x ,
z ) ;
self . df_overworld__factor = val ;
let val = compute_overworld__jaggedness (noises ,
& * self ,
x ,
z ) ;
self . df_overworld__jaggedness = val ;
let val = compute_overworld__preliminary_surface_level (noises ,
& * self ,
x ,
z ) ;
self . df_overworld__preliminary_surface_level = val ;
let val = compute_overworld__temperature (noises ,
& * self ,
x ,
z ) ;
self . df_overworld__temperature = val ;
let val = compute_overworld__vegetation (noises ,
& * self ,
x ,
z ) ;
self . df_overworld__vegetation = val ;
let val = compute_router_continentalness (noises ,
& * self ,
x ,
z ) ;
self . router_continentalness = val ;
let val = compute_router_erosion (noises ,
& * self ,
x ,
z ) ;
self . router_erosion = val ;
let val = compute_router_preliminary_surface_level (noises ,
& * self ,
x ,
z ) ;
self . router_preliminary_surface_level = val ;
let val = compute_router_ridges (noises ,
& * self ,
x ,
z ) ;
self . router_ridges = val ;
let val = compute_router_temperature (noises ,
& * self ,
x ,
z ) ;
self . router_temperature = val ;
let val = compute_router_vegetation (noises ,
& * self ,
x ,
z ) ;
self . router_vegetation = val ;
self . inline_noise_0 = noises . n_jagged . get_value_xz (x * noises . slots . f64 [15 ] ,
z * noises . slots . f64 [15 ] ) ;
self . inline_noise_1 = noises . n_spaghetti_2d_elevation . get_value_xz (x * noises . slots . f64 [0 ] ,
z * noises . slots . f64 [0 ] ) ;
self . valid = true ;
return ;
} if self . valid && self . qx == x && self . qz == z {return ;
} self . qx = x ;
self . qz = z ;
let x = x as f64 ;
let z = z as f64 ;
let val = compute_shift_x (noises ,
& * self ,
x ,
z ) ;
self . df_shift_x = val ;
let val = compute_shift_z (noises ,
& * self ,
x ,
z ) ;
self . df_shift_z = val ;
let val = compute_overworld__continents (noises ,
& * self ,
x ,
z ) ;
self . df_overworld__continents = val ;
let val = compute_overworld__erosion (noises ,
& * self ,
x ,
z ) ;
self . df_overworld__erosion = val ;
let val = compute_overworld__ridges (noises ,
& * self ,
x ,
z ) ;
self . df_overworld__ridges = val ;
let val = compute_overworld__ridges_folded (noises ,
& * self ,
x ,
z ) ;
self . df_overworld__ridges_folded = val ;
let val = compute_overworld__offset (noises ,
& * self ,
x ,
z ) ;
self . df_overworld__offset = val ;
let val = compute_overworld__factor (noises ,
& * self ,
x ,
z ) ;
self . df_overworld__factor = val ;
let val = compute_overworld__jaggedness (noises ,
& * self ,
x ,
z ) ;
self . df_overworld__jaggedness = val ;
let val = compute_overworld__preliminary_surface_level (noises ,
& * self ,
x ,
z ) ;
self . df_overworld__preliminary_surface_level = val ;
let val = compute_overworld__temperature (noises ,
& * self ,
x ,
z ) ;
self . df_overworld__temperature = val ;
let val = compute_overworld__vegetation (noises ,
& * self ,
x ,
z ) ;
self . df_overworld__vegetation = val ;
let val = compute_router_continentalness (noises ,
& * self ,
x ,
z ) ;
self . router_continentalness = val ;
let val = compute_router_erosion (noises ,
& * self ,
x ,
z ) ;
self . router_erosion = val ;
let val = compute_router_preliminary_surface_level (noises ,
& * self ,
x ,
z ) ;
self . router_preliminary_surface_level = val ;
let val = compute_router_ridges (noises ,
& * self ,
x ,
z ) ;
self . router_ridges = val ;
let val = compute_router_temperature (noises ,
& * self ,
x ,
z ) ;
self . router_temperature = val ;
let val = compute_router_vegetation (noises ,
& * self ,
x ,
z ) ;
self . router_vegetation = val ;
self . inline_noise_0 = noises . n_jagged . get_value_xz (x * noises . slots . f64 [15 ] ,
z * noises . slots . f64 [15 ] ) ;
self . inline_noise_1 = noises . n_spaghetti_2d_elevation . get_value_xz (x * noises . slots . f64 [0 ] ,
z * noises . slots . f64 [0 ] ) ;
self . valid = true ;
} } # [doc = "`minecraft:overworld/base_3d_noise`" ] # [inline ] fn compute_overworld__base_3d_noise (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {(noises . blended_noise . compute (x ,
y ,
z ) as f32 ) as f32 } # [doc = "`minecraft:overworld/caves/spaghetti_roughness_function`" ] # [inline ] fn compute_overworld__caves__spaghetti_roughness_function (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {((((((((((noises . n_spaghetti_roughness_modulator . get_value (x * noises . slots . f64 [0 ] ,
y * noises . slots . f64 [0 ] ,
z * noises . slots . f64 [0 ] ) ) as f32 ) * ((noises . slots . f32 [0 ] ) as f32 ) ) ) as f32 ) + ((noises . slots . f32 [0 ] ) as f32 ) ) ) as f32 ) * (((((((noises . n_spaghetti_roughness . get_value (x * noises . slots . f64 [0 ] ,
y * noises . slots . f64 [0 ] ,
z * noises . slots . f64 [0 ] ) ) as f32 ) . abs () ) as f32 ) + ((noises . slots . f32 [1 ] ) as f32 ) ) ) as f32 ) ) ) as f32 } # [doc = "`minecraft:overworld/caves/entrances`" ] # [inline ] fn compute_overworld__caves__entrances (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {({let __sc_a = (((((((noises . n_cave_entrance . get_value (x * noises . slots . f64 [1 ] ,
y * noises . slots . f64 [2 ] ,
z * noises . slots . f64 [1 ] ) ) as f32 ) + ((noises . slots . f32 [2 ] ) as f32 ) ) ) as f32 ) + (({let __coordinate = (y as i32 ) . clamp (noises . slots . i32 [0 ] ,
noises . slots . i32 [1 ] ) - noises . slots . i32 [0 ] ;
noises . slots . f32 [3 ] + __coordinate as f32 * ((noises . slots . f32 [4 ] - noises . slots . f32 [3 ] ) / (noises . slots . i32 [1 ] - noises . slots . i32 [0 ] ) as f32 ) } ) as f32 ) ) ) as f32 ;
let __sc_b = ((((compute_overworld__caves__spaghetti_roughness_function (noises ,
cache ,
x ,
y ,
z ) ) as f32 ) + ((((((({let __cse_0 = (noises . n_spaghetti_3d_rarity . get_value (x * noises . slots . f64 [3 ] ,
y * noises . slots . f64 [0 ] ,
z * noises . slots . f64 [3 ] ) ) as f32 ;
{let __sc_a = ((({let __branch_input_1 = (__cse_0 ) as f32 ;
if __branch_input_1 < noises . slots . f32 [10 ] {((((noises . n_spaghetti_3d_1 . get_value (x * noises . slots . f64 [4 ] ,
y * noises . slots . f64 [4 ] ,
z * noises . slots . f64 [4 ] ) ) as f32 ) * ((noises . slots . f32 [5 ] ) as f32 ) ) ) as f32 } else {if __branch_input_1 < noises . slots . f32 [4 ] {((((noises . n_spaghetti_3d_1 . get_value (x * noises . slots . f64 [0 ] ,
y * noises . slots . f64 [0 ] ,
z * noises . slots . f64 [0 ] ) ) as f32 ) * ((noises . slots . f32 [6 ] ) as f32 ) ) ) as f32 } else {if __branch_input_1 < noises . slots . f32 [9 ] {((((noises . n_spaghetti_3d_1 . get_value (x * noises . slots . f64 [5 ] ,
y * noises . slots . f64 [5 ] ,
z * noises . slots . f64 [5 ] ) ) as f32 ) * ((noises . slots . f32 [7 ] ) as f32 ) ) ) as f32 } else {((((noises . n_spaghetti_3d_1 . get_value (x * noises . slots . f64 [2 ] ,
y * noises . slots . f64 [2 ] ,
z * noises . slots . f64 [2 ] ) ) as f32 ) * ((noises . slots . f32 [8 ] ) as f32 ) ) ) as f32 } } } } ) as f32 ) . abs () ) as f32 ;
let __sc_b = ((({let __branch_input_2 = (__cse_0 ) as f32 ;
if __branch_input_2 < noises . slots . f32 [10 ] {((((noises . n_spaghetti_3d_2 . get_value (x * noises . slots . f64 [4 ] ,
y * noises . slots . f64 [4 ] ,
z * noises . slots . f64 [4 ] ) ) as f32 ) * ((noises . slots . f32 [5 ] ) as f32 ) ) ) as f32 } else {if __branch_input_2 < noises . slots . f32 [4 ] {((((noises . n_spaghetti_3d_2 . get_value (x * noises . slots . f64 [0 ] ,
y * noises . slots . f64 [0 ] ,
z * noises . slots . f64 [0 ] ) ) as f32 ) * ((noises . slots . f32 [6 ] ) as f32 ) ) ) as f32 } else {if __branch_input_2 < noises . slots . f32 [9 ] {((((noises . n_spaghetti_3d_2 . get_value (x * noises . slots . f64 [5 ] ,
y * noises . slots . f64 [5 ] ,
z * noises . slots . f64 [5 ] ) ) as f32 ) * ((noises . slots . f32 [7 ] ) as f32 ) ) ) as f32 } else {((((noises . n_spaghetti_3d_2 . get_value (x * noises . slots . f64 [2 ] ,
y * noises . slots . f64 [2 ] ,
z * noises . slots . f64 [2 ] ) ) as f32 ) * ((noises . slots . f32 [8 ] ) as f32 ) ) ) as f32 } } } } ) as f32 ) . abs () ) as f32 ;
if __sc_a > __sc_b {__sc_a } else {__sc_b } } } ) as f32 ) + ((((((((noises . n_spaghetti_3d_thickness . get_value (x * noises . slots . f64 [0 ] ,
y * noises . slots . f64 [0 ] ,
z * noises . slots . f64 [0 ] ) ) as f32 ) * ((noises . slots . f32 [11 ] ) as f32 ) ) ) as f32 ) + ((noises . slots . f32 [12 ] ) as f32 ) ) ) as f32 ) ) ) as f32 ) . clamp (noises . slots . f32 [13 ] ,
noises . slots . f32 [6 ] ) ) as f32 ) ) ) as f32 ;
if __sc_a < __sc_b {__sc_a } else {__sc_b } } ) as f32 } # [doc = "`minecraft:y`" ] # [inline ] fn compute_y (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {({let __coordinate = (y as i32 ) . clamp (noises . slots . i32 [2 ] ,
noises . slots . i32 [3 ] ) - noises . slots . i32 [2 ] ;
noises . slots . f32 [14 ] + __coordinate as f32 * ((noises . slots . f32 [15 ] - noises . slots . f32 [14 ] ) / (noises . slots . i32 [3 ] - noises . slots . i32 [2 ] ) as f32 ) } ) as f32 } # [doc = "`minecraft:overworld/caves/noodle`" ] # [inline ] fn compute_overworld__caves__noodle (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {({let __branch_input_4 = (({let __branch_input_3 = (compute_y (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_3 >= noises . slots . f32 [17 ] && __branch_input_3 < noises . slots . f32 [18 ] {(noises . n_noodle . get_value (x * noises . slots . f64 [0 ] ,
y * noises . slots . f64 [0 ] ,
z * noises . slots . f64 [0 ] ) ) as f32 } else {(noises . slots . f32 [13 ] ) as f32 } } ) as f32 ) as f32 ;
if __branch_input_4 >= noises . slots . f32 [16 ] && __branch_input_4 < noises . slots . f32 [4 ] {(noises . slots . f32 [19 ] ) as f32 } else {({let __cse_5 = (compute_y (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
(((({let __branch_input_6 = __cse_5 ;
if __branch_input_6 >= noises . slots . f32 [17 ] && __branch_input_6 < noises . slots . f32 [18 ] {(((((((noises . n_noodle_thickness . get_value (x * noises . slots . f64 [0 ] ,
y * noises . slots . f64 [0 ] ,
z * noises . slots . f64 [0 ] ) ) as f32 ) * ((noises . slots . f32 [20 ] ) as f32 ) ) ) as f32 ) + ((noises . slots . f32 [21 ] ) as f32 ) ) ) as f32 } else {(noises . slots . f32 [4 ] ) as f32 } } ) as f32 ) as f32 ) + ((((({let __sc_a = (((({let __branch_input_7 = __cse_5 ;
if __branch_input_7 >= noises . slots . f32 [17 ] && __branch_input_7 < noises . slots . f32 [18 ] {(noises . n_noodle_ridge_a . get_value (x * noises . slots . f64 [6 ] ,
y * noises . slots . f64 [6 ] ,
z * noises . slots . f64 [6 ] ) ) as f32 } else {(noises . slots . f32 [4 ] ) as f32 } } ) as f32 ) as f32 ) . abs () ) as f32 ;
let __sc_b = (((({let __branch_input_8 = __cse_5 ;
if __branch_input_8 >= noises . slots . f32 [17 ] && __branch_input_8 < noises . slots . f32 [18 ] {(noises . n_noodle_ridge_b . get_value (x * noises . slots . f64 [6 ] ,
y * noises . slots . f64 [6 ] ,
z * noises . slots . f64 [6 ] ) ) as f32 } else {(noises . slots . f32 [4 ] ) as f32 } } ) as f32 ) as f32 ) . abs () ) as f32 ;
if __sc_a > __sc_b {__sc_a } else {__sc_b } } ) as f32 ) * ((noises . slots . f32 [7 ] ) as f32 ) ) ) as f32 ) ) } ) as f32 } } ) as f32 } # [doc = "`minecraft:overworld/caves/pillars`" ] # [inline ] fn compute_overworld__caves__pillars (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {((((((((((noises . n_pillar . get_value (x * noises . slots . f64 [7 ] ,
y * noises . slots . f64 [8 ] ,
z * noises . slots . f64 [7 ] ) ) as f32 ) * ((noises . slots . f32 [8 ] ) as f32 ) ) ) as f32 ) + ((((((((noises . n_pillar_rareness . get_value (x * noises . slots . f64 [0 ] ,
y * noises . slots . f64 [0 ] ,
z * noises . slots . f64 [0 ] ) ) as f32 ) * ((noises . slots . f32 [13 ] ) as f32 ) ) ) as f32 ) + ((noises . slots . f32 [13 ] ) as f32 ) ) ) as f32 ) ) ) as f32 ) * (({let v = (((((((noises . n_pillar_thickness . get_value (x * noises . slots . f64 [0 ] ,
y * noises . slots . f64 [0 ] ,
z * noises . slots . f64 [0 ] ) ) as f32 ) * ((noises . slots . f32 [22 ] ) as f32 ) ) ) as f32 ) + ((noises . slots . f32 [22 ] ) as f32 ) ) ) as f32 ;
v * v * v } ) as f32 ) ) ) as f32 } # [doc = "`minecraft:overworld/caves/spaghetti_2d_thickness_modulator`" ] # [inline ] fn compute_overworld__caves__spaghetti_2d_thickness_modulator (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {(((((((noises . n_spaghetti_2d_thickness . get_value (x * noises . slots . f64 [3 ] ,
y * noises . slots . f64 [0 ] ,
z * noises . slots . f64 [3 ] ) ) as f32 ) * ((noises . slots . f32 [23 ] ) as f32 ) ) ) as f32 ) + ((noises . slots . f32 [24 ] ) as f32 ) ) ) as f32 } # [doc = "`minecraft:overworld/caves/spaghetti_2d`" ] # [inline ] fn compute_overworld__caves__spaghetti_2d (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {((({let __cse_9 = (compute_overworld__caves__spaghetti_2d_thickness_modulator (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
{let __sc_a = (((((({let __branch_input_10 = (noises . n_spaghetti_2d_modulator . get_value (x * noises . slots . f64 [3 ] ,
y * noises . slots . f64 [0 ] ,
z * noises . slots . f64 [3 ] ) ) as f32 ;
if __branch_input_10 < noises . slots . f32 [26 ] {((((noises . n_spaghetti_2d . get_value (x * noises . slots . f64 [3 ] ,
y * noises . slots . f64 [3 ] ,
z * noises . slots . f64 [3 ] ) ) as f32 ) * ((noises . slots . f32 [9 ] ) as f32 ) ) ) as f32 } else {if __branch_input_10 < noises . slots . f32 [10 ] {((((noises . n_spaghetti_2d . get_value (x * noises . slots . f64 [4 ] ,
y * noises . slots . f64 [4 ] ,
z * noises . slots . f64 [4 ] ) ) as f32 ) * ((noises . slots . f32 [5 ] ) as f32 ) ) ) as f32 } else {if __branch_input_10 < noises . slots . f32 [9 ] {((((noises . n_spaghetti_2d . get_value (x * noises . slots . f64 [0 ] ,
y * noises . slots . f64 [0 ] ,
z * noises . slots . f64 [0 ] ) ) as f32 ) * ((noises . slots . f32 [6 ] ) as f32 ) ) ) as f32 } else {if __branch_input_10 < noises . slots . f32 [5 ] {((((noises . n_spaghetti_2d . get_value (x * noises . slots . f64 [2 ] ,
y * noises . slots . f64 [2 ] ,
z * noises . slots . f64 [2 ] ) ) as f32 ) * ((noises . slots . f32 [8 ] ) as f32 ) ) ) as f32 } else {((((noises . n_spaghetti_2d . get_value (x * noises . slots . f64 [9 ] ,
y * noises . slots . f64 [9 ] ,
z * noises . slots . f64 [9 ] ) ) as f32 ) * ((noises . slots . f32 [25 ] ) as f32 ) ) ) as f32 } } } } } ) as f32 ) . abs () ) as f32 ) + ((((__cse_9 ) * ((noises . slots . f32 [27 ] ) as f32 ) ) ) as f32 ) ) ) as f32 ;
let __sc_b = ({let v = ((((((((((((cache . inline_noise_1 ) * ((noises . slots . f32 [28 ] ) as f32 ) ) ) as f32 ) as f32 ) + (({let __coordinate = (y as i32 ) . clamp (noises . slots . i32 [4 ] ,
noises . slots . i32 [5 ] ) - noises . slots . i32 [4 ] ;
noises . slots . f32 [28 ] + __coordinate as f32 * ((noises . slots . f32 [29 ] - noises . slots . f32 [28 ] ) / (noises . slots . i32 [5 ] - noises . slots . i32 [4 ] ) as f32 ) } ) as f32 ) ) ) as f32 ) . abs () ) as f32 ) + (__cse_9 ) ) ) as f32 ;
v * v * v } ) as f32 ;
if __sc_a > __sc_b {__sc_a } else {__sc_b } } } ) as f32 ) . clamp (noises . slots . f32 [13 ] ,
noises . slots . f32 [6 ] ) ) as f32 } # [doc = "`minecraft:shift_x`" ] # [inline ] fn compute_shift_x (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {(noises . n_offset . get_value_xz (x * 0.25 ,
z * 0.25 ) * 4.0 ) as f32 } # [doc = "`minecraft:shift_z`" ] # [inline ] fn compute_shift_z (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {(noises . n_offset . get_value_xy (z * 0.25 ,
x * 0.25 ) * 4.0 ) as f32 } # [doc = "`minecraft:overworld/continents`" ] # [inline ] fn compute_overworld__continents (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let dx = (cache . df_shift_x ) as f32 ;
let dz = (cache . df_shift_z ) as f32 ;
noises . n_continentalness . get_value_xz (x * noises . slots . f64 [10 ] + f64 :: from (dx ) ,
z * noises . slots . f64 [10 ] + f64 :: from (dz ) ,
) } ) as f32 } # [doc = "`minecraft:overworld/erosion`" ] # [inline ] fn compute_overworld__erosion (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let dx = (cache . df_shift_x ) as f32 ;
let dz = (cache . df_shift_z ) as f32 ;
noises . n_erosion . get_value_xz (x * noises . slots . f64 [10 ] + f64 :: from (dx ) ,
z * noises . slots . f64 [10 ] + f64 :: from (dz ) ,
) } ) as f32 } # [doc = "`minecraft:overworld/ridges`" ] # [inline ] fn compute_overworld__ridges (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let dx = (cache . df_shift_x ) as f32 ;
let dz = (cache . df_shift_z ) as f32 ;
noises . n_ridge . get_value_xz (x * noises . slots . f64 [10 ] + f64 :: from (dx ) ,
z * noises . slots . f64 [10 ] + f64 :: from (dz ) ,
) } ) as f32 } # [doc = "`minecraft:overworld/ridges_folded`" ] # [inline ] fn compute_overworld__ridges_folded (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {((((((((((((((cache . df_overworld__ridges ) as f32 ) . abs () ) as f32 ) + ((noises . slots . f32 [30 ] ) as f32 ) ) ) as f32 ) . abs () ) as f32 ) + ((noises . slots . f32 [31 ] ) as f32 ) ) ) as f32 ) * ((noises . slots . f32 [32 ] ) as f32 ) ) ) as f32 } # [doc = "`minecraft:overworld/offset`" ] # [inline ] fn compute_overworld__offset (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __lerp_alpha = (1.0 ) as f32 ;
if __lerp_alpha == 0.0 {(0.0 ) as f32 } else if __lerp_alpha == 1.0 {((((noises . slots . f32 [33 ] ) as f32 ) + (({let __coord = ((cache . df_overworld__continents ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [105 ] {f64 :: from (noises . slots . f32 [34 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [105 ] ) ) } else if __coord < noises . slots . f32 [106 ] {let __y1 = noises . slots . f32 [34 ] ;
let __y2 = noises . slots . f32 [35 ] ;
let __t = (__coord - noises . slots . f32 [105 ] ) / (noises . slots . f32 [106 ] - noises . slots . f32 [105 ] ) ;
let __h = noises . slots . f32 [106 ] - noises . slots . f32 [105 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [107 ] {let __y1 = noises . slots . f32 [35 ] ;
let __y2 = noises . slots . f32 [35 ] ;
let __t = (__coord - noises . slots . f32 [106 ] ) / (noises . slots . f32 [107 ] - noises . slots . f32 [106 ] ) ;
let __h = noises . slots . f32 [107 ] - noises . slots . f32 [106 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [108 ] {let __y1 = noises . slots . f32 [35 ] ;
let __y2 = noises . slots . f32 [36 ] ;
let __t = (__coord - noises . slots . f32 [107 ] ) / (noises . slots . f32 [108 ] - noises . slots . f32 [107 ] ) ;
let __h = noises . slots . f32 [108 ] - noises . slots . f32 [107 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [109 ] {let __y1 = noises . slots . f32 [36 ] ;
let __y2 = noises . slots . f32 [36 ] ;
let __t = (__coord - noises . slots . f32 [108 ] ) / (noises . slots . f32 [109 ] - noises . slots . f32 [108 ] ) ;
let __h = noises . slots . f32 [109 ] - noises . slots . f32 [108 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [110 ] {let __y1 = noises . slots . f32 [36 ] ;
let __y2 = spline_helper_0 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [109 ] ) / (noises . slots . f32 [110 ] - noises . slots . f32 [109 ] ) ;
let __h = noises . slots . f32 [110 ] - noises . slots . f32 [109 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [54 ] {let __y1 = spline_helper_0 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_8 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [110 ] ) / (noises . slots . f32 [54 ] - noises . slots . f32 [110 ] ) ;
let __h = noises . slots . f32 [54 ] - noises . slots . f32 [110 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [63 ] {let __y1 = spline_helper_8 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_16 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [54 ] ) / (noises . slots . f32 [63 ] - noises . slots . f32 [54 ] ) ;
let __h = noises . slots . f32 [63 ] - noises . slots . f32 [54 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [111 ] {let __y1 = spline_helper_16 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_24 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [63 ] ) / (noises . slots . f32 [111 ] - noises . slots . f32 [63 ] ) ;
let __h = noises . slots . f32 [111 ] - noises . slots . f32 [63 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = spline_helper_24 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_38 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [111 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [111 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [111 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (spline_helper_38 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 ) ) ) as f32 } else {let __lerp_first = (0.0 ) as f32 ;
__lerp_first + __lerp_alpha * ((((((noises . slots . f32 [33 ] ) as f32 ) + (({let __coord = ((cache . df_overworld__continents ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [105 ] {f64 :: from (noises . slots . f32 [34 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [105 ] ) ) } else if __coord < noises . slots . f32 [106 ] {let __y1 = noises . slots . f32 [34 ] ;
let __y2 = noises . slots . f32 [35 ] ;
let __t = (__coord - noises . slots . f32 [105 ] ) / (noises . slots . f32 [106 ] - noises . slots . f32 [105 ] ) ;
let __h = noises . slots . f32 [106 ] - noises . slots . f32 [105 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [107 ] {let __y1 = noises . slots . f32 [35 ] ;
let __y2 = noises . slots . f32 [35 ] ;
let __t = (__coord - noises . slots . f32 [106 ] ) / (noises . slots . f32 [107 ] - noises . slots . f32 [106 ] ) ;
let __h = noises . slots . f32 [107 ] - noises . slots . f32 [106 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [108 ] {let __y1 = noises . slots . f32 [35 ] ;
let __y2 = noises . slots . f32 [36 ] ;
let __t = (__coord - noises . slots . f32 [107 ] ) / (noises . slots . f32 [108 ] - noises . slots . f32 [107 ] ) ;
let __h = noises . slots . f32 [108 ] - noises . slots . f32 [107 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [109 ] {let __y1 = noises . slots . f32 [36 ] ;
let __y2 = noises . slots . f32 [36 ] ;
let __t = (__coord - noises . slots . f32 [108 ] ) / (noises . slots . f32 [109 ] - noises . slots . f32 [108 ] ) ;
let __h = noises . slots . f32 [109 ] - noises . slots . f32 [108 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [110 ] {let __y1 = noises . slots . f32 [36 ] ;
let __y2 = spline_helper_0 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [109 ] ) / (noises . slots . f32 [110 ] - noises . slots . f32 [109 ] ) ;
let __h = noises . slots . f32 [110 ] - noises . slots . f32 [109 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [54 ] {let __y1 = spline_helper_0 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_8 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [110 ] ) / (noises . slots . f32 [54 ] - noises . slots . f32 [110 ] ) ;
let __h = noises . slots . f32 [54 ] - noises . slots . f32 [110 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [63 ] {let __y1 = spline_helper_8 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_16 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [54 ] ) / (noises . slots . f32 [63 ] - noises . slots . f32 [54 ] ) ;
let __h = noises . slots . f32 [63 ] - noises . slots . f32 [54 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [111 ] {let __y1 = spline_helper_16 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_24 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [63 ] ) / (noises . slots . f32 [111 ] - noises . slots . f32 [63 ] ) ;
let __h = noises . slots . f32 [111 ] - noises . slots . f32 [63 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = spline_helper_24 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_38 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [111 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [111 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [111 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (spline_helper_38 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 ) ) ) as f32 ) - __lerp_first ) } } ) as f32 } # [doc = "`minecraft:overworld/depth`" ] # [inline ] fn compute_overworld__depth (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {(((({let __coordinate = (y as i32 ) . clamp (noises . slots . i32 [4 ] ,
noises . slots . i32 [5 ] ) - noises . slots . i32 [4 ] ;
noises . slots . f32 [7 ] + __coordinate as f32 * ((noises . slots . f32 [112 ] - noises . slots . f32 [7 ] ) / (noises . slots . i32 [5 ] - noises . slots . i32 [4 ] ) as f32 ) } ) as f32 ) + ((cache . df_overworld__offset ) as f32 ) ) ) as f32 } # [doc = "`minecraft:overworld/factor`" ] # [inline ] fn compute_overworld__factor (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __lerp_alpha = (1.0 ) as f32 ;
if __lerp_alpha == 0.0 {(noises . slots . f32 [113 ] ) as f32 } else if __lerp_alpha == 1.0 {({let __coord = ((cache . df_overworld__continents ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [128 ] {f64 :: from (noises . slots . f32 [114 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [128 ] ) ) } else if __coord < noises . slots . f32 [54 ] {let __y1 = noises . slots . f32 [114 ] ;
let __y2 = spline_helper_52 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [128 ] ) / (noises . slots . f32 [54 ] - noises . slots . f32 [128 ] ) ;
let __h = noises . slots . f32 [54 ] - noises . slots . f32 [128 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [63 ] {let __y1 = spline_helper_52 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_63 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [54 ] ) / (noises . slots . f32 [63 ] - noises . slots . f32 [54 ] ) ;
let __h = noises . slots . f32 [63 ] - noises . slots . f32 [54 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [70 ] {let __y1 = spline_helper_63 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_74 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [63 ] ) / (noises . slots . f32 [70 ] - noises . slots . f32 [63 ] ) ;
let __h = noises . slots . f32 [70 ] - noises . slots . f32 [63 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [58 ] {let __y1 = spline_helper_74 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_85 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [70 ] ) / (noises . slots . f32 [58 ] - noises . slots . f32 [70 ] ) ;
let __h = noises . slots . f32 [58 ] - noises . slots . f32 [70 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (spline_helper_85 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [58 ] ) ) } } ) as f32 } else {let __lerp_first = (noises . slots . f32 [113 ] ) as f32 ;
__lerp_first + __lerp_alpha * ((({let __coord = ((cache . df_overworld__continents ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [128 ] {f64 :: from (noises . slots . f32 [114 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [128 ] ) ) } else if __coord < noises . slots . f32 [54 ] {let __y1 = noises . slots . f32 [114 ] ;
let __y2 = spline_helper_52 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [128 ] ) / (noises . slots . f32 [54 ] - noises . slots . f32 [128 ] ) ;
let __h = noises . slots . f32 [54 ] - noises . slots . f32 [128 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [63 ] {let __y1 = spline_helper_52 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_63 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [54 ] ) / (noises . slots . f32 [63 ] - noises . slots . f32 [54 ] ) ;
let __h = noises . slots . f32 [63 ] - noises . slots . f32 [54 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [70 ] {let __y1 = spline_helper_63 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_74 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [63 ] ) / (noises . slots . f32 [70 ] - noises . slots . f32 [63 ] ) ;
let __h = noises . slots . f32 [70 ] - noises . slots . f32 [63 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [58 ] {let __y1 = spline_helper_74 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_85 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [70 ] ) / (noises . slots . f32 [58 ] - noises . slots . f32 [70 ] ) ;
let __h = noises . slots . f32 [58 ] - noises . slots . f32 [70 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (spline_helper_85 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [58 ] ) ) } } ) as f32 ) - __lerp_first ) } } ) as f32 } # [doc = "`minecraft:overworld/jaggedness`" ] # [inline ] fn compute_overworld__jaggedness (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __lerp_alpha = (1.0 ) as f32 ;
if __lerp_alpha == 0.0 {(noises . slots . f32 [4 ] ) as f32 } else if __lerp_alpha == 1.0 {({let __coord = ((cache . df_overworld__continents ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [138 ] {f64 :: from (noises . slots . f32 [4 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [138 ] ) ) } else if __coord < noises . slots . f32 [70 ] {let __y1 = noises . slots . f32 [4 ] ;
let __y2 = spline_helper_100 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [138 ] ) / (noises . slots . f32 [70 ] - noises . slots . f32 [138 ] ) ;
let __h = noises . slots . f32 [70 ] - noises . slots . f32 [138 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [139 ] {let __y1 = spline_helper_100 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_107 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [70 ] ) / (noises . slots . f32 [139 ] - noises . slots . f32 [70 ] ) ;
let __h = noises . slots . f32 [139 ] - noises . slots . f32 [70 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (spline_helper_107 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [139 ] ) ) } } ) as f32 } else {let __lerp_first = (noises . slots . f32 [4 ] ) as f32 ;
__lerp_first + __lerp_alpha * ((({let __coord = ((cache . df_overworld__continents ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [138 ] {f64 :: from (noises . slots . f32 [4 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [138 ] ) ) } else if __coord < noises . slots . f32 [70 ] {let __y1 = noises . slots . f32 [4 ] ;
let __y2 = spline_helper_100 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [138 ] ) / (noises . slots . f32 [70 ] - noises . slots . f32 [138 ] ) ;
let __h = noises . slots . f32 [70 ] - noises . slots . f32 [138 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [139 ] {let __y1 = spline_helper_100 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_107 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [70 ] ) / (noises . slots . f32 [139 ] - noises . slots . f32 [70 ] ) ;
let __h = noises . slots . f32 [139 ] - noises . slots . f32 [70 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (spline_helper_107 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [139 ] ) ) } } ) as f32 ) - __lerp_first ) } } ) as f32 } # [doc = "`minecraft:overworld/sloped_cheese`" ] # [inline ] fn compute_overworld__sloped_cheese (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {((((((({let v = (((((((compute_overworld__depth (noises ,
cache ,
x ,
y ,
z ) ) as f32 ) + ((((((cache . df_overworld__jaggedness ) as f32 ) * (({let v = cache . inline_noise_0 ;
if v > 0.0 {v } else {v * 0.5 } } ) as f32 ) ) ) as f32 ) as f32 ) ) ) as f32 ) * ((cache . df_overworld__factor ) as f32 ) ) ) as f32 ;
if v > 0.0 {v } else {v * 0.25 } } ) as f32 ) * ((noises . slots . f32 [140 ] ) as f32 ) ) ) as f32 ) + ((compute_overworld__base_3d_noise (noises ,
cache ,
x ,
y ,
z ) ) as f32 ) ) ) as f32 } # [doc = "`minecraft:overworld/final_density`" ] # [inline ] fn compute_overworld__final_density (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {(((({let __sc_a = ({let c = ((((((({let __lerp_alpha = ({let __coordinate = (y as i32 ) . clamp (noises . slots . i32 [4 ] ,
noises . slots . i32 [6 ] ) - noises . slots . i32 [4 ] ;
noises . slots . f32 [4 ] + __coordinate as f32 * ((noises . slots . f32 [6 ] - noises . slots . f32 [4 ] ) / (noises . slots . i32 [6 ] - noises . slots . i32 [4 ] ) as f32 ) } ) as f32 ;
if __lerp_alpha == 0.0 {(noises . slots . f32 [141 ] ) as f32 } else if __lerp_alpha == 1.0 {({let __lerp_alpha = ({let __coordinate = (y as i32 ) . clamp (noises . slots . i32 [7 ] ,
noises . slots . i32 [8 ] ) - noises . slots . i32 [7 ] ;
noises . slots . f32 [6 ] + __coordinate as f32 * ((noises . slots . f32 [4 ] - noises . slots . f32 [6 ] ) / (noises . slots . i32 [8 ] - noises . slots . i32 [7 ] ) as f32 ) } ) as f32 ;
if __lerp_alpha == 0.0 {(noises . slots . f32 [142 ] ) as f32 } else if __lerp_alpha == 1.0 {({let __branch_input_11 = (compute_overworld__sloped_cheese (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
let __cse_12 = (compute_overworld__caves__entrances (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_11 >= noises . slots . f32 [16 ] && __branch_input_11 < noises . slots . f32 [143 ] {({let __sc_a = __branch_input_11 ;
let __sc_b = (((__cse_12 ) * ((noises . slots . f32 [144 ] ) as f32 ) ) ) as f32 ;
if __sc_a < __sc_b {__sc_a } else {__sc_b } } ) as f32 } else {({let __sc_a = ({let __sc_a = ({let __sc_a = ((((((({let v = (noises . n_cave_layer . get_value (x * noises . slots . f64 [0 ] ,
y * noises . slots . f64 [12 ] ,
z * noises . slots . f64 [0 ] ) ) as f32 ;
v * v } ) as f32 ) * ((noises . slots . f32 [140 ] ) as f32 ) ) ) as f32 ) + ((((((((((noises . n_cave_cheese . get_value (x * noises . slots . f64 [0 ] ,
y * noises . slots . f64 [5 ] ,
z * noises . slots . f64 [0 ] ) ) as f32 ) + ((noises . slots . f32 [145 ] ) as f32 ) ) ) as f32 ) . clamp (noises . slots . f32 [13 ] ,
noises . slots . f32 [6 ] ) ) as f32 ) + (((((((((__branch_input_11 ) * ((noises . slots . f32 [146 ] ) as f32 ) ) ) as f32 ) + ((noises . slots . f32 [7 ] ) as f32 ) ) ) as f32 ) . clamp (noises . slots . f32 [4 ] ,
noises . slots . f32 [9 ] ) ) as f32 ) ) ) as f32 ) ) ) as f32 ;
let __sc_b = __cse_12 ;
if __sc_a < __sc_b {__sc_a } else {__sc_b } } ) as f32 ;
let __sc_b = ((((compute_overworld__caves__spaghetti_2d (noises ,
cache ,
x ,
y ,
z ) ) as f32 ) + ((compute_overworld__caves__spaghetti_roughness_function (noises ,
cache ,
x ,
y ,
z ) ) as f32 ) ) ) as f32 ;
if __sc_a < __sc_b {__sc_a } else {__sc_b } } ) as f32 ;
let __sc_b = ({let __branch_input_13 = (compute_overworld__caves__pillars (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_13 >= noises . slots . f32 [16 ] && __branch_input_13 < noises . slots . f32 [70 ] {(noises . slots . f32 [16 ] ) as f32 } else {__branch_input_13 } } ) as f32 ;
if __sc_a > __sc_b {__sc_a } else {__sc_b } } ) as f32 } } ) as f32 } else {let __lerp_first = (noises . slots . f32 [142 ] ) as f32 ;
__lerp_first + __lerp_alpha * ((({let __branch_input_11 = (compute_overworld__sloped_cheese (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
let __cse_12 = (compute_overworld__caves__entrances (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_11 >= noises . slots . f32 [16 ] && __branch_input_11 < noises . slots . f32 [143 ] {({let __sc_a = __branch_input_11 ;
let __sc_b = (((__cse_12 ) * ((noises . slots . f32 [144 ] ) as f32 ) ) ) as f32 ;
if __sc_a < __sc_b {__sc_a } else {__sc_b } } ) as f32 } else {({let __sc_a = ({let __sc_a = ({let __sc_a = ((((((({let v = (noises . n_cave_layer . get_value (x * noises . slots . f64 [0 ] ,
y * noises . slots . f64 [12 ] ,
z * noises . slots . f64 [0 ] ) ) as f32 ;
v * v } ) as f32 ) * ((noises . slots . f32 [140 ] ) as f32 ) ) ) as f32 ) + ((((((((((noises . n_cave_cheese . get_value (x * noises . slots . f64 [0 ] ,
y * noises . slots . f64 [5 ] ,
z * noises . slots . f64 [0 ] ) ) as f32 ) + ((noises . slots . f32 [145 ] ) as f32 ) ) ) as f32 ) . clamp (noises . slots . f32 [13 ] ,
noises . slots . f32 [6 ] ) ) as f32 ) + (((((((((__branch_input_11 ) * ((noises . slots . f32 [146 ] ) as f32 ) ) ) as f32 ) + ((noises . slots . f32 [7 ] ) as f32 ) ) ) as f32 ) . clamp (noises . slots . f32 [4 ] ,
noises . slots . f32 [9 ] ) ) as f32 ) ) ) as f32 ) ) ) as f32 ;
let __sc_b = __cse_12 ;
if __sc_a < __sc_b {__sc_a } else {__sc_b } } ) as f32 ;
let __sc_b = ((((compute_overworld__caves__spaghetti_2d (noises ,
cache ,
x ,
y ,
z ) ) as f32 ) + ((compute_overworld__caves__spaghetti_roughness_function (noises ,
cache ,
x ,
y ,
z ) ) as f32 ) ) ) as f32 ;
if __sc_a < __sc_b {__sc_a } else {__sc_b } } ) as f32 ;
let __sc_b = ({let __branch_input_13 = (compute_overworld__caves__pillars (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_13 >= noises . slots . f32 [16 ] && __branch_input_13 < noises . slots . f32 [70 ] {(noises . slots . f32 [16 ] ) as f32 } else {__branch_input_13 } } ) as f32 ;
if __sc_a > __sc_b {__sc_a } else {__sc_b } } ) as f32 } } ) as f32 ) - __lerp_first ) } } ) as f32 } else {let __lerp_first = (noises . slots . f32 [141 ] ) as f32 ;
__lerp_first + __lerp_alpha * ((({let __lerp_alpha = ({let __coordinate = (y as i32 ) . clamp (noises . slots . i32 [7 ] ,
noises . slots . i32 [8 ] ) - noises . slots . i32 [7 ] ;
noises . slots . f32 [6 ] + __coordinate as f32 * ((noises . slots . f32 [4 ] - noises . slots . f32 [6 ] ) / (noises . slots . i32 [8 ] - noises . slots . i32 [7 ] ) as f32 ) } ) as f32 ;
if __lerp_alpha == 0.0 {(noises . slots . f32 [142 ] ) as f32 } else if __lerp_alpha == 1.0 {({let __branch_input_11 = (compute_overworld__sloped_cheese (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
let __cse_12 = (compute_overworld__caves__entrances (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_11 >= noises . slots . f32 [16 ] && __branch_input_11 < noises . slots . f32 [143 ] {({let __sc_a = __branch_input_11 ;
let __sc_b = (((__cse_12 ) * ((noises . slots . f32 [144 ] ) as f32 ) ) ) as f32 ;
if __sc_a < __sc_b {__sc_a } else {__sc_b } } ) as f32 } else {({let __sc_a = ({let __sc_a = ({let __sc_a = ((((((({let v = (noises . n_cave_layer . get_value (x * noises . slots . f64 [0 ] ,
y * noises . slots . f64 [12 ] ,
z * noises . slots . f64 [0 ] ) ) as f32 ;
v * v } ) as f32 ) * ((noises . slots . f32 [140 ] ) as f32 ) ) ) as f32 ) + ((((((((((noises . n_cave_cheese . get_value (x * noises . slots . f64 [0 ] ,
y * noises . slots . f64 [5 ] ,
z * noises . slots . f64 [0 ] ) ) as f32 ) + ((noises . slots . f32 [145 ] ) as f32 ) ) ) as f32 ) . clamp (noises . slots . f32 [13 ] ,
noises . slots . f32 [6 ] ) ) as f32 ) + (((((((((__branch_input_11 ) * ((noises . slots . f32 [146 ] ) as f32 ) ) ) as f32 ) + ((noises . slots . f32 [7 ] ) as f32 ) ) ) as f32 ) . clamp (noises . slots . f32 [4 ] ,
noises . slots . f32 [9 ] ) ) as f32 ) ) ) as f32 ) ) ) as f32 ;
let __sc_b = __cse_12 ;
if __sc_a < __sc_b {__sc_a } else {__sc_b } } ) as f32 ;
let __sc_b = ((((compute_overworld__caves__spaghetti_2d (noises ,
cache ,
x ,
y ,
z ) ) as f32 ) + ((compute_overworld__caves__spaghetti_roughness_function (noises ,
cache ,
x ,
y ,
z ) ) as f32 ) ) ) as f32 ;
if __sc_a < __sc_b {__sc_a } else {__sc_b } } ) as f32 ;
let __sc_b = ({let __branch_input_13 = (compute_overworld__caves__pillars (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_13 >= noises . slots . f32 [16 ] && __branch_input_13 < noises . slots . f32 [70 ] {(noises . slots . f32 [16 ] ) as f32 } else {__branch_input_13 } } ) as f32 ;
if __sc_a > __sc_b {__sc_a } else {__sc_b } } ) as f32 } } ) as f32 } else {let __lerp_first = (noises . slots . f32 [142 ] ) as f32 ;
__lerp_first + __lerp_alpha * ((({let __branch_input_11 = (compute_overworld__sloped_cheese (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
let __cse_12 = (compute_overworld__caves__entrances (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_11 >= noises . slots . f32 [16 ] && __branch_input_11 < noises . slots . f32 [143 ] {({let __sc_a = __branch_input_11 ;
let __sc_b = (((__cse_12 ) * ((noises . slots . f32 [144 ] ) as f32 ) ) ) as f32 ;
if __sc_a < __sc_b {__sc_a } else {__sc_b } } ) as f32 } else {({let __sc_a = ({let __sc_a = ({let __sc_a = ((((((({let v = (noises . n_cave_layer . get_value (x * noises . slots . f64 [0 ] ,
y * noises . slots . f64 [12 ] ,
z * noises . slots . f64 [0 ] ) ) as f32 ;
v * v } ) as f32 ) * ((noises . slots . f32 [140 ] ) as f32 ) ) ) as f32 ) + ((((((((((noises . n_cave_cheese . get_value (x * noises . slots . f64 [0 ] ,
y * noises . slots . f64 [5 ] ,
z * noises . slots . f64 [0 ] ) ) as f32 ) + ((noises . slots . f32 [145 ] ) as f32 ) ) ) as f32 ) . clamp (noises . slots . f32 [13 ] ,
noises . slots . f32 [6 ] ) ) as f32 ) + (((((((((__branch_input_11 ) * ((noises . slots . f32 [146 ] ) as f32 ) ) ) as f32 ) + ((noises . slots . f32 [7 ] ) as f32 ) ) ) as f32 ) . clamp (noises . slots . f32 [4 ] ,
noises . slots . f32 [9 ] ) ) as f32 ) ) ) as f32 ) ) ) as f32 ;
let __sc_b = __cse_12 ;
if __sc_a < __sc_b {__sc_a } else {__sc_b } } ) as f32 ;
let __sc_b = ((((compute_overworld__caves__spaghetti_2d (noises ,
cache ,
x ,
y ,
z ) ) as f32 ) + ((compute_overworld__caves__spaghetti_roughness_function (noises ,
cache ,
x ,
y ,
z ) ) as f32 ) ) ) as f32 ;
if __sc_a < __sc_b {__sc_a } else {__sc_b } } ) as f32 ;
let __sc_b = ({let __branch_input_13 = (compute_overworld__caves__pillars (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_13 >= noises . slots . f32 [16 ] && __branch_input_13 < noises . slots . f32 [70 ] {(noises . slots . f32 [16 ] ) as f32 } else {__branch_input_13 } } ) as f32 ;
if __sc_a > __sc_b {__sc_a } else {__sc_b } } ) as f32 } } ) as f32 ) - __lerp_first ) } } ) as f32 ) - __lerp_first ) } } ) as f32 ) as f32 ) * ((noises . slots . f32 [147 ] ) as f32 ) ) ) as f32 ) as f32 ) . clamp (- 1.0 ,
1.0 ) ;
c / 2.0 - c * c * c / 24.0 } ) as f32 ;
let __sc_b = (compute_overworld__caves__noodle (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __sc_a < __sc_b {__sc_a } else {__sc_b } } ) as f32 ) + ((noises . slots . f32 [4 ] ) as f32 ) ) ) as f32 } # [doc = "`minecraft:overworld/ore_vein/toggle`" ] # [inline ] fn compute_overworld__ore_vein__toggle (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {({let __branch_input_14 = (compute_y (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_14 >= noises . slots . f32 [148 ] && __branch_input_14 < noises . slots . f32 [149 ] {(noises . n_ore_veininess . get_value (x * noises . slots . f64 [13 ] ,
y * noises . slots . f64 [13 ] ,
z * noises . slots . f64 [13 ] ) ) as f32 } else {(noises . slots . f32 [4 ] ) as f32 } } ) as f32 } # [doc = "`minecraft:overworld/ore_vein/mask`" ] # [inline ] fn compute_overworld__ore_vein__mask (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {({let __branch_input_15 = (compute_overworld__ore_vein__toggle (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_15 >= noises . slots . f32 [1 ] && __branch_input_15 < noises . slots . f32 [53 ] {(noises . slots . f32 [13 ] ) as f32 } else {((((noises . slots . f32 [150 ] ) as f32 ) - (({let __cse_16 = (compute_y (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
{let __sc_a = (((({let __branch_input_17 = __cse_16 ;
if __branch_input_17 >= noises . slots . f32 [148 ] && __branch_input_17 < noises . slots . f32 [149 ] {(noises . n_ore_vein_a . get_value (x * noises . slots . f64 [14 ] ,
y * noises . slots . f64 [14 ] ,
z * noises . slots . f64 [14 ] ) ) as f32 } else {(noises . slots . f32 [6 ] ) as f32 } } ) as f32 ) as f32 ) . abs () ) as f32 ;
let __sc_b = (((({let __branch_input_18 = __cse_16 ;
if __branch_input_18 >= noises . slots . f32 [148 ] && __branch_input_18 < noises . slots . f32 [149 ] {(noises . n_ore_vein_b . get_value (x * noises . slots . f64 [14 ] ,
y * noises . slots . f64 [14 ] ,
z * noises . slots . f64 [14 ] ) ) as f32 } else {(noises . slots . f32 [6 ] ) as f32 } } ) as f32 ) as f32 ) . abs () ) as f32 ;
if __sc_a > __sc_b {__sc_a } else {__sc_b } } } ) as f32 ) ) ) as f32 } } ) as f32 } # [doc = "`minecraft:overworld/ore_vein/copper_density`" ] # [inline ] fn compute_overworld__ore_vein__copper_density (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {({let __branch_input_19 = (compute_y (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_19 >= noises . slots . f32 [4 ] && __branch_input_19 < noises . slots . f32 [151 ] {({let __branch_input_20 = (compute_overworld__ore_vein__mask (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_20 >= noises . slots . f32 [4 ] {({let __branch_input_21 = (((((((compute_overworld__ore_vein__toggle (noises ,
cache ,
x ,
y ,
z ) ) as f32 ) - ((noises . slots . f32 [53 ] ) as f32 ) ) ) as f32 ) + (((((((((({let __sc_a = ((((noises . slots . f32 [151 ] ) as f32 ) - (__branch_input_19 ) ) ) as f32 ;
if __sc_a <= noises . derived [0 ] {__sc_a } else {let __sc_b = (((__branch_input_19 ) - ((noises . slots . f32 [4 ] ) as f32 ) ) ) as f32 ;
if __sc_a < __sc_b {__sc_a } else {__sc_b } } } ) as f32 ) . clamp (noises . slots . f32 [4 ] ,
noises . slots . f32 [153 ] ) ) as f32 ) * ((noises . slots . f32 [68 ] ) as f32 ) ) ) as f32 ) + ((noises . slots . f32 [99 ] ) as f32 ) ) ) as f32 ) ) ) as f32 ;
if __branch_input_21 >= noises . slots . f32 [4 ] && __branch_input_21 < noises . slots . f32 [152 ] {(noises . slots . f32 [60 ] ) as f32 } else {(noises . slots . f32 [13 ] ) as f32 } } ) as f32 } else {(noises . slots . f32 [13 ] ) as f32 } } ) as f32 } else {(noises . slots . f32 [13 ] ) as f32 } } ) as f32 } # [doc = "`minecraft:overworld/ore_vein/gap`" ] # [inline ] fn compute_overworld__ore_vein__gap (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {((((noises . slots . f32 [49 ] ) as f32 ) - ((noises . n_ore_gap . get_value (x * noises . slots . f64 [0 ] ,
y * noises . slots . f64 [0 ] ,
z * noises . slots . f64 [0 ] ) ) as f32 ) ) ) as f32 } # [doc = "`minecraft:overworld/ore_vein/iron_density`" ] # [inline ] fn compute_overworld__ore_vein__iron_density (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {({let __branch_input_22 = (compute_y (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_22 >= noises . slots . f32 [17 ] && __branch_input_22 < noises . slots . f32 [154 ] {({let __branch_input_23 = (compute_overworld__ore_vein__mask (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_23 >= noises . slots . f32 [4 ] {({let __branch_input_24 = ((((((((- ((compute_overworld__ore_vein__toggle (noises ,
cache ,
x ,
y ,
z ) ) as f32 ) ) ) as f32 ) - ((noises . slots . f32 [53 ] ) as f32 ) ) ) as f32 ) + (((((((((({let __sc_a = ((((noises . slots . f32 [154 ] ) as f32 ) - (__branch_input_22 ) ) ) as f32 ;
if __sc_a <= noises . derived [1 ] {__sc_a } else {let __sc_b = (((__branch_input_22 ) - ((noises . slots . f32 [17 ] ) as f32 ) ) ) as f32 ;
if __sc_a < __sc_b {__sc_a } else {__sc_b } } } ) as f32 ) . clamp (noises . slots . f32 [4 ] ,
noises . slots . f32 [153 ] ) ) as f32 ) * ((noises . slots . f32 [68 ] ) as f32 ) ) ) as f32 ) + ((noises . slots . f32 [99 ] ) as f32 ) ) ) as f32 ) ) ) as f32 ;
if __branch_input_24 >= noises . slots . f32 [4 ] && __branch_input_24 < noises . slots . f32 [152 ] {(noises . slots . f32 [60 ] ) as f32 } else {(noises . slots . f32 [13 ] ) as f32 } } ) as f32 } else {(noises . slots . f32 [13 ] ) as f32 } } ) as f32 } else {(noises . slots . f32 [13 ] ) as f32 } } ) as f32 } # [doc = "`minecraft:overworld/ore_vein/richness`" ] # [inline ] fn compute_overworld__ore_vein__richness (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {(((((((((((compute_overworld__ore_vein__toggle (noises ,
cache ,
x ,
y ,
z ) ) as f32 ) . abs () ) as f32 ) . clamp (noises . slots . f32 [53 ] ,
noises . slots . f32 [100 ] ) ) as f32 ) * ((noises . slots . f32 [6 ] ) as f32 ) ) ) as f32 ) + ((noises . slots . f32 [49 ] ) as f32 ) ) ) as f32 } # [doc = "`minecraft:overworld/preliminary_surface_level`" ] # [inline ] fn compute_overworld__preliminary_surface_level (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __upper = (((((((((((((((noises . slots . f32 [155 ] ) as f32 ) / ((cache . df_overworld__factor ) as f32 ) ) ) as f32 ) - ((cache . df_overworld__offset ) as f32 ) ) ) as f32 ) * ((noises . slots . f32 [156 ] ) as f32 ) ) ) as f32 ) + ((noises . slots . f32 [157 ] ) as f32 ) ) ) as f32 ) . clamp (noises . slots . f32 [29 ] ,
noises . slots . f32 [158 ] ) ) as f32 ;
let __top_y = (__upper / noises . slots . i32 [9 ] as f32 ) . floor () as i32 * noises . slots . i32 [9 ] ;
if __top_y <= noises . slots . i32 [4 ] {noises . slots . i32 [4 ] as f32 } else {let mut __result = noises . slots . i32 [4 ] ;
let mut y = __top_y ;
while y >= noises . slots . i32 [4 ] {let __d = (((({let __lerp_alpha = ({let __coordinate = (y as i32 ) . clamp (noises . slots . i32 [4 ] ,
noises . slots . i32 [6 ] ) - noises . slots . i32 [4 ] ;
noises . slots . f32 [4 ] + __coordinate as f32 * ((noises . slots . f32 [6 ] - noises . slots . f32 [4 ] ) / (noises . slots . i32 [6 ] - noises . slots . i32 [4 ] ) as f32 ) } ) as f32 ;
if __lerp_alpha == 0.0 {(noises . slots . f32 [141 ] ) as f32 } else if __lerp_alpha == 1.0 {({let __lerp_alpha = ({let __coordinate = (y as i32 ) . clamp (noises . slots . i32 [7 ] ,
noises . slots . i32 [8 ] ) - noises . slots . i32 [7 ] ;
noises . slots . f32 [6 ] + __coordinate as f32 * ((noises . slots . f32 [4 ] - noises . slots . f32 [6 ] ) / (noises . slots . i32 [8 ] - noises . slots . i32 [7 ] ) as f32 ) } ) as f32 ;
if __lerp_alpha == 0.0 {(noises . slots . f32 [142 ] ) as f32 } else if __lerp_alpha == 1.0 {((((((((({let v = ((((((({let __coordinate = (y as i32 ) . clamp (noises . slots . i32 [4 ] ,
noises . slots . i32 [5 ] ) - noises . slots . i32 [4 ] ;
noises . slots . f32 [7 ] + __coordinate as f32 * ((noises . slots . f32 [112 ] - noises . slots . f32 [7 ] ) / (noises . slots . i32 [5 ] - noises . slots . i32 [4 ] ) as f32 ) } ) as f32 ) + ((cache . df_overworld__offset ) as f32 ) ) ) as f32 ) * ((cache . df_overworld__factor ) as f32 ) ) ) as f32 ;
if v > 0.0 {v } else {v * 0.25 } } ) as f32 ) * ((noises . slots . f32 [140 ] ) as f32 ) ) ) as f32 ) + ((noises . slots . f32 [159 ] ) as f32 ) ) ) as f32 ) . clamp (noises . slots . f32 [148 ] ,
noises . slots . f32 [19 ] ) ) as f32 } else {let __lerp_first = (noises . slots . f32 [142 ] ) as f32 ;
__lerp_first + __lerp_alpha * ((((((((((({let v = ((((((({let __coordinate = (y as i32 ) . clamp (noises . slots . i32 [4 ] ,
noises . slots . i32 [5 ] ) - noises . slots . i32 [4 ] ;
noises . slots . f32 [7 ] + __coordinate as f32 * ((noises . slots . f32 [112 ] - noises . slots . f32 [7 ] ) / (noises . slots . i32 [5 ] - noises . slots . i32 [4 ] ) as f32 ) } ) as f32 ) + ((cache . df_overworld__offset ) as f32 ) ) ) as f32 ) * ((cache . df_overworld__factor ) as f32 ) ) ) as f32 ;
if v > 0.0 {v } else {v * 0.25 } } ) as f32 ) * ((noises . slots . f32 [140 ] ) as f32 ) ) ) as f32 ) + ((noises . slots . f32 [159 ] ) as f32 ) ) ) as f32 ) . clamp (noises . slots . f32 [148 ] ,
noises . slots . f32 [19 ] ) ) as f32 ) - __lerp_first ) } } ) as f32 } else {let __lerp_first = (noises . slots . f32 [141 ] ) as f32 ;
__lerp_first + __lerp_alpha * ((({let __lerp_alpha = ({let __coordinate = (y as i32 ) . clamp (noises . slots . i32 [7 ] ,
noises . slots . i32 [8 ] ) - noises . slots . i32 [7 ] ;
noises . slots . f32 [6 ] + __coordinate as f32 * ((noises . slots . f32 [4 ] - noises . slots . f32 [6 ] ) / (noises . slots . i32 [8 ] - noises . slots . i32 [7 ] ) as f32 ) } ) as f32 ;
if __lerp_alpha == 0.0 {(noises . slots . f32 [142 ] ) as f32 } else if __lerp_alpha == 1.0 {((((((((({let v = ((((((({let __coordinate = (y as i32 ) . clamp (noises . slots . i32 [4 ] ,
noises . slots . i32 [5 ] ) - noises . slots . i32 [4 ] ;
noises . slots . f32 [7 ] + __coordinate as f32 * ((noises . slots . f32 [112 ] - noises . slots . f32 [7 ] ) / (noises . slots . i32 [5 ] - noises . slots . i32 [4 ] ) as f32 ) } ) as f32 ) + ((cache . df_overworld__offset ) as f32 ) ) ) as f32 ) * ((cache . df_overworld__factor ) as f32 ) ) ) as f32 ;
if v > 0.0 {v } else {v * 0.25 } } ) as f32 ) * ((noises . slots . f32 [140 ] ) as f32 ) ) ) as f32 ) + ((noises . slots . f32 [159 ] ) as f32 ) ) ) as f32 ) . clamp (noises . slots . f32 [148 ] ,
noises . slots . f32 [19 ] ) ) as f32 } else {let __lerp_first = (noises . slots . f32 [142 ] ) as f32 ;
__lerp_first + __lerp_alpha * ((((((((((({let v = ((((((({let __coordinate = (y as i32 ) . clamp (noises . slots . i32 [4 ] ,
noises . slots . i32 [5 ] ) - noises . slots . i32 [4 ] ;
noises . slots . f32 [7 ] + __coordinate as f32 * ((noises . slots . f32 [112 ] - noises . slots . f32 [7 ] ) / (noises . slots . i32 [5 ] - noises . slots . i32 [4 ] ) as f32 ) } ) as f32 ) + ((cache . df_overworld__offset ) as f32 ) ) ) as f32 ) * ((cache . df_overworld__factor ) as f32 ) ) ) as f32 ;
if v > 0.0 {v } else {v * 0.25 } } ) as f32 ) * ((noises . slots . f32 [140 ] ) as f32 ) ) ) as f32 ) + ((noises . slots . f32 [159 ] ) as f32 ) ) ) as f32 ) . clamp (noises . slots . f32 [148 ] ,
noises . slots . f32 [19 ] ) ) as f32 ) - __lerp_first ) } } ) as f32 ) - __lerp_first ) } } ) as f32 ) + ((noises . slots . f32 [160 ] ) as f32 ) ) ) as f32 ;
if __d > 0.0 {__result = y ;
break ;
} y -= noises . slots . i32 [9 ] ;
} __result as f32 } } ) as f32 } # [doc = "`minecraft:overworld/temperature`" ] # [inline ] fn compute_overworld__temperature (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let dx = (cache . df_shift_x ) as f32 ;
let dz = (cache . df_shift_z ) as f32 ;
noises . n_temperature . get_value_xz (x * noises . slots . f64 [10 ] + f64 :: from (dx ) ,
z * noises . slots . f64 [10 ] + f64 :: from (dz ) ,
) } ) as f32 } # [doc = "`minecraft:overworld/vegetation`" ] # [inline ] fn compute_overworld__vegetation (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let dx = (cache . df_shift_x ) as f32 ;
let dz = (cache . df_shift_z ) as f32 ;
noises . n_vegetation . get_value_xz (x * noises . slots . f64 [10 ] + f64 :: from (dx ) ,
z * noises . slots . f64 [10 ] + f64 :: from (dz ) ,
) } ) as f32 } # [inline ] fn spline_helper_1 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [37 ] + noises . slots . f32 [39 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [37 ] ;
let __y2 = noises . slots . f32 [38 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [39 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [39 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [38 ] + noises . slots . f32 [39 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_2 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [40 ] + noises . slots . f32 [42 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [40 ] ;
let __y2 = noises . slots . f32 [41 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [42 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [42 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [41 ] + noises . slots . f32 [42 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_3 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [35 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [26 ] {let __y1 = noises . slots . f32 [35 ] ;
let __y2 = noises . slots . f32 [35 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [26 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [26 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [46 ] {let __y1 = noises . slots . f32 [35 ] ;
let __y2 = noises . slots . f32 [4 ] ;
let __t = (__coord - noises . slots . f32 [26 ] ) / (noises . slots . f32 [46 ] - noises . slots . f32 [26 ] ) ;
let __h = noises . slots . f32 [46 ] - noises . slots . f32 [26 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [47 ] {let __y1 = noises . slots . f32 [4 ] ;
let __y2 = noises . slots . f32 [43 ] ;
let __t = (__coord - noises . slots . f32 [46 ] ) / (noises . slots . f32 [47 ] - noises . slots . f32 [46 ] ) ;
let __h = noises . slots . f32 [47 ] - noises . slots . f32 [46 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [48 ] {let __y1 = noises . slots . f32 [43 ] ;
let __y2 = noises . slots . f32 [43 ] ;
let __t = (__coord - noises . slots . f32 [47 ] ) / (noises . slots . f32 [48 ] - noises . slots . f32 [47 ] ) ;
let __h = noises . slots . f32 [48 ] - noises . slots . f32 [47 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [45 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [43 ] ;
let __y2 = noises . slots . f32 [44 ] ;
let __t = (__coord - noises . slots . f32 [48 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [48 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [48 ] ;
let __a = noises . slots . f32 [45 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [45 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [44 ] + noises . slots . f32 [45 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_4 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [49 ] + noises . slots . f32 [9 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = noises . slots . f32 [49 ] ;
let __y2 = noises . slots . f32 [50 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [9 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = noises . slots . f32 [50 ] ;
let __y2 = noises . slots . f32 [50 ] ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [53 ] {let __y1 = noises . slots . f32 [50 ] ;
let __y2 = noises . slots . f32 [50 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [50 ] ;
let __y2 = noises . slots . f32 [51 ] ;
let __t = (__coord - noises . slots . f32 [53 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [52 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [51 ] + noises . slots . f32 [52 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_5 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [54 ] + noises . slots . f32 [9 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = noises . slots . f32 [54 ] ;
let __y2 = noises . slots . f32 [4 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [9 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = noises . slots . f32 [4 ] ;
let __y2 = noises . slots . f32 [4 ] ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [53 ] {let __y1 = noises . slots . f32 [4 ] ;
let __y2 = noises . slots . f32 [50 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [55 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [50 ] ;
let __y2 = noises . slots . f32 [51 ] ;
let __t = (__coord - noises . slots . f32 [53 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ;
let __a = noises . slots . f32 [55 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [52 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [51 ] + noises . slots . f32 [52 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_6 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [54 ] + noises . slots . f32 [9 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = noises . slots . f32 [54 ] ;
let __y2 = noises . slots . f32 [4 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [9 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = noises . slots . f32 [4 ] ;
let __y2 = noises . slots . f32 [4 ] ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [53 ] {let __y1 = noises . slots . f32 [4 ] ;
let __y2 = noises . slots . f32 [4 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [4 ] ;
let __y2 = noises . slots . f32 [4 ] ;
let __t = (__coord - noises . slots . f32 [53 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [4 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_7 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [56 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = noises . slots . f32 [56 ] ;
let __y2 = noises . slots . f32 [57 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = noises . slots . f32 [57 ] ;
let __y2 = noises . slots . f32 [57 ] ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [53 ] {let __y1 = noises . slots . f32 [57 ] ;
let __y2 = noises . slots . f32 [4 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [58 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [4 ] ;
let __y2 = noises . slots . f32 [4 ] ;
let __t = (__coord - noises . slots . f32 [53 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ;
let __a = noises . slots . f32 [58 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [4 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_0 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__erosion ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [59 ] {f64 :: from (spline_helper_1 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [59 ] ) ) } else if __coord < noises . slots . f32 [61 ] {let __y1 = spline_helper_1 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_2 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [59 ] ) / (noises . slots . f32 [61 ] - noises . slots . f32 [59 ] ) ;
let __h = noises . slots . f32 [61 ] - noises . slots . f32 [59 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = spline_helper_2 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_3 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [61 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [61 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [61 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [62 ] {let __y1 = spline_helper_3 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_4 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [62 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [62 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [63 ] {let __y1 = spline_helper_4 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_5 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [62 ] ) / (noises . slots . f32 [63 ] - noises . slots . f32 [62 ] ) ;
let __h = noises . slots . f32 [63 ] - noises . slots . f32 [62 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [64 ] {let __y1 = spline_helper_5 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_6 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [63 ] ) / (noises . slots . f32 [64 ] - noises . slots . f32 [63 ] ) ;
let __h = noises . slots . f32 [64 ] - noises . slots . f32 [63 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [60 ] {let __y1 = spline_helper_6 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_7 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [64 ] ) / (noises . slots . f32 [60 ] - noises . slots . f32 [64 ] ) ;
let __h = noises . slots . f32 [60 ] - noises . slots . f32 [64 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (spline_helper_7 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [60 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_9 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [37 ] + noises . slots . f32 [39 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [37 ] ;
let __y2 = noises . slots . f32 [38 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [39 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [39 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [38 ] + noises . slots . f32 [39 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_10 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [40 ] + noises . slots . f32 [42 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [40 ] ;
let __y2 = noises . slots . f32 [41 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [42 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [42 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [41 ] + noises . slots . f32 [42 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_11 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [35 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [26 ] {let __y1 = noises . slots . f32 [35 ] ;
let __y2 = noises . slots . f32 [35 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [26 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [26 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [46 ] {let __y1 = noises . slots . f32 [35 ] ;
let __y2 = noises . slots . f32 [4 ] ;
let __t = (__coord - noises . slots . f32 [26 ] ) / (noises . slots . f32 [46 ] - noises . slots . f32 [26 ] ) ;
let __h = noises . slots . f32 [46 ] - noises . slots . f32 [26 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [47 ] {let __y1 = noises . slots . f32 [4 ] ;
let __y2 = noises . slots . f32 [43 ] ;
let __t = (__coord - noises . slots . f32 [46 ] ) / (noises . slots . f32 [47 ] - noises . slots . f32 [46 ] ) ;
let __h = noises . slots . f32 [47 ] - noises . slots . f32 [46 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [48 ] {let __y1 = noises . slots . f32 [43 ] ;
let __y2 = noises . slots . f32 [43 ] ;
let __t = (__coord - noises . slots . f32 [47 ] ) / (noises . slots . f32 [48 ] - noises . slots . f32 [47 ] ) ;
let __h = noises . slots . f32 [48 ] - noises . slots . f32 [47 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [45 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [43 ] ;
let __y2 = noises . slots . f32 [44 ] ;
let __t = (__coord - noises . slots . f32 [48 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [48 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [48 ] ;
let __a = noises . slots . f32 [45 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [45 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [44 ] + noises . slots . f32 [45 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_12 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [49 ] + noises . slots . f32 [9 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = noises . slots . f32 [49 ] ;
let __y2 = noises . slots . f32 [50 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [9 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = noises . slots . f32 [50 ] ;
let __y2 = noises . slots . f32 [50 ] ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [53 ] {let __y1 = noises . slots . f32 [50 ] ;
let __y2 = noises . slots . f32 [50 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [50 ] ;
let __y2 = noises . slots . f32 [51 ] ;
let __t = (__coord - noises . slots . f32 [53 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [52 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [51 ] + noises . slots . f32 [52 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_13 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [54 ] + noises . slots . f32 [9 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = noises . slots . f32 [54 ] ;
let __y2 = noises . slots . f32 [4 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [9 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = noises . slots . f32 [4 ] ;
let __y2 = noises . slots . f32 [4 ] ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [53 ] {let __y1 = noises . slots . f32 [4 ] ;
let __y2 = noises . slots . f32 [50 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [55 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [50 ] ;
let __y2 = noises . slots . f32 [51 ] ;
let __t = (__coord - noises . slots . f32 [53 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ;
let __a = noises . slots . f32 [55 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [52 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [51 ] + noises . slots . f32 [52 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_14 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [54 ] + noises . slots . f32 [9 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = noises . slots . f32 [54 ] ;
let __y2 = noises . slots . f32 [4 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [9 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = noises . slots . f32 [4 ] ;
let __y2 = noises . slots . f32 [4 ] ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [53 ] {let __y1 = noises . slots . f32 [4 ] ;
let __y2 = noises . slots . f32 [4 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [4 ] ;
let __y2 = noises . slots . f32 [4 ] ;
let __t = (__coord - noises . slots . f32 [53 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [4 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_15 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [56 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = noises . slots . f32 [56 ] ;
let __y2 = noises . slots . f32 [57 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = noises . slots . f32 [57 ] ;
let __y2 = noises . slots . f32 [57 ] ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [53 ] {let __y1 = noises . slots . f32 [57 ] ;
let __y2 = noises . slots . f32 [4 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [58 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [4 ] ;
let __y2 = noises . slots . f32 [4 ] ;
let __t = (__coord - noises . slots . f32 [53 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ;
let __a = noises . slots . f32 [58 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [4 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_8 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__erosion ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [59 ] {f64 :: from (spline_helper_9 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [59 ] ) ) } else if __coord < noises . slots . f32 [61 ] {let __y1 = spline_helper_9 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_10 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [59 ] ) / (noises . slots . f32 [61 ] - noises . slots . f32 [59 ] ) ;
let __h = noises . slots . f32 [61 ] - noises . slots . f32 [59 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = spline_helper_10 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_11 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [61 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [61 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [61 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [62 ] {let __y1 = spline_helper_11 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_12 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [62 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [62 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [63 ] {let __y1 = spline_helper_12 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_13 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [62 ] ) / (noises . slots . f32 [63 ] - noises . slots . f32 [62 ] ) ;
let __h = noises . slots . f32 [63 ] - noises . slots . f32 [62 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [64 ] {let __y1 = spline_helper_13 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_14 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [63 ] ) / (noises . slots . f32 [64 ] - noises . slots . f32 [63 ] ) ;
let __h = noises . slots . f32 [64 ] - noises . slots . f32 [63 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [60 ] {let __y1 = spline_helper_14 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_15 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [64 ] ) / (noises . slots . f32 [60 ] - noises . slots . f32 [64 ] ) ;
let __h = noises . slots . f32 [60 ] - noises . slots . f32 [64 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (spline_helper_15 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [60 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_17 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [37 ] + noises . slots . f32 [39 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [37 ] ;
let __y2 = noises . slots . f32 [38 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [39 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [39 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [38 ] + noises . slots . f32 [39 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_18 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [40 ] + noises . slots . f32 [42 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [40 ] ;
let __y2 = noises . slots . f32 [41 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [42 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [42 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [41 ] + noises . slots . f32 [42 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_19 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [35 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [26 ] {let __y1 = noises . slots . f32 [35 ] ;
let __y2 = noises . slots . f32 [35 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [26 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [26 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [46 ] {let __y1 = noises . slots . f32 [35 ] ;
let __y2 = noises . slots . f32 [4 ] ;
let __t = (__coord - noises . slots . f32 [26 ] ) / (noises . slots . f32 [46 ] - noises . slots . f32 [26 ] ) ;
let __h = noises . slots . f32 [46 ] - noises . slots . f32 [26 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [47 ] {let __y1 = noises . slots . f32 [4 ] ;
let __y2 = noises . slots . f32 [43 ] ;
let __t = (__coord - noises . slots . f32 [46 ] ) / (noises . slots . f32 [47 ] - noises . slots . f32 [46 ] ) ;
let __h = noises . slots . f32 [47 ] - noises . slots . f32 [46 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [48 ] {let __y1 = noises . slots . f32 [43 ] ;
let __y2 = noises . slots . f32 [43 ] ;
let __t = (__coord - noises . slots . f32 [47 ] ) / (noises . slots . f32 [48 ] - noises . slots . f32 [47 ] ) ;
let __h = noises . slots . f32 [48 ] - noises . slots . f32 [47 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [45 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [43 ] ;
let __y2 = noises . slots . f32 [44 ] ;
let __t = (__coord - noises . slots . f32 [48 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [48 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [48 ] ;
let __a = noises . slots . f32 [45 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [45 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [44 ] + noises . slots . f32 [45 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_20 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [65 ] + noises . slots . f32 [9 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = noises . slots . f32 [65 ] ;
let __y2 = noises . slots . f32 [50 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [9 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = noises . slots . f32 [50 ] ;
let __y2 = noises . slots . f32 [50 ] ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [53 ] {let __y1 = noises . slots . f32 [50 ] ;
let __y2 = noises . slots . f32 [50 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [50 ] ;
let __y2 = noises . slots . f32 [51 ] ;
let __t = (__coord - noises . slots . f32 [53 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [52 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [51 ] + noises . slots . f32 [52 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_21 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [63 ] + noises . slots . f32 [9 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = noises . slots . f32 [63 ] ;
let __y2 = noises . slots . f32 [66 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [9 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [68 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = noises . slots . f32 [66 ] ;
let __y2 = noises . slots . f32 [67 ] ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [68 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [68 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [53 ] {let __y1 = noises . slots . f32 [67 ] ;
let __y2 = noises . slots . f32 [50 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [68 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [69 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [50 ] ;
let __y2 = noises . slots . f32 [51 ] ;
let __t = (__coord - noises . slots . f32 [53 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ;
let __a = noises . slots . f32 [69 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [52 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [51 ] + noises . slots . f32 [52 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_22 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [63 ] + noises . slots . f32 [9 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = noises . slots . f32 [63 ] ;
let __y2 = noises . slots . f32 [68 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [9 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = noises . slots . f32 [68 ] ;
let __y2 = noises . slots . f32 [68 ] ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [53 ] {let __y1 = noises . slots . f32 [68 ] ;
let __y2 = noises . slots . f32 [70 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [72 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [70 ] ;
let __y2 = noises . slots . f32 [55 ] ;
let __t = (__coord - noises . slots . f32 [53 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ;
let __a = noises . slots . f32 [72 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [71 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [55 ] + noises . slots . f32 [71 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_23 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [56 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = noises . slots . f32 [56 ] ;
let __y2 = noises . slots . f32 [57 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = noises . slots . f32 [57 ] ;
let __y2 = noises . slots . f32 [57 ] ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [53 ] {let __y1 = noises . slots . f32 [57 ] ;
let __y2 = noises . slots . f32 [70 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [73 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [70 ] ;
let __y2 = noises . slots . f32 [55 ] ;
let __t = (__coord - noises . slots . f32 [53 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ;
let __a = noises . slots . f32 [73 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [71 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [55 ] + noises . slots . f32 [71 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_16 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__erosion ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [59 ] {f64 :: from (spline_helper_17 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [59 ] ) ) } else if __coord < noises . slots . f32 [61 ] {let __y1 = spline_helper_17 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_18 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [59 ] ) / (noises . slots . f32 [61 ] - noises . slots . f32 [59 ] ) ;
let __h = noises . slots . f32 [61 ] - noises . slots . f32 [59 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = spline_helper_18 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_19 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [61 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [61 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [61 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [62 ] {let __y1 = spline_helper_19 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_20 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [62 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [62 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [63 ] {let __y1 = spline_helper_20 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_21 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [62 ] ) / (noises . slots . f32 [63 ] - noises . slots . f32 [62 ] ) ;
let __h = noises . slots . f32 [63 ] - noises . slots . f32 [62 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [64 ] {let __y1 = spline_helper_21 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_22 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [63 ] ) / (noises . slots . f32 [64 ] - noises . slots . f32 [63 ] ) ;
let __h = noises . slots . f32 [64 ] - noises . slots . f32 [63 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [60 ] {let __y1 = spline_helper_22 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_23 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [64 ] ) / (noises . slots . f32 [60 ] - noises . slots . f32 [64 ] ) ;
let __h = noises . slots . f32 [60 ] - noises . slots . f32 [64 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (spline_helper_23 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [60 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_25 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [74 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = noises . slots . f32 [74 ] ;
let __y2 = noises . slots . f32 [75 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [77 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [75 ] ;
let __y2 = noises . slots . f32 [76 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [77 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [77 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [76 ] + noises . slots . f32 [77 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_26 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [64 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = noises . slots . f32 [64 ] ;
let __y2 = noises . slots . f32 [78 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [80 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [78 ] ;
let __y2 = noises . slots . f32 [79 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [80 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [80 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [79 ] + noises . slots . f32 [80 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_27 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [64 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = noises . slots . f32 [64 ] ;
let __y2 = noises . slots . f32 [81 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [83 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [81 ] ;
let __y2 = noises . slots . f32 [82 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [83 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [83 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [82 ] + noises . slots . f32 [83 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_28 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [65 ] + noises . slots . f32 [9 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = noises . slots . f32 [65 ] ;
let __y2 = noises . slots . f32 [84 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [9 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = noises . slots . f32 [84 ] ;
let __y2 = noises . slots . f32 [84 ] ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [53 ] {let __y1 = noises . slots . f32 [84 ] ;
let __y2 = noises . slots . f32 [84 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [84 ] ;
let __y2 = noises . slots . f32 [85 ] ;
let __t = (__coord - noises . slots . f32 [53 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [86 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [85 ] + noises . slots . f32 [86 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_29 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [63 ] + noises . slots . f32 [9 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = noises . slots . f32 [63 ] ;
let __y2 = noises . slots . f32 [87 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [9 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [89 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = noises . slots . f32 [87 ] ;
let __y2 = noises . slots . f32 [88 ] ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [89 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [89 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [53 ] {let __y1 = noises . slots . f32 [88 ] ;
let __y2 = noises . slots . f32 [84 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [89 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [90 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [84 ] ;
let __y2 = noises . slots . f32 [85 ] ;
let __t = (__coord - noises . slots . f32 [53 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ;
let __a = noises . slots . f32 [90 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [86 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [85 ] + noises . slots . f32 [86 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_30 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [63 ] + noises . slots . f32 [9 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = noises . slots . f32 [63 ] ;
let __y2 = noises . slots . f32 [68 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [9 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = noises . slots . f32 [68 ] ;
let __y2 = noises . slots . f32 [68 ] ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [53 ] {let __y1 = noises . slots . f32 [68 ] ;
let __y2 = noises . slots . f32 [70 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [72 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [70 ] ;
let __y2 = noises . slots . f32 [55 ] ;
let __t = (__coord - noises . slots . f32 [53 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ;
let __a = noises . slots . f32 [72 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [71 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [55 ] + noises . slots . f32 [71 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_31 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [63 ] + noises . slots . f32 [9 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = noises . slots . f32 [63 ] ;
let __y2 = noises . slots . f32 [68 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [9 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = noises . slots . f32 [68 ] ;
let __y2 = noises . slots . f32 [68 ] ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [53 ] {let __y1 = noises . slots . f32 [68 ] ;
let __y2 = noises . slots . f32 [70 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [72 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [70 ] ;
let __y2 = noises . slots . f32 [55 ] ;
let __t = (__coord - noises . slots . f32 [53 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ;
let __a = noises . slots . f32 [72 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [71 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [55 ] + noises . slots . f32 [71 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_33 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [63 ] + noises . slots . f32 [9 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = noises . slots . f32 [63 ] ;
let __y2 = noises . slots . f32 [68 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [9 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = noises . slots . f32 [68 ] ;
let __y2 = noises . slots . f32 [68 ] ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [53 ] {let __y1 = noises . slots . f32 [68 ] ;
let __y2 = noises . slots . f32 [70 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [72 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [70 ] ;
let __y2 = noises . slots . f32 [55 ] ;
let __t = (__coord - noises . slots . f32 [53 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ;
let __a = noises . slots . f32 [72 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [71 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [55 ] + noises . slots . f32 [71 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_32 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [63 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = noises . slots . f32 [63 ] ;
let __y2 = spline_helper_33 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = spline_helper_33 (noises ,
cache ,
x ,
z ) ;
let __y2 = noises . slots . f32 [91 ] ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [91 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [4 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_35 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [63 ] + noises . slots . f32 [9 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = noises . slots . f32 [63 ] ;
let __y2 = noises . slots . f32 [68 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [9 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = noises . slots . f32 [68 ] ;
let __y2 = noises . slots . f32 [68 ] ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [53 ] {let __y1 = noises . slots . f32 [68 ] ;
let __y2 = noises . slots . f32 [70 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [72 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [70 ] ;
let __y2 = noises . slots . f32 [55 ] ;
let __t = (__coord - noises . slots . f32 [53 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ;
let __a = noises . slots . f32 [72 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [71 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [55 ] + noises . slots . f32 [71 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_34 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [63 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = noises . slots . f32 [63 ] ;
let __y2 = spline_helper_35 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = spline_helper_35 (noises ,
cache ,
x ,
z ) ;
let __y2 = noises . slots . f32 [91 ] ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [91 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [4 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_36 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [63 ] + noises . slots . f32 [9 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = noises . slots . f32 [63 ] ;
let __y2 = noises . slots . f32 [68 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [9 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = noises . slots . f32 [68 ] ;
let __y2 = noises . slots . f32 [68 ] ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [53 ] {let __y1 = noises . slots . f32 [68 ] ;
let __y2 = noises . slots . f32 [70 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [72 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [70 ] ;
let __y2 = noises . slots . f32 [55 ] ;
let __t = (__coord - noises . slots . f32 [53 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ;
let __a = noises . slots . f32 [72 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [71 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [55 ] + noises . slots . f32 [71 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_37 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [56 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = noises . slots . f32 [56 ] ;
let __y2 = noises . slots . f32 [57 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = noises . slots . f32 [57 ] ;
let __y2 = noises . slots . f32 [57 ] ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [53 ] {let __y1 = noises . slots . f32 [57 ] ;
let __y2 = noises . slots . f32 [70 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [73 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [70 ] ;
let __y2 = noises . slots . f32 [55 ] ;
let __t = (__coord - noises . slots . f32 [53 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ;
let __a = noises . slots . f32 [73 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [71 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [55 ] + noises . slots . f32 [71 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_24 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__erosion ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [59 ] {f64 :: from (spline_helper_25 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [59 ] ) ) } else if __coord < noises . slots . f32 [61 ] {let __y1 = spline_helper_25 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_26 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [59 ] ) / (noises . slots . f32 [61 ] - noises . slots . f32 [59 ] ) ;
let __h = noises . slots . f32 [61 ] - noises . slots . f32 [59 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = spline_helper_26 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_27 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [61 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [61 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [61 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [62 ] {let __y1 = spline_helper_27 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_28 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [62 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [62 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [63 ] {let __y1 = spline_helper_28 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_29 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [62 ] ) / (noises . slots . f32 [63 ] - noises . slots . f32 [62 ] ) ;
let __h = noises . slots . f32 [63 ] - noises . slots . f32 [62 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [64 ] {let __y1 = spline_helper_29 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_30 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [63 ] ) / (noises . slots . f32 [64 ] - noises . slots . f32 [63 ] ) ;
let __h = noises . slots . f32 [64 ] - noises . slots . f32 [63 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [53 ] {let __y1 = spline_helper_30 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_31 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [64 ] ) / (noises . slots . f32 [53 ] - noises . slots . f32 [64 ] ) ;
let __h = noises . slots . f32 [53 ] - noises . slots . f32 [64 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [92 ] {let __y1 = spline_helper_31 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_32 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [53 ] ) / (noises . slots . f32 [92 ] - noises . slots . f32 [53 ] ) ;
let __h = noises . slots . f32 [92 ] - noises . slots . f32 [53 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [22 ] {let __y1 = spline_helper_32 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_34 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [92 ] ) / (noises . slots . f32 [22 ] - noises . slots . f32 [92 ] ) ;
let __h = noises . slots . f32 [22 ] - noises . slots . f32 [92 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [93 ] {let __y1 = spline_helper_34 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_36 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [22 ] ) / (noises . slots . f32 [93 ] - noises . slots . f32 [22 ] ) ;
let __h = noises . slots . f32 [93 ] - noises . slots . f32 [22 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [60 ] {let __y1 = spline_helper_36 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_37 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [93 ] ) / (noises . slots . f32 [60 ] - noises . slots . f32 [93 ] ) ;
let __h = noises . slots . f32 [60 ] - noises . slots . f32 [93 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (spline_helper_37 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [60 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_39 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [94 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = noises . slots . f32 [94 ] ;
let __y2 = noises . slots . f32 [95 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [96 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [95 ] ;
let __y2 = noises . slots . f32 [7 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [96 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [96 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [7 ] + noises . slots . f32 [96 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_40 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [64 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = noises . slots . f32 [64 ] ;
let __y2 = noises . slots . f32 [97 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [98 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [97 ] ;
let __y2 = noises . slots . f32 [6 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [98 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [98 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [6 ] + noises . slots . f32 [98 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_41 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [64 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = noises . slots . f32 [64 ] ;
let __y2 = noises . slots . f32 [97 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [98 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [97 ] ;
let __y2 = noises . slots . f32 [6 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [98 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [98 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [6 ] + noises . slots . f32 [98 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_42 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [99 ] + noises . slots . f32 [9 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = noises . slots . f32 [99 ] ;
let __y2 = noises . slots . f32 [9 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [9 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = noises . slots . f32 [9 ] ;
let __y2 = noises . slots . f32 [9 ] ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [53 ] {let __y1 = noises . slots . f32 [9 ] ;
let __y2 = noises . slots . f32 [9 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [9 ] ;
let __y2 = noises . slots . f32 [100 ] ;
let __t = (__coord - noises . slots . f32 [53 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [101 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [100 ] + noises . slots . f32 [101 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_43 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [0 ] + noises . slots . f32 [9 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = noises . slots . f32 [0 ] ;
let __y2 = noises . slots . f32 [68 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [9 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [102 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = noises . slots . f32 [68 ] ;
let __y2 = noises . slots . f32 [70 ] ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [102 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [102 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [53 ] {let __y1 = noises . slots . f32 [70 ] ;
let __y2 = noises . slots . f32 [9 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [102 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [103 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [9 ] ;
let __y2 = noises . slots . f32 [100 ] ;
let __t = (__coord - noises . slots . f32 [53 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ;
let __a = noises . slots . f32 [103 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [101 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [100 ] + noises . slots . f32 [101 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_44 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [0 ] + noises . slots . f32 [9 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = noises . slots . f32 [0 ] ;
let __y2 = noises . slots . f32 [68 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [9 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = noises . slots . f32 [68 ] ;
let __y2 = noises . slots . f32 [68 ] ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [53 ] {let __y1 = noises . slots . f32 [68 ] ;
let __y2 = noises . slots . f32 [70 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [72 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [70 ] ;
let __y2 = noises . slots . f32 [55 ] ;
let __t = (__coord - noises . slots . f32 [53 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ;
let __a = noises . slots . f32 [72 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [71 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [55 ] + noises . slots . f32 [71 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_45 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [0 ] + noises . slots . f32 [9 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = noises . slots . f32 [0 ] ;
let __y2 = noises . slots . f32 [68 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [9 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = noises . slots . f32 [68 ] ;
let __y2 = noises . slots . f32 [68 ] ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [53 ] {let __y1 = noises . slots . f32 [68 ] ;
let __y2 = noises . slots . f32 [70 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [72 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [70 ] ;
let __y2 = noises . slots . f32 [55 ] ;
let __t = (__coord - noises . slots . f32 [53 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ;
let __a = noises . slots . f32 [72 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [71 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [55 ] + noises . slots . f32 [71 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_47 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [0 ] + noises . slots . f32 [9 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = noises . slots . f32 [0 ] ;
let __y2 = noises . slots . f32 [68 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [9 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = noises . slots . f32 [68 ] ;
let __y2 = noises . slots . f32 [68 ] ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [53 ] {let __y1 = noises . slots . f32 [68 ] ;
let __y2 = noises . slots . f32 [70 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [72 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [70 ] ;
let __y2 = noises . slots . f32 [55 ] ;
let __t = (__coord - noises . slots . f32 [53 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ;
let __a = noises . slots . f32 [72 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [71 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [55 ] + noises . slots . f32 [71 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_46 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [0 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = noises . slots . f32 [0 ] ;
let __y2 = spline_helper_47 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = spline_helper_47 (noises ,
cache ,
x ,
z ) ;
let __y2 = noises . slots . f32 [91 ] ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [91 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [4 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_49 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [0 ] + noises . slots . f32 [9 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = noises . slots . f32 [0 ] ;
let __y2 = noises . slots . f32 [68 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [9 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = noises . slots . f32 [68 ] ;
let __y2 = noises . slots . f32 [68 ] ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [53 ] {let __y1 = noises . slots . f32 [68 ] ;
let __y2 = noises . slots . f32 [70 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [72 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [70 ] ;
let __y2 = noises . slots . f32 [55 ] ;
let __t = (__coord - noises . slots . f32 [53 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ;
let __a = noises . slots . f32 [72 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [71 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [55 ] + noises . slots . f32 [71 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_48 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [0 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = noises . slots . f32 [0 ] ;
let __y2 = spline_helper_49 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = spline_helper_49 (noises ,
cache ,
x ,
z ) ;
let __y2 = noises . slots . f32 [91 ] ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [91 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [4 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_50 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [0 ] + noises . slots . f32 [9 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = noises . slots . f32 [0 ] ;
let __y2 = noises . slots . f32 [68 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [9 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = noises . slots . f32 [68 ] ;
let __y2 = noises . slots . f32 [68 ] ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [53 ] {let __y1 = noises . slots . f32 [68 ] ;
let __y2 = noises . slots . f32 [70 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [72 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [70 ] ;
let __y2 = noises . slots . f32 [55 ] ;
let __t = (__coord - noises . slots . f32 [53 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ;
let __a = noises . slots . f32 [72 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [71 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [55 ] + noises . slots . f32 [71 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_51 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (noises . slots . f32 [56 ] + noises . slots . f32 [104 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = noises . slots . f32 [56 ] ;
let __y2 = noises . slots . f32 [68 ] ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [104 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [4 ] {let __y1 = noises . slots . f32 [68 ] ;
let __y2 = noises . slots . f32 [68 ] ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [4 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [53 ] {let __y1 = noises . slots . f32 [68 ] ;
let __y2 = noises . slots . f32 [70 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [53 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [72 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [70 ] ;
let __y2 = noises . slots . f32 [55 ] ;
let __t = (__coord - noises . slots . f32 [53 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [53 ] ;
let __a = noises . slots . f32 [72 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [71 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [55 ] + noises . slots . f32 [71 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_38 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__erosion ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [59 ] {f64 :: from (spline_helper_39 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [59 ] ) ) } else if __coord < noises . slots . f32 [61 ] {let __y1 = spline_helper_39 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_40 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [59 ] ) / (noises . slots . f32 [61 ] - noises . slots . f32 [59 ] ) ;
let __h = noises . slots . f32 [61 ] - noises . slots . f32 [59 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [1 ] {let __y1 = spline_helper_40 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_41 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [61 ] ) / (noises . slots . f32 [1 ] - noises . slots . f32 [61 ] ) ;
let __h = noises . slots . f32 [1 ] - noises . slots . f32 [61 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [62 ] {let __y1 = spline_helper_41 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_42 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [1 ] ) / (noises . slots . f32 [62 ] - noises . slots . f32 [1 ] ) ;
let __h = noises . slots . f32 [62 ] - noises . slots . f32 [1 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [63 ] {let __y1 = spline_helper_42 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_43 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [62 ] ) / (noises . slots . f32 [63 ] - noises . slots . f32 [62 ] ) ;
let __h = noises . slots . f32 [63 ] - noises . slots . f32 [62 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [64 ] {let __y1 = spline_helper_43 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_44 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [63 ] ) / (noises . slots . f32 [64 ] - noises . slots . f32 [63 ] ) ;
let __h = noises . slots . f32 [64 ] - noises . slots . f32 [63 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [53 ] {let __y1 = spline_helper_44 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_45 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [64 ] ) / (noises . slots . f32 [53 ] - noises . slots . f32 [64 ] ) ;
let __h = noises . slots . f32 [53 ] - noises . slots . f32 [64 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [92 ] {let __y1 = spline_helper_45 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_46 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [53 ] ) / (noises . slots . f32 [92 ] - noises . slots . f32 [53 ] ) ;
let __h = noises . slots . f32 [92 ] - noises . slots . f32 [53 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [22 ] {let __y1 = spline_helper_46 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_48 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [92 ] ) / (noises . slots . f32 [22 ] - noises . slots . f32 [92 ] ) ;
let __h = noises . slots . f32 [22 ] - noises . slots . f32 [92 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [93 ] {let __y1 = spline_helper_48 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_50 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [22 ] ) / (noises . slots . f32 [93 ] - noises . slots . f32 [22 ] ) ;
let __h = noises . slots . f32 [93 ] - noises . slots . f32 [22 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [60 ] {let __y1 = spline_helper_50 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_51 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [93 ] ) / (noises . slots . f32 [60 ] - noises . slots . f32 [93 ] ) ;
let __h = noises . slots . f32 [60 ] - noises . slots . f32 [93 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (spline_helper_51 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [60 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_53 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [99 ] {f64 :: from (noises . slots . f32 [115 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [99 ] ) ) } else if __coord < noises . slots . f32 [64 ] {let __y1 = noises . slots . f32 [115 ] ;
let __y2 = noises . slots . f32 [116 ] ;
let __t = (__coord - noises . slots . f32 [99 ] ) / (noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ) ;
let __h = noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [116 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [64 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_54 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [0 ] {f64 :: from (noises . slots . f32 [115 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [0 ] ) ) } else if __coord < noises . slots . f32 [50 ] {let __y1 = noises . slots . f32 [115 ] ;
let __y2 = noises . slots . f32 [117 ] ;
let __t = (__coord - noises . slots . f32 [0 ] ) / (noises . slots . f32 [50 ] - noises . slots . f32 [0 ] ) ;
let __h = noises . slots . f32 [50 ] - noises . slots . f32 [0 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [117 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [50 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_55 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [99 ] {f64 :: from (noises . slots . f32 [115 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [99 ] ) ) } else if __coord < noises . slots . f32 [64 ] {let __y1 = noises . slots . f32 [115 ] ;
let __y2 = noises . slots . f32 [116 ] ;
let __t = (__coord - noises . slots . f32 [99 ] ) / (noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ) ;
let __h = noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [116 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [64 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_56 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [99 ] {f64 :: from (noises . slots . f32 [115 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [99 ] ) ) } else if __coord < noises . slots . f32 [64 ] {let __y1 = noises . slots . f32 [115 ] ;
let __y2 = noises . slots . f32 [116 ] ;
let __t = (__coord - noises . slots . f32 [99 ] ) / (noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ) ;
let __h = noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [116 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [64 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_57 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [0 ] {f64 :: from (noises . slots . f32 [117 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [0 ] ) ) } else if __coord < noises . slots . f32 [50 ] {let __y1 = noises . slots . f32 [117 ] ;
let __y2 = noises . slots . f32 [115 ] ;
let __t = (__coord - noises . slots . f32 [0 ] ) / (noises . slots . f32 [50 ] - noises . slots . f32 [0 ] ) ;
let __h = noises . slots . f32 [50 ] - noises . slots . f32 [0 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [115 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [50 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_58 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [99 ] {f64 :: from (noises . slots . f32 [115 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [99 ] ) ) } else if __coord < noises . slots . f32 [64 ] {let __y1 = noises . slots . f32 [115 ] ;
let __y2 = noises . slots . f32 [116 ] ;
let __t = (__coord - noises . slots . f32 [99 ] ) / (noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ) ;
let __h = noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [116 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [64 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_60 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [4 ] {f64 :: from (noises . slots . f32 [116 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [4 ] ) ) } else if __coord < noises . slots . f32 [55 ] {let __y1 = noises . slots . f32 [116 ] ;
let __y2 = noises . slots . f32 [118 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [55 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [55 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [118 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [55 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_59 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [119 ] {f64 :: from (noises . slots . f32 [116 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [119 ] ) ) } else if __coord < noises . slots . f32 [120 ] {let __y1 = noises . slots . f32 [116 ] ;
let __y2 = spline_helper_60 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [119 ] ) / (noises . slots . f32 [120 ] - noises . slots . f32 [119 ] ) ;
let __h = noises . slots . f32 [120 ] - noises . slots . f32 [119 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (spline_helper_60 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [120 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_62 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [4 ] {f64 :: from (noises . slots . f32 [116 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [4 ] ) ) } else if __coord < noises . slots . f32 [55 ] {let __y1 = noises . slots . f32 [116 ] ;
let __y2 = noises . slots . f32 [118 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [55 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [55 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [118 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [55 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_61 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [119 ] {f64 :: from (noises . slots . f32 [116 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [119 ] ) ) } else if __coord < noises . slots . f32 [120 ] {let __y1 = noises . slots . f32 [116 ] ;
let __y2 = spline_helper_62 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [119 ] ) / (noises . slots . f32 [120 ] - noises . slots . f32 [119 ] ) ;
let __h = noises . slots . f32 [120 ] - noises . slots . f32 [119 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (spline_helper_62 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [120 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_52 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__erosion ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [121 ] {f64 :: from (spline_helper_53 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [121 ] ) ) } else if __coord < noises . slots . f32 [10 ] {let __y1 = spline_helper_53 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_54 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [121 ] ) / (noises . slots . f32 [10 ] - noises . slots . f32 [121 ] ) ;
let __h = noises . slots . f32 [10 ] - noises . slots . f32 [121 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [62 ] {let __y1 = spline_helper_54 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_55 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [10 ] ) / (noises . slots . f32 [62 ] - noises . slots . f32 [10 ] ) ;
let __h = noises . slots . f32 [62 ] - noises . slots . f32 [10 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [65 ] {let __y1 = spline_helper_55 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_56 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [62 ] ) / (noises . slots . f32 [65 ] - noises . slots . f32 [62 ] ) ;
let __h = noises . slots . f32 [65 ] - noises . slots . f32 [62 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [63 ] {let __y1 = spline_helper_56 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_57 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [65 ] ) / (noises . slots . f32 [63 ] - noises . slots . f32 [65 ] ) ;
let __h = noises . slots . f32 [63 ] - noises . slots . f32 [65 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [70 ] {let __y1 = spline_helper_57 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_58 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [63 ] ) / (noises . slots . f32 [70 ] - noises . slots . f32 [63 ] ) ;
let __h = noises . slots . f32 [70 ] - noises . slots . f32 [63 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [84 ] {let __y1 = spline_helper_58 (noises ,
cache ,
x ,
z ) ;
let __y2 = noises . slots . f32 [116 ] ;
let __t = (__coord - noises . slots . f32 [70 ] ) / (noises . slots . f32 [84 ] - noises . slots . f32 [70 ] ) ;
let __h = noises . slots . f32 [84 ] - noises . slots . f32 [70 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [92 ] {let __y1 = noises . slots . f32 [116 ] ;
let __y2 = spline_helper_59 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [84 ] ) / (noises . slots . f32 [92 ] - noises . slots . f32 [84 ] ) ;
let __h = noises . slots . f32 [92 ] - noises . slots . f32 [84 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [22 ] {let __y1 = spline_helper_59 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_61 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [92 ] ) / (noises . slots . f32 [22 ] - noises . slots . f32 [92 ] ) ;
let __h = noises . slots . f32 [22 ] - noises . slots . f32 [92 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [122 ] {let __y1 = spline_helper_61 (noises ,
cache ,
x ,
z ) ;
let __y2 = noises . slots . f32 [116 ] ;
let __t = (__coord - noises . slots . f32 [22 ] ) / (noises . slots . f32 [122 ] - noises . slots . f32 [22 ] ) ;
let __h = noises . slots . f32 [122 ] - noises . slots . f32 [22 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [116 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [122 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_64 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [99 ] {f64 :: from (noises . slots . f32 [115 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [99 ] ) ) } else if __coord < noises . slots . f32 [64 ] {let __y1 = noises . slots . f32 [115 ] ;
let __y2 = noises . slots . f32 [123 ] ;
let __t = (__coord - noises . slots . f32 [99 ] ) / (noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ) ;
let __h = noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [123 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [64 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_65 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [0 ] {f64 :: from (noises . slots . f32 [115 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [0 ] ) ) } else if __coord < noises . slots . f32 [50 ] {let __y1 = noises . slots . f32 [115 ] ;
let __y2 = noises . slots . f32 [117 ] ;
let __t = (__coord - noises . slots . f32 [0 ] ) / (noises . slots . f32 [50 ] - noises . slots . f32 [0 ] ) ;
let __h = noises . slots . f32 [50 ] - noises . slots . f32 [0 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [117 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [50 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_66 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [99 ] {f64 :: from (noises . slots . f32 [115 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [99 ] ) ) } else if __coord < noises . slots . f32 [64 ] {let __y1 = noises . slots . f32 [115 ] ;
let __y2 = noises . slots . f32 [123 ] ;
let __t = (__coord - noises . slots . f32 [99 ] ) / (noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ) ;
let __h = noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [123 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [64 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_67 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [99 ] {f64 :: from (noises . slots . f32 [115 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [99 ] ) ) } else if __coord < noises . slots . f32 [64 ] {let __y1 = noises . slots . f32 [115 ] ;
let __y2 = noises . slots . f32 [123 ] ;
let __t = (__coord - noises . slots . f32 [99 ] ) / (noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ) ;
let __h = noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [123 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [64 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_68 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [0 ] {f64 :: from (noises . slots . f32 [117 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [0 ] ) ) } else if __coord < noises . slots . f32 [50 ] {let __y1 = noises . slots . f32 [117 ] ;
let __y2 = noises . slots . f32 [115 ] ;
let __t = (__coord - noises . slots . f32 [0 ] ) / (noises . slots . f32 [50 ] - noises . slots . f32 [0 ] ) ;
let __h = noises . slots . f32 [50 ] - noises . slots . f32 [0 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [115 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [50 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_69 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [99 ] {f64 :: from (noises . slots . f32 [115 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [99 ] ) ) } else if __coord < noises . slots . f32 [64 ] {let __y1 = noises . slots . f32 [115 ] ;
let __y2 = noises . slots . f32 [123 ] ;
let __t = (__coord - noises . slots . f32 [99 ] ) / (noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ) ;
let __h = noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [123 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [64 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_71 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [4 ] {f64 :: from (noises . slots . f32 [123 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [4 ] ) ) } else if __coord < noises . slots . f32 [55 ] {let __y1 = noises . slots . f32 [123 ] ;
let __y2 = noises . slots . f32 [118 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [55 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [55 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [118 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [55 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_70 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [119 ] {f64 :: from (noises . slots . f32 [123 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [119 ] ) ) } else if __coord < noises . slots . f32 [120 ] {let __y1 = noises . slots . f32 [123 ] ;
let __y2 = spline_helper_71 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [119 ] ) / (noises . slots . f32 [120 ] - noises . slots . f32 [119 ] ) ;
let __h = noises . slots . f32 [120 ] - noises . slots . f32 [119 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (spline_helper_71 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [120 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_73 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [4 ] {f64 :: from (noises . slots . f32 [123 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [4 ] ) ) } else if __coord < noises . slots . f32 [55 ] {let __y1 = noises . slots . f32 [123 ] ;
let __y2 = noises . slots . f32 [118 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [55 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [55 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [118 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [55 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_72 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [119 ] {f64 :: from (noises . slots . f32 [123 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [119 ] ) ) } else if __coord < noises . slots . f32 [120 ] {let __y1 = noises . slots . f32 [123 ] ;
let __y2 = spline_helper_73 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [119 ] ) / (noises . slots . f32 [120 ] - noises . slots . f32 [119 ] ) ;
let __h = noises . slots . f32 [120 ] - noises . slots . f32 [119 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (spline_helper_73 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [120 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_63 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__erosion ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [121 ] {f64 :: from (spline_helper_64 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [121 ] ) ) } else if __coord < noises . slots . f32 [10 ] {let __y1 = spline_helper_64 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_65 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [121 ] ) / (noises . slots . f32 [10 ] - noises . slots . f32 [121 ] ) ;
let __h = noises . slots . f32 [10 ] - noises . slots . f32 [121 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [62 ] {let __y1 = spline_helper_65 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_66 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [10 ] ) / (noises . slots . f32 [62 ] - noises . slots . f32 [10 ] ) ;
let __h = noises . slots . f32 [62 ] - noises . slots . f32 [10 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [65 ] {let __y1 = spline_helper_66 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_67 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [62 ] ) / (noises . slots . f32 [65 ] - noises . slots . f32 [62 ] ) ;
let __h = noises . slots . f32 [65 ] - noises . slots . f32 [62 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [63 ] {let __y1 = spline_helper_67 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_68 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [65 ] ) / (noises . slots . f32 [63 ] - noises . slots . f32 [65 ] ) ;
let __h = noises . slots . f32 [63 ] - noises . slots . f32 [65 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [70 ] {let __y1 = spline_helper_68 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_69 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [63 ] ) / (noises . slots . f32 [70 ] - noises . slots . f32 [63 ] ) ;
let __h = noises . slots . f32 [70 ] - noises . slots . f32 [63 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [84 ] {let __y1 = spline_helper_69 (noises ,
cache ,
x ,
z ) ;
let __y2 = noises . slots . f32 [123 ] ;
let __t = (__coord - noises . slots . f32 [70 ] ) / (noises . slots . f32 [84 ] - noises . slots . f32 [70 ] ) ;
let __h = noises . slots . f32 [84 ] - noises . slots . f32 [70 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [92 ] {let __y1 = noises . slots . f32 [123 ] ;
let __y2 = spline_helper_70 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [84 ] ) / (noises . slots . f32 [92 ] - noises . slots . f32 [84 ] ) ;
let __h = noises . slots . f32 [92 ] - noises . slots . f32 [84 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [22 ] {let __y1 = spline_helper_70 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_72 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [92 ] ) / (noises . slots . f32 [22 ] - noises . slots . f32 [92 ] ) ;
let __h = noises . slots . f32 [22 ] - noises . slots . f32 [92 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [122 ] {let __y1 = spline_helper_72 (noises ,
cache ,
x ,
z ) ;
let __y2 = noises . slots . f32 [123 ] ;
let __t = (__coord - noises . slots . f32 [22 ] ) / (noises . slots . f32 [122 ] - noises . slots . f32 [22 ] ) ;
let __h = noises . slots . f32 [122 ] - noises . slots . f32 [22 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [123 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [122 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_75 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [99 ] {f64 :: from (noises . slots . f32 [115 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [99 ] ) ) } else if __coord < noises . slots . f32 [64 ] {let __y1 = noises . slots . f32 [115 ] ;
let __y2 = noises . slots . f32 [124 ] ;
let __t = (__coord - noises . slots . f32 [99 ] ) / (noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ) ;
let __h = noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [124 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [64 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_76 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [0 ] {f64 :: from (noises . slots . f32 [115 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [0 ] ) ) } else if __coord < noises . slots . f32 [50 ] {let __y1 = noises . slots . f32 [115 ] ;
let __y2 = noises . slots . f32 [117 ] ;
let __t = (__coord - noises . slots . f32 [0 ] ) / (noises . slots . f32 [50 ] - noises . slots . f32 [0 ] ) ;
let __h = noises . slots . f32 [50 ] - noises . slots . f32 [0 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [117 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [50 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_77 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [99 ] {f64 :: from (noises . slots . f32 [115 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [99 ] ) ) } else if __coord < noises . slots . f32 [64 ] {let __y1 = noises . slots . f32 [115 ] ;
let __y2 = noises . slots . f32 [124 ] ;
let __t = (__coord - noises . slots . f32 [99 ] ) / (noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ) ;
let __h = noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [124 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [64 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_78 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [99 ] {f64 :: from (noises . slots . f32 [115 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [99 ] ) ) } else if __coord < noises . slots . f32 [64 ] {let __y1 = noises . slots . f32 [115 ] ;
let __y2 = noises . slots . f32 [124 ] ;
let __t = (__coord - noises . slots . f32 [99 ] ) / (noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ) ;
let __h = noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [124 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [64 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_79 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [0 ] {f64 :: from (noises . slots . f32 [117 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [0 ] ) ) } else if __coord < noises . slots . f32 [50 ] {let __y1 = noises . slots . f32 [117 ] ;
let __y2 = noises . slots . f32 [115 ] ;
let __t = (__coord - noises . slots . f32 [0 ] ) / (noises . slots . f32 [50 ] - noises . slots . f32 [0 ] ) ;
let __h = noises . slots . f32 [50 ] - noises . slots . f32 [0 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [115 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [50 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_80 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [99 ] {f64 :: from (noises . slots . f32 [115 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [99 ] ) ) } else if __coord < noises . slots . f32 [64 ] {let __y1 = noises . slots . f32 [115 ] ;
let __y2 = noises . slots . f32 [124 ] ;
let __t = (__coord - noises . slots . f32 [99 ] ) / (noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ) ;
let __h = noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [124 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [64 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_82 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [4 ] {f64 :: from (noises . slots . f32 [124 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [4 ] ) ) } else if __coord < noises . slots . f32 [55 ] {let __y1 = noises . slots . f32 [124 ] ;
let __y2 = noises . slots . f32 [118 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [55 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [55 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [118 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [55 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_81 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [119 ] {f64 :: from (noises . slots . f32 [124 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [119 ] ) ) } else if __coord < noises . slots . f32 [120 ] {let __y1 = noises . slots . f32 [124 ] ;
let __y2 = spline_helper_82 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [119 ] ) / (noises . slots . f32 [120 ] - noises . slots . f32 [119 ] ) ;
let __h = noises . slots . f32 [120 ] - noises . slots . f32 [119 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (spline_helper_82 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [120 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_84 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [4 ] {f64 :: from (noises . slots . f32 [124 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [4 ] ) ) } else if __coord < noises . slots . f32 [55 ] {let __y1 = noises . slots . f32 [124 ] ;
let __y2 = noises . slots . f32 [118 ] ;
let __t = (__coord - noises . slots . f32 [4 ] ) / (noises . slots . f32 [55 ] - noises . slots . f32 [4 ] ) ;
let __h = noises . slots . f32 [55 ] - noises . slots . f32 [4 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [118 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [55 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_83 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [119 ] {f64 :: from (noises . slots . f32 [124 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [119 ] ) ) } else if __coord < noises . slots . f32 [120 ] {let __y1 = noises . slots . f32 [124 ] ;
let __y2 = spline_helper_84 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [119 ] ) / (noises . slots . f32 [120 ] - noises . slots . f32 [119 ] ) ;
let __h = noises . slots . f32 [120 ] - noises . slots . f32 [119 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (spline_helper_84 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [120 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_74 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__erosion ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [121 ] {f64 :: from (spline_helper_75 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [121 ] ) ) } else if __coord < noises . slots . f32 [10 ] {let __y1 = spline_helper_75 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_76 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [121 ] ) / (noises . slots . f32 [10 ] - noises . slots . f32 [121 ] ) ;
let __h = noises . slots . f32 [10 ] - noises . slots . f32 [121 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [62 ] {let __y1 = spline_helper_76 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_77 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [10 ] ) / (noises . slots . f32 [62 ] - noises . slots . f32 [10 ] ) ;
let __h = noises . slots . f32 [62 ] - noises . slots . f32 [10 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [65 ] {let __y1 = spline_helper_77 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_78 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [62 ] ) / (noises . slots . f32 [65 ] - noises . slots . f32 [62 ] ) ;
let __h = noises . slots . f32 [65 ] - noises . slots . f32 [62 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [63 ] {let __y1 = spline_helper_78 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_79 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [65 ] ) / (noises . slots . f32 [63 ] - noises . slots . f32 [65 ] ) ;
let __h = noises . slots . f32 [63 ] - noises . slots . f32 [65 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [70 ] {let __y1 = spline_helper_79 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_80 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [63 ] ) / (noises . slots . f32 [70 ] - noises . slots . f32 [63 ] ) ;
let __h = noises . slots . f32 [70 ] - noises . slots . f32 [63 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [84 ] {let __y1 = spline_helper_80 (noises ,
cache ,
x ,
z ) ;
let __y2 = noises . slots . f32 [124 ] ;
let __t = (__coord - noises . slots . f32 [70 ] ) / (noises . slots . f32 [84 ] - noises . slots . f32 [70 ] ) ;
let __h = noises . slots . f32 [84 ] - noises . slots . f32 [70 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [92 ] {let __y1 = noises . slots . f32 [124 ] ;
let __y2 = spline_helper_81 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [84 ] ) / (noises . slots . f32 [92 ] - noises . slots . f32 [84 ] ) ;
let __h = noises . slots . f32 [92 ] - noises . slots . f32 [84 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [22 ] {let __y1 = spline_helper_81 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_83 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [92 ] ) / (noises . slots . f32 [22 ] - noises . slots . f32 [92 ] ) ;
let __h = noises . slots . f32 [22 ] - noises . slots . f32 [92 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [122 ] {let __y1 = spline_helper_83 (noises ,
cache ,
x ,
z ) ;
let __y2 = noises . slots . f32 [124 ] ;
let __t = (__coord - noises . slots . f32 [22 ] ) / (noises . slots . f32 [122 ] - noises . slots . f32 [22 ] ) ;
let __h = noises . slots . f32 [122 ] - noises . slots . f32 [22 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [124 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [122 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_86 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [99 ] {f64 :: from (noises . slots . f32 [115 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [99 ] ) ) } else if __coord < noises . slots . f32 [64 ] {let __y1 = noises . slots . f32 [115 ] ;
let __y2 = noises . slots . f32 [125 ] ;
let __t = (__coord - noises . slots . f32 [99 ] ) / (noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ) ;
let __h = noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [125 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [64 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_87 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [0 ] {f64 :: from (noises . slots . f32 [115 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [0 ] ) ) } else if __coord < noises . slots . f32 [50 ] {let __y1 = noises . slots . f32 [115 ] ;
let __y2 = noises . slots . f32 [117 ] ;
let __t = (__coord - noises . slots . f32 [0 ] ) / (noises . slots . f32 [50 ] - noises . slots . f32 [0 ] ) ;
let __h = noises . slots . f32 [50 ] - noises . slots . f32 [0 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [117 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [50 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_88 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [99 ] {f64 :: from (noises . slots . f32 [115 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [99 ] ) ) } else if __coord < noises . slots . f32 [64 ] {let __y1 = noises . slots . f32 [115 ] ;
let __y2 = noises . slots . f32 [125 ] ;
let __t = (__coord - noises . slots . f32 [99 ] ) / (noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ) ;
let __h = noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [125 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [64 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_89 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [99 ] {f64 :: from (noises . slots . f32 [115 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [99 ] ) ) } else if __coord < noises . slots . f32 [64 ] {let __y1 = noises . slots . f32 [115 ] ;
let __y2 = noises . slots . f32 [125 ] ;
let __t = (__coord - noises . slots . f32 [99 ] ) / (noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ) ;
let __h = noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [125 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [64 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_90 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [0 ] {f64 :: from (noises . slots . f32 [117 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [0 ] ) ) } else if __coord < noises . slots . f32 [50 ] {let __y1 = noises . slots . f32 [117 ] ;
let __y2 = noises . slots . f32 [115 ] ;
let __t = (__coord - noises . slots . f32 [0 ] ) / (noises . slots . f32 [50 ] - noises . slots . f32 [0 ] ) ;
let __h = noises . slots . f32 [50 ] - noises . slots . f32 [0 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [115 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [50 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_91 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [99 ] {f64 :: from (noises . slots . f32 [115 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [99 ] ) ) } else if __coord < noises . slots . f32 [64 ] {let __y1 = noises . slots . f32 [115 ] ;
let __y2 = noises . slots . f32 [125 ] ;
let __t = (__coord - noises . slots . f32 [99 ] ) / (noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ) ;
let __h = noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [125 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [64 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_93 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [99 ] {f64 :: from (noises . slots . f32 [115 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [99 ] ) ) } else if __coord < noises . slots . f32 [64 ] {let __y1 = noises . slots . f32 [115 ] ;
let __y2 = noises . slots . f32 [125 ] ;
let __t = (__coord - noises . slots . f32 [99 ] ) / (noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ) ;
let __h = noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [125 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [64 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_92 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [92 ] {f64 :: from (spline_helper_93 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [92 ] ) ) } else if __coord < noises . slots . f32 [60 ] {let __y1 = spline_helper_93 (noises ,
cache ,
x ,
z ) ;
let __y2 = noises . slots . f32 [126 ] ;
let __t = (__coord - noises . slots . f32 [92 ] ) / (noises . slots . f32 [60 ] - noises . slots . f32 [92 ] ) ;
let __h = noises . slots . f32 [60 ] - noises . slots . f32 [92 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [126 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [60 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_95 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [99 ] {f64 :: from (noises . slots . f32 [115 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [99 ] ) ) } else if __coord < noises . slots . f32 [64 ] {let __y1 = noises . slots . f32 [115 ] ;
let __y2 = noises . slots . f32 [125 ] ;
let __t = (__coord - noises . slots . f32 [99 ] ) / (noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ) ;
let __h = noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [125 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [64 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_94 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [92 ] {f64 :: from (spline_helper_95 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [92 ] ) ) } else if __coord < noises . slots . f32 [60 ] {let __y1 = spline_helper_95 (noises ,
cache ,
x ,
z ) ;
let __y2 = noises . slots . f32 [126 ] ;
let __t = (__coord - noises . slots . f32 [92 ] ) / (noises . slots . f32 [60 ] - noises . slots . f32 [92 ] ) ;
let __h = noises . slots . f32 [60 ] - noises . slots . f32 [92 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [126 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [60 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_97 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [99 ] {f64 :: from (noises . slots . f32 [115 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [99 ] ) ) } else if __coord < noises . slots . f32 [64 ] {let __y1 = noises . slots . f32 [115 ] ;
let __y2 = noises . slots . f32 [125 ] ;
let __t = (__coord - noises . slots . f32 [99 ] ) / (noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ) ;
let __h = noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [125 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [64 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_96 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [61 ] {f64 :: from (spline_helper_97 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [61 ] ) ) } else if __coord < noises . slots . f32 [54 ] {let __y1 = spline_helper_97 (noises ,
cache ,
x ,
z ) ;
let __y2 = noises . slots . f32 [127 ] ;
let __t = (__coord - noises . slots . f32 [61 ] ) / (noises . slots . f32 [54 ] - noises . slots . f32 [61 ] ) ;
let __h = noises . slots . f32 [54 ] - noises . slots . f32 [61 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [127 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [54 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_99 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [99 ] {f64 :: from (noises . slots . f32 [115 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [99 ] ) ) } else if __coord < noises . slots . f32 [64 ] {let __y1 = noises . slots . f32 [115 ] ;
let __y2 = noises . slots . f32 [125 ] ;
let __t = (__coord - noises . slots . f32 [99 ] ) / (noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ) ;
let __h = noises . slots . f32 [64 ] - noises . slots . f32 [99 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [125 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [64 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_98 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [61 ] {f64 :: from (spline_helper_99 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [61 ] ) ) } else if __coord < noises . slots . f32 [54 ] {let __y1 = spline_helper_99 (noises ,
cache ,
x ,
z ) ;
let __y2 = noises . slots . f32 [127 ] ;
let __t = (__coord - noises . slots . f32 [61 ] ) / (noises . slots . f32 [54 ] - noises . slots . f32 [61 ] ) ;
let __h = noises . slots . f32 [54 ] - noises . slots . f32 [61 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [127 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [54 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_85 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__erosion ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [121 ] {f64 :: from (spline_helper_86 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [121 ] ) ) } else if __coord < noises . slots . f32 [10 ] {let __y1 = spline_helper_86 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_87 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [121 ] ) / (noises . slots . f32 [10 ] - noises . slots . f32 [121 ] ) ;
let __h = noises . slots . f32 [10 ] - noises . slots . f32 [121 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [62 ] {let __y1 = spline_helper_87 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_88 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [10 ] ) / (noises . slots . f32 [62 ] - noises . slots . f32 [10 ] ) ;
let __h = noises . slots . f32 [62 ] - noises . slots . f32 [10 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [65 ] {let __y1 = spline_helper_88 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_89 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [62 ] ) / (noises . slots . f32 [65 ] - noises . slots . f32 [62 ] ) ;
let __h = noises . slots . f32 [65 ] - noises . slots . f32 [62 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [63 ] {let __y1 = spline_helper_89 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_90 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [65 ] ) / (noises . slots . f32 [63 ] - noises . slots . f32 [65 ] ) ;
let __h = noises . slots . f32 [63 ] - noises . slots . f32 [65 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [70 ] {let __y1 = spline_helper_90 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_91 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [63 ] ) / (noises . slots . f32 [70 ] - noises . slots . f32 [63 ] ) ;
let __h = noises . slots . f32 [70 ] - noises . slots . f32 [63 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [50 ] {let __y1 = spline_helper_91 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_92 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [70 ] ) / (noises . slots . f32 [50 ] - noises . slots . f32 [70 ] ) ;
let __h = noises . slots . f32 [50 ] - noises . slots . f32 [70 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [53 ] {let __y1 = spline_helper_92 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_94 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [50 ] ) / (noises . slots . f32 [53 ] - noises . slots . f32 [50 ] ) ;
let __h = noises . slots . f32 [53 ] - noises . slots . f32 [50 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [92 ] {let __y1 = spline_helper_94 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_96 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [53 ] ) / (noises . slots . f32 [92 ] - noises . slots . f32 [53 ] ) ;
let __h = noises . slots . f32 [92 ] - noises . slots . f32 [53 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [22 ] {let __y1 = spline_helper_96 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_98 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [92 ] ) / (noises . slots . f32 [22 ] - noises . slots . f32 [92 ] ) ;
let __h = noises . slots . f32 [22 ] - noises . slots . f32 [92 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [93 ] {let __y1 = spline_helper_98 (noises ,
cache ,
x ,
z ) ;
let __y2 = noises . slots . f32 [125 ] ;
let __t = (__coord - noises . slots . f32 [22 ] ) / (noises . slots . f32 [93 ] - noises . slots . f32 [22 ] ) ;
let __h = noises . slots . f32 [93 ] - noises . slots . f32 [22 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [125 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [93 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_102 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [130 ] {f64 :: from (noises . slots . f32 [129 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [130 ] ) ) } else if __coord < noises . slots . f32 [68 ] {let __y1 = noises . slots . f32 [129 ] ;
let __y2 = noises . slots . f32 [3 ] ;
let __t = (__coord - noises . slots . f32 [130 ] ) / (noises . slots . f32 [68 ] - noises . slots . f32 [130 ] ) ;
let __h = noises . slots . f32 [68 ] - noises . slots . f32 [130 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [3 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [68 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_101 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [131 ] {f64 :: from (noises . slots . f32 [4 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [131 ] ) ) } else if __coord < noises . slots . f32 [132 ] {let __y1 = noises . slots . f32 [4 ] ;
let __y2 = noises . slots . f32 [4 ] ;
let __t = (__coord - noises . slots . f32 [131 ] ) / (noises . slots . f32 [132 ] - noises . slots . f32 [131 ] ) ;
let __h = noises . slots . f32 [132 ] - noises . slots . f32 [131 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [4 ] ;
let __y2 = spline_helper_102 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [132 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [132 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [132 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (spline_helper_102 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_104 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [130 ] {f64 :: from (noises . slots . f32 [133 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [130 ] ) ) } else if __coord < noises . slots . f32 [68 ] {let __y1 = noises . slots . f32 [133 ] ;
let __y2 = noises . slots . f32 [134 ] ;
let __t = (__coord - noises . slots . f32 [130 ] ) / (noises . slots . f32 [68 ] - noises . slots . f32 [130 ] ) ;
let __h = noises . slots . f32 [68 ] - noises . slots . f32 [130 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [134 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [68 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_103 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [131 ] {f64 :: from (noises . slots . f32 [4 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [131 ] ) ) } else if __coord < noises . slots . f32 [132 ] {let __y1 = noises . slots . f32 [4 ] ;
let __y2 = noises . slots . f32 [4 ] ;
let __t = (__coord - noises . slots . f32 [131 ] ) / (noises . slots . f32 [132 ] - noises . slots . f32 [131 ] ) ;
let __h = noises . slots . f32 [132 ] - noises . slots . f32 [131 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [4 ] ;
let __y2 = spline_helper_104 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [132 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [132 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [132 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (spline_helper_104 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_106 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [130 ] {f64 :: from (noises . slots . f32 [133 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [130 ] ) ) } else if __coord < noises . slots . f32 [68 ] {let __y1 = noises . slots . f32 [133 ] ;
let __y2 = noises . slots . f32 [134 ] ;
let __t = (__coord - noises . slots . f32 [130 ] ) / (noises . slots . f32 [68 ] - noises . slots . f32 [130 ] ) ;
let __h = noises . slots . f32 [68 ] - noises . slots . f32 [130 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [134 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [68 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_105 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [131 ] {f64 :: from (noises . slots . f32 [4 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [131 ] ) ) } else if __coord < noises . slots . f32 [132 ] {let __y1 = noises . slots . f32 [4 ] ;
let __y2 = noises . slots . f32 [4 ] ;
let __t = (__coord - noises . slots . f32 [131 ] ) / (noises . slots . f32 [132 ] - noises . slots . f32 [131 ] ) ;
let __h = noises . slots . f32 [132 ] - noises . slots . f32 [131 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [4 ] ;
let __y2 = spline_helper_106 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [132 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [132 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [132 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (spline_helper_106 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_100 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__erosion ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (spline_helper_101 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [136 ] {let __y1 = spline_helper_101 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_103 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [136 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [136 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [137 ] {let __y1 = spline_helper_103 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_105 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [136 ] ) / (noises . slots . f32 [137 ] - noises . slots . f32 [136 ] ) ;
let __h = noises . slots . f32 [137 ] - noises . slots . f32 [136 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [135 ] {let __y1 = spline_helper_105 (noises ,
cache ,
x ,
z ) ;
let __y2 = noises . slots . f32 [4 ] ;
let __t = (__coord - noises . slots . f32 [137 ] ) / (noises . slots . f32 [135 ] - noises . slots . f32 [137 ] ) ;
let __h = noises . slots . f32 [135 ] - noises . slots . f32 [137 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [4 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [135 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_109 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [130 ] {f64 :: from (noises . slots . f32 [129 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [130 ] ) ) } else if __coord < noises . slots . f32 [68 ] {let __y1 = noises . slots . f32 [129 ] ;
let __y2 = noises . slots . f32 [3 ] ;
let __t = (__coord - noises . slots . f32 [130 ] ) / (noises . slots . f32 [68 ] - noises . slots . f32 [130 ] ) ;
let __h = noises . slots . f32 [68 ] - noises . slots . f32 [130 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [3 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [68 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_110 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [130 ] {f64 :: from (noises . slots . f32 [129 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [130 ] ) ) } else if __coord < noises . slots . f32 [68 ] {let __y1 = noises . slots . f32 [129 ] ;
let __y2 = noises . slots . f32 [3 ] ;
let __t = (__coord - noises . slots . f32 [130 ] ) / (noises . slots . f32 [68 ] - noises . slots . f32 [130 ] ) ;
let __h = noises . slots . f32 [68 ] - noises . slots . f32 [130 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [3 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [68 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_108 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [131 ] {f64 :: from (noises . slots . f32 [4 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [131 ] ) ) } else if __coord < noises . slots . f32 [132 ] {let __y1 = noises . slots . f32 [4 ] ;
let __y2 = spline_helper_109 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [131 ] ) / (noises . slots . f32 [132 ] - noises . slots . f32 [131 ] ) ;
let __h = noises . slots . f32 [132 ] - noises . slots . f32 [131 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = spline_helper_109 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_110 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [132 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [132 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [132 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (spline_helper_110 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_112 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [130 ] {f64 :: from (noises . slots . f32 [129 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [130 ] ) ) } else if __coord < noises . slots . f32 [68 ] {let __y1 = noises . slots . f32 [129 ] ;
let __y2 = noises . slots . f32 [3 ] ;
let __t = (__coord - noises . slots . f32 [130 ] ) / (noises . slots . f32 [68 ] - noises . slots . f32 [130 ] ) ;
let __h = noises . slots . f32 [68 ] - noises . slots . f32 [130 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [3 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [68 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_111 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [131 ] {f64 :: from (noises . slots . f32 [4 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [131 ] ) ) } else if __coord < noises . slots . f32 [132 ] {let __y1 = noises . slots . f32 [4 ] ;
let __y2 = noises . slots . f32 [4 ] ;
let __t = (__coord - noises . slots . f32 [131 ] ) / (noises . slots . f32 [132 ] - noises . slots . f32 [131 ] ) ;
let __h = noises . slots . f32 [132 ] - noises . slots . f32 [131 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [4 ] ;
let __y2 = spline_helper_112 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [132 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [132 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [132 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (spline_helper_112 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_114 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [130 ] {f64 :: from (noises . slots . f32 [129 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [130 ] ) ) } else if __coord < noises . slots . f32 [68 ] {let __y1 = noises . slots . f32 [129 ] ;
let __y2 = noises . slots . f32 [3 ] ;
let __t = (__coord - noises . slots . f32 [130 ] ) / (noises . slots . f32 [68 ] - noises . slots . f32 [130 ] ) ;
let __h = noises . slots . f32 [68 ] - noises . slots . f32 [130 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [3 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [68 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_113 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__ridges_folded ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [131 ] {f64 :: from (noises . slots . f32 [4 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [131 ] ) ) } else if __coord < noises . slots . f32 [132 ] {let __y1 = noises . slots . f32 [4 ] ;
let __y2 = noises . slots . f32 [4 ] ;
let __t = (__coord - noises . slots . f32 [131 ] ) / (noises . slots . f32 [132 ] - noises . slots . f32 [131 ] ) ;
let __h = noises . slots . f32 [132 ] - noises . slots . f32 [131 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [6 ] {let __y1 = noises . slots . f32 [4 ] ;
let __y2 = spline_helper_114 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [132 ] ) / (noises . slots . f32 [6 ] - noises . slots . f32 [132 ] ) ;
let __h = noises . slots . f32 [6 ] - noises . slots . f32 [132 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (spline_helper_114 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [6 ] ) ) } } ) as f32 } # [inline ] fn spline_helper_107 (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {({let __coord = ((cache . df_overworld__erosion ) as f32 ) as f32 ;
if __coord < noises . slots . f32 [13 ] {f64 :: from (spline_helper_108 (noises ,
cache ,
x ,
z ) + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [13 ] ) ) } else if __coord < noises . slots . f32 [136 ] {let __y1 = spline_helper_108 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_111 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [13 ] ) / (noises . slots . f32 [136 ] - noises . slots . f32 [13 ] ) ;
let __h = noises . slots . f32 [136 ] - noises . slots . f32 [13 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [137 ] {let __y1 = spline_helper_111 (noises ,
cache ,
x ,
z ) ;
let __y2 = spline_helper_113 (noises ,
cache ,
x ,
z ) ;
let __t = (__coord - noises . slots . f32 [136 ] ) / (noises . slots . f32 [137 ] - noises . slots . f32 [136 ] ) ;
let __h = noises . slots . f32 [137 ] - noises . slots . f32 [136 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else if __coord < noises . slots . f32 [135 ] {let __y1 = spline_helper_113 (noises ,
cache ,
x ,
z ) ;
let __y2 = noises . slots . f32 [4 ] ;
let __t = (__coord - noises . slots . f32 [137 ] ) / (noises . slots . f32 [135 ] - noises . slots . f32 [137 ] ) ;
let __h = noises . slots . f32 [135 ] - noises . slots . f32 [137 ] ;
let __a = noises . slots . f32 [4 ] * __h - (__y2 - __y1 ) ;
let __b = - noises . slots . f32 [4 ] * __h + (__y2 - __y1 ) ;
let __lerp_y = __y1 + __t * (__y2 - __y1 ) ;
let __lerp_ab = __a + __t * (__b - __a ) ;
f64 :: from (__lerp_y + __t * (1.0_f32 - __t ) * __lerp_ab ) } else {f64 :: from (noises . slots . f32 [4 ] + noises . slots . f32 [4 ] * (__coord - noises . slots . f32 [135 ] ) ) } } ) as f32 } # [inline ] fn compute_overworld__base_3d_noise_simd < const N : usize > (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
ys : Simd < f64 ,
N > ,
z : f64 ) -> Simd < f32 ,
N > {{let __ys_arr = ys . to_array () ;
let mut __values = [0.0_f32 ;
N ] ;
for lane in 0 .. N {# [allow (clippy :: cast_possible_truncation ) ] let y = __ys_arr [lane ] ;
__values [lane ] = (noises . blended_noise . compute (x ,
y ,
z ) as f32 ) as f32 ;
} Simd :: from_array (__values ) } } # [inline ] fn compute_overworld__caves__spaghetti_roughness_function_simd < const N : usize > (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
ys : Simd < f64 ,
N > ,
z : f64 ) -> Simd < f32 ,
N > {((((((noises . n_spaghetti_roughness_modulator . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [0 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [0 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [0 ] ) ) ) ) * ((((noises . n_spaghetti_roughness . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [0 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) . abs () ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [1 ] ) ) ) ) ) } # [inline ] fn compute_overworld__caves__entrances_simd < const N : usize > (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
ys : Simd < f64 ,
N > ,
z : f64 ) -> Simd < f32 ,
N > {(((((noises . n_cave_entrance . get_value_y_simd (x * noises . slots . f64 [1 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [2 ] ) ,
z * noises . slots . f64 [1 ] ,
) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [2 ] ) ) ) ) + ({let __coordinate = ys . cast :: < i32 > () . simd_max (Simd :: splat (noises . slots . i32 [0 ] ) ) . simd_min (Simd :: splat (noises . slots . i32 [1 ] ) ) - Simd :: splat (noises . slots . i32 [0 ] ) ;
Simd :: < f32 ,
N > :: splat (noises . slots . f32 [3 ] ) + __coordinate . cast :: < f32 > () * Simd :: < f32 ,
N > :: splat ((noises . slots . f32 [4 ] - noises . slots . f32 [3 ] ) / (noises . slots . i32 [1 ] - noises . slots . i32 [0 ] ) as f32 ) } ) ) ) . simd_min (((compute_overworld__caves__spaghetti_roughness_function_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) + (((({let __cse_25 = noises . n_spaghetti_3d_rarity . get_value_y_simd (x * noises . slots . f64 [3 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [0 ] ) ,
z * noises . slots . f64 [3 ] ,
) ;
(({let __branch_input_26 = __cse_25 ;
{let __below_mask = __branch_input_26 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [10 ] ) ) ;
if __below_mask . all () {((noises . n_spaghetti_3d_1 . get_value_y_simd (x * noises . slots . f64 [4 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [4 ] ) ,
z * noises . slots . f64 [4 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [5 ] ) ) ) } else if ! __below_mask . any () {{let __below_mask = __branch_input_26 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) ;
if __below_mask . all () {((noises . n_spaghetti_3d_1 . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [0 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ) ) } else if ! __below_mask . any () {{let __below_mask = __branch_input_26 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [9 ] ) ) ;
if __below_mask . all () {((noises . n_spaghetti_3d_1 . get_value_y_simd (x * noises . slots . f64 [5 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [5 ] ) ,
z * noises . slots . f64 [5 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [7 ] ) ) ) } else if ! __below_mask . any () {((noises . n_spaghetti_3d_1 . get_value_y_simd (x * noises . slots . f64 [2 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [2 ] ) ,
z * noises . slots . f64 [2 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [8 ] ) ) ) } else {let __below = ((noises . n_spaghetti_3d_1 . get_value_y_simd (x * noises . slots . f64 [5 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [5 ] ) ,
z * noises . slots . f64 [5 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [7 ] ) ) ) ;
let __above = ((noises . n_spaghetti_3d_1 . get_value_y_simd (x * noises . slots . f64 [2 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [2 ] ) ,
z * noises . slots . f64 [2 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [8 ] ) ) ) ;
__below_mask . select (__below ,
__above ) } } } else {let __below = ((noises . n_spaghetti_3d_1 . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [0 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ) ) ;
let __above = {let __below_mask = __branch_input_26 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [9 ] ) ) ;
if __below_mask . all () {((noises . n_spaghetti_3d_1 . get_value_y_simd (x * noises . slots . f64 [5 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [5 ] ) ,
z * noises . slots . f64 [5 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [7 ] ) ) ) } else if ! __below_mask . any () {((noises . n_spaghetti_3d_1 . get_value_y_simd (x * noises . slots . f64 [2 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [2 ] ) ,
z * noises . slots . f64 [2 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [8 ] ) ) ) } else {let __below = ((noises . n_spaghetti_3d_1 . get_value_y_simd (x * noises . slots . f64 [5 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [5 ] ) ,
z * noises . slots . f64 [5 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [7 ] ) ) ) ;
let __above = ((noises . n_spaghetti_3d_1 . get_value_y_simd (x * noises . slots . f64 [2 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [2 ] ) ,
z * noises . slots . f64 [2 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [8 ] ) ) ) ;
__below_mask . select (__below ,
__above ) } } ;
__below_mask . select (__below ,
__above ) } } } else {let __below = ((noises . n_spaghetti_3d_1 . get_value_y_simd (x * noises . slots . f64 [4 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [4 ] ) ,
z * noises . slots . f64 [4 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [5 ] ) ) ) ;
let __above = {let __below_mask = __branch_input_26 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) ;
if __below_mask . all () {((noises . n_spaghetti_3d_1 . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [0 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ) ) } else if ! __below_mask . any () {{let __below_mask = __branch_input_26 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [9 ] ) ) ;
if __below_mask . all () {((noises . n_spaghetti_3d_1 . get_value_y_simd (x * noises . slots . f64 [5 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [5 ] ) ,
z * noises . slots . f64 [5 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [7 ] ) ) ) } else if ! __below_mask . any () {((noises . n_spaghetti_3d_1 . get_value_y_simd (x * noises . slots . f64 [2 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [2 ] ) ,
z * noises . slots . f64 [2 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [8 ] ) ) ) } else {let __below = ((noises . n_spaghetti_3d_1 . get_value_y_simd (x * noises . slots . f64 [5 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [5 ] ) ,
z * noises . slots . f64 [5 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [7 ] ) ) ) ;
let __above = ((noises . n_spaghetti_3d_1 . get_value_y_simd (x * noises . slots . f64 [2 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [2 ] ) ,
z * noises . slots . f64 [2 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [8 ] ) ) ) ;
__below_mask . select (__below ,
__above ) } } } else {let __below = ((noises . n_spaghetti_3d_1 . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [0 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ) ) ;
let __above = {let __below_mask = __branch_input_26 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [9 ] ) ) ;
if __below_mask . all () {((noises . n_spaghetti_3d_1 . get_value_y_simd (x * noises . slots . f64 [5 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [5 ] ) ,
z * noises . slots . f64 [5 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [7 ] ) ) ) } else if ! __below_mask . any () {((noises . n_spaghetti_3d_1 . get_value_y_simd (x * noises . slots . f64 [2 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [2 ] ) ,
z * noises . slots . f64 [2 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [8 ] ) ) ) } else {let __below = ((noises . n_spaghetti_3d_1 . get_value_y_simd (x * noises . slots . f64 [5 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [5 ] ) ,
z * noises . slots . f64 [5 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [7 ] ) ) ) ;
let __above = ((noises . n_spaghetti_3d_1 . get_value_y_simd (x * noises . slots . f64 [2 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [2 ] ) ,
z * noises . slots . f64 [2 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [8 ] ) ) ) ;
__below_mask . select (__below ,
__above ) } } ;
__below_mask . select (__below ,
__above ) } } ;
__below_mask . select (__below ,
__above ) } } } ) . abs () ) . simd_max (({let __branch_input_27 = __cse_25 ;
{let __below_mask = __branch_input_27 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [10 ] ) ) ;
if __below_mask . all () {((noises . n_spaghetti_3d_2 . get_value_y_simd (x * noises . slots . f64 [4 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [4 ] ) ,
z * noises . slots . f64 [4 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [5 ] ) ) ) } else if ! __below_mask . any () {{let __below_mask = __branch_input_27 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) ;
if __below_mask . all () {((noises . n_spaghetti_3d_2 . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [0 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ) ) } else if ! __below_mask . any () {{let __below_mask = __branch_input_27 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [9 ] ) ) ;
if __below_mask . all () {((noises . n_spaghetti_3d_2 . get_value_y_simd (x * noises . slots . f64 [5 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [5 ] ) ,
z * noises . slots . f64 [5 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [7 ] ) ) ) } else if ! __below_mask . any () {((noises . n_spaghetti_3d_2 . get_value_y_simd (x * noises . slots . f64 [2 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [2 ] ) ,
z * noises . slots . f64 [2 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [8 ] ) ) ) } else {let __below = ((noises . n_spaghetti_3d_2 . get_value_y_simd (x * noises . slots . f64 [5 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [5 ] ) ,
z * noises . slots . f64 [5 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [7 ] ) ) ) ;
let __above = ((noises . n_spaghetti_3d_2 . get_value_y_simd (x * noises . slots . f64 [2 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [2 ] ) ,
z * noises . slots . f64 [2 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [8 ] ) ) ) ;
__below_mask . select (__below ,
__above ) } } } else {let __below = ((noises . n_spaghetti_3d_2 . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [0 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ) ) ;
let __above = {let __below_mask = __branch_input_27 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [9 ] ) ) ;
if __below_mask . all () {((noises . n_spaghetti_3d_2 . get_value_y_simd (x * noises . slots . f64 [5 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [5 ] ) ,
z * noises . slots . f64 [5 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [7 ] ) ) ) } else if ! __below_mask . any () {((noises . n_spaghetti_3d_2 . get_value_y_simd (x * noises . slots . f64 [2 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [2 ] ) ,
z * noises . slots . f64 [2 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [8 ] ) ) ) } else {let __below = ((noises . n_spaghetti_3d_2 . get_value_y_simd (x * noises . slots . f64 [5 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [5 ] ) ,
z * noises . slots . f64 [5 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [7 ] ) ) ) ;
let __above = ((noises . n_spaghetti_3d_2 . get_value_y_simd (x * noises . slots . f64 [2 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [2 ] ) ,
z * noises . slots . f64 [2 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [8 ] ) ) ) ;
__below_mask . select (__below ,
__above ) } } ;
__below_mask . select (__below ,
__above ) } } } else {let __below = ((noises . n_spaghetti_3d_2 . get_value_y_simd (x * noises . slots . f64 [4 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [4 ] ) ,
z * noises . slots . f64 [4 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [5 ] ) ) ) ;
let __above = {let __below_mask = __branch_input_27 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) ;
if __below_mask . all () {((noises . n_spaghetti_3d_2 . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [0 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ) ) } else if ! __below_mask . any () {{let __below_mask = __branch_input_27 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [9 ] ) ) ;
if __below_mask . all () {((noises . n_spaghetti_3d_2 . get_value_y_simd (x * noises . slots . f64 [5 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [5 ] ) ,
z * noises . slots . f64 [5 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [7 ] ) ) ) } else if ! __below_mask . any () {((noises . n_spaghetti_3d_2 . get_value_y_simd (x * noises . slots . f64 [2 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [2 ] ) ,
z * noises . slots . f64 [2 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [8 ] ) ) ) } else {let __below = ((noises . n_spaghetti_3d_2 . get_value_y_simd (x * noises . slots . f64 [5 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [5 ] ) ,
z * noises . slots . f64 [5 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [7 ] ) ) ) ;
let __above = ((noises . n_spaghetti_3d_2 . get_value_y_simd (x * noises . slots . f64 [2 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [2 ] ) ,
z * noises . slots . f64 [2 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [8 ] ) ) ) ;
__below_mask . select (__below ,
__above ) } } } else {let __below = ((noises . n_spaghetti_3d_2 . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [0 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ) ) ;
let __above = {let __below_mask = __branch_input_27 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [9 ] ) ) ;
if __below_mask . all () {((noises . n_spaghetti_3d_2 . get_value_y_simd (x * noises . slots . f64 [5 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [5 ] ) ,
z * noises . slots . f64 [5 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [7 ] ) ) ) } else if ! __below_mask . any () {((noises . n_spaghetti_3d_2 . get_value_y_simd (x * noises . slots . f64 [2 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [2 ] ) ,
z * noises . slots . f64 [2 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [8 ] ) ) ) } else {let __below = ((noises . n_spaghetti_3d_2 . get_value_y_simd (x * noises . slots . f64 [5 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [5 ] ) ,
z * noises . slots . f64 [5 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [7 ] ) ) ) ;
let __above = ((noises . n_spaghetti_3d_2 . get_value_y_simd (x * noises . slots . f64 [2 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [2 ] ) ,
z * noises . slots . f64 [2 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [8 ] ) ) ) ;
__below_mask . select (__below ,
__above ) } } ;
__below_mask . select (__below ,
__above ) } } ;
__below_mask . select (__below ,
__above ) } } } ) . abs () ) } ) + (((((noises . n_spaghetti_3d_thickness . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [0 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [11 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [12 ] ) ) ) ) ) ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ) ) ) ) } # [inline ] fn compute_y_simd < const N : usize > (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
ys : Simd < f64 ,
N > ,
z : f64 ) -> Simd < f32 ,
N > {{let __coordinate = ys . cast :: < i32 > () . simd_max (Simd :: splat (noises . slots . i32 [2 ] ) ) . simd_min (Simd :: splat (noises . slots . i32 [3 ] ) ) - Simd :: splat (noises . slots . i32 [2 ] ) ;
Simd :: < f32 ,
N > :: splat (noises . slots . f32 [14 ] ) + __coordinate . cast :: < f32 > () * Simd :: < f32 ,
N > :: splat ((noises . slots . f32 [15 ] - noises . slots . f32 [14 ] ) / (noises . slots . i32 [3 ] - noises . slots . i32 [2 ] ) as f32 ) } } # [inline ] fn compute_overworld__caves__noodle_simd < const N : usize > (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
ys : Simd < f64 ,
N > ,
z : f64 ) -> Simd < f32 ,
N > {{let __branch_input_29 = {let __branch_input_28 = compute_y_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_28 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [17 ] ) ) & __branch_input_28 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [18 ] ) ) ;
if __in_mask . all () {noises . n_noodle . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [0 ] ) ,
z * noises . slots . f64 [0 ] ,
) } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) } else {let __ir = noises . n_noodle . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [0 ] ) ,
z * noises . slots . f64 [0 ] ,
) ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ;
__in_mask . select (__ir ,
__or ) } } ;
let __in_mask = __branch_input_29 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ) & __branch_input_29 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) ;
if __in_mask . all () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [19 ] ) } else if ! __in_mask . any () {{let __cse_30 = compute_y_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
(({let __branch_input_31 = __cse_30 ;
let __in_mask = __branch_input_31 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [17 ] ) ) & __branch_input_31 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [18 ] ) ) ;
if __in_mask . all () {((((noises . n_noodle_thickness . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [0 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [20 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [21 ] ) ) ) } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) } else {let __ir = ((((noises . n_noodle_thickness . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [0 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [20 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [21 ] ) ) ) ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ;
__in_mask . select (__ir ,
__or ) } } ) + ((((({let __branch_input_32 = __cse_30 ;
let __in_mask = __branch_input_32 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [17 ] ) ) & __branch_input_32 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [18 ] ) ) ;
if __in_mask . all () {noises . n_noodle_ridge_a . get_value_y_simd (x * noises . slots . f64 [6 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [6 ] ) ,
z * noises . slots . f64 [6 ] ,
) } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) } else {let __ir = noises . n_noodle_ridge_a . get_value_y_simd (x * noises . slots . f64 [6 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [6 ] ) ,
z * noises . slots . f64 [6 ] ,
) ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ;
__in_mask . select (__ir ,
__or ) } } ) . abs () ) . simd_max (({let __branch_input_33 = __cse_30 ;
let __in_mask = __branch_input_33 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [17 ] ) ) & __branch_input_33 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [18 ] ) ) ;
if __in_mask . all () {noises . n_noodle_ridge_b . get_value_y_simd (x * noises . slots . f64 [6 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [6 ] ) ,
z * noises . slots . f64 [6 ] ,
) } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) } else {let __ir = noises . n_noodle_ridge_b . get_value_y_simd (x * noises . slots . f64 [6 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [6 ] ) ,
z * noises . slots . f64 [6 ] ,
) ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ;
__in_mask . select (__ir ,
__or ) } } ) . abs () ) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [7 ] ) ) ) ) ) } } else {let __ir = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [19 ] ) ;
let __or = {let __cse_30 = compute_y_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
(({let __branch_input_31 = __cse_30 ;
let __in_mask = __branch_input_31 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [17 ] ) ) & __branch_input_31 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [18 ] ) ) ;
if __in_mask . all () {((((noises . n_noodle_thickness . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [0 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [20 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [21 ] ) ) ) } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) } else {let __ir = ((((noises . n_noodle_thickness . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [0 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [20 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [21 ] ) ) ) ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ;
__in_mask . select (__ir ,
__or ) } } ) + ((((({let __branch_input_32 = __cse_30 ;
let __in_mask = __branch_input_32 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [17 ] ) ) & __branch_input_32 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [18 ] ) ) ;
if __in_mask . all () {noises . n_noodle_ridge_a . get_value_y_simd (x * noises . slots . f64 [6 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [6 ] ) ,
z * noises . slots . f64 [6 ] ,
) } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) } else {let __ir = noises . n_noodle_ridge_a . get_value_y_simd (x * noises . slots . f64 [6 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [6 ] ) ,
z * noises . slots . f64 [6 ] ,
) ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ;
__in_mask . select (__ir ,
__or ) } } ) . abs () ) . simd_max (({let __branch_input_33 = __cse_30 ;
let __in_mask = __branch_input_33 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [17 ] ) ) & __branch_input_33 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [18 ] ) ) ;
if __in_mask . all () {noises . n_noodle_ridge_b . get_value_y_simd (x * noises . slots . f64 [6 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [6 ] ) ,
z * noises . slots . f64 [6 ] ,
) } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) } else {let __ir = noises . n_noodle_ridge_b . get_value_y_simd (x * noises . slots . f64 [6 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [6 ] ) ,
z * noises . slots . f64 [6 ] ,
) ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ;
__in_mask . select (__ir ,
__or ) } } ) . abs () ) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [7 ] ) ) ) ) ) } ;
__in_mask . select (__ir ,
__or ) } } } # [inline ] fn compute_overworld__caves__pillars_simd < const N : usize > (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
ys : Simd < f64 ,
N > ,
z : f64 ) -> Simd < f32 ,
N > {((((((noises . n_pillar . get_value_y_simd (x * noises . slots . f64 [7 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [8 ] ) ,
z * noises . slots . f64 [7 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [8 ] ) ) ) ) + (((((noises . n_pillar_rareness . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [0 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ) ) ) ) ) * ({let __v = ((((noises . n_pillar_thickness . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [0 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [22 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [22 ] ) ) ) ;
__v * __v * __v } ) ) } # [inline ] fn compute_overworld__caves__spaghetti_2d_thickness_modulator_simd < const N : usize > (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
ys : Simd < f64 ,
N > ,
z : f64 ) -> Simd < f32 ,
N > {((((noises . n_spaghetti_2d_thickness . get_value_y_simd (x * noises . slots . f64 [3 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [0 ] ) ,
z * noises . slots . f64 [3 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [23 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [24 ] ) ) ) } # [inline ] fn compute_overworld__caves__spaghetti_2d_simd < const N : usize > (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
ys : Simd < f64 ,
N > ,
z : f64 ) -> Simd < f32 ,
N > {({let __cse_34 = compute_overworld__caves__spaghetti_2d_thickness_modulator_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
(((({let __branch_input_35 = noises . n_spaghetti_2d_modulator . get_value_y_simd (x * noises . slots . f64 [3 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [0 ] ) ,
z * noises . slots . f64 [3 ] ,
) ;
{let __below_mask = __branch_input_35 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [26 ] ) ) ;
if __below_mask . all () {((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [3 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [3 ] ) ,
z * noises . slots . f64 [3 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [9 ] ) ) ) } else if ! __below_mask . any () {{let __below_mask = __branch_input_35 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [10 ] ) ) ;
if __below_mask . all () {((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [4 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [4 ] ) ,
z * noises . slots . f64 [4 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [5 ] ) ) ) } else if ! __below_mask . any () {{let __below_mask = __branch_input_35 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [9 ] ) ) ;
if __below_mask . all () {((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [0 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ) ) } else if ! __below_mask . any () {{let __below_mask = __branch_input_35 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [5 ] ) ) ;
if __below_mask . all () {((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [2 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [2 ] ) ,
z * noises . slots . f64 [2 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [8 ] ) ) ) } else if ! __below_mask . any () {((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [9 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [9 ] ) ,
z * noises . slots . f64 [9 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [25 ] ) ) ) } else {let __below = ((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [2 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [2 ] ) ,
z * noises . slots . f64 [2 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [8 ] ) ) ) ;
let __above = ((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [9 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [9 ] ) ,
z * noises . slots . f64 [9 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [25 ] ) ) ) ;
__below_mask . select (__below ,
__above ) } } } else {let __below = ((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [0 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ) ) ;
let __above = {let __below_mask = __branch_input_35 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [5 ] ) ) ;
if __below_mask . all () {((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [2 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [2 ] ) ,
z * noises . slots . f64 [2 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [8 ] ) ) ) } else if ! __below_mask . any () {((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [9 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [9 ] ) ,
z * noises . slots . f64 [9 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [25 ] ) ) ) } else {let __below = ((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [2 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [2 ] ) ,
z * noises . slots . f64 [2 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [8 ] ) ) ) ;
let __above = ((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [9 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [9 ] ) ,
z * noises . slots . f64 [9 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [25 ] ) ) ) ;
__below_mask . select (__below ,
__above ) } } ;
__below_mask . select (__below ,
__above ) } } } else {let __below = ((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [4 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [4 ] ) ,
z * noises . slots . f64 [4 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [5 ] ) ) ) ;
let __above = {let __below_mask = __branch_input_35 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [9 ] ) ) ;
if __below_mask . all () {((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [0 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ) ) } else if ! __below_mask . any () {{let __below_mask = __branch_input_35 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [5 ] ) ) ;
if __below_mask . all () {((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [2 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [2 ] ) ,
z * noises . slots . f64 [2 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [8 ] ) ) ) } else if ! __below_mask . any () {((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [9 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [9 ] ) ,
z * noises . slots . f64 [9 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [25 ] ) ) ) } else {let __below = ((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [2 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [2 ] ) ,
z * noises . slots . f64 [2 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [8 ] ) ) ) ;
let __above = ((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [9 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [9 ] ) ,
z * noises . slots . f64 [9 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [25 ] ) ) ) ;
__below_mask . select (__below ,
__above ) } } } else {let __below = ((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [0 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ) ) ;
let __above = {let __below_mask = __branch_input_35 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [5 ] ) ) ;
if __below_mask . all () {((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [2 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [2 ] ) ,
z * noises . slots . f64 [2 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [8 ] ) ) ) } else if ! __below_mask . any () {((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [9 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [9 ] ) ,
z * noises . slots . f64 [9 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [25 ] ) ) ) } else {let __below = ((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [2 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [2 ] ) ,
z * noises . slots . f64 [2 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [8 ] ) ) ) ;
let __above = ((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [9 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [9 ] ) ,
z * noises . slots . f64 [9 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [25 ] ) ) ) ;
__below_mask . select (__below ,
__above ) } } ;
__below_mask . select (__below ,
__above ) } } ;
__below_mask . select (__below ,
__above ) } } } else {let __below = ((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [3 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [3 ] ) ,
z * noises . slots . f64 [3 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [9 ] ) ) ) ;
let __above = {let __below_mask = __branch_input_35 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [10 ] ) ) ;
if __below_mask . all () {((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [4 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [4 ] ) ,
z * noises . slots . f64 [4 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [5 ] ) ) ) } else if ! __below_mask . any () {{let __below_mask = __branch_input_35 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [9 ] ) ) ;
if __below_mask . all () {((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [0 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ) ) } else if ! __below_mask . any () {{let __below_mask = __branch_input_35 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [5 ] ) ) ;
if __below_mask . all () {((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [2 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [2 ] ) ,
z * noises . slots . f64 [2 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [8 ] ) ) ) } else if ! __below_mask . any () {((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [9 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [9 ] ) ,
z * noises . slots . f64 [9 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [25 ] ) ) ) } else {let __below = ((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [2 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [2 ] ) ,
z * noises . slots . f64 [2 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [8 ] ) ) ) ;
let __above = ((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [9 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [9 ] ) ,
z * noises . slots . f64 [9 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [25 ] ) ) ) ;
__below_mask . select (__below ,
__above ) } } } else {let __below = ((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [0 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ) ) ;
let __above = {let __below_mask = __branch_input_35 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [5 ] ) ) ;
if __below_mask . all () {((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [2 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [2 ] ) ,
z * noises . slots . f64 [2 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [8 ] ) ) ) } else if ! __below_mask . any () {((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [9 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [9 ] ) ,
z * noises . slots . f64 [9 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [25 ] ) ) ) } else {let __below = ((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [2 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [2 ] ) ,
z * noises . slots . f64 [2 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [8 ] ) ) ) ;
let __above = ((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [9 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [9 ] ) ,
z * noises . slots . f64 [9 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [25 ] ) ) ) ;
__below_mask . select (__below ,
__above ) } } ;
__below_mask . select (__below ,
__above ) } } } else {let __below = ((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [4 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [4 ] ) ,
z * noises . slots . f64 [4 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [5 ] ) ) ) ;
let __above = {let __below_mask = __branch_input_35 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [9 ] ) ) ;
if __below_mask . all () {((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [0 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ) ) } else if ! __below_mask . any () {{let __below_mask = __branch_input_35 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [5 ] ) ) ;
if __below_mask . all () {((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [2 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [2 ] ) ,
z * noises . slots . f64 [2 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [8 ] ) ) ) } else if ! __below_mask . any () {((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [9 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [9 ] ) ,
z * noises . slots . f64 [9 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [25 ] ) ) ) } else {let __below = ((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [2 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [2 ] ) ,
z * noises . slots . f64 [2 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [8 ] ) ) ) ;
let __above = ((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [9 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [9 ] ) ,
z * noises . slots . f64 [9 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [25 ] ) ) ) ;
__below_mask . select (__below ,
__above ) } } } else {let __below = ((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [0 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ) ) ;
let __above = {let __below_mask = __branch_input_35 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [5 ] ) ) ;
if __below_mask . all () {((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [2 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [2 ] ) ,
z * noises . slots . f64 [2 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [8 ] ) ) ) } else if ! __below_mask . any () {((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [9 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [9 ] ) ,
z * noises . slots . f64 [9 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [25 ] ) ) ) } else {let __below = ((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [2 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [2 ] ) ,
z * noises . slots . f64 [2 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [8 ] ) ) ) ;
let __above = ((noises . n_spaghetti_2d . get_value_y_simd (x * noises . slots . f64 [9 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [9 ] ) ,
z * noises . slots . f64 [9 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [25 ] ) ) ) ;
__below_mask . select (__below ,
__above ) } } ;
__below_mask . select (__below ,
__above ) } } ;
__below_mask . select (__below ,
__above ) } } ;
__below_mask . select (__below ,
__above ) } } } ) . abs () ) + (((__cse_34 ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [27 ] ) ) ) ) ) ) . simd_max ({let __v = (((((((Simd :: < f32 ,
N > :: splat (cache . inline_noise_1 ) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [28 ] ) ) ) ) + ({let __coordinate = ys . cast :: < i32 > () . simd_max (Simd :: splat (noises . slots . i32 [4 ] ) ) . simd_min (Simd :: splat (noises . slots . i32 [5 ] ) ) - Simd :: splat (noises . slots . i32 [4 ] ) ;
Simd :: < f32 ,
N > :: splat (noises . slots . f32 [28 ] ) + __coordinate . cast :: < f32 > () * Simd :: < f32 ,
N > :: splat ((noises . slots . f32 [29 ] - noises . slots . f32 [28 ] ) / (noises . slots . i32 [5 ] - noises . slots . i32 [4 ] ) as f32 ) } ) ) ) . abs () ) + (__cse_34 ) ) ;
__v * __v * __v } ) } ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ) } # [inline ] fn compute_overworld__depth_simd < const N : usize > (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
ys : Simd < f64 ,
N > ,
z : f64 ) -> Simd < f32 ,
N > {(({let __coordinate = ys . cast :: < i32 > () . simd_max (Simd :: splat (noises . slots . i32 [4 ] ) ) . simd_min (Simd :: splat (noises . slots . i32 [5 ] ) ) - Simd :: splat (noises . slots . i32 [4 ] ) ;
Simd :: < f32 ,
N > :: splat (noises . slots . f32 [7 ] ) + __coordinate . cast :: < f32 > () * Simd :: < f32 ,
N > :: splat ((noises . slots . f32 [112 ] - noises . slots . f32 [7 ] ) / (noises . slots . i32 [5 ] - noises . slots . i32 [4 ] ) as f32 ) } ) + (Simd :: < f32 ,
N > :: splat (cache . df_overworld__offset ) ) ) } # [inline ] fn compute_overworld__sloped_cheese_simd < const N : usize > (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
ys : Simd < f64 ,
N > ,
z : f64 ) -> Simd < f32 ,
N > {(((({let __v = ((((compute_overworld__depth_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) + (((Simd :: < f32 ,
N > :: splat (cache . df_overworld__jaggedness ) ) * ({let __v = Simd :: < f32 ,
N > :: splat (cache . inline_noise_0 ) ;
let __mask = __v . simd_gt (Simd :: < f32 ,
N > :: splat (0.0 ) ) ;
__mask . select (__v ,
__v * Simd :: < f32 ,
N > :: splat (0.5 ) ) } ) ) ) ) ) * (Simd :: < f32 ,
N > :: splat (cache . df_overworld__factor ) ) ) ;
let __mask = __v . simd_gt (Simd :: < f32 ,
N > :: splat (0.0 ) ) ;
__mask . select (__v ,
__v * Simd :: < f32 ,
N > :: splat (0.25 ) ) } ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [140 ] ) ) ) ) + (compute_overworld__base_3d_noise_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) ) } # [inline ] fn compute_overworld__final_density_simd < const N : usize > (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
ys : Simd < f64 ,
N > ,
z : f64 ) -> Simd < f32 ,
N > {((({let __v = (({let __lerp_alpha = {let __coordinate = ys . cast :: < i32 > () . simd_max (Simd :: splat (noises . slots . i32 [4 ] ) ) . simd_min (Simd :: splat (noises . slots . i32 [6 ] ) ) - Simd :: splat (noises . slots . i32 [4 ] ) ;
Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) + __coordinate . cast :: < f32 > () * Simd :: < f32 ,
N > :: splat ((noises . slots . f32 [6 ] - noises . slots . f32 [4 ] ) / (noises . slots . i32 [6 ] - noises . slots . i32 [4 ] ) as f32 ) } ;
let __zero = __lerp_alpha . simd_eq (Simd :: < f32 ,
N > :: splat (0.0 ) ) ;
let __one = __lerp_alpha . simd_eq (Simd :: < f32 ,
N > :: splat (1.0 ) ) ;
if __zero . all () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [141 ] ) } else if __one . all () {{let __lerp_alpha = {let __coordinate = ys . cast :: < i32 > () . simd_max (Simd :: splat (noises . slots . i32 [7 ] ) ) . simd_min (Simd :: splat (noises . slots . i32 [8 ] ) ) - Simd :: splat (noises . slots . i32 [7 ] ) ;
Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) + __coordinate . cast :: < f32 > () * Simd :: < f32 ,
N > :: splat ((noises . slots . f32 [4 ] - noises . slots . f32 [6 ] ) / (noises . slots . i32 [8 ] - noises . slots . i32 [7 ] ) as f32 ) } ;
let __zero = __lerp_alpha . simd_eq (Simd :: < f32 ,
N > :: splat (0.0 ) ) ;
let __one = __lerp_alpha . simd_eq (Simd :: < f32 ,
N > :: splat (1.0 ) ) ;
if __zero . all () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [142 ] ) } else if __one . all () {{let __branch_input_36 = compute_overworld__sloped_cheese_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __cse_37 = compute_overworld__caves__entrances_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_36 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ) & __branch_input_36 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [143 ] ) ) ;
if __in_mask . all () {(__branch_input_36 ) . simd_min (((__cse_37 ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [144 ] ) ) ) ) } else if ! __in_mask . any () {((((((({let __v = noises . n_cave_layer . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [12 ] ) ,
z * noises . slots . f64 [0 ] ,
) ;
__v * __v } ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [140 ] ) ) ) ) + ((((((noises . n_cave_cheese . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [5 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [145 ] ) ) ) ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ) ) + ((((((__branch_input_36 ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [146 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [7 ] ) ) ) ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [9 ] ) ) ) ) ) ) ) . simd_min (__cse_37 ) ) . simd_min (((compute_overworld__caves__spaghetti_2d_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) + (compute_overworld__caves__spaghetti_roughness_function_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) ) ) ) . simd_max ({let __branch_input_38 = compute_overworld__caves__pillars_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_38 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ) & __branch_input_38 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [70 ] ) ) ;
if __in_mask . all () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) } else if ! __in_mask . any () {__branch_input_38 } else {let __ir = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ;
let __or = __branch_input_38 ;
__in_mask . select (__ir ,
__or ) } } ) } else {let __ir = (__branch_input_36 ) . simd_min (((__cse_37 ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [144 ] ) ) ) ) ;
let __or = ((((((({let __v = noises . n_cave_layer . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [12 ] ) ,
z * noises . slots . f64 [0 ] ,
) ;
__v * __v } ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [140 ] ) ) ) ) + ((((((noises . n_cave_cheese . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [5 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [145 ] ) ) ) ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ) ) + ((((((__branch_input_36 ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [146 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [7 ] ) ) ) ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [9 ] ) ) ) ) ) ) ) . simd_min (__cse_37 ) ) . simd_min (((compute_overworld__caves__spaghetti_2d_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) + (compute_overworld__caves__spaghetti_roughness_function_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) ) ) ) . simd_max ({let __branch_input_38 = compute_overworld__caves__pillars_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_38 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ) & __branch_input_38 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [70 ] ) ) ;
if __in_mask . all () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) } else if ! __in_mask . any () {__branch_input_38 } else {let __ir = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ;
let __or = __branch_input_38 ;
__in_mask . select (__ir ,
__or ) } } ) ;
__in_mask . select (__ir ,
__or ) } } } else {let __lerp_first = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [142 ] ) ;
let __lerp_second = {let __branch_input_36 = compute_overworld__sloped_cheese_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __cse_37 = compute_overworld__caves__entrances_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_36 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ) & __branch_input_36 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [143 ] ) ) ;
if __in_mask . all () {(__branch_input_36 ) . simd_min (((__cse_37 ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [144 ] ) ) ) ) } else if ! __in_mask . any () {((((((({let __v = noises . n_cave_layer . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [12 ] ) ,
z * noises . slots . f64 [0 ] ,
) ;
__v * __v } ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [140 ] ) ) ) ) + ((((((noises . n_cave_cheese . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [5 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [145 ] ) ) ) ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ) ) + ((((((__branch_input_36 ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [146 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [7 ] ) ) ) ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [9 ] ) ) ) ) ) ) ) . simd_min (__cse_37 ) ) . simd_min (((compute_overworld__caves__spaghetti_2d_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) + (compute_overworld__caves__spaghetti_roughness_function_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) ) ) ) . simd_max ({let __branch_input_38 = compute_overworld__caves__pillars_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_38 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ) & __branch_input_38 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [70 ] ) ) ;
if __in_mask . all () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) } else if ! __in_mask . any () {__branch_input_38 } else {let __ir = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ;
let __or = __branch_input_38 ;
__in_mask . select (__ir ,
__or ) } } ) } else {let __ir = (__branch_input_36 ) . simd_min (((__cse_37 ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [144 ] ) ) ) ) ;
let __or = ((((((({let __v = noises . n_cave_layer . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [12 ] ) ,
z * noises . slots . f64 [0 ] ,
) ;
__v * __v } ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [140 ] ) ) ) ) + ((((((noises . n_cave_cheese . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [5 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [145 ] ) ) ) ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ) ) + ((((((__branch_input_36 ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [146 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [7 ] ) ) ) ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [9 ] ) ) ) ) ) ) ) . simd_min (__cse_37 ) ) . simd_min (((compute_overworld__caves__spaghetti_2d_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) + (compute_overworld__caves__spaghetti_roughness_function_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) ) ) ) . simd_max ({let __branch_input_38 = compute_overworld__caves__pillars_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_38 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ) & __branch_input_38 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [70 ] ) ) ;
if __in_mask . all () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) } else if ! __in_mask . any () {__branch_input_38 } else {let __ir = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ;
let __or = __branch_input_38 ;
__in_mask . select (__ir ,
__or ) } } ) ;
__in_mask . select (__ir ,
__or ) } } ;
let __lerp_value = __lerp_first + __lerp_alpha * (__lerp_second - __lerp_first ) ;
__zero . select (__lerp_first ,
__one . select (__lerp_second ,
__lerp_value ) ) } } } else {let __lerp_first = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [141 ] ) ;
let __lerp_second = {let __lerp_alpha = {let __coordinate = ys . cast :: < i32 > () . simd_max (Simd :: splat (noises . slots . i32 [7 ] ) ) . simd_min (Simd :: splat (noises . slots . i32 [8 ] ) ) - Simd :: splat (noises . slots . i32 [7 ] ) ;
Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) + __coordinate . cast :: < f32 > () * Simd :: < f32 ,
N > :: splat ((noises . slots . f32 [4 ] - noises . slots . f32 [6 ] ) / (noises . slots . i32 [8 ] - noises . slots . i32 [7 ] ) as f32 ) } ;
let __zero = __lerp_alpha . simd_eq (Simd :: < f32 ,
N > :: splat (0.0 ) ) ;
let __one = __lerp_alpha . simd_eq (Simd :: < f32 ,
N > :: splat (1.0 ) ) ;
if __zero . all () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [142 ] ) } else if __one . all () {{let __branch_input_36 = compute_overworld__sloped_cheese_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __cse_37 = compute_overworld__caves__entrances_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_36 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ) & __branch_input_36 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [143 ] ) ) ;
if __in_mask . all () {(__branch_input_36 ) . simd_min (((__cse_37 ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [144 ] ) ) ) ) } else if ! __in_mask . any () {((((((({let __v = noises . n_cave_layer . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [12 ] ) ,
z * noises . slots . f64 [0 ] ,
) ;
__v * __v } ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [140 ] ) ) ) ) + ((((((noises . n_cave_cheese . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [5 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [145 ] ) ) ) ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ) ) + ((((((__branch_input_36 ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [146 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [7 ] ) ) ) ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [9 ] ) ) ) ) ) ) ) . simd_min (__cse_37 ) ) . simd_min (((compute_overworld__caves__spaghetti_2d_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) + (compute_overworld__caves__spaghetti_roughness_function_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) ) ) ) . simd_max ({let __branch_input_38 = compute_overworld__caves__pillars_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_38 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ) & __branch_input_38 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [70 ] ) ) ;
if __in_mask . all () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) } else if ! __in_mask . any () {__branch_input_38 } else {let __ir = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ;
let __or = __branch_input_38 ;
__in_mask . select (__ir ,
__or ) } } ) } else {let __ir = (__branch_input_36 ) . simd_min (((__cse_37 ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [144 ] ) ) ) ) ;
let __or = ((((((({let __v = noises . n_cave_layer . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [12 ] ) ,
z * noises . slots . f64 [0 ] ,
) ;
__v * __v } ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [140 ] ) ) ) ) + ((((((noises . n_cave_cheese . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [5 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [145 ] ) ) ) ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ) ) + ((((((__branch_input_36 ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [146 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [7 ] ) ) ) ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [9 ] ) ) ) ) ) ) ) . simd_min (__cse_37 ) ) . simd_min (((compute_overworld__caves__spaghetti_2d_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) + (compute_overworld__caves__spaghetti_roughness_function_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) ) ) ) . simd_max ({let __branch_input_38 = compute_overworld__caves__pillars_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_38 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ) & __branch_input_38 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [70 ] ) ) ;
if __in_mask . all () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) } else if ! __in_mask . any () {__branch_input_38 } else {let __ir = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ;
let __or = __branch_input_38 ;
__in_mask . select (__ir ,
__or ) } } ) ;
__in_mask . select (__ir ,
__or ) } } } else {let __lerp_first = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [142 ] ) ;
let __lerp_second = {let __branch_input_36 = compute_overworld__sloped_cheese_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __cse_37 = compute_overworld__caves__entrances_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_36 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ) & __branch_input_36 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [143 ] ) ) ;
if __in_mask . all () {(__branch_input_36 ) . simd_min (((__cse_37 ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [144 ] ) ) ) ) } else if ! __in_mask . any () {((((((({let __v = noises . n_cave_layer . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [12 ] ) ,
z * noises . slots . f64 [0 ] ,
) ;
__v * __v } ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [140 ] ) ) ) ) + ((((((noises . n_cave_cheese . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [5 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [145 ] ) ) ) ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ) ) + ((((((__branch_input_36 ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [146 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [7 ] ) ) ) ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [9 ] ) ) ) ) ) ) ) . simd_min (__cse_37 ) ) . simd_min (((compute_overworld__caves__spaghetti_2d_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) + (compute_overworld__caves__spaghetti_roughness_function_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) ) ) ) . simd_max ({let __branch_input_38 = compute_overworld__caves__pillars_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_38 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ) & __branch_input_38 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [70 ] ) ) ;
if __in_mask . all () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) } else if ! __in_mask . any () {__branch_input_38 } else {let __ir = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ;
let __or = __branch_input_38 ;
__in_mask . select (__ir ,
__or ) } } ) } else {let __ir = (__branch_input_36 ) . simd_min (((__cse_37 ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [144 ] ) ) ) ) ;
let __or = ((((((({let __v = noises . n_cave_layer . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [12 ] ) ,
z * noises . slots . f64 [0 ] ,
) ;
__v * __v } ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [140 ] ) ) ) ) + ((((((noises . n_cave_cheese . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [5 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [145 ] ) ) ) ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ) ) + ((((((__branch_input_36 ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [146 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [7 ] ) ) ) ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [9 ] ) ) ) ) ) ) ) . simd_min (__cse_37 ) ) . simd_min (((compute_overworld__caves__spaghetti_2d_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) + (compute_overworld__caves__spaghetti_roughness_function_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) ) ) ) . simd_max ({let __branch_input_38 = compute_overworld__caves__pillars_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_38 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ) & __branch_input_38 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [70 ] ) ) ;
if __in_mask . all () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) } else if ! __in_mask . any () {__branch_input_38 } else {let __ir = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ;
let __or = __branch_input_38 ;
__in_mask . select (__ir ,
__or ) } } ) ;
__in_mask . select (__ir ,
__or ) } } ;
let __lerp_value = __lerp_first + __lerp_alpha * (__lerp_second - __lerp_first ) ;
__zero . select (__lerp_first ,
__one . select (__lerp_second ,
__lerp_value ) ) } } ;
let __lerp_value = __lerp_first + __lerp_alpha * (__lerp_second - __lerp_first ) ;
__zero . select (__lerp_first ,
__one . select (__lerp_second ,
__lerp_value ) ) } } ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [147 ] ) ) ) ;
let __c = __v . simd_max (Simd :: < f32 ,
N > :: splat (- 1.0 ) ) . simd_min (Simd :: < f32 ,
N > :: splat (1.0 ) ) ;
__c / Simd :: < f32 ,
N > :: splat (2.0 ) - __c * __c * __c / Simd :: < f32 ,
N > :: splat (24.0 ) } ) . simd_min (compute_overworld__caves__noodle_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) ) } # [inline ] fn compute_overworld__ore_vein__toggle_simd < const N : usize > (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
ys : Simd < f64 ,
N > ,
z : f64 ) -> Simd < f32 ,
N > {{let __branch_input_39 = compute_y_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_39 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [148 ] ) ) & __branch_input_39 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [149 ] ) ) ;
if __in_mask . all () {noises . n_ore_veininess . get_value_y_simd (x * noises . slots . f64 [13 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [13 ] ) ,
z * noises . slots . f64 [13 ] ,
) } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) } else {let __ir = noises . n_ore_veininess . get_value_y_simd (x * noises . slots . f64 [13 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [13 ] ) ,
z * noises . slots . f64 [13 ] ,
) ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ;
__in_mask . select (__ir ,
__or ) } } } # [inline ] fn compute_overworld__ore_vein__mask_simd < const N : usize > (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
ys : Simd < f64 ,
N > ,
z : f64 ) -> Simd < f32 ,
N > {{let __branch_input_40 = compute_overworld__ore_vein__toggle_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_40 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [1 ] ) ) & __branch_input_40 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [53 ] ) ) ;
if __in_mask . all () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) } else if ! __in_mask . any () {((Simd :: < f32 ,
N > :: splat (noises . slots . f32 [150 ] ) ) - ({let __cse_41 = compute_y_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
(({let __branch_input_42 = __cse_41 ;
let __in_mask = __branch_input_42 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [148 ] ) ) & __branch_input_42 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [149 ] ) ) ;
if __in_mask . all () {noises . n_ore_vein_a . get_value_y_simd (x * noises . slots . f64 [14 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [14 ] ) ,
z * noises . slots . f64 [14 ] ,
) } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) } else {let __ir = noises . n_ore_vein_a . get_value_y_simd (x * noises . slots . f64 [14 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [14 ] ) ,
z * noises . slots . f64 [14 ] ,
) ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ;
__in_mask . select (__ir ,
__or ) } } ) . abs () ) . simd_max (({let __branch_input_43 = __cse_41 ;
let __in_mask = __branch_input_43 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [148 ] ) ) & __branch_input_43 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [149 ] ) ) ;
if __in_mask . all () {noises . n_ore_vein_b . get_value_y_simd (x * noises . slots . f64 [14 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [14 ] ) ,
z * noises . slots . f64 [14 ] ,
) } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) } else {let __ir = noises . n_ore_vein_b . get_value_y_simd (x * noises . slots . f64 [14 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [14 ] ) ,
z * noises . slots . f64 [14 ] ,
) ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ;
__in_mask . select (__ir ,
__or ) } } ) . abs () ) } ) ) } else {let __ir = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ;
let __or = ((Simd :: < f32 ,
N > :: splat (noises . slots . f32 [150 ] ) ) - ({let __cse_41 = compute_y_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
(({let __branch_input_42 = __cse_41 ;
let __in_mask = __branch_input_42 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [148 ] ) ) & __branch_input_42 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [149 ] ) ) ;
if __in_mask . all () {noises . n_ore_vein_a . get_value_y_simd (x * noises . slots . f64 [14 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [14 ] ) ,
z * noises . slots . f64 [14 ] ,
) } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) } else {let __ir = noises . n_ore_vein_a . get_value_y_simd (x * noises . slots . f64 [14 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [14 ] ) ,
z * noises . slots . f64 [14 ] ,
) ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ;
__in_mask . select (__ir ,
__or ) } } ) . abs () ) . simd_max (({let __branch_input_43 = __cse_41 ;
let __in_mask = __branch_input_43 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [148 ] ) ) & __branch_input_43 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [149 ] ) ) ;
if __in_mask . all () {noises . n_ore_vein_b . get_value_y_simd (x * noises . slots . f64 [14 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [14 ] ) ,
z * noises . slots . f64 [14 ] ,
) } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) } else {let __ir = noises . n_ore_vein_b . get_value_y_simd (x * noises . slots . f64 [14 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [14 ] ) ,
z * noises . slots . f64 [14 ] ,
) ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ;
__in_mask . select (__ir ,
__or ) } } ) . abs () ) } ) ) ;
__in_mask . select (__ir ,
__or ) } } } # [inline ] fn compute_overworld__ore_vein__copper_density_simd < const N : usize > (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
ys : Simd < f64 ,
N > ,
z : f64 ) -> Simd < f32 ,
N > {{let __branch_input_44 = compute_y_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_44 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) & __branch_input_44 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [151 ] ) ) ;
if __in_mask . all () {{let __branch_input_45 = compute_overworld__ore_vein__mask_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_45 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) & __branch_input_45 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [152 ] ) ) ;
if __in_mask . all () {{let __branch_input_46 = ((((compute_overworld__ore_vein__toggle_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) - (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [53 ] ) ) ) ) + (((((({let __sc_a = ((Simd :: < f32 ,
N > :: splat (noises . slots . f32 [151 ] ) ) - (__branch_input_44 ) ) ;
if __sc_a . simd_le (Simd :: < f32 ,
N > :: splat (noises . derived [0 ] ) ) . all () {__sc_a } else {__sc_a . simd_min (((__branch_input_44 ) - (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) ) ) } } ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [153 ] ) ) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [68 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [99 ] ) ) ) ) ) ;
let __in_mask = __branch_input_46 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) & __branch_input_46 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [152 ] ) ) ;
if __in_mask . all () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [60 ] ) } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) } else {let __ir = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [60 ] ) ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ;
__in_mask . select (__ir ,
__or ) } } } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) } else {let __ir = {let __branch_input_46 = ((((compute_overworld__ore_vein__toggle_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) - (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [53 ] ) ) ) ) + (((((({let __sc_a = ((Simd :: < f32 ,
N > :: splat (noises . slots . f32 [151 ] ) ) - (__branch_input_44 ) ) ;
if __sc_a . simd_le (Simd :: < f32 ,
N > :: splat (noises . derived [0 ] ) ) . all () {__sc_a } else {__sc_a . simd_min (((__branch_input_44 ) - (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) ) ) } } ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [153 ] ) ) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [68 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [99 ] ) ) ) ) ) ;
let __in_mask = __branch_input_46 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) & __branch_input_46 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [152 ] ) ) ;
if __in_mask . all () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [60 ] ) } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) } else {let __ir = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [60 ] ) ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ;
__in_mask . select (__ir ,
__or ) } } ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ;
__in_mask . select (__ir ,
__or ) } } } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) } else {let __ir = {let __branch_input_45 = compute_overworld__ore_vein__mask_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_45 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) & __branch_input_45 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [152 ] ) ) ;
if __in_mask . all () {{let __branch_input_46 = ((((compute_overworld__ore_vein__toggle_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) - (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [53 ] ) ) ) ) + (((((({let __sc_a = ((Simd :: < f32 ,
N > :: splat (noises . slots . f32 [151 ] ) ) - (__branch_input_44 ) ) ;
if __sc_a . simd_le (Simd :: < f32 ,
N > :: splat (noises . derived [0 ] ) ) . all () {__sc_a } else {__sc_a . simd_min (((__branch_input_44 ) - (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) ) ) } } ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [153 ] ) ) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [68 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [99 ] ) ) ) ) ) ;
let __in_mask = __branch_input_46 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) & __branch_input_46 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [152 ] ) ) ;
if __in_mask . all () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [60 ] ) } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) } else {let __ir = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [60 ] ) ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ;
__in_mask . select (__ir ,
__or ) } } } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) } else {let __ir = {let __branch_input_46 = ((((compute_overworld__ore_vein__toggle_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) - (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [53 ] ) ) ) ) + (((((({let __sc_a = ((Simd :: < f32 ,
N > :: splat (noises . slots . f32 [151 ] ) ) - (__branch_input_44 ) ) ;
if __sc_a . simd_le (Simd :: < f32 ,
N > :: splat (noises . derived [0 ] ) ) . all () {__sc_a } else {__sc_a . simd_min (((__branch_input_44 ) - (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) ) ) } } ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [153 ] ) ) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [68 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [99 ] ) ) ) ) ) ;
let __in_mask = __branch_input_46 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) & __branch_input_46 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [152 ] ) ) ;
if __in_mask . all () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [60 ] ) } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) } else {let __ir = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [60 ] ) ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ;
__in_mask . select (__ir ,
__or ) } } ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ;
__in_mask . select (__ir ,
__or ) } } ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ;
__in_mask . select (__ir ,
__or ) } } } # [inline ] fn compute_overworld__ore_vein__gap_simd < const N : usize > (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
ys : Simd < f64 ,
N > ,
z : f64 ) -> Simd < f32 ,
N > {((Simd :: < f32 ,
N > :: splat (noises . slots . f32 [49 ] ) ) - (noises . n_ore_gap . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [0 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) ) } # [inline ] fn compute_overworld__ore_vein__iron_density_simd < const N : usize > (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
ys : Simd < f64 ,
N > ,
z : f64 ) -> Simd < f32 ,
N > {{let __branch_input_47 = compute_y_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_47 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [17 ] ) ) & __branch_input_47 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [154 ] ) ) ;
if __in_mask . all () {{let __branch_input_48 = compute_overworld__ore_vein__mask_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_48 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) & __branch_input_48 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [152 ] ) ) ;
if __in_mask . all () {{let __branch_input_49 = (((((- (compute_overworld__ore_vein__toggle_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) ) ) - (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [53 ] ) ) ) ) + (((((({let __sc_a = ((Simd :: < f32 ,
N > :: splat (noises . slots . f32 [154 ] ) ) - (__branch_input_47 ) ) ;
if __sc_a . simd_le (Simd :: < f32 ,
N > :: splat (noises . derived [1 ] ) ) . all () {__sc_a } else {__sc_a . simd_min (((__branch_input_47 ) - (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [17 ] ) ) ) ) } } ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [153 ] ) ) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [68 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [99 ] ) ) ) ) ) ;
let __in_mask = __branch_input_49 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) & __branch_input_49 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [152 ] ) ) ;
if __in_mask . all () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [60 ] ) } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) } else {let __ir = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [60 ] ) ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ;
__in_mask . select (__ir ,
__or ) } } } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) } else {let __ir = {let __branch_input_49 = (((((- (compute_overworld__ore_vein__toggle_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) ) ) - (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [53 ] ) ) ) ) + (((((({let __sc_a = ((Simd :: < f32 ,
N > :: splat (noises . slots . f32 [154 ] ) ) - (__branch_input_47 ) ) ;
if __sc_a . simd_le (Simd :: < f32 ,
N > :: splat (noises . derived [1 ] ) ) . all () {__sc_a } else {__sc_a . simd_min (((__branch_input_47 ) - (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [17 ] ) ) ) ) } } ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [153 ] ) ) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [68 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [99 ] ) ) ) ) ) ;
let __in_mask = __branch_input_49 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) & __branch_input_49 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [152 ] ) ) ;
if __in_mask . all () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [60 ] ) } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) } else {let __ir = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [60 ] ) ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ;
__in_mask . select (__ir ,
__or ) } } ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ;
__in_mask . select (__ir ,
__or ) } } } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) } else {let __ir = {let __branch_input_48 = compute_overworld__ore_vein__mask_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_48 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) & __branch_input_48 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [152 ] ) ) ;
if __in_mask . all () {{let __branch_input_49 = (((((- (compute_overworld__ore_vein__toggle_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) ) ) - (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [53 ] ) ) ) ) + (((((({let __sc_a = ((Simd :: < f32 ,
N > :: splat (noises . slots . f32 [154 ] ) ) - (__branch_input_47 ) ) ;
if __sc_a . simd_le (Simd :: < f32 ,
N > :: splat (noises . derived [1 ] ) ) . all () {__sc_a } else {__sc_a . simd_min (((__branch_input_47 ) - (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [17 ] ) ) ) ) } } ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [153 ] ) ) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [68 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [99 ] ) ) ) ) ) ;
let __in_mask = __branch_input_49 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) & __branch_input_49 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [152 ] ) ) ;
if __in_mask . all () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [60 ] ) } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) } else {let __ir = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [60 ] ) ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ;
__in_mask . select (__ir ,
__or ) } } } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) } else {let __ir = {let __branch_input_49 = (((((- (compute_overworld__ore_vein__toggle_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) ) ) - (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [53 ] ) ) ) ) + (((((({let __sc_a = ((Simd :: < f32 ,
N > :: splat (noises . slots . f32 [154 ] ) ) - (__branch_input_47 ) ) ;
if __sc_a . simd_le (Simd :: < f32 ,
N > :: splat (noises . derived [1 ] ) ) . all () {__sc_a } else {__sc_a . simd_min (((__branch_input_47 ) - (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [17 ] ) ) ) ) } } ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [153 ] ) ) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [68 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [99 ] ) ) ) ) ) ;
let __in_mask = __branch_input_49 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) & __branch_input_49 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [152 ] ) ) ;
if __in_mask . all () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [60 ] ) } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) } else {let __ir = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [60 ] ) ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ;
__in_mask . select (__ir ,
__or ) } } ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ;
__in_mask . select (__ir ,
__or ) } } ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ;
__in_mask . select (__ir ,
__or ) } } } # [inline ] fn compute_overworld__ore_vein__richness_simd < const N : usize > (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
ys : Simd < f64 ,
N > ,
z : f64 ) -> Simd < f32 ,
N > {((((((compute_overworld__ore_vein__toggle_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) . abs () ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [53 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [100 ] ) ) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [49 ] ) ) ) } # [doc = r" Whether any aquifer router needs prepared column values." ] pub const AQUIFER_NEEDS_COLUMN_CACHE : bool = false ;
# [doc = "Noise router entry: `barrier`" ] # [inline ] pub fn router_barrier (noises : & OverworldNoises ,
_cache : & OverworldColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {(noises . n_aquifer_barrier . get_value (x * noises . slots . f64 [0 ] ,
y * noises . slots . f64 [2 ] ,
z * noises . slots . f64 [0 ] ) ) as f32 } # [inline ] fn compute_router_continentalness (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {(cache . df_overworld__continents ) as f32 } # [doc = "Noise router entry: `continentalness`" ] # [inline ] pub fn router_continentalness (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {cache . router_continentalness } # [doc = "Noise router entry: `depth`" ] # [inline ] pub fn router_depth (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {let x = cache . x as f64 ;
let z = cache . z as f64 ;
(compute_overworld__depth (noises ,
cache ,
x ,
y ,
z ) ) as f32 } # [inline ] fn compute_router_erosion (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {(cache . df_overworld__erosion ) as f32 } # [doc = "Noise router entry: `erosion`" ] # [inline ] pub fn router_erosion (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {cache . router_erosion } # [doc = "Noise router entry: `final_density`" ] # [inline ] pub fn router_final_density (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {let x = cache . x as f64 ;
let z = cache . z as f64 ;
(compute_overworld__final_density (noises ,
cache ,
x ,
y ,
z ) ) as f32 } # [doc = "Noise router entry: `fluid_level_floodedness`" ] # [inline ] pub fn router_fluid_level_floodedness (noises : & OverworldNoises ,
_cache : & OverworldColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {(noises . n_aquifer_fluid_level_floodedness . get_value (x * noises . slots . f64 [0 ] ,
y * noises . slots . f64 [16 ] ,
z * noises . slots . f64 [0 ] ) ) as f32 } # [doc = "Noise router entry: `fluid_level_spread`" ] # [inline ] pub fn router_fluid_level_spread (noises : & OverworldNoises ,
_cache : & OverworldColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {(noises . n_aquifer_fluid_level_spread . get_value (x * noises . slots . f64 [0 ] ,
y * noises . slots . f64 [17 ] ,
z * noises . slots . f64 [0 ] ) ) as f32 } # [doc = "Noise router entry: `lava`" ] # [inline ] pub fn router_lava (noises : & OverworldNoises ,
_cache : & OverworldColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {(noises . n_aquifer_lava . get_value (x * noises . slots . f64 [0 ] ,
y * noises . slots . f64 [0 ] ,
z * noises . slots . f64 [0 ] ) ) as f32 } # [doc = "Noise router entry: `material_ore_vein_0_density`" ] # [inline ] pub fn router_material_ore_vein_0_density (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {let x = cache . x as f64 ;
let z = cache . z as f64 ;
(compute_overworld__ore_vein__copper_density (noises ,
cache ,
x ,
y ,
z ) ) as f32 } # [doc = "Noise router entry: `material_ore_vein_0_filler_gap`" ] # [inline ] pub fn router_material_ore_vein_0_filler_gap (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {let x = cache . x as f64 ;
let z = cache . z as f64 ;
(compute_overworld__ore_vein__gap (noises ,
cache ,
x ,
y ,
z ) ) as f32 } # [doc = "Noise router entry: `material_ore_vein_0_richness`" ] # [inline ] pub fn router_material_ore_vein_0_richness (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {let x = cache . x as f64 ;
let z = cache . z as f64 ;
(compute_overworld__ore_vein__richness (noises ,
cache ,
x ,
y ,
z ) ) as f32 } # [doc = "Noise router entry: `material_ore_vein_1_density`" ] # [inline ] pub fn router_material_ore_vein_1_density (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {let x = cache . x as f64 ;
let z = cache . z as f64 ;
(compute_overworld__ore_vein__iron_density (noises ,
cache ,
x ,
y ,
z ) ) as f32 } # [doc = "Noise router entry: `material_ore_vein_1_filler_gap`" ] # [inline ] pub fn router_material_ore_vein_1_filler_gap (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {let x = cache . x as f64 ;
let z = cache . z as f64 ;
(compute_overworld__ore_vein__gap (noises ,
cache ,
x ,
y ,
z ) ) as f32 } # [doc = "Noise router entry: `material_ore_vein_1_richness`" ] # [inline ] pub fn router_material_ore_vein_1_richness (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {let x = cache . x as f64 ;
let z = cache . z as f64 ;
(compute_overworld__ore_vein__richness (noises ,
cache ,
x ,
y ,
z ) ) as f32 } # [inline ] fn compute_router_preliminary_surface_level (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {(cache . df_overworld__preliminary_surface_level ) as f32 } # [doc = "Noise router entry: `preliminary_surface_level`" ] # [inline ] pub fn router_preliminary_surface_level (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {cache . router_preliminary_surface_level } # [inline ] fn compute_router_ridges (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {(cache . df_overworld__ridges ) as f32 } # [doc = "Noise router entry: `ridges`" ] # [inline ] pub fn router_ridges (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {cache . router_ridges } # [inline ] fn compute_router_temperature (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {(cache . df_overworld__temperature ) as f32 } # [doc = "Noise router entry: `temperature`" ] # [inline ] pub fn router_temperature (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {cache . router_temperature } # [inline ] fn compute_router_vegetation (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
z : f64 ) -> f32 {(cache . df_overworld__vegetation ) as f32 } # [doc = "Noise router entry: `vegetation`" ] # [inline ] pub fn router_vegetation (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {cache . router_vegetation } # [doc = r" Total number of independently interpolated channels across all" ] # [doc = r" router entries (final_density + vein_toggle + vein_ridged)." ] pub const INTERPOLATED_COUNT : usize = 15 ;
# [doc = r" Whether vein functions have interpolation channels." ] pub const VEIN_INTERP_ENABLED : bool = false ;
# [doc = r" Channels that, when `<= 0` at a block, prove its combined final" ] # [doc = r" density is not positive. Check actual interpolated block values." ] pub const FINAL_DENSITY_NONPOSITIVE_CHANNELS : Option < & [usize ] > = Some (& [0 ] ) ;
# [doc = r" Evaluate the inner functions of all `Interpolated` markers at a cell corner." ] # [doc = r"" ] # [doc = r" `out` must have length `INTERPOLATED_COUNT`." ] # [expect (unused_variables ,
reason = "generated function has a fixed signature; blended_noise_value is unused in dimensions without blended noise" ) ] pub fn fill_cell_corner_densities (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : i32 ,
y : i32 ,
z : i32 ,
blended_noise_value : f32 ,
out : & mut [f32 ] ,
) {let x = cache . x as f64 ;
let z = cache . z as f64 ;
let y = y as f64 ;
out [0 ] = ((((({let __lerp_alpha = ({let __coordinate = (y as i32 ) . clamp (noises . slots . i32 [4 ] ,
noises . slots . i32 [6 ] ) - noises . slots . i32 [4 ] ;
noises . slots . f32 [4 ] + __coordinate as f32 * ((noises . slots . f32 [6 ] - noises . slots . f32 [4 ] ) / (noises . slots . i32 [6 ] - noises . slots . i32 [4 ] ) as f32 ) } ) as f32 ;
if __lerp_alpha == 0.0 {(noises . slots . f32 [141 ] ) as f32 } else if __lerp_alpha == 1.0 {({let __lerp_alpha = ({let __coordinate = (y as i32 ) . clamp (noises . slots . i32 [7 ] ,
noises . slots . i32 [8 ] ) - noises . slots . i32 [7 ] ;
noises . slots . f32 [6 ] + __coordinate as f32 * ((noises . slots . f32 [4 ] - noises . slots . f32 [6 ] ) / (noises . slots . i32 [8 ] - noises . slots . i32 [7 ] ) as f32 ) } ) as f32 ;
if __lerp_alpha == 0.0 {(noises . slots . f32 [142 ] ) as f32 } else if __lerp_alpha == 1.0 {({let __branch_input_50 = ((((((((({let v = (((((((compute_overworld__depth (noises ,
cache ,
x ,
y ,
z ) ) as f32 ) + ((((((cache . df_overworld__jaggedness ) as f32 ) * (({let v = cache . inline_noise_0 ;
if v > 0.0 {v } else {v * 0.5 } } ) as f32 ) ) ) as f32 ) as f32 ) ) ) as f32 ) * ((cache . df_overworld__factor ) as f32 ) ) ) as f32 ;
if v > 0.0 {v } else {v * 0.25 } } ) as f32 ) * ((noises . slots . f32 [140 ] ) as f32 ) ) ) as f32 ) + (((blended_noise_value as f32 ) as f32 ) as f32 ) ) ) as f32 ) as f32 ) as f32 ;
let __cse_51 = (compute_overworld__caves__entrances (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_50 >= noises . slots . f32 [16 ] && __branch_input_50 < noises . slots . f32 [143 ] {({let __sc_a = __branch_input_50 ;
let __sc_b = (((__cse_51 ) * ((noises . slots . f32 [144 ] ) as f32 ) ) ) as f32 ;
if __sc_a < __sc_b {__sc_a } else {__sc_b } } ) as f32 } else {({let __sc_a = ({let __sc_a = ({let __sc_a = ((((((({let v = (noises . n_cave_layer . get_value (x * noises . slots . f64 [0 ] ,
y * noises . slots . f64 [12 ] ,
z * noises . slots . f64 [0 ] ) ) as f32 ;
v * v } ) as f32 ) * ((noises . slots . f32 [140 ] ) as f32 ) ) ) as f32 ) + ((((((((((noises . n_cave_cheese . get_value (x * noises . slots . f64 [0 ] ,
y * noises . slots . f64 [5 ] ,
z * noises . slots . f64 [0 ] ) ) as f32 ) + ((noises . slots . f32 [145 ] ) as f32 ) ) ) as f32 ) . clamp (noises . slots . f32 [13 ] ,
noises . slots . f32 [6 ] ) ) as f32 ) + (((((((((__branch_input_50 ) * ((noises . slots . f32 [146 ] ) as f32 ) ) ) as f32 ) + ((noises . slots . f32 [7 ] ) as f32 ) ) ) as f32 ) . clamp (noises . slots . f32 [4 ] ,
noises . slots . f32 [9 ] ) ) as f32 ) ) ) as f32 ) ) ) as f32 ;
let __sc_b = __cse_51 ;
if __sc_a < __sc_b {__sc_a } else {__sc_b } } ) as f32 ;
let __sc_b = ((((compute_overworld__caves__spaghetti_2d (noises ,
cache ,
x ,
y ,
z ) ) as f32 ) + ((compute_overworld__caves__spaghetti_roughness_function (noises ,
cache ,
x ,
y ,
z ) ) as f32 ) ) ) as f32 ;
if __sc_a < __sc_b {__sc_a } else {__sc_b } } ) as f32 ;
let __sc_b = ({let __branch_input_52 = (compute_overworld__caves__pillars (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_52 >= noises . slots . f32 [16 ] && __branch_input_52 < noises . slots . f32 [70 ] {(noises . slots . f32 [16 ] ) as f32 } else {__branch_input_52 } } ) as f32 ;
if __sc_a > __sc_b {__sc_a } else {__sc_b } } ) as f32 } } ) as f32 } else {let __lerp_first = (noises . slots . f32 [142 ] ) as f32 ;
__lerp_first + __lerp_alpha * ((({let __branch_input_50 = ((((((((({let v = (((((((compute_overworld__depth (noises ,
cache ,
x ,
y ,
z ) ) as f32 ) + ((((((cache . df_overworld__jaggedness ) as f32 ) * (({let v = cache . inline_noise_0 ;
if v > 0.0 {v } else {v * 0.5 } } ) as f32 ) ) ) as f32 ) as f32 ) ) ) as f32 ) * ((cache . df_overworld__factor ) as f32 ) ) ) as f32 ;
if v > 0.0 {v } else {v * 0.25 } } ) as f32 ) * ((noises . slots . f32 [140 ] ) as f32 ) ) ) as f32 ) + (((blended_noise_value as f32 ) as f32 ) as f32 ) ) ) as f32 ) as f32 ) as f32 ;
let __cse_51 = (compute_overworld__caves__entrances (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_50 >= noises . slots . f32 [16 ] && __branch_input_50 < noises . slots . f32 [143 ] {({let __sc_a = __branch_input_50 ;
let __sc_b = (((__cse_51 ) * ((noises . slots . f32 [144 ] ) as f32 ) ) ) as f32 ;
if __sc_a < __sc_b {__sc_a } else {__sc_b } } ) as f32 } else {({let __sc_a = ({let __sc_a = ({let __sc_a = ((((((({let v = (noises . n_cave_layer . get_value (x * noises . slots . f64 [0 ] ,
y * noises . slots . f64 [12 ] ,
z * noises . slots . f64 [0 ] ) ) as f32 ;
v * v } ) as f32 ) * ((noises . slots . f32 [140 ] ) as f32 ) ) ) as f32 ) + ((((((((((noises . n_cave_cheese . get_value (x * noises . slots . f64 [0 ] ,
y * noises . slots . f64 [5 ] ,
z * noises . slots . f64 [0 ] ) ) as f32 ) + ((noises . slots . f32 [145 ] ) as f32 ) ) ) as f32 ) . clamp (noises . slots . f32 [13 ] ,
noises . slots . f32 [6 ] ) ) as f32 ) + (((((((((__branch_input_50 ) * ((noises . slots . f32 [146 ] ) as f32 ) ) ) as f32 ) + ((noises . slots . f32 [7 ] ) as f32 ) ) ) as f32 ) . clamp (noises . slots . f32 [4 ] ,
noises . slots . f32 [9 ] ) ) as f32 ) ) ) as f32 ) ) ) as f32 ;
let __sc_b = __cse_51 ;
if __sc_a < __sc_b {__sc_a } else {__sc_b } } ) as f32 ;
let __sc_b = ((((compute_overworld__caves__spaghetti_2d (noises ,
cache ,
x ,
y ,
z ) ) as f32 ) + ((compute_overworld__caves__spaghetti_roughness_function (noises ,
cache ,
x ,
y ,
z ) ) as f32 ) ) ) as f32 ;
if __sc_a < __sc_b {__sc_a } else {__sc_b } } ) as f32 ;
let __sc_b = ({let __branch_input_52 = (compute_overworld__caves__pillars (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_52 >= noises . slots . f32 [16 ] && __branch_input_52 < noises . slots . f32 [70 ] {(noises . slots . f32 [16 ] ) as f32 } else {__branch_input_52 } } ) as f32 ;
if __sc_a > __sc_b {__sc_a } else {__sc_b } } ) as f32 } } ) as f32 ) - __lerp_first ) } } ) as f32 } else {let __lerp_first = (noises . slots . f32 [141 ] ) as f32 ;
__lerp_first + __lerp_alpha * ((({let __lerp_alpha = ({let __coordinate = (y as i32 ) . clamp (noises . slots . i32 [7 ] ,
noises . slots . i32 [8 ] ) - noises . slots . i32 [7 ] ;
noises . slots . f32 [6 ] + __coordinate as f32 * ((noises . slots . f32 [4 ] - noises . slots . f32 [6 ] ) / (noises . slots . i32 [8 ] - noises . slots . i32 [7 ] ) as f32 ) } ) as f32 ;
if __lerp_alpha == 0.0 {(noises . slots . f32 [142 ] ) as f32 } else if __lerp_alpha == 1.0 {({let __branch_input_50 = ((((((((({let v = (((((((compute_overworld__depth (noises ,
cache ,
x ,
y ,
z ) ) as f32 ) + ((((((cache . df_overworld__jaggedness ) as f32 ) * (({let v = cache . inline_noise_0 ;
if v > 0.0 {v } else {v * 0.5 } } ) as f32 ) ) ) as f32 ) as f32 ) ) ) as f32 ) * ((cache . df_overworld__factor ) as f32 ) ) ) as f32 ;
if v > 0.0 {v } else {v * 0.25 } } ) as f32 ) * ((noises . slots . f32 [140 ] ) as f32 ) ) ) as f32 ) + (((blended_noise_value as f32 ) as f32 ) as f32 ) ) ) as f32 ) as f32 ) as f32 ;
let __cse_51 = (compute_overworld__caves__entrances (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_50 >= noises . slots . f32 [16 ] && __branch_input_50 < noises . slots . f32 [143 ] {({let __sc_a = __branch_input_50 ;
let __sc_b = (((__cse_51 ) * ((noises . slots . f32 [144 ] ) as f32 ) ) ) as f32 ;
if __sc_a < __sc_b {__sc_a } else {__sc_b } } ) as f32 } else {({let __sc_a = ({let __sc_a = ({let __sc_a = ((((((({let v = (noises . n_cave_layer . get_value (x * noises . slots . f64 [0 ] ,
y * noises . slots . f64 [12 ] ,
z * noises . slots . f64 [0 ] ) ) as f32 ;
v * v } ) as f32 ) * ((noises . slots . f32 [140 ] ) as f32 ) ) ) as f32 ) + ((((((((((noises . n_cave_cheese . get_value (x * noises . slots . f64 [0 ] ,
y * noises . slots . f64 [5 ] ,
z * noises . slots . f64 [0 ] ) ) as f32 ) + ((noises . slots . f32 [145 ] ) as f32 ) ) ) as f32 ) . clamp (noises . slots . f32 [13 ] ,
noises . slots . f32 [6 ] ) ) as f32 ) + (((((((((__branch_input_50 ) * ((noises . slots . f32 [146 ] ) as f32 ) ) ) as f32 ) + ((noises . slots . f32 [7 ] ) as f32 ) ) ) as f32 ) . clamp (noises . slots . f32 [4 ] ,
noises . slots . f32 [9 ] ) ) as f32 ) ) ) as f32 ) ) ) as f32 ;
let __sc_b = __cse_51 ;
if __sc_a < __sc_b {__sc_a } else {__sc_b } } ) as f32 ;
let __sc_b = ((((compute_overworld__caves__spaghetti_2d (noises ,
cache ,
x ,
y ,
z ) ) as f32 ) + ((compute_overworld__caves__spaghetti_roughness_function (noises ,
cache ,
x ,
y ,
z ) ) as f32 ) ) ) as f32 ;
if __sc_a < __sc_b {__sc_a } else {__sc_b } } ) as f32 ;
let __sc_b = ({let __branch_input_52 = (compute_overworld__caves__pillars (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_52 >= noises . slots . f32 [16 ] && __branch_input_52 < noises . slots . f32 [70 ] {(noises . slots . f32 [16 ] ) as f32 } else {__branch_input_52 } } ) as f32 ;
if __sc_a > __sc_b {__sc_a } else {__sc_b } } ) as f32 } } ) as f32 } else {let __lerp_first = (noises . slots . f32 [142 ] ) as f32 ;
__lerp_first + __lerp_alpha * ((({let __branch_input_50 = ((((((((({let v = (((((((compute_overworld__depth (noises ,
cache ,
x ,
y ,
z ) ) as f32 ) + ((((((cache . df_overworld__jaggedness ) as f32 ) * (({let v = cache . inline_noise_0 ;
if v > 0.0 {v } else {v * 0.5 } } ) as f32 ) ) ) as f32 ) as f32 ) ) ) as f32 ) * ((cache . df_overworld__factor ) as f32 ) ) ) as f32 ;
if v > 0.0 {v } else {v * 0.25 } } ) as f32 ) * ((noises . slots . f32 [140 ] ) as f32 ) ) ) as f32 ) + (((blended_noise_value as f32 ) as f32 ) as f32 ) ) ) as f32 ) as f32 ) as f32 ;
let __cse_51 = (compute_overworld__caves__entrances (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_50 >= noises . slots . f32 [16 ] && __branch_input_50 < noises . slots . f32 [143 ] {({let __sc_a = __branch_input_50 ;
let __sc_b = (((__cse_51 ) * ((noises . slots . f32 [144 ] ) as f32 ) ) ) as f32 ;
if __sc_a < __sc_b {__sc_a } else {__sc_b } } ) as f32 } else {({let __sc_a = ({let __sc_a = ({let __sc_a = ((((((({let v = (noises . n_cave_layer . get_value (x * noises . slots . f64 [0 ] ,
y * noises . slots . f64 [12 ] ,
z * noises . slots . f64 [0 ] ) ) as f32 ;
v * v } ) as f32 ) * ((noises . slots . f32 [140 ] ) as f32 ) ) ) as f32 ) + ((((((((((noises . n_cave_cheese . get_value (x * noises . slots . f64 [0 ] ,
y * noises . slots . f64 [5 ] ,
z * noises . slots . f64 [0 ] ) ) as f32 ) + ((noises . slots . f32 [145 ] ) as f32 ) ) ) as f32 ) . clamp (noises . slots . f32 [13 ] ,
noises . slots . f32 [6 ] ) ) as f32 ) + (((((((((__branch_input_50 ) * ((noises . slots . f32 [146 ] ) as f32 ) ) ) as f32 ) + ((noises . slots . f32 [7 ] ) as f32 ) ) ) as f32 ) . clamp (noises . slots . f32 [4 ] ,
noises . slots . f32 [9 ] ) ) as f32 ) ) ) as f32 ) ) ) as f32 ;
let __sc_b = __cse_51 ;
if __sc_a < __sc_b {__sc_a } else {__sc_b } } ) as f32 ;
let __sc_b = ((((compute_overworld__caves__spaghetti_2d (noises ,
cache ,
x ,
y ,
z ) ) as f32 ) + ((compute_overworld__caves__spaghetti_roughness_function (noises ,
cache ,
x ,
y ,
z ) ) as f32 ) ) ) as f32 ;
if __sc_a < __sc_b {__sc_a } else {__sc_b } } ) as f32 ;
let __sc_b = ({let __branch_input_52 = (compute_overworld__caves__pillars (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_52 >= noises . slots . f32 [16 ] && __branch_input_52 < noises . slots . f32 [70 ] {(noises . slots . f32 [16 ] ) as f32 } else {__branch_input_52 } } ) as f32 ;
if __sc_a > __sc_b {__sc_a } else {__sc_b } } ) as f32 } } ) as f32 ) - __lerp_first ) } } ) as f32 ) - __lerp_first ) } } ) as f32 ) as f32 ) * ((noises . slots . f32 [147 ] ) as f32 ) ) ) as f32 ;
out [1 ] = ({let __branch_input_53 = (compute_y (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_53 >= noises . slots . f32 [17 ] && __branch_input_53 < noises . slots . f32 [18 ] {(noises . n_noodle . get_value (x * noises . slots . f64 [0 ] ,
y * noises . slots . f64 [0 ] ,
z * noises . slots . f64 [0 ] ) ) as f32 } else {(noises . slots . f32 [13 ] ) as f32 } } ) as f32 ;
out [2 ] = ({let __branch_input_54 = (compute_y (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_54 >= noises . slots . f32 [17 ] && __branch_input_54 < noises . slots . f32 [18 ] {(((((((noises . n_noodle_thickness . get_value (x * noises . slots . f64 [0 ] ,
y * noises . slots . f64 [0 ] ,
z * noises . slots . f64 [0 ] ) ) as f32 ) * ((noises . slots . f32 [20 ] ) as f32 ) ) ) as f32 ) + ((noises . slots . f32 [21 ] ) as f32 ) ) ) as f32 } else {(noises . slots . f32 [4 ] ) as f32 } } ) as f32 ;
out [3 ] = ({let __branch_input_55 = (compute_y (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_55 >= noises . slots . f32 [17 ] && __branch_input_55 < noises . slots . f32 [18 ] {(noises . n_noodle_ridge_a . get_value (x * noises . slots . f64 [6 ] ,
y * noises . slots . f64 [6 ] ,
z * noises . slots . f64 [6 ] ) ) as f32 } else {(noises . slots . f32 [4 ] ) as f32 } } ) as f32 ;
out [4 ] = ({let __branch_input_56 = (compute_y (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_56 >= noises . slots . f32 [17 ] && __branch_input_56 < noises . slots . f32 [18 ] {(noises . n_noodle_ridge_b . get_value (x * noises . slots . f64 [6 ] ,
y * noises . slots . f64 [6 ] ,
z * noises . slots . f64 [6 ] ) ) as f32 } else {(noises . slots . f32 [4 ] ) as f32 } } ) as f32 ;
out [5 ] = ({let __branch_input_57 = (compute_y (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_57 >= noises . slots . f32 [148 ] && __branch_input_57 < noises . slots . f32 [149 ] {(noises . n_ore_veininess . get_value (x * noises . slots . f64 [13 ] ,
y * noises . slots . f64 [13 ] ,
z * noises . slots . f64 [13 ] ) ) as f32 } else {(noises . slots . f32 [4 ] ) as f32 } } ) as f32 ;
out [6 ] = ({let __branch_input_58 = (compute_y (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_58 >= noises . slots . f32 [148 ] && __branch_input_58 < noises . slots . f32 [149 ] {(noises . n_ore_vein_a . get_value (x * noises . slots . f64 [14 ] ,
y * noises . slots . f64 [14 ] ,
z * noises . slots . f64 [14 ] ) ) as f32 } else {(noises . slots . f32 [6 ] ) as f32 } } ) as f32 ;
out [7 ] = ({let __branch_input_59 = (compute_y (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_59 >= noises . slots . f32 [148 ] && __branch_input_59 < noises . slots . f32 [149 ] {(noises . n_ore_vein_b . get_value (x * noises . slots . f64 [14 ] ,
y * noises . slots . f64 [14 ] ,
z * noises . slots . f64 [14 ] ) ) as f32 } else {(noises . slots . f32 [6 ] ) as f32 } } ) as f32 ;
out [8 ] = ({let __branch_input_60 = (compute_y (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_60 >= noises . slots . f32 [148 ] && __branch_input_60 < noises . slots . f32 [149 ] {(noises . n_ore_veininess . get_value (x * noises . slots . f64 [13 ] ,
y * noises . slots . f64 [13 ] ,
z * noises . slots . f64 [13 ] ) ) as f32 } else {(noises . slots . f32 [4 ] ) as f32 } } ) as f32 ;
out [9 ] = ({let __branch_input_61 = (compute_y (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_61 >= noises . slots . f32 [148 ] && __branch_input_61 < noises . slots . f32 [149 ] {(noises . n_ore_veininess . get_value (x * noises . slots . f64 [13 ] ,
y * noises . slots . f64 [13 ] ,
z * noises . slots . f64 [13 ] ) ) as f32 } else {(noises . slots . f32 [4 ] ) as f32 } } ) as f32 ;
out [10 ] = ({let __branch_input_62 = (compute_y (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_62 >= noises . slots . f32 [148 ] && __branch_input_62 < noises . slots . f32 [149 ] {(noises . n_ore_veininess . get_value (x * noises . slots . f64 [13 ] ,
y * noises . slots . f64 [13 ] ,
z * noises . slots . f64 [13 ] ) ) as f32 } else {(noises . slots . f32 [4 ] ) as f32 } } ) as f32 ;
out [11 ] = ({let __branch_input_63 = (compute_y (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_63 >= noises . slots . f32 [148 ] && __branch_input_63 < noises . slots . f32 [149 ] {(noises . n_ore_vein_a . get_value (x * noises . slots . f64 [14 ] ,
y * noises . slots . f64 [14 ] ,
z * noises . slots . f64 [14 ] ) ) as f32 } else {(noises . slots . f32 [6 ] ) as f32 } } ) as f32 ;
out [12 ] = ({let __branch_input_64 = (compute_y (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_64 >= noises . slots . f32 [148 ] && __branch_input_64 < noises . slots . f32 [149 ] {(noises . n_ore_vein_b . get_value (x * noises . slots . f64 [14 ] ,
y * noises . slots . f64 [14 ] ,
z * noises . slots . f64 [14 ] ) ) as f32 } else {(noises . slots . f32 [6 ] ) as f32 } } ) as f32 ;
out [13 ] = ({let __branch_input_65 = (compute_y (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_65 >= noises . slots . f32 [148 ] && __branch_input_65 < noises . slots . f32 [149 ] {(noises . n_ore_veininess . get_value (x * noises . slots . f64 [13 ] ,
y * noises . slots . f64 [13 ] ,
z * noises . slots . f64 [13 ] ) ) as f32 } else {(noises . slots . f32 [4 ] ) as f32 } } ) as f32 ;
out [14 ] = ({let __branch_input_66 = (compute_y (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_66 >= noises . slots . f32 [148 ] && __branch_input_66 < noises . slots . f32 [149 ] {(noises . n_ore_veininess . get_value (x * noises . slots . f64 [13 ] ,
y * noises . slots . f64 [13 ] ,
z * noises . slots . f64 [13 ] ) ) as f32 } else {(noises . slots . f32 [4 ] ) as f32 } } ) as f32 ;
} # [doc = r" SIMD form of [`fill_cell_corner_densities`] with a generic" ] # [doc = r" compile-time batch width." ] # [inline ] pub fn fill_cell_corner_densities_y_simd < const N : usize > (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
x : i32 ,
ys : [i32 ;
N ] ,
z : i32 ,
blended_noise_values : [f32 ;
N ] ,
out : & mut [f32 ] ,
) {let x = cache . x as f64 ;
let z = cache . z as f64 ;
let ys = Simd :: from_array (ys . map (f64 :: from ) ) ;
let blended_noise_value_v = Simd :: from_array (blended_noise_values ) ;
let __values_simd_0 = ((({let __lerp_alpha = {let __coordinate = ys . cast :: < i32 > () . simd_max (Simd :: splat (noises . slots . i32 [4 ] ) ) . simd_min (Simd :: splat (noises . slots . i32 [6 ] ) ) - Simd :: splat (noises . slots . i32 [4 ] ) ;
Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) + __coordinate . cast :: < f32 > () * Simd :: < f32 ,
N > :: splat ((noises . slots . f32 [6 ] - noises . slots . f32 [4 ] ) / (noises . slots . i32 [6 ] - noises . slots . i32 [4 ] ) as f32 ) } ;
let __zero = __lerp_alpha . simd_eq (Simd :: < f32 ,
N > :: splat (0.0 ) ) ;
let __one = __lerp_alpha . simd_eq (Simd :: < f32 ,
N > :: splat (1.0 ) ) ;
if __zero . all () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [141 ] ) } else if __one . all () {{let __lerp_alpha = {let __coordinate = ys . cast :: < i32 > () . simd_max (Simd :: splat (noises . slots . i32 [7 ] ) ) . simd_min (Simd :: splat (noises . slots . i32 [8 ] ) ) - Simd :: splat (noises . slots . i32 [7 ] ) ;
Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) + __coordinate . cast :: < f32 > () * Simd :: < f32 ,
N > :: splat ((noises . slots . f32 [4 ] - noises . slots . f32 [6 ] ) / (noises . slots . i32 [8 ] - noises . slots . i32 [7 ] ) as f32 ) } ;
let __zero = __lerp_alpha . simd_eq (Simd :: < f32 ,
N > :: splat (0.0 ) ) ;
let __one = __lerp_alpha . simd_eq (Simd :: < f32 ,
N > :: splat (1.0 ) ) ;
if __zero . all () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [142 ] ) } else if __one . all () {{let __branch_input_67 = (((({let __v = ((((compute_overworld__depth_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) + (((Simd :: < f32 ,
N > :: splat (cache . df_overworld__jaggedness ) ) * ({let __v = Simd :: < f32 ,
N > :: splat (cache . inline_noise_0 ) ;
let __mask = __v . simd_gt (Simd :: < f32 ,
N > :: splat (0.0 ) ) ;
__mask . select (__v ,
__v * Simd :: < f32 ,
N > :: splat (0.5 ) ) } ) ) ) ) ) * (Simd :: < f32 ,
N > :: splat (cache . df_overworld__factor ) ) ) ;
let __mask = __v . simd_gt (Simd :: < f32 ,
N > :: splat (0.0 ) ) ;
__mask . select (__v ,
__v * Simd :: < f32 ,
N > :: splat (0.25 ) ) } ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [140 ] ) ) ) ) + (blended_noise_value_v ) ) ;
let __cse_68 = compute_overworld__caves__entrances_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_67 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ) & __branch_input_67 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [143 ] ) ) ;
if __in_mask . all () {(__branch_input_67 ) . simd_min (((__cse_68 ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [144 ] ) ) ) ) } else if ! __in_mask . any () {((((((({let __v = noises . n_cave_layer . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [12 ] ) ,
z * noises . slots . f64 [0 ] ,
) ;
__v * __v } ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [140 ] ) ) ) ) + ((((((noises . n_cave_cheese . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [5 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [145 ] ) ) ) ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ) ) + ((((((__branch_input_67 ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [146 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [7 ] ) ) ) ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [9 ] ) ) ) ) ) ) ) . simd_min (__cse_68 ) ) . simd_min (((compute_overworld__caves__spaghetti_2d_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) + (compute_overworld__caves__spaghetti_roughness_function_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) ) ) ) . simd_max ({let __branch_input_69 = compute_overworld__caves__pillars_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_69 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ) & __branch_input_69 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [70 ] ) ) ;
if __in_mask . all () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) } else if ! __in_mask . any () {__branch_input_69 } else {let __ir = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ;
let __or = __branch_input_69 ;
__in_mask . select (__ir ,
__or ) } } ) } else {let __ir = (__branch_input_67 ) . simd_min (((__cse_68 ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [144 ] ) ) ) ) ;
let __or = ((((((({let __v = noises . n_cave_layer . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [12 ] ) ,
z * noises . slots . f64 [0 ] ,
) ;
__v * __v } ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [140 ] ) ) ) ) + ((((((noises . n_cave_cheese . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [5 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [145 ] ) ) ) ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ) ) + ((((((__branch_input_67 ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [146 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [7 ] ) ) ) ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [9 ] ) ) ) ) ) ) ) . simd_min (__cse_68 ) ) . simd_min (((compute_overworld__caves__spaghetti_2d_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) + (compute_overworld__caves__spaghetti_roughness_function_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) ) ) ) . simd_max ({let __branch_input_69 = compute_overworld__caves__pillars_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_69 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ) & __branch_input_69 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [70 ] ) ) ;
if __in_mask . all () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) } else if ! __in_mask . any () {__branch_input_69 } else {let __ir = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ;
let __or = __branch_input_69 ;
__in_mask . select (__ir ,
__or ) } } ) ;
__in_mask . select (__ir ,
__or ) } } } else {let __lerp_first = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [142 ] ) ;
let __lerp_second = {let __branch_input_67 = (((({let __v = ((((compute_overworld__depth_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) + (((Simd :: < f32 ,
N > :: splat (cache . df_overworld__jaggedness ) ) * ({let __v = Simd :: < f32 ,
N > :: splat (cache . inline_noise_0 ) ;
let __mask = __v . simd_gt (Simd :: < f32 ,
N > :: splat (0.0 ) ) ;
__mask . select (__v ,
__v * Simd :: < f32 ,
N > :: splat (0.5 ) ) } ) ) ) ) ) * (Simd :: < f32 ,
N > :: splat (cache . df_overworld__factor ) ) ) ;
let __mask = __v . simd_gt (Simd :: < f32 ,
N > :: splat (0.0 ) ) ;
__mask . select (__v ,
__v * Simd :: < f32 ,
N > :: splat (0.25 ) ) } ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [140 ] ) ) ) ) + (blended_noise_value_v ) ) ;
let __cse_68 = compute_overworld__caves__entrances_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_67 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ) & __branch_input_67 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [143 ] ) ) ;
if __in_mask . all () {(__branch_input_67 ) . simd_min (((__cse_68 ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [144 ] ) ) ) ) } else if ! __in_mask . any () {((((((({let __v = noises . n_cave_layer . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [12 ] ) ,
z * noises . slots . f64 [0 ] ,
) ;
__v * __v } ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [140 ] ) ) ) ) + ((((((noises . n_cave_cheese . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [5 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [145 ] ) ) ) ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ) ) + ((((((__branch_input_67 ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [146 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [7 ] ) ) ) ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [9 ] ) ) ) ) ) ) ) . simd_min (__cse_68 ) ) . simd_min (((compute_overworld__caves__spaghetti_2d_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) + (compute_overworld__caves__spaghetti_roughness_function_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) ) ) ) . simd_max ({let __branch_input_69 = compute_overworld__caves__pillars_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_69 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ) & __branch_input_69 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [70 ] ) ) ;
if __in_mask . all () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) } else if ! __in_mask . any () {__branch_input_69 } else {let __ir = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ;
let __or = __branch_input_69 ;
__in_mask . select (__ir ,
__or ) } } ) } else {let __ir = (__branch_input_67 ) . simd_min (((__cse_68 ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [144 ] ) ) ) ) ;
let __or = ((((((({let __v = noises . n_cave_layer . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [12 ] ) ,
z * noises . slots . f64 [0 ] ,
) ;
__v * __v } ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [140 ] ) ) ) ) + ((((((noises . n_cave_cheese . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [5 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [145 ] ) ) ) ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ) ) + ((((((__branch_input_67 ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [146 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [7 ] ) ) ) ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [9 ] ) ) ) ) ) ) ) . simd_min (__cse_68 ) ) . simd_min (((compute_overworld__caves__spaghetti_2d_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) + (compute_overworld__caves__spaghetti_roughness_function_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) ) ) ) . simd_max ({let __branch_input_69 = compute_overworld__caves__pillars_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_69 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ) & __branch_input_69 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [70 ] ) ) ;
if __in_mask . all () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) } else if ! __in_mask . any () {__branch_input_69 } else {let __ir = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ;
let __or = __branch_input_69 ;
__in_mask . select (__ir ,
__or ) } } ) ;
__in_mask . select (__ir ,
__or ) } } ;
let __lerp_value = __lerp_first + __lerp_alpha * (__lerp_second - __lerp_first ) ;
__zero . select (__lerp_first ,
__one . select (__lerp_second ,
__lerp_value ) ) } } } else {let __lerp_first = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [141 ] ) ;
let __lerp_second = {let __lerp_alpha = {let __coordinate = ys . cast :: < i32 > () . simd_max (Simd :: splat (noises . slots . i32 [7 ] ) ) . simd_min (Simd :: splat (noises . slots . i32 [8 ] ) ) - Simd :: splat (noises . slots . i32 [7 ] ) ;
Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) + __coordinate . cast :: < f32 > () * Simd :: < f32 ,
N > :: splat ((noises . slots . f32 [4 ] - noises . slots . f32 [6 ] ) / (noises . slots . i32 [8 ] - noises . slots . i32 [7 ] ) as f32 ) } ;
let __zero = __lerp_alpha . simd_eq (Simd :: < f32 ,
N > :: splat (0.0 ) ) ;
let __one = __lerp_alpha . simd_eq (Simd :: < f32 ,
N > :: splat (1.0 ) ) ;
if __zero . all () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [142 ] ) } else if __one . all () {{let __branch_input_67 = (((({let __v = ((((compute_overworld__depth_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) + (((Simd :: < f32 ,
N > :: splat (cache . df_overworld__jaggedness ) ) * ({let __v = Simd :: < f32 ,
N > :: splat (cache . inline_noise_0 ) ;
let __mask = __v . simd_gt (Simd :: < f32 ,
N > :: splat (0.0 ) ) ;
__mask . select (__v ,
__v * Simd :: < f32 ,
N > :: splat (0.5 ) ) } ) ) ) ) ) * (Simd :: < f32 ,
N > :: splat (cache . df_overworld__factor ) ) ) ;
let __mask = __v . simd_gt (Simd :: < f32 ,
N > :: splat (0.0 ) ) ;
__mask . select (__v ,
__v * Simd :: < f32 ,
N > :: splat (0.25 ) ) } ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [140 ] ) ) ) ) + (blended_noise_value_v ) ) ;
let __cse_68 = compute_overworld__caves__entrances_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_67 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ) & __branch_input_67 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [143 ] ) ) ;
if __in_mask . all () {(__branch_input_67 ) . simd_min (((__cse_68 ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [144 ] ) ) ) ) } else if ! __in_mask . any () {((((((({let __v = noises . n_cave_layer . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [12 ] ) ,
z * noises . slots . f64 [0 ] ,
) ;
__v * __v } ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [140 ] ) ) ) ) + ((((((noises . n_cave_cheese . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [5 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [145 ] ) ) ) ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ) ) + ((((((__branch_input_67 ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [146 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [7 ] ) ) ) ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [9 ] ) ) ) ) ) ) ) . simd_min (__cse_68 ) ) . simd_min (((compute_overworld__caves__spaghetti_2d_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) + (compute_overworld__caves__spaghetti_roughness_function_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) ) ) ) . simd_max ({let __branch_input_69 = compute_overworld__caves__pillars_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_69 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ) & __branch_input_69 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [70 ] ) ) ;
if __in_mask . all () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) } else if ! __in_mask . any () {__branch_input_69 } else {let __ir = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ;
let __or = __branch_input_69 ;
__in_mask . select (__ir ,
__or ) } } ) } else {let __ir = (__branch_input_67 ) . simd_min (((__cse_68 ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [144 ] ) ) ) ) ;
let __or = ((((((({let __v = noises . n_cave_layer . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [12 ] ) ,
z * noises . slots . f64 [0 ] ,
) ;
__v * __v } ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [140 ] ) ) ) ) + ((((((noises . n_cave_cheese . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [5 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [145 ] ) ) ) ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ) ) + ((((((__branch_input_67 ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [146 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [7 ] ) ) ) ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [9 ] ) ) ) ) ) ) ) . simd_min (__cse_68 ) ) . simd_min (((compute_overworld__caves__spaghetti_2d_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) + (compute_overworld__caves__spaghetti_roughness_function_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) ) ) ) . simd_max ({let __branch_input_69 = compute_overworld__caves__pillars_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_69 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ) & __branch_input_69 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [70 ] ) ) ;
if __in_mask . all () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) } else if ! __in_mask . any () {__branch_input_69 } else {let __ir = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ;
let __or = __branch_input_69 ;
__in_mask . select (__ir ,
__or ) } } ) ;
__in_mask . select (__ir ,
__or ) } } } else {let __lerp_first = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [142 ] ) ;
let __lerp_second = {let __branch_input_67 = (((({let __v = ((((compute_overworld__depth_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) + (((Simd :: < f32 ,
N > :: splat (cache . df_overworld__jaggedness ) ) * ({let __v = Simd :: < f32 ,
N > :: splat (cache . inline_noise_0 ) ;
let __mask = __v . simd_gt (Simd :: < f32 ,
N > :: splat (0.0 ) ) ;
__mask . select (__v ,
__v * Simd :: < f32 ,
N > :: splat (0.5 ) ) } ) ) ) ) ) * (Simd :: < f32 ,
N > :: splat (cache . df_overworld__factor ) ) ) ;
let __mask = __v . simd_gt (Simd :: < f32 ,
N > :: splat (0.0 ) ) ;
__mask . select (__v ,
__v * Simd :: < f32 ,
N > :: splat (0.25 ) ) } ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [140 ] ) ) ) ) + (blended_noise_value_v ) ) ;
let __cse_68 = compute_overworld__caves__entrances_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_67 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ) & __branch_input_67 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [143 ] ) ) ;
if __in_mask . all () {(__branch_input_67 ) . simd_min (((__cse_68 ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [144 ] ) ) ) ) } else if ! __in_mask . any () {((((((({let __v = noises . n_cave_layer . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [12 ] ) ,
z * noises . slots . f64 [0 ] ,
) ;
__v * __v } ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [140 ] ) ) ) ) + ((((((noises . n_cave_cheese . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [5 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [145 ] ) ) ) ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ) ) + ((((((__branch_input_67 ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [146 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [7 ] ) ) ) ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [9 ] ) ) ) ) ) ) ) . simd_min (__cse_68 ) ) . simd_min (((compute_overworld__caves__spaghetti_2d_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) + (compute_overworld__caves__spaghetti_roughness_function_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) ) ) ) . simd_max ({let __branch_input_69 = compute_overworld__caves__pillars_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_69 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ) & __branch_input_69 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [70 ] ) ) ;
if __in_mask . all () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) } else if ! __in_mask . any () {__branch_input_69 } else {let __ir = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ;
let __or = __branch_input_69 ;
__in_mask . select (__ir ,
__or ) } } ) } else {let __ir = (__branch_input_67 ) . simd_min (((__cse_68 ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [144 ] ) ) ) ) ;
let __or = ((((((({let __v = noises . n_cave_layer . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [12 ] ) ,
z * noises . slots . f64 [0 ] ,
) ;
__v * __v } ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [140 ] ) ) ) ) + ((((((noises . n_cave_cheese . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [5 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [145 ] ) ) ) ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ) ) + ((((((__branch_input_67 ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [146 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [7 ] ) ) ) ) . simd_max (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ) . simd_min (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [9 ] ) ) ) ) ) ) ) . simd_min (__cse_68 ) ) . simd_min (((compute_overworld__caves__spaghetti_2d_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) + (compute_overworld__caves__spaghetti_roughness_function_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ) ) ) ) . simd_max ({let __branch_input_69 = compute_overworld__caves__pillars_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_69 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ) & __branch_input_69 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [70 ] ) ) ;
if __in_mask . all () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) } else if ! __in_mask . any () {__branch_input_69 } else {let __ir = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [16 ] ) ;
let __or = __branch_input_69 ;
__in_mask . select (__ir ,
__or ) } } ) ;
__in_mask . select (__ir ,
__or ) } } ;
let __lerp_value = __lerp_first + __lerp_alpha * (__lerp_second - __lerp_first ) ;
__zero . select (__lerp_first ,
__one . select (__lerp_second ,
__lerp_value ) ) } } ;
let __lerp_value = __lerp_first + __lerp_alpha * (__lerp_second - __lerp_first ) ;
__zero . select (__lerp_first ,
__one . select (__lerp_second ,
__lerp_value ) ) } } ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [147 ] ) ) ) ) . to_array () ;
for lane in 0 .. N {out [lane * INTERPOLATED_COUNT + 0 ] = __values_simd_0 [lane ] ;
} let __values_simd_1 = ({let __branch_input_70 = compute_y_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_70 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [17 ] ) ) & __branch_input_70 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [18 ] ) ) ;
if __in_mask . all () {noises . n_noodle . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [0 ] ) ,
z * noises . slots . f64 [0 ] ,
) } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) } else {let __ir = noises . n_noodle . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [0 ] ) ,
z * noises . slots . f64 [0 ] ,
) ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [13 ] ) ;
__in_mask . select (__ir ,
__or ) } } ) . to_array () ;
for lane in 0 .. N {out [lane * INTERPOLATED_COUNT + 1 ] = __values_simd_1 [lane ] ;
} let __values_simd_2 = ({let __branch_input_71 = compute_y_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_71 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [17 ] ) ) & __branch_input_71 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [18 ] ) ) ;
if __in_mask . all () {((((noises . n_noodle_thickness . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [0 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [20 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [21 ] ) ) ) } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) } else {let __ir = ((((noises . n_noodle_thickness . get_value_y_simd (x * noises . slots . f64 [0 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [0 ] ) ,
z * noises . slots . f64 [0 ] ,
) ) * (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [20 ] ) ) ) ) + (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [21 ] ) ) ) ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ;
__in_mask . select (__ir ,
__or ) } } ) . to_array () ;
for lane in 0 .. N {out [lane * INTERPOLATED_COUNT + 2 ] = __values_simd_2 [lane ] ;
} let __values_simd_3 = ({let __branch_input_72 = compute_y_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_72 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [17 ] ) ) & __branch_input_72 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [18 ] ) ) ;
if __in_mask . all () {noises . n_noodle_ridge_a . get_value_y_simd (x * noises . slots . f64 [6 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [6 ] ) ,
z * noises . slots . f64 [6 ] ,
) } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) } else {let __ir = noises . n_noodle_ridge_a . get_value_y_simd (x * noises . slots . f64 [6 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [6 ] ) ,
z * noises . slots . f64 [6 ] ,
) ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ;
__in_mask . select (__ir ,
__or ) } } ) . to_array () ;
for lane in 0 .. N {out [lane * INTERPOLATED_COUNT + 3 ] = __values_simd_3 [lane ] ;
} let __values_simd_4 = ({let __branch_input_73 = compute_y_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_73 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [17 ] ) ) & __branch_input_73 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [18 ] ) ) ;
if __in_mask . all () {noises . n_noodle_ridge_b . get_value_y_simd (x * noises . slots . f64 [6 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [6 ] ) ,
z * noises . slots . f64 [6 ] ,
) } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) } else {let __ir = noises . n_noodle_ridge_b . get_value_y_simd (x * noises . slots . f64 [6 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [6 ] ) ,
z * noises . slots . f64 [6 ] ,
) ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ;
__in_mask . select (__ir ,
__or ) } } ) . to_array () ;
for lane in 0 .. N {out [lane * INTERPOLATED_COUNT + 4 ] = __values_simd_4 [lane ] ;
} let __values_simd_5 = ({let __branch_input_74 = compute_y_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_74 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [148 ] ) ) & __branch_input_74 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [149 ] ) ) ;
if __in_mask . all () {noises . n_ore_veininess . get_value_y_simd (x * noises . slots . f64 [13 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [13 ] ) ,
z * noises . slots . f64 [13 ] ,
) } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) } else {let __ir = noises . n_ore_veininess . get_value_y_simd (x * noises . slots . f64 [13 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [13 ] ) ,
z * noises . slots . f64 [13 ] ,
) ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ;
__in_mask . select (__ir ,
__or ) } } ) . to_array () ;
for lane in 0 .. N {out [lane * INTERPOLATED_COUNT + 5 ] = __values_simd_5 [lane ] ;
} let __values_simd_6 = ({let __branch_input_75 = compute_y_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_75 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [148 ] ) ) & __branch_input_75 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [149 ] ) ) ;
if __in_mask . all () {noises . n_ore_vein_a . get_value_y_simd (x * noises . slots . f64 [14 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [14 ] ) ,
z * noises . slots . f64 [14 ] ,
) } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) } else {let __ir = noises . n_ore_vein_a . get_value_y_simd (x * noises . slots . f64 [14 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [14 ] ) ,
z * noises . slots . f64 [14 ] ,
) ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ;
__in_mask . select (__ir ,
__or ) } } ) . to_array () ;
for lane in 0 .. N {out [lane * INTERPOLATED_COUNT + 6 ] = __values_simd_6 [lane ] ;
} let __values_simd_7 = ({let __branch_input_76 = compute_y_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_76 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [148 ] ) ) & __branch_input_76 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [149 ] ) ) ;
if __in_mask . all () {noises . n_ore_vein_b . get_value_y_simd (x * noises . slots . f64 [14 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [14 ] ) ,
z * noises . slots . f64 [14 ] ,
) } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) } else {let __ir = noises . n_ore_vein_b . get_value_y_simd (x * noises . slots . f64 [14 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [14 ] ) ,
z * noises . slots . f64 [14 ] ,
) ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ;
__in_mask . select (__ir ,
__or ) } } ) . to_array () ;
for lane in 0 .. N {out [lane * INTERPOLATED_COUNT + 7 ] = __values_simd_7 [lane ] ;
} let __values_simd_8 = ({let __branch_input_77 = compute_y_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_77 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [148 ] ) ) & __branch_input_77 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [149 ] ) ) ;
if __in_mask . all () {noises . n_ore_veininess . get_value_y_simd (x * noises . slots . f64 [13 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [13 ] ) ,
z * noises . slots . f64 [13 ] ,
) } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) } else {let __ir = noises . n_ore_veininess . get_value_y_simd (x * noises . slots . f64 [13 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [13 ] ) ,
z * noises . slots . f64 [13 ] ,
) ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ;
__in_mask . select (__ir ,
__or ) } } ) . to_array () ;
for lane in 0 .. N {out [lane * INTERPOLATED_COUNT + 8 ] = __values_simd_8 [lane ] ;
} let __values_simd_9 = ({let __branch_input_78 = compute_y_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_78 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [148 ] ) ) & __branch_input_78 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [149 ] ) ) ;
if __in_mask . all () {noises . n_ore_veininess . get_value_y_simd (x * noises . slots . f64 [13 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [13 ] ) ,
z * noises . slots . f64 [13 ] ,
) } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) } else {let __ir = noises . n_ore_veininess . get_value_y_simd (x * noises . slots . f64 [13 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [13 ] ) ,
z * noises . slots . f64 [13 ] ,
) ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ;
__in_mask . select (__ir ,
__or ) } } ) . to_array () ;
for lane in 0 .. N {out [lane * INTERPOLATED_COUNT + 9 ] = __values_simd_9 [lane ] ;
} let __values_simd_10 = ({let __branch_input_79 = compute_y_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_79 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [148 ] ) ) & __branch_input_79 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [149 ] ) ) ;
if __in_mask . all () {noises . n_ore_veininess . get_value_y_simd (x * noises . slots . f64 [13 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [13 ] ) ,
z * noises . slots . f64 [13 ] ,
) } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) } else {let __ir = noises . n_ore_veininess . get_value_y_simd (x * noises . slots . f64 [13 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [13 ] ) ,
z * noises . slots . f64 [13 ] ,
) ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ;
__in_mask . select (__ir ,
__or ) } } ) . to_array () ;
for lane in 0 .. N {out [lane * INTERPOLATED_COUNT + 10 ] = __values_simd_10 [lane ] ;
} let __values_simd_11 = ({let __branch_input_80 = compute_y_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_80 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [148 ] ) ) & __branch_input_80 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [149 ] ) ) ;
if __in_mask . all () {noises . n_ore_vein_a . get_value_y_simd (x * noises . slots . f64 [14 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [14 ] ) ,
z * noises . slots . f64 [14 ] ,
) } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) } else {let __ir = noises . n_ore_vein_a . get_value_y_simd (x * noises . slots . f64 [14 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [14 ] ) ,
z * noises . slots . f64 [14 ] ,
) ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ;
__in_mask . select (__ir ,
__or ) } } ) . to_array () ;
for lane in 0 .. N {out [lane * INTERPOLATED_COUNT + 11 ] = __values_simd_11 [lane ] ;
} let __values_simd_12 = ({let __branch_input_81 = compute_y_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_81 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [148 ] ) ) & __branch_input_81 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [149 ] ) ) ;
if __in_mask . all () {noises . n_ore_vein_b . get_value_y_simd (x * noises . slots . f64 [14 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [14 ] ) ,
z * noises . slots . f64 [14 ] ,
) } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) } else {let __ir = noises . n_ore_vein_b . get_value_y_simd (x * noises . slots . f64 [14 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [14 ] ) ,
z * noises . slots . f64 [14 ] ,
) ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) ;
__in_mask . select (__ir ,
__or ) } } ) . to_array () ;
for lane in 0 .. N {out [lane * INTERPOLATED_COUNT + 12 ] = __values_simd_12 [lane ] ;
} let __values_simd_13 = ({let __branch_input_82 = compute_y_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_82 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [148 ] ) ) & __branch_input_82 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [149 ] ) ) ;
if __in_mask . all () {noises . n_ore_veininess . get_value_y_simd (x * noises . slots . f64 [13 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [13 ] ) ,
z * noises . slots . f64 [13 ] ,
) } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) } else {let __ir = noises . n_ore_veininess . get_value_y_simd (x * noises . slots . f64 [13 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [13 ] ) ,
z * noises . slots . f64 [13 ] ,
) ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ;
__in_mask . select (__ir ,
__or ) } } ) . to_array () ;
for lane in 0 .. N {out [lane * INTERPOLATED_COUNT + 13 ] = __values_simd_13 [lane ] ;
} let __values_simd_14 = ({let __branch_input_83 = compute_y_simd :: < N > (noises ,
cache ,
x ,
ys ,
z ) ;
let __in_mask = __branch_input_83 . simd_ge (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [148 ] ) ) & __branch_input_83 . simd_lt (Simd :: < f32 ,
N > :: splat (noises . slots . f32 [149 ] ) ) ;
if __in_mask . all () {noises . n_ore_veininess . get_value_y_simd (x * noises . slots . f64 [13 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [13 ] ) ,
z * noises . slots . f64 [13 ] ,
) } else if ! __in_mask . any () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) } else {let __ir = noises . n_ore_veininess . get_value_y_simd (x * noises . slots . f64 [13 ] ,
ys * Simd :: < f64 ,
N > :: splat (noises . slots . f64 [13 ] ) ,
z * noises . slots . f64 [13 ] ,
) ;
let __or = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) ;
__in_mask . select (__ir ,
__or ) } } ) . to_array () ;
for lane in 0 .. N {out [lane * INTERPOLATED_COUNT + 14 ] = __values_simd_14 [lane ] ;
} } # [doc = r" Combine interpolated values for `final_density`." ] # [expect (unused_variables ,
reason = "generated function has a fixed signature; not all parameters are used in every dimension" ) ] pub fn combine_interpolated (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
interpolated : & [f32 ] ,
_x : i32 ,
y : i32 ,
_z : i32 ,
) -> f32 {let x = cache . x as f64 ;
let z = cache . z as f64 ;
let y = y as f64 ;
((((({let __sc_a = ({let c = ((interpolated [0 ] ) as f32 ) . clamp (- 1.0 ,
1.0 ) ;
c / 2.0 - c * c * c / 24.0 } ) as f32 ;
let __sc_b = (({let __branch_input_84 = (interpolated [1 ] ) as f32 ;
if __branch_input_84 >= noises . slots . f32 [16 ] && __branch_input_84 < noises . slots . f32 [4 ] {(noises . slots . f32 [19 ] ) as f32 } else {((((interpolated [2 ] ) as f32 ) + ((((({let __sc_a = (((interpolated [3 ] ) as f32 ) . abs () ) as f32 ;
let __sc_b = (((interpolated [4 ] ) as f32 ) . abs () ) as f32 ;
if __sc_a > __sc_b {__sc_a } else {__sc_b } } ) as f32 ) * ((noises . slots . f32 [7 ] ) as f32 ) ) ) as f32 ) ) ) as f32 } } ) as f32 ) as f32 ;
if __sc_a < __sc_b {__sc_a } else {__sc_b } } ) as f32 ) + ((noises . slots . f32 [4 ] ) as f32 ) ) ) as f32 ) as f32 } # [doc = r" Combine interpolated values for `vein_toggle`." ] # [expect (unused_variables ,
reason = "generated function has a fixed signature; not all parameters are used in every dimension" ) ] pub fn combine_vein_toggle (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
interpolated : & [f32 ] ,
_x : i32 ,
y : i32 ,
_z : i32 ,
) -> f32 {let x = cache . x as f64 ;
let z = cache . z as f64 ;
let y = y as f64 ;
0.0 } # [doc = r" Combine interpolated values for `vein_ridged`." ] # [expect (unused_variables ,
reason = "generated function has a fixed signature; not all parameters are used in every dimension" ) ] pub fn combine_vein_ridged (noises : & OverworldNoises ,
cache : & OverworldColumnCache ,
interpolated : & [f32 ] ,
_x : i32 ,
y : i32 ,
_z : i32 ,
) -> f32 {let x = cache . x as f64 ;
let z = cache . z as f64 ;
let y = y as f64 ;
0.0 } # [expect (unused_variables ,
reason = "generated function has a fixed signature" ) ] # [inline ] pub fn combine_material_ore_vein_0_density (noises : & OverworldNoises ,
cache : & mut OverworldColumnCache ,
interpolated : & [f32 ] ,
x : i32 ,
y : i32 ,
z : i32 ,
) -> f32 {let x = x as f64 ;
let z = z as f64 ;
let y = y as f64 ;
(({let __branch_input_85 = (compute_y (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_85 >= noises . slots . f32 [4 ] && __branch_input_85 < noises . slots . f32 [151 ] {({let __branch_input_87 = ((({let __branch_input_86 = (((interpolated [5 ] ) as f32 ) as f32 ) as f32 ;
if __branch_input_86 >= noises . slots . f32 [1 ] && __branch_input_86 < noises . slots . f32 [53 ] {(noises . slots . f32 [13 ] ) as f32 } else {((((noises . slots . f32 [150 ] ) as f32 ) - (({let __sc_a = (((interpolated [6 ] ) as f32 ) . abs () ) as f32 ;
let __sc_b = (((interpolated [7 ] ) as f32 ) . abs () ) as f32 ;
if __sc_a > __sc_b {__sc_a } else {__sc_b } } ) as f32 ) ) ) as f32 } } ) as f32 ) as f32 ) as f32 ;
if __branch_input_87 >= noises . slots . f32 [4 ] {({let __branch_input_88 = (((((((((interpolated [8 ] ) as f32 ) as f32 ) as f32 ) - ((noises . slots . f32 [53 ] ) as f32 ) ) ) as f32 ) + (((((((((({let __sc_a = ((((noises . slots . f32 [151 ] ) as f32 ) - (__branch_input_85 ) ) ) as f32 ;
if __sc_a <= noises . derived [0 ] {__sc_a } else {let __sc_b = (((__branch_input_85 ) - ((noises . slots . f32 [4 ] ) as f32 ) ) ) as f32 ;
if __sc_a < __sc_b {__sc_a } else {__sc_b } } } ) as f32 ) . clamp (noises . slots . f32 [4 ] ,
noises . slots . f32 [153 ] ) ) as f32 ) * ((noises . slots . f32 [68 ] ) as f32 ) ) ) as f32 ) + ((noises . slots . f32 [99 ] ) as f32 ) ) ) as f32 ) ) ) as f32 ;
if __branch_input_88 >= noises . slots . f32 [4 ] && __branch_input_88 < noises . slots . f32 [152 ] {(noises . slots . f32 [60 ] ) as f32 } else {(noises . slots . f32 [13 ] ) as f32 } } ) as f32 } else {(noises . slots . f32 [13 ] ) as f32 } } ) as f32 } else {(noises . slots . f32 [13 ] ) as f32 } } ) as f32 ) as f32 } # [expect (unused_variables ,
reason = "generated function has a fixed signature" ) ] # [inline ] pub fn combine_material_ore_vein_0_richness (noises : & OverworldNoises ,
cache : & mut OverworldColumnCache ,
interpolated : & [f32 ] ,
x : i32 ,
y : i32 ,
z : i32 ,
) -> f32 {let x = x as f64 ;
let z = z as f64 ;
let y = y as f64 ;
((((((((((((((interpolated [9 ] ) as f32 ) as f32 ) as f32 ) . abs () ) as f32 ) . clamp (noises . slots . f32 [53 ] ,
noises . slots . f32 [100 ] ) ) as f32 ) * ((noises . slots . f32 [6 ] ) as f32 ) ) ) as f32 ) + ((noises . slots . f32 [49 ] ) as f32 ) ) ) as f32 ) as f32 } # [expect (unused_variables ,
reason = "generated function has a fixed signature" ) ] # [inline ] pub fn combine_material_ore_vein_1_density (noises : & OverworldNoises ,
cache : & mut OverworldColumnCache ,
interpolated : & [f32 ] ,
x : i32 ,
y : i32 ,
z : i32 ,
) -> f32 {let x = x as f64 ;
let z = z as f64 ;
let y = y as f64 ;
(({let __branch_input_89 = (compute_y (noises ,
cache ,
x ,
y ,
z ) ) as f32 ;
if __branch_input_89 >= noises . slots . f32 [17 ] && __branch_input_89 < noises . slots . f32 [154 ] {({let __branch_input_91 = ((({let __branch_input_90 = (((interpolated [10 ] ) as f32 ) as f32 ) as f32 ;
if __branch_input_90 >= noises . slots . f32 [1 ] && __branch_input_90 < noises . slots . f32 [53 ] {(noises . slots . f32 [13 ] ) as f32 } else {((((noises . slots . f32 [150 ] ) as f32 ) - (({let __sc_a = (((interpolated [11 ] ) as f32 ) . abs () ) as f32 ;
let __sc_b = (((interpolated [12 ] ) as f32 ) . abs () ) as f32 ;
if __sc_a > __sc_b {__sc_a } else {__sc_b } } ) as f32 ) ) ) as f32 } } ) as f32 ) as f32 ) as f32 ;
if __branch_input_91 >= noises . slots . f32 [4 ] {({let __branch_input_92 = ((((((((- ((((interpolated [13 ] ) as f32 ) as f32 ) as f32 ) ) ) as f32 ) - ((noises . slots . f32 [53 ] ) as f32 ) ) ) as f32 ) + (((((((((({let __sc_a = ((((noises . slots . f32 [154 ] ) as f32 ) - (__branch_input_89 ) ) ) as f32 ;
if __sc_a <= noises . derived [1 ] {__sc_a } else {let __sc_b = (((__branch_input_89 ) - ((noises . slots . f32 [17 ] ) as f32 ) ) ) as f32 ;
if __sc_a < __sc_b {__sc_a } else {__sc_b } } } ) as f32 ) . clamp (noises . slots . f32 [4 ] ,
noises . slots . f32 [153 ] ) ) as f32 ) * ((noises . slots . f32 [68 ] ) as f32 ) ) ) as f32 ) + ((noises . slots . f32 [99 ] ) as f32 ) ) ) as f32 ) ) ) as f32 ;
if __branch_input_92 >= noises . slots . f32 [4 ] && __branch_input_92 < noises . slots . f32 [152 ] {(noises . slots . f32 [60 ] ) as f32 } else {(noises . slots . f32 [13 ] ) as f32 } } ) as f32 } else {(noises . slots . f32 [13 ] ) as f32 } } ) as f32 } else {(noises . slots . f32 [13 ] ) as f32 } } ) as f32 ) as f32 } # [expect (unused_variables ,
reason = "generated function has a fixed signature" ) ] # [inline ] pub fn combine_material_ore_vein_1_richness (noises : & OverworldNoises ,
cache : & mut OverworldColumnCache ,
interpolated : & [f32 ] ,
x : i32 ,
y : i32 ,
z : i32 ,
) -> f32 {let x = x as f64 ;
let z = z as f64 ;
let y = y as f64 ;
((((((((((((((interpolated [14 ] ) as f32 ) as f32 ) as f32 ) . abs () ) as f32 ) . clamp (noises . slots . f32 [53 ] ,
noises . slots . f32 [100 ] ) ) as f32 ) * ((noises . slots . f32 [6 ] ) as f32 ) ) ) as f32 ) + ((noises . slots . f32 [49 ] ) as f32 ) ) ) as f32 ) as f32 } # [doc = r" Noise settings for this dimension, parsed from the datapack." ] pub struct OverworldNoiseSettings ;
impl OverworldNoiseSettings {# [doc = r" Minimum Y coordinate for this dimension." ] pub const MIN_Y : i32 = - 64i32 ;
# [doc = r" Total height of the world in blocks." ] pub const HEIGHT : i32 = 384i32 ;
# [doc = r" Sea level Y coordinate." ] pub const SEA_LEVEL : i32 = 63i32 ;
# [doc = r" Cell width in blocks (XZ)." ] pub const CELL_WIDTH : i32 = 4i32 ;
# [doc = r" Cell height in blocks (Y)." ] pub const CELL_HEIGHT : i32 = 8i32 ;
# [doc = r" Whether aquifers are enabled." ] pub const AQUIFERS_ENABLED : bool = true ;
# [doc = r" Whether ore veins are enabled." ] pub const ORE_VEINS_ENABLED : bool = false ;
# [doc = r" Whether the material rule contains ore veins." ] pub const MATERIAL_ORE_VEINS_ENABLED : bool = true ;
# [doc = r" Whether this dimension uses Java's LCG random (true) or Xoroshiro (false)." ] pub const LEGACY_RANDOM_SOURCE : bool = false ;
# [doc = r" Get the default block state ID for this dimension." ] # [inline ] pub fn default_block_id () -> steel_utils :: BlockStateId {steel_registry :: REGISTRY . blocks . get_default_state_id (& steel_registry :: vanilla_blocks :: STONE ) } # [doc = r" Get the default fluid state ID for this dimension." ] # [inline ] pub fn default_fluid_id () -> steel_utils :: BlockStateId {steel_registry :: REGISTRY . blocks . get_default_state_id (& steel_registry :: vanilla_blocks :: WATER ) } } impl steel_worldgen :: density :: NoiseSettings for OverworldNoiseSettings {const MIN_Y : i32 = - 64i32 ;
const HEIGHT : i32 = 384i32 ;
const SEA_LEVEL : i32 = 63i32 ;
const CELL_WIDTH : i32 = 4i32 ;
const CELL_HEIGHT : i32 = 8i32 ;
const AQUIFERS_ENABLED : bool = true ;
const ORE_VEINS_ENABLED : bool = false ;
const MATERIAL_ORE_VEINS_ENABLED : bool = true ;
const LEGACY_RANDOM_SOURCE : bool = false ;
# [inline ] fn default_block_id () -> steel_utils :: BlockStateId {OverworldNoiseSettings :: default_block_id () } # [inline ] fn default_fluid_id () -> steel_utils :: BlockStateId {OverworldNoiseSettings :: default_fluid_id () } } impl Default for OverworldColumnCache {fn default () -> Self {Self :: new () } } impl steel_worldgen :: density :: ColumnCache for OverworldColumnCache {type Noises = OverworldNoises ;
# [inline ] fn ensure (& mut self ,
x : i32 ,
z : i32 ,
noises : & Self :: Noises ) {OverworldColumnCache :: ensure (self ,
x ,
z ,
noises ) } # [inline ] fn init_grid (& mut self ,
chunk_block_x : i32 ,
chunk_block_z : i32 ,
noises : & Self :: Noises ) {OverworldColumnCache :: init_grid (self ,
chunk_block_x ,
chunk_block_z ,
noises ) } } impl steel_worldgen :: density :: DimensionNoises for OverworldNoises {type ColumnCache = OverworldColumnCache ;
type Settings = OverworldNoiseSettings ;
fn create (seed : u64 ,
splitter : & steel_utils :: random :: RandomSplitter ,
params : & rustc_hash :: FxHashMap < String ,
steel_worldgen :: density :: NoiseParameters > ,
) -> Self {OverworldNoises :: create (seed ,
splitter ,
params ) } # [inline ] fn router_final_density (& self ,
cache : & mut Self :: ColumnCache ,
x : i32 ,
y : i32 ,
z : i32 ) -> f32 {router_final_density (self ,
cache ,
x as f64 ,
y as f64 ,
z as f64 ) } # [inline ] fn router_depth (& self ,
cache : & mut Self :: ColumnCache ,
x : i32 ,
y : i32 ,
z : i32 ) -> f32 {router_depth (self ,
cache ,
x as f64 ,
y as f64 ,
z as f64 ) } # [inline ] fn aquifer_needs_column_cache () -> bool {AQUIFER_NEEDS_COLUMN_CACHE } # [inline ] fn router_barrier (& self ,
cache : & mut Self :: ColumnCache ,
x : i32 ,
y : i32 ,
z : i32 ) -> f32 {router_barrier (self ,
cache ,
x as f64 ,
y as f64 ,
z as f64 ) } # [inline ] fn router_fluid_level_floodedness (& self ,
cache : & mut Self :: ColumnCache ,
x : i32 ,
y : i32 ,
z : i32 ) -> f32 {router_fluid_level_floodedness (self ,
cache ,
x as f64 ,
y as f64 ,
z as f64 ) } # [inline ] fn router_fluid_level_spread (& self ,
cache : & mut Self :: ColumnCache ,
x : i32 ,
y : i32 ,
z : i32 ) -> f32 {router_fluid_level_spread (self ,
cache ,
x as f64 ,
y as f64 ,
z as f64 ) } # [inline ] fn router_lava (& self ,
cache : & mut Self :: ColumnCache ,
x : i32 ,
y : i32 ,
z : i32 ) -> f32 {router_lava (self ,
cache ,
x as f64 ,
y as f64 ,
z as f64 ) } # [inline ] fn router_vein_toggle (& self ,
cache : & mut Self :: ColumnCache ,
x : i32 ,
y : i32 ,
z : i32 ) -> f32 {0.0 } # [inline ] fn router_vein_ridged (& self ,
cache : & mut Self :: ColumnCache ,
x : i32 ,
y : i32 ,
z : i32 ) -> f32 {0.0 } # [inline ] fn router_vein_gap (& self ,
cache : & mut Self :: ColumnCache ,
x : i32 ,
y : i32 ,
z : i32 ) -> f32 {0.0 } # [inline ] fn router_preliminary_surface_level (& self ,
cache : & mut Self :: ColumnCache ,
x : i32 ,
y : i32 ,
z : i32 ) -> f32 {router_preliminary_surface_level (self ,
cache ,
x as f64 ,
y as f64 ,
z as f64 ) } # [inline ] fn router_erosion (& self ,
cache : & mut Self :: ColumnCache ,
x : i32 ,
y : i32 ,
z : i32 ) -> f32 {router_erosion (self ,
cache ,
x as f64 ,
y as f64 ,
z as f64 ) } # [inline ] fn router_continentalness (& self ,
cache : & mut Self :: ColumnCache ,
x : i32 ,
y : i32 ,
z : i32 ) -> f32 {router_continentalness (self ,
cache ,
x as f64 ,
y as f64 ,
z as f64 ) } # [inline ] fn router_temperature (& self ,
cache : & mut Self :: ColumnCache ,
x : i32 ,
y : i32 ,
z : i32 ) -> f32 {router_temperature (self ,
cache ,
x as f64 ,
y as f64 ,
z as f64 ) } # [inline ] fn router_vegetation (& self ,
cache : & mut Self :: ColumnCache ,
x : i32 ,
y : i32 ,
z : i32 ) -> f32 {router_vegetation (self ,
cache ,
x as f64 ,
y as f64 ,
z as f64 ) } # [inline ] fn router_ridges (& self ,
cache : & mut Self :: ColumnCache ,
x : i32 ,
y : i32 ,
z : i32 ) -> f32 {router_ridges (self ,
cache ,
x as f64 ,
y as f64 ,
z as f64 ) } # [inline ] fn interpolated_count () -> usize {INTERPOLATED_COUNT } fn vein_interp_enabled () -> bool {VEIN_INTERP_ENABLED } # [inline ] fn final_density_nonpositive_channels () -> Option < & 'static [usize ] > {FINAL_DENSITY_NONPOSITIVE_CHANNELS } # [inline ] fn compute_noise_column (& self ,
x : i32 ,
block_ys : & [i32 ] ,
z : i32 ,
out : & mut [f32 ] ) {self . blended_noise . compute_column (x ,
block_ys ,
z ,
out ) ;
} # [inline ] fn fill_cell_corner_densities (& self ,
cache : & mut Self :: ColumnCache ,
x : i32 ,
y : i32 ,
z : i32 ,
blended_noise_value : f32 ,
out : & mut [f32 ] ) {fill_cell_corner_densities (self ,
cache ,
x ,
y ,
z ,
blended_noise_value ,
out ) } # [inline ] fn fill_cell_corner_densities_y_simd < const N : usize > (& self ,
cache : & mut Self :: ColumnCache ,
x : i32 ,
ys : [i32 ;
N ] ,
z : i32 ,
blended_noise_values : [f32 ;
N ] ,
out : & mut [f32 ] ) {fill_cell_corner_densities_y_simd :: < N > (self ,
cache ,
x ,
ys ,
z ,
blended_noise_values ,
out ) } # [inline ] fn combine_interpolated (& self ,
cache : & mut Self :: ColumnCache ,
interpolated : & [f32 ] ,
x : i32 ,
y : i32 ,
z : i32 ) -> f32 {combine_interpolated (self ,
cache ,
interpolated ,
x ,
y ,
z ) } # [inline ] fn combine_vein_toggle (& self ,
cache : & mut Self :: ColumnCache ,
interpolated : & [f32 ] ,
x : i32 ,
y : i32 ,
z : i32 ) -> f32 {combine_vein_toggle (self ,
cache ,
interpolated ,
x ,
y ,
z ) } # [inline ] fn combine_vein_ridged (& self ,
cache : & mut Self :: ColumnCache ,
interpolated : & [f32 ] ,
x : i32 ,
y : i32 ,
z : i32 ) -> f32 {combine_vein_ridged (self ,
cache ,
interpolated ,
x ,
y ,
z ) } fn surface_noise_ids () -> & 'static [& 'static str ] {& ["minecraft:surface" ,
"minecraft:surface_swamp" ,
"minecraft:packed_ice" ,
"minecraft:ice" ,
"minecraft:powder_snow" ,
"minecraft:calcite" ,
"minecraft:gravel" ,
"minecraft:sulfur_cave_gradient" ,
"minecraft:small_patch" ] } fn surface_gradient_ids () -> & 'static [& 'static str ] {& ["minecraft:bedrock_floor" ,
"minecraft:deepslate" ] } fn surface_rule_block_states () -> & 'static [steel_utils :: BlockStateId ] {{static BLOCK_STATES : std :: sync :: OnceLock < Box < [steel_utils :: BlockStateId ] >> = std :: sync :: OnceLock :: new () ;
BLOCK_STATES . get_or_init (|| {Box :: from ([steel_registry :: vanilla_blocks :: BEDROCK . default_state () ,
steel_registry :: vanilla_blocks :: COARSE_DIRT . default_state () ,
steel_registry :: vanilla_blocks :: GRASS_BLOCK . default_state () ,
steel_registry :: vanilla_blocks :: DIRT . default_state () ,
steel_registry :: vanilla_blocks :: WATER . default_state () ,
steel_registry :: vanilla_blocks :: ORANGE_TERRACOTTA . default_state () ,
steel_registry :: vanilla_blocks :: TERRACOTTA . default_state () ,
steel_registry :: vanilla_blocks :: RED_SANDSTONE . default_state () ,
steel_registry :: vanilla_blocks :: RED_SAND . default_state () ,
steel_registry :: vanilla_blocks :: WHITE_TERRACOTTA . default_state () ,
steel_registry :: vanilla_blocks :: STONE . default_state () ,
steel_registry :: vanilla_blocks :: GRAVEL . default_state () ,
steel_registry :: vanilla_blocks :: AIR . default_state () ,
steel_registry :: vanilla_blocks :: PACKED_ICE . default_state () ,
steel_registry :: vanilla_blocks :: ICE . default_state () ,
steel_registry :: vanilla_blocks :: SNOW_BLOCK . default_state () ,
steel_registry :: vanilla_blocks :: POWDER_SNOW . default_state () ,
steel_registry :: vanilla_blocks :: CALCITE . default_state () ,
steel_registry :: vanilla_blocks :: SANDSTONE . default_state () ,
steel_registry :: vanilla_blocks :: SAND . default_state () ,
steel_registry :: vanilla_blocks :: CINNABAR . default_state () ,
steel_registry :: vanilla_blocks :: SULFUR . default_state () ,
steel_registry :: vanilla_blocks :: MUD . default_state () ,
steel_registry :: vanilla_blocks :: PODZOL . default_state () ,
steel_registry :: vanilla_blocks :: MYCELIUM . default_state () ,
steel_registry :: vanilla_blocks :: DEEPSLATE . default_state () ] ) } ) } } fn surface_rule_uses_biome () -> bool {true } fn surface_rule_biome_sets () -> & 'static [Box < [u16 ] > ] {{static BIOME_SETS : std :: sync :: OnceLock < Box < [Box < [u16 ] > ] >> = std :: sync :: OnceLock :: new () ;
BIOME_SETS . get_or_init (|| Box :: from ([Box :: from ([steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: WOODED_BADLANDS ) as u16 ] ) ,
Box :: from ([steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: SWAMP ) as u16 ] ) ,
Box :: from ([steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: MANGROVE_SWAMP ) as u16 ] ) ,
Box :: from ([steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: BADLANDS ) as u16 ,
steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: ERODED_BADLANDS ) as u16 ,
steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: WOODED_BADLANDS ) as u16 ] ) ,
Box :: from ([steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: FROZEN_OCEAN ) as u16 ,
steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: DEEP_FROZEN_OCEAN ) as u16 ] ) ,
Box :: from ([steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: FROZEN_PEAKS ) as u16 ] ) ,
Box :: from ([steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: SNOWY_SLOPES ) as u16 ] ) ,
Box :: from ([steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: JAGGED_PEAKS ) as u16 ] ) ,
Box :: from ([steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: GROVE ) as u16 ] ) ,
Box :: from ([steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: STONY_PEAKS ) as u16 ] ) ,
Box :: from ([steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: STONY_SHORE ) as u16 ] ) ,
Box :: from ([steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: WINDSWEPT_HILLS ) as u16 ] ) ,
Box :: from ([steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: WARM_OCEAN ) as u16 ,
steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: BEACH ) as u16 ,
steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: SNOWY_BEACH ) as u16 ] ) ,
Box :: from ([steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: DESERT ) as u16 ] ) ,
Box :: from ([steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: DRIPSTONE_CAVES ) as u16 ] ) ,
Box :: from ([steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: SULFUR_CAVES ) as u16 ] ) ,
Box :: from ([steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: WINDSWEPT_SAVANNA ) as u16 ] ) ,
Box :: from ([steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: WINDSWEPT_GRAVELLY_HILLS ) as u16 ] ) ,
Box :: from ([steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: OLD_GROWTH_PINE_TAIGA ) as u16 ,
steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: OLD_GROWTH_SPRUCE_TAIGA ) as u16 ] ) ,
Box :: from ([steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: ICE_SPIKES ) as u16 ] ) ,
Box :: from ([steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: MUSHROOM_FIELDS ) as u16 ] ) ,
Box :: from ([steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: DAPPLED_FOREST ) as u16 ] ) ,
Box :: from ([steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: FROZEN_PEAKS ) as u16 ,
steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: JAGGED_PEAKS ) as u16 ] ) ,
Box :: from ([steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: WARM_OCEAN ) as u16 ,
steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: LUKEWARM_OCEAN ) as u16 ,
steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: DEEP_LUKEWARM_OCEAN ) as u16 ] ) ] ) ) } } fn surface_rule_below_preliminary_surface () -> & 'static steel_worldgen :: surface_partial :: PartialSurfaceRule {static RULE : std :: sync :: OnceLock < steel_worldgen :: surface_partial :: PartialSurfaceRule > = std :: sync :: OnceLock :: new () ;
RULE . get_or_init (|| {# [allow (unused_variables ) ] let __slots = steel_worldgen :: data :: slots () ;
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: VerticalGradient {true_at_and_below : (OverworldNoiseSettings :: MIN_Y + __slots . i32 [10 ] ) ,
false_at_and_above : (OverworldNoiseSettings :: MIN_Y + __slots . i32 [11 ] ) ,
} ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (0usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Opaque ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Opaque ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: AbovePreliminarySurface ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (0usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (1usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (1usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (1usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (2usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (3usize ) ] ) ) ) ] ) ) ) ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (1usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: YAtLeast (__slots . i32 [15 ] ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Not (Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: YAtLeast (__slots . i32 [16 ] ) ) ) ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (4usize ) ) ) ) ) ) ) ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (2usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: YAtLeast (__slots . i32 [17 ] ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Not (Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: YAtLeast (__slots . i32 [16 ] ) ) ) ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (4usize ) ) ) ) ) ) ) ) ) ) ) ) ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (3usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: YAtLeast (__slots . i32 [8 ] ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (5usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (6usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (6usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (6usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Opaque ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (7usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (8usize ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Not (Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ) ) ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (5usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (9usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (10usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (11usize ) ] ) ) ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: YAtLeast (__slots . i32 [16 ] ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Not (Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ) ) ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (5usize ) ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Opaque ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (9usize ) ) ) ) ) ) ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (4usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (12usize ) ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (5usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (13usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (13usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (14usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (15usize ) ) ) ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (6usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (10usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (16usize ) ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (15usize ) ) ) ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (7usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (10usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (15usize ) ) ) ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (8usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (16usize ) ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (15usize ) ) ) ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (9usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (17usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (10usize ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (10usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (10usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (11usize ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (10usize ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (11usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (10usize ) ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (12usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (18usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (19usize ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (13usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (18usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (19usize ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (14usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (10usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (15usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (20usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (21usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (20usize ) ) ) ) ] ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (10usize ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (2usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (22usize ) ) ) ) ] ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (16usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (10usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (1usize ) ) ) ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (17usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (10usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (11usize ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (10usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (2usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (3usize ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (10usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (11usize ) ] ) ) ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (18usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (1usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (23usize ) ) ) ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (19usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (15usize ) ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (20usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (24usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (21usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (1usize ) ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (2usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (3usize ) ] ) ) ) ] ) ) ) ] ) ) ) ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (4usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (4usize ) ) ) ) ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (5usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (13usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (13usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (14usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (15usize ) ) ) ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (6usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (10usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (16usize ) ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (15usize ) ) ) ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (7usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (10usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (8usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (16usize ) ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (3usize ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (9usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (17usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (10usize ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (10usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (10usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (11usize ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (10usize ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (11usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (10usize ) ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (12usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (18usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (19usize ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (13usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (18usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (19usize ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (14usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (10usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (15usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (20usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (21usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (20usize ) ) ) ) ] ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (10usize ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (2usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (22usize ) ) ) ) ] ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (16usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (10usize ) ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (17usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (10usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (11usize ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (10usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (3usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (10usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (11usize ) ] ) ) ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (3usize ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (12usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (18usize ) ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (13usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (18usize ) ) ) ) ) ) ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (22usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (10usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (23usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (18usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (19usize ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (10usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (11usize ) ] ) ) ) ] ) ) ) ) ) ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (15usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (20usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (21usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (20usize ) ) ) ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: VerticalGradient {true_at_and_below : __slots . i32 [10 ] ,
false_at_and_above : __slots . i32 [9 ] ,
} ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (25usize ) ) ) ) ] ) ) ) ] ) ) ) } ) } fn surface_rule_uses_preliminary_surface () -> bool {true } fn surface_rule_uses_surface_secondary () -> bool {true } fn surface_rule_uses_steep () -> bool {true } fn try_apply_surface_rule (ctx : & mut steel_worldgen :: surface :: SurfaceRuleContext < '_ > ,
) -> Option < steel_utils :: BlockStateId > {Self :: apply_surface_rule_impl (ctx ) } fn material_ore_vein_value_count () -> usize {4usize } fn material_ore_vein_value_height () -> usize {static VALUE_HEIGHT : std :: sync :: OnceLock < usize > = std :: sync :: OnceLock :: new () ;
* VALUE_HEIGHT . get_or_init (|| {let __slots = steel_worldgen :: data :: slots () ;
let __height = OverworldNoiseSettings :: HEIGHT as usize ;
for __relative_y in (0 .. __height ) . rev () {let Some (y ) = i32 :: try_from (__relative_y ) . ok () . and_then (| offset | OverworldNoiseSettings :: MIN_Y . checked_add (offset ) ) else {return __height ;
} ;
let _ = y ;
if ! ({let __value : Option < f32 > = match match (__slots . i32 [3 ] ) . checked_sub (__slots . i32 [2 ] ) {Some (__span ) if __span > 0 => y . clamp (__slots . i32 [2 ] ,
__slots . i32 [3 ] ) . checked_sub (__slots . i32 [2 ] ) . map (| __coordinate | {let __from : f32 = __slots . f32 [14 ] ;
__from + __coordinate as f32 * ((__slots . f32 [15 ] - __from ) / __span as f32 ) } ) ,
_ => None ,
} {Some (__input ) => {if __input >= __slots . f32 [4 ] && __input < __slots . f32 [151 ] {match None :: < f32 > {Some (__input ) => {if __input >= __slots . f32 [4 ] && __input < __slots . f32 [152 ] {match None :: < f32 > {Some (__input ) => {if __input >= __slots . f32 [4 ] && __input < __slots . f32 [152 ] {Some (__slots . f32 [60 ] ) } else {Some (__slots . f32 [13 ] ) } } None => None ,
} } else {Some (__slots . f32 [13 ] ) } } None => None ,
} } else {Some (__slots . f32 [13 ] ) } } None => None ,
} ;
__value . is_some_and (| __value | __value <= 0.0 ) } ) || ! ({let __value : Option < f32 > = match match (__slots . i32 [3 ] ) . checked_sub (__slots . i32 [2 ] ) {Some (__span ) if __span > 0 => y . clamp (__slots . i32 [2 ] ,
__slots . i32 [3 ] ) . checked_sub (__slots . i32 [2 ] ) . map (| __coordinate | {let __from : f32 = __slots . f32 [14 ] ;
__from + __coordinate as f32 * ((__slots . f32 [15 ] - __from ) / __span as f32 ) } ) ,
_ => None ,
} {Some (__input ) => {if __input >= __slots . f32 [17 ] && __input < __slots . f32 [154 ] {match None :: < f32 > {Some (__input ) => {if __input >= __slots . f32 [4 ] && __input < __slots . f32 [152 ] {match None :: < f32 > {Some (__input ) => {if __input >= __slots . f32 [4 ] && __input < __slots . f32 [152 ] {Some (__slots . f32 [60 ] ) } else {Some (__slots . f32 [13 ] ) } } None => None ,
} } else {Some (__slots . f32 [13 ] ) } } None => None ,
} } else {Some (__slots . f32 [13 ] ) } } None => None ,
} ;
__value . is_some_and (| __value | __value <= 0.0 ) } ) {return __relative_y + 1 ;
} } 0 } ) } fn fill_material_ore_vein_values (& self ,
cache : & mut Self :: ColumnCache ,
interpolated : & [f32 ] ,
x : i32 ,
y : i32 ,
z : i32 ,
out : & mut [f32 ] ,
) {out [0usize ] = combine_material_ore_vein_0_density (self ,
cache ,
interpolated ,
x ,
y ,
z ) as f32 ;
out [0usize + 1 ] = combine_material_ore_vein_0_richness (self ,
cache ,
interpolated ,
x ,
y ,
z ) as f32 ;
out [2usize ] = combine_material_ore_vein_1_density (self ,
cache ,
interpolated ,
x ,
y ,
z ) as f32 ;
out [2usize + 1 ] = combine_material_ore_vein_1_richness (self ,
cache ,
interpolated ,
x ,
y ,
z ) as f32 ;
} fn fill_prefilled_material_ore_vein_results (& self ,
cache : & mut Self :: ColumnCache ,
ore_veinifier : & steel_worldgen :: noise :: OreVeinifier ,
values : & [f32 ] ,
x : i32 ,
y : i32 ,
z : i32 ,
out : & mut [Option < steel_utils :: BlockStateId > ] ,
) {let ore_vein_states : & [[steel_utils :: BlockStateId ;
3 ] ] = {static ORE_VEIN_STATES : std :: sync :: OnceLock < Box < [[steel_utils :: BlockStateId ;
3 ] ] >> = std :: sync :: OnceLock :: new () ;
ORE_VEIN_STATES . get_or_init (|| Box :: from ([[steel_registry :: vanilla_blocks :: COPPER_ORE . default_state () ,
steel_registry :: vanilla_blocks :: RAW_COPPER_BLOCK . default_state () ,
steel_registry :: vanilla_blocks :: GRANITE . default_state () ,
] ,
[steel_registry :: vanilla_blocks :: DEEPSLATE_IRON_ORE . default_state () ,
steel_registry :: vanilla_blocks :: RAW_IRON_BLOCK . default_state () ,
steel_registry :: vanilla_blocks :: TUFF . default_state () ,
] ] ) ) } ;
if let Some (state ) = ore_veinifier . try_apply_material_rule (x ,
y ,
z ,
values [0usize ] ,
values [0usize + 1 ] ,
|| {cache . ensure (x ,
z ,
self ) ;
router_material_ore_vein_0_filler_gap (self ,
cache ,
x as f64 ,
y as f64 ,
z as f64 ) as f32 } ,
ore_vein_states [0usize ] [0 ] ,
ore_vein_states [0usize ] [1 ] ,
ore_vein_states [0usize ] [2 ] ,
self . slots . f32 [161 ] ,
) {out [0usize ] = Some (state ) ;
} if let Some (state ) = ore_veinifier . try_apply_material_rule (x ,
y ,
z ,
values [2usize ] ,
values [2usize + 1 ] ,
|| {cache . ensure (x ,
z ,
self ) ;
router_material_ore_vein_1_filler_gap (self ,
cache ,
x as f64 ,
y as f64 ,
z as f64 ) as f32 } ,
ore_vein_states [1usize ] [0 ] ,
ore_vein_states [1usize ] [1 ] ,
ore_vein_states [1usize ] [2 ] ,
self . slots . f32 [161 ] ,
) {out [1usize ] = Some (state ) ;
} } } impl OverworldNoises {# [doc = r" Apply this dimension's surface rule at the current context position." ] # [allow (clippy :: collapsible_if ,
clippy :: needless_return ,
clippy :: erasing_op ,
unused_comparisons ) ] fn apply_surface_rule_impl (ctx : & mut steel_worldgen :: surface :: SurfaceRuleContext < '_ > ,
) -> Option < steel_utils :: BlockStateId > {let __slots = steel_worldgen :: data :: slots () ;
if ctx . system . vertical_gradient (0usize ,
ctx . block_x ,
ctx . block_y ,
ctx . block_z ,
(OverworldNoiseSettings :: MIN_Y + __slots . i32 [10 ] ) ,
(OverworldNoiseSettings :: MIN_Y + __slots . i32 [11 ] ) ) {return Some (ctx . block_state (0usize ) ) ;
} if let Some (state ) = ctx . ore_vein_result (0usize ) {return Some (state ) ;
} if let Some (state ) = ctx . ore_vein_result (1usize ) {return Some (state ) ;
} if ctx . block_y >= ctx . min_surface_level {if ctx . stone_depth_above <= 1 + __slots . i32 [10 ] {if ctx . biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: WOODED_BADLANDS ) as u16 ) {if ctx . block_y >= __slots . i32 [12 ] + ctx . surface_depth * __slots . i32 [13 ] {if {let v = ctx . condition_noise (0usize ) ;
v >= __slots . f64 [21 ] && v <= __slots . f64 [22 ] } {return Some (ctx . block_state (1usize ) ) ;
} if {let v = ctx . condition_noise (0usize ) ;
v >= __slots . f64 [23 ] && v <= __slots . f64 [24 ] } {return Some (ctx . block_state (1usize ) ) ;
} if {let v = ctx . condition_noise (0usize ) ;
v >= __slots . f64 [25 ] && v <= __slots . f64 [26 ] } {return Some (ctx . block_state (1usize ) ) ;
} if ctx . water_height == i32 :: MIN || ctx . block_y >= ctx . water_height + __slots . i32 [14 ] + ctx . surface_depth * __slots . i32 [10 ] {return Some (ctx . block_state (2usize ) ) ;
} return Some (ctx . block_state (3usize ) ) ;
} } if ctx . biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: SWAMP ) as u16 ) {if ctx . block_y >= __slots . i32 [15 ] + ctx . surface_depth * __slots . i32 [10 ] {if ! (ctx . block_y >= __slots . i32 [16 ] + ctx . surface_depth * __slots . i32 [10 ] ) {if {let v = ctx . condition_noise (1usize ) ;
v >= __slots . f64 [11 ] && v <= __slots . f64 [27 ] } {return Some (ctx . block_state (4usize ) ) ;
} } } } if ctx . biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: MANGROVE_SWAMP ) as u16 ) {if ctx . block_y >= __slots . i32 [17 ] + ctx . surface_depth * __slots . i32 [10 ] {if ! (ctx . block_y >= __slots . i32 [16 ] + ctx . surface_depth * __slots . i32 [10 ] ) {if {let v = ctx . condition_noise (1usize ) ;
v >= __slots . f64 [11 ] && v <= __slots . f64 [27 ] } {return Some (ctx . block_state (4usize ) ) ;
} } } } } if ctx . biome_id () . is_some_and (| biome_id | (biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: BADLANDS ) as u16 || biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: ERODED_BADLANDS ) as u16 || biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: WOODED_BADLANDS ) as u16 ) ) {if ctx . stone_depth_above <= 1 + __slots . i32 [10 ] {if ctx . block_y >= __slots . i32 [8 ] + ctx . surface_depth * __slots . i32 [10 ] {return Some (ctx . block_state (5usize ) ) ;
} if ctx . block_y + ctx . stone_depth_above >= __slots . i32 [18 ] + ctx . surface_depth * __slots . i32 [19 ] {if {let v = ctx . condition_noise (0usize ) ;
v >= __slots . f64 [21 ] && v <= __slots . f64 [22 ] } {return Some (ctx . block_state (6usize ) ) ;
} if {let v = ctx . condition_noise (0usize ) ;
v >= __slots . f64 [23 ] && v <= __slots . f64 [24 ] } {return Some (ctx . block_state (6usize ) ) ;
} if {let v = ctx . condition_noise (0usize ) ;
v >= __slots . f64 [25 ] && v <= __slots . f64 [26 ] } {return Some (ctx . block_state (6usize ) ) ;
} return Some (ctx . system . get_band (ctx . block_x ,
ctx . block_y ,
ctx . block_z ) ) ;
} if ctx . water_height == i32 :: MIN || ctx . block_y >= ctx . water_height + __slots . i32 [14 ] + ctx . surface_depth * __slots . i32 [10 ] {if ctx . stone_depth_below <= 1 + __slots . i32 [10 ] {return Some (ctx . block_state (7usize ) ) ;
} return Some (ctx . block_state (8usize ) ) ;
} if ! (ctx . surface_depth <= 0 ) {return Some (ctx . block_state (5usize ) ) ;
} if ctx . water_height == i32 :: MIN || ctx . block_y + ctx . stone_depth_above >= ctx . water_height + __slots . i32 [20 ] + ctx . surface_depth * __slots . i32 [14 ] {return Some (ctx . block_state (9usize ) ) ;
} if ctx . stone_depth_below <= 1 + __slots . i32 [10 ] {return Some (ctx . block_state (10usize ) ) ;
} return Some (ctx . block_state (11usize ) ) ;
} if ctx . block_y + ctx . stone_depth_above >= __slots . i32 [16 ] + ctx . surface_depth * __slots . i32 [14 ] {if ctx . block_y >= __slots . i32 [16 ] + ctx . surface_depth * __slots . i32 [10 ] {if ! (ctx . block_y + ctx . stone_depth_above >= __slots . i32 [18 ] + ctx . surface_depth * __slots . i32 [19 ] ) {return Some (ctx . block_state (5usize ) ) ;
} } return Some (ctx . system . get_band (ctx . block_x ,
ctx . block_y ,
ctx . block_z ) ) ;
} if ctx . stone_depth_above <= 1 + __slots . i32 [10 ] + ctx . surface_depth {if ctx . water_height == i32 :: MIN || ctx . block_y + ctx . stone_depth_above >= ctx . water_height + __slots . i32 [20 ] + ctx . surface_depth * __slots . i32 [14 ] {return Some (ctx . block_state (9usize ) ) ;
} } } if ctx . stone_depth_above <= 1 + __slots . i32 [10 ] {if ctx . water_height == i32 :: MIN || ctx . block_y >= ctx . water_height + __slots . i32 [14 ] + ctx . surface_depth * __slots . i32 [10 ] {if ctx . biome_id () . is_some_and (| biome_id | (biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: FROZEN_OCEAN ) as u16 || biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: DEEP_FROZEN_OCEAN ) as u16 ) ) {if ctx . surface_depth <= 0 {return Some (ctx . block_state (12usize ) ) ;
} } if ctx . biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: FROZEN_PEAKS ) as u16 ) {if ctx . steep {return Some (ctx . block_state (13usize ) ) ;
} if {let v = ctx . condition_noise (2usize ) ;
v >= __slots . f64 [11 ] && v <= __slots . f64 [28 ] } {return Some (ctx . block_state (13usize ) ) ;
} if {let v = ctx . condition_noise (3usize ) ;
v >= __slots . f64 [11 ] && v <= __slots . f64 [29 ] } {return Some (ctx . block_state (14usize ) ) ;
} if ctx . water_height == i32 :: MIN || ctx . block_y >= ctx . water_height + __slots . i32 [14 ] + ctx . surface_depth * __slots . i32 [10 ] {return Some (ctx . block_state (15usize ) ) ;
} } if ctx . biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: SNOWY_SLOPES ) as u16 ) {if ctx . steep {return Some (ctx . block_state (10usize ) ) ;
} if {let v = ctx . condition_noise (4usize ) ;
v >= __slots . f64 [30 ] && v <= __slots . f64 [31 ] } {if ctx . water_height == i32 :: MIN || ctx . block_y >= ctx . water_height + __slots . i32 [14 ] + ctx . surface_depth * __slots . i32 [10 ] {return Some (ctx . block_state (16usize ) ) ;
} } if ctx . water_height == i32 :: MIN || ctx . block_y >= ctx . water_height + __slots . i32 [14 ] + ctx . surface_depth * __slots . i32 [10 ] {return Some (ctx . block_state (15usize ) ) ;
} } if ctx . biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: JAGGED_PEAKS ) as u16 ) {if ctx . steep {return Some (ctx . block_state (10usize ) ) ;
} if ctx . water_height == i32 :: MIN || ctx . block_y >= ctx . water_height + __slots . i32 [14 ] + ctx . surface_depth * __slots . i32 [10 ] {return Some (ctx . block_state (15usize ) ) ;
} } if ctx . biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: GROVE ) as u16 ) {if {let v = ctx . condition_noise (4usize ) ;
v >= __slots . f64 [30 ] && v <= __slots . f64 [31 ] } {if ctx . water_height == i32 :: MIN || ctx . block_y >= ctx . water_height + __slots . i32 [14 ] + ctx . surface_depth * __slots . i32 [10 ] {return Some (ctx . block_state (16usize ) ) ;
} } if ctx . water_height == i32 :: MIN || ctx . block_y >= ctx . water_height + __slots . i32 [14 ] + ctx . surface_depth * __slots . i32 [10 ] {return Some (ctx . block_state (15usize ) ) ;
} } if ctx . biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: STONY_PEAKS ) as u16 ) {if {let v = ctx . condition_noise (5usize ) ;
v >= __slots . f64 [32 ] && v <= __slots . f64 [33 ] } {return Some (ctx . block_state (17usize ) ) ;
} return Some (ctx . block_state (10usize ) ) ;
} if ctx . biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: STONY_SHORE ) as u16 ) {if {let v = ctx . condition_noise (6usize ) ;
v >= __slots . f64 [34 ] && v <= __slots . f64 [35 ] } {if ctx . stone_depth_below <= 1 + __slots . i32 [10 ] {return Some (ctx . block_state (10usize ) ) ;
} return Some (ctx . block_state (11usize ) ) ;
} return Some (ctx . block_state (10usize ) ) ;
} if ctx . biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: WINDSWEPT_HILLS ) as u16 ) {if {let v = ctx . condition_noise (0usize ) ;
v >= __slots . f64 [36 ] && v <= __slots . f64 [27 ] } {return Some (ctx . block_state (10usize ) ) ;
} } if ctx . biome_id () . is_some_and (| biome_id | (biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: WARM_OCEAN ) as u16 || biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: BEACH ) as u16 || biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: SNOWY_BEACH ) as u16 ) ) {if ctx . stone_depth_below <= 1 + __slots . i32 [10 ] {return Some (ctx . block_state (18usize ) ) ;
} return Some (ctx . block_state (19usize ) ) ;
} if ctx . biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: DESERT ) as u16 ) {if ctx . stone_depth_below <= 1 + __slots . i32 [10 ] {return Some (ctx . block_state (18usize ) ) ;
} return Some (ctx . block_state (19usize ) ) ;
} if ctx . biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: DRIPSTONE_CAVES ) as u16 ) {return Some (ctx . block_state (10usize ) ) ;
} if ctx . biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: SULFUR_CAVES ) as u16 ) {if {let v = ctx . condition_noise_3d (7usize ) ;
v >= __slots . f64 [37 ] && v <= __slots . f64 [38 ] } {return Some (ctx . block_state (20usize ) ) ;
} if {let v = ctx . condition_noise_3d (7usize ) ;
v >= __slots . f64 [11 ] && v <= __slots . f64 [39 ] } {return Some (ctx . block_state (21usize ) ) ;
} if {let v = ctx . condition_noise_3d (7usize ) ;
v >= __slots . f64 [39 ] && v <= __slots . f64 [27 ] } {return Some (ctx . block_state (20usize ) ) ;
} return Some (ctx . block_state (10usize ) ) ;
} if ctx . biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: MANGROVE_SWAMP ) as u16 ) {return Some (ctx . block_state (22usize ) ) ;
} if ctx . biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: WINDSWEPT_SAVANNA ) as u16 ) {if {let v = ctx . condition_noise (0usize ) ;
v >= __slots . f64 [40 ] && v <= __slots . f64 [27 ] } {return Some (ctx . block_state (10usize ) ) ;
} if {let v = ctx . condition_noise (0usize ) ;
v >= __slots . f64 [41 ] && v <= __slots . f64 [27 ] } {return Some (ctx . block_state (1usize ) ) ;
} } if ctx . biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: WINDSWEPT_GRAVELLY_HILLS ) as u16 ) {if {let v = ctx . condition_noise (0usize ) ;
v >= __slots . f64 [42 ] && v <= __slots . f64 [27 ] } {if ctx . stone_depth_below <= 1 + __slots . i32 [10 ] {return Some (ctx . block_state (10usize ) ) ;
} return Some (ctx . block_state (11usize ) ) ;
} if {let v = ctx . condition_noise (0usize ) ;
v >= __slots . f64 [36 ] && v <= __slots . f64 [27 ] } {return Some (ctx . block_state (10usize ) ) ;
} if {let v = ctx . condition_noise (0usize ) ;
v >= __slots . f64 [43 ] && v <= __slots . f64 [27 ] } {if ctx . water_height == i32 :: MIN || ctx . block_y >= ctx . water_height + __slots . i32 [14 ] + ctx . surface_depth * __slots . i32 [10 ] {return Some (ctx . block_state (2usize ) ) ;
} return Some (ctx . block_state (3usize ) ) ;
} if ctx . stone_depth_below <= 1 + __slots . i32 [10 ] {return Some (ctx . block_state (10usize ) ) ;
} return Some (ctx . block_state (11usize ) ) ;
} if ctx . biome_id () . is_some_and (| biome_id | (biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: OLD_GROWTH_PINE_TAIGA ) as u16 || biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: OLD_GROWTH_SPRUCE_TAIGA ) as u16 ) ) {if {let v = ctx . condition_noise (0usize ) ;
v >= __slots . f64 [40 ] && v <= __slots . f64 [27 ] } {return Some (ctx . block_state (1usize ) ) ;
} if {let v = ctx . condition_noise (0usize ) ;
v >= __slots . f64 [44 ] && v <= __slots . f64 [27 ] } {return Some (ctx . block_state (23usize ) ) ;
} } if ctx . biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: ICE_SPIKES ) as u16 ) {if ctx . water_height == i32 :: MIN || ctx . block_y >= ctx . water_height + __slots . i32 [14 ] + ctx . surface_depth * __slots . i32 [10 ] {return Some (ctx . block_state (15usize ) ) ;
} } if ctx . biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: MUSHROOM_FIELDS ) as u16 ) {return Some (ctx . block_state (24usize ) ) ;
} if ctx . biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: DAPPLED_FOREST ) as u16 ) {if {let v = ctx . condition_noise (8usize ) ;
v >= __slots . f64 [45 ] && v <= __slots . f64 [27 ] } {return Some (ctx . block_state (1usize ) ) ;
} } if ctx . water_height == i32 :: MIN || ctx . block_y >= ctx . water_height + __slots . i32 [14 ] + ctx . surface_depth * __slots . i32 [10 ] {return Some (ctx . block_state (2usize ) ) ;
} return Some (ctx . block_state (3usize ) ) ;
} } if ctx . water_height == i32 :: MIN || ctx . block_y + ctx . stone_depth_above >= ctx . water_height + __slots . i32 [20 ] + ctx . surface_depth * __slots . i32 [14 ] {if ctx . stone_depth_above <= 1 + __slots . i32 [10 ] {if ctx . biome_id () . is_some_and (| biome_id | (biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: FROZEN_OCEAN ) as u16 || biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: DEEP_FROZEN_OCEAN ) as u16 ) ) {if ctx . surface_depth <= 0 {return Some (ctx . block_state (4usize ) ) ;
} } } if ctx . stone_depth_above <= 1 + __slots . i32 [10 ] + ctx . surface_depth {if ctx . biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: FROZEN_PEAKS ) as u16 ) {if ctx . steep {return Some (ctx . block_state (13usize ) ) ;
} if {let v = ctx . condition_noise (2usize ) ;
v >= __slots . f64 [46 ] && v <= __slots . f64 [28 ] } {return Some (ctx . block_state (13usize ) ) ;
} if {let v = ctx . condition_noise (3usize ) ;
v >= __slots . f64 [47 ] && v <= __slots . f64 [29 ] } {return Some (ctx . block_state (14usize ) ) ;
} if ctx . water_height == i32 :: MIN || ctx . block_y >= ctx . water_height + __slots . i32 [14 ] + ctx . surface_depth * __slots . i32 [10 ] {return Some (ctx . block_state (15usize ) ) ;
} } if ctx . biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: SNOWY_SLOPES ) as u16 ) {if ctx . steep {return Some (ctx . block_state (10usize ) ) ;
} if {let v = ctx . condition_noise (4usize ) ;
v >= __slots . f64 [48 ] && v <= __slots . f64 [49 ] } {if ctx . water_height == i32 :: MIN || ctx . block_y >= ctx . water_height + __slots . i32 [14 ] + ctx . surface_depth * __slots . i32 [10 ] {return Some (ctx . block_state (16usize ) ) ;
} } if ctx . water_height == i32 :: MIN || ctx . block_y >= ctx . water_height + __slots . i32 [14 ] + ctx . surface_depth * __slots . i32 [10 ] {return Some (ctx . block_state (15usize ) ) ;
} } if ctx . biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: JAGGED_PEAKS ) as u16 ) {return Some (ctx . block_state (10usize ) ) ;
} if ctx . biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: GROVE ) as u16 ) {if {let v = ctx . condition_noise (4usize ) ;
v >= __slots . f64 [48 ] && v <= __slots . f64 [49 ] } {if ctx . water_height == i32 :: MIN || ctx . block_y >= ctx . water_height + __slots . i32 [14 ] + ctx . surface_depth * __slots . i32 [10 ] {return Some (ctx . block_state (16usize ) ) ;
} } return Some (ctx . block_state (3usize ) ) ;
} if ctx . biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: STONY_PEAKS ) as u16 ) {if {let v = ctx . condition_noise (5usize ) ;
v >= __slots . f64 [32 ] && v <= __slots . f64 [33 ] } {return Some (ctx . block_state (17usize ) ) ;
} return Some (ctx . block_state (10usize ) ) ;
} if ctx . biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: STONY_SHORE ) as u16 ) {if {let v = ctx . condition_noise (6usize ) ;
v >= __slots . f64 [34 ] && v <= __slots . f64 [35 ] } {if ctx . stone_depth_below <= 1 + __slots . i32 [10 ] {return Some (ctx . block_state (10usize ) ) ;
} return Some (ctx . block_state (11usize ) ) ;
} return Some (ctx . block_state (10usize ) ) ;
} if ctx . biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: WINDSWEPT_HILLS ) as u16 ) {if {let v = ctx . condition_noise (0usize ) ;
v >= __slots . f64 [36 ] && v <= __slots . f64 [27 ] } {return Some (ctx . block_state (10usize ) ) ;
} } if ctx . biome_id () . is_some_and (| biome_id | (biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: WARM_OCEAN ) as u16 || biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: BEACH ) as u16 || biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: SNOWY_BEACH ) as u16 ) ) {if ctx . stone_depth_below <= 1 + __slots . i32 [10 ] {return Some (ctx . block_state (18usize ) ) ;
} return Some (ctx . block_state (19usize ) ) ;
} if ctx . biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: DESERT ) as u16 ) {if ctx . stone_depth_below <= 1 + __slots . i32 [10 ] {return Some (ctx . block_state (18usize ) ) ;
} return Some (ctx . block_state (19usize ) ) ;
} if ctx . biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: DRIPSTONE_CAVES ) as u16 ) {return Some (ctx . block_state (10usize ) ) ;
} if ctx . biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: SULFUR_CAVES ) as u16 ) {if {let v = ctx . condition_noise_3d (7usize ) ;
v >= __slots . f64 [37 ] && v <= __slots . f64 [38 ] } {return Some (ctx . block_state (20usize ) ) ;
} if {let v = ctx . condition_noise_3d (7usize ) ;
v >= __slots . f64 [11 ] && v <= __slots . f64 [39 ] } {return Some (ctx . block_state (21usize ) ) ;
} if {let v = ctx . condition_noise_3d (7usize ) ;
v >= __slots . f64 [39 ] && v <= __slots . f64 [27 ] } {return Some (ctx . block_state (20usize ) ) ;
} return Some (ctx . block_state (10usize ) ) ;
} if ctx . biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: MANGROVE_SWAMP ) as u16 ) {return Some (ctx . block_state (22usize ) ) ;
} if ctx . biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: WINDSWEPT_SAVANNA ) as u16 ) {if {let v = ctx . condition_noise (0usize ) ;
v >= __slots . f64 [40 ] && v <= __slots . f64 [27 ] } {return Some (ctx . block_state (10usize ) ) ;
} } if ctx . biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: WINDSWEPT_GRAVELLY_HILLS ) as u16 ) {if {let v = ctx . condition_noise (0usize ) ;
v >= __slots . f64 [42 ] && v <= __slots . f64 [27 ] } {if ctx . stone_depth_below <= 1 + __slots . i32 [10 ] {return Some (ctx . block_state (10usize ) ) ;
} return Some (ctx . block_state (11usize ) ) ;
} if {let v = ctx . condition_noise (0usize ) ;
v >= __slots . f64 [36 ] && v <= __slots . f64 [27 ] } {return Some (ctx . block_state (10usize ) ) ;
} if {let v = ctx . condition_noise (0usize ) ;
v >= __slots . f64 [43 ] && v <= __slots . f64 [27 ] } {return Some (ctx . block_state (3usize ) ) ;
} if ctx . stone_depth_below <= 1 + __slots . i32 [10 ] {return Some (ctx . block_state (10usize ) ) ;
} return Some (ctx . block_state (11usize ) ) ;
} return Some (ctx . block_state (3usize ) ) ;
} if ctx . biome_id () . is_some_and (| biome_id | (biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: WARM_OCEAN ) as u16 || biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: BEACH ) as u16 || biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: SNOWY_BEACH ) as u16 ) ) {if {let extra = ((ctx . surface_secondary + 1.0 ) / 2.0 * __slots . i32 [21 ] as f64 ) as i32 ;
ctx . stone_depth_above <= 1 + __slots . i32 [10 ] + ctx . surface_depth + extra } {return Some (ctx . block_state (18usize ) ) ;
} } if ctx . biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: DESERT ) as u16 ) {if {let extra = ((ctx . surface_secondary + 1.0 ) / 2.0 * __slots . i32 [1 ] as f64 ) as i32 ;
ctx . stone_depth_above <= 1 + __slots . i32 [10 ] + ctx . surface_depth + extra } {return Some (ctx . block_state (18usize ) ) ;
} } } if ctx . stone_depth_above <= 1 + __slots . i32 [10 ] {if ctx . biome_id () . is_some_and (| biome_id | (biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: FROZEN_PEAKS ) as u16 || biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: JAGGED_PEAKS ) as u16 ) ) {return Some (ctx . block_state (10usize ) ) ;
} if ctx . biome_id () . is_some_and (| biome_id | (biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: WARM_OCEAN ) as u16 || biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: LUKEWARM_OCEAN ) as u16 || biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: DEEP_LUKEWARM_OCEAN ) as u16 ) ) {if ctx . stone_depth_below <= 1 + __slots . i32 [10 ] {return Some (ctx . block_state (18usize ) ) ;
} return Some (ctx . block_state (19usize ) ) ;
} if ctx . stone_depth_below <= 1 + __slots . i32 [10 ] {return Some (ctx . block_state (10usize ) ) ;
} return Some (ctx . block_state (11usize ) ) ;
} } if ctx . biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: SULFUR_CAVES ) as u16 ) {if {let v = ctx . condition_noise_3d (7usize ) ;
v >= __slots . f64 [37 ] && v <= __slots . f64 [38 ] } {return Some (ctx . block_state (20usize ) ) ;
} if {let v = ctx . condition_noise_3d (7usize ) ;
v >= __slots . f64 [11 ] && v <= __slots . f64 [39 ] } {return Some (ctx . block_state (21usize ) ) ;
} if {let v = ctx . condition_noise_3d (7usize ) ;
v >= __slots . f64 [39 ] && v <= __slots . f64 [27 ] } {return Some (ctx . block_state (20usize ) ) ;
} } if ctx . system . vertical_gradient (1usize ,
ctx . block_x ,
ctx . block_y ,
ctx . block_z ,
__slots . i32 [10 ] ,
__slots . i32 [9 ] ) {return Some (ctx . block_state (25usize ) ) ;
} None } } 