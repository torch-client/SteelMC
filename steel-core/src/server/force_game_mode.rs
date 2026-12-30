//! Forced default game mode for players without gamemaster permission.

use std::sync::atomic::Ordering;

use super::{Arc, FnServerJob, Player, Server, ServerJobContext, World};
use crate::command::player_can_use_client_switcher;

impl Server {
    /// Sets whether players without gamemaster permission are held to their world's default
    /// game mode, as in vanilla's `IntegratedServer`. Off by default.
    ///
    /// While it is on, the rule applies to joining players and after `/defaultgamemode`.
    /// Every call that turns it on, or repeats it while on, also queues a pass over the online
    /// players, so callers repeat it after changing permissions.
    pub fn set_force_game_mode(self: &Arc<Self>, enabled: bool) {
        self.force_game_mode.store(enabled, Ordering::Release);
        if !enabled {
            return;
        }
        self.jobs
            .spawn(FnServerJob::new(|context: &mut ServerJobContext| {
                if let Some(server) = context.server() {
                    server.enforce_default_game_mode();
                }
            }));
    }

    /// Applies the forced game mode to online players and returns how many changed.
    pub(crate) fn enforce_default_game_mode(&self) -> usize {
        if !self.force_game_mode.load(Ordering::Acquire) {
            return 0;
        }
        self.get_players()
            .into_iter()
            .filter(|player| {
                let world = player.get_world();
                !player_can_use_client_switcher(player, &world)
                    && player.set_game_mode(world.default_gamemode())
            })
            .count()
    }

    /// Replaces the loaded game mode of a joining player, keeping the saved previous one.
    pub(super) fn apply_forced_game_mode(&self, player: &Player, world: &World) {
        if !self.force_game_mode.load(Ordering::Acquire)
            || player_can_use_client_switcher(player, world)
        {
            return;
        }
        let game_mode = world.default_gamemode();
        player.restore_game_modes(game_mode, player.previous_game_mode());
        player.abilities.lock().update_for_game_mode(game_mode);
    }
}
