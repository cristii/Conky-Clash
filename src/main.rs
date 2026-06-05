use avian3d::prelude::*;
use bevy::{
    asset::{AssetPlugin, Assets},
    input::InputPlugin,
    log::LogPlugin,
    mesh::MeshPlugin,
    prelude::*,
};

mod arena;
mod balance;
mod camera;
mod combat;
mod debug;
mod game;
mod hud;
mod input;
mod joints;
mod motors;
mod puppet;
mod rules;

fn main() {
    let mut app = App::new();

    if has_display_server() {
        app.add_plugins(DefaultPlugins);
    } else {
        app.add_plugins((
            MinimalPlugins,
            LogPlugin::default(),
            TransformPlugin,
            InputPlugin,
        ))
        .add_plugins((AssetPlugin::default(), MeshPlugin))
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>();
        println!("No DISPLAY or WAYLAND_DISPLAY found; running ClonkyClash 3D in headless mode.");
    }

    app.add_plugins(PhysicsPlugins::default())
        .add_plugins(game::GamePlugin)
        .run();
}

fn has_display_server() -> bool {
    if std::env::var_os("CLONKY_HEADLESS").is_some() {
        return false;
    }

    std::env::var_os("DISPLAY").is_some() || std::env::var_os("WAYLAND_DISPLAY").is_some()
}
