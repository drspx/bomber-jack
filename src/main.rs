// Bevy system queries are routinely "complex" by clippy standards.
#![allow(clippy::type_complexity)]

mod gameplay;
mod shared;

use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title:
                    "Atomic Bomber — P1: Arrows/Space/Enter · P2: WASD/LShift/Tab · R reset".into(),
                resolution: (952, 728).into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.05, 0.05, 0.08)))
        .add_plugins(gameplay::GameplayPlugin)
        .run();
}
