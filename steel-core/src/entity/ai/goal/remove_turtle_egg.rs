use std::sync::Arc;

use glam::DVec3;
use steel_protocol::packets::game::SoundSource;
use steel_registry::blocks::block_state_ext::BlockStateExt as _;
use steel_registry::item_stack_template::ItemStackTemplate;
use steel_registry::particle_type::{ItemParticleOption, ParticleData};
use steel_registry::vanilla_game_rules::MOB_GRIEFING;
use steel_registry::{sound_events, vanilla_blocks, vanilla_items, vanilla_particle_types};
use steel_utils::BlockPos;
use steel_utils::random::Random as _;
use steel_utils::random::legacy_random::LegacyRandom;

use super::move_to_block::MoveToBlockGoal;
use super::selector::{Goal, GoalControls};
use crate::entity::{PathfinderMob, SharedEntity};
use crate::world::World;

const SEARCH_RANGE: i32 = 24;
const WAIT_AFTER_BLOCK_FOUND: i32 = 20;
const ACCEPTED_DISTANCE: f64 = 1.14;
const JUMP_SPEED: f64 = 0.3;
const STOMP_SPEED: f64 = -0.3;
const PROGRESS_SOUND_INTERVAL: i32 = 6;
const TICKS_TO_BREAK: i32 = 60;
const EGG_PARTICLE_COUNT: i32 = 3;
const EGG_PARTICLE_HEIGHT: f64 = 0.7;
const EGG_PARTICLE_SPREAD: f64 = 0.08;
const POOF_PARTICLE_COUNT: i32 = 20;
const POOF_PARTICLE_SPREAD: f64 = 0.02;
const PARTICLE_SPEED: f64 = 0.15_f32 as f64;
const FALL_DISTANCE_AFTER_STOMPING: f64 = 1.0;

/// Walks a zombie to a turtle egg and jumps on it until it breaks.
pub(crate) struct RemoveTurtleEggGoal {
    move_to_block: MoveToBlockGoal,
    ticks_since_reached: i32,
}

impl RemoveTurtleEggGoal {
    pub(crate) fn new(speed_modifier: f64, vertical_search_range: i32) -> Self {
        Self {
            move_to_block: MoveToBlockGoal::with_vertical_search_range(
                speed_modifier,
                SEARCH_RANGE,
                vertical_search_range,
                |world, pos| {
                    is_turtle_egg(world, pos)
                        && world.get_block_state(pos.above()).is_air()
                        && world.get_block_state(pos.above().above()).is_air()
                },
            )
            .with_accepted_distance(ACCEPTED_DISTANCE),
            ticks_since_reached: 0,
        }
    }
}

fn is_turtle_egg(world: &World, pos: BlockPos) -> bool {
    world.get_block_state(pos).get_block() == &vanilla_blocks::TURTLE_EGG
}

fn find_egg_near(world: &World, pos: BlockPos) -> Option<BlockPos> {
    [
        pos,
        pos.below(),
        pos.west(),
        pos.east(),
        pos.north(),
        pos.south(),
        pos.below().below(),
    ]
    .into_iter()
    .find(|candidate| is_turtle_egg(world, *candidate))
}

fn send_egg_particles(world: &World, egg_pos: BlockPos) {
    let spread = DVec3::from_array(
        [(); 3].map(|()| (f64::from(rand::random::<f32>()) - 0.5) * EGG_PARTICLE_SPREAD),
    );
    world.send_particles(
        ParticleData::new(
            &vanilla_particle_types::ITEM,
            ItemParticleOption::new(ItemStackTemplate::new(&vanilla_items::EGG)),
        ),
        particle_origin(egg_pos, EGG_PARTICLE_HEIGHT),
        EGG_PARTICLE_COUNT,
        spread,
        PARTICLE_SPEED,
    );
}

fn break_egg(world: &Arc<World>, egg_pos: BlockPos) {
    world.remove_block(egg_pos, false);
    let mut random = LegacyRandom::from_seed(rand::random());
    for _ in 0..POOF_PARTICLE_COUNT {
        let spread =
            DVec3::from_array([(); 3].map(|()| random.next_gaussian() * POOF_PARTICLE_SPREAD));
        world.send_particles(
            ParticleData::simple(&vanilla_particle_types::POOF),
            particle_origin(egg_pos, 0.0),
            1,
            spread,
            PARTICLE_SPEED,
        );
    }
    world.play_block_sound(
        &sound_events::ENTITY_TURTLE_EGG_BREAK,
        egg_pos,
        0.7,
        rand::random::<f32>().mul_add(0.2, 0.9),
        None,
    );
}

fn particle_origin(pos: BlockPos, height: f64) -> DVec3 {
    DVec3::new(
        f64::from(pos.x()) + 0.5,
        f64::from(pos.y()) + height,
        f64::from(pos.z()) + 0.5,
    )
}

fn set_vertical_speed(mob: &dyn PathfinderMob, speed: f64) {
    let velocity = mob.velocity();
    mob.set_velocity(DVec3::new(velocity.x, speed, velocity.z));
}

impl Goal for RemoveTurtleEggGoal {
    fn controls(&self) -> GoalControls {
        self.move_to_block.controls()
    }

    fn can_use(&mut self, mob: &dyn PathfinderMob) -> bool {
        mob.level()
            .is_some_and(|world| world.get_game_rule(&MOB_GRIEFING))
            && self
                .move_to_block
                .can_use_with_found_delay(mob, WAIT_AFTER_BLOCK_FOUND)
    }

    fn can_continue_to_use(&mut self, mob: &dyn PathfinderMob) -> bool {
        self.move_to_block.can_continue_to_use(mob)
    }

    fn start(&mut self, mob: &dyn PathfinderMob) {
        self.move_to_block.start(mob);
        self.ticks_since_reached = 0;
    }

    fn stop(&mut self, mob: &dyn PathfinderMob) {
        self.move_to_block.stop(mob);
        mob.set_fall_distance(FALL_DISTANCE_AFTER_STOMPING);
    }

    fn requires_update_every_tick(&self) -> bool {
        self.move_to_block.requires_update_every_tick()
    }

    fn tick(&mut self, mob: &dyn PathfinderMob, entity: &SharedEntity) {
        self.move_to_block.tick(mob, entity);
        if !self.move_to_block.is_reached_target() {
            return;
        }
        let Some(world) = mob.level() else {
            return;
        };
        let Some(egg_pos) = find_egg_near(&world, mob.block_position()) else {
            return;
        };

        if self.ticks_since_reached > 0 {
            set_vertical_speed(mob, JUMP_SPEED);
            send_egg_particles(&world, egg_pos);
        }
        if self.ticks_since_reached % 2 == 0 {
            set_vertical_speed(mob, STOMP_SPEED);
            if self.ticks_since_reached % PROGRESS_SOUND_INTERVAL == 0 {
                world.play_sound(
                    &sound_events::ENTITY_ZOMBIE_DESTROY_EGG,
                    SoundSource::Hostile,
                    self.move_to_block.block_pos(),
                    0.5,
                    rand::random::<f32>().mul_add(0.2, 0.9),
                    None,
                );
            }
        }
        if self.ticks_since_reached > TICKS_TO_BREAK {
            break_egg(&world, egg_pos);
        }
        self.ticks_since_reached += 1;
    }
}
