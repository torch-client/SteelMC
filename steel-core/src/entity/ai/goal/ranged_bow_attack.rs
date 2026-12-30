//! Goals a skeleton switches between when the item in its hand changes.

use glam::DVec3;
use steel_registry::vanilla_items;
use steel_utils::Downcast as _;
use steel_utils::types::Difficulty;

use super::melee_attack::MeleeAttackGoal;
use super::selector::{Goal, GoalControls};
use crate::entity::entities::SkeletonEntity;
use crate::entity::{PathfinderMob, SharedEntity};

const ATTACK_INTERVAL: i32 = 40;
const HARD_ATTACK_INTERVAL: i32 = 20;
const ATTACK_RADIUS: f64 = 15.0;
const ATTACK_RADIUS_SQR: f64 = ATTACK_RADIUS * ATTACK_RADIUS;
const RETREAT_RADIUS_SQR: f64 = ATTACK_RADIUS_SQR * 0.25;
const APPROACH_RADIUS_SQR: f64 = ATTACK_RADIUS_SQR * 0.75;
const SEE_TIME_BEFORE_STRAFING: i32 = 20;
const STRAFE_CHANGE_INTERVAL: i32 = 20;
const STRAFE_CHANGE_CHANCE: f64 = 0.3;
const STRAFE_SPEED: f32 = 0.5;
const GIVE_UP_SEE_TIME: i32 = -60;
const FULL_PULL_TICKS: i32 = 20;
const TURN_SPEED: f32 = 30.0;
const NOT_STRAFING: i32 = -1;

fn is_holding_bow(mob: &dyn PathfinderMob) -> bool {
    mob.is_holding(&mut |item| item.is(&vanilla_items::BOW))
}

/// Keeps within bow range of the target, strafes, and shoots.
pub(crate) struct RangedBowAttackGoal {
    speed_modifier: f64,
    attack_time: i32,
    see_time: i32,
    strafing_clockwise: bool,
    strafing_backwards: bool,
    strafing_time: i32,
}

impl RangedBowAttackGoal {
    pub(crate) const fn new(speed_modifier: f64) -> Self {
        Self {
            speed_modifier,
            attack_time: -1,
            see_time: 0,
            strafing_clockwise: false,
            strafing_backwards: false,
            strafing_time: NOT_STRAFING,
        }
    }

    fn update_see_time(&mut self, has_line_of_sight: bool) {
        if has_line_of_sight != (self.see_time > 0) {
            self.see_time = 0;
        }
        self.see_time += if has_line_of_sight { 1 } else { -1 };
    }

    fn move_around_target(
        &mut self,
        mob: &dyn PathfinderMob,
        target: &SharedEntity,
        distance_sqr: f64,
    ) {
        if distance_sqr <= ATTACK_RADIUS_SQR && self.see_time >= SEE_TIME_BEFORE_STRAFING {
            mob.mob_base().navigation().lock().stop();
            self.strafing_time += 1;
        } else {
            mob.move_to_pos(target.position(), self.speed_modifier);
            self.strafing_time = NOT_STRAFING;
        }

        if self.strafing_time >= STRAFE_CHANGE_INTERVAL {
            if f64::from(rand::random::<f32>()) < STRAFE_CHANGE_CHANCE {
                self.strafing_clockwise = !self.strafing_clockwise;
            }
            if f64::from(rand::random::<f32>()) < STRAFE_CHANGE_CHANCE {
                self.strafing_backwards = !self.strafing_backwards;
            }
            self.strafing_time = 0;
        }

        if self.strafing_time == NOT_STRAFING {
            let position = target.position();
            mob.mob_base().controls().lock().look_control.set_look_at(
                DVec3::new(position.x, target.get_eye_y(), position.z),
                TURN_SPEED,
                TURN_SPEED,
            );
            return;
        }

        if distance_sqr > APPROACH_RADIUS_SQR {
            self.strafing_backwards = false;
        } else if distance_sqr < RETREAT_RADIUS_SQR {
            self.strafing_backwards = true;
        }
        let forward = if self.strafing_backwards {
            -STRAFE_SPEED
        } else {
            STRAFE_SPEED
        };
        let right = if self.strafing_clockwise {
            STRAFE_SPEED
        } else {
            -STRAFE_SPEED
        };
        if let Some(vehicle) = mob.controlled_mob_vehicle()
            && let Some(vehicle) = vehicle.as_mob()
        {
            vehicle
                .mob_base()
                .controls()
                .lock()
                .move_control
                .strafe(forward, right);
            vehicle.turn_towards(target.as_ref(), TURN_SPEED, TURN_SPEED);
        } else {
            mob.mob_base()
                .controls()
                .lock()
                .move_control
                .strafe(forward, right);
        }
        mob.turn_towards(target.as_ref(), TURN_SPEED, TURN_SPEED);
    }
}

impl Goal for RangedBowAttackGoal {
    fn controls(&self) -> GoalControls {
        GoalControls::MOVE | GoalControls::LOOK
    }

    fn can_use(&mut self, mob: &dyn PathfinderMob) -> bool {
        mob.target().is_some() && is_holding_bow(mob)
    }

    fn can_continue_to_use(&mut self, mob: &dyn PathfinderMob) -> bool {
        is_holding_bow(mob)
            && (mob.target().is_some() || !mob.mob_base().navigation().lock().is_done())
    }

    fn start(&mut self, mob: &dyn PathfinderMob) {
        mob.set_aggressive(true);
    }

    fn stop(&mut self, mob: &dyn PathfinderMob) {
        mob.set_aggressive(false);
        self.see_time = 0;
        self.attack_time = -1;
        mob.stop_using_item();
    }

    fn requires_update_every_tick(&self) -> bool {
        true
    }

    fn tick(&mut self, mob: &dyn PathfinderMob, entity: &SharedEntity) {
        let Some(target) = mob.target() else {
            return;
        };
        let Some(skeleton) = mob.downcast_ref::<SkeletonEntity>() else {
            return;
        };

        let distance_sqr = mob.position().distance_squared(target.position());
        let has_line_of_sight = mob.has_line_of_sight_cached(target.as_ref());
        self.update_see_time(has_line_of_sight);
        self.move_around_target(mob, &target, distance_sqr);

        if mob.is_using_item() {
            if !has_line_of_sight && self.see_time < GIVE_UP_SEE_TIME {
                mob.stop_using_item();
            } else if has_line_of_sight {
                let pull_ticks = skeleton.ticks_using_item();
                if pull_ticks >= FULL_PULL_TICKS {
                    mob.stop_using_item();
                    skeleton.shoot_at(entity, &target, pull_ticks);
                    let is_hard = mob
                        .level()
                        .is_some_and(|world| world.difficulty() == Difficulty::Hard);
                    self.attack_time = if is_hard {
                        HARD_ATTACK_INTERVAL
                    } else {
                        ATTACK_INTERVAL
                    };
                }
            }
        } else {
            self.attack_time -= 1;
            if self.attack_time <= 0 && self.see_time >= GIVE_UP_SEE_TIME {
                skeleton.start_drawing_bow();
            }
        }
    }
}

/// Melee attack for a skeleton that holds anything but a bow.
pub(crate) struct UnarmedMeleeAttackGoal {
    melee: MeleeAttackGoal,
}

impl UnarmedMeleeAttackGoal {
    pub(crate) const fn new(speed_modifier: f64) -> Self {
        Self {
            melee: MeleeAttackGoal::new(speed_modifier, false),
        }
    }
}

impl Goal for UnarmedMeleeAttackGoal {
    fn controls(&self) -> GoalControls {
        self.melee.controls()
    }

    fn can_use(&mut self, mob: &dyn PathfinderMob) -> bool {
        !is_holding_bow(mob) && self.melee.can_use(mob)
    }

    fn can_continue_to_use(&mut self, mob: &dyn PathfinderMob) -> bool {
        !is_holding_bow(mob) && self.melee.can_continue_to_use(mob)
    }

    fn start(&mut self, mob: &dyn PathfinderMob) {
        self.melee.start(mob);
    }

    fn stop(&mut self, mob: &dyn PathfinderMob) {
        self.melee.stop(mob);
    }

    fn requires_update_every_tick(&self) -> bool {
        self.melee.requires_update_every_tick()
    }

    fn tick(&mut self, mob: &dyn PathfinderMob, entity: &SharedEntity) {
        self.melee.tick(mob, entity);
    }
}
