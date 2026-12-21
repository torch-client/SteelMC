//! Vanilla boats and rafts.

use std::f32::consts::TAU;
use std::sync::{Arc, Weak};

use glam::DVec3;
use steel_macros::entity_behavior;
use steel_math::angle::wrap_degrees;
use steel_math::trig;
use steel_registry::blocks::block_state_ext::BlockStateExt as _;
use steel_registry::entity_data::EntityPose;
use steel_registry::entity_type::EntityTypeRef;
use steel_registry::items::ItemRef;
use steel_registry::sound_event::SoundEventRef;
use steel_registry::vanilla_entity_data::AbstractBoatEntityData;
use steel_registry::vanilla_entity_type_tags::EntityTypeTag;
use steel_registry::vanilla_item_tags::ItemTag;
use steel_registry::{
    REGISTRY, TaggedRegistryExt as _, sound_events, vanilla_blocks, vanilla_entities,
    vanilla_game_events,
};
use steel_utils::axis::Axis;
use steel_utils::block_util::FoundRectangle;
use steel_utils::entity_events::EntityStatus;
use steel_utils::locks::SyncMutex;
use steel_utils::types::InteractionHand;
use steel_utils::{BlockPos, BlockStateId, Direction, DowncastType, DowncastTypeKey, WorldAabb};

use super::abstract_minecart::minecart_relative_portal_position;
use super::vehicle_entity::{
    VEHICLE_DIMENSION_CHANGING_DELAY, VehicleEntity, vehicle_ignores_explosion,
};
use crate::behavior::InteractionResult;
use crate::entity::dismount_helper::{
    can_dismount_to_pose, horizontal_escape_vector, valid_floor_height,
};
use crate::entity::{
    DamageSource, Entity, EntityBase, EntityBaseLoad, EntityMovementEmission, EntitySyncedData,
    RiderMove, SharedEntity, position_rider_default,
};
use crate::fluid::{FluidStateExt as _, get_fluid_state, get_height};
use crate::physics::{MoverType, WorldCollisionProvider, has_collision};
use crate::player::Player;
use crate::world::{Explosion, World};

const TICKS_TO_EJECT: i32 = 60;
const BUBBLE_TICKS: i32 = 60;
const BUBBLE_SINK_SPEED: f64 = 0.7;
const BUBBLE_LAUNCH_SPEED: f64 = 0.6;
const PADDLE_SPEED: f32 = 0.392_699_1;
const PADDLE_SOUND_TIME: f64 = 0.785_398_185_253_143_3;

const GRAVITY: f64 = 0.04;
const BUOYANCY_DIVISOR: f64 = 0.65;
const BUOYANCY_DAMPING: f64 = 0.75;
const UNDER_WATER_BUOYANCY: f64 = 0.009_999_999_776_482_582;
const FLOWING_WATER_SINK_SPEED: f64 = 7.0e-4;
const FLOATING_FRICTION: f32 = 0.9;
const UNDER_WATER_FRICTION: f32 = 0.45;
const DEFAULT_FRICTION: f32 = 0.05;
/// How far a boat that drops into water ends up above the surface it lands on.
const WATER_LANDING_OFFSET: f64 = 0.101;
const CONTACT_EPSILON: f64 = 0.001;

const MAX_PASSENGERS: usize = 2;
const MAX_CHEST_PASSENGERS: usize = 1;
const RAFT_SEAT_HEIGHT_FACTOR: f32 = 0.888_888_9;
const BOAT_SEAT_HEIGHT_DIVISOR: f32 = 3.0;
const CHEST_SEAT_OFFSET: f32 = 0.15;
const FRONT_SEAT_OFFSET: f32 = 0.2;
const BACK_SEAT_OFFSET: f32 = -0.6;
const ANIMAL_SEAT_OFFSET: f32 = 0.2;
const MAX_HEAD_ROTATION: f32 = 105.0;

const PUSH_RANGE_HORIZONTAL: f64 = 0.200_000_002_980_232_24;
const PUSH_RANGE_VERTICAL: f64 = -0.009_999_999_776_482_582;

/// Poses tried in order when a passenger steps off.
const DISMOUNT_POSES: [EntityPose; 3] = [
    EntityPose::Standing,
    EntityPose::Sneaking,
    EntityPose::Swimming,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BoatStatus {
    InWater,
    UnderWater,
    UnderFlowingWater,
    OnLand,
    InAir,
}

impl BoatStatus {
    const fn is_under_water(self) -> bool {
        matches!(self, Self::UnderWater | Self::UnderFlowingWater)
    }
}

#[derive(Debug, Default)]
struct BoatState {
    status: Option<BoatStatus>,
    old_status: Option<BoatStatus>,
    water_level: f64,
    land_friction: f32,
    last_vertical_speed: f64,
    out_of_control_ticks: i32,
    is_above_bubble_column: bool,
    bubble_column_drags_down: bool,
    paddle_positions: [f32; 2],
}

/// A boat or raft, with or without a chest.
///
/// Chest variants only differ in seating: their container is not implemented yet.
#[entity_behavior(class = "Boat", class = "Raft", class = "ChestBoat", class = "ChestRaft")]
pub struct BoatEntity {
    base: EntityBase,
    entity_type: EntityTypeRef,
    entity_data: SyncMutex<AbstractBoatEntityData>,
    #[json_arg(vanilla_items, json = "drop_item")]
    drop_item: ItemRef,
    is_raft: bool,
    has_chest: bool,
    state: SyncMutex<BoatState>,
}

// SAFETY: This key is owned by Steel and uniquely identifies `BoatEntity`.
unsafe impl DowncastType for BoatEntity {
    const TYPE_KEY: DowncastTypeKey = DowncastTypeKey::new("steel:entity/boat");
}

impl BoatEntity {
    /// Creates a new boat entity.
    #[must_use]
    pub fn new(
        entity_type: EntityTypeRef,
        id: i32,
        position: DVec3,
        world: Weak<World>,
        drop_item: ItemRef,
    ) -> Self {
        Self::with_base(
            EntityBase::new(id, position, entity_type.dimensions, world),
            entity_type,
            drop_item,
        )
    }

    /// Creates a boat entity from saved data.
    #[must_use]
    pub fn from_saved(
        entity_type: EntityTypeRef,
        load: EntityBaseLoad,
        drop_item: ItemRef,
    ) -> Self {
        Self::with_base(
            EntityBase::from_load(load, entity_type.dimensions),
            entity_type,
            drop_item,
        )
    }

    fn with_base(base: EntityBase, entity_type: EntityTypeRef, drop_item: ItemRef) -> Self {
        Self {
            base,
            entity_type,
            entity_data: SyncMutex::new(AbstractBoatEntityData::new()),
            drop_item,
            is_raft: entity_type == &vanilla_entities::BAMBOO_RAFT
                || entity_type == &vanilla_entities::BAMBOO_CHEST_RAFT,
            has_chest: REGISTRY.items.is_in_tag(drop_item, &ItemTag::CHEST_BOATS),
            state: SyncMutex::new(BoatState::default()),
        }
    }

    /// Sets which paddles are rowing, synced to clients.
    pub fn set_paddle_state(&self, left: bool, right: bool) {
        let mut data = self.entity_data.lock();
        data.id_paddle_left.set(left);
        data.id_paddle_right.set(right);
    }

    /// Returns whether the left and right paddles are rowing.
    fn paddle_state(&self) -> [bool; 2] {
        if !self.has_controlling_passenger() {
            return [false; 2];
        }
        let data = self.entity_data.lock();
        [*data.id_paddle_left.get(), *data.id_paddle_right.get()]
    }

    fn bubble_time(&self) -> i32 {
        *self.entity_data.lock().id_bubble_time.get()
    }

    fn set_bubble_time(&self, value: i32) {
        self.entity_data.lock().id_bubble_time.set(value);
    }

    fn status(&self) -> Option<BoatStatus> {
        self.state.lock().status
    }

    const fn max_passengers(&self) -> usize {
        if self.has_chest {
            MAX_CHEST_PASSENGERS
        } else {
            MAX_PASSENGERS
        }
    }

    fn is_first_passenger_player(&self) -> bool {
        self.first_passenger()
            .is_some_and(|passenger| passenger.as_player().is_some())
    }

    /// Updates the boat's status and returns whether it has been submerged long enough to
    /// throw its passengers out.
    fn update_status(&self, world: &Arc<World>) -> bool {
        let aabb = self.bounding_box();
        let (status, water_level, land_friction) =
            if let Some(status) = underwater_status(world, aabb) {
                (status, Some(aabb.max_y()), None)
            } else {
                let surface = water_surface(world, aabb);
                if surface.is_some_and(|level| aabb.min_y() < level) {
                    (BoatStatus::InWater, surface, None)
                } else if let Some(friction) = ground_friction(world, aabb) {
                    (BoatStatus::OnLand, surface, Some(friction))
                } else {
                    (BoatStatus::InAir, surface, None)
                }
            };

        let mut state = self.state.lock();
        state.old_status = state.status;
        state.status = Some(status);
        if let Some(water_level) = water_level {
            state.water_level = water_level;
        }
        if let Some(land_friction) = land_friction {
            state.land_friction = land_friction;
        }
        if status.is_under_water() {
            state.out_of_control_ticks += 1;
        } else {
            state.out_of_control_ticks = 0;
        }
        state.out_of_control_ticks >= TICKS_TO_EJECT
    }

    /// Applies gravity, buoyancy and friction for the current status.
    fn float_boat(&self, world: &Arc<World>) {
        let (status, old_status) = {
            let state = self.state.lock();
            (state.status, state.old_status)
        };
        if old_status == Some(BoatStatus::InAir)
            && !matches!(status, Some(BoatStatus::InAir | BoatStatus::OnLand))
        {
            self.land_on_water(world);
            return;
        }

        let height = f64::from(self.base.dimensions().height);
        let mut vertical_acceleration = -self.get_gravity();
        let mut buoyancy = 0.0;
        let friction = match status {
            Some(BoatStatus::InWater) => {
                buoyancy = (self.state.lock().water_level - self.position().y) / height;
                FLOATING_FRICTION
            }
            Some(BoatStatus::UnderFlowingWater) => {
                vertical_acceleration = -FLOWING_WATER_SINK_SPEED;
                FLOATING_FRICTION
            }
            Some(BoatStatus::UnderWater) => {
                buoyancy = UNDER_WATER_BUOYANCY;
                UNDER_WATER_FRICTION
            }
            Some(BoatStatus::InAir) => FLOATING_FRICTION,
            Some(BoatStatus::OnLand) => self.state.lock().land_friction,
            None => DEFAULT_FRICTION,
        };

        let friction = f64::from(friction);
        let mut velocity = self.velocity();
        velocity.x *= friction;
        velocity.y += vertical_acceleration;
        velocity.z *= friction;
        if buoyancy > 0.0 {
            velocity.y =
                (velocity.y + buoyancy * (GRAVITY / BUOYANCY_DIVISOR)) * BUOYANCY_DAMPING;
        }
        self.set_velocity(velocity);
    }

    /// Snaps a falling boat onto the water surface it reached.
    fn land_on_water(&self, world: &Arc<World>) {
        let aabb = self.bounding_box();
        let position = self.position();
        let last_vertical_speed = self.state.lock().last_vertical_speed;
        let target_y = f64::from(
            water_level_above(world, aabb, last_vertical_speed) - self.base.dimensions().height,
        ) + WATER_LANDING_OFFSET;
        let target_box = aabb.translate(DVec3::new(0.0, target_y - position.y, 0.0));

        let is_clear = !has_collision(&WorldCollisionProvider::for_entity(world, self), target_box);
        let moved = is_clear
            && self
                .try_set_position(DVec3::new(position.x, target_y, position.z))
                .is_ok();
        if moved {
            let velocity = self.velocity();
            self.set_velocity(DVec3::new(velocity.x, 0.0, velocity.z));
        }

        let mut state = self.state.lock();
        state.water_level = aabb.max_y();
        state.status = Some(BoatStatus::InWater);
        if moved {
            state.last_vertical_speed = 0.0;
        }
    }

    fn tick_bubble_column(&self) {
        let (is_above, drags_down) = {
            let mut state = self.state.lock();
            let is_above = state.is_above_bubble_column;
            state.is_above_bubble_column = false;
            (is_above, state.bubble_column_drags_down)
        };
        if !is_above {
            if self.bubble_time() != 0 {
                self.set_bubble_time(0);
            }
            return;
        }

        let bubble_time = self.bubble_time();
        if bubble_time <= 0 {
            return;
        }
        self.set_bubble_time(bubble_time - 1);
        if bubble_time > 1 {
            return;
        }

        if drags_down {
            self.eject_passengers();
            self.broadcast_entity_event(EntityStatus::BoatSink);
        } else {
            self.broadcast_entity_event(EntityStatus::BoatLaunch);
        }
        if self.can_simulate_movement() {
            let mut velocity = self.velocity();
            if drags_down {
                velocity.y -= BUBBLE_SINK_SPEED;
            } else {
                velocity.y = BUBBLE_LAUNCH_SPEED;
            }
            self.set_velocity(velocity);
        }
    }

    fn paddle_sound(&self) -> Option<SoundEventRef> {
        match self.status()? {
            BoatStatus::InWater | BoatStatus::UnderWater | BoatStatus::UnderFlowingWater => {
                Some(&sound_events::ENTITY_BOAT_PADDLE_WATER)
            }
            BoatStatus::OnLand => Some(&sound_events::ENTITY_BOAT_PADDLE_LAND),
            BoatStatus::InAir => None,
        }
    }

    fn tick_paddles(&self, world: &World) {
        for (side, is_rowing) in self.paddle_state().into_iter().enumerate() {
            let position = {
                let mut state = self.state.lock();
                let position = state.paddle_positions[side];
                state.paddle_positions[side] = if is_rowing {
                    position + PADDLE_SPEED
                } else {
                    0.0
                };
                position
            };
            if !is_rowing
                || self.is_silent()
                || f64::from(position % TAU) > PADDLE_SOUND_TIME
                || f64::from((position + PADDLE_SPEED) % TAU) < PADDLE_SOUND_TIME
            {
                continue;
            }
            let Some(sound) = self.paddle_sound() else {
                continue;
            };

            let view = self.look_angle();
            let offset = if side == 1 {
                DVec3::new(-view.z, 0.0, view.x)
            } else {
                DVec3::new(view.z, 0.0, -view.x)
            };
            world.play_sound_at(
                sound,
                self.sound_source(),
                self.position() + offset,
                1.0,
                0.8 + 0.4 * rand::random::<f32>(),
                None,
            );
        }
    }

    /// Picks up mobs that touch the boat and pushes everything else away.
    fn tick_nearby_entities(self: &Arc<Self>, world: &World) {
        let area = self.bounding_box().inflate_xyz(
            PUSH_RANGE_HORIZONTAL,
            PUSH_RANGE_VERTICAL,
            PUSH_RANGE_HORIZONTAL,
        );
        let entities = world.get_pushable_entities(self.as_ref(), &area);
        if entities.is_empty() {
            return;
        }

        let picks_up_passengers = !self.is_first_passenger_player();
        let shared: SharedEntity = Arc::<Self>::clone(self);
        for entity in entities {
            if entity.has_passenger(self.as_ref()) {
                continue;
            }
            if picks_up_passengers
                && self.passengers().len() < self.max_passengers()
                && !entity.is_passenger()
                && entity.base().dimensions().width < self.base.dimensions().width
                && entity.is_living_entity()
                && !REGISTRY.entity_types.is_in_tag(
                    entity.entity_type(),
                    &EntityTypeTag::CANNOT_BE_PUSHED_ONTO_BOATS,
                )
            {
                entity.start_riding(&shared);
            } else {
                self.push_entity(entity.as_ref());
            }
        }
    }

    /// Body yaw of a passenger. Animals sharing a full boat sit sideways.
    fn passenger_body_yaw(&self, passenger: &dyn Entity) -> f32 {
        let yaw = self.rotation().0;
        if passenger.as_animal().is_none() || self.passengers().len() != self.max_passengers() {
            return yaw;
        }
        yaw + if passenger.id() % 2 == 0 { 90.0 } else { 270.0 }
    }

    fn clamp_passenger_rotation(&self, passenger: &dyn Entity) {
        let Some(living) = passenger.as_living_entity() else {
            return;
        };
        let body_yaw = self.passenger_body_yaw(passenger);
        living.set_y_body_rot(body_yaw);

        let (yaw, pitch) = passenger.rotation();
        if let Some(mob) = passenger.as_mob() {
            let max_head_yaw = mob.max_head_y_rot();
            let head_delta = wrap_degrees(living.y_head_rot() - body_yaw);
            passenger.set_rotation((body_yaw, pitch));
            living.set_y_head_rot(body_yaw + head_delta.clamp(-max_head_yaw, max_head_yaw));
            return;
        }

        let delta = wrap_degrees(yaw - body_yaw);
        let clamped = delta.clamp(-MAX_HEAD_ROTATION, MAX_HEAD_ROTATION);
        if clamped != delta {
            passenger.set_rotation((yaw + clamped - delta, pitch));
        }
    }
}

impl VehicleEntity for BoatEntity {
    fn hurt_time(&self) -> i32 {
        *self.entity_data.lock().vehicle_entity().id_hurt.get()
    }

    fn set_hurt_time(&self, value: i32) {
        self.entity_data
            .lock()
            .vehicle_entity_mut()
            .id_hurt
            .set(value);
    }

    fn hurt_dir(&self) -> i32 {
        *self.entity_data.lock().vehicle_entity().id_hurtdir.get()
    }

    fn set_hurt_dir(&self, value: i32) {
        self.entity_data
            .lock()
            .vehicle_entity_mut()
            .id_hurtdir
            .set(value);
    }

    fn damage(&self) -> f32 {
        *self.entity_data.lock().vehicle_entity().id_damage.get()
    }

    fn set_damage(&self, value: f32) {
        self.entity_data
            .lock()
            .vehicle_entity_mut()
            .id_damage
            .set(value);
    }

    fn vehicle_drop_item(&self) -> ItemRef {
        self.drop_item
    }
}

impl Entity for BoatEntity {
    fn base(&self) -> &EntityBase {
        &self.base
    }

    fn entity_type(&self) -> EntityTypeRef {
        self.entity_type
    }

    fn tick(self: Arc<Self>) {
        let Some(world) = self.level() else {
            return;
        };

        if self.update_status(&world) {
            self.eject_passengers();
        }
        if self.hurt_time() > 0 {
            self.set_hurt_time(self.hurt_time() - 1);
        }
        if self.damage() > 0.0 {
            self.set_damage(self.damage() - 1.0);
        }

        self.base_tick();
        if self.is_removed() {
            return;
        }

        if self.is_server_driven_movement() {
            if !self.is_first_passenger_player() {
                self.set_paddle_state(false, false);
            }
            self.float_boat(&world);
            let velocity = self.velocity();
            if Arc::clone(&self)
                .move_entity(MoverType::SelfMovement, velocity)
                .is_none()
            {
                return;
            }
        } else {
            self.set_velocity(DVec3::ZERO);
        }

        // Vanilla applies block effects twice per boat tick.
        self.apply_effects_from_blocks();
        self.apply_effects_from_blocks();
        self.tick_bubble_column();
        self.tick_paddles(&world);
        if !self.is_removed() {
            self.tick_nearby_entities(&world);
        }
    }

    fn interact(
        &self,
        player: &Player,
        _hand: InteractionHand,
        _location: DVec3,
    ) -> InteractionResult {
        if player.is_secondary_use_active()
            || self.state.lock().out_of_control_ticks >= TICKS_TO_EJECT
        {
            return InteractionResult::Pass;
        }

        let Some(boat) = self
            .level()
            .and_then(|world| world.get_entity_by_id(self.id()))
        else {
            return InteractionResult::Pass;
        };
        if player.start_riding(&boat) {
            InteractionResult::Success
        } else {
            InteractionResult::Pass
        }
    }

    fn get_default_gravity(&self) -> f64 {
        GRAVITY
    }

    fn get_air_drag(&self) -> f64 {
        1.0
    }

    fn check_fall_damage(
        self: Arc<Self>,
        vertical_movement: f64,
        on_ground: bool,
        _on_state: BlockStateId,
        _pos: BlockPos,
        world: &Arc<World>,
    ) {
        let vertical_speed = self.velocity().y;
        self.state.lock().last_vertical_speed = vertical_speed;
        if self.is_passenger() {
            return;
        }

        if on_ground {
            self.reset_fall_distance();
        } else if vertical_movement < 0.0
            && !get_fluid_state(world, self.block_position().below()).is_water()
        {
            self.base.accumulate_fall_distance(vertical_movement);
        }
    }

    fn on_above_bubble_column(&self, drag_down: bool, _pos: BlockPos) {
        {
            let mut state = self.state.lock();
            state.is_above_bubble_column = true;
            state.bubble_column_drags_down = drag_down;
        }
        if self.bubble_time() == 0 {
            self.set_bubble_time(BUBBLE_TICKS);
        }
        if !self.status().is_some_and(BoatStatus::is_under_water) && rand::random_ratio(1, 100) {
            let controller = self.controlling_passenger();
            self.game_event_with_source_entity(
                &vanilla_game_events::SPLASH,
                controller.as_deref(),
            );
        }
    }

    fn controlling_passenger(&self) -> Option<SharedEntity> {
        self.first_passenger()
            .filter(|passenger| passenger.as_player().is_some())
    }

    fn can_add_passenger(&self, _passenger: &dyn Entity) -> bool {
        self.passengers().len() < self.max_passengers() && !self.is_eye_in_water()
    }

    fn passenger_attachment_point(&self, passenger: &dyn Entity) -> DVec3 {
        let mut offset = if self.has_chest { CHEST_SEAT_OFFSET } else { 0.0 };
        if self.passengers().len() > 1 {
            offset = if self.passenger_index(passenger) == Some(0) {
                FRONT_SEAT_OFFSET
            } else {
                BACK_SEAT_OFFSET
            };
            if passenger.as_animal().is_some() {
                offset += ANIMAL_SEAT_OFFSET;
            }
        }

        let height = self.base.dimensions().height;
        let seat_height = if self.is_raft {
            height * RAFT_SEAT_HEIGHT_FACTOR
        } else {
            height / BOAT_SEAT_HEIGHT_DIVISOR
        };
        let yaw = f64::from(self.rotation().0.to_radians());
        let offset = f64::from(offset);
        DVec3::new(
            -f64::from(trig::sin(yaw)) * offset,
            f64::from(seat_height),
            f64::from(trig::cos(yaw)) * offset,
        )
    }

    fn position_rider(&self, passenger: &dyn Entity, move_behavior: RiderMove) {
        position_rider_default(self, passenger, move_behavior);
        if self.has_passenger(passenger)
            && !REGISTRY
                .entity_types
                .is_in_tag(passenger.entity_type(), &EntityTypeTag::CAN_TURN_IN_BOATS)
        {
            self.clamp_passenger_rotation(passenger);
        }
    }

    fn dismount_location_for_passenger(&self, passenger: &dyn Entity) -> Option<DVec3> {
        let world = self.level()?;
        let position = self.position();
        let top_y = self.bounding_box().max_y();
        let direction = horizontal_escape_vector(
            f64::from(self.base.dimensions().width * 2.0_f32.sqrt()),
            f64::from(passenger.base().dimensions().width),
            passenger.rotation().0,
        );
        let target = DVec3::new(position.x + direction.x, top_y, position.z + direction.z);
        let target_pos = BlockPos::from(target);
        let below_pos = target_pos.below();

        if !get_fluid_state(&world, below_pos).is_water() {
            let floors = [target_pos, below_pos].map(|pos| {
                valid_floor_height(&world, pos)
                    .map(|floor| DVec3::new(target.x, f64::from(pos.y()) + floor, target.z))
            });
            for pose in DISMOUNT_POSES {
                for location in floors.into_iter().flatten() {
                    if can_dismount_to_pose(&world, location, passenger, pose) {
                        passenger.set_pose(pose);
                        return Some(location);
                    }
                }
            }
        }

        Some(DVec3::new(position.x, top_y, position.z))
    }

    fn motion_direction(&self) -> Direction {
        self.direction_yaw().rotate_y_clockwise()
    }

    fn is_pickable(&self) -> bool {
        !self.is_removed()
    }

    fn is_pushable(&self) -> bool {
        true
    }

    fn can_be_collided_with(&self, _other: Option<&dyn Entity>) -> bool {
        true
    }

    fn can_collide_with(&self, other: &dyn Entity) -> bool {
        (other.can_be_collided_with(Some(self)) || other.is_pushable())
            && !self.is_passenger_of_same_vehicle(other)
    }

    fn push_entity(&self, entity: &dyn Entity) {
        let other_min_y = entity.bounding_box().min_y();
        let aabb = self.bounding_box();
        let is_level_with_boat = if entity.entity_type().is_abstract_boat {
            other_min_y < aabb.max_y()
        } else {
            other_min_y <= aabb.min_y()
        };
        if is_level_with_boat {
            self.default_push_entity(entity);
        }
    }

    fn movement_emission(&self) -> EntityMovementEmission {
        EntityMovementEmission::Events
    }

    fn blocks_building(&self) -> bool {
        true
    }

    fn dimension_changing_delay(&self) -> i32 {
        VEHICLE_DIMENSION_CHANGING_DELAY
    }

    fn get_relative_portal_position(&self, axis: Axis, area: FoundRectangle) -> DVec3 {
        minecart_relative_portal_position(self, axis, area)
    }

    fn hurt(&self, world: &World, source: &DamageSource, amount: f32) -> bool {
        self.vehicle_hurt(world, source, amount)
    }

    fn ignore_explosion(&self, explosion: &dyn Explosion) -> bool {
        vehicle_ignores_explosion(explosion)
    }

    fn synced_data(&self) -> Option<&dyn EntitySyncedData> {
        Some(&self.entity_data)
    }
}

/// Block columns touched by `aabb`.
fn columns(aabb: WorldAabb) -> impl Iterator<Item = (i32, i32)> {
    let xs = aabb.min_x().floor() as i32..aabb.max_x().ceil() as i32;
    let zs = aabb.min_z().floor() as i32..aabb.max_z().ceil() as i32;
    xs.flat_map(move |x| zs.clone().map(move |z| (x, z)))
}

/// Returns the absolute height of the water surface inside a block, and whether it is a source.
fn water_height(world: &Arc<World>, pos: BlockPos) -> Option<(f32, bool)> {
    let fluid_state = get_fluid_state(world, pos);
    fluid_state.is_water().then(|| {
        (
            pos.y() as f32 + get_height(world, pos, fluid_state),
            fluid_state.is_source(),
        )
    })
}

fn underwater_status(world: &Arc<World>, aabb: WorldAabb) -> Option<BoatStatus> {
    let top = aabb.max_y() + CONTACT_EPSILON;
    let mut status = None;
    for (x, z) in columns(aabb) {
        for y in aabb.max_y().floor() as i32..top.ceil() as i32 {
            let Some((height, is_source)) = water_height(world, BlockPos::new(x, y, z)) else {
                continue;
            };
            if top >= f64::from(height) {
                continue;
            }
            if !is_source {
                return Some(BoatStatus::UnderFlowingWater);
            }
            status = Some(BoatStatus::UnderWater);
        }
    }
    status
}

/// Returns the highest water surface in the blocks at the boat's bottom.
fn water_surface(world: &Arc<World>, aabb: WorldAabb) -> Option<f64> {
    let min_y = aabb.min_y().floor() as i32;
    let max_y = (aabb.min_y() + CONTACT_EPSILON).ceil() as i32;
    columns(aabb)
        .flat_map(|(x, z)| (min_y..max_y).map(move |y| BlockPos::new(x, y, z)))
        .filter_map(|pos| water_height(world, pos))
        .map(|(height, _)| f64::from(height))
        .reduce(f64::max)
}

/// Returns the first height at or above the boat's top that is not fully covered by water.
fn water_level_above(world: &Arc<World>, aabb: WorldAabb, last_vertical_speed: f64) -> f32 {
    let min_y = aabb.max_y().floor() as i32;
    let max_y = (aabb.max_y() - last_vertical_speed).ceil() as i32;
    for y in min_y..max_y {
        let fill = columns(aabb)
            .filter_map(|(x, z)| water_height(world, BlockPos::new(x, y, z)))
            .map(|(height, _)| height - y as f32)
            .fold(0.0, f32::max);
        if fill < 1.0 {
            return y as f32 + fill;
        }
    }
    (max_y + 1) as f32
}

/// Averages the friction of the blocks the boat rests on.
fn ground_friction(world: &Arc<World>, aabb: WorldAabb) -> Option<f32> {
    let contact = WorldAabb::new(
        aabb.min_x(),
        aabb.min_y() - CONTACT_EPSILON,
        aabb.min_z(),
        aabb.max_x(),
        aabb.min_y(),
        aabb.max_z(),
    );
    let min = BlockPos::from(contact.min_corner());
    let (max_x, max_y, max_z) = (
        contact.max_x().ceil() as i32,
        contact.max_y().ceil() as i32,
        contact.max_z().ceil() as i32,
    );

    let mut friction = 0.0;
    let mut count = 0_u16;
    // Taller shapes such as fences reach the boat from one block further down.
    for y in min.y() - 1..max_y {
        for x in min.x()..max_x {
            for z in min.z()..max_z {
                let pos = BlockPos::new(x, y, z);
                let state = world.get_block_state(pos);
                let block = state.get_block();
                if block == &vanilla_blocks::LILY_PAD {
                    continue;
                }
                let is_touching = state
                    .get_collision_shape_at(pos)
                    .iter()
                    .any(|shape| shape.at_block(pos).intersects(contact));
                if is_touching {
                    friction += block.config.friction;
                    count += 1;
                }
            }
        }
    }
    (count > 0 && friction > 0.0).then(|| friction / f32::from(count))
}
