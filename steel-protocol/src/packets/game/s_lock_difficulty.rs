use steel_macros::{ReadFrom, ServerPacket};

/// Serverbound packet sent when the client locks the difficulty in the world options screen.
#[derive(ReadFrom, ServerPacket, Clone, Debug)]
pub struct SLockDifficulty {
    /// Whether the difficulty should be locked.
    pub locked: bool,
}
