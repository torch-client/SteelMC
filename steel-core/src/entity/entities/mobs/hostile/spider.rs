use std::sync::{Arc, Weak};

use glam::DVec3;
use simdnbt::borrow::NbtCompound as BorrowedNbtCompoundView;
use simdnbt::owned::NbtCompound;
use steel_macros::entity_behavior;
use steel_protocol::packets::game::SoundSource;
use steel_registry::blocks::block_state_ext::BlockStateExt as _;
use steel_registry::entity_type::{EntityAttachment, EntityDimensions, EntityTypeRef};
use steel_registry::mob_effect::MobEffectRef;
use steel_registry::sound_event::SoundEventRef;
use steel_registry::vanilla_entity_data::SpiderEntityData;
use steel_registry::{
    sound_events, vanilla_attributes, vanilla_blocks, vanilla_entities, vanilla_mob_effects,
};
use steel_utils::locks::SyncMutex;
use steel_utils::types::Difficulty;
use steel_utils::{BlockPos, BlockStateId, DowncastType, DowncastTypeKey};

use crate::entity::ai::goal::{
    AvoidEntityGoal, FloatGoal, HurtByTargetGoal, LeapAtTargetGoal, LookAtPlayerGoal,
    NearestAttackableTargetGoal, RandomLookAroundGoal, SpiderAttackGoal, SpiderTargetGoal,
    WaterAvoidingRandomStrollGoal,
};
use crate::entity::damage::DamageSource;
use crate::entity::{
    DefaultEntityPush, ENTITIES, Entity, EntityBase, EntityBaseLoad, EntityPose, EntitySpawnReason,
    EntitySyncedData, LivingEntity, LivingEntityBase, LivingEntitySyncedData, Mob, MobBase,
    MobEffectInstance, Monster, PathfinderMob, SharedEntity, SpawnGroupData, SpawnRule,
    entity_selector, finalize_mob_spawn, start_riding_entities, sync_dirty_mob_effects,
};
use crate::physics::MoveResult;
use crate::world::{DifficultyInstance, World};

const DEFAULT_STEP_HEIGHT: f32 = 0.6;
const XP_REWARD: i32 = 5;
const CLIMBING_FLAG: i8 = 1;
const AVOID_ARMADILLO_DISTANCE: f32 = 6.0;
const LEAP_VELOCITY: f32 = 0.4;
const JOCKEY_CHANCE: i32 = 100;
const GROUP_EFFECT_CHANCE: f32 = 0.1;
const RIDING_HEIGHT: f64 = 0.3125;

/// Picks the effect shared by a group of spiders on hard difficulty.
fn random_group_effect() -> MobEffectRef {
    match rand::random_range(0..5) {
        0 | 1 => vanilla_mob_effects::SPEED,
        2 => vanilla_mob_effects::STRENGTH,
        3 => vanilla_mob_effects::REGENERATION,
        _ => vanilla_mob_effects::INVISIBILITY,
    }
}

/// A spider, which climbs walls and ignores players in bright light.
#[entity_behavior(class = "Spider", spawn_rule)]
pub struct SpiderEntity {
    base: EntityBase,
    entity_type: EntityTypeRef,
    living_base: LivingEntityBase,
    mob_base: MobBase,
    entity_data: SyncMutex<SpiderEntityData>,
    /// Where the spider keeps walking, and so climbing, once its path has run out.
    climb_target: SyncMutex<Option<BlockPos>>,
}

// SAFETY: The owner-scoped type key uniquely identifies SpiderEntity.
unsafe impl DowncastType for SpiderEntity {
    const TYPE_KEY: DowncastTypeKey = DowncastTypeKey::new("steel:entity/spider");
}

impl SpiderEntity {
    pub(crate) const SPAWN_RULE: SpawnRule = Self::check_dark_spawn_rules;

    /// Creates a new spider entity instance.
    #[must_use]
    pub fn new(entity_type: EntityTypeRef, id: i32, position: DVec3, world: Weak<World>) -> Self {
        Self::new_with_base(
            EntityBase::new(id, position, entity_type.dimensions, world),
            entity_type,
        )
    }

    /// Loads a saved spider entity.
    #[must_use]
    pub fn from_saved(entity_type: EntityTypeRef, load: EntityBaseLoad) -> Self {
        Self::new_with_base(
            EntityBase::from_load(load, entity_type.dimensions),
            entity_type,
        )
    }

    fn new_with_base(base: EntityBase, entity_type: EntityTypeRef) -> Self {
        let living_base = LivingEntityBase::new(entity_type);
        let mob_base = MobBase::new();
        mob_base.set_xp_reward(XP_REWARD);
        let mut entity_data = SpiderEntityData::new();
        living_base.initialize_synced_data(&mut entity_data);

        {
            let mut goal_selector = mob_base.goal_selector().lock();
            goal_selector.add_goal(1, FloatGoal::new(&mob_base));
            goal_selector.add_goal(
                2,
                // TODO: ignore rolled-up armadillos once armadillos exist.
                AvoidEntityGoal::with_selector(AVOID_ARMADILLO_DISTANCE, 1.0, 1.2, |target, _| {
                    target.entity_type() == &vanilla_entities::ARMADILLO
                        && entity_selector::no_creative_or_spectator(
                            target.as_entity_event_source(),
                        )
                }),
            );
            goal_selector.add_goal(3, LeapAtTargetGoal::new(LEAP_VELOCITY));
            goal_selector.add_goal(4, SpiderAttackGoal::new());
            goal_selector.add_goal(5, WaterAvoidingRandomStrollGoal::new(0.8));
            goal_selector.add_goal(6, LookAtPlayerGoal::new(8.0));
            goal_selector.add_goal(6, RandomLookAroundGoal::new());
        }

        {
            let mut target_selector = mob_base.target_selector().lock();
            target_selector.add_goal(1, HurtByTargetGoal::new());
            target_selector.add_goal(
                2,
                SpiderTargetGoal::new(NearestAttackableTargetGoal::new_for_players(
                    true,
                    |_, _| true,
                )),
            );
            target_selector.add_goal(
                3,
                SpiderTargetGoal::new(NearestAttackableTargetGoal::new(true, |target, _| {
                    target.entity_type() == &vanilla_entities::IRON_GOLEM
                })),
            );
        }

        Self {
            base,
            entity_type,
            living_base,
            mob_base,
            entity_data: SyncMutex::new(entity_data),
            climb_target: SyncMutex::new(None),
        }
    }

    /// Returns whether the spider is pressed against a wall and climbing it.
    #[must_use]
    pub fn is_climbing(&self) -> bool {
        *self.entity_data.lock().flags.get() & CLIMBING_FLAG != 0
    }

    /// Sets whether the spider is climbing.
    pub fn set_climbing(&self, climbing: bool) {
        let mut entity_data = self.entity_data.lock();
        let flags = *entity_data.flags.get();
        entity_data.flags.set(if climbing {
            flags | CLIMBING_FLAG
        } else {
            flags & !CLIMBING_FLAG
        });
    }

    /// Returns whether the spider stands at `target`, or straight above it.
    fn has_reached_climb_target(&self, target: BlockPos) -> bool {
        let position = self.position();
        let width = f64::from(self.base.dimensions().width);
        if target.closer_to_center_than(position, width) {
            return true;
        }
        let above_target = BlockPos::containing(
            f64::from(target.x()),
            position.y,
            f64::from(target.z()),
        );
        position.y > f64::from(target.y()) && above_target.closer_to_center_than(position, width)
    }

    fn keep_climbing(&self, speed_modifier: f64) {
        let Some(target) = *self.climb_target.lock() else {
            return;
        };
        if self.has_reached_climb_target(target) {
            *self.climb_target.lock() = None;
            return;
        }
        self.set_wanted_position(
            DVec3::new(
                f64::from(target.x()),
                f64::from(target.y()),
                f64::from(target.z()),
            ),
            speed_modifier,
        );
    }
}

impl Entity for SpiderEntity {
    fn is_hard_collision_relevant(&self) -> bool {
        false
    }

    fn as_default_entity_push(&self) -> Option<&dyn DefaultEntityPush> {
        Some(self)
    }

    fn base(&self) -> &EntityBase {
        &self.base
    }

    fn entity_type(&self) -> EntityTypeRef {
        self.entity_type
    }

    fn base_tick(&self) {
        Mob::base_tick_mob(self);
    }

    fn synced_data(&self) -> Option<&dyn EntitySyncedData> {
        Some(&self.entity_data)
    }

    fn update_data_before_sync(&self) {
        sync_dirty_mob_effects(&self.living_base, &self.entity_data);
    }

    fn max_up_step(&self) -> f32 {
        self.attributes()
            .lock()
            .get_value(vanilla_attributes::STEP_HEIGHT)
            .unwrap_or(f64::from(DEFAULT_STEP_HEIGHT)) as f32
    }

    fn sound_source(&self) -> SoundSource {
        Monster::sound_source_monster(self)
    }

    fn fall_sounds(&self) -> (SoundEventRef, SoundEventRef) {
        Monster::fall_sounds_monster(self)
    }

    fn swim_sound(&self) -> SoundEventRef {
        Monster::swim_sound_monster(self)
    }

    fn swim_splash_sound(&self) -> SoundEventRef {
        Monster::swim_splash_sound_monster(self)
    }

    fn play_step_sound(&self, _pos: BlockPos, _block_state: BlockStateId) {
        self.play_sound(&sound_events::ENTITY_SPIDER_STEP, 0.15, 1.0);
    }

    fn dimensions_for_pose(&self, _pose: EntityPose) -> EntityDimensions {
        let scale = LivingEntity::get_scale(self);
        if self.entity_type.fixed {
            self.entity_type.dimensions
        } else {
            self.entity_type.dimensions.scale(scale)
        }
    }

    fn tick(self: Arc<Self>) {
        let entity: SharedEntity = Arc::<Self>::clone(&self);
        self.tick_living_entity(&entity);
        self.set_climbing(self.horizontal_collision());
    }

    fn on_climbable(&self) -> bool {
        self.is_climbing()
    }

    fn make_stuck_in_block(&self, state: BlockStateId, speed_multiplier: DVec3) {
        if state.get_block() != &vanilla_blocks::COBWEB {
            self.default_make_stuck_in_block(state, speed_multiplier);
        }
    }

    fn vehicle_attachment_point(&self, vehicle: &dyn Entity) -> DVec3 {
        let dimensions = self.base.dimensions();
        if vehicle.base().dimensions().width <= dimensions.width {
            let scale = f64::from(LivingEntity::get_scale(self));
            return DVec3::new(0.0, RIDING_HEIGHT * scale, 0.0);
        }
        dimensions.attachments.get_clamped(
            EntityAttachment::Vehicle,
            0,
            self.rotation().0,
            dimensions,
        )
    }

    fn save_additional(&self, nbt: &mut NbtCompound) {
        self.save_mob(nbt);
    }

    fn load_additional(&self, nbt: BorrowedNbtCompoundView<'_, '_>) {
        self.load_mob(nbt);
    }
}

impl LivingEntity for SpiderEntity {
    fn living_base(&self) -> &LivingEntityBase {
        &self.living_base
    }

    fn living_synced_data(&self) -> Option<&dyn LivingEntitySyncedData> {
        Some(&self.entity_data)
    }

    fn get_health(&self) -> f32 {
        *self.entity_data.lock().living_entity().health.get()
    }

    fn set_health(&self, health: f32) {
        let max_health = self.get_max_health();
        let clamped = health.clamp(0.0, max_health);
        self.entity_data
            .lock()
            .living_entity_mut()
            .health
            .set(clamped);
    }

    fn hurt_sound(&self, _source: &DamageSource) -> Option<SoundEventRef> {
        Some(&sound_events::ENTITY_SPIDER_HURT)
    }

    fn death_sound(&self) -> Option<SoundEventRef> {
        Some(&sound_events::ENTITY_SPIDER_DEATH)
    }

    fn should_drop_experience(&self) -> bool {
        Monster::should_drop_experience_monster(self)
    }

    fn should_drop_loot(&self, world: &World) -> bool {
        Monster::should_drop_loot_monster(self, world)
    }

    fn server_ai_step(&self, entity: &SharedEntity) {
        Mob::mob_server_ai_step(self, entity);
    }

    fn ai_step(&self, entity: &SharedEntity) -> Option<MoveResult> {
        Monster::monster_ai_step(self, entity)
    }

    fn can_be_affected(&self, effect: &MobEffectInstance) -> bool {
        effect.effect() != vanilla_mob_effects::POISON && self.default_can_be_affected(effect)
    }
}

impl Mob for SpiderEntity {
    fn mob_base(&self) -> &MobBase {
        &self.mob_base
    }

    fn tick_goal_selectors(&self, entity: &SharedEntity) {
        PathfinderMob::tick_pathfinder_goal_selectors(self, entity);
    }

    fn tick_path_navigation(&self) {
        let (is_done, speed_modifier) = {
            let navigation = self.mob_base.navigation().lock();
            (navigation.is_done(), navigation.speed_modifier())
        };
        if is_done {
            self.keep_climbing(speed_modifier);
        } else {
            PathfinderMob::tick_pathfinder_path_navigation(self);
        }
    }

    fn mob_flags(&self) -> i8 {
        *self.entity_data.lock().mob().mob_flags.get()
    }

    fn set_mob_flags(&self, flags: i8) {
        self.entity_data.lock().mob_mut().mob_flags.set(flags);
    }

    fn ambient_sound(&self) -> Option<SoundEventRef> {
        Some(&sound_events::ENTITY_SPIDER_AMBIENT)
    }

    fn finalize_spawn(
        &self,
        world: &Arc<World>,
        difficulty: DifficultyInstance,
        spawn_reason: EntitySpawnReason,
        group_data: Option<SpawnGroupData>,
    ) -> Option<SpawnGroupData> {
        let group_data = self
            .finalize_spawn_mob_base(world, difficulty, spawn_reason, group_data)
            .unwrap_or_else(|| {
                let has_effect = world.difficulty() == Difficulty::Hard
                    && rand::random::<f32>()
                        < GROUP_EFFECT_CHANCE * difficulty.special_multiplier();
                SpawnGroupData::Spider(has_effect.then(random_group_effect))
            });
        if let SpawnGroupData::Spider(Some(effect)) = group_data {
            self.add_mob_effect(MobEffectInstance::new(effect, 0));
        }
        Some(group_data)
    }

    fn set_up_spawn_riding(
        &self,
        entity: &SharedEntity,
        world: &Arc<World>,
        difficulty: DifficultyInstance,
        _group_data: Option<SpawnGroupData>,
    ) {
        if rand::random_range(0..JOCKEY_CHANCE) != 0 {
            return;
        }
        let Some(rider) = ENTITIES.create(
            &vanilla_entities::SKELETON,
            self.position(),
            Arc::downgrade(world),
        ) else {
            return;
        };
        rider.snap_to(self.position(), self.rotation().0, 0.0);
        finalize_mob_spawn(&rider, world, difficulty, EntitySpawnReason::Jockey, None);
        start_riding_entities(&rider, entity);
    }
}

impl PathfinderMob for SpiderEntity {
    fn keep_path_target(&self, target: BlockPos) -> bool {
        *self.climb_target.lock() = Some(target);
        true
    }
}

impl DefaultEntityPush for SpiderEntity {}

impl Monster for SpiderEntity {}
