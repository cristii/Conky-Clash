use bevy::prelude::*;

use crate::{
    arena::Ring,
    input::IntentBuffer,
    joints::{JointDrive, PuppetJoint},
    puppet::{Limb, LimbKind},
    rules::Score,
};

#[derive(Resource)]
struct DebugTick(Timer);

pub struct DebugPlugin;

impl Plugin for DebugPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(DebugTick(Timer::from_seconds(1.0, TimerMode::Repeating)))
            .add_systems(Update, (debug_state_log, exit_after_env_seconds));
    }
}

fn debug_state_log(
    time: Res<Time>,
    mut tick: ResMut<DebugTick>,
    ring: Query<&Ring>,
    score: Res<Score>,
    intents: Res<IntentBuffer>,
    torsos: Query<(&Limb, &GlobalTransform)>,
    joints: Query<(&PuppetJoint, &JointDrive)>,
) {
    if !tick.0.tick(time.delta()).just_finished() {
        return;
    }

    let ring_radius = ring.single().map(|ring| ring.radius).unwrap_or(5.0);
    for (limb, transform) in torsos
        .iter()
        .filter(|(limb, _)| limb.kind == LimbKind::Torso)
    {
        let p = transform.translation();
        let distance = Vec2::new(p.x, p.z).length();
        info!(
            "{:?} torso ring distance {:.2}/{:.2}; score P1 {} - P2 {}; intents {}",
            limb.player,
            distance,
            ring_radius,
            score.p1,
            score.p2,
            intents.intents.len()
        );
    }

    for (joint, drive) in joints.iter().filter(|(_, drive)| drive.max_torque > 0.0) {
        info!(
            "{:?} {:?} motor velocity {:.2}, torque {:.1}",
            joint.player, joint.kind, drive.target_velocity, drive.max_torque
        );
    }
}

fn exit_after_env_seconds(time: Res<Time>, mut requested: Local<bool>) {
    if *requested {
        return;
    }

    let Ok(raw_seconds) = std::env::var("CLONKY_EXIT_AFTER_SECS") else {
        return;
    };
    let Ok(seconds) = raw_seconds.parse::<f32>() else {
        return;
    };

    if time.elapsed_secs() >= seconds {
        *requested = true;
        info!("CLONKY_EXIT_AFTER_SECS reached; exiting cleanly");
        std::process::exit(0);
    }
}
