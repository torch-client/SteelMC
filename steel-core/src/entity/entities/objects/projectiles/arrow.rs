//! Arrow entity, plain or tipped.

use std::str::FromStr as _;
use std::sync::{Arc, Weak};

use glam::DVec3;
use simdnbt::ToNbtTag as _;
use simdnbt::borrow::NbtCompound as BorrowedNbtCompoundView;
use simdnbt::owned::{NbtCompound, NbtTag};
use steel_macros::entity_behavior;
use steel_math::{RAD_TO_DEG_F64, trig};
use steel_protocol::packets::game::{CGameEvent, CTakeItemEntity, GameEventType};
use steel_registry::blocks::block_state_ext::BlockStateExt as _;
use steel_registry::data_components::PotionContents;
use steel_registry::data_components::vanilla_components::{POTION_CONTENTS, POTION_DURATION_SCALE};
use steel_registry::entity_type::EntityTypeRef;
use steel_registry::item_stack::ItemStack;
use steel_registry::sound_event::SoundEventRef;
use steel_registry::vanilla_entity_data::ArrowEntityData;
use steel_registry::{
    REGISTRY, RegistryExt as _, sound_events, vanilla_attributes, vanilla_damage_types,
    vanilla_entities, vanilla_items,
};
use steel_utils::entity_events::EntityStatus;
use steel_utils::locks::SyncMutex;
use steel_utils::nbt::NbtValueInput as _;
use steel_utils::{
    BlockPos, BlockStateId, ChunkPos, DowncastType, DowncastTypeKey, Identifier, TICKS_PER_SECOND,
    WorldAabb,
};

use crate::block_entity::block_state_nbt;
use crate::enchantment_helper::{self, EnchantmentDamageContext, EnchantmentPostAttackContext};
use crate::entity::damage::DamageSource;
use crate::entity::entity::EntityEventSource as _;
use crate::entity::potion_contents::to_runtime_instance;
use crate::entity::projectile::{clip_segment, lerp_rotation, triangle_random};
use crate::entity::{
    Entity, EntityBase, EntityBaseLoad, EntityHitResult, EntityMovementEmission, EntitySyncedData,
    LivingEntity, Projectile, ProjectileBase, ProjectileDeflection, ProjectileHit, RemovalReason,
    SharedEntity, compute_margin, next_entity_id,
};
use crate::inventory::container::Container as _;
use crate::physics::{MoveResult, MoverType, WorldCollisionProvider, has_collision};
use crate::player::Player;
use crate::world::{ClipBlockShape, ClipFluid, ClipHitResult, World};

const DEFAULT_BASE_DAMAGE: f64 = 2.0;
const GRAVITY: f64 = 0.05;
const AIR_INERTIA: f64 = 0.99_f32 as f64;
const WATER_INERTIA: f64 = 0.6_f32 as f64;
const SHAKE_TICKS: i32 = 7;
const GROUND_LIFETIME_TICKS: i32 = 1200;
const EXPOSED_POTION_DECAY_TICKS: i32 = 600;
const NO_EFFECT_COLOR: i32 = -1;
const FLAG_CRIT: i8 = 1;
const IGNITE_TICKS: i32 = 5 * TICKS_PER_SECOND;
const SUPPORT_CHECK_MARGIN: f64 = 0.06;
const FALL_SPEED_SCALE: f32 = 0.2;
const BLOCK_HIT_PULLBACK: f64 = 0.05_f32 as f64;
const DEFLECTED_SPEED_SCALE: f64 = 0.2;
const STOPPED_SPEED_SQR: f64 = 1.0e-7;
const DROP_HEIGHT: f64 = 0.1_f32 as f64;
const KNOCKBACK_SCALE: f64 = 0.6;
const KNOCKBACK_LIFT: f64 = 0.1;
const ENTITY_SEARCH_MARGIN: f64 = 1.0;
const SHOOTER_EYE_OFFSET: f64 = 0.1_f32 as f64;
const MOB_DAMAGE_PER_POWER: f32 = 2.0;
const MOB_DAMAGE_PER_DIFFICULTY: f64 = 0.11;
const MOB_DAMAGE_DEVIATION: f64 = 0.57425;

/// Who may collect an arrow that is stuck in a block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ArrowPickup {
    Disallowed,
    Allowed,
    CreativeOnly,
}

impl ArrowPickup {
    const fn from_saved(value: i8) -> Self {
        match value {
            1 => Self::Allowed,
            2 => Self::CreativeOnly,
            _ => Self::Disallowed,
        }
    }

    const fn to_saved(self) -> i8 {
        match self {
            Self::Disallowed => 0,
            Self::Allowed => 1,
            Self::CreativeOnly => 2,
        }
    }
}

struct ArrowState {
    last_state: Option<BlockStateId>,
    in_ground_time: i32,
    pickup: ArrowPickup,
    shake_time: i32,
    life: i32,
    base_damage: f64,
    sound_event: SoundEventRef,
    pickup_item: ItemStack,
    weapon: Option<ItemStack>,
    pierced_entity_ids: Vec<i32>,
}

/// An arrow in flight or stuck in a block.
#[entity_behavior(class = "Arrow")]
pub struct ArrowEntity {
    base: EntityBase,
    entity_type: EntityTypeRef,
    entity_data: SyncMutex<ArrowEntityData>,
    projectile_base: ProjectileBase,
    state: SyncMutex<ArrowState>,
}

// SAFETY: The owner-scoped type key uniquely identifies ArrowEntity.
unsafe impl DowncastType for ArrowEntity {
    const TYPE_KEY: DowncastTypeKey = DowncastTypeKey::new("steel:entity/arrow");
}

impl ArrowEntity {
    /// Creates an arrow with no owner.
    #[must_use]
    pub fn new(entity_type: EntityTypeRef, id: i32, position: DVec3, world: Weak<World>) -> Self {
        Self::with_base(
            entity_type,
            EntityBase::new(id, position, entity_type.dimensions, world),
        )
    }

    /// Creates an arrow from saved base data.
    #[must_use]
    pub fn from_saved(entity_type: EntityTypeRef, load: EntityBaseLoad) -> Self {
        Self::with_base(
            entity_type,
            EntityBase::from_load(load, entity_type.dimensions),
        )
    }

    /// Creates the arrow a mob shoots, with damage scaled by draw `power` and difficulty.
    pub(crate) fn from_mob(
        world: &Arc<World>,
        shooter: &SharedEntity,
        item: ItemStack,
        weapon: ItemStack,
        power: f32,
    ) -> Self {
        let position = shooter.position();
        let arrow = Self::new(
            &vanilla_entities::ARROW,
            next_entity_id(),
            DVec3::new(
                position.x,
                shooter.get_eye_y() - SHOOTER_EYE_OFFSET,
                position.z,
            ),
            Arc::downgrade(world),
        );
        arrow.set_owner_entity(Some(shooter));
        arrow.set_pickup_item(item);
        let difficulty_bonus = f64::from(world.difficulty() as i32) * MOB_DAMAGE_PER_DIFFICULTY;
        {
            let mut state = arrow.state.lock();
            state.weapon = (!weapon.is_empty()).then_some(weapon);
            state.base_damage = f64::from(power * MOB_DAMAGE_PER_POWER)
                + triangle_random(difficulty_bonus, MOB_DAMAGE_DEVIATION);
        }
        arrow
    }

    fn with_base(entity_type: EntityTypeRef, base: EntityBase) -> Self {
        Self {
            base,
            entity_type,
            entity_data: SyncMutex::new(ArrowEntityData::new()),
            projectile_base: ProjectileBase::new(),
            state: SyncMutex::new(ArrowState {
                last_state: None,
                in_ground_time: 0,
                pickup: ArrowPickup::Disallowed,
                shake_time: 0,
                life: 0,
                base_damage: DEFAULT_BASE_DAMAGE,
                sound_event: &sound_events::ENTITY_ARROW_HIT,
                pickup_item: ItemStack::new(&vanilla_items::ARROW),
                weapon: None,
                pierced_entity_ids: Vec::new(),
            }),
        }
    }

    fn is_in_ground(&self) -> bool {
        *self.entity_data.lock().abstract_arrow().in_ground.get()
    }

    fn set_in_ground(&self, in_ground: bool) {
        self.entity_data
            .lock()
            .abstract_arrow_mut()
            .in_ground
            .set(in_ground);
    }

    fn is_crit(&self) -> bool {
        *self.entity_data.lock().abstract_arrow().id_flags.get() & FLAG_CRIT != 0
    }

    fn set_crit(&self, crit: bool) {
        let mut entity_data = self.entity_data.lock();
        let flags = *entity_data.abstract_arrow().id_flags.get();
        let flags = if crit {
            flags | FLAG_CRIT
        } else {
            flags & !FLAG_CRIT
        };
        entity_data.abstract_arrow_mut().id_flags.set(flags);
    }

    fn pierce_level(&self) -> i8 {
        *self.entity_data.lock().abstract_arrow().pierce_level.get()
    }

    fn set_pierce_level(&self, level: i8) {
        self.entity_data
            .lock()
            .abstract_arrow_mut()
            .pierce_level
            .set(level);
    }

    fn set_pickup_item(&self, item: ItemStack) {
        let item = if item.is_empty() {
            ItemStack::new(&vanilla_items::ARROW)
        } else {
            item
        };
        let contents = potion_contents(&item);
        let color = if contents == PotionContents::empty() {
            NO_EFFECT_COLOR
        } else {
            contents.get_color()
        };
        self.state.lock().pickup_item = item;
        self.entity_data.lock().arrow_mut().id_effect_color.set(color);
    }

    fn weapon(&self) -> Option<ItemStack> {
        self.state.lock().weapon.clone()
    }

    fn is_inside_block(&self, world: &World) -> bool {
        let pos = self.block_position();
        let state = world.get_block_state(pos);
        !state.is_air()
            && state
                .get_collision_shape_at(pos)
                .iter()
                .any(|shape| shape.at_block(pos).contains(self.position()))
    }

    fn should_fall(&self) -> bool {
        let Some(world) = self.level() else {
            return false;
        };
        let position = self.position();
        let support = WorldAabb::new(
            position.x, position.y, position.z, position.x, position.y, position.z,
        )
        .inflate(SUPPORT_CHECK_MARGIN);
        self.is_in_ground() && !has_collision(&WorldCollisionProvider::new(&world), support)
    }

    fn start_falling(&self) {
        self.set_in_ground(false);
        let scale = DVec3::from_array(
            [(); 3].map(|()| f64::from(rand::random::<f32>() * FALL_SPEED_SCALE)),
        );
        self.set_velocity(self.velocity() * scale);
        self.state.lock().life = 0;
    }

    fn tick_in_ground(&self, world: &World) {
        let block_state = world.get_block_state(self.block_position());
        let support_changed = self.state.lock().last_state != Some(block_state);
        if support_changed && self.should_fall() {
            self.start_falling();
        } else {
            let expired = {
                let mut state = self.state.lock();
                state.life += 1;
                state.life >= GROUND_LIFETIME_TICKS
            };
            if expired {
                self.set_removed(RemovalReason::Discarded);
            }
        }

        self.state.lock().in_ground_time += 1;
        if self.is_alive() {
            self.apply_effects_from_blocks();
        }
    }

    fn tick_in_flight(self: &Arc<Self>, world: &World) {
        self.state.lock().in_ground_time = 0;
        let movement = self.velocity();
        let start = self.position();
        if self.is_in_water() {
            self.set_velocity(movement * WATER_INERTIA);
        }

        let (yaw, pitch) = self.rotation();
        let wanted_yaw = (trig::atan2(movement.x, movement.z) * RAD_TO_DEG_F64) as f32;
        let horizontal = (movement.x * movement.x + movement.z * movement.z).sqrt();
        let wanted_pitch = (trig::atan2(movement.y, horizontal) * RAD_TO_DEG_F64) as f32;
        self.set_rotation((
            lerp_rotation(yaw, wanted_yaw),
            lerp_rotation(pitch, wanted_pitch),
        ));
        self.check_left_owner();

        let block_hit = world.clip_including_border(
            start,
            start + movement,
            ClipBlockShape::Collider,
            ClipFluid::None,
        );
        self.move_and_hit(world, block_hit);

        if !self.is_in_water() {
            self.set_velocity(self.velocity() * AIR_INERTIA);
        }
        if !self.is_in_ground() {
            self.apply_gravity();
        }
        self.projectile_base_tick();
    }

    /// Moves along the block clip, stopping at each entity on the way. A piercing arrow keeps
    /// going from the last entity it hit.
    fn move_and_hit(self: &Arc<Self>, world: &World, block_hit: ClipHitResult) {
        while self.is_alive() && !self.is_world_change_pending() {
            let start = self.position();
            let mut entity_hits = self.find_hit_entities(world, start, block_hit.location);
            entity_hits.sort_by(|a, b| {
                start
                    .distance_squared(a.entity.position())
                    .total_cmp(&start.distance_squared(b.entity.position()))
            });
            let next = entity_hits
                .first()
                .map_or(block_hit.location, |hit| hit.location);
            if let Err(error) = self.try_set_position(next) {
                log::debug!("failed to advance arrow {}: {error}", self.id());
                self.set_removed(RemovalReason::Discarded);
                return;
            }
            self.apply_effects_from_blocks_between(start, next);
            if !self.is_alive() || self.is_world_change_pending() {
                return;
            }

            if entity_hits.is_empty() {
                if !block_hit.is_miss() {
                    Arc::clone(self).hit_target_or_deflect_self(&ProjectileHit::Block {
                        location: block_hit.location,
                        hit: block_hit,
                    });
                    self.mark_velocity_sync();
                }
                return;
            }

            let deflection = self.hit_entities_until_deflected(entity_hits);
            self.mark_velocity_sync();
            if self.pierce_level() <= 0 || deflection != ProjectileDeflection::None {
                return;
            }
        }
    }

    fn hit_entities_until_deflected(
        self: &Arc<Self>,
        entity_hits: Vec<EntityHitResult>,
    ) -> ProjectileDeflection {
        for hit in entity_hits {
            let deflection =
                Arc::clone(self).hit_target_or_deflect_self(&ProjectileHit::Entity(hit));
            if !self.is_alive() || deflection != ProjectileDeflection::None {
                return deflection;
            }
        }
        ProjectileDeflection::None
    }

    fn find_hit_entities(&self, world: &World, from: DVec3, to: DVec3) -> Vec<EntityHitResult> {
        let search_box = self
            .bounding_box()
            .expand_towards(self.velocity())
            .inflate(ENTITY_SEARCH_MARGIN);
        let margin = compute_margin(self.tick_count());
        world
            .get_entities_in_aabb_matching(&search_box, |entity| {
                entity.id() != self.id() && self.can_hit_entity(entity)
            })
            .into_iter()
            .filter_map(|entity| {
                let location = find_hit_location(world, entity.bounding_box(), from, to, margin)?;
                Some(EntityHitResult { entity, location })
            })
            .collect()
    }

    /// Records a pierced entity. Returns `false` once the arrow has used up its piercing.
    fn record_pierced_entity(&self, entity: &SharedEntity) -> bool {
        let pierce_level = self.pierce_level();
        if pierce_level <= 0 {
            return true;
        }
        let mut state = self.state.lock();
        if state.pierced_entity_ids.len() > pierce_level as usize {
            return false;
        }
        if !state.pierced_entity_ids.contains(&entity.id()) {
            state.pierced_entity_ids.push(entity.id());
        }
        true
    }

    fn hit_damage(&self, target: &SharedEntity, source: &DamageSource) -> i32 {
        let speed = f64::from(self.velocity().length() as f32);
        let mut base_damage = self.state.lock().base_damage;
        if let Some(weapon) = self.weapon() {
            let context =
                EnchantmentDamageContext::from_damage_source(target.entity_type(), source);
            base_damage = f64::from(enchantment_helper::modify_damage(
                &weapon,
                &context,
                base_damage as f32,
            ));
        }
        (speed * base_damage).clamp(0.0, f64::from(i32::MAX)).ceil() as i32
    }

    fn knock_back(&self, target: &SharedEntity, source: &DamageSource) {
        let (Some(weapon), Some(living)) = (self.weapon(), target.as_living_entity()) else {
            return;
        };
        let context = EnchantmentDamageContext::from_damage_source(target.entity_type(), source);
        let knockback = f64::from(enchantment_helper::modify_knockback(&weapon, &context, 0.0));
        if knockback <= 0.0 {
            return;
        }
        let resistance = living
            .attributes()
            .lock()
            .get_value(vanilla_attributes::KNOCKBACK_RESISTANCE)
            .unwrap_or(0.0);
        let velocity = self.velocity();
        let push = DVec3::new(velocity.x, 0.0, velocity.z).normalize_or_zero()
            * (knockback * KNOCKBACK_SCALE * (1.0 - resistance).max(0.0));
        if push.length_squared() > 0.0 {
            target.push_impulse(DVec3::new(push.x, KNOCKBACK_LIFT, push.z));
        }
    }

    fn apply_hit_effects(
        &self,
        world: &World,
        target: &SharedEntity,
        living: &dyn LivingEntity,
        source: &DamageSource,
        owner: Option<&SharedEntity>,
    ) {
        if self.pierce_level() <= 0
            && let Some(data) = living.living_synced_data()
        {
            data.set_arrow_count(data.arrow_count() + 1);
        }

        self.knock_back(target, source);
        enchantment_helper::do_post_attack_effects_with_item_source(
            world,
            target.as_ref(),
            self.weapon().unwrap_or_else(ItemStack::empty),
            &EnchantmentPostAttackContext::new(target, source),
        );

        let item = self.state.lock().pickup_item.clone();
        let duration_scale = item.get(POTION_DURATION_SCALE).copied().unwrap_or(1.0);
        for effect in potion_contents(&item).all_effects() {
            let effect = effect.with_scaled_duration(duration_scale);
            living.add_mob_effect(to_runtime_instance(&effect, effect.duration()));
        }

        if living.as_player().is_some()
            && !self.is_silent()
            && let Some(owner) = owner
            && owner.id() != target.id()
            && let Some(player) = owner.as_player()
        {
            player.send_packet(CGameEvent {
                event: GameEventType::PlayArrowHitSound,
                data: 0.0,
            });
        }
        // TODO: trigger the `killed_by_arrow` advancement criterion.
    }

    fn bounce_off(&self, entity: &SharedEntity, previous_fire_ticks: i32) {
        entity.set_remaining_fire_ticks(previous_fire_ticks);
        let owner = self.owner_reference();
        self.deflect(
            ProjectileDeflection::Reverse,
            Some(entity.as_ref()),
            owner,
            false,
        );
        self.set_velocity(self.velocity() * DEFLECTED_SPEED_SCALE);
        if self.velocity().length_squared() >= STOPPED_SPEED_SQR {
            return;
        }

        let (pickup, item) = {
            let state = self.state.lock();
            (state.pickup, state.pickup_item.clone())
        };
        if pickup == ArrowPickup::Allowed {
            self.spawn_at_location(item, DROP_HEIGHT);
        }
        self.set_removed(RemovalReason::Discarded);
    }

    fn play_hit_sound(&self) {
        let sound = self.state.lock().sound_event;
        self.play_sound(sound, 1.0, 1.2 / (rand::random::<f32>() * 0.2 + 0.9));
    }

    fn decay_exposed_potion(&self) {
        let is_exposed = {
            let state = self.state.lock();
            state.in_ground_time >= EXPOSED_POTION_DECAY_TICKS
                && potion_contents(&state.pickup_item) != PotionContents::empty()
        };
        if is_exposed && self.is_in_ground() {
            self.broadcast_entity_event(EntityStatus::TippedArrow);
            self.set_pickup_item(ItemStack::new(&vanilla_items::ARROW));
        }
    }

    fn try_pickup(&self, player: &Player) -> bool {
        let (pickup, mut item) = {
            let state = self.state.lock();
            (state.pickup, state.pickup_item.clone())
        };
        match pickup {
            ArrowPickup::Disallowed => false,
            ArrowPickup::Allowed => player.inventory.lock().add(&mut item),
            ArrowPickup::CreativeOnly => player.has_infinite_materials(),
        }
    }
}

fn potion_contents(item: &ItemStack) -> PotionContents {
    item.get(POTION_CONTENTS)
        .cloned()
        .unwrap_or_else(PotionContents::empty)
}

/// Finds where the segment enters a target. A near miss within `margin` also counts, unless a
/// block stands between the arrow and the target.
fn find_hit_location(
    world: &World,
    target: WorldAabb,
    from: DVec3,
    to: DVec3,
    margin: f64,
) -> Option<DVec3> {
    if let Some(location) = clip_from_outside(target, from, to) {
        return Some(location);
    }
    if margin <= 0.0 {
        return None;
    }

    let near_miss = clip_from_outside(target.inflate(margin), from, to)?;
    let center = target.center();
    let block_hit = world.clip_including_border(
        near_miss,
        center,
        ClipBlockShape::Collider,
        ClipFluid::None,
    );
    let reachable = if block_hit.is_miss() {
        center
    } else {
        block_hit.location
    };
    clip_from_outside(target, near_miss, reachable).map(|_| near_miss)
}

/// A segment that starts inside the box does not enter it.
fn clip_from_outside(aabb: WorldAabb, from: DVec3, to: DVec3) -> Option<DVec3> {
    if aabb.contains(from) {
        return None;
    }
    clip_segment(aabb, from, to)
}

/// Java `Math.signum`, which keeps zero where `f64::signum` returns one.
fn java_signum(value: f64) -> f64 {
    if value == 0.0 { value } else { value.signum() }
}

impl Entity for ArrowEntity {
    fn base(&self) -> &EntityBase {
        &self.base
    }

    fn entity_type(&self) -> EntityTypeRef {
        self.entity_type
    }

    fn tick(self: Arc<Self>) {
        self.set_old_position_to_current();
        self.base().set_old_rotation_to_current();
        let Some(world) = self.level() else {
            return;
        };

        if self.is_inside_block(&world) {
            self.set_velocity(DVec3::ZERO);
            self.set_in_ground(true);
        }
        {
            let mut state = self.state.lock();
            state.shake_time = (state.shake_time - 1).max(0);
        }
        if self.is_in_water_or_rain() {
            self.clear_fire();
        }

        if self.is_in_ground() {
            self.tick_in_ground(&world);
        } else {
            self.tick_in_flight(&world);
        }
        self.decay_exposed_potion();
    }

    fn movement_emission(&self) -> EntityMovementEmission {
        EntityMovementEmission::None
    }

    fn get_default_gravity(&self) -> f64 {
        GRAVITY
    }

    fn attackable(&self) -> bool {
        false
    }

    fn is_pushed_by_fluid(&self) -> bool {
        !self.is_in_ground()
    }

    fn push_impulse(&self, impulse: DVec3) {
        if self.is_in_ground() || !impulse.is_finite() {
            return;
        }
        self.set_velocity(self.velocity() + impulse);
        self.mark_velocity_sync();
    }

    fn move_entity(self: Arc<Self>, mover_type: MoverType, delta: DVec3) -> Option<MoveResult> {
        let result = Arc::clone(&self).default_move_entity(mover_type, delta);
        if mover_type != MoverType::SelfMovement && self.should_fall() {
            self.start_falling();
        }
        result
    }

    fn player_touch(self: Arc<Self>, player: &Arc<Player>) {
        if !self.is_in_ground() || self.state.lock().shake_time > 0 || !self.try_pickup(player) {
            return;
        }
        if let Some(world) = self.level() {
            world.broadcast_to_nearby(
                ChunkPos::from_entity_pos(self.position()),
                CTakeItemEntity::new(self.id(), player.id(), 1),
                None,
            );
        }
        self.set_removed(RemovalReason::Discarded);
    }

    fn spawn_data(&self) -> i32 {
        self.get_owner().map_or(0, |owner| owner.id())
    }

    fn restore_owner_reference(&self, owner: &SharedEntity) {
        self.cache_owner_entity(owner);
    }

    fn projectile_owner_uuid(&self) -> Option<uuid::Uuid> {
        self.owner_uuid()
    }

    fn projectile_owner(&self) -> Option<SharedEntity> {
        self.get_owner()
    }

    fn synced_data(&self) -> Option<&dyn EntitySyncedData> {
        Some(&self.entity_data)
    }

    fn save_additional(&self, nbt: &mut NbtCompound) {
        self.save_projectile(nbt);
        let state = self.state.lock();
        nbt.insert("life", state.life as i16);
        if let Some(last_state) = state.last_state {
            nbt.insert(
                "inBlockState",
                NbtTag::Compound(block_state_nbt::save(last_state)),
            );
        }
        nbt.insert("shake", state.shake_time as i8);
        nbt.insert("inGround", i8::from(self.is_in_ground()));
        nbt.insert("pickup", state.pickup.to_saved());
        nbt.insert("damage", state.base_damage);
        nbt.insert("crit", i8::from(self.is_crit()));
        nbt.insert("PierceLevel", self.pierce_level());
        nbt.insert("SoundEvent", state.sound_event.key.to_string());
        nbt.insert("item", state.pickup_item.clone().to_nbt_tag());
        if let Some(weapon) = &state.weapon {
            nbt.insert("weapon", weapon.clone().to_nbt_tag());
        }
    }

    fn load_additional(&self, nbt: BorrowedNbtCompoundView<'_, '_>) {
        self.load_projectile(nbt);
        self.set_in_ground(nbt.byte_value("inGround").is_some_and(|value| value != 0));
        self.set_crit(nbt.byte_value("crit").is_some_and(|value| value != 0));
        self.set_pierce_level(nbt.byte_value("PierceLevel").unwrap_or(0));
        self.set_pickup_item(
            nbt.compound("item")
                .and_then(|item| ItemStack::from_borrowed_compound(&item))
                .unwrap_or_else(ItemStack::empty),
        );

        let mut state = self.state.lock();
        state.life = i32::from(nbt.short_value("life").unwrap_or(0));
        state.last_state = nbt
            .compound("inBlockState")
            .and_then(block_state_nbt::load);
        state.shake_time = i32::from(nbt.byte_value("shake").unwrap_or(0) as u8);
        state.pickup = ArrowPickup::from_saved(nbt.byte_value("pickup").unwrap_or(0));
        state.base_damage = nbt.double_value("damage").unwrap_or(DEFAULT_BASE_DAMAGE);
        state.sound_event = nbt
            .string("SoundEvent")
            .and_then(|key| Identifier::from_str(key.to_str().as_ref()).ok())
            .and_then(|key| REGISTRY.sound_events.by_key(&key))
            .unwrap_or(&sound_events::ENTITY_ARROW_HIT);
        state.weapon = nbt
            .compound("weapon")
            .and_then(|weapon| ItemStack::from_borrowed_compound(&weapon));
    }
}

impl Projectile for ArrowEntity {
    fn projectile_base(&self) -> &ProjectileBase {
        &self.projectile_base
    }

    fn should_bounce_on_world_border(&self) -> bool {
        true
    }

    fn can_hit_entity(&self, entity: &dyn Entity) -> bool {
        if let Some(target) = entity.as_player()
            && let Some(owner) = self.get_owner()
            && let Some(owner) = owner.as_player()
            && !owner.can_harm_player(target)
        {
            return false;
        }
        self.base_can_hit_entity(entity)
            && !self.state.lock().pierced_entity_ids.contains(&entity.id())
    }

    fn on_above_bubble_column_projectile(&self, drag_down: bool, pos: BlockPos) {
        if !self.is_in_ground() {
            self.base_on_above_bubble_column(drag_down, pos);
        }
    }

    fn on_inside_bubble_column_projectile(&self, drag_down: bool) {
        if !self.is_in_ground() {
            self.base_on_inside_bubble_column(drag_down);
        }
    }

    fn on_hit_entity(self: Arc<Self>, entity: &SharedEntity, _location: DVec3) {
        let Some(world) = self.level() else {
            return;
        };
        let owner = self.get_owner();
        let arrow = Arc::clone(&self).into_shared_entity();
        let source = DamageSource::environment(&vanilla_damage_types::ARROW)
            .with_direct_entity(Arc::clone(&arrow))
            .with_causing_entity(owner.clone().unwrap_or(arrow));

        let mut damage = self.hit_damage(entity, &source);
        if !self.record_pierced_entity(entity) {
            self.set_removed(RemovalReason::Discarded);
            return;
        }
        if self.is_crit() {
            damage = damage.saturating_add(rand::random_range(0..damage / 2 + 2));
        }
        if let Some(owner) = owner.as_deref().and_then(Entity::as_living_entity) {
            owner.set_last_hurt_mob(Some(entity));
        }

        let previous_fire_ticks = entity.remaining_fire_ticks();
        if self.is_on_fire() {
            entity.ignite_for_ticks(IGNITE_TICKS);
        }

        if entity.hurt(&world, &source, damage as f32) {
            if let Some(living) = entity.as_living_entity() {
                self.apply_hit_effects(&world, entity, living, &source, owner.as_ref());
            }
            self.play_hit_sound();
            if self.pierce_level() <= 0 {
                self.set_removed(RemovalReason::Discarded);
            }
        } else if entity.projectile_receives_side_effects_on_hit(false) {
            self.bounce_off(entity, previous_fire_ticks);
        }
    }

    fn on_hit_block(self: Arc<Self>, hit: &ClipHitResult) {
        let Some(world) = self.level() else {
            return;
        };
        let hit_state = world.get_block_state(hit.block_pos);
        self.projectile_on_hit_block(hit);

        let velocity = self.velocity();
        let direction = DVec3::new(
            java_signum(velocity.x),
            java_signum(velocity.y),
            java_signum(velocity.z),
        );
        if let Err(error) = self.try_set_position(self.position() - direction * BLOCK_HIT_PULLBACK)
        {
            log::debug!("failed to seat arrow {} in a block: {error}", self.id());
        }
        self.set_velocity(DVec3::ZERO);
        self.play_hit_sound();
        self.set_in_ground(true);
        self.set_crit(false);
        self.set_pierce_level(0);

        let mut state = self.state.lock();
        state.last_state = Some(hit_state);
        state.shake_time = SHAKE_TICKS;
        state.sound_event = &sound_events::ENTITY_ARROW_HIT;
        state.pierced_entity_ids.clear();
    }
}
