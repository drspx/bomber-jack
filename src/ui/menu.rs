//! Main menu: local game, host (port), join (address), sound toggle, quit.

use bevy::audio::GlobalVolume;
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;

use super::*;
use crate::gameplay::sprites::{
    BOMBER_COLS, FX_BOMB_ROW, FX_COLS, FX_FRAMES, SpriteAssets, WALK_FPS, WALK_FRAMES, walk_row,
};
use crate::network::MenuStatus;

#[derive(Resource)]
pub struct MenuForm {
    pub port: String,
    pub address: String,
}

impl Default for MenuForm {
    fn default() -> Self {
        Self {
            port: DEFAULT_PORT.to_string(),
            address: format!("127.0.0.1:{DEFAULT_PORT}"),
        }
    }
}

#[derive(Component)]
struct MenuRoot;

/// Animated menu decorations; animated from elapsed time so rebuilds don't reset them.
#[derive(Component)]
enum MenuDeco {
    Title,
    Bomb,
    Bomber(usize),
}

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MenuForm>().add_systems(
            Update,
            (type_into_fields, rebuild_menu, animate_menu)
                .chain()
                .run_if(in_state(AppState::Menu)),
        );
    }
}

fn typing_field(focus: &NavFocus) -> Option<Field> {
    match focus.0 {
        Some(UiAction::Focus(field)) => Some(field),
        _ => None,
    }
}

/// Keyboard entry for the focused field; Tab switches fields (Enter is handled by `NavItem`).
fn type_into_fields(
    mut keys: MessageReader<KeyboardInput>,
    mut form: ResMut<MenuForm>,
    mut focus: ResMut<NavFocus>,
) {
    for key in keys.read() {
        if key.state != ButtonState::Pressed {
            continue;
        }
        let Some(field) = typing_field(&focus) else {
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
                focus.0 = Some(UiAction::Focus(match field {
                    Field::Port => Field::Address,
                    Field::Address => Field::Port,
                }))
            }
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
                BorderColor::all(if focused { ACCENT } else { BUTTON_HOVER }),
                NavItem {
                    id: UiAction::Focus(f),
                    on_enter: match f {
                        Field::Port => UiAction::Host,
                        Field::Address => UiAction::Join,
                    },
                },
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

fn animate_menu(
    time: Res<Time>,
    mut title: Query<&mut TextColor, With<MenuDeco>>,
    mut images: Query<(&MenuDeco, &mut ImageNode, &mut Node)>,
) {
    let t = time.elapsed_secs();
    for mut color in &mut title {
        color.0 = ACCENT.mix(&TEXT, 0.5 + 0.5 * (t * 2.5).sin());
    }
    for (deco, mut image, mut node) in &mut images {
        let Some(atlas) = image.texture_atlas.as_mut() else {
            continue;
        };
        match *deco {
            MenuDeco::Bomb => {
                atlas.index = FX_BOMB_ROW * FX_COLS + (t * 6.0) as usize % FX_FRAMES;
            }
            MenuDeco::Bomber(i) => {
                // A marching wave: each bomber hops a little after its left neighbour.
                let phase = t * WALK_FPS - i as f32 * 0.8;
                atlas.index = walk_row(Dir::Down) * BOMBER_COLS
                    + phase.rem_euclid(WALK_FRAMES as f32) as usize;
                node.top = Val::Px(-8.0 * (phase * 0.5).sin().abs());
            }
            MenuDeco::Title => {}
        }
    }
}

fn atlas_image(
    image: &Handle<Image>,
    layout: &Handle<TextureAtlasLayout>,
    size: f32,
    color: Color,
) -> impl Bundle {
    (
        ImageNode::from_atlas_image(
            image.clone(),
            TextureAtlas {
                layout: layout.clone(),
                index: 0,
            },
        )
        .with_color(color),
        Node {
            width: Val::Px(size),
            height: Val::Px(size),
            ..default()
        },
    )
}

fn rebuild_menu(
    mut commands: Commands,
    form: Res<MenuForm>,
    nav: Res<NavFocus>,
    status: Res<MenuStatus>,
    volume: Res<GlobalVolume>,
    sprites: Res<SpriteAssets>,
    roots: Query<Entity, With<MenuRoot>>,
    mut shown: Local<String>,
) {
    let sound_on = volume.volume.to_linear() > 0.0;
    let focus = typing_field(&nav);
    let key = format!(
        "{}|{}|{focus:?}|{}|{sound_on}",
        form.port, form.address, status.0
    );
    if *shown == key && !roots.is_empty() {
        return;
    }
    *shown = key;
    for e in &roots {
        commands.entity(e).despawn();
    }
    commands
        .spawn((MenuRoot, screen_root(AppState::Menu)))
        .with_children(|root| {
            root.spawn(Node {
                align_items: AlignItems::Center,
                column_gap: Val::Px(16.0),
                ..default()
            })
            .with_children(|row| {
                let bomb = || {
                    (
                        MenuDeco::Bomb,
                        atlas_image(&sprites.fx, &sprites.fx_layout, 72.0, Color::WHITE),
                    )
                };
                row.spawn(bomb());
                row.spawn((MenuDeco::Title, text("BOMBER JACK", 64.0, ACCENT)));
                row.spawn(bomb());
            });
            root.spawn((
                text("a 10-player arena bombing game", 18.0, DIM),
                Node {
                    margin: UiRect::bottom(Val::Px(24.0)),
                    ..default()
                },
            ));
            root.spawn(Node {
                column_gap: Val::Px(6.0),
                margin: UiRect::bottom(Val::Px(16.0)),
                ..default()
            })
            .with_children(|row| {
                for (i, &color) in PLAYER_COLORS.iter().enumerate() {
                    row.spawn((
                        MenuDeco::Bomber(i),
                        atlas_image(&sprites.bomber, &sprites.bomber_layout, 48.0, color),
                    ));
                }
            });
            button(root, "Local game", UiAction::Local, true);
            root.spawn(text(
                "P1: Arrows + Space + Enter  |  P2: WASD + LShift + Tab (press LShift in the lobby to join)",
                15.0,
                DIM,
            ));
            root.spawn(text(
                "Menus: Arrows to move, Enter to select, type into the focused field",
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
            root.spawn(Node::default()).with_children(|row| {
                let sound = if sound_on { "Sound: On" } else { "Sound: Off" };
                button(row, sound, UiAction::ToggleSound, true);
                button(row, "Quit", UiAction::Quit, true);
            });
            root.spawn((
                text(status.0.clone(), 18.0, BAD),
                Node {
                    margin: UiRect::top(Val::Px(16.0)),
                    ..default()
                },
            ));
        });
}
