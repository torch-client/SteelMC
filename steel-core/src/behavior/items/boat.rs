use std::sync::Arc;

use steel_macros::item_behavior;
use steel_registry::entity_type::EntityTypeRef;
use steel_registry::stat::vanilla_stat_types;
use steel_registry::vanilla_game_events;

use crate::behavior::item_utils::get_player_pov_hit_result;
use crate::behavior::{InteractionResult, ItemBehavior, UseItemContext};
use crate::entity::{Entity as _, apply_item_stack_components, create_entity_instance};
use crate::physics::{WorldCollisionProvider, has_collision};
use crate::world::ClipFluid;
use crate::world::game_event::GameEventContext;

/// Reach of the check for entities in front of the player.
const PICK_RANGE: f64 = 5.0;

/// Item behavior for boats and rafts, including the chest variants.
#[item_behavior(class = "BoatItem")]
pub struct BoatItem {
    #[json_arg(vanilla_entities, json = "entity_type")]
    entity_type: EntityTypeRef,
}

impl BoatItem {
    /// Creates a boat item behavior.
    #[must_use]
    pub const fn new(entity_type: EntityTypeRef) -> Self {
        Self { entity_type }
    }
}

impl ItemBehavior for BoatItem {
    fn use_item(&self, context: &mut UseItemContext) -> InteractionResult {
        let world = context.world;
        let player = context.player;
        let hit = get_player_pov_hit_result(world, player, ClipFluid::Any);
        if hit.miss {
            return InteractionResult::Pass;
        }

        let (eye_position, _) = player.get_ray_endpoints();
        let search_area = player
            .bounding_box()
            .expand_towards(player.look_angle() * PICK_RANGE)
            .inflate(1.0);
        let is_inside_entity = !world
            .get_entities_in_aabb_matching(&search_area, |entity| {
                entity.id() != player.id()
                    && !entity.is_spectator()
                    && entity.is_pickable()
                    && entity.bounding_box().contains(eye_position)
            })
            .is_empty();
        if is_inside_entity {
            return InteractionResult::Pass;
        }

        let boat = match create_entity_instance(world, self.entity_type, hit.location) {
            Ok(boat) => boat,
            Err(error) => {
                log::warn!("Failed to create boat {}: {error:?}", self.entity_type.key);
                return InteractionResult::Fail;
            }
        };
        boat.set_rotation((player.rotation().0, 0.0));
        boat.set_old_position_to_current();
        boat.base().set_old_rotation_to_current();
        let stack = context
            .inv
            .with_item(|item| item.copy_with_count(item.count()));
        if let Err(error) = apply_item_stack_components(&boat, &stack, player.is_operator()) {
            log::warn!(
                "Failed to apply item data to boat {}: {error:?}",
                self.entity_type.key
            );
            return InteractionResult::Fail;
        }

        let collision_world = WorldCollisionProvider::for_entity(world, boat.as_ref());
        if has_collision(&collision_world, boat.bounding_box()) {
            return InteractionResult::Fail;
        }
        if let Err(error) = world.try_add_entity(Arc::clone(&boat)) {
            log::warn!("Failed to add boat {}: {error}", self.entity_type.key);
            return InteractionResult::Fail;
        }

        world.game_event_at(
            &vanilla_game_events::ENTITY_PLACE,
            hit.location,
            &GameEventContext::new(Some(player.as_ref()), None),
        );
        let has_infinite_materials = player.has_infinite_materials();
        context
            .inv
            .with_item(|item| item.consume_one(has_infinite_materials));
        player.award_stat(&vanilla_stat_types::ITEM_USED, stack.item());

        InteractionResult::Success
    }
}
