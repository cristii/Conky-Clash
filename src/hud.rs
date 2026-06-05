use bevy::prelude::*;

use crate::rules::Score;

#[derive(Component)]
struct ScoreText;

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_hud)
            .add_systems(Update, update_hud);
    }
}

pub fn spawn_hud(mut commands: Commands) {
    commands.spawn((
        Text::new("P1 0  |  P2 0\nP1: Q/W forward, A/S back, Space shove\nP2: O/P forward, K/L back, Enter shove"),
        TextFont {
            font_size: 22.0,
            ..default()
        },
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(14.0),
            left: Val::Px(14.0),
            ..default()
        },
        ScoreText,
    ));
}

fn update_hud(score: Res<Score>, mut texts: Query<&mut Text, With<ScoreText>>) {
    if !score.is_changed() {
        return;
    }

    for mut text in &mut texts {
        **text = format!(
            "P1 {}  |  P2 {}\nP1: Q/W forward, A/S back, Space shove\nP2: O/P forward, K/L back, Enter shove",
            score.p1, score.p2
        );
    }
}
