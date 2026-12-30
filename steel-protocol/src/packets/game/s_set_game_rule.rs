use steel_macros::{ReadFrom, ServerPacket};
use steel_utils::Identifier;

/// Serverbound packet sent when the client changes game rules in the in-world game rules screen.
#[derive(ReadFrom, ServerPacket, Clone, Debug)]
pub struct SSetGameRule {
    /// The changed rules.
    #[read(as = Prefixed(VarInt))]
    pub entries: Vec<GameRuleEntry>,
}

/// One game rule change requested by a client.
#[derive(ReadFrom, Clone, Debug)]
pub struct GameRuleEntry {
    /// The key of the game rule.
    pub key: Identifier,
    /// The new value in its serialized form.
    #[read(as = Prefixed(VarInt))]
    pub value: String,
}
