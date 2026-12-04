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
# [doc = r" All noise generators needed by this dimension's density functions." ] # [doc = r"" ] # [doc = r" Created at runtime from a seed via the `create` method." ] pub struct NetherNoises {pub n_nether__temperature : NormalNoise ,
pub n_nether__vegetation : NormalNoise ,
pub blended_noise : steel_worldgen :: noise :: BlendedNoise ,
# [doc = r" Datapack numbers, copied from the installed worldgen data." ] pub slots : steel_worldgen :: data :: Slots ,
# [doc = r" Values derived from `slots`, see `derived_values`." ] pub derived : [f32 ;
0 ] ,
} impl NetherNoises {# [doc = r" Create all noise generators from a world seed, positional splitter, and noise parameters." ] # [doc = r"" ] # [doc = r" # Panics" ] # [doc = r" If `steel_worldgen::data::install` has not been called." ] pub fn create (seed : u64 ,
splitter : & RandomSplitter ,
params : & rustc_hash :: FxHashMap < String ,
steel_worldgen :: density :: NoiseParameters > ,
) -> Self {let _ = seed ;
let slots = steel_worldgen :: data :: slots () ;
let blended_noise_parameters = Self :: blended_noise_parameters (slots ) ;
Self {n_nether__temperature : {let p = params . get ("minecraft:nether/temperature" ) . expect (concat ! ("missing noise params: " ,
"minecraft:nether/temperature" ) ) ;
p . create (splitter ,
"minecraft:nether/temperature" ) } ,
n_nether__vegetation : {let p = params . get ("minecraft:nether/vegetation" ) . expect (concat ! ("missing noise params: " ,
"minecraft:nether/vegetation" ) ) ;
p . create (splitter ,
"minecraft:nether/vegetation" ) } ,
blended_noise : {let mut rng = steel_worldgen :: random :: RandomSource :: Legacy (steel_worldgen :: random :: legacy_random :: LegacyRandom :: from_seed (seed ) ) ;
steel_worldgen :: noise :: BlendedNoise :: new (& mut rng ,
blended_noise_parameters [0 ] ,
blended_noise_parameters [1 ] ,
blended_noise_parameters [2 ] ,
blended_noise_parameters [3 ] ,
blended_noise_parameters [4 ] ,
) } ,
slots : * slots ,
derived : Self :: derived_values (slots ) ,
} } # [doc = r" Values derived from datapack numbers (static bounds used to" ] # [doc = r" skip branches), computed from `slots`." ] # [must_use ] pub fn derived_values (slots : & steel_worldgen :: data :: Slots ) -> [f32 ;
0 ] {let _ = slots ;
[] } # [doc = r" `old_blended_noise` parameters: xz scale, y scale, xz factor," ] # [doc = r" y factor, smear scale multiplier." ] # [must_use ] pub fn blended_noise_parameters (slots : & steel_worldgen :: data :: Slots ) -> [f64 ;
5 ] {[slots . f64 [10 ] ,
slots . f64 [50 ] ,
slots . f64 [19 ] ,
slots . f64 [51 ] ,
slots . f64 [12 ] ] } } # [doc = r" Column-level cache for xz-only density function results." ] # [doc = r"" ] # [doc = r" Supports two modes:" ] # [doc = r" - **Grid mode** (`init_grid()` called): Pre-computes a 2D grid of all" ] # [doc = r"   in-chunk quart positions. `ensure()` does O(1) grid lookups for exact" ] # [doc = r"   grid points and evaluates other positions on the fly." ] # [doc = r" - **No-grid mode** (default): Single-entry lazy cache that recomputes" ] # [doc = r"   when the exact coordinates change." ] # [derive (Clone ) ] pub struct NetherColumnCache {# [doc = r" Raw x block coordinate (for non-flat router functions)." ] pub x : i32 ,
# [doc = r" Raw z block coordinate (for non-flat router functions)." ] pub z : i32 ,
# [doc = r" X coordinate used to evaluate the cached values." ] qx : i32 ,
# [doc = r" Z coordinate used to evaluate the cached values." ] qz : i32 ,
valid : bool ,
grid_first_quart_x : i32 ,
grid_first_quart_z : i32 ,
has_grid : bool ,
pub router_continentalness : f32 ,
pub router_depth : f32 ,
pub router_erosion : f32 ,
pub router_ridges : f32 ,
pub router_temperature : f32 ,
pub router_vegetation : f32 ,
grid_router_continentalness : [f32 ;
25 ] ,
grid_router_depth : [f32 ;
25 ] ,
grid_router_erosion : [f32 ;
25 ] ,
grid_router_ridges : [f32 ;
25 ] ,
grid_router_temperature : [f32 ;
25 ] ,
grid_router_vegetation : [f32 ;
25 ] ,
} impl NetherColumnCache {# [doc = r" Grid side length (quart positions per axis)." ] const GRID_SIDE : i32 = 5 ;
# [doc = r" Create a new column cache without a pre-computed grid." ] # [must_use ] pub fn new () -> Self {Self {x : 0 ,
z : 0 ,
qx : i32 :: MIN ,
qz : i32 :: MIN ,
valid : false ,
grid_first_quart_x : 0 ,
grid_first_quart_z : 0 ,
has_grid : false ,
router_continentalness : 0.0 ,
router_depth : 0.0 ,
router_erosion : 0.0 ,
router_ridges : 0.0 ,
router_temperature : 0.0 ,
router_vegetation : 0.0 ,
grid_router_continentalness : [0.0 ;
25 ] ,
grid_router_depth : [0.0 ;
25 ] ,
grid_router_erosion : [0.0 ;
25 ] ,
grid_router_ridges : [0.0 ;
25 ] ,
grid_router_temperature : [0.0 ;
25 ] ,
grid_router_vegetation : [0.0 ;
25 ] ,
} } # [doc = r" Pre-compute flat-cached values for all quart positions in a chunk." ] # [doc = r"" ] # [doc = r" After this call, `ensure()` for matching grid points copies from" ] # [doc = r" the grid (O(1)). Other positions are evaluated at their exact" ] # [doc = r" coordinates." ] pub fn init_grid (& mut self ,
chunk_block_x : i32 ,
chunk_block_z : i32 ,
noises : & NetherNoises ) {self . grid_first_quart_x = chunk_block_x >> 2 ;
self . grid_first_quart_z = chunk_block_z >> 2 ;
self . has_grid = true ;
self . valid = false ;
for rel_z in 0 .. Self :: GRID_SIDE {for rel_x in 0 .. Self :: GRID_SIDE {let x = ((self . grid_first_quart_x + rel_x ) << 2 ) as f64 ;
let z = ((self . grid_first_quart_z + rel_z ) << 2 ) as f64 ;
let idx = (rel_z * Self :: GRID_SIDE + rel_x ) as usize ;
let val = compute_router_continentalness (noises ,
& * self ,
x ,
z ) ;
self . router_continentalness = val ;
let val = compute_router_depth (noises ,
& * self ,
x ,
z ) ;
self . router_depth = val ;
let val = compute_router_erosion (noises ,
& * self ,
x ,
z ) ;
self . router_erosion = val ;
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
self . grid_router_depth [idx ] = self . router_depth ;
self . grid_router_erosion [idx ] = self . router_erosion ;
self . grid_router_ridges [idx ] = self . router_ridges ;
self . grid_router_temperature [idx ] = self . router_temperature ;
self . grid_router_vegetation [idx ] = self . router_vegetation ;
} } } # [doc = r" Ensure the cache is populated for the given `(x, z)` block coordinates." ] # [doc = r"" ] # [doc = r" Grid-aligned in-bounds positions load from the pre-computed grid." ] # [doc = r" Every other position is evaluated at its exact coordinates." ] pub fn ensure (& mut self ,
x : i32 ,
z : i32 ,
noises : & NetherNoises ) {self . x = x ;
self . z = z ;
let quart_x = x >> 2 ;
let quart_z = z >> 2 ;
if self . has_grid {let rel_x = quart_x - self . grid_first_quart_x ;
let rel_z = quart_z - self . grid_first_quart_z ;
if x & 3 == 0 && z & 3 == 0 && rel_x >= 0 && rel_z >= 0 && rel_x < Self :: GRID_SIDE && rel_z < Self :: GRID_SIDE {let eval_x = quart_x << 2 ;
let eval_z = quart_z << 2 ;
if self . valid && self . qx == eval_x && self . qz == eval_z {return ;
} let idx = (rel_z * Self :: GRID_SIDE + rel_x ) as usize ;
self . router_continentalness = self . grid_router_continentalness [idx ] ;
self . router_depth = self . grid_router_depth [idx ] ;
self . router_erosion = self . grid_router_erosion [idx ] ;
self . router_ridges = self . grid_router_ridges [idx ] ;
self . router_temperature = self . grid_router_temperature [idx ] ;
self . router_vegetation = self . grid_router_vegetation [idx ] ;
self . qx = eval_x ;
self . qz = eval_z ;
self . valid = true ;
return ;
} if self . valid && self . qx == x && self . qz == z {return ;
} self . qx = x ;
self . qz = z ;
let x = x as f64 ;
let z = z as f64 ;
let val = compute_router_continentalness (noises ,
& * self ,
x ,
z ) ;
self . router_continentalness = val ;
let val = compute_router_depth (noises ,
& * self ,
x ,
z ) ;
self . router_depth = val ;
let val = compute_router_erosion (noises ,
& * self ,
x ,
z ) ;
self . router_erosion = val ;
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
self . valid = true ;
return ;
} if self . valid && self . qx == x && self . qz == z {return ;
} self . qx = x ;
self . qz = z ;
let x = x as f64 ;
let z = z as f64 ;
let val = compute_router_continentalness (noises ,
& * self ,
x ,
z ) ;
self . router_continentalness = val ;
let val = compute_router_depth (noises ,
& * self ,
x ,
z ) ;
self . router_depth = val ;
let val = compute_router_erosion (noises ,
& * self ,
x ,
z ) ;
self . router_erosion = val ;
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
self . valid = true ;
} } # [doc = "`minecraft:nether/base_3d_noise`" ] # [inline ] fn compute_nether__base_3d_noise (noises : & NetherNoises ,
cache : & NetherColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {(noises . blended_noise . compute (x ,
y ,
z ) as f32 ) as f32 } # [inline ] fn compute_nether__base_3d_noise_simd < const N : usize > (noises : & NetherNoises ,
cache : & NetherColumnCache ,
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
} Simd :: from_array (__values ) } } # [doc = r" Whether any aquifer router needs prepared column values." ] pub const AQUIFER_NEEDS_COLUMN_CACHE : bool = true ;
# [inline ] fn compute_router_continentalness (noises : & NetherNoises ,
cache : & NetherColumnCache ,
x : f64 ,
z : f64 ) -> f32 {(noises . slots . f32 [4 ] ) as f32 } # [doc = "Noise router entry: `continentalness`" ] # [inline ] pub fn router_continentalness (noises : & NetherNoises ,
cache : & NetherColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {cache . router_continentalness } # [inline ] fn compute_router_depth (noises : & NetherNoises ,
cache : & NetherColumnCache ,
x : f64 ,
z : f64 ) -> f32 {(noises . slots . f32 [4 ] ) as f32 } # [doc = "Noise router entry: `depth`" ] # [inline ] pub fn router_depth (noises : & NetherNoises ,
cache : & NetherColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {cache . router_depth } # [inline ] fn compute_router_erosion (noises : & NetherNoises ,
cache : & NetherColumnCache ,
x : f64 ,
z : f64 ) -> f32 {(noises . slots . f32 [4 ] ) as f32 } # [doc = "Noise router entry: `erosion`" ] # [inline ] pub fn router_erosion (noises : & NetherNoises ,
cache : & NetherColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {cache . router_erosion } # [doc = "Noise router entry: `final_density`" ] # [inline ] pub fn router_final_density (noises : & NetherNoises ,
cache : & NetherColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {let x = cache . x as f64 ;
let z = cache . z as f64 ;
(((({let c = ((((((({let __lerp_alpha = ({let __coordinate = (y as i32 ) . clamp (noises . slots . i32 [22 ] ,
noises . slots . i32 [23 ] ) - noises . slots . i32 [22 ] ;
noises . slots . f32 [4 ] + __coordinate as f32 * ((noises . slots . f32 [6 ] - noises . slots . f32 [4 ] ) / (noises . slots . i32 [23 ] - noises . slots . i32 [22 ] ) as f32 ) } ) as f32 ;
if __lerp_alpha == 0.0 {(noises . slots . f32 [162 ] ) as f32 } else if __lerp_alpha == 1.0 {({let __lerp_alpha = ({let __coordinate = (y as i32 ) . clamp (noises . slots . i32 [24 ] ,
noises . slots . i32 [25 ] ) - noises . slots . i32 [24 ] ;
noises . slots . f32 [6 ] + __coordinate as f32 * ((noises . slots . f32 [4 ] - noises . slots . f32 [6 ] ) / (noises . slots . i32 [25 ] - noises . slots . i32 [24 ] ) as f32 ) } ) as f32 ;
if __lerp_alpha == 0.0 {(noises . slots . f32 [163 ] ) as f32 } else if __lerp_alpha == 1.0 {(compute_nether__base_3d_noise (noises ,
cache ,
x ,
y ,
z ) ) as f32 } else {let __lerp_first = (noises . slots . f32 [163 ] ) as f32 ;
__lerp_first + __lerp_alpha * (((compute_nether__base_3d_noise (noises ,
cache ,
x ,
y ,
z ) ) as f32 ) - __lerp_first ) } } ) as f32 } else {let __lerp_first = (noises . slots . f32 [162 ] ) as f32 ;
__lerp_first + __lerp_alpha * ((({let __lerp_alpha = ({let __coordinate = (y as i32 ) . clamp (noises . slots . i32 [24 ] ,
noises . slots . i32 [25 ] ) - noises . slots . i32 [24 ] ;
noises . slots . f32 [6 ] + __coordinate as f32 * ((noises . slots . f32 [4 ] - noises . slots . f32 [6 ] ) / (noises . slots . i32 [25 ] - noises . slots . i32 [24 ] ) as f32 ) } ) as f32 ;
if __lerp_alpha == 0.0 {(noises . slots . f32 [163 ] ) as f32 } else if __lerp_alpha == 1.0 {(compute_nether__base_3d_noise (noises ,
cache ,
x ,
y ,
z ) ) as f32 } else {let __lerp_first = (noises . slots . f32 [163 ] ) as f32 ;
__lerp_first + __lerp_alpha * (((compute_nether__base_3d_noise (noises ,
cache ,
x ,
y ,
z ) ) as f32 ) - __lerp_first ) } } ) as f32 ) - __lerp_first ) } } ) as f32 ) as f32 ) * ((noises . slots . f32 [147 ] ) as f32 ) ) ) as f32 ) as f32 ) . clamp (- 1.0 ,
1.0 ) ;
c / 2.0 - c * c * c / 24.0 } ) as f32 ) + ((noises . slots . f32 [4 ] ) as f32 ) ) ) as f32 } # [inline ] fn compute_router_ridges (noises : & NetherNoises ,
cache : & NetherColumnCache ,
x : f64 ,
z : f64 ) -> f32 {(noises . slots . f32 [4 ] ) as f32 } # [doc = "Noise router entry: `ridges`" ] # [inline ] pub fn router_ridges (noises : & NetherNoises ,
cache : & NetherColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {cache . router_ridges } # [inline ] fn compute_router_temperature (noises : & NetherNoises ,
cache : & NetherColumnCache ,
x : f64 ,
z : f64 ) -> f32 {(noises . n_nether__temperature . get_value_xz (x * noises . slots . f64 [10 ] ,
z * noises . slots . f64 [10 ] ) ) as f32 } # [doc = "Noise router entry: `temperature`" ] # [inline ] pub fn router_temperature (noises : & NetherNoises ,
cache : & NetherColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {cache . router_temperature } # [inline ] fn compute_router_vegetation (noises : & NetherNoises ,
cache : & NetherColumnCache ,
x : f64 ,
z : f64 ) -> f32 {(noises . n_nether__vegetation . get_value_xz (x * noises . slots . f64 [10 ] ,
z * noises . slots . f64 [10 ] ) ) as f32 } # [doc = "Noise router entry: `vegetation`" ] # [inline ] pub fn router_vegetation (noises : & NetherNoises ,
cache : & NetherColumnCache ,
x : f64 ,
y : f64 ,
z : f64 ) -> f32 {cache . router_vegetation } # [doc = r" Total number of independently interpolated channels across all" ] # [doc = r" router entries (final_density + vein_toggle + vein_ridged)." ] pub const INTERPOLATED_COUNT : usize = 1 ;
# [doc = r" Whether vein functions have interpolation channels." ] pub const VEIN_INTERP_ENABLED : bool = false ;
# [doc = r" Channels that, when `<= 0` at a block, prove its combined final" ] # [doc = r" density is not positive. Check actual interpolated block values." ] pub const FINAL_DENSITY_NONPOSITIVE_CHANNELS : Option < & [usize ] > = Some (& [0 ] ) ;
# [doc = r" Evaluate the inner functions of all `Interpolated` markers at a cell corner." ] # [doc = r"" ] # [doc = r" `out` must have length `INTERPOLATED_COUNT`." ] # [expect (unused_variables ,
reason = "generated function has a fixed signature; blended_noise_value is unused in dimensions without blended noise" ) ] pub fn fill_cell_corner_densities (noises : & NetherNoises ,
cache : & NetherColumnCache ,
x : i32 ,
y : i32 ,
z : i32 ,
blended_noise_value : f32 ,
out : & mut [f32 ] ,
) {let x = cache . x as f64 ;
let z = cache . z as f64 ;
let y = y as f64 ;
out [0 ] = ((((({let __lerp_alpha = ({let __coordinate = (y as i32 ) . clamp (noises . slots . i32 [22 ] ,
noises . slots . i32 [23 ] ) - noises . slots . i32 [22 ] ;
noises . slots . f32 [4 ] + __coordinate as f32 * ((noises . slots . f32 [6 ] - noises . slots . f32 [4 ] ) / (noises . slots . i32 [23 ] - noises . slots . i32 [22 ] ) as f32 ) } ) as f32 ;
if __lerp_alpha == 0.0 {(noises . slots . f32 [162 ] ) as f32 } else if __lerp_alpha == 1.0 {({let __lerp_alpha = ({let __coordinate = (y as i32 ) . clamp (noises . slots . i32 [24 ] ,
noises . slots . i32 [25 ] ) - noises . slots . i32 [24 ] ;
noises . slots . f32 [6 ] + __coordinate as f32 * ((noises . slots . f32 [4 ] - noises . slots . f32 [6 ] ) / (noises . slots . i32 [25 ] - noises . slots . i32 [24 ] ) as f32 ) } ) as f32 ;
if __lerp_alpha == 0.0 {(noises . slots . f32 [163 ] ) as f32 } else if __lerp_alpha == 1.0 {((blended_noise_value as f32 ) as f32 ) as f32 } else {let __lerp_first = (noises . slots . f32 [163 ] ) as f32 ;
__lerp_first + __lerp_alpha * ((((blended_noise_value as f32 ) as f32 ) as f32 ) - __lerp_first ) } } ) as f32 } else {let __lerp_first = (noises . slots . f32 [162 ] ) as f32 ;
__lerp_first + __lerp_alpha * ((({let __lerp_alpha = ({let __coordinate = (y as i32 ) . clamp (noises . slots . i32 [24 ] ,
noises . slots . i32 [25 ] ) - noises . slots . i32 [24 ] ;
noises . slots . f32 [6 ] + __coordinate as f32 * ((noises . slots . f32 [4 ] - noises . slots . f32 [6 ] ) / (noises . slots . i32 [25 ] - noises . slots . i32 [24 ] ) as f32 ) } ) as f32 ;
if __lerp_alpha == 0.0 {(noises . slots . f32 [163 ] ) as f32 } else if __lerp_alpha == 1.0 {((blended_noise_value as f32 ) as f32 ) as f32 } else {let __lerp_first = (noises . slots . f32 [163 ] ) as f32 ;
__lerp_first + __lerp_alpha * ((((blended_noise_value as f32 ) as f32 ) as f32 ) - __lerp_first ) } } ) as f32 ) - __lerp_first ) } } ) as f32 ) as f32 ) * ((noises . slots . f32 [147 ] ) as f32 ) ) ) as f32 ;
} # [doc = r" SIMD form of [`fill_cell_corner_densities`] with a generic" ] # [doc = r" compile-time batch width." ] # [inline ] pub fn fill_cell_corner_densities_y_simd < const N : usize > (noises : & NetherNoises ,
cache : & NetherColumnCache ,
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
let __values_simd_0 = ((({let __lerp_alpha = {let __coordinate = ys . cast :: < i32 > () . simd_max (Simd :: splat (noises . slots . i32 [22 ] ) ) . simd_min (Simd :: splat (noises . slots . i32 [23 ] ) ) - Simd :: splat (noises . slots . i32 [22 ] ) ;
Simd :: < f32 ,
N > :: splat (noises . slots . f32 [4 ] ) + __coordinate . cast :: < f32 > () * Simd :: < f32 ,
N > :: splat ((noises . slots . f32 [6 ] - noises . slots . f32 [4 ] ) / (noises . slots . i32 [23 ] - noises . slots . i32 [22 ] ) as f32 ) } ;
let __zero = __lerp_alpha . simd_eq (Simd :: < f32 ,
N > :: splat (0.0 ) ) ;
let __one = __lerp_alpha . simd_eq (Simd :: < f32 ,
N > :: splat (1.0 ) ) ;
if __zero . all () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [162 ] ) } else if __one . all () {{let __lerp_alpha = {let __coordinate = ys . cast :: < i32 > () . simd_max (Simd :: splat (noises . slots . i32 [24 ] ) ) . simd_min (Simd :: splat (noises . slots . i32 [25 ] ) ) - Simd :: splat (noises . slots . i32 [24 ] ) ;
Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) + __coordinate . cast :: < f32 > () * Simd :: < f32 ,
N > :: splat ((noises . slots . f32 [4 ] - noises . slots . f32 [6 ] ) / (noises . slots . i32 [25 ] - noises . slots . i32 [24 ] ) as f32 ) } ;
let __zero = __lerp_alpha . simd_eq (Simd :: < f32 ,
N > :: splat (0.0 ) ) ;
let __one = __lerp_alpha . simd_eq (Simd :: < f32 ,
N > :: splat (1.0 ) ) ;
if __zero . all () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [163 ] ) } else if __one . all () {blended_noise_value_v } else {let __lerp_first = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [163 ] ) ;
let __lerp_second = blended_noise_value_v ;
let __lerp_value = __lerp_first + __lerp_alpha * (__lerp_second - __lerp_first ) ;
__zero . select (__lerp_first ,
__one . select (__lerp_second ,
__lerp_value ) ) } } } else {let __lerp_first = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [162 ] ) ;
let __lerp_second = {let __lerp_alpha = {let __coordinate = ys . cast :: < i32 > () . simd_max (Simd :: splat (noises . slots . i32 [24 ] ) ) . simd_min (Simd :: splat (noises . slots . i32 [25 ] ) ) - Simd :: splat (noises . slots . i32 [24 ] ) ;
Simd :: < f32 ,
N > :: splat (noises . slots . f32 [6 ] ) + __coordinate . cast :: < f32 > () * Simd :: < f32 ,
N > :: splat ((noises . slots . f32 [4 ] - noises . slots . f32 [6 ] ) / (noises . slots . i32 [25 ] - noises . slots . i32 [24 ] ) as f32 ) } ;
let __zero = __lerp_alpha . simd_eq (Simd :: < f32 ,
N > :: splat (0.0 ) ) ;
let __one = __lerp_alpha . simd_eq (Simd :: < f32 ,
N > :: splat (1.0 ) ) ;
if __zero . all () {Simd :: < f32 ,
N > :: splat (noises . slots . f32 [163 ] ) } else if __one . all () {blended_noise_value_v } else {let __lerp_first = Simd :: < f32 ,
N > :: splat (noises . slots . f32 [163 ] ) ;
let __lerp_second = blended_noise_value_v ;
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
} } # [doc = r" Combine interpolated values for `final_density`." ] # [expect (unused_variables ,
reason = "generated function has a fixed signature; not all parameters are used in every dimension" ) ] pub fn combine_interpolated (noises : & NetherNoises ,
cache : & NetherColumnCache ,
interpolated : & [f32 ] ,
_x : i32 ,
y : i32 ,
_z : i32 ,
) -> f32 {let x = cache . x as f64 ;
let z = cache . z as f64 ;
let y = y as f64 ;
(((({let c = ((interpolated [0 ] ) as f32 ) . clamp (- 1.0 ,
1.0 ) ;
c / 2.0 - c * c * c / 24.0 } ) as f32 ) + ((noises . slots . f32 [4 ] ) as f32 ) ) ) as f32 } # [doc = r" Combine interpolated values for `vein_toggle`." ] # [expect (unused_variables ,
reason = "generated function has a fixed signature; not all parameters are used in every dimension" ) ] pub fn combine_vein_toggle (noises : & NetherNoises ,
cache : & NetherColumnCache ,
interpolated : & [f32 ] ,
_x : i32 ,
y : i32 ,
_z : i32 ,
) -> f32 {let x = cache . x as f64 ;
let z = cache . z as f64 ;
let y = y as f64 ;
0.0 } # [doc = r" Combine interpolated values for `vein_ridged`." ] # [expect (unused_variables ,
reason = "generated function has a fixed signature; not all parameters are used in every dimension" ) ] pub fn combine_vein_ridged (noises : & NetherNoises ,
cache : & NetherColumnCache ,
interpolated : & [f32 ] ,
_x : i32 ,
y : i32 ,
_z : i32 ,
) -> f32 {let x = cache . x as f64 ;
let z = cache . z as f64 ;
let y = y as f64 ;
0.0 } # [doc = r" Noise settings for this dimension, parsed from the datapack." ] pub struct NetherNoiseSettings ;
impl NetherNoiseSettings {# [doc = r" Minimum Y coordinate for this dimension." ] pub const MIN_Y : i32 = 0i32 ;
# [doc = r" Total height of the world in blocks." ] pub const HEIGHT : i32 = 128i32 ;
# [doc = r" Sea level Y coordinate." ] pub const SEA_LEVEL : i32 = 32i32 ;
# [doc = r" Cell width in blocks (XZ)." ] pub const CELL_WIDTH : i32 = 4i32 ;
# [doc = r" Cell height in blocks (Y)." ] pub const CELL_HEIGHT : i32 = 8i32 ;
# [doc = r" Whether aquifers are enabled." ] pub const AQUIFERS_ENABLED : bool = false ;
# [doc = r" Whether ore veins are enabled." ] pub const ORE_VEINS_ENABLED : bool = false ;
# [doc = r" Whether the material rule contains ore veins." ] pub const MATERIAL_ORE_VEINS_ENABLED : bool = false ;
# [doc = r" Whether this dimension uses Java's LCG random (true) or Xoroshiro (false)." ] pub const LEGACY_RANDOM_SOURCE : bool = true ;
# [doc = r" Get the default block state ID for this dimension." ] # [inline ] pub fn default_block_id () -> steel_utils :: BlockStateId {steel_registry :: REGISTRY . blocks . get_default_state_id (& steel_registry :: vanilla_blocks :: NETHERRACK ) } # [doc = r" Get the default fluid state ID for this dimension." ] # [inline ] pub fn default_fluid_id () -> steel_utils :: BlockStateId {steel_registry :: REGISTRY . blocks . get_default_state_id (& steel_registry :: vanilla_blocks :: LAVA ) } } impl steel_worldgen :: density :: NoiseSettings for NetherNoiseSettings {const MIN_Y : i32 = 0i32 ;
const HEIGHT : i32 = 128i32 ;
const SEA_LEVEL : i32 = 32i32 ;
const CELL_WIDTH : i32 = 4i32 ;
const CELL_HEIGHT : i32 = 8i32 ;
const AQUIFERS_ENABLED : bool = false ;
const ORE_VEINS_ENABLED : bool = false ;
const MATERIAL_ORE_VEINS_ENABLED : bool = false ;
const LEGACY_RANDOM_SOURCE : bool = true ;
# [inline ] fn default_block_id () -> steel_utils :: BlockStateId {NetherNoiseSettings :: default_block_id () } # [inline ] fn default_fluid_id () -> steel_utils :: BlockStateId {NetherNoiseSettings :: default_fluid_id () } } impl Default for NetherColumnCache {fn default () -> Self {Self :: new () } } impl steel_worldgen :: density :: ColumnCache for NetherColumnCache {type Noises = NetherNoises ;
# [inline ] fn ensure (& mut self ,
x : i32 ,
z : i32 ,
noises : & Self :: Noises ) {NetherColumnCache :: ensure (self ,
x ,
z ,
noises ) } # [inline ] fn init_grid (& mut self ,
chunk_block_x : i32 ,
chunk_block_z : i32 ,
noises : & Self :: Noises ) {NetherColumnCache :: init_grid (self ,
chunk_block_x ,
chunk_block_z ,
noises ) } } impl steel_worldgen :: density :: DimensionNoises for NetherNoises {type ColumnCache = NetherColumnCache ;
type Settings = NetherNoiseSettings ;
fn create (seed : u64 ,
splitter : & steel_utils :: random :: RandomSplitter ,
params : & rustc_hash :: FxHashMap < String ,
steel_worldgen :: density :: NoiseParameters > ,
) -> Self {NetherNoises :: create (seed ,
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
z : i32 ) -> f32 {0.0 } # [inline ] fn router_fluid_level_floodedness (& self ,
cache : & mut Self :: ColumnCache ,
x : i32 ,
y : i32 ,
z : i32 ) -> f32 {0.0 } # [inline ] fn router_fluid_level_spread (& self ,
cache : & mut Self :: ColumnCache ,
x : i32 ,
y : i32 ,
z : i32 ) -> f32 {0.0 } # [inline ] fn router_lava (& self ,
cache : & mut Self :: ColumnCache ,
x : i32 ,
y : i32 ,
z : i32 ) -> f32 {0.0 } # [inline ] fn router_vein_toggle (& self ,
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
z : i32 ) -> f32 {0.0 } # [inline ] fn router_erosion (& self ,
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
z ) } fn surface_noise_ids () -> & 'static [& 'static str ] {& ["minecraft:patch" ,
"minecraft:nether_state_selector" ,
"minecraft:netherrack" ,
"minecraft:nether_wart" ,
"minecraft:soul_sand_layer" ,
"minecraft:gravel_layer" ] } fn surface_gradient_ids () -> & 'static [& 'static str ] {& ["minecraft:bedrock_floor" ,
"minecraft:bedrock_roof" ] } fn surface_rule_block_states () -> & 'static [steel_utils :: BlockStateId ] {{static BLOCK_STATES : std :: sync :: OnceLock < Box < [steel_utils :: BlockStateId ] >> = std :: sync :: OnceLock :: new () ;
BLOCK_STATES . get_or_init (|| {Box :: from ([steel_registry :: vanilla_blocks :: BEDROCK . default_state () ,
steel_registry :: vanilla_blocks :: NETHERRACK . default_state () ,
steel_registry :: vanilla_blocks :: BASALT . default_state () ,
steel_registry :: vanilla_blocks :: GRAVEL . default_state () ,
steel_registry :: vanilla_blocks :: BLACKSTONE . default_state () ,
steel_registry :: vanilla_blocks :: SOUL_SAND . default_state () ,
steel_registry :: vanilla_blocks :: SOUL_SOIL . default_state () ,
steel_registry :: vanilla_blocks :: LAVA . default_state () ,
steel_registry :: vanilla_blocks :: WARPED_WART_BLOCK . default_state () ,
steel_registry :: vanilla_blocks :: WARPED_NYLIUM . default_state () ,
steel_registry :: vanilla_blocks :: NETHER_WART_BLOCK . default_state () ,
steel_registry :: vanilla_blocks :: CRIMSON_NYLIUM . default_state () ] ) } ) } } fn surface_rule_uses_biome () -> bool {true } fn surface_rule_biome_sets () -> & 'static [Box < [u16 ] > ] {{static BIOME_SETS : std :: sync :: OnceLock < Box < [Box < [u16 ] > ] >> = std :: sync :: OnceLock :: new () ;
BIOME_SETS . get_or_init (|| Box :: from ([Box :: from ([steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: BASALT_DELTAS ) as u16 ] ) ,
Box :: from ([steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: SOUL_SAND_VALLEY ) as u16 ] ) ,
Box :: from ([steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: WARPED_FOREST ) as u16 ] ) ,
Box :: from ([steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: CRIMSON_FOREST ) as u16 ] ) ,
Box :: from ([steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: NETHER_WASTES ) as u16 ] ) ] ) ) } } fn surface_rule_below_preliminary_surface () -> & 'static steel_worldgen :: surface_partial :: PartialSurfaceRule {static RULE : std :: sync :: OnceLock < steel_worldgen :: surface_partial :: PartialSurfaceRule > = std :: sync :: OnceLock :: new () ;
RULE . get_or_init (|| {# [allow (unused_variables ) ] let __slots = steel_worldgen :: data :: slots () ;
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: VerticalGradient {true_at_and_below : (NetherNoiseSettings :: MIN_Y + __slots . i32 [10 ] ) ,
false_at_and_above : (NetherNoiseSettings :: MIN_Y + __slots . i32 [11 ] ) ,
} ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (0usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Not (Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: VerticalGradient {true_at_and_below : (NetherNoiseSettings :: HEIGHT - 1 + NetherNoiseSettings :: MIN_Y - __slots . i32 [11 ] ) ,
false_at_and_above : (NetherNoiseSettings :: HEIGHT - 1 + NetherNoiseSettings :: MIN_Y - __slots . i32 [10 ] ) ,
} ) ) ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (0usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: YAtLeast ((NetherNoiseSettings :: HEIGHT - 1 + NetherNoiseSettings :: MIN_Y - __slots . i32 [11 ] ) ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (1usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (0usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (2usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Not (Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ) ) ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (3usize ) ) ) ) ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (2usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (4usize ) ] ) ) ) ) ) ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (1usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (5usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (6usize ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Not (Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ) ) ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (3usize ) ) ) ) ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (5usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (6usize ) ] ) ) ) ) ) ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Not (Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: YAtLeast (__slots . i32 [27 ] ) ) ) ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (7usize ) ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (2usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Not (Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ) ) ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: YAtLeast (__slots . i32 [28 ] ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (8usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (9usize ) ] ) ) ) ) ) ) ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (3usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Not (Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ) ) ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: YAtLeast (__slots . i32 [28 ] ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (10usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (11usize ) ] ) ) ) ) ) ) ) ) ) ) ) ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: BiomeSet (4usize ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Not (Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ) ) ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Not (Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ) ) ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (5usize ) ) ) ) ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (1usize ) ] ) ) ) ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: YAtLeast (__slots . i32 [28 ] ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Not (Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ) ) ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Sequence (Box :: leak (Box :: new ([steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: YAtLeast (__slots . i32 [27 ] ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (3usize ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Condition (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Not (Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceCondition :: Opaque ) ) ) ,
Box :: leak (Box :: new (steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (3usize ) ) ) ) ] ) ) ) ) ) ) ) ) ) ) ) ) ) ) ) ] ) ) ) ) ) ) ,
steel_worldgen :: surface_partial :: PartialSurfaceRule :: Block (1usize ) ] ) ) ) } ) } fn surface_rule_uses_preliminary_surface () -> bool {false } fn surface_rule_uses_surface_secondary () -> bool {false } fn surface_rule_uses_steep () -> bool {false } fn try_apply_surface_rule (ctx : & mut steel_worldgen :: surface :: SurfaceRuleContext < '_ > ,
) -> Option < steel_utils :: BlockStateId > {Self :: apply_surface_rule_impl (ctx ) } fn material_ore_vein_value_count () -> usize {0usize } fn material_ore_vein_value_height () -> usize {0 } fn fill_material_ore_vein_values (& self ,
cache : & mut Self :: ColumnCache ,
interpolated : & [f32 ] ,
x : i32 ,
y : i32 ,
z : i32 ,
out : & mut [f32 ] ,
) {} fn fill_prefilled_material_ore_vein_results (& self ,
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
ORE_VEIN_STATES . get_or_init (|| Box :: from ([] ) ) } ;
} } impl NetherNoises {# [doc = r" Apply this dimension's surface rule at the current context position." ] # [allow (clippy :: collapsible_if ,
clippy :: needless_return ,
clippy :: erasing_op ,
unused_comparisons ) ] fn apply_surface_rule_impl (ctx : & mut steel_worldgen :: surface :: SurfaceRuleContext < '_ > ,
) -> Option < steel_utils :: BlockStateId > {let __slots = steel_worldgen :: data :: slots () ;
if ctx . system . vertical_gradient (0usize ,
ctx . block_x ,
ctx . block_y ,
ctx . block_z ,
(NetherNoiseSettings :: MIN_Y + __slots . i32 [10 ] ) ,
(NetherNoiseSettings :: MIN_Y + __slots . i32 [11 ] ) ) {return Some (ctx . block_state (0usize ) ) ;
} if ! (ctx . system . vertical_gradient (1usize ,
ctx . block_x ,
ctx . block_y ,
ctx . block_z ,
(NetherNoiseSettings :: HEIGHT - 1 + NetherNoiseSettings :: MIN_Y - __slots . i32 [11 ] ) ,
(NetherNoiseSettings :: HEIGHT - 1 + NetherNoiseSettings :: MIN_Y - __slots . i32 [10 ] ) ) ) {return Some (ctx . block_state (0usize ) ) ;
} if ctx . block_y >= (NetherNoiseSettings :: HEIGHT - 1 + NetherNoiseSettings :: MIN_Y - __slots . i32 [11 ] ) + ctx . surface_depth * __slots . i32 [10 ] {return Some (ctx . block_state (1usize ) ) ;
} if ctx . known_biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: BASALT_DELTAS ) as u16 ) {if ctx . stone_depth_below <= 1 + __slots . i32 [10 ] + ctx . surface_depth {return Some (ctx . block_state (2usize ) ) ;
} if ctx . stone_depth_above <= 1 + __slots . i32 [10 ] + ctx . surface_depth {if {let v = ctx . condition_noise (0usize ) ;
v >= __slots . f64 [52 ] && v <= __slots . f64 [27 ] } {if ctx . block_y + ctx . stone_depth_above >= __slots . i32 [1 ] + ctx . surface_depth * __slots . i32 [10 ] {if ! (ctx . block_y + ctx . stone_depth_above >= __slots . i32 [26 ] + ctx . surface_depth * __slots . i32 [10 ] ) {return Some (ctx . block_state (3usize ) ) ;
} } } if {let v = ctx . condition_noise (1usize ) ;
v >= __slots . f64 [11 ] && v <= __slots . f64 [27 ] } {return Some (ctx . block_state (2usize ) ) ;
} return Some (ctx . block_state (4usize ) ) ;
} } if ctx . known_biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: SOUL_SAND_VALLEY ) as u16 ) {if ctx . stone_depth_below <= 1 + __slots . i32 [10 ] + ctx . surface_depth {if {let v = ctx . condition_noise (1usize ) ;
v >= __slots . f64 [11 ] && v <= __slots . f64 [27 ] } {return Some (ctx . block_state (5usize ) ) ;
} return Some (ctx . block_state (6usize ) ) ;
} if ctx . stone_depth_above <= 1 + __slots . i32 [10 ] + ctx . surface_depth {if {let v = ctx . condition_noise (0usize ) ;
v >= __slots . f64 [52 ] && v <= __slots . f64 [27 ] } {if ctx . block_y + ctx . stone_depth_above >= __slots . i32 [1 ] + ctx . surface_depth * __slots . i32 [10 ] {if ! (ctx . block_y + ctx . stone_depth_above >= __slots . i32 [26 ] + ctx . surface_depth * __slots . i32 [10 ] ) {return Some (ctx . block_state (3usize ) ) ;
} } } if {let v = ctx . condition_noise (1usize ) ;
v >= __slots . f64 [11 ] && v <= __slots . f64 [27 ] } {return Some (ctx . block_state (5usize ) ) ;
} return Some (ctx . block_state (6usize ) ) ;
} } if ctx . stone_depth_above <= 1 + __slots . i32 [10 ] {if ! (ctx . block_y >= __slots . i32 [27 ] + ctx . surface_depth * __slots . i32 [10 ] ) {if ctx . surface_depth <= 0 {return Some (ctx . block_state (7usize ) ) ;
} } if ctx . known_biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: WARPED_FOREST ) as u16 ) {if ! ({let v = ctx . condition_noise (2usize ) ;
v >= __slots . f64 [53 ] && v <= __slots . f64 [27 ] } ) {if ctx . block_y >= __slots . i32 [28 ] + ctx . surface_depth * __slots . i32 [10 ] {if {let v = ctx . condition_noise (3usize ) ;
v >= __slots . f64 [54 ] && v <= __slots . f64 [27 ] } {return Some (ctx . block_state (8usize ) ) ;
} return Some (ctx . block_state (9usize ) ) ;
} } } if ctx . known_biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: CRIMSON_FOREST ) as u16 ) {if ! ({let v = ctx . condition_noise (2usize ) ;
v >= __slots . f64 [53 ] && v <= __slots . f64 [27 ] } ) {if ctx . block_y >= __slots . i32 [28 ] + ctx . surface_depth * __slots . i32 [10 ] {if {let v = ctx . condition_noise (3usize ) ;
v >= __slots . f64 [54 ] && v <= __slots . f64 [27 ] } {return Some (ctx . block_state (10usize ) ) ;
} return Some (ctx . block_state (11usize ) ) ;
} } } } if ctx . known_biome_id () . is_some_and (| biome_id | biome_id == steel_registry :: RegistryEntry :: id (& * steel_registry :: vanilla_biomes :: NETHER_WASTES ) as u16 ) {if ctx . stone_depth_above <= 1 + __slots . i32 [10 ] + ctx . surface_depth {if {let v = ctx . condition_noise (4usize ) ;
v >= __slots . f64 [52 ] && v <= __slots . f64 [27 ] } {if ! (ctx . surface_depth <= 0 ) {if ctx . block_y + ctx . stone_depth_above >= __slots . i32 [1 ] + ctx . surface_depth * __slots . i32 [10 ] {if ! (ctx . block_y + ctx . stone_depth_above >= __slots . i32 [26 ] + ctx . surface_depth * __slots . i32 [10 ] ) {return Some (ctx . block_state (5usize ) ) ;
} } } return Some (ctx . block_state (1usize ) ) ;
} } if ctx . stone_depth_above <= 1 + __slots . i32 [10 ] {if ctx . block_y >= __slots . i32 [28 ] + ctx . surface_depth * __slots . i32 [10 ] {if ! (ctx . block_y + ctx . stone_depth_above >= __slots . i32 [26 ] + ctx . surface_depth * __slots . i32 [10 ] ) {if {let v = ctx . condition_noise (5usize ) ;
v >= __slots . f64 [52 ] && v <= __slots . f64 [27 ] } {if ctx . block_y >= __slots . i32 [27 ] + ctx . surface_depth * __slots . i32 [10 ] {return Some (ctx . block_state (3usize ) ) ;
} if ! (ctx . surface_depth <= 0 ) {return Some (ctx . block_state (3usize ) ) ;
} } } } } } return Some (ctx . block_state (1usize ) ) ;
None } } 