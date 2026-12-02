//! Main menu: local game, host (port), join (address), quit.

use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;

use super::*;
use crate::network::MenuStatus;

#[derive(Resource)]
pub struct MenuForm {
    pub port: String,
    pub address: String,
    pub focus: Option<Field>,
}

impl Default for MenuForm {
    fn default() -> Self {
        Self {
            port: DEFAULT_PORT.to_string(),
            address: format!("127.0.0.1:{DEFAULT_PORT}"),
            focus: None,
        }
    }
}

#[derive(Component)]
struct MenuRoot;

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MenuForm>().add_systems(
            Update,
            (type_into_fields, rebuild_menu)
                .chain()
                .run_if(in_state(AppState::Menu)),
        );
    }
}

/// Keyboard entry for the focused field; Tab switches fields, Enter hosts/joins.
fn type_into_fields(
    mut commands: Commands,
    mut keys: MessageReader<KeyboardInput>,
    mut form: ResMut<MenuForm>,
) {
    for key in keys.read() {
        if key.state != ButtonState::Pressed {
            continue;
        }
        let Some(field) = form.focus else {
            continue;
        };
        let value = match field {
            Field::Port => &mut form.port,
            Field::Address => &mut form.address,
        };
        match &key.logical_key {
            Key::Character(s) => value.extend(
                s.chars()
                    .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | ':' | '-'))
                    .take(40usize.saturating_sub(value.len())),
            ),
            Key::Backspace => {
                value.pop();
            }
            Key::Tab => {
                form.focus = Some(match field {
                    Field::Port => Field::Address,
                    Field::Address => Field::Port,
                })
            }
            Key::Enter => commands.trigger(match field {
                Field::Port => UiAction::Host,
                Field::Address => UiAction::Join,
            }),
            Key::Escape => form.focus = None,
            _ => {}
        }
    }
}

fn field(parent: &mut ChildSpawnerCommands, label: &str, value: &str, f: Field, focused: bool) {
    parent
        .spawn(Node {
            align_items: AlignItems::Center,
            column_gap: Val::Px(8.0),
            ..default()
        })
        .with_children(|row| {
            row.spawn(text(label, 18.0, DIM));
            row.spawn((
                Node {
                    min_width: Val::Px(200.0),
                    padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(PANEL),
                BorderColor::all(if focused { ACCENT } else { BUTTON }),
            ))
            .with_child(text(
                format!("{value}{}", if focused { "_" } else { "" }),
                20.0,
                TEXT,
            ))
            .observe(move |mut click: On<PointerClick>, mut commands: Commands| {
                click.propagate(false);
                commands.trigger(UiAction::Focus(f));
            });
        });
}

fn rebuild_menu(
    mut commands: Commands,
    form: Res<MenuForm>,
    status: Res<MenuStatus>,
    roots: Query<Entity, With<MenuRoot>>,
    mut shown: Local<String>,
) {
    let key = format!(
        "{}|{}|{:?}|{}",
        form.port, form.address, form.focus, status.0
    );
    if *shown == key && !roots.is_empty() {
        return;
    }
    *shown = key;
    for e in &roots {
        commands.entity(e).despawn();
    }
    let focus = form.focus;
    commands
        .spawn((MenuRoot, screen_root(AppState::Menu)))
        .with_children(|root| {
            root.spawn(text("BOMBER JACK", 64.0, ACCENT));
            root.spawn((
                text("a 10-player arena bombing game", 18.0, DIM),
                Node {
                    margin: UiRect::bottom(Val::Px(24.0)),
                    ..default()
                },
            ));
            button(root, "Local game", UiAction::Local, true);
            root.spawn(text(
                "P1 Arrows/Space/Enter · P2 WASD/LShift/Tab · bots fill the rest",
                15.0,
                DIM,
            ));
            root.spawn(Node {
                height: Val::Px(14.0),
                ..default()
            });
            field(
                root,
                "Port",
                &form.port,
                Field::Port,
                focus == Some(Field::Port),
            );
            button(root, "Host a game", UiAction::Host, true);
            root.spawn(Node {
                height: Val::Px(14.0),
                ..default()
            });
            field(
                root,
                "Server",
                &form.address,
                Field::Address,
                focus == Some(Field::Address),
            );
            button(root, "Join a game", UiAction::Join, true);
            root.spawn(Node {
                height: Val::Px(14.0),
                ..default()
            });
            button(root, "Quit", UiAction::Quit, true);
            root.spawn((
                text(status.0.clone(), 18.0, BAD),
                Node {
                    margin: UiRect::top(Val::Px(16.0)),
                    ..default()
                },
            ));
        });
}
