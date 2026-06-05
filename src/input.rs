use bevy::prelude::*;

use crate::puppet::PlayerId;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Action {
    LeftHipForward,
    LeftHipBack,
    RightHipForward,
    RightHipBack,
    Shove,
}

#[derive(Clone, Copy, Debug)]
pub struct PlayerIntent {
    pub player: PlayerId,
    pub action: Action,
    pub strength: f32,
}

#[derive(Resource, Default)]
pub struct IntentBuffer {
    pub intents: Vec<PlayerIntent>,
}

pub struct PlayerInputPlugin;

impl Plugin for PlayerInputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<IntentBuffer>()
            .add_systems(FixedUpdate, collect_keyboard_input);
    }
}

pub fn collect_keyboard_input(keys: Res<ButtonInput<KeyCode>>, mut buffer: ResMut<IntentBuffer>) {
    buffer.intents.clear();

    push_if_pressed(
        &keys,
        &mut buffer,
        KeyCode::KeyQ,
        PlayerId::P1,
        Action::LeftHipForward,
    );
    push_if_pressed(
        &keys,
        &mut buffer,
        KeyCode::KeyW,
        PlayerId::P1,
        Action::RightHipForward,
    );
    push_if_pressed(
        &keys,
        &mut buffer,
        KeyCode::KeyA,
        PlayerId::P1,
        Action::LeftHipBack,
    );
    push_if_pressed(
        &keys,
        &mut buffer,
        KeyCode::KeyS,
        PlayerId::P1,
        Action::RightHipBack,
    );
    push_if_just_pressed(
        &keys,
        &mut buffer,
        KeyCode::Space,
        PlayerId::P1,
        Action::Shove,
    );

    push_if_pressed(
        &keys,
        &mut buffer,
        KeyCode::KeyO,
        PlayerId::P2,
        Action::LeftHipForward,
    );
    push_if_pressed(
        &keys,
        &mut buffer,
        KeyCode::KeyP,
        PlayerId::P2,
        Action::RightHipForward,
    );
    push_if_pressed(
        &keys,
        &mut buffer,
        KeyCode::KeyK,
        PlayerId::P2,
        Action::LeftHipBack,
    );
    push_if_pressed(
        &keys,
        &mut buffer,
        KeyCode::KeyL,
        PlayerId::P2,
        Action::RightHipBack,
    );
    push_if_just_pressed(
        &keys,
        &mut buffer,
        KeyCode::Enter,
        PlayerId::P2,
        Action::Shove,
    );

    for intent in buffer
        .intents
        .iter()
        .filter(|intent| intent.action == Action::Shove)
    {
        info!("{:?} shove input detected", intent.player);
    }
}

fn push_if_pressed(
    keys: &ButtonInput<KeyCode>,
    buffer: &mut IntentBuffer,
    key: KeyCode,
    player: PlayerId,
    action: Action,
) {
    if keys.pressed(key) {
        buffer.intents.push(PlayerIntent {
            player,
            action,
            strength: 1.0,
        });
    }
}

fn push_if_just_pressed(
    keys: &ButtonInput<KeyCode>,
    buffer: &mut IntentBuffer,
    key: KeyCode,
    player: PlayerId,
    action: Action,
) {
    if keys.just_pressed(key) {
        buffer.intents.push(PlayerIntent {
            player,
            action,
            strength: 1.0,
        });
    }
}
