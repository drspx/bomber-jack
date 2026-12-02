// Bevy system queries are routinely "complex" by clippy standards.
#![allow(clippy::type_complexity, clippy::too_many_arguments)]

mod gameplay;
mod network;
mod shared;

use bevy::prelude::*;
use network::NetMode;

fn main() -> AppExit {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mode = match NetMode::from_args(&args) {
        Ok(mode) => mode,
        Err(e) => {
            eprintln!("{e}\n{}", NetMode::USAGE);
            return AppExit::from_code(2);
        }
    };
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: mode.window_title(),
                resolution: (952, 728).into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.05, 0.05, 0.08)))
        .add_plugins(gameplay::GameplayPlugin {
            authoritative: !matches!(mode, NetMode::Client { .. }),
        })
        .add_plugins(network::NetworkPlugin(mode))
        .run()
}
