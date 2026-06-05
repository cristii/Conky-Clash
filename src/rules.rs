use bevy::prelude::*;

use crate::{
    arena::Ring,
    puppet::{spawn_match_players, Limb, LimbKind, PlayerId, PuppetBody},
};

#[derive(Resource, Default)]
pub struct Score {
    pub p1: u32,
    pub p2: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct RoundLost {
    pub loser: PlayerId,
}

#[derive(Resource, Default)]
struct RoundResetQueued(bool);

#[derive(Resource, Default)]
struct PendingRoundLoss(Option<RoundLost>);

pub struct RulesPlugin;

impl Plugin for RulesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Score>()
            .init_resource::<RoundResetQueued>()
            .init_resource::<PendingRoundLoss>()
            .add_systems(FixedUpdate, check_ring_out)
            .add_systems(Update, (score_round, reset_round_after_loss).chain());
    }
}

fn check_ring_out(
    ring: Query<&Ring>,
    torsos: Query<(&Limb, &GlobalTransform)>,
    mut pending_loss: ResMut<PendingRoundLoss>,
    reset: Res<RoundResetQueued>,
) {
    if reset.0 || pending_loss.0.is_some() {
        return;
    }

    let Ok(ring) = ring.single() else {
        return;
    };

    for (limb, transform) in &torsos {
        if limb.kind != LimbKind::Torso {
            continue;
        }

        let p = transform.translation();
        let distance = Vec2::new(p.x, p.z).length();
        if distance > ring.radius {
            pending_loss.0 = Some(RoundLost { loser: limb.player });
            break;
        }
    }
}

fn score_round(
    mut pending_loss: ResMut<PendingRoundLoss>,
    mut score: ResMut<Score>,
    mut reset: ResMut<RoundResetQueued>,
) {
    let Some(event) = pending_loss.0.take() else {
        return;
    };
    if reset.0 {
        return;
    }

    match event.loser {
        PlayerId::P1 => score.p2 += 1,
        PlayerId::P2 => score.p1 += 1,
    }
    reset.0 = true;
    info!(
        "round lost by {:?}; score is P1 {} - P2 {}",
        event.loser, score.p1, score.p2
    );
}

fn reset_round_after_loss(
    mut commands: Commands,
    mut reset: ResMut<RoundResetQueued>,
    puppets: Query<Entity, With<PuppetBody>>,
    joints: Query<Entity, With<crate::joints::PuppetJoint>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !reset.0 {
        return;
    }

    for entity in &puppets {
        commands.entity(entity).despawn();
    }
    for entity in &joints {
        commands.entity(entity).despawn();
    }

    spawn_match_players(&mut commands, &mut meshes, &mut materials);
    reset.0 = false;
    info!("round reset complete");
}
