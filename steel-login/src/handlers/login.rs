//! Login state packet handlers.

#[cfg(feature = "encryption")]
use sha1::Sha1;
#[cfg(feature = "encryption")]
use sha2::Digest;
use steel_core::{player::GameProfile, server::DuplicatePlayerWaitError};
#[cfg(feature = "encryption")]
use steel_crypto::key_store::{DecryptError, KeyStore};
#[cfg(feature = "encryption")]
use steel_protocol::packets::login::CHello;
use steel_protocol::{
    packets::login::{CLoginCompression, CLoginFinished, SHello, SKey},
    utils::ConnectionProtocol,
};
use steel_utils::translations;
use text_components::TextComponent;

#[cfg(feature = "mojang-auth")]
use crate::{AuthError, mojang_authenticate};
#[cfg(feature = "encryption")]
use crate::{
    signed_bytes_be_to_hex,
    tcp_client::{ConnectionUpdate, SessionCheck},
};
use crate::{
    is_valid_player_name, offline_uuid,
    tcp_client::{ConnectionAction, JavaTcpClient, LoginPolicy},
};

impl JavaTcpClient {
    async fn disconnect_duplicate_player(&self, profile: &GameProfile) -> bool {
        let Some(login_deadline) = self.login_deadline.load() else {
            log::error!(
                "Client {} reached duplicate login handling without a deadline",
                self.id
            );
            self.close();
            return false;
        };

        match self
            .server
            .disconnect_duplicate_player_and_wait(
                profile.id(),
                &self.cancel_token,
                login_deadline.expires_at_tick(),
            )
            .await
        {
            Ok(()) => true,
            Err(DuplicatePlayerWaitError::Cancelled) => {
                self.close();
                false
            }
            Err(DuplicatePlayerWaitError::TimedOut) => false,
        }
    }

    async fn finish_verified_login(
        &self,
        profile: GameProfile,
        reader_encryption: Option<[u8; 16]>,
    ) -> ConnectionAction {
        // Reject full-server logins before evicting an existing session.
        if self.server.is_player_limit_reached(profile.id()) {
            self.kick(TextComponent::translated(
                translations::MULTIPLAYER_DISCONNECT_SERVER_FULL.msg(),
            ))
            .await;
            return ConnectionAction::none();
        }
        let action = self.send_login_compression().await;
        if !self.disconnect_duplicate_player(&profile).await {
            return ConnectionAction::none();
        }
        self.send_login_finished(&profile).await;
        let sequence_result = self.pre_play_state.lock().complete_login(profile);
        if let Err(error) = sequence_result {
            return self.reject_unexpected_packet(error).await;
        }
        match reader_encryption {
            Some(key) => action.with_reader_encryption(key),
            None => action,
        }
    }

    /// Returns whether the login policy asks for an encrypted connection.
    fn encrypts_login(&self) -> bool {
        match &self.login_policy {
            LoginPolicy::ServerConfig => self.server.config.encryption,
            LoginPolicy::Memory => false,
            LoginPolicy::Lan { .. } => cfg!(feature = "encryption"),
        }
    }

    /// Returns whether the client has to register the login with its session server.
    #[cfg(feature = "encryption")]
    fn authenticates_login(&self) -> bool {
        match &self.login_policy {
            LoginPolicy::ServerConfig => self.server.config.online_mode,
            LoginPolicy::Memory => false,
            LoginPolicy::Lan { session_check, .. } => session_check.is_some(),
        }
    }

    /// Handles the hello packet during the login state.
    pub(crate) async fn handle_hello(&self, packet: SHello) -> ConnectionAction {
        if let LoginPolicy::Lan { host_name, .. } = &self.login_policy
            && packet.name.eq_ignore_ascii_case(host_name)
        {
            self.kick(TextComponent::translated(
                translations::MULTIPLAYER_DISCONNECT_NAME_TAKEN.msg(),
            ))
            .await;
            return ConnectionAction::none();
        }

        // The hello UUID is client supplied; only authentication or offline derivation is trusted.
        let requested_username = packet.name;
        if !is_valid_player_name(&requested_username) {
            self.kick("Invalid player name".into()).await;
            return ConnectionAction::none();
        }

        if self.encrypts_login() {
            let sequence_result = self.pre_play_state.lock().wait_for_key(requested_username);
            if let Err(error) = sequence_result {
                return self.reject_unexpected_packet(error).await;
            }

            #[cfg(feature = "encryption")]
            {
                let challenge: [u8; 4] = rand::random();
                self.challenge.store(challenge);

                self.send_bare_packet_now(CHello::new(
                    String::new(),
                    &self.server.key_store.public_key_der,
                    challenge,
                    self.authenticates_login(),
                ))
                .await;
            }
            #[cfg(not(feature = "encryption"))]
            {
                log::error!("encryption is set, but steel-login was built without `encryption`");
                self.kick("This server cannot encrypt the connection".into()).await;
            }
            return ConnectionAction::none();
        }

        let Ok(profile) = GameProfile::new(
            offline_uuid(&requested_username),
            requested_username,
            Vec::new(),
        ) else {
            self.kick("Invalid player name".into()).await;
            return ConnectionAction::none();
        };
        self.finish_verified_login(profile, None).await
    }

    /// Handles the key packet during the login state, used for encryption.
    #[cfg(feature = "encryption")]
    pub(crate) async fn handle_key(&self, packet: SKey) -> ConnectionAction {
        let sequence_result = self.pre_play_state.lock().begin_authentication();
        let requested_username = match sequence_result {
            Ok(requested_username) => requested_username,
            Err(error) => return self.reject_unexpected_packet(error).await,
        };
        let challenge = self.challenge.load();

        let Ok(secret_key) =
            Self::decrypt_shared_secret(&self.server.key_store, &packet, challenge)
        else {
            self.kick("Invalid key".into()).await;
            return ConnectionAction::none();
        };

        let Ok(_) = self
            .connection_updates
            .send(ConnectionUpdate::EnableEncryption(secret_key))
        else {
            self.kick("Failed to send connection update".into()).await;
            return ConnectionAction::none();
        };

        tokio::select! {
            () = self.connection_updated.notified() => {}
            () = self.cancel_token.cancelled() => return ConnectionAction::none(),
        }

        let verified_profile = if let LoginPolicy::Lan { session_check, .. } = &self.login_policy {
            self.check_lan_session(session_check.as_ref(), &requested_username, secret_key)
                .await
        } else if self.server.config.online_mode {
            let Some(profile) = self
                .authenticate_online(&requested_username, secret_key)
                .await
            else {
                return ConnectionAction::none();
            };
            Some(profile)
        } else {
            None
        };

        let profile = if let Some(profile) = verified_profile {
            profile
        } else {
            let Ok(profile) = GameProfile::new(
                offline_uuid(&requested_username),
                requested_username,
                Vec::new(),
            ) else {
                self.kick("Invalid player name".into()).await;
                return ConnectionAction::none();
            };
            profile
        };

        self.finish_verified_login(profile, Some(secret_key)).await
    }

    /// Decrypts the shared secret and checks the challenge response.
    ///
    /// Every failure must get the same disconnect to avoid a padding oracle.
    /// Both are decrypted up front so rejections cost equal RSA work (not constant time).
    #[cfg(feature = "encryption")]
    fn decrypt_shared_secret(
        key_store: &KeyStore,
        packet: &SKey,
        challenge: [u8; 4],
    ) -> Result<[u8; 16], DecryptError> {
        let challenge_response = key_store.decrypt(&packet.challenge);
        let secret_key = key_store.decrypt(&packet.key);

        if challenge_response? != challenge {
            return Err(DecryptError);
        }

        secret_key?.try_into().map_err(|_| DecryptError)
    }

    /// Rejects the key packet: without the `encryption` feature no login gets past it.
    #[cfg(not(feature = "encryption"))]
    pub(crate) async fn handle_key(&self, _packet: SKey) -> ConnectionAction {
        let sequence_result = self.pre_play_state.lock().begin_authentication();
        if let Err(error) = sequence_result {
            return self.reject_unexpected_packet(error).await;
        }
        self.kick("This server cannot encrypt the connection".into()).await;
        ConnectionAction::none()
    }

    /// Returns the hash that identifies this login to the session server.
    #[cfg(feature = "encryption")]
    fn server_hash(public_key_der: &[u8], secret_key: [u8; 16]) -> String {
        signed_bytes_be_to_hex(
            &Sha1::new()
                .chain_update(secret_key)
                .chain_update(public_key_der)
                .finalize(),
        )
    }

    /// Runs the session check of a LAN guest. `None` means the guest gets an offline profile.
    #[cfg(feature = "encryption")]
    async fn check_lan_session(
        &self,
        session_check: Option<&SessionCheck>,
        requested_username: &str,
        secret_key: [u8; 16],
    ) -> Option<GameProfile> {
        let session_check = session_check?;
        let server_hash = Self::server_hash(&self.server.key_store.public_key_der, secret_key);
        let profile = session_check(requested_username.to_owned(), server_hash).await;
        if profile.is_none() {
            log::warn!("Could not verify {requested_username}, using an offline profile");
        }
        profile
    }

    /// Verifies an online-mode login with the session server, kicking the client on failure.
    #[cfg(feature = "mojang-auth")]
    async fn authenticate_online(
        &self,
        requested_username: &str,
        secret_key: [u8; 16],
    ) -> Option<GameProfile> {
        let server_hash = Self::server_hash(&self.server.key_store.public_key_der, secret_key);

        match mojang_authenticate(
            requested_username,
            &server_hash,
            self.server.config.auth_server.as_deref(),
        )
        .await
        {
            Ok(profile) => Some(profile),
            Err(error) => {
                self.kick(match error {
                    AuthError::FailedResponse => TextComponent::translated(
                        translations::MULTIPLAYER_DISCONNECT_AUTHSERVERS_DOWN.msg(),
                    ),
                    AuthError::UnverifiedUsername => TextComponent::translated(
                        translations::MULTIPLAYER_DISCONNECT_UNVERIFIED_USERNAME.msg(),
                    ),
                    AuthError::InvalidAuthServer(auth_server) => {
                        log::error!("Invalid authentication server URL configured: {auth_server}");
                        TextComponent::translated(
                            translations::MULTIPLAYER_DISCONNECT_AUTHSERVERS_DOWN.msg(),
                        )
                    }
                    e => e.to_string().into(),
                })
                .await;
                None
            }
        }
    }

    /// Refuses an online-mode login: this build has no session server client.
    #[cfg(all(feature = "encryption", not(feature = "mojang-auth")))]
    async fn authenticate_online(
        &self,
        _requested_username: &str,
        _secret_key: [u8; 16],
    ) -> Option<GameProfile> {
        log::error!("online_mode is set, but steel-login was built without `mojang-auth`");
        self.kick(TextComponent::translated(
            translations::MULTIPLAYER_DISCONNECT_AUTHSERVERS_DOWN.msg(),
        ))
        .await;
        None
    }

    /// Negotiates packet compression before the successful login response.
    ///
    /// # Panics
    /// This function will panic if the compression threshold cannot be converted to an i32.
    async fn send_login_compression(&self) -> ConnectionAction {
        let mut action = ConnectionAction::none();
        if let Some(compression) = self.server.config.compression {
            self.send_bare_packet_now(CLoginCompression::new(
                compression
                    .threshold
                    .get()
                    .try_into()
                    .expect("Failed to convert compression threshold to i32"),
            ))
            .await;
            self.compression.store(Some(compression));
            action = ConnectionAction::reader_compression(compression);
        }

        action
    }

    /// Sends the successful login response.
    async fn send_login_finished(&self, profile: &GameProfile) {
        self.send_bare_packet_now(CLoginFinished::new(
            profile,
            self.connection_session.session_id(),
        ))
        .await;
    }

    /// Handles the login acknowledged packet and transitions to the configuration state.
    pub(crate) async fn handle_login_acknowledged(&self) -> ConnectionAction {
        let sequence_result = self.pre_play_state.lock().acknowledge_login();
        if let Err(error) = sequence_result {
            return self.reject_unexpected_packet(error).await;
        }
        self.login_deadline.store(None);
        self.protocol.store(ConnectionProtocol::Config);

        self.start_configuration().await;
        ConnectionAction::none()
    }
}

#[cfg(all(test, feature = "encryption"))]
mod tests {
    use rsa::Pkcs1v15Encrypt;

    use super::*;

    const CHALLENGE: [u8; 4] = [1, 2, 3, 4];
    const SECRET: [u8; 16] = [7; 16];

    fn encrypt(key_store: &KeyStore, data: &[u8]) -> Vec<u8> {
        steel_crypto::public_key_from_bytes(&key_store.public_key_der)
            .expect("server public key should parse")
            .encrypt(&mut rand::rng(), Pkcs1v15Encrypt, data)
            .expect("encryption should succeed")
    }

    #[test]
    fn decrypt_shared_secret_accepts_valid_packet() {
        let key_store = KeyStore::create();
        let packet = SKey {
            key: encrypt(&key_store, &SECRET),
            challenge: encrypt(&key_store, &CHALLENGE),
        };

        let secret = JavaTcpClient::decrypt_shared_secret(&key_store, &packet, CHALLENGE)
            .expect("valid packet should decrypt");
        assert_eq!(secret, SECRET);
    }

    /// A bad padding and a wrong challenge must be indistinguishable to the caller,
    /// otherwise `handle_key` can report them differently and reopen the padding oracle.
    #[test]
    fn decrypt_shared_secret_rejects_all_failures_alike() {
        let key_store = KeyStore::create();
        let cases = [
            (vec![0; 128], encrypt(&key_store, &CHALLENGE)),
            (encrypt(&key_store, &SECRET), vec![0; 128]),
            (
                encrypt(&key_store, &SECRET),
                encrypt(&key_store, &[9, 9, 9, 9]),
            ),
            (
                encrypt(&key_store, &[7; 8]),
                encrypt(&key_store, &CHALLENGE),
            ),
        ];

        for (key, challenge) in cases {
            let packet = SKey { key, challenge };
            let result = JavaTcpClient::decrypt_shared_secret(&key_store, &packet, CHALLENGE);
            assert!(matches!(result, Err(DecryptError)));
        }
    }
}
