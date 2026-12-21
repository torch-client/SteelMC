//! Natural mob spawning around players and during chunk generation.

use std::sync::{Arc, LazyLock};

use glam::DVec3;
use rand::rngs::StdRng;
use rand::seq::SliceRandom as _;
use rand::{Rng, RngExt as _, SeedableRng as _};
use rustc_hash::FxHashSet;
use steel_registry::biome::{BiomeRef, SpawnCost, SpawnerData};
use steel_registry::blocks::block_state_ext::BlockStateExt as _;
use steel_registry::entity_type::{EntityTypeRef, MobCategory};
use steel_registry::vanilla_game_rules::{SPAWN_MOBS, SPAWN_MONSTERS};
use steel_registry::{REGISTRY, RegistryExt as _};
use steel_utils::random::worldgen_random::WorldgenRandom;
use steel_utils::{BlockPos, ChunkPos, Identifier, WorldAabb};
use steel_worldgen::biomes::obfuscate_biome_seed;

use crate::behavior::BLOCK_BEHAVIORS;
use crate::chunk::heightmap::HeightmapType;
use crate::entity::{
    ENTITIES, EntitySpawnReason, SharedEntity, SpawnGroupData, SpawnPlacements,
    create_entity_instance,
};
use crate::physics::{WorldCollisionProvider, has_collision};
use crate::world::World;
use crate::worldgen::generator::vanilla::fuzzed_biome_at_block;
use crate::worldgen::region::WorldGenRegion;

/// Chunks within this many chunks of a player count toward the global mob caps.
pub(crate) const SPAWN_DISTANCE_CHUNKS: i32 = 8;
/// Chunk centers must be closer than 128 blocks to a player to spawn mobs.
const SPAWN_DISTANCE_SQUARED: f64 = 16_384.0;
/// Chunks in the 17 by 17 area that category caps are defined for.
const CAP_AREA_CHUNKS: i32 = 289;
const PERSISTENT_SPAWN_INTERVAL_TICKS: i64 = 400;
const MIN_PLAYER_DISTANCE_SQUARED: f64 = 576.0;
const MIN_WORLD_SPAWN_DISTANCE: f64 = 24.0;
const GROUPS_PER_ATTEMPT: i32 = 3;
const INITIAL_GROUP_TRIES: f32 = 4.0;
/// Vanilla `Mob.getMaxSpawnClusterSize`, which no implemented mob overrides.
const MAX_CLUSTER_SIZE: i32 = 4;
const GROUP_SPREAD: i32 = 6;
const CHUNK_SIZE: i32 = 16;
const GENERATION_PLACEMENT_ATTEMPTS: i32 = 4;
const GENERATION_SPREAD: i32 = 5;
const FULL_TURN_DEGREES: f32 = 360.0;

/// Entity types with a spawn cost in some biome, so other mobs skip the biome lookup.
static TYPES_WITH_SPAWN_COST: LazyLock<FxHashSet<Identifier>> = LazyLock::new(|| {
    REGISTRY
        .biomes
        .iter()
        .flat_map(|(_, biome)| biome.spawn_costs.keys().cloned())
        .collect()
});

/// Returns whether a chunk is close enough to a player for natural spawning.
pub(crate) fn is_chunk_in_spawn_distance(chunk: ChunkPos, player: DVec3) -> bool {
    let delta_x = f64::from(chunk.middle_block_x()) - player.x;
    let delta_z = f64::from(chunk.middle_block_z()) - player.z;
    delta_x * delta_x + delta_z * delta_z < SPAWN_DISTANCE_SQUARED
}

struct PlayerMobCounts {
    position: DVec3,
    counts: [i32; MobCategory::COUNT],
}

struct PointCharge {
    pos: BlockPos,
    charge: f64,
}

/// Mob counts and spawn costs shared by every spawn attempt of one tick.
struct SpawnState {
    natural_spawn_chunks: i32,
    counts: [i32; MobCategory::COUNT],
    players: Vec<PlayerMobCounts>,
    charges: Vec<PointCharge>,
}

impl SpawnState {
    fn new(world: &World, players: &[DVec3], natural_spawn_chunks: i32) -> Self {
        let mut state = Self {
            natural_spawn_chunks,
            counts: [0; MobCategory::COUNT],
            players: players
                .iter()
                .map(|&position| PlayerMobCounts {
                    position,
                    counts: [0; MobCategory::COUNT],
                })
                .collect(),
            charges: Vec::new(),
        };

        for entity in world.entity_manager().get_accessible_entities() {
            let Some(mob) = entity.as_mob() else {
                continue;
            };
            if mob.is_persistence_required() || mob.requires_custom_persistence() {
                continue;
            }
            let entity_type = entity.entity_type();
            if entity_type.mob_category == MobCategory::Misc {
                continue;
            }
            state.add_mob(world, entity_type, entity.block_position());
        }
        state
    }

    fn add_mob(&mut self, world: &World, entity_type: EntityTypeRef, pos: BlockPos) {
        let category = entity_type.mob_category as usize;
        self.counts[category] += 1;

        let chunk = ChunkPos::from_block_pos(pos);
        for player in &mut self.players {
            if is_chunk_in_spawn_distance(chunk, player.position) {
                player.counts[category] += 1;
            }
        }

        if let Some(cost) = spawn_cost_at(world, entity_type, pos) {
            self.charges.push(PointCharge {
                pos,
                charge: cost.charge,
            });
        }
    }

    fn is_below_global_cap(&self, category: MobCategory) -> bool {
        category.max_instances_per_chunk().is_some_and(|max| {
            self.counts[category as usize] < max * self.natural_spawn_chunks / CAP_AREA_CHUNKS
        })
    }

    fn is_below_local_cap(&self, category: MobCategory, chunk: ChunkPos) -> bool {
        category.max_instances_per_chunk().is_some_and(|max| {
            self.players.iter().any(|player| {
                is_chunk_in_spawn_distance(chunk, player.position)
                    && player.counts[category as usize] < max
            })
        })
    }

    fn is_within_energy_budget(
        &self,
        world: &World,
        entity_type: EntityTypeRef,
        pos: BlockPos,
    ) -> bool {
        let Some(cost) = spawn_cost_at(world, entity_type, pos) else {
            return true;
        };
        let potential: f64 = self
            .charges
            .iter()
            .map(|point| {
                let distance = (point.pos.0 - pos.0).as_dvec3().length();
                if distance == 0.0 {
                    f64::INFINITY
                } else {
                    point.charge / distance
                }
            })
            .sum();
        potential * cost.charge <= cost.energy_budget
    }
}

fn spawn_cost_at(
    world: &World,
    entity_type: EntityTypeRef,
    pos: BlockPos,
) -> Option<&'static SpawnCost> {
    if !TYPES_WITH_SPAWN_COST.contains(&entity_type.key) {
        return None;
    }
    world.biome_at(pos)?.spawn_costs.get(&entity_type.key)
}

/// Runs one tick of natural spawning over the chunks near `players`.
///
/// `natural_spawn_chunks` is the number of chunks within [`SPAWN_DISTANCE_CHUNKS`] of any player.
pub(crate) fn tick(
    world: &Arc<World>,
    players: &[DVec3],
    natural_spawn_chunks: i32,
    mut spawning_chunks: Vec<ChunkPos>,
) {
    if spawning_chunks.is_empty() || !world.get_game_rule(&SPAWN_MOBS) {
        return;
    }

    let mut state = SpawnState::new(world, players, natural_spawn_chunks);
    let spawn_monsters = world.get_game_rule(&SPAWN_MONSTERS);
    let spawn_persistent = world.game_time() % PERSISTENT_SPAWN_INTERVAL_TICKS == 0;
    let categories: Vec<MobCategory> = MobCategory::SPAWNING
        .into_iter()
        .filter(|category| {
            (spawn_monsters || category.is_friendly())
                && (spawn_persistent || !category.is_persistent())
                && state.is_below_global_cap(*category)
        })
        .collect();
    if categories.is_empty() {
        return;
    }

    let mut random = rand::rng();
    spawning_chunks.shuffle(&mut random);
    for chunk in spawning_chunks {
        if !world.chunk_map.is_entity_ticking_full_chunk_loaded(chunk) {
            continue;
        }
        for &category in &categories {
            if state.is_below_local_cap(category, chunk) {
                spawn_category_for_chunk(world, &mut state, category, chunk, &mut random);
            }
        }
    }
}

fn spawn_category_for_chunk(
    world: &Arc<World>,
    state: &mut SpawnState,
    category: MobCategory,
    chunk: ChunkPos,
    random: &mut dyn Rng,
) {
    let x = chunk.0.x * CHUNK_SIZE + random.random_range(0..CHUNK_SIZE);
    let z = chunk.0.y * CHUNK_SIZE + random.random_range(0..CHUNK_SIZE);
    let Some(top_y) = world.height_at(HeightmapType::WorldSurface, x, z) else {
        return;
    };
    let y = random.random_range(world.get_min_y()..=top_y);
    if y <= world.get_min_y() {
        return;
    }

    let start = BlockPos::new(x, y, z);
    let start_state = world.get_block_state(start);
    if BLOCK_BEHAVIORS
        .get_behavior(start_state.get_block())
        .is_redstone_conductor(start_state, world, start)
    {
        return;
    }

    let mut cluster_size = 0;
    for _ in 0..GROUPS_PER_ATTEMPT {
        spawn_group(
            world,
            state,
            category,
            chunk,
            start,
            &mut cluster_size,
            random,
        );
        if cluster_size >= MAX_CLUSTER_SIZE {
            return;
        }
    }
}

/// Walks one group of mobs of a single type away from `start`.
fn spawn_group(
    world: &Arc<World>,
    state: &mut SpawnState,
    category: MobCategory,
    chunk: ChunkPos,
    start: BlockPos,
    cluster_size: &mut i32,
    random: &mut dyn Rng,
) {
    let mut pos = start;
    let mut selected: Option<EntityTypeRef> = None;
    let mut group_data: Option<SpawnGroupData> = None;
    let mut tries = (random.random::<f32>() * INITIAL_GROUP_TRIES).ceil() as i32;
    let mut attempt = 0;

    while attempt < tries {
        attempt += 1;
        pos = pos.offset(
            random_offset(random, GROUP_SPREAD),
            0,
            random_offset(random, GROUP_SPREAD),
        );
        let position = pos.get_bottom_center();
        let Some(player_distance_sqr) = world.nearest_player_distance_sqr(position) else {
            continue;
        };
        if !is_right_distance(world, chunk, pos, player_distance_sqr) {
            continue;
        }

        let entity_type = if let Some(entity_type) = selected {
            entity_type
        } else {
            let Some((entity_type, count)) = world
                .biome_at(pos)
                .and_then(|biome| random_spawner(biome, category, random))
            else {
                return;
            };
            selected = Some(entity_type);
            tries = count;
            entity_type
        };

        if !is_valid_spawn_position(world, entity_type, category, pos, player_distance_sqr, random)
            || !state.is_within_energy_budget(world, entity_type, pos)
        {
            continue;
        }

        let Some(entity) = create_mob(world, entity_type, position, random) else {
            return;
        };
        let Some(mob) = entity.as_mob() else {
            return;
        };
        let despawn_distance = f64::from(category.despawn_distance());
        if player_distance_sqr > despawn_distance * despawn_distance
            && mob.remove_when_far_away(player_distance_sqr)
        {
            continue;
        }
        if !mob.check_spawn_rules(world, EntitySpawnReason::Natural)
            || !mob.check_spawn_obstruction(world)
        {
            continue;
        }

        let difficulty = world.get_current_difficulty_at(entity.block_position());
        group_data = mob.finalize_spawn(world, difficulty, EntitySpawnReason::Natural, group_data);
        if let Err(error) = world.try_add_fresh_entity_with_passengers(Arc::clone(&entity)) {
            log::debug!("Failed to add natural spawn {}: {error}", entity_type.key);
            return;
        }
        state.add_mob(world, entity_type, entity.block_position());

        *cluster_size += 1;
        if *cluster_size >= MAX_CLUSTER_SIZE {
            return;
        }
    }
}

fn is_right_distance(
    world: &World,
    chunk: ChunkPos,
    pos: BlockPos,
    player_distance_sqr: f64,
) -> bool {
    if player_distance_sqr <= MIN_PLAYER_DISTANCE_SQUARED {
        return false;
    }

    let respawn = world
        .level_data
        .read()
        .data()
        .respawn_data_or_local(&world.key);
    if *respawn.dimension() == world.key
        && respawn
            .pos()
            .closer_to_center_than(pos.get_bottom_center(), MIN_WORLD_SPAWN_DISTANCE)
    {
        return false;
    }

    let spawn_chunk = ChunkPos::from_block_pos(pos);
    spawn_chunk == chunk
        || world
            .chunk_map
            .is_entity_ticking_full_chunk_loaded(spawn_chunk)
}

fn is_valid_spawn_position(
    world: &Arc<World>,
    entity_type: EntityTypeRef,
    category: MobCategory,
    pos: BlockPos,
    player_distance_sqr: f64,
    random: &mut dyn Rng,
) -> bool {
    let despawn_distance = f64::from(entity_type.mob_category.despawn_distance());
    if !entity_type.can_spawn_far_from_player
        && player_distance_sqr > despawn_distance * despawn_distance
    {
        return false;
    }

    // The group walks across biomes, so the type has to be listed where it ends up.
    let is_listed = world.biome_at(pos).is_some_and(|biome| {
        spawners(biome, category)
            .iter()
            .any(|spawner| spawner.entity_type == entity_type.key)
    });

    is_listed
        && world.is_block_within_world_border(pos)
        && SpawnPlacements::is_spawn_position_ok(entity_type, world, pos)
        && SpawnPlacements::check_spawn_rules(
            entity_type,
            world,
            world.difficulty(),
            EntitySpawnReason::Natural,
            pos,
            random,
        )
        && !has_collision(
            &WorldCollisionProvider::new(world),
            spawn_box(entity_type, pos.get_bottom_center()),
        )
}

/// Places the creatures a newly generated chunk starts with.
pub(crate) fn spawn_for_chunk_generation(region: &WorldGenRegion<'_>, world: &Arc<World>) {
    if !world.get_game_rule(&SPAWN_MOBS) {
        return;
    }

    let chunk = region.center();
    let min_x = chunk.0.x * CHUNK_SIZE;
    let min_z = chunk.0.y * CHUNK_SIZE;
    let source = BlockPos::new(min_x, region.max_y_exclusive() - 1, min_z);
    let biome_id = fuzzed_biome_at_block(obfuscate_biome_seed(region.seed()), source, |quart| {
        region.noise_biome_id(quart.x, quart.y, quart.z)
    });
    let Some(biome) = REGISTRY.biomes.by_id(usize::from(biome_id)) else {
        return;
    };
    if spawners(biome, MobCategory::Creature).is_empty() {
        return;
    }

    // Spawn rules take a `rand` source, so the vanilla decoration seed feeds one.
    let decoration_seed =
        WorldgenRandom::from_seed(0).set_decoration_seed(region.seed(), min_x, min_z);
    let mut random = StdRng::seed_from_u64(decoration_seed as u64);

    while random.random::<f32>() < biome.creature_spawn_probability {
        let Some((entity_type, count)) =
            random_spawner(biome, MobCategory::Creature, &mut random)
        else {
            continue;
        };
        spawn_generation_group(region, world, entity_type, count, &mut random);
    }
}

fn spawn_generation_group(
    region: &WorldGenRegion<'_>,
    world: &Arc<World>,
    entity_type: EntityTypeRef,
    count: i32,
    random: &mut dyn Rng,
) {
    let chunk = region.center();
    let min_x = chunk.0.x * CHUNK_SIZE;
    let min_z = chunk.0.y * CHUNK_SIZE;
    let start_x = min_x + random.random_range(0..CHUNK_SIZE);
    let start_z = min_z + random.random_range(0..CHUNK_SIZE);
    let (mut x, mut z) = (start_x, start_z);
    let mut group_data: Option<SpawnGroupData> = None;

    for _ in 0..count {
        for _ in 0..GENERATION_PLACEMENT_ATTEMPTS {
            let spawned = try_generation_spawn(
                region,
                world,
                entity_type,
                (x, z),
                &mut group_data,
                random,
            );

            x += random_offset(random, GENERATION_SPREAD);
            z += random_offset(random, GENERATION_SPREAD);
            while ChunkPos::from_block_pos(BlockPos::new(x, 0, z)) != chunk {
                x = start_x + random_offset(random, GENERATION_SPREAD);
                z = start_z + random_offset(random, GENERATION_SPREAD);
            }

            if spawned {
                break;
            }
        }
    }
}

fn try_generation_spawn(
    region: &WorldGenRegion<'_>,
    world: &Arc<World>,
    entity_type: EntityTypeRef,
    (x, z): (i32, i32),
    group_data: &mut Option<SpawnGroupData>,
    random: &mut dyn Rng,
) -> bool {
    let pos = top_non_colliding_pos(region, world.dimension_type.has_ceiling, x, z);
    if !world.is_block_within_world_border(pos)
        || !SpawnPlacements::is_spawn_position_ok(entity_type, region, pos)
    {
        return false;
    }

    // Keeping the box inside the chunk also keeps every block read below inside it.
    let chunk = region.center();
    let width = f64::from(entity_type.dimensions.width);
    let clamp_axis = |value: i32, chunk_coordinate: i32| {
        let min = f64::from(chunk_coordinate * CHUNK_SIZE);
        f64::from(value).clamp(min + width, min + f64::from(CHUNK_SIZE) - width)
    };
    let position = DVec3::new(
        clamp_axis(x, chunk.0.x),
        f64::from(pos.y()),
        clamp_axis(z, chunk.0.y),
    );

    if !is_box_clear(region, spawn_box(entity_type, position))
        || !SpawnPlacements::check_spawn_rules(
            entity_type,
            region,
            world.difficulty(),
            EntitySpawnReason::ChunkGeneration,
            BlockPos::from(position),
            random,
        )
    {
        return false;
    }

    let Some(entity) = create_mob(world, entity_type, position, random) else {
        return false;
    };
    let Some(mob) = entity.as_mob() else {
        return false;
    };
    // `Mob::check_spawn_rules` and `check_spawn_obstruction` read the live world, which does not
    // hold this chunk yet. `is_box_clear` covers the block half of the obstruction check.
    let difficulty = world.get_current_difficulty_at(entity.block_position());
    *group_data = mob.finalize_spawn(
        world,
        difficulty,
        EntitySpawnReason::ChunkGeneration,
        *group_data,
    );
    region.add_fresh_entity(Arc::clone(&entity))
}

/// Finds the surface position of a column, or the topmost cave floor under a ceiling.
fn top_non_colliding_pos(
    region: &WorldGenRegion<'_>,
    has_ceiling: bool,
    x: i32,
    z: i32,
) -> BlockPos {
    let min_y = region.min_y();
    let mut pos = BlockPos::new(
        x,
        region.height_at(HeightmapType::MotionBlockingNoLeaves, x, z),
        z,
    );
    if has_ceiling {
        while pos.y() > min_y {
            pos = pos.below();
            if region.block_state(pos).is_air() {
                break;
            }
        }
        while pos.y() > min_y {
            pos = pos.below();
            if !region.block_state(pos).is_air() {
                break;
            }
        }
        pos = pos.above();
    }
    pos
}

/// Returns whether no block collision or fluid touches `aabb`.
fn is_box_clear(region: &WorldGenRegion<'_>, aabb: WorldAabb) -> bool {
    let min = BlockPos::from(aabb.min_corner());
    let max = BlockPos::from(aabb.max_corner());
    // Fences and walls reach into the block above them.
    for y in min.y() - 1..=max.y() {
        for x in min.x()..=max.x() {
            for z in min.z()..=max.z() {
                let pos = BlockPos::new(x, y, z);
                let state = region.block_state(pos);
                if y >= min.y() && state.has_fluid() {
                    return false;
                }
                if state
                    .get_collision_shape_at(pos)
                    .iter()
                    .any(|shape| shape.at_block(pos).intersects(aabb))
                {
                    return false;
                }
            }
        }
    }
    true
}

fn create_mob(
    world: &Arc<World>,
    entity_type: EntityTypeRef,
    position: DVec3,
    random: &mut dyn Rng,
) -> Option<SharedEntity> {
    match create_entity_instance(world, entity_type, position) {
        Ok(entity) => {
            entity.snap_to(position, random.random::<f32>() * FULL_TURN_DEGREES, 0.0);
            Some(entity)
        }
        Err(error) => {
            log::debug!("Failed to create mob {}: {error:?}", entity_type.key);
            None
        }
    }
}

fn spawners(biome: BiomeRef, category: MobCategory) -> &'static [SpawnerData] {
    biome
        .spawners
        .get(category.name())
        .map_or(&[], Vec::as_slice)
}

/// Picks a weighted mob type and its group size.
///
/// Types without an entity implementation keep their weight and yield `None`, so the
/// implemented ones do not become more common than in vanilla.
fn random_spawner(
    biome: BiomeRef,
    category: MobCategory,
    random: &mut dyn Rng,
) -> Option<(EntityTypeRef, i32)> {
    let spawners = spawners(biome, category);
    let total_weight: i32 = spawners.iter().map(|spawner| spawner.weight).sum();
    if total_weight <= 0 {
        return None;
    }

    let mut selection = random.random_range(0..total_weight);
    let spawner = spawners.iter().find(|spawner| {
        selection -= spawner.weight;
        selection < 0
    })?;
    let entity_type = REGISTRY.entity_types.by_key(&spawner.entity_type)?;
    if !ENTITIES.has_factory(entity_type) {
        return None;
    }
    let count = random.random_range(spawner.min_count..=spawner.max_count);
    Some((entity_type, count))
}

fn random_offset(random: &mut dyn Rng, spread: i32) -> i32 {
    random.random_range(0..spread) - random.random_range(0..spread)
}

fn spawn_box(entity_type: EntityTypeRef, position: DVec3) -> WorldAabb {
    WorldAabb::entity_box(
        position.x,
        position.y,
        position.z,
        f64::from(entity_type.dimensions.half_width()),
        f64::from(entity_type.dimensions.height),
    )
}
