use std::sync::{Arc, Weak};

use glam::DVec3;
use simdnbt::borrow::NbtCompound as BorrowedNbtCompoundView;
use simdnbt::owned::NbtCompound;
use steel_macros::entity_behavior;
use steel_protocol::packets::game::SoundSource;
use steel_registry::data_components::PotionContents;
use steel_registry::entity_type::{EntityDimensions, EntityTypeRef};
use steel_registry::sound_event::SoundEventRef;
use steel_registry::vanilla_entity_data::CreeperEntityData;
use steel_registry::vanilla_item_tags::ItemTag;
use steel_registry::{
    MobEffectInstance as RegistryMobEffectInstance, RegistryExt as _, sound_events,
    vanilla_attributes, vanilla_entities, vanilla_game_events, vanilla_items,
};
use steel_utils::locks::SyncMutex;
use steel_utils::nbt::NbtValueInput as _;
use steel_utils::types::InteractionHand;
use steel_utils::{DowncastType, DowncastTypeKey, Identifier};

use crate::behavior::InteractionResult;
use crate::entity::ai::goal::{
    AvoidEntityGoal, FloatGoal, HurtByTargetGoal, LookAtPlayerGoal, MeleeAttackGoal,
    NearestAttackableTargetGoal, RandomLookAroundGoal, SwellGoal, WaterAvoidingRandomStrollGoal,
};
use crate::entity::damage::DamageSource;
use crate::entity::entities::AreaEffectCloudEntity;
use crate::entity::{
    DefaultEntityPush, Entity, EntityBase, EntityBaseLoad, EntityPose, EntitySyncedData,
    LivingEntity, LivingEntityBase, LivingEntitySyncedData, Mob, MobBase, Monster, PathfinderMob,
    RemovalReason, SharedEntity, SpawnRule, entity_selector, next_entity_id,
    sync_dirty_mob_effects,
};
use crate::loot::LOOT_TABLES;
use crate::physics::MoveResult;
use crate::player::Player;
use crate::world::World;
use crate::world::explosion::{ExplosionInteraction, ExplosionOptions};

const DEFAULT_STEP_HEIGHT: f32 = 0.6;
const XP_REWARD: i32 = 5;
const DEFAULT_MAX_SWELL: i16 = 30;
const DEFAULT_EXPLOSION_RADIUS: i8 = 3;
const POWERED_EXPLOSION_MULTIPLIER: f32 = 2.0;
const FALL_SWELL_SCALE: f64 = 1.5;
/// A fall never swells a creeper closer than this many ticks to exploding.
const FALL_SWELL_MARGIN: i32 = 5;
const SAFE_FALL_DISTANCE: f32 = 3.0;
const AVOID_FELINE_DISTANCE: f32 = 6.0;
const CLOUD_RADIUS: f32 = 2.5;
const CLOUD_RADIUS_ON_USE: f32 = -0.5;
const CLOUD_WAIT_TIME: i32 = 10;
const CLOUD_DURATION: i32 = 300;
const CLOUD_POTION_DURATION_SCALE: f32 = 0.25;
const CHARGED_CREEPER_LOOT_TABLE: Identifier = Identifier::vanilla_static("charged_creeper/root");

struct CreeperState {
    swell: i32,
    max_swell: i32,
    explosion_radius: i32,
    dropped_skulls: bool,
}

/// A creeper, which swells and explodes next to its target.
#[entity_behavior(class = "Creeper", spawn_rule)]
pub struct CreeperEntity {
    base: EntityBase,
    entity_type: EntityTypeRef,
    living_base: LivingEntityBase,
    mob_base: MobBase,
    entity_data: SyncMutex<CreeperEntityData>,
    state: SyncMutex<CreeperState>,
}

// SAFETY: The owner-scoped type key uniquely identifies CreeperEntity.
unsafe impl DowncastType for CreeperEntity {
    const TYPE_KEY: DowncastTypeKey = DowncastTypeKey::new("steel:entity/creeper");
}

impl CreeperEntity {
    pub(crate) const SPAWN_RULE: SpawnRule = Self::check_dark_spawn_rules;

    /// Creates a new creeper entity instance.
    #[must_use]
    pub fn new(entity_type: EntityTypeRef, id: i32, position: DVec3, world: Weak<World>) -> Self {
        Self::new_with_base(
            EntityBase::new(id, position, entity_type.dimensions, world),
            entity_type,
        )
    }

    /// Loads a saved creeper entity.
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
        let mut entity_data = CreeperEntityData::new();
        living_base.initialize_synced_data(&mut entity_data);

        {
            let mut goal_selector = mob_base.goal_selector().lock();
            goal_selector.add_goal(1, FloatGoal::new(&mob_base));
            goal_selector.add_goal(2, SwellGoal::new());
            goal_selector.add_goal(
                3,
                AvoidEntityGoal::with_selector(AVOID_FELINE_DISTANCE, 1.0, 1.2, |target, _| {
                    let entity_type = target.entity_type();
                    (entity_type == &vanilla_entities::OCELOT
                        || entity_type == &vanilla_entities::CAT)
                        && entity_selector::no_creative_or_spectator(
                            target.as_entity_event_source(),
                        )
                }),
            );
            goal_selector.add_goal(4, MeleeAttackGoal::new(1.0, false));
            goal_selector.add_goal(5, WaterAvoidingRandomStrollGoal::new(0.8));
            goal_selector.add_goal(6, LookAtPlayerGoal::new(8.0));
            goal_selector.add_goal(6, RandomLookAroundGoal::new());
        }

        {
            let mut target_selector = mob_base.target_selector().lock();
            target_selector.add_goal(
                1,
                NearestAttackableTargetGoal::new_for_players(true, |_, _| true),
            );
            target_selector.add_goal(2, HurtByTargetGoal::new());
        }

        Self {
            base,
            entity_type,
            living_base,
            mob_base,
            entity_data: SyncMutex::new(entity_data),
            state: SyncMutex::new(CreeperState {
                swell: 0,
                max_swell: i32::from(DEFAULT_MAX_SWELL),
                explosion_radius: i32::from(DEFAULT_EXPLOSION_RADIUS),
                dropped_skulls: false,
            }),
        }
    }

    /// Returns whether lightning has charged this creeper.
    #[must_use]
    pub fn is_powered(&self) -> bool {
        *self.entity_data.lock().is_powered.get()
    }

    /// Returns 1 while the creeper swells and -1 while it calms down.
    #[must_use]
    pub fn swell_dir(&self) -> i32 {
        *self.entity_data.lock().swell_dir.get()
    }

    /// Sets the direction the swell counter moves in.
    pub fn set_swell_dir(&self, swell_dir: i32) {
        self.entity_data.lock().swell_dir.set(swell_dir);
    }

    /// Returns whether the creeper was lit and will explode whatever its target does.
    #[must_use]
    pub fn is_ignited(&self) -> bool {
        *self.entity_data.lock().is_ignited.get()
    }

    /// Lights the creeper.
    pub fn ignite(&self) {
        self.entity_data.lock().is_ignited.set(true);
    }

    /// Advances the swell counter. Returns `true` when it is full.
    fn tick_swell(&self) -> bool {
        if self.is_ignited() {
            self.set_swell_dir(1);
        }
        let swell_dir = self.swell_dir();
        if swell_dir > 0 && self.state.lock().swell == 0 {
            self.play_sound(&sound_events::ENTITY_CREEPER_PRIMED, 1.0, 0.5);
            self.game_event(&vanilla_game_events::PRIME_FUSE);
        }

        let mut state = self.state.lock();
        state.swell = (state.swell + swell_dir).max(0);
        if state.swell < state.max_swell {
            return false;
        }
        state.swell = state.max_swell;
        true
    }

    fn explode(self: &Arc<Self>) {
        let Some(world) = self.level() else {
            return;
        };
        let multiplier = if self.is_powered() {
            POWERED_EXPLOSION_MULTIPLIER
        } else {
            1.0
        };
        let radius = self.state.lock().explosion_radius as f32 * multiplier;
        world.explode(ExplosionOptions {
            source: Some(Arc::<Self>::clone(self)),
            ..ExplosionOptions::new(self.position(), radius, ExplosionInteraction::Mob)
        });
        self.spawn_lingering_cloud(&world);
        // TODO: trigger on-death mob effects once they exist.
        self.set_removed(RemovalReason::Discarded);
    }

    fn spawn_lingering_cloud(&self, world: &Arc<World>) {
        let effects: Vec<_> = self
            .living_base
            .active_mob_effects()
            .iter()
            .map(|effect| {
                RegistryMobEffectInstance::new(
                    effect.effect(),
                    effect.duration(),
                    effect.amplifier(),
                    effect.is_ambient(),
                    effect.is_visible(),
                    effect.show_icon(),
                    None,
                )
            })
            .collect();
        if effects.is_empty() {
            return;
        }

        let cloud = AreaEffectCloudEntity::new(
            &vanilla_entities::AREA_EFFECT_CLOUD,
            next_entity_id(),
            self.position(),
            Arc::downgrade(world),
        );
        cloud.set_radius(CLOUD_RADIUS);
        cloud.set_radius_on_use(CLOUD_RADIUS_ON_USE);
        cloud.set_wait_time(CLOUD_WAIT_TIME);
        cloud.set_duration(CLOUD_DURATION);
        cloud.set_potion_duration_scale(CLOUD_POTION_DURATION_SCALE);
        cloud.set_radius_per_tick(-CLOUD_RADIUS / CLOUD_DURATION as f32);
        cloud.set_potion_contents(PotionContents::new(None, None, effects, None));
        if let Err(error) = world.try_add_entity(Arc::new(cloud)) {
            log::debug!("failed to spawn creeper effect cloud: {error}");
        }
    }
}

impl Entity for CreeperEntity {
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

    fn dimensions_for_pose(&self, _pose: EntityPose) -> EntityDimensions {
        let scale = LivingEntity::get_scale(self);
        if self.entity_type.fixed {
            self.entity_type.dimensions
        } else {
            self.entity_type.dimensions.scale(scale)
        }
    }

    fn tick(self: Arc<Self>) {
        if Entity::is_alive(self.as_ref()) && self.tick_swell() {
            self.explode();
        }
        let entity: SharedEntity = Arc::<Self>::clone(&self);
        self.tick_living_entity(&entity);
    }

    fn cause_fall_damage(
        self: Arc<Self>,
        fall_distance: f64,
        damage_modifier: f32,
        source: &DamageSource,
    ) -> bool {
        let damaged = self.cause_living_fall_damage(fall_distance, damage_modifier, source);
        let mut state = self.state.lock();
        state.swell = state
            .swell
            .saturating_add((fall_distance * FALL_SWELL_SCALE) as i32)
            .min(state.max_swell - FALL_SWELL_MARGIN);
        damaged
    }

    fn killed_entity(
        &self,
        world: &World,
        entity: &dyn LivingEntity,
        source: &DamageSource,
    ) -> bool {
        let dropped_skulls = self.state.lock().dropped_skulls;
        if self.should_drop_loot(world)
            && self.is_powered()
            && !dropped_skulls
            && let Some(loot_table) = LOOT_TABLES.by_key(&CHARGED_CREEPER_LOOT_TABLE)
            && entity.drop_loot_from_table(loot_table, 0, source, false)
        {
            self.state.lock().dropped_skulls = true;
        }
        true
    }

    fn save_additional(&self, nbt: &mut NbtCompound) {
        self.save_mob(nbt);
        let state = self.state.lock();
        nbt.insert("powered", i8::from(self.is_powered()));
        nbt.insert("Fuse", state.max_swell as i16);
        nbt.insert("ExplosionRadius", state.explosion_radius as i8);
        nbt.insert("ignited", i8::from(self.is_ignited()));
    }

    fn load_additional(&self, nbt: BorrowedNbtCompoundView<'_, '_>) {
        self.load_mob(nbt);
        self.entity_data
            .lock()
            .is_powered
            .set(nbt.byte_value("powered").is_some_and(|value| value != 0));
        if nbt.byte_value("ignited").is_some_and(|value| value != 0) {
            self.ignite();
        }
        let mut state = self.state.lock();
        state.max_swell = i32::from(nbt.short_value("Fuse").unwrap_or(DEFAULT_MAX_SWELL));
        state.explosion_radius = i32::from(
            nbt.byte_value("ExplosionRadius")
                .unwrap_or(DEFAULT_EXPLOSION_RADIUS),
        );
    }
}

impl LivingEntity for CreeperEntity {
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
        Some(&sound_events::ENTITY_CREEPER_HURT)
    }

    fn death_sound(&self) -> Option<SoundEventRef> {
        Some(&sound_events::ENTITY_CREEPER_DEATH)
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
}

impl Mob for CreeperEntity {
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

    fn max_fall_distance(&self) -> i32 {
        let allowed_damage = if self.target().is_some() {
            self.get_health() - 1.0
        } else {
            0.0
        };
        (allowed_damage + SAFE_FALL_DISTANCE).floor() as i32
    }

    fn set_target(&self, target: Option<&SharedEntity>) -> bool {
        if target.is_some_and(|target| target.entity_type() == &vanilla_entities::GOAT) {
            return false;
        }
        self.mob_base
            .set_target(target, |target| self.is_valid_target(target))
    }

    fn do_hurt_target(
        &self,
        _entity: &SharedEntity,
        _world: &World,
        _target: &SharedEntity,
    ) -> bool {
        true
    }

    fn mob_interact(&self, player: &Player, hand: InteractionHand) -> InteractionResult {
        let item = player.inventory.lock().get_item_in_hand(hand).clone();
        if !item.item().has_tag(&ItemTag::CREEPER_IGNITERS) {
            return InteractionResult::Pass;
        }

        if let Some(world) = self.level() {
            let sound = if item.is(&vanilla_items::FIRE_CHARGE) {
                &sound_events::ITEM_FIRECHARGE_USE
            } else {
                &sound_events::ITEM_FLINTANDSTEEL_USE
            };
            world.play_sound_at(
                sound,
                self.sound_source(),
                self.position(),
                1.0,
                rand::random::<f32>() * 0.4 + 0.8,
                Some(player.id()),
            );
        }
        self.ignite();

        let mut inventory = player.inventory.lock();
        if item.is_damageable_item() {
            inventory.hurt_item_in_hand(hand, 1, player.has_infinite_materials());
        } else {
            inventory.shrink_item_in_hand(hand, 1);
        }
        InteractionResult::Success
    }
}

impl PathfinderMob for CreeperEntity {}

impl DefaultEntityPush for CreeperEntity {}

impl Monster for CreeperEntity {}

#[cfg(test)]
mod tests {
    use std::sync::Weak;

    use glam::DVec3;
    use steel_registry::{init_vanilla_registry, vanilla_entities};

    use super::{CreeperEntity, DEFAULT_MAX_SWELL};

    #[test]
    fn ignited_creeper_is_full_after_its_fuse() {
        init_vanilla_registry();
        let creeper = CreeperEntity::new(&vanilla_entities::CREEPER, 1, DVec3::ZERO, Weak::new());

        assert!(!creeper.tick_swell(), "a calm creeper does not swell");
        creeper.ignite();
        for tick in 1..DEFAULT_MAX_SWELL {
            assert!(!creeper.tick_swell(), "swelled too early at tick {tick}");
        }
        assert!(creeper.tick_swell());
    }
}
