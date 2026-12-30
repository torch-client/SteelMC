use std::sync::Weak;

use glam::DVec3;
use simdnbt::borrow::NbtCompound as BorrowedNbtCompoundView;
use simdnbt::owned::NbtCompound;
use steel_macros::entity_behavior;
use steel_protocol::packets::game::SoundSource;
use steel_registry::blocks::block_state_ext::BlockStateExt as _;
use steel_registry::data_components::PotionContents;
use steel_registry::data_components::vanilla_components::POTION_CONTENTS;
use steel_registry::entity_type::{EntityDimensions, EntityTypeRef};
use steel_registry::equipment::EquipmentSlot;
use steel_registry::fluid::FluidStateExt as _;
use steel_registry::item_stack::ItemStack;
use steel_registry::sound_event::SoundEventRef;
use steel_registry::vanilla_block_tags::BlockTag;
use steel_registry::vanilla_damage_type_tags::DamageTypeTag;
use steel_registry::vanilla_entity_data::EndermanEntityData;
use steel_registry::vanilla_game_rules::UNIVERSAL_ANGER;
use steel_registry::vanilla_item_tags::ItemTag;
use steel_registry::vanilla_potion_tags::PotionTag;
use steel_registry::{
    level_events, sound_events, vanilla_attributes, vanilla_enchantments, vanilla_entities,
    vanilla_game_events, vanilla_items,
};
use steel_utils::locks::SyncMutex;
use steel_utils::nbt::NbtValueInput as _;
use steel_utils::types::Difficulty;
use steel_utils::{
    BlockPos, BlockStateId, Downcast as _, DowncastType, DowncastTypeKey, Identifier,
};
use uuid::Uuid;

use crate::behavior::BlockLootContext;
use crate::block_entity::block_state_nbt;
use crate::entity::ai::goal::{
    FloatGoal, FreezeWhenLookedAtGoal, HurtByTargetGoal, LeaveBlockGoal, LookAtPlayerGoal,
    LookForPlayerGoal, MeleeAttackGoal, NearestAttackableTargetGoal, RandomLookAroundGoal,
    ResetUniversalAngerGoal, TakeBlockGoal, WaterAvoidingRandomStrollGoal,
};
use crate::entity::ai::path::PathType;
use crate::entity::attribute::{AttributeModifier, AttributeModifierOperation};
use crate::entity::damage::DamageSource;
use crate::entity::entities::objects::projectiles::{LingeringPotionEntity, SplashPotionEntity};
use crate::entity::leash::Leashable as _;
use crate::entity::{
    DefaultEntityPush, Entity, EntityBase, EntityBaseLoad, EntityPose, EntityReference,
    EntitySyncedData, LivingEntity, LivingEntityBase, LivingEntitySyncedData, Mob, MobBase,
    Monster, PathfinderMob, SharedEntity, SpawnRule, ThrowableItemProjectile,
    sync_dirty_mob_effects,
};
use crate::physics::MoveResult;
use crate::player::Player;
use crate::world::game_event::GameEventContext;
use crate::world::{ClipBlockShape, ClipFluid, World};

const DEFAULT_STEP_HEIGHT: f32 = 1.0;
const XP_REWARD: i32 = 5;
const WATER_MALUS: f32 = -1.0;
const ATTACK_SPEED_BONUS: f64 = 0.15_f32 as f64;
const ATTACK_SPEED_ID: Identifier = Identifier::vanilla_static("attacking");
const NOT_ANGRY: i64 = -1;
const TICKS_PER_SECOND: i64 = 20;
const MIN_ANGER_SECONDS: i64 = 20;
const MAX_ANGER_SECONDS: i64 = 39;

/// How far off centre a gaze may be, divided by the distance, to count as a stare.
const STARE_CONE: f64 = 0.025;

const TELEPORT_DIAMETER: f64 = 64.0;
const TELEPORT_RADIUS_Y: i32 = 32;
const CHASE_TELEPORT_DISTANCE: f64 = 16.0;
const CHASE_TELEPORT_SPREAD: f64 = 8.0;
const CHASE_TELEPORT_SPREAD_Y: i32 = 8;
const DODGE_ATTEMPTS: usize = 64;
const STAY_CHANCE: i32 = 10;
const MIN_CALM_DOWN_TIME: i32 = 600;
const MAX_PACKED_OFFSET: i32 = 127;

struct EndermanState {
    target_change_time: i32,
    anger_end_time: i64,
    anger_target: Option<EntityReference>,
}

/// Packs a teleport's offset into the level event data that draws its particle trail.
fn pack_teleport_offset(from: BlockPos, to: BlockPos) -> i32 {
    let pack = |offset: i32| {
        offset.clamp(-MAX_PACKED_OFFSET, MAX_PACKED_OFFSET) + MAX_PACKED_OFFSET
    };
    (pack(to.x() - from.x()) << 16) | (pack(to.y() - from.y()) << 8) | pack(to.z() - from.z())
}

fn is_unwanted_landing(state: BlockStateId) -> bool {
    state
        .get_block()
        .has_tag(&BlockTag::ENDERMAN_DOES_NOT_TELEPORT_TO)
        || state.get_fluid_state().is_water()
}

/// Returns the contents of the thrown potion that dealt this damage.
fn thrown_potion_contents(source: &DamageSource) -> Option<PotionContents> {
    let direct = source.direct_entity()?;
    let item = if let Some(potion) = direct.downcast_ref::<SplashPotionEntity>() {
        potion.get_item()
    } else {
        direct.downcast_ref::<LingeringPotionEntity>()?.get_item()
    };
    Some(item.get_or_default(POTION_CONTENTS, PotionContents::empty()))
}

/// Returns whether anger at this player can last: not in creative, spectator or peaceful.
fn is_valid_player_target(target: &dyn LivingEntity, world: &World) -> bool {
    target.as_player().is_some_and(|player| {
        !player.has_infinite_materials()
            && !player.is_spectator()
            && world.difficulty() != Difficulty::Peaceful
    })
}

/// An enderman, which attacks whoever looks it in the eye.
#[entity_behavior(class = "Enderman", spawn_rule)]
pub struct EndermanEntity {
    base: EntityBase,
    entity_type: EntityTypeRef,
    living_base: LivingEntityBase,
    mob_base: MobBase,
    entity_data: SyncMutex<EndermanEntityData>,
    state: SyncMutex<EndermanState>,
}

// SAFETY: The owner-scoped type key uniquely identifies EndermanEntity.
unsafe impl DowncastType for EndermanEntity {
    const TYPE_KEY: DowncastTypeKey = DowncastTypeKey::new("steel:entity/enderman");
}

impl EndermanEntity {
    pub(crate) const SPAWN_RULE: SpawnRule = Self::check_dark_spawn_rules;

    /// Creates a new enderman entity instance.
    #[must_use]
    pub fn new(entity_type: EntityTypeRef, id: i32, position: DVec3, world: Weak<World>) -> Self {
        Self::new_with_base(
            EntityBase::new(id, position, entity_type.dimensions, world),
            entity_type,
        )
    }

    /// Loads a saved enderman entity.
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
        let mut entity_data = EndermanEntityData::new();
        living_base.initialize_synced_data(&mut entity_data);
        mob_base
            .pathfinding_malus()
            .lock()
            .set(PathType::Water, WATER_MALUS);

        {
            let mut goal_selector = mob_base.goal_selector().lock();
            goal_selector.add_goal(0, FloatGoal::new(&mob_base));
            goal_selector.add_goal(1, FreezeWhenLookedAtGoal::new());
            goal_selector.add_goal(2, MeleeAttackGoal::new(1.0, false));
            goal_selector.add_goal(7, WaterAvoidingRandomStrollGoal::with_probability(1.0, 0.0));
            goal_selector.add_goal(8, LookAtPlayerGoal::new(8.0));
            goal_selector.add_goal(8, RandomLookAroundGoal::new());
            goal_selector.add_goal(10, LeaveBlockGoal);
            goal_selector.add_goal(11, TakeBlockGoal);
        }

        {
            let mut target_selector = mob_base.target_selector().lock();
            target_selector.add_goal(1, LookForPlayerGoal::new());
            target_selector.add_goal(2, HurtByTargetGoal::new());
            target_selector.add_goal(
                3,
                NearestAttackableTargetGoal::new(true, |target, _| {
                    target.entity_type() == &vanilla_entities::ENDERMITE
                }),
            );
            target_selector.add_goal(4, ResetUniversalAngerGoal::new());
        }

        Self {
            base,
            entity_type,
            living_base,
            mob_base,
            entity_data: SyncMutex::new(entity_data),
            state: SyncMutex::new(EndermanState {
                target_change_time: 0,
                anger_end_time: NOT_ANGRY,
                anger_target: None,
            }),
        }
    }

    /// Returns the block in the enderman's hands.
    #[must_use]
    pub fn carried_block(&self) -> Option<BlockStateId> {
        *self.entity_data.lock().carry_state.get()
    }

    /// Sets the block in the enderman's hands.
    pub fn set_carried_block(&self, state: Option<BlockStateId>) {
        self.entity_data.lock().carry_state.set(state);
    }

    /// Returns whether the enderman is screaming with its jaw open.
    #[must_use]
    pub fn is_creepy(&self) -> bool {
        *self.entity_data.lock().creepy.get()
    }

    /// Marks the enderman as provoked by a stare, which plays the stare sound on clients.
    pub(crate) fn set_stared_at(&self) {
        self.entity_data.lock().stared_at.set(true);
    }

    /// Returns whether `player` looks this enderman in the eye without a disguise.
    pub(crate) fn is_stared_at_by(&self, player: &Player) -> bool {
        let mut is_disguised = false;
        player.with_equipment_slot(EquipmentSlot::Head, &mut |item| {
            is_disguised = item.item().has_tag(&ItemTag::GAZE_DISGUISE_EQUIPMENT);
        });
        if is_disguised {
            return false;
        }

        let position = self.position();
        let eye_y = self.get_eye_y();
        let player_position = player.position();
        let to_eyes = DVec3::new(
            position.x - player_position.x,
            eye_y - player.get_eye_y(),
            position.z - player_position.z,
        );
        let distance = to_eyes.length();
        let alignment = player
            .look_angle()
            .normalize_or_zero()
            .dot(to_eyes.normalize_or_zero());
        alignment > 1.0 - STARE_CONE / distance
            && player.has_line_of_sight_with(self, ClipBlockShape::Visual, ClipFluid::None, eye_y)
    }

    fn is_angry(&self, world: &World) -> bool {
        let end_time = self.state.lock().anger_end_time;
        end_time > 0 && end_time > world.game_time()
    }

    /// Returns whether the enderman holds a grudge against `target`.
    pub(crate) fn is_angry_at(&self, target: &dyn LivingEntity, world: &World) -> bool {
        if !Mob::can_attack(self, target) {
            return false;
        }
        let grudge = self.anger_target_uuid();
        if grudge.is_none()
            && is_valid_player_target(target, world)
            && world.get_game_rule(&UNIVERSAL_ANGER)
            && self.is_angry(world)
        {
            return true;
        }
        grudge == Some(target.uuid())
    }

    fn anger_target_uuid(&self) -> Option<Uuid> {
        self.state
            .lock()
            .anger_target
            .as_ref()
            .map(EntityReference::uuid)
    }

    /// Keeps the enderman angry for the next 20 to 39 seconds.
    pub(crate) fn start_anger_timer(&self) {
        let Some(world) = self.level() else {
            return;
        };
        let duration = rand::random_range(
            MIN_ANGER_SECONDS * TICKS_PER_SECOND..=MAX_ANGER_SECONDS * TICKS_PER_SECOND,
        );
        self.state.lock().anger_end_time = world.game_time() + duration;
    }

    /// Drops the grudge and the target.
    pub(crate) fn stop_being_angry(&self) {
        self.set_last_hurt_by_mob(None);
        self.set_target(None);
        let mut state = self.state.lock();
        state.anger_target = None;
        state.anger_end_time = NOT_ANGRY;
    }

    /// Drops the grudge when it was against the player who just died.
    pub(crate) fn forgive_dead_player(&self, player: Uuid) {
        if self.anger_target_uuid() == Some(player) {
            self.stop_being_angry();
        }
    }

    fn update_anger(&self, world: &World) {
        let grudge = self.state.lock().anger_target.clone();
        let grudge_uuid = grudge.as_ref().map(EntityReference::uuid);
        let has_killed_grudge = self.mob_base.target(|_| true).is_some_and(|previous| {
            grudge_uuid == Some(previous.uuid())
                && previous.as_mob().is_some()
                && previous
                    .as_living_entity()
                    .is_some_and(LivingEntity::is_dead_or_dying)
        });
        if has_killed_grudge {
            self.stop_being_angry();
            return;
        }

        let target = self.target();
        if let Some(target) = &target {
            if grudge_uuid != Some(target.uuid()) {
                self.state.lock().anger_target = Some(EntityReference::from_entity(target));
            }
            self.start_anger_timer();
        }

        let has_valid_target = target
            .as_ref()
            .and_then(|target| target.as_living_entity())
            .is_some_and(|target| is_valid_player_target(target, world));
        if grudge.is_some() && !has_valid_target && !self.is_angry(world) {
            self.stop_being_angry();
        }

        if let Some(entity) = grudge.and_then(|grudge| grudge.get_entity(world))
            && let Some(living) = entity.as_living_entity()
            && living.as_player().is_some()
            && !is_valid_player_target(living, world)
        {
            self.stop_being_angry();
        }
    }

    /// Tries to teleport to a random place up to 32 blocks away.
    pub(crate) fn teleport_randomly(&self) -> bool {
        if !Entity::is_alive(self) {
            return false;
        }
        let position = self.position();
        self.try_teleport(DVec3::new(
            position.x + (rand::random::<f64>() - 0.5) * TELEPORT_DIAMETER,
            position.y + f64::from(rand::random_range(-TELEPORT_RADIUS_Y..TELEPORT_RADIUS_Y)),
            position.z + (rand::random::<f64>() - 0.5) * TELEPORT_DIAMETER,
        ))
    }

    /// Tries to teleport 16 blocks closer to `target`.
    pub(crate) fn teleport_towards(&self, target: &dyn Entity) -> bool {
        let position = self.position();
        let target_position = target.position();
        let middle_y = position.y + f64::from(self.base.dimensions().height) * 0.5;
        let away = DVec3::new(
            position.x - target_position.x,
            middle_y - target.get_eye_y(),
            position.z - target_position.z,
        )
        .normalize_or_zero();
        let spread = DVec3::new(
            (rand::random::<f64>() - 0.5) * CHASE_TELEPORT_SPREAD,
            f64::from(rand::random_range(
                -CHASE_TELEPORT_SPREAD_Y..CHASE_TELEPORT_SPREAD_Y,
            )),
            (rand::random::<f64>() - 0.5) * CHASE_TELEPORT_SPREAD,
        );
        self.try_teleport(position + spread - away * CHASE_TELEPORT_DISTANCE)
    }

    fn try_teleport(&self, target: DVec3) -> bool {
        if self.is_passenger() {
            return false;
        }
        let Some(world) = self.level() else {
            return false;
        };
        let origin = self.position();
        if !self.random_teleport_avoiding(&world, target, true, &is_unwanted_landing) {
            return false;
        }

        world.game_event_at(
            &vanilla_game_events::TELEPORT,
            origin,
            &GameEventContext::new(Some(self), None),
        );
        if !self.is_silent() {
            let origin_block = BlockPos::containing(origin.x, origin.y, origin.z);
            world.level_event(
                level_events::PARTICLES_ENDERMAN_TELEPORT,
                origin_block,
                pack_teleport_offset(origin_block, self.block_position()),
                None,
            );
            world.play_sound_at(
                &sound_events::ENTITY_ENDERMAN_TELEPORT,
                self.sound_source(),
                self.old_position(),
                1.0,
                1.0,
                None,
            );
            self.play_sound(&sound_events::ENTITY_ENDERMAN_TELEPORT, 1.0, 1.0);
        }
        true
    }

    fn dodge(&self) {
        if self.is_passenger() {
            return;
        }
        for _ in 0..DODGE_ATTEMPTS {
            if self.teleport_randomly() {
                return;
            }
        }
    }
}

impl Entity for EndermanEntity {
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

    fn projectile_receives_side_effects_on_hit(&self, was_hurt: bool) -> bool {
        was_hurt
    }

    fn save_additional(&self, nbt: &mut NbtCompound) {
        self.save_mob(nbt);
        if let Some(state) = self.carried_block() {
            nbt.insert("carriedBlockState", block_state_nbt::save(state));
        }
        let state = self.state.lock();
        nbt.insert("anger_end_time", state.anger_end_time);
        if let Some(anger_target) = &state.anger_target {
            anger_target.store(nbt, "angry_at");
        }
    }

    fn load_additional(&self, nbt: BorrowedNbtCompoundView<'_, '_>) {
        self.load_mob(nbt);
        self.set_carried_block(
            nbt.compound("carriedBlockState")
                .and_then(block_state_nbt::load)
                .filter(|state| !state.is_air()),
        );
        // The target itself is picked again on the first tick, from the grudge restored here.
        let mut state = self.state.lock();
        state.anger_end_time = nbt.long_value("anger_end_time").unwrap_or(NOT_ANGRY);
        state.anger_target = EntityReference::read(&nbt, "angry_at");
    }
}

impl LivingEntity for EndermanEntity {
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
        Some(&sound_events::ENTITY_ENDERMAN_HURT)
    }

    fn death_sound(&self) -> Option<SoundEventRef> {
        Some(&sound_events::ENTITY_ENDERMAN_DEATH)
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
        self.set_jumping(false);
        if let Some(world) = self.level() {
            self.update_anger(&world);
        }
        Monster::monster_ai_step(self, entity)
    }

    fn hurt_server(&self, world: &World, source: &DamageSource, amount: f32) -> bool {
        if self.is_invulnerable_to(world, source) {
            return false;
        }
        if source.is(&DamageTypeTag::IS_PROJECTILE) && !self.is_passenger() {
            self.dodge();
            return false;
        }
        if let Some(contents) = thrown_potion_contents(source) {
            let was_hurt = contents.is_in_tag(&PotionTag::HURTS_WATER_SENSITIVE_ENTITIES)
                && self.default_hurt_server(world, source, amount);
            self.dodge();
            return was_hurt;
        }

        let was_hurt = self.default_hurt_server(world, source, amount);
        let has_living_attacker = source
            .causing_entity()
            .is_some_and(|entity| entity.as_living_entity().is_some());
        if !has_living_attacker && rand::random_range(0..STAY_CHANCE) != 0 {
            self.teleport_randomly();
        }
        was_hurt
    }

    /// Drops the carried block as if it was mined with silk touch.
    fn drop_custom_death_loot(&self, _source: &DamageSource, _killed_by_player: bool) {
        let (Some(world), Some(state)) = (self.level(), self.carried_block()) else {
            return;
        };
        let mut tool = ItemStack::new(&vanilla_items::DIAMOND_AXE);
        tool.upgrade_enchantment(vanilla_enchantments::SILK_TOUCH.key.clone(), 1);
        let drops = BlockLootContext::new(&world, self.block_position())
            .with_entity(Some(self))
            .with_tool(&tool)
            .get_drops(state);
        for item in drops {
            self.spawn_at_location(item, 0.0);
        }
    }
}

impl Mob for EndermanEntity {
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
        Some(if self.is_creepy() {
            &sound_events::ENTITY_ENDERMAN_SCREAM
        } else {
            &sound_events::ENTITY_ENDERMAN_AMBIENT
        })
    }

    fn set_target(&self, target: Option<&SharedEntity>) -> bool {
        let was_set = self
            .mob_base
            .set_target(target, |target| self.is_valid_target(target));
        let is_angry = target.is_some();
        self.state.lock().target_change_time = if is_angry { self.tick_count() } else { 0 };
        {
            let mut entity_data = self.entity_data.lock();
            entity_data.creepy.set(is_angry);
            if !is_angry {
                entity_data.stared_at.set(false);
            }
        }

        let mut attributes = self.attributes().lock();
        if is_angry {
            attributes.add_modifier(
                vanilla_attributes::MOVEMENT_SPEED,
                AttributeModifier {
                    id: ATTACK_SPEED_ID,
                    amount: ATTACK_SPEED_BONUS,
                    operation: AttributeModifierOperation::AddValue,
                },
                false,
            );
        } else {
            attributes.remove_modifier(vanilla_attributes::MOVEMENT_SPEED, &ATTACK_SPEED_ID);
        }
        was_set
    }

    /// Calms the enderman down and sends it away in daylight.
    fn custom_server_ai_step(&self) {
        let Some(world) = self.level() else {
            return;
        };
        let target_change_time = self.state.lock().target_change_time;
        if !world.is_bright_outside()
            || self.tick_count() < target_change_time + MIN_CALM_DOWN_TIME
        {
            return;
        }
        let brightness = self.get_light_level_dependent_magic_value();
        if brightness > 0.5
            && world.can_see_sky(self.block_position())
            && rand::random::<f32>() * 30.0 < (brightness - 0.4) * 2.0
        {
            self.set_target(None);
            self.teleport_randomly();
        }
    }

    fn requires_custom_persistence(&self) -> bool {
        self.is_passenger() || self.is_leashed() || self.carried_block().is_some()
    }
}

impl PathfinderMob for EndermanEntity {
    fn get_walk_target_value(&self, _pos: BlockPos) -> f32 {
        0.0
    }
}

impl DefaultEntityPush for EndermanEntity {}

impl Monster for EndermanEntity {}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Weak};

    use glam::DVec3;
    use steel_registry::{
        init_vanilla_registry, vanilla_attributes, vanilla_damage_types, vanilla_entities,
    };
    use steel_utils::BlockPos;

    use super::{EndermanEntity, pack_teleport_offset};
    use crate::entity::damage::DamageSource;
    use crate::entity::entities::PigEntity;
    use crate::entity::{LivingEntity, Mob, SharedEntity};
    use crate::test_support::fresh_test_world;

    #[test]
    fn teleport_offset_is_packed_per_axis_and_clamped() {
        let packed = pack_teleport_offset(BlockPos::new(0, 0, 0), BlockPos::new(1, -2, 200));

        assert_eq!(packed, (128 << 16) | (125 << 8) | 254);
    }

    #[test]
    fn arrows_never_hurt_an_enderman() {
        init_vanilla_registry();
        let world_fixture = fresh_test_world("enderman_dodges_arrows");
        let world = &world_fixture.world;
        let enderman = EndermanEntity::new(
            &vanilla_entities::ENDERMAN,
            1,
            DVec3::new(8.0, 65.0, 8.0),
            Arc::downgrade(world),
        );
        let health = enderman.get_health();

        let arrow_hit = DamageSource::environment(&vanilla_damage_types::ARROW);
        assert!(!enderman.hurt_server(world, &arrow_hit, 4.0));
        assert_eq!(enderman.get_health(), health);
    }

    #[test]
    fn attacking_enderman_opens_its_jaw_and_speeds_up() {
        init_vanilla_registry();
        let enderman =
            EndermanEntity::new(&vanilla_entities::ENDERMAN, 1, DVec3::ZERO, Weak::new());
        let target: SharedEntity = Arc::new(PigEntity::new(
            &vanilla_entities::PIG,
            2,
            DVec3::ZERO,
            Weak::new(),
        ));
        let speed = || {
            enderman
                .attributes()
                .lock()
                .required_value(vanilla_attributes::MOVEMENT_SPEED)
        };
        let calm_speed = speed();

        enderman.set_target(Some(&target));
        assert!(enderman.is_creepy());
        assert!(speed() > calm_speed);

        enderman.set_target(None);
        assert!(!enderman.is_creepy());
        assert!((speed() - calm_speed).abs() < 1.0e-9);
    }
}
