use avian3d::prelude::*;
use bevy::prelude::*;

use crate::{
    input::{Action, IntentBuffer},
    puppet::{Limb, LimbKind, PlayerId},
};

pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, apply_shoves);
    }
}

pub fn apply_shoves(
    buffer: Res<IntentBuffer>,
    mut bodies: Query<(&Limb, &GlobalTransform, Forces)>,
) {
    for intent in buffer
        .intents
        .iter()
        .filter(|intent| intent.action == Action::Shove)
    {
        for (limb, transform, mut forces) in &mut bodies {
            if limb.player != intent.player || limb.kind != LimbKind::Torso {
                continue;
            }

            let forward = shove_direction(intent.player, transform);
            forces.apply_linear_impulse((forward * 34.0 + Vec3::Y * 3.5) * intent.strength);
            info!("{:?} shove impulse applied", intent.player);
        }
    }
}

fn shove_direction(player: PlayerId, transform: &GlobalTransform) -> Vec3 {
    let facing = match player {
        PlayerId::P1 => Vec3::X,
        PlayerId::P2 => Vec3::NEG_X,
    };
    let local_forward = transform.forward().as_vec3();

    if local_forward.dot(facing) > 0.25 {
        local_forward
    } else {
        facing
    }
}
