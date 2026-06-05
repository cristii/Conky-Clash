use avian3d::prelude::*;
use bevy::prelude::*;

use crate::puppet::{PlayerId, PuppetParts};

#[derive(Component, Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum JointKind {
    LeftHip,
    LeftKnee,
    RightHip,
    RightKnee,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct PuppetJoint {
    pub player: PlayerId,
    pub kind: JointKind,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct JointDrive {
    pub target_velocity: f32,
    pub max_torque: f32,
}

pub fn connect_puppet_joints(commands: &mut Commands, player: PlayerId, parts: PuppetParts) {
    spawn_hinge(
        commands,
        player,
        JointKind::LeftHip,
        parts.torso,
        parts.left_thigh,
        Vec3::X,
        -0.9,
        0.9,
    );
    spawn_hinge(
        commands,
        player,
        JointKind::LeftKnee,
        parts.left_thigh,
        parts.left_calf,
        Vec3::X,
        -1.25,
        0.2,
    );
    spawn_hinge(
        commands,
        player,
        JointKind::RightHip,
        parts.torso,
        parts.right_thigh,
        Vec3::X,
        -0.9,
        0.9,
    );
    spawn_hinge(
        commands,
        player,
        JointKind::RightKnee,
        parts.right_thigh,
        parts.right_calf,
        Vec3::X,
        -1.25,
        0.2,
    );
}

fn spawn_hinge(
    commands: &mut Commands,
    player: PlayerId,
    kind: JointKind,
    parent: Entity,
    child: Entity,
    axis: Vec3,
    min: f32,
    max: f32,
) -> Entity {
    let motor = AngularMotor::new(MotorModel::SpringDamper {
        frequency: 4.0,
        damping_ratio: 0.85,
    })
    .with_target_velocity(0.0)
    .with_max_torque(0.0);

    commands
        .spawn((
            Name::new(format!("{player:?}_{kind:?}")),
            RevoluteJoint::new(parent, child)
                .with_hinge_axis(axis)
                .with_angle_limits(min, max)
                .with_motor(motor),
            JointCollisionDisabled,
            PuppetJoint { player, kind },
            JointDrive {
                target_velocity: 0.0,
                max_torque: 0.0,
            },
        ))
        .id()
}
