//! Rules a copper chest adds to the shared chest behavior.
// TODO: Provide copper block conversion with connected half and oxidation normalization

use steel_registry::{
    blocks::{BlockRef, block_state_ext::BlockStateExt as _, properties::ChestType},
    vanilla_block_tags::BlockTag,
};
use steel_utils::{BlockPos, BlockStateId, Direction};

use super::{ChestBlock, TYPE};
use crate::{
    behavior::{waxables::get_normal_from_waxed_variant, weathering::get_weather_state},
    world::LevelReader,
};

pub(super) fn is_copper_chest(block: BlockRef) -> bool {
    block.has_tag(&BlockTag::COPPER_CHESTS)
}

/// Vanilla `getLeastOxidizedChestOfConnectedBlocks`: a new half takes the less
/// oxidized block of the pair, unwaxed when only one of them is waxed.
pub(super) fn least_oxidized_of_pair(
    state: BlockStateId,
    world: &dyn LevelReader,
    pos: BlockPos,
) -> BlockStateId {
    if state.get_value(TYPE) == ChestType::Single {
        return state;
    }
    let partner = world.get_block_state(pos.relative(ChestBlock::connected_direction(state)));
    if !is_copper_chest(partner.get_block()) {
        return state;
    }
    let (own, other) = (state.get_block(), partner.get_block());
    let (own_unwaxed, other_unwaxed) = (unwaxed(own), unwaxed(other));
    let keep_wax = (own_unwaxed == own) == (other_unwaxed == other);
    let block = if get_weather_state(own_unwaxed) <= get_weather_state(other_unwaxed) {
        if keep_wax { own } else { own_unwaxed }
    } else if keep_wax {
        other
    } else {
        other_unwaxed
    };
    block.default_state().with_properties_of(state)
}

/// The half of a pair whose partner weathered, or was scraped or waxed, turns
/// into the partner's block.
pub(super) fn matching_partner(
    state: BlockStateId,
    direction: Direction,
    neighbor: BlockStateId,
) -> BlockStateId {
    if is_copper_chest(neighbor.get_block())
        && state.get_value(TYPE) != ChestType::Single
        && ChestBlock::connected_direction(state) == direction
    {
        neighbor.with_properties_of(state)
    } else {
        state
    }
}

fn unwaxed(block: BlockRef) -> BlockRef {
    get_normal_from_waxed_variant(block).unwrap_or(block)
}
