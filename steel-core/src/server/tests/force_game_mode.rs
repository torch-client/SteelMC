use std::sync::Arc;

use steel_utils::types::GameType;
use tokio::runtime::Builder;
use uuid::Uuid;

use crate::permission::{OP_GROUP, PermissionSet, PermissionSubjectIndex, PermissionSubjectState};

use super::{fresh_test_world, test_player_with_uuid_and_packets, test_server_with_max_players};

#[test]
fn forced_game_mode_skips_players_with_gamemaster_permission() -> Result<(), String> {
    let world_fixture = fresh_test_world("force_game_mode");
    let world = &world_fixture.world;
    let runtime = Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| error.to_string())?;
    runtime.block_on(async {
        let operator_uuid = Uuid::from_u128(1);
        let mut subjects = PermissionSubjectIndex::new();
        subjects.set(
            operator_uuid,
            PermissionSubjectState::new(vec![OP_GROUP.to_owned()], PermissionSet::new()),
        );
        let server = test_server_with_max_players(Arc::clone(world), subjects, 2).await?;
        let (operator, _) = test_player_with_uuid_and_packets(
            &server,
            Arc::clone(world),
            operator_uuid,
            "Operator",
            1,
        );
        let (guest, _) = test_player_with_uuid_and_packets(
            &server,
            Arc::clone(world),
            Uuid::from_u128(2),
            "Guest",
            2,
        );
        world.set_default_gamemode(GameType::Adventure);
        for player in [&operator, &guest] {
            server.apply_cached_or_default_permission_state(player);
            player.restore_game_modes(GameType::Creative, None);
            server.apply_forced_game_mode(player, world);
            assert_eq!(player.game_mode(), GameType::Creative);
            assert!(server.online_players.insert(Arc::clone(player)));
        }

        server.set_force_game_mode(true);
        server.tick_jobs(1, true);
        assert_eq!(operator.game_mode(), GameType::Creative);
        assert_eq!(guest.game_mode(), GameType::Adventure);

        for player in [&operator, &guest] {
            player.restore_game_modes(GameType::Creative, Some(GameType::Survival));
            server.apply_forced_game_mode(player, world);
        }
        assert_eq!(operator.game_mode(), GameType::Creative);
        assert_eq!(guest.game_mode(), GameType::Adventure);
        assert_eq!(guest.previous_game_mode(), Some(GameType::Survival));
        assert!(!guest.get_abilities().may_fly);

        server.set_force_game_mode(false);
        guest.restore_game_modes(GameType::Creative, None);
        assert_eq!(server.enforce_default_game_mode(), 0);
        assert_eq!(guest.game_mode(), GameType::Creative);
        Ok(())
    })
}
