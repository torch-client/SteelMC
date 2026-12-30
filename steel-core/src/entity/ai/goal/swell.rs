use steel_utils::Downcast as _;

use super::selector::{Goal, GoalControls};
use crate::entity::entities::CreeperEntity;
use crate::entity::{LivingEntity, PathfinderMob, SharedEntity};

const START_DISTANCE_SQR: f64 = 9.0;
const STOP_DISTANCE_SQR: f64 = 49.0;

/// Makes a creeper stand still and swell while its target stays close and visible.
pub(crate) struct SwellGoal {
    target: Option<SharedEntity>,
}

impl SwellGoal {
    pub(crate) const fn new() -> Self {
        Self { target: None }
    }

    fn should_swell(&self, mob: &dyn PathfinderMob) -> bool {
        self.target.as_ref().is_some_and(|target| {
            is_living(target)
                && mob.position().distance_squared(target.position()) <= STOP_DISTANCE_SQR
                && mob.has_line_of_sight_cached(target.as_ref())
        })
    }
}

fn is_living(target: &SharedEntity) -> bool {
    target
        .as_living_entity()
        .is_some_and(|living| !LivingEntity::is_dead_or_dying(living))
}

impl Goal for SwellGoal {
    fn controls(&self) -> GoalControls {
        GoalControls::MOVE
    }

    fn can_use(&mut self, mob: &dyn PathfinderMob) -> bool {
        let Some(creeper) = mob.downcast_ref::<CreeperEntity>() else {
            return false;
        };
        creeper.swell_dir() > 0
            || mob.target().is_some_and(|target| {
                is_living(&target)
                    && mob.position().distance_squared(target.position()) < START_DISTANCE_SQR
            })
    }

    fn start(&mut self, mob: &dyn PathfinderMob) {
        mob.mob_base().navigation().lock().stop();
        self.target = mob.target();
    }

    fn stop(&mut self, _mob: &dyn PathfinderMob) {
        self.target = None;
    }

    fn requires_update_every_tick(&self) -> bool {
        true
    }

    fn tick(&mut self, mob: &dyn PathfinderMob, _entity: &SharedEntity) {
        let Some(creeper) = mob.downcast_ref::<CreeperEntity>() else {
            return;
        };
        creeper.set_swell_dir(if self.should_swell(mob) { 1 } else { -1 });
    }
}
