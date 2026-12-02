// Bevy system queries are routinely "complex" by clippy standards.
#![allow(clippy::type_complexity, clippy::too_many_arguments)]

mod gameplay;
mod network;
mod shared;
mod ui;

use bevy::prelude::*;
use network::Launch;

fn main() -> AppExit {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let launch = match Launch::from_args(&args) {
        Ok(launch) => launch,
        Err(e) => {
            eprintln!("{e}\n{}", Launch::USAGE);
            return AppExit::from_code(2);
        }
    };
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Bomber Jack".into(),
                resolution: (952, 728).into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.05, 0.05, 0.08)))
        .add_plugins(gameplay::GameplayPlugin)
        .add_plugins(network::NetworkPlugin(launch))
        .add_plugins(ui::UiPlugin)
        .run()
}
