//! Goals of the enderman: staring contests, revenge, and carrying blocks.

use std::sync::Arc;

use glam::DVec3;
use steel_registry::blocks::block_state_ext::BlockStateExt as _;
use steel_registry::vanilla_block_tags::BlockTag;
use steel_registry::vanilla_game_rules::{MOB_GRIEFING, UNIVERSAL_ANGER};
use steel_registry::{vanilla_blocks, vanilla_entities, vanilla_game_events};
use steel_utils::types::UpdateFlags;
use steel_utils::{BlockPos, BlockStateId, Downcast as _, WorldAabb};

use super::reduced_tick_delay;
use super::selector::{Goal, GoalControls};
use super::target_goal::{TargetGoalBase, follow_distance};
use crate::behavior::BLOCK_BEHAVIORS;
use crate::entity::ai::control::{DEFAULT_LOOK_X_MAX_ROT_ANGLE, DEFAULT_LOOK_Y_MAX_ROT_SPEED};
use crate::entity::ai::targeting::TargetingConditions;
use crate::entity::entities::EndermanEntity;
use crate::entity::{Entity, PathfinderMob, SharedEntity};
use crate::player::Player;
use crate::world::game_event::GameEventContext;
use crate::world::{ClipBlockShape, ClipFluid, World};

const FREEZE_RANGE_SQR: f64 = 256.0;
const CLOSE_STARE_RANGE_SQR: f64 = 16.0;
const CHASE_TELEPORT_RANGE_SQR: f64 = 256.0;
const AGGRO_DELAY: i32 = 5;
const CHASE_TELEPORT_DELAY: i32 = 30;
const STARE_BACK_TURN_SPEED: f32 = 10.0;
const UNBOUNDED_RANGE: f64 = -1.0;
const LEAVE_BLOCK_CHANCE: i32 = 2000;
const TAKE_BLOCK_CHANCE: i32 = 20;

fn is_griefing_allowed(mob: &dyn PathfinderMob) -> bool {
    mob.level()
        .is_some_and(|world| world.get_game_rule(&MOB_GRIEFING))
}

/// Returns a random block around `origin`: `horizontal` blocks each way and `height` blocks up.
fn random_nearby_block(origin: DVec3, horizontal: f64, height: f64) -> BlockPos {
    let offset = || rand::random::<f64>() * horizontal * 2.0 - horizontal;
    BlockPos::containing(
        origin.x + offset(),
        origin.y + rand::random::<f64>() * height,
        origin.z + offset(),
    )
}

/// Holds an enderman still while its target looks it in the eye.
pub(crate) struct FreezeWhenLookedAtGoal {
    target: Option<SharedEntity>,
}

impl FreezeWhenLookedAtGoal {
    pub(crate) const fn new() -> Self {
        Self { target: None }
    }
}

impl Goal for FreezeWhenLookedAtGoal {
    fn controls(&self) -> GoalControls {
        GoalControls::JUMP | GoalControls::MOVE
    }

    fn can_use(&mut self, mob: &dyn PathfinderMob) -> bool {
        self.target = mob.target();
        let (Some(target), Some(enderman)) =
            (&self.target, mob.downcast_ref::<EndermanEntity>())
        else {
            return false;
        };
        target.as_player().is_some_and(|player| {
            player.position().distance_squared(mob.position()) <= FREEZE_RANGE_SQR
                && enderman.is_stared_at_by(player)
        })
    }

    fn start(&mut self, mob: &dyn PathfinderMob) {
        mob.mob_base().navigation().lock().stop();
    }

    fn tick(&mut self, mob: &dyn PathfinderMob, _entity: &SharedEntity) {
        let Some(target) = &self.target else {
            return;
        };
        let position = target.position();
        mob.mob_base().controls().lock().look_control.set_look_at(
            DVec3::new(position.x, target.get_eye_y(), position.z),
            DEFAULT_LOOK_Y_MAX_ROT_SPEED,
            DEFAULT_LOOK_X_MAX_ROT_ANGLE,
        );
    }
}

/// Puts the carried block down somewhere next to the enderman.
pub(crate) struct LeaveBlockGoal;

impl LeaveBlockGoal {
    fn can_place(
        world: &Arc<World>,
        enderman: &EndermanEntity,
        pos: BlockPos,
        carried: BlockStateId,
    ) -> bool {
        let below = pos.below();
        let below_state = world.get_block_state(below);
        if !world.get_block_state(pos).is_air()
            || below_state.is_air()
            || below_state.get_block() == &vanilla_blocks::BEDROCK
            || !world.is_collision_shape_full_block_at(below, below_state)
            || !BLOCK_BEHAVIORS
                .get_behavior(carried.get_block())
                .can_survive(carried, world, pos)
        {
            return false;
        }

        let (x, y, z) = (f64::from(pos.x()), f64::from(pos.y()), f64::from(pos.z()));
        let block_box = WorldAabb::new(x, y, z, x + 1.0, y + 1.0, z + 1.0);
        !world.has_entity_in_aabb_matching(&block_box, |entity| {
            entity.id() != enderman.id() && !entity.is_spectator()
        })
    }
}

impl Goal for LeaveBlockGoal {
    fn controls(&self) -> GoalControls {
        GoalControls::EMPTY
    }

    fn can_use(&mut self, mob: &dyn PathfinderMob) -> bool {
        mob.downcast_ref::<EndermanEntity>()
            .is_some_and(|enderman| enderman.carried_block().is_some())
            && is_griefing_allowed(mob)
            && rand::random_range(0..reduced_tick_delay(LEAVE_BLOCK_CHANCE)) == 0
    }

    fn tick(&mut self, mob: &dyn PathfinderMob, _entity: &SharedEntity) {
        let Some(enderman) = mob.downcast_ref::<EndermanEntity>() else {
            return;
        };
        let (Some(world), Some(carried)) = (mob.level(), enderman.carried_block()) else {
            return;
        };
        let pos = random_nearby_block(mob.position(), 1.0, 2.0);
        let carried = world.update_from_neighbor_shapes(carried, pos);
        if !Self::can_place(&world, enderman, pos, carried) {
            return;
        }
        world.set_block(pos, carried, UpdateFlags::UPDATE_ALL);
        world.game_event(
            &vanilla_game_events::BLOCK_PLACE,
            pos,
            &GameEventContext::new(Some(enderman), Some(carried)),
        );
        enderman.set_carried_block(None);
    }
}

/// Picks up a holdable block within reach.
pub(crate) struct TakeBlockGoal;

impl Goal for TakeBlockGoal {
    fn controls(&self) -> GoalControls {
        GoalControls::EMPTY
    }

    fn can_use(&mut self, mob: &dyn PathfinderMob) -> bool {
        mob.downcast_ref::<EndermanEntity>()
            .is_some_and(|enderman| enderman.carried_block().is_none())
            && is_griefing_allowed(mob)
            && rand::random_range(0..reduced_tick_delay(TAKE_BLOCK_CHANCE)) == 0
    }

    fn tick(&mut self, mob: &dyn PathfinderMob, _entity: &SharedEntity) {
        let Some(enderman) = mob.downcast_ref::<EndermanEntity>() else {
            return;
        };
        let Some(world) = mob.level() else {
            return;
        };
        let pos = random_nearby_block(mob.position(), 2.0, 3.0);
        let state = world.get_block_state(pos);
        if !state.get_block().has_tag(&BlockTag::ENDERMAN_HOLDABLE) {
            return;
        }

        let to = pos.get_center();
        let own_column = mob.block_position().get_center();
        let from = DVec3::new(own_column.x, to.y, own_column.z);
        let hit = world.clip(from, to, ClipBlockShape::Outline, ClipFluid::None);
        if hit.block_pos != pos {
            return;
        }

        world.remove_block(pos, false);
        world.game_event(
            &vanilla_game_events::BLOCK_DESTROY,
            pos,
            &GameEventContext::new(Some(enderman), Some(state)),
        );
        enderman.set_carried_block(Some(state.get_block().default_state()));
    }
}

/// Goes after a player who stared at the enderman, teleporting to close in or to dodge the stare.
pub(crate) struct LookForPlayerGoal {
    target_goal: TargetGoalBase,
    /// The player who provoked the enderman, until the aggro delay is over.
    pending_target: Option<SharedEntity>,
    target: Option<SharedEntity>,
    aggro_time: i32,
    teleport_time: i32,
}

impl LookForPlayerGoal {
    pub(crate) const fn new() -> Self {
        Self {
            target_goal: TargetGoalBase::new(false, false),
            pending_target: None,
            target: None,
            aggro_time: 0,
            teleport_time: 0,
        }
    }
}

fn is_provoked_by(enderman: &EndermanEntity, player: &Player, world: &World) -> bool {
    (enderman.is_stared_at_by(player) || enderman.is_angry_at(player, world))
        && !enderman.has_indirect_passenger(player)
}

impl Goal for LookForPlayerGoal {
    fn controls(&self) -> GoalControls {
        GoalControls::TARGET
    }

    fn can_use(&mut self, mob: &dyn PathfinderMob) -> bool {
        let Some(enderman) = mob.downcast_ref::<EndermanEntity>() else {
            return false;
        };
        let Some(world) = mob.level() else {
            return false;
        };
        let conditions = TargetingConditions::for_combat().range(follow_distance(mob));
        self.pending_target = world
            .nearest_player(mob.position(), UNBOUNDED_RANGE, |player| {
                is_provoked_by(enderman, player, &world)
                    && conditions.test(&world, Some(mob), player)
            })
            .map(|player| -> SharedEntity { player });
        self.pending_target.is_some()
    }

    fn can_continue_to_use(&mut self, mob: &dyn PathfinderMob) -> bool {
        let Some(enderman) = mob.downcast_ref::<EndermanEntity>() else {
            return false;
        };
        let Some(world) = mob.level() else {
            return false;
        };
        if let Some(pending) = &self.pending_target {
            let is_provoked = pending
                .as_player()
                .is_some_and(|player| is_provoked_by(enderman, player, &world));
            if is_provoked {
                mob.turn_towards(
                    pending.as_ref(),
                    STARE_BACK_TURN_SPEED,
                    STARE_BACK_TURN_SPEED,
                );
            }
            return is_provoked;
        }

        if let Some(target) = &self.target {
            if enderman.has_indirect_passenger(target.as_ref()) {
                return false;
            }
            let conditions = TargetingConditions::for_combat().ignore_line_of_sight();
            if target
                .as_living_entity()
                .is_some_and(|living| conditions.test(&world, Some(mob), living))
            {
                return true;
            }
        }
        self.target_goal.can_continue_to_use(mob)
    }

    fn start(&mut self, mob: &dyn PathfinderMob) {
        self.aggro_time = reduced_tick_delay(AGGRO_DELAY);
        self.teleport_time = 0;
        if let Some(enderman) = mob.downcast_ref::<EndermanEntity>() {
            enderman.set_stared_at();
        }
    }

    fn stop(&mut self, mob: &dyn PathfinderMob) {
        self.pending_target = None;
        self.target = None;
        self.target_goal.stop(mob);
    }

    fn tick(&mut self, mob: &dyn PathfinderMob, _entity: &SharedEntity) {
        let Some(enderman) = mob.downcast_ref::<EndermanEntity>() else {
            return;
        };
        if mob.target().is_none() {
            self.target = None;
        }

        if self.pending_target.is_some() {
            self.aggro_time -= 1;
            if self.aggro_time <= 0 {
                self.target = self.pending_target.take();
                mob.set_target(self.target.as_ref());
                self.target_goal.start();
            }
            return;
        }

        let Some(target) = &self.target else {
            return;
        };
        let Some(player) = target.as_player() else {
            return;
        };
        if mob.is_passenger() {
            return;
        }
        let distance_sqr = player.position().distance_squared(mob.position());
        if enderman.is_stared_at_by(player) {
            if distance_sqr < CLOSE_STARE_RANGE_SQR {
                enderman.teleport_randomly();
            }
            self.teleport_time = 0;
        } else if distance_sqr > CHASE_TELEPORT_RANGE_SQR {
            let is_ready = self.teleport_time >= reduced_tick_delay(CHASE_TELEPORT_DELAY);
            self.teleport_time += 1;
            if is_ready && enderman.teleport_towards(player) {
                self.teleport_time = 0;
            }
        }
    }
}

/// With `universal_anger` on, turns a grudge against one player into one against all of them.
pub(crate) struct ResetUniversalAngerGoal {
    last_hurt_timestamp: i32,
}

impl ResetUniversalAngerGoal {
    pub(crate) const fn new() -> Self {
        Self {
            last_hurt_timestamp: 0,
        }
    }
}

impl Goal for ResetUniversalAngerGoal {
    fn controls(&self) -> GoalControls {
        GoalControls::EMPTY
    }

    fn can_use(&mut self, mob: &dyn PathfinderMob) -> bool {
        mob.level()
            .is_some_and(|world| world.get_game_rule(&UNIVERSAL_ANGER))
            && mob
                .last_hurt_by_mob()
                .is_some_and(|attacker| attacker.entity_type() == &vanilla_entities::PLAYER)
            && mob.last_hurt_by_mob_timestamp() > self.last_hurt_timestamp
    }

    fn start(&mut self, mob: &dyn PathfinderMob) {
        self.last_hurt_timestamp = mob.last_hurt_by_mob_timestamp();
        if let Some(enderman) = mob.downcast_ref::<EndermanEntity>() {
            enderman.stop_being_angry();
            enderman.start_anger_timer();
        }
    }
}
