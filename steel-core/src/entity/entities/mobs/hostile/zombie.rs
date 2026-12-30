use std::iter::empty;
use std::sync::{Arc, Weak};

use glam::DVec3;
use simdnbt::borrow::NbtCompound as BorrowedNbtCompoundView;
use simdnbt::owned::NbtCompound;
use steel_macros::entity_behavior;
use steel_protocol::packets::game::SoundSource;
use steel_registry::entity_type::{
    EntityAttachmentPoint, EntityAttachments, EntityDimensions, EntityTypeRef,
};
use steel_registry::equipment::EquipmentSlot;
use steel_registry::item_stack::ItemStack;
use steel_registry::sound_event::SoundEventRef;
use steel_registry::vanilla_entity_data::ZombieEntityData;
use steel_registry::vanilla_game_rules::{SPAWN_MOBS, SPAWN_MONSTERS};
use steel_registry::vanilla_item_tags::ItemTag;
use steel_registry::{sound_events, vanilla_attributes, vanilla_entities, vanilla_items};
use steel_utils::locks::SyncMutex;
use steel_utils::nbt::NbtValueInput as _;
use steel_utils::types::Difficulty;
use steel_utils::{
    BlockPos, BlockStateId, Downcast as _, DowncastType, DowncastTypeKey, Identifier,
};

use crate::entity::ai::goal::{
    BreakDoorGoal, HurtByTargetGoal, LookAtPlayerGoal, NearestAttackableTargetGoal,
    RandomLookAroundGoal, RemoveTurtleEggGoal, WaterAvoidingRandomStrollGoal, ZombieAttackGoal,
};
use crate::entity::attribute::{AttributeModifier, AttributeModifierOperation};
use crate::entity::damage::DamageSource;
use crate::entity::entities::ChickenEntity;
use crate::entity::mob::{do_hurt_target_default, populate_default_equipment_slots_default};
use crate::entity::{
    DefaultEntityPush, ENTITIES, Entity, EntityBase, EntityBaseLoad, EntityPose, EntitySpawnReason,
    EntitySyncedData, LivingEntity, LivingEntityBase, LivingEntitySyncedData, Mob, MobBase,
    Monster, PathfinderMob, SharedEntity, SpawnGroupData, SpawnPlacements, SpawnRule,
    ZombieGroupData, aabb_contains_any_liquid, finalize_mob_spawn, start_riding_entities,
    sync_dirty_mob_effects,
};
use crate::physics::{MoveResult, WorldCollisionProvider, has_collision};
use crate::world::{DifficultyInstance, World};

const DEFAULT_STEP_HEIGHT: f32 = 0.6;
const XP_REWARD: i32 = 5;
const BABY_XP_MULTIPLIER: f64 = 2.5;
const TURTLE_EGG_SEARCH_RANGE: i32 = 3;
const TURTLE_TARGET_INTERVAL: i32 = 10;

const BABY_SPAWN_CHANCE: f32 = 0.05;
const JOCKEY_CHANCE: f64 = 0.05;
const PICK_UP_LOOT_CHANCE: f32 = 0.55;
const BREAK_DOORS_CHANCE: f32 = 0.1;
const LEADER_CHANCE: f32 = 0.05;
const WEAPON_CHANCE_HARD: f32 = 0.05;
const WEAPON_CHANCE: f32 = 0.01;
const FIRE_SPREAD_CHANCE: f32 = 0.3;
const TICKS_PER_SECOND: i32 = 20;

const REINFORCEMENT_ATTEMPTS: usize = 50;
const REINFORCEMENT_MIN_DISTANCE: i32 = 7;
const REINFORCEMENT_MAX_DISTANCE: i32 = 40;
const REINFORCEMENT_PLAYER_DISTANCE: f64 = 7.0;
const REINFORCEMENT_CALLER_CHARGE: f64 = -0.05;
const REINFORCEMENT_CALLEE_CHARGE: f64 = -0.05_f32 as f64;
const REINFORCEMENT_CHANCE_SCALE: f64 = 0.1_f32 as f64;
const KNOCKBACK_RESISTANCE_BONUS_SCALE: f64 = 0.05_f32 as f64;

const BABY_SPEED_BONUS: f64 = 0.5;
const BABY_SPEED_ID: Identifier = Identifier::vanilla_static("baby");
const RANDOM_SPAWN_BONUS_ID: Identifier = Identifier::vanilla_static("random_spawn_bonus");
const ZOMBIE_RANDOM_SPAWN_BONUS_ID: Identifier =
    Identifier::vanilla_static("zombie_random_spawn_bonus");
const LEADER_ZOMBIE_BONUS_ID: Identifier = Identifier::vanilla_static("leader_zombie_bonus");
const REINFORCEMENT_CALLER_CHARGE_ID: Identifier =
    Identifier::vanilla_static("reinforcement_caller_charge");
const REINFORCEMENT_CALLEE_CHARGE_ID: Identifier =
    Identifier::vanilla_static("reinforcement_callee_charge");

const BABY_DIMENSIONS: EntityDimensions = EntityDimensions::new_with_attachments(
    0.49,
    0.98,
    0.775,
    EntityAttachments::new(&[], &[EntityAttachmentPoint::new(0.0, 0.1875, 0.0)], &[], &[]),
);

/// Returns one reinforcement offset: 7 to 40 blocks in either direction, or none.
fn reinforcement_offset() -> i32 {
    rand::random_range(REINFORCEMENT_MIN_DISTANCE..=REINFORCEMENT_MAX_DISTANCE)
        * rand::random_range(-1..=1)
}

/// A zombie.
#[entity_behavior(class = "Zombie", spawn_rule)]
pub struct ZombieEntity {
    base: EntityBase,
    entity_type: EntityTypeRef,
    living_base: LivingEntityBase,
    mob_base: MobBase,
    entity_data: SyncMutex<ZombieEntityData>,
    can_break_doors: SyncMutex<bool>,
}

// SAFETY: The owner-scoped type key uniquely identifies ZombieEntity.
unsafe impl DowncastType for ZombieEntity {
    const TYPE_KEY: DowncastTypeKey = DowncastTypeKey::new("steel:entity/zombie");
}

// TODO: turn into a drowned under water, and turn killed villagers into zombie villagers, once
// those entities exist.
impl ZombieEntity {
    pub(crate) const SPAWN_RULE: SpawnRule = Self::check_dark_spawn_rules;

    /// Creates a new zombie entity instance.
    #[must_use]
    pub fn new(entity_type: EntityTypeRef, id: i32, position: DVec3, world: Weak<World>) -> Self {
        Self::new_with_base(
            EntityBase::new(id, position, entity_type.dimensions, world),
            entity_type,
        )
    }

    /// Loads a saved zombie entity.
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
        let mut entity_data = ZombieEntityData::new();
        living_base.initialize_synced_data(&mut entity_data);

        // TODO: add the spear and village-walking goals once they exist.
        {
            let mut goal_selector = mob_base.goal_selector().lock();
            goal_selector.add_goal(1, BreakDoorGoal::new());
            goal_selector.add_goal(3, ZombieAttackGoal::new(1.0, false));
            goal_selector.add_goal(4, RemoveTurtleEggGoal::new(1.0, TURTLE_EGG_SEARCH_RANGE));
            goal_selector.add_goal(7, WaterAvoidingRandomStrollGoal::new(1.0));
            goal_selector.add_goal(8, LookAtPlayerGoal::new(8.0));
            goal_selector.add_goal(8, RandomLookAroundGoal::new());
        }

        {
            let mut target_selector = mob_base.target_selector().lock();
            target_selector.add_goal(1, HurtByTargetGoal::new().set_alert_others(empty()));
            target_selector.add_goal(
                2,
                NearestAttackableTargetGoal::new_for_players(true, |_, _| true),
            );
            target_selector.add_goal(
                3,
                NearestAttackableTargetGoal::new(false, |target, _| {
                    let entity_type = target.entity_type();
                    entity_type == &vanilla_entities::VILLAGER
                        || entity_type == &vanilla_entities::WANDERING_TRADER
                }),
            );
            target_selector.add_goal(
                3,
                NearestAttackableTargetGoal::new(true, |target, _| {
                    target.entity_type() == &vanilla_entities::IRON_GOLEM
                }),
            );
            target_selector.add_goal(
                5,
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
            can_break_doors: SyncMutex::new(false),
        }
    }

    /// Returns whether this zombie breaks wooden doors on hard difficulty.
    #[must_use]
    pub fn can_break_doors(&self) -> bool {
        *self.can_break_doors.lock()
    }

    /// Sets whether this zombie breaks wooden doors on hard difficulty.
    pub fn set_can_break_doors(&self, can_break_doors: bool) {
        *self.can_break_doors.lock() = can_break_doors;
        self.mob_base
            .navigation()
            .lock()
            .set_can_open_doors(can_break_doors);
    }

    /// Calls another zombie to fight `target`.
    fn spawn_reinforcement(&self, world: &Arc<World>, target: &SharedEntity) {
        let origin = self.block_position();
        for _ in 0..REINFORCEMENT_ATTEMPTS {
            let pos = BlockPos::new(
                origin.x() + reinforcement_offset(),
                origin.y() + reinforcement_offset(),
                origin.z() + reinforcement_offset(),
            );
            if !SpawnPlacements::is_spawn_position_ok(self.entity_type, world, pos)
                || !SpawnPlacements::check_spawn_rules(
                    self.entity_type,
                    world,
                    world.difficulty(),
                    EntitySpawnReason::Reinforcement,
                    pos,
                    &mut rand::rng(),
                )
            {
                continue;
            }

            let position = DVec3::new(f64::from(pos.x()), f64::from(pos.y()), f64::from(pos.z()));
            if world
                .nearest_player(position, REINFORCEMENT_PLAYER_DISTANCE, |player| {
                    !player.is_spectator() && !player.is_dead_or_dying()
                })
                .is_some()
            {
                continue;
            }
            let Some(entity) =
                ENTITIES.create(self.entity_type, position, Arc::downgrade(world))
            else {
                return;
            };
            let Some(reinforcement) = entity.as_mob() else {
                return;
            };
            let aabb = entity.bounding_box();
            if !reinforcement.is_unobstructed(world)
                || has_collision(&WorldCollisionProvider::new(world), aabb)
                || aabb_contains_any_liquid(world, aabb)
            {
                continue;
            }

            reinforcement.set_target(Some(target));
            let difficulty = world.get_current_difficulty_at(entity.block_position());
            finalize_mob_spawn(
                &entity,
                world,
                difficulty,
                EntitySpawnReason::Reinforcement,
                None,
            );
            if let Err(error) = world.try_add_fresh_entity_with_passengers(Arc::clone(&entity)) {
                log::debug!("failed to add zombie reinforcement: {error}");
                return;
            }
            self.charge_for_reinforcement();
            reinforcement.attributes().lock().add_modifier(
                vanilla_attributes::SPAWN_REINFORCEMENTS,
                AttributeModifier {
                    id: REINFORCEMENT_CALLEE_CHARGE_ID,
                    amount: REINFORCEMENT_CALLEE_CHARGE,
                    operation: AttributeModifierOperation::AddValue,
                },
                true,
            );
            return;
        }
    }

    /// Lowers the caller's own chance each time it gets help.
    fn charge_for_reinforcement(&self) {
        let mut attributes = self.attributes().lock();
        let charged = attributes
            .get_instance(vanilla_attributes::SPAWN_REINFORCEMENTS)
            .and_then(|instance| instance.modifier_amount(&REINFORCEMENT_CALLER_CHARGE_ID))
            .unwrap_or(0.0);
        attributes.set_modifier(
            vanilla_attributes::SPAWN_REINFORCEMENTS,
            AttributeModifier {
                id: REINFORCEMENT_CALLER_CHARGE_ID,
                amount: charged + REINFORCEMENT_CALLER_CHARGE,
                operation: AttributeModifierOperation::AddValue,
            },
            true,
        );
    }

    fn randomize_attributes(&self, difficulty_modifier: f32, spawn_reason: EntitySpawnReason) {
        let is_leader = rand::random::<f32>() < difficulty_modifier * LEADER_CHANCE;
        {
            let mut attributes = self.attributes().lock();
            attributes.set_base_value(
                vanilla_attributes::SPAWN_REINFORCEMENTS,
                rand::random::<f64>() * REINFORCEMENT_CHANCE_SCALE,
            );
            attributes.set_modifier(
                vanilla_attributes::KNOCKBACK_RESISTANCE,
                AttributeModifier {
                    id: RANDOM_SPAWN_BONUS_ID,
                    amount: rand::random::<f64>() * KNOCKBACK_RESISTANCE_BONUS_SCALE,
                    operation: AttributeModifierOperation::AddValue,
                },
                true,
            );
            let follow_range_bonus = rand::random::<f64>() * 1.5 * f64::from(difficulty_modifier);
            if follow_range_bonus > 1.0 {
                attributes.set_modifier(
                    vanilla_attributes::FOLLOW_RANGE,
                    AttributeModifier {
                        id: ZOMBIE_RANDOM_SPAWN_BONUS_ID,
                        amount: follow_range_bonus,
                        operation: AttributeModifierOperation::AddMultipliedTotal,
                    },
                    true,
                );
            }
            if is_leader {
                attributes.set_modifier(
                    vanilla_attributes::SPAWN_REINFORCEMENTS,
                    AttributeModifier {
                        id: LEADER_ZOMBIE_BONUS_ID,
                        amount: rand::random::<f64>() * 0.25 + 0.5,
                        operation: AttributeModifierOperation::AddValue,
                    },
                    true,
                );
                attributes.set_modifier(
                    vanilla_attributes::MAX_HEALTH,
                    AttributeModifier {
                        id: LEADER_ZOMBIE_BONUS_ID,
                        amount: rand::random::<f64>() * 3.0 + 1.0,
                        operation: AttributeModifierOperation::AddMultipliedTotal,
                    },
                    true,
                );
            }
        }

        if is_leader {
            if !matches!(
                spawn_reason,
                EntitySpawnReason::Conversion
                    | EntitySpawnReason::Load
                    | EntitySpawnReason::DimensionTravel
            ) {
                self.set_health(self.get_max_health());
            }
            self.set_can_break_doors(true);
        }
    }
}

impl Entity for ZombieEntity {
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
        self.play_sound(&sound_events::ENTITY_ZOMBIE_STEP, 0.15, 1.0);
    }

    fn dimensions_for_pose(&self, _pose: EntityPose) -> EntityDimensions {
        let dimensions = if self.is_baby() {
            BABY_DIMENSIONS
        } else {
            self.entity_type.dimensions
        };
        dimensions.scale(LivingEntity::get_scale(self))
    }

    fn save_additional(&self, nbt: &mut NbtCompound) {
        self.save_mob(nbt);
        nbt.insert("IsBaby", i8::from(self.is_baby()));
        nbt.insert("CanBreakDoors", i8::from(self.can_break_doors()));
    }

    fn load_additional(&self, nbt: BorrowedNbtCompoundView<'_, '_>) {
        self.load_mob(nbt);
        self.set_baby(nbt.byte_value("IsBaby").is_some_and(|value| value != 0));
        self.set_can_break_doors(
            nbt.byte_value("CanBreakDoors")
                .is_some_and(|value| value != 0),
        );
    }
}

impl LivingEntity for ZombieEntity {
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
        Some(&sound_events::ENTITY_ZOMBIE_HURT)
    }

    fn death_sound(&self) -> Option<SoundEventRef> {
        Some(&sound_events::ENTITY_ZOMBIE_DEATH)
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

    fn is_baby(&self) -> bool {
        *self.entity_data.lock().baby.get()
    }

    fn base_experience_reward(&self) -> i32 {
        if self.is_baby() {
            let reward = f64::from(self.xp_reward()) * BABY_XP_MULTIPLIER;
            self.mob_base.set_xp_reward(reward as i32);
        }
        self.base_experience_reward_mob()
    }

    fn hurt_server(&self, world: &World, source: &DamageSource, amount: f32) -> bool {
        if !self.default_hurt_server(world, source, amount) {
            return false;
        }

        let target = self.target().or_else(|| {
            source
                .causing_entity()
                .filter(|entity| entity.as_living_entity().is_some())
                .cloned()
        });
        let chance = self
            .attributes()
            .lock()
            .get_value(vanilla_attributes::SPAWN_REINFORCEMENTS)
            .unwrap_or(0.0);
        if let Some(target) = target
            && world.difficulty() == Difficulty::Hard
            && f64::from(rand::random::<f32>()) < chance
            && world.get_game_rule(&SPAWN_MOBS)
            && world.get_game_rule(&SPAWN_MONSTERS)
            && let Some(world) = self.level()
        {
            self.spawn_reinforcement(&world, &target);
        }
        true
    }
}

impl Mob for ZombieEntity {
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
        Some(&sound_events::ENTITY_ZOMBIE_AMBIENT)
    }

    fn set_baby(&self, baby: bool) {
        self.entity_data.lock().baby.set(baby);
        {
            let mut attributes = self.attributes().lock();
            attributes.remove_modifier(vanilla_attributes::MOVEMENT_SPEED, &BABY_SPEED_ID);
            if baby {
                attributes.add_modifier(
                    vanilla_attributes::MOVEMENT_SPEED,
                    AttributeModifier {
                        id: BABY_SPEED_ID,
                        amount: BABY_SPEED_BONUS,
                        operation: AttributeModifierOperation::AddMultipliedBase,
                    },
                    false,
                );
            }
        }
        self.refresh_dimensions();
    }

    fn can_hold_item(&self, item_stack: &ItemStack) -> bool {
        !(item_stack.item().has_tag(&ItemTag::EGGS) && self.is_baby() && self.is_passenger())
    }

    fn wants_to_pick_up(&self, item_stack: &ItemStack) -> bool {
        !item_stack.is(&vanilla_items::GLOW_INK_SAC) && self.can_hold_item(item_stack)
    }

    fn do_hurt_target(&self, entity: &SharedEntity, world: &World, target: &SharedEntity) -> bool {
        if !do_hurt_target_default(self, entity, world, target) {
            return false;
        }

        let difficulty = world
            .get_current_difficulty_at(self.block_position())
            .effective_difficulty();
        let is_unarmed = self
            .living_base
            .equipment()
            .lock()
            .get_ref(EquipmentSlot::MainHand)
            .is_empty();
        if is_unarmed
            && self.is_on_fire()
            && rand::random::<f32>() < difficulty * FIRE_SPREAD_CHANCE
        {
            target.ignite_for_ticks(2 * difficulty as i32 * TICKS_PER_SECOND);
        }
        true
    }

    fn populate_default_equipment_slots(&self, difficulty: DifficultyInstance) {
        populate_default_equipment_slots_default(self, difficulty);
        let weapon_chance = if difficulty.difficulty() == Difficulty::Hard {
            WEAPON_CHANCE_HARD
        } else {
            WEAPON_CHANCE
        };
        if rand::random::<f32>() >= weapon_chance {
            return;
        }
        let weapon = match rand::random_range(0..6) {
            0 => &vanilla_items::IRON_SWORD,
            1 => &vanilla_items::IRON_SPEAR,
            _ => &vanilla_items::IRON_SHOVEL,
        };
        self.set_spawn_equipment(EquipmentSlot::MainHand, ItemStack::new(weapon));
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
                SpawnGroupData::Zombie(ZombieGroupData {
                    is_baby: rand::random::<f32>() < BABY_SPAWN_CHANCE,
                    can_spawn_jockey: true,
                })
            });
        let difficulty_modifier = difficulty.special_multiplier();
        let is_conversion = spawn_reason == EntitySpawnReason::Conversion;
        if !is_conversion {
            self.set_can_pick_up_loot(
                rand::random::<f32>() < PICK_UP_LOOT_CHANCE * difficulty_modifier,
            );
        }

        if let SpawnGroupData::Zombie(zombie_data) = group_data {
            if zombie_data.is_baby {
                self.set_baby(true);
            }
            self.set_can_break_doors(
                rand::random::<f32>() < difficulty_modifier * BREAK_DOORS_CHANCE,
            );
            if !is_conversion {
                self.populate_default_equipment_slots(difficulty);
                self.populate_default_equipment_enchantments(difficulty);
            }
        }
        self.equip_halloween_pumpkin();
        self.randomize_attributes(difficulty_modifier, spawn_reason);
        Some(group_data)
    }

    fn set_up_spawn_riding(
        &self,
        entity: &SharedEntity,
        world: &Arc<World>,
        difficulty: DifficultyInstance,
        group_data: Option<SpawnGroupData>,
    ) {
        let Some(SpawnGroupData::Zombie(ZombieGroupData {
            is_baby: true,
            can_spawn_jockey: true,
        })) = group_data
        else {
            return;
        };

        if f64::from(rand::random::<f32>()) < JOCKEY_CHANCE {
            let search_box = self.bounding_box().inflate_xyz(5.0, 3.0, 5.0);
            let chickens = world.get_entities_in_aabb_matching(&search_box, |candidate| {
                candidate.downcast_ref::<ChickenEntity>().is_some()
                    && candidate.is_alive()
                    && !candidate.is_vehicle()
            });
            if let Some(vehicle) = chickens.first() {
                if let Some(chicken) = vehicle.downcast_ref::<ChickenEntity>() {
                    chicken.set_chicken_jockey(true);
                }
                start_riding_entities(entity, vehicle);
            }
        } else if f64::from(rand::random::<f32>()) < JOCKEY_CHANCE {
            let Some(vehicle) = ENTITIES.create(
                &vanilla_entities::CHICKEN,
                self.position(),
                Arc::downgrade(world),
            ) else {
                return;
            };
            vehicle.snap_to(self.position(), self.rotation().0, 0.0);
            finalize_mob_spawn(&vehicle, world, difficulty, EntitySpawnReason::Jockey, None);
            if let Some(chicken) = vehicle.downcast_ref::<ChickenEntity>() {
                chicken.set_chicken_jockey(true);
            }
            start_riding_entities(entity, &vehicle);
            // Only passengers are added along with this zombie, so its mount goes in by itself.
            if let Err(error) = world.try_add_entity(vehicle) {
                log::debug!("failed to add chicken for a zombie jockey: {error}");
                entity.stop_riding();
            }
        }
    }
}

impl PathfinderMob for ZombieEntity {}

impl DefaultEntityPush for ZombieEntity {}

impl Monster for ZombieEntity {}

#[cfg(test)]
mod tests {
    use std::sync::Weak;

    use glam::DVec3;
    use steel_registry::{init_vanilla_registry, vanilla_attributes, vanilla_entities};

    use super::{BABY_DIMENSIONS, ZombieEntity};
    use crate::entity::{Entity, LivingEntity, Mob};

    #[test]
    fn baby_zombie_is_small_and_fast() {
        init_vanilla_registry();
        let zombie = ZombieEntity::new(&vanilla_entities::ZOMBIE, 1, DVec3::ZERO, Weak::new());
        let speed = || {
            zombie
                .attributes()
                .lock()
                .required_value(vanilla_attributes::MOVEMENT_SPEED)
        };
        let adult_speed = speed();
        let adult_dimensions = zombie.base().dimensions();

        zombie.set_baby(true);
        assert_eq!(zombie.base().dimensions(), BABY_DIMENSIONS);
        assert!((speed() - adult_speed * 1.5).abs() < 1.0e-9);

        zombie.set_baby(false);
        assert_eq!(zombie.base().dimensions(), adult_dimensions);
        assert!((speed() - adult_speed).abs() < 1.0e-9);
    }
}
