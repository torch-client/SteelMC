use steel_macros::{ReadFrom, ServerPacket};

/// Serverbound paddle state of the boat the player controls.
#[derive(ReadFrom, Clone, Debug, ServerPacket)]
pub struct SPaddleBoat {
    pub left: bool,
    pub right: bool,
}
