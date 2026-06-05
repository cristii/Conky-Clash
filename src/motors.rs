use avian3d::prelude::*;
use bevy::prelude::*;

use crate::{
    input::{Action, IntentBuffer},
    joints::{JointDrive, JointKind, PuppetJoint},
};

#[derive(Resource)]
pub struct MotorTuning {
    pub hip_speed: f32,
    pub hip_torque: f32,
    pub knee_hold_torque: f32,
    pub frequency: f32,
    pub damping_ratio: f32,
}

impl Default for MotorTuning {
    fn default() -> Self {
        Self {
            hip_speed: 4.0,
            hip_torque: 120.0,
            knee_hold_torque: 24.0,
            frequency: 4.0,
            damping_ratio: 0.85,
        }
    }
}

pub struct MotorPlugin;

impl Plugin for MotorPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MotorTuning>()
            .add_systems(FixedUpdate, apply_joint_motors);
    }
}

pub fn apply_joint_motors(
    tuning: Res<MotorTuning>,
    buffer: Res<IntentBuffer>,
    mut joints: Query<(&PuppetJoint, &mut RevoluteJoint, &mut JointDrive)>,
) {
    for (joint_tag, mut joint, mut drive) in &mut joints {
        drive.target_velocity = 0.0;
        drive.max_torque = if matches!(joint_tag.kind, JointKind::LeftKnee | JointKind::RightKnee) {
            tuning.knee_hold_torque
        } else {
            0.0
        };

        for intent in buffer
            .intents
            .iter()
            .filter(|intent| intent.player == joint_tag.player)
        {
            match (joint_tag.kind, intent.action) {
                (JointKind::LeftHip, Action::LeftHipForward)
                | (JointKind::RightHip, Action::RightHipForward) => {
                    drive.target_velocity += tuning.hip_speed * intent.strength;
                    drive.max_torque = tuning.hip_torque;
                }
                (JointKind::LeftHip, Action::LeftHipBack)
                | (JointKind::RightHip, Action::RightHipBack) => {
                    drive.target_velocity -= tuning.hip_speed * intent.strength;
                    drive.max_torque = tuning.hip_torque;
                }
                _ => {}
            }
        }

        joint.motor = AngularMotor::new(MotorModel::SpringDamper {
            frequency: tuning.frequency,
            damping_ratio: tuning.damping_ratio,
        })
        .with_target_velocity(drive.target_velocity)
        .with_max_torque(drive.max_torque);
    }
}
