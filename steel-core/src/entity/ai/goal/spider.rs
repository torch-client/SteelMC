//! Attack and target goals that a spider drops in bright light.

use super::melee_attack::MeleeAttackGoal;
use super::nearest_attackable_target::NearestAttackableTargetGoal;
use super::selector::{Goal, GoalControls};
use crate::entity::{PathfinderMob, SharedEntity};

const BRIGHT_LIGHT: f32 = 0.5;
const LOSE_TARGET_CHANCE: i32 = 100;
const ATTACK_SPEED: f64 = 1.0;

fn is_in_bright_light(mob: &dyn PathfinderMob) -> bool {
    mob.get_light_level_dependent_magic_value() >= BRIGHT_LIGHT
}

pub(crate) struct SpiderAttackGoal {
    melee: MeleeAttackGoal,
}

impl SpiderAttackGoal {
    pub(crate) const fn new() -> Self {
        Self {
            melee: MeleeAttackGoal::new(ATTACK_SPEED, true),
        }
    }
}

impl Goal for SpiderAttackGoal {
    fn controls(&self) -> GoalControls {
        self.melee.controls()
    }

    fn can_use(&mut self, mob: &dyn PathfinderMob) -> bool {
        self.melee.can_use(mob) && !mob.is_vehicle()
    }

    fn can_continue_to_use(&mut self, mob: &dyn PathfinderMob) -> bool {
        if is_in_bright_light(mob) && rand::random_range(0..LOSE_TARGET_CHANCE) == 0 {
            mob.set_target(None);
            return false;
        }
        self.melee.can_continue_to_use(mob)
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

/// Looks for a new target only while the spider stands in dim light.
pub(crate) struct SpiderTargetGoal {
    nearest: NearestAttackableTargetGoal,
}

impl SpiderTargetGoal {
    pub(crate) const fn new(nearest: NearestAttackableTargetGoal) -> Self {
        Self { nearest }
    }
}

impl Goal for SpiderTargetGoal {
    fn controls(&self) -> GoalControls {
        self.nearest.controls()
    }

    fn can_use(&mut self, mob: &dyn PathfinderMob) -> bool {
        !is_in_bright_light(mob) && self.nearest.can_use(mob)
    }

    fn can_continue_to_use(&mut self, mob: &dyn PathfinderMob) -> bool {
        self.nearest.can_continue_to_use(mob)
    }

    fn start(&mut self, mob: &dyn PathfinderMob) {
        self.nearest.start(mob);
    }

    fn stop(&mut self, mob: &dyn PathfinderMob) {
        self.nearest.stop(mob);
    }
}
