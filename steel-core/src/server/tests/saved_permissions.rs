use std::convert::Infallible;
use std::sync::Arc;

use tokio::runtime::Builder;
use uuid::Uuid;

use crate::permission::{OP_GROUP, PermissionSet, PermissionSubjectIndex, PermissionSubjectState};

use super::{fresh_test_world, test_server_with_max_players};

#[test]
fn ignored_saved_permissions_survive_edits() -> Result<(), String> {
    let world_fixture = fresh_test_world("ignored_saved_permissions");
    let world = &world_fixture.world;
    let runtime = Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| error.to_string())?;
    runtime.block_on(async {
        let owner = Uuid::from_u128(1);
        let guest = Uuid::from_u128(2);
        let operator = PermissionSubjectState::new(vec![OP_GROUP.to_owned()], PermissionSet::new());
        let mut subjects = PermissionSubjectIndex::new();
        subjects.set(owner, operator.clone());
        subjects.set(guest, operator);
        let server = test_server_with_max_players(Arc::clone(world), subjects, 2).await?;

        server.use_saved_permissions_only_for(owner).await;
        assert!(server.is_operator(owner));
        assert!(!server.is_operator(guest));

        for uuid in [owner, guest] {
            server
                .try_update_player_permissions(uuid, |state| Ok::<_, Infallible>((state, ())))
                .await
                .map_err(|error| error.to_string())?;
        }
        assert!(!server.is_operator(guest));

        let saved = server
            .player_data_storage
            .load_permission_subjects()
            .await
            .map_err(|error| error.to_string())?;
        for uuid in [owner, guest] {
            assert!(
                saved
                    .get(uuid)
                    .is_some_and(|state| state.groups() == [OP_GROUP])
            );
        }
        Ok(())
    })
}
