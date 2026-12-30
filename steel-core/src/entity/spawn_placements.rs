//! Entity-type spawn placement dispatch.

use rand::Rng;
use steel_registry::blocks::block_state_ext::BlockStateExt as _;
use steel_registry::blocks::shapes::is_offset_shape_full_block;
use steel_registry::entity_type::{EntityTypeRef, MobCategory};
use steel_registry::fluid::FluidStateExt as _;
use steel_registry::{vanilla_block_tags::BlockTag, vanilla_entities};
use steel_utils::{BlockPos, types::Difficulty};

use crate::behavior::{BLOCK_BEHAVIORS, BlockStateBehaviorExt as _};
use crate::entity::ai::path::PathComputationType;
use crate::entity::dismount_helper::is_block_dangerous;
use crate::entity::{ENTITIES, EntitySpawnReason};
use crate::world::{LevelReader, SignalQueryContext, World};

/// Surroundings a mob needs at its spawn position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SpawnPlacementType {
    OnGround,
    InWater,
    InLava,
}

impl SpawnPlacementType {
    /// Every water category spawns in water, so only the exceptions are listed by type.
    fn of(entity_type: EntityTypeRef) -> Self {
        let key = &entity_type.key;
        if *key == vanilla_entities::STRIDER.key {
            return Self::InLava;
        }
        if *key == vanilla_entities::DROWNED.key
            || *key == vanilla_entities::GUARDIAN.key
            || *key == vanilla_entities::ELDER_GUARDIAN.key
        {
            return Self::InWater;
        }

        match entity_type.mob_category {
            MobCategory::Axolotls
            | MobCategory::UndergroundWaterCreature
            | MobCategory::WaterCreature
            | MobCategory::WaterAmbient => Self::InWater,
            MobCategory::Monster
            | MobCategory::Creature
            | MobCategory::Ambient
            | MobCategory::Misc => Self::OnGround,
        }
    }
}

/// Vanilla `SpawnPlacements`.
///
/// Predicates are each entity's `SPAWN_RULE`, registered by `#[entity_behavior(spawn_rule)]`.
/// Every implemented mob uses the `MotionBlockingNoLeaves` heightmap, so it is not modeled here.
pub(crate) struct SpawnPlacements;

impl SpawnPlacements {
    /// Checks the vanilla placement predicate used by normal mob spawners.
    pub(crate) fn check_spawner_spawn_rules(
        entity_type: EntityTypeRef,
        world: &World,
        pos: BlockPos,
        random: &mut dyn Rng,
    ) -> bool {
        Self::check_spawn_rules(
            entity_type,
            world,
            world.difficulty(),
            EntitySpawnReason::Spawner,
            pos,
            random,
        )
    }

    /// Checks the entity type's spawn rule against `level`.
    pub(crate) fn check_spawn_rules(
        entity_type: EntityTypeRef,
        level: &dyn LevelReader,
        difficulty: Difficulty,
        spawn_reason: EntitySpawnReason,
        pos: BlockPos,
        random: &mut dyn Rng,
    ) -> bool {
        if !entity_type.allowed_in_peaceful && difficulty == Difficulty::Peaceful {
            return false;
        }

        ENTITIES
            .spawn_rule(entity_type)
            .is_none_or(|rule| rule(entity_type, level, spawn_reason, pos, random))
    }

    /// Checks the blocks around `pos` for the entity type's placement. Callers check the
    /// world border.
    pub(crate) fn is_spawn_position_ok(
        entity_type: EntityTypeRef,
        level: &dyn LevelReader,
        pos: BlockPos,
    ) -> bool {
        match SpawnPlacementType::of(entity_type) {
            SpawnPlacementType::InWater => {
                let above = pos.above();
                let above_state = level.get_block_state(above);
                level.get_block_state(pos).get_fluid_state().is_water()
                    && !BLOCK_BEHAVIORS
                        .get_behavior(above_state.get_block())
                        .is_redstone_conductor(above_state, level, above)
            }
            SpawnPlacementType::InLava => level.get_block_state(pos).get_fluid_state().is_lava(),
            SpawnPlacementType::OnGround => {
                let below = pos.below();
                let below_state = level.get_block_state(below);
                BLOCK_BEHAVIORS
                    .get_behavior(below_state.get_block())
                    .is_valid_spawn(below_state, level, below, entity_type)
                    && is_valid_empty_spawn_block(entity_type, level, pos)
                    && is_valid_empty_spawn_block(entity_type, level, pos.above())
            }
        }
    }

    /// Moves a surface position to where the entity type's placement expects it.
    pub(crate) fn adjust_spawn_position(
        entity_type: EntityTypeRef,
        level: &dyn LevelReader,
        pos: BlockPos,
    ) -> BlockPos {
        let below = pos.below();
        if SpawnPlacementType::of(entity_type) == SpawnPlacementType::OnGround
            && level
                .get_block_state(below)
                .is_pathfindable(PathComputationType::Land)
        {
            below
        } else {
            pos
        }
    }
}

fn is_valid_empty_spawn_block(
    entity_type: EntityTypeRef,
    level: &dyn LevelReader,
    pos: BlockPos,
) -> bool {
    let state = level.get_block_state(pos);
    let block = state.get_block();
    !is_offset_shape_full_block(state.get_collision_shape_at(pos))
        && !BLOCK_BEHAVIORS
            .get_behavior(block)
            .is_signal_source(state, SignalQueryContext::DEFAULT)
        && state.get_fluid_state().is_empty()
        && !block.has_tag(&BlockTag::PREVENT_MOB_SPAWNING_INSIDE)
        && !is_block_dangerous(entity_type.fire_immune, state)
}
