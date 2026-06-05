use avian3d::prelude::*;
use bevy::prelude::*;

#[derive(Component, Clone, Copy, Debug)]
pub struct Ring {
    pub radius: f32,
}

pub struct ArenaPlugin;

impl Plugin for ArenaPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_arena);
    }
}

pub fn spawn_arena(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let ground_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.58, 0.50, 0.40),
        perceptual_roughness: 0.92,
        ..default()
    });
    let ring_material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.95, 0.88, 0.72, 0.45),
        alpha_mode: AlphaMode::Blend,
        ..default()
    });

    commands.spawn((
        Name::new("Ground"),
        Mesh3d(meshes.add(Cuboid::from_size(Vec3::new(16.0, 0.4, 16.0)))),
        MeshMaterial3d(ground_material),
        Transform::from_xyz(0.0, -0.2, 0.0),
        RigidBody::Static,
        Collider::cuboid(8.0, 0.2, 8.0),
    ));

    commands.spawn((
        Name::new("Logical Sumo Ring"),
        Mesh3d(meshes.add(Cylinder::new(5.0, 0.04))),
        MeshMaterial3d(ring_material),
        Transform::from_xyz(0.0, 0.02, 0.0),
        Ring { radius: 5.0 },
    ));

    info!("arena spawned with logical ring radius 5.0");
}
