use avian3d::prelude::*;
use bevy::prelude::*;

use crate::puppet::{Limb, LimbKind};

#[derive(Component, Clone, Copy, Debug)]
pub struct Stability {
    pub value: f32,
}

pub struct BalancePlugin;

impl Plugin for BalancePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, (add_stability_to_torsos, apply_balance_assist));
    }
}

fn add_stability_to_torsos(
    mut commands: Commands,
    torsos: Query<(Entity, &Limb), Without<Stability>>,
) {
    for (entity, limb) in &torsos {
        if limb.kind == LimbKind::Torso {
            commands.entity(entity).insert(Stability { value: 1.0 });
        }
    }
}

pub fn apply_balance_assist(mut torsos: Query<(&Limb, &GlobalTransform, Forces, &Stability)>) {
    for (limb, transform, mut forces, stability) in &mut torsos {
        if limb.kind != LimbKind::Torso {
            continue;
        }

        let current_up = transform.up().as_vec3();
        let correction = current_up.cross(Vec3::Y);
        if correction.length_squared() < 0.0001 {
            continue;
        }

        // Tuning value: strong enough to avoid instant collapse, weak enough to lose to shoves.
        forces.apply_torque(correction.normalize() * (18.0 * stability.value));
    }
}
