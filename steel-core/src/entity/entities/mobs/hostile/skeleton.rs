use std::sync::{Arc, Weak};

use glam::DVec3;
use simdnbt::borrow::NbtCompound as BorrowedNbtCompoundView;
use simdnbt::owned::NbtCompound;
use steel_macros::entity_behavior;
use steel_protocol::packets::game::SoundSource;
use steel_registry::entity_type::{EntityDimensions, EntityTypeRef};
use steel_registry::equipment::EquipmentSlot;
use steel_registry::item_stack::ItemStack;
use steel_registry::sound_event::SoundEventRef;
use steel_registry::vanilla_entity_data::SkeletonEntityData;
use steel_registry::vanilla_item_tags::ItemTag;
use steel_registry::{sound_events, vanilla_attributes, vanilla_entities, vanilla_items};
use steel_utils::locks::SyncMutex;
use steel_utils::types::InteractionHand;
use steel_utils::{BlockPos, BlockStateId, DowncastType, DowncastTypeKey, Identifier};

use crate::enchantment_helper;
use crate::entity::ai::goal::{
    AvoidEntityGoal, FleeSunGoal, HurtByTargetGoal, LookAtPlayerGoal, NearestAttackableTargetGoal,
    RandomLookAroundGoal, RangedBowAttackGoal, RestrictSunGoal, UnarmedMeleeAttackGoal,
    WaterAvoidingRandomStrollGoal,
};
use crate::entity::damage::DamageSource;
use crate::entity::entities::ArrowEntity;
use crate::entity::mob::populate_default_equipment_slots_default;
use crate::entity::{
    DefaultEntityPush, Entity, EntityBase, EntityBaseLoad, EntityPose, EntitySpawnReason,
    EntitySyncedData, LivingEntity, LivingEntityBase, LivingEntitySyncedData, Mob, MobBase,
    Monster, PathfinderMob, Projectile, SharedEntity, SpawnGroupData, SpawnRule, entity_selector,
    sync_dirty_mob_effects,
};
use crate::physics::MoveResult;
use crate::world::{DifficultyInstance, World};

const DEFAULT_STEP_HEIGHT: f32 = 0.6;
const XP_REWARD: i32 = 5;
const PICK_UP_LOOT_CHANCE: f32 = 0.55;
const AVOID_WOLF_DISTANCE: f32 = 6.0;
const TURTLE_TARGET_INTERVAL: i32 = 10;

const USING_ITEM_FLAG: i8 = 1;
const OFF_HAND_ACTIVE_ITEM_FLAG: i8 = 1 << 1;
const BOW_USE_DURATION: i32 = 72_000;
const FULL_DRAW_TICKS: f32 = 20.0;
const ARROW_SPEED: f32 = 1.6;
const BASE_UNCERTAINTY: i32 = 14;
const UNCERTAINTY_PER_DIFFICULTY: i32 = 4;
/// Extra aim height for each block of distance, against the arrow's drop.
const ARC_COMPENSATION: f64 = 0.2_f32 as f64;
/// How far up the target's body the skeleton aims.
const AIM_HEIGHT: f64 = 0.333_333_333_333_333_3;

/// Returns the power of a bow drawn for `ticks`, from 0 to 1.
fn bow_power(ticks: i32) -> f32 {
    let draw = ticks as f32 / FULL_DRAW_TICKS;
    ((draw * draw + draw * 2.0) / 3.0).min(1.0)
}

const fn hand_slot(hand: InteractionHand) -> EquipmentSlot {
    match hand {
        InteractionHand::MainHand => EquipmentSlot::MainHand,
        InteractionHand::OffHand => EquipmentSlot::OffHand,
    }
}

/// A skeleton, which shoots a bow or fights with whatever else it holds.
#[entity_behavior(class = "Skeleton", spawn_rule)]
pub struct SkeletonEntity {
    base: EntityBase,
    entity_type: EntityTypeRef,
    living_base: LivingEntityBase,
    mob_base: MobBase,
    entity_data: SyncMutex<SkeletonEntityData>,
}

// SAFETY: The owner-scoped type key uniquely identifies SkeletonEntity.
unsafe impl DowncastType for SkeletonEntity {
    const TYPE_KEY: DowncastTypeKey = DowncastTypeKey::new("steel:entity/skeleton");
}

// TODO: turn into a stray in powder snow once strays exist.
impl SkeletonEntity {
    pub(crate) const SPAWN_RULE: SpawnRule = Self::check_dark_spawn_rules;

    /// Creates a new skeleton entity instance.
    #[must_use]
    pub fn new(entity_type: EntityTypeRef, id: i32, position: DVec3, world: Weak<World>) -> Self {
        Self::new_with_base(
            EntityBase::new(id, position, entity_type.dimensions, world),
            entity_type,
        )
    }

    /// Loads a saved skeleton entity.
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
        let mut entity_data = SkeletonEntityData::new();
        living_base.initialize_synced_data(&mut entity_data);

        {
            let mut goal_selector = mob_base.goal_selector().lock();
            goal_selector.add_goal(2, RestrictSunGoal::new());
            goal_selector.add_goal(3, FleeSunGoal::new(1.0));
            goal_selector.add_goal(
                3,
                AvoidEntityGoal::with_selector(AVOID_WOLF_DISTANCE, 1.0, 1.2, |target, _| {
                    target.entity_type() == &vanilla_entities::WOLF
                        && entity_selector::no_creative_or_spectator(
                            target.as_entity_event_source(),
                        )
                }),
            );
            // Each attack goal checks the held item itself, so both stay registered.
            goal_selector.add_goal(4, RangedBowAttackGoal::new(1.0));
            goal_selector.add_goal(4, UnarmedMeleeAttackGoal::new(1.2));
            goal_selector.add_goal(5, WaterAvoidingRandomStrollGoal::new(1.0));
            goal_selector.add_goal(6, LookAtPlayerGoal::new(8.0));
            goal_selector.add_goal(6, RandomLookAroundGoal::new());
        }

        {
            let mut target_selector = mob_base.target_selector().lock();
            target_selector.add_goal(1, HurtByTargetGoal::new());
            target_selector.add_goal(
                2,
                NearestAttackableTargetGoal::new_for_players(true, |_, _| true),
            );
            target_selector.add_goal(
                3,
                NearestAttackableTargetGoal::new(true, |target, _| {
                    target.entity_type() == &vanilla_entities::IRON_GOLEM
                }),
            );
            target_selector.add_goal(
                3,
                NearestAttackableTargetGoal::new_with_interval(
                    TURTLE_TARGET_INTERVAL,
                    true,
                    false,
                    |target, _| {
                        target.entity_type() == &vanilla_entities::TURTLE
                            && target.is_baby()
                            && !target.is_in_water()
                    },
                ),
            );
        }

        Self {
            base,
            entity_type,
            living_base,
            mob_base,
            entity_data: SyncMutex::new(entity_data),
        }
    }

    fn item_in_hand(&self, hand: InteractionHand) -> ItemStack {
        self.living_base
            .equipment()
            .lock()
            .get_ref(hand_slot(hand))
            .clone()
    }

    /// Returns the hand holding the bow, or the off hand when there is none.
    fn bow_hand(&self) -> InteractionHand {
        if self
            .item_in_hand(InteractionHand::MainHand)
            .is(&vanilla_items::BOW)
        {
            InteractionHand::MainHand
        } else {
            InteractionHand::OffHand
        }
    }

    /// Returns how long the current item has been in use.
    #[must_use]
    pub fn ticks_using_item(&self) -> i32 {
        self.living_base
            .active_item_use()
            .map_or(0, |active| active.duration() - active.remaining_ticks())
    }

    /// Starts drawing the held bow.
    pub fn start_drawing_bow(&self) {
        let hand = self.bow_hand();
        let item = self.item_in_hand(hand);
        if !self
            .living_base
            .start_using_item(hand, &item, BOW_USE_DURATION)
        {
            return;
        }
        let mut entity_data = self.entity_data.lock();
        let flags = *entity_data.living_entity().living_entity_flags.get() | USING_ITEM_FLAG;
        entity_data
            .living_entity_mut()
            .living_entity_flags
            .set(if hand == InteractionHand::OffHand {
                flags | OFF_HAND_ACTIVE_ITEM_FLAG
            } else {
                flags & !OFF_HAND_ACTIVE_ITEM_FLAG
            });
    }

    /// Counts the draw up, or drops it when the bow left the skeleton's hand.
    fn tick_item_use(&self) {
        let Some(active) = self.living_base.active_item_use() else {
            return;
        };
        if self.item_in_hand(active.hand()).is(active.item()) {
            self.living_base.decrement_active_item_use();
        } else {
            self.stop_using_item();
        }
    }

    /// Returns the arrow to shoot: one held in a hand, or a plain one.
    fn arrow_item(&self) -> ItemStack {
        [InteractionHand::OffHand, InteractionHand::MainHand]
            .into_iter()
            .map(|hand| self.item_in_hand(hand))
            // TODO: accept spectral arrows once their entity exists.
            .find(|item| {
                item.is(&vanilla_items::ARROW) || item.is(&vanilla_items::TIPPED_ARROW)
            })
            .unwrap_or_else(|| ItemStack::new(&vanilla_items::ARROW))
    }

    /// Shoots an arrow at `target` from a bow drawn for `pull_ticks`.
    pub fn shoot_at(&self, entity: &SharedEntity, target: &SharedEntity, pull_ticks: i32) {
        let Some(world) = self.level() else {
            return;
        };
        let mut bow = self.item_in_hand(self.bow_hand());
        let arrow = ArrowEntity::from_mob(
            &world,
            entity,
            self.arrow_item(),
            bow.clone(),
            bow_power(pull_ticks),
        );

        let position = self.position();
        let target_position = target.position();
        let target_height = f64::from(target.base().dimensions().height);
        let dx = target_position.x - position.x;
        let dy = target_position.y + target_height * AIM_HEIGHT - arrow.position().y;
        let dz = target_position.z - position.z;
        let distance = (dx * dx + dz * dz).sqrt();
        let uncertainty =
            BASE_UNCERTAINTY - world.difficulty() as i32 * UNCERTAINTY_PER_DIFFICULTY;
        arrow.shoot(
            DVec3::new(dx, dy + distance * ARC_COMPENSATION, dz),
            ARROW_SPEED,
            uncertainty as f32,
        );

        let arrow: SharedEntity = Arc::new(arrow);
        if let Err(error) = world.try_add_entity(Arc::clone(&arrow)) {
            log::debug!("failed to add skeleton arrow: {error}");
            return;
        }
        enchantment_helper::on_projectile_spawned(&world, &mut bow, arrow.as_ref(), Some(entity));
        self.play_sound(
            &sound_events::ENTITY_SKELETON_SHOOT,
            1.0,
            1.0 / (rand::random::<f32>() * 0.4 + 0.8),
        );
    }
}

impl Entity for SkeletonEntity {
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
        self.play_sound(&sound_events::ENTITY_SKELETON_STEP, 0.15, 1.0);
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
        self.tick_item_use();
        let entity: SharedEntity = Arc::<Self>::clone(&self);
        self.tick_living_entity(&entity);
    }

    fn ride_tick(self: Arc<Self>) {
        Arc::clone(&self).default_ride_tick();
        self.reset_fall_distance();
        if let Some(vehicle) = self.controlled_mob_vehicle()
            && vehicle.as_pathfinder_mob().is_some()
            && let Some(living) = vehicle.as_living_entity()
        {
            self.set_y_body_rot(living.y_body_rot());
        }
    }

    fn can_freeze(&self) -> bool {
        false
    }

    fn save_additional(&self, nbt: &mut NbtCompound) {
        self.save_mob(nbt);
    }

    fn load_additional(&self, nbt: BorrowedNbtCompoundView<'_, '_>) {
        self.load_mob(nbt);
    }
}

impl LivingEntity for SkeletonEntity {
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
        Some(&sound_events::ENTITY_SKELETON_HURT)
    }

    fn death_sound(&self) -> Option<SoundEventRef> {
        Some(&sound_events::ENTITY_SKELETON_DEATH)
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

    fn is_using_item(&self) -> bool {
        self.living_base.is_using_item()
    }

    fn stop_using_item(&self) {
        self.living_base.stop_using_item();
        let mut entity_data = self.entity_data.lock();
        let flags = *entity_data.living_entity().living_entity_flags.get();
        entity_data
            .living_entity_mut()
            .living_entity_flags
            .set(flags & !USING_ITEM_FLAG);
    }
}

impl Mob for SkeletonEntity {
    fn mob_base(&self) -> &MobBase {
        &self.mob_base
    }

    fn tick_goal_selectors(&self, entity: &SharedEntity) {
        PathfinderMob::tick_pathfinder_goal_selectors(self, entity);
    }

    fn tick_path_navigation(&self) {
        PathfinderMob::tick_pathfinder_path_navigation(self);
    }

    fn mob_flags(&self) -> i8 {
        *self.entity_data.lock().mob().mob_flags.get()
    }

    fn set_mob_flags(&self, flags: i8) {
        self.entity_data.lock().mob_mut().mob_flags.set(flags);
    }

    fn ambient_sound(&self) -> Option<SoundEventRef> {
        Some(&sound_events::ENTITY_SKELETON_AMBIENT)
    }

    fn get_preferred_weapon_type(&self) -> Option<Identifier> {
        Some(ItemTag::SKELETON_PREFERRED_WEAPONS)
    }

    fn wants_to_pick_up(&self, item_stack: &ItemStack) -> bool {
        !item_stack.item().has_tag(&ItemTag::SPEARS) && self.can_hold_item(item_stack)
    }

    fn populate_default_equipment_slots(&self, difficulty: DifficultyInstance) {
        populate_default_equipment_slots_default(self, difficulty);
        self.set_spawn_equipment(
            EquipmentSlot::MainHand,
            ItemStack::new(&vanilla_items::BOW),
        );
    }

    fn finalize_spawn(
        &self,
        world: &Arc<World>,
        difficulty: DifficultyInstance,
        spawn_reason: EntitySpawnReason,
        group_data: Option<SpawnGroupData>,
    ) -> Option<SpawnGroupData> {
        let group_data = self.finalize_spawn_mob_base(world, difficulty, spawn_reason, group_data);
        self.populate_default_equipment_slots(difficulty);
        self.populate_default_equipment_enchantments(difficulty);
        self.set_can_pick_up_loot(
            rand::random::<f32>() < PICK_UP_LOOT_CHANCE * difficulty.special_multiplier(),
        );
        self.equip_halloween_pumpkin();
        group_data
    }
}

impl PathfinderMob for SkeletonEntity {}

impl DefaultEntityPush for SkeletonEntity {}

impl Monster for SkeletonEntity {}

#[cfg(test)]
mod tests {
    use super::bow_power;

    #[test]
    fn bow_power_follows_the_draw_curve() {
        assert_eq!(bow_power(0), 0.0);
        assert!((bow_power(10) - 1.25 / 3.0).abs() < 1.0e-6);
        assert_eq!(bow_power(20), 1.0);
        assert_eq!(bow_power(40), 1.0);
    }
}
