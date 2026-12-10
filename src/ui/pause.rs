use bevy::prelude::*;

use super::*;
use crate::gameplay::MatchPhase;

#[derive(Component)]
struct PauseMenuRoot;

pub struct PausePlugin;

impl Plugin for PausePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(MatchPhase::Paused),
            build_menu.run_if(in_state(MatchPhase::Paused)),
        )
        .add_systems(OnEnter(MatchPhase::Paused), focus_on(UiAction::Resume));
    }
}

fn build_menu(mut commands: Commands) {
    print!("creating pause menu");

    commands
        .spawn((PauseMenuRoot, screen_root(MatchPhase::Paused)))
        .with_children(|root| {
            {
                button(root, "Resume", UiAction::Resume, true);
                button(root, "Restart round", UiAction::RestartRound, true);
                button(root, "Sound on/off", UiAction::ToggleSound, true);
                button(root, "Quit", UiAction::Leave, true);
            };
        });
}
