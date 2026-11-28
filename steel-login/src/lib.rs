//! Steel Login - Handles authentication, login protocol, and connection lifecycle.
//!
//! This crate manages:
//! - Pre-play TCP client connection (`JavaTcpClient`)
//! - Mojang authentication
//! - Login, configuration, and status state handlers
//! - Type re-exports for convenience

mod authentication;
mod connection;
mod handlers;
mod pre_play_state;
mod tcp_client;

// Authentication
pub use authentication::{AuthError, TextureError, signed_bytes_be_to_hex};
#[cfg(feature = "mojang-auth")]
pub use authentication::mojang_authenticate;

// Type re-exports from steel-core
pub use steel_core::player::{
    ClientInformation, GameProfile, GameProfileAction, is_valid_player_name, offline_uuid,
};

// Connection types
pub use connection::JavaConnection;
pub use tcp_client::{ConnectionUpdate, JavaTcpClient, ServerConnectionSession};
