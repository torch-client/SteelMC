//! Vanilla crafter placement.
//!
//! Only `getStateForPlacement` is ported. Without it the crafter fell back to
//! the default behavior and was always placed as `north_up`, so a client that
//! predicts the vanilla orientation saw the block turn once the server's
//! state arrived.

use steel_macros::block_behavior;
use steel_registry::blocks::BlockRef;
use steel_registry::blocks::block_state_ext::BlockStateExt as _;
use steel_registry::blocks::properties::{
    BlockStateProperties, BoolProperty, Direction, EnumProperty, FrontAndTop,
};
use steel_utils::BlockStateId;

use crate::behavior::{BlockBehavior, BlockPlaceContext};
use crate::world::SignalGetter as _;

const ORIENTATION: &EnumProperty<FrontAndTop> = &BlockStateProperties::ORIENTATION;
const TRIGGERED: &BoolProperty = &BlockStateProperties::TRIGGERED;

/// Vanilla `CrafterBlock`.
#[block_behavior]
pub struct CrafterBlock {
    block: BlockRef,
}

impl CrafterBlock {
    /// Creates crafter behavior for `block`.
    #[must_use]
    pub const fn new(block: BlockRef) -> Self {
        Self { block }
    }
}

/// `FrontAndTop.fromFrontAndTop(front, top)` for the pairs a crafter can be
/// placed with: a vertical front takes a horizontal top, and a horizontal
/// front always takes `UP`.
fn front_and_top(front: Direction, top: Direction) -> FrontAndTop {
    match (front, top) {
        (Direction::Down, Direction::North) => FrontAndTop::DownNorth,
        (Direction::Down, Direction::South) => FrontAndTop::DownSouth,
        (Direction::Down, Direction::West) => FrontAndTop::DownWest,
        (Direction::Down, _) => FrontAndTop::DownEast,
        (Direction::Up, Direction::North) => FrontAndTop::UpNorth,
        (Direction::Up, Direction::South) => FrontAndTop::UpSouth,
        (Direction::Up, Direction::West) => FrontAndTop::UpWest,
        (Direction::Up, _) => FrontAndTop::UpEast,
        (Direction::North, _) => FrontAndTop::NorthUp,
        (Direction::South, _) => FrontAndTop::SouthUp,
        (Direction::West, _) => FrontAndTop::WestUp,
        (Direction::East, _) => FrontAndTop::EastUp,
    }
}

impl BlockBehavior for CrafterBlock {
    fn get_state_for_placement(&self, context: &BlockPlaceContext<'_>) -> Option<BlockStateId> {
        // The front faces the player: the opposite of where they look.
        let front = context.get_nearest_looking_direction().opposite();
        let top = match front {
            Direction::Down => context.horizontal_direction().opposite(),
            Direction::Up => context.horizontal_direction(),
            _ => Direction::Up,
        };
        Some(
            self.block
                .default_state()
                .set_value(ORIENTATION, front_and_top(front, top))
                .set_value(
                    TRIGGERED,
                    context.world.has_neighbor_signal(context.place_pos()),
                ),
        )
    }
}
