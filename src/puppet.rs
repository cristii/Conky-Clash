use avian3d::prelude::*;
use bevy::prelude::*;

use crate::joints::connect_puppet_joints;

#[derive(Component, Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum PlayerId {
    P1,
    P2,
}

#[derive(Component, Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum LimbKind {
    Torso,
    LeftThigh,
    LeftCalf,
    RightThigh,
    RightCalf,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct Limb {
    pub player: PlayerId,
    pub kind: LimbKind,
}

#[derive(Component)]
pub struct PuppetBody;

pub struct PuppetPlugin;

impl Plugin for PuppetPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_players);
    }
}

#[derive(Clone, Copy)]
pub struct PuppetParts {
    pub torso: Entity,
    pub left_thigh: Entity,
    pub left_calf: Entity,
    pub right_thigh: Entity,
    pub right_calf: Entity,
}

pub fn spawn_players(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    spawn_match_players(&mut commands, &mut meshes, &mut materials);
    info!("spawned P1 and P2 primitive physics puppets");
}

pub fn spawn_match_players(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let p1 = spawn_puppet(
        commands,
        meshes,
        materials,
        PlayerId::P1,
        Vec3::new(-1.35, 0.0, 0.0),
        Color::srgb(0.90, 0.12, 0.10),
    );
    let p2 = spawn_puppet(
        commands,
        meshes,
        materials,
        PlayerId::P2,
        Vec3::new(1.35, 0.0, 0.0),
        Color::srgb(0.10, 0.32, 0.92),
    );

    connect_puppet_joints(commands, PlayerId::P1, p1);
    connect_puppet_joints(commands, PlayerId::P2, p2);
}

fn spawn_puppet(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    player: PlayerId,
    origin: Vec3,
    color: Color,
) -> PuppetParts {
    let material = materials.add(StandardMaterial {
        base_color: color,
        perceptual_roughness: 0.85,
        ..default()
    });

    let torso = spawn_body(
        commands,
        meshes,
        material.clone(),
        player,
        LimbKind::Torso,
        origin + Vec3::new(0.0, 1.55, 0.0),
        Vec3::new(0.52, 0.70, 0.32),
        8.0,
    );
    let left_thigh = spawn_body(
        commands,
        meshes,
        material.clone(),
        player,
        LimbKind::LeftThigh,
        origin + Vec3::new(-0.26, 0.85, 0.0),
        Vec3::new(0.18, 0.42, 0.18),
        3.0,
    );
    let left_calf = spawn_body(
        commands,
        meshes,
        material.clone(),
        player,
        LimbKind::LeftCalf,
        origin + Vec3::new(-0.26, 0.28, 0.0),
        Vec3::new(0.16, 0.42, 0.16),
        2.0,
    );
    let right_thigh = spawn_body(
        commands,
        meshes,
        material.clone(),
        player,
        LimbKind::RightThigh,
        origin + Vec3::new(0.26, 0.85, 0.0),
        Vec3::new(0.18, 0.42, 0.18),
        3.0,
    );
    let right_calf = spawn_body(
        commands,
        meshes,
        material,
        player,
        LimbKind::RightCalf,
        origin + Vec3::new(0.26, 0.28, 0.0),
        Vec3::new(0.16, 0.42, 0.16),
        2.0,
    );

    PuppetParts {
        torso,
        left_thigh,
        left_calf,
        right_thigh,
        right_calf,
    }
}

fn spawn_body(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    material: Handle<StandardMaterial>,
    player: PlayerId,
    kind: LimbKind,
    position: Vec3,
    half_extents: Vec3,
    mass: f32,
) -> Entity {
    commands
        .spawn((
            Name::new(format!("{player:?}_{kind:?}")),
            Mesh3d(meshes.add(Cuboid::from_size(half_extents * 2.0))),
            MeshMaterial3d(material),
            Transform::from_translation(position),
            RigidBody::Dynamic,
            Collider::cuboid(half_extents.x, half_extents.y, half_extents.z),
            Mass(mass),
            Limb { player, kind },
            PuppetBody,
        ))
        .id()
}
