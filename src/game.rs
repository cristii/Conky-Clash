use bevy::prelude::*;

use crate::{
    arena::ArenaPlugin, balance::BalancePlugin, camera::GameCameraPlugin, combat::CombatPlugin,
    debug::DebugPlugin, hud::HudPlugin, input::PlayerInputPlugin, motors::MotorPlugin,
    puppet::PuppetPlugin, rules::RulesPlugin,
};

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            ArenaPlugin,
            PuppetPlugin,
            PlayerInputPlugin,
            MotorPlugin,
            BalancePlugin,
            CombatPlugin,
            RulesPlugin,
            GameCameraPlugin,
            HudPlugin,
            DebugPlugin,
        ));
    }
}
