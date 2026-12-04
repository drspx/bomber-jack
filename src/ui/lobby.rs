//! Lobby screen: roster with bomber previews, match settings (editable by the host), ready-up.

use bevy::prelude::*;

use super::*;
use crate::gameplay::lobby::MySlot;
use crate::gameplay::sprites::SpriteAssets;
use crate::network::SessionLabel;

#[derive(Component)]
struct LobbyRoot;

pub struct LobbyUiPlugin;

impl Plugin for LobbyUiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (lobby_keys, rebuild_lobby).run_if(in_state(AppState::Lobby)),
        );
    }
}

/// Enter toggles ready, Escape leaves.
fn lobby_keys(mut commands: Commands, keys: Res<ButtonInput<KeyCode>>) {
    if keys.just_pressed(KeyCode::Enter) {
        commands.trigger(UiAction::ToggleReady);
    }
    if keys.just_pressed(KeyCode::Escape) {
        commands.trigger(UiAction::Leave);
    }
}

fn kind_label(kind: SeatKind, role: Role, slot: u8) -> &'static str {
    match (kind, role) {
        (SeatKind::Host, Role::Local) => "Player 1 (keyboard)",
        (SeatKind::Host, _) => "Host",
        (SeatKind::Keyboard, _) => "Player 2 (keyboard)",
        (SeatKind::Remote, _) => "Network player",
        (SeatKind::Bot, Role::Local) if slot == 1 => "Bot (P2: press LShift to join)",
        (SeatKind::Bot, _) => "Bot",
    }
}

fn rebuild_lobby(
    mut commands: Commands,
    info: Res<LobbyInfo>,
    me: Res<MySlot>,
    role: Res<Role>,
    label: Res<SessionLabel>,
    sprites: Res<SpriteAssets>,
    roots: Query<Entity, With<LobbyRoot>>,
    mut shown: Local<String>,
) {
    let key = format!("{:?}|{:?}|{:?}|{}", *info, me.0, *role, label.0);
    if *shown == key && !roots.is_empty() {
        return;
    }
    *shown = key;
    for e in &roots {
        commands.entity(e).despawn();
    }
    let host = *role != Role::Client;
    let my_ready =
        me.0.and_then(|s| info.roster.iter().find(|r| r.slot == s))
            .map(|r| r.ready);
    let s = &info.settings;
    let settings_rows = [
        (
            "Map",
            s.map.trim_end_matches(".sch").to_string(),
            Setting::Map,
        ),
        (
            "Round time",
            format_clock(f32::from(s.round_secs)),
            Setting::RoundTime,
        ),
        (
            "Sudden Death",
            if s.sudden_death { "On" } else { "Off" }.to_string(),
            Setting::SuddenDeath,
        ),
        (
            "Wins to take the match",
            s.wins_needed.to_string(),
            Setting::Wins,
        ),
        (
            "Seats (bots fill the rest)",
            s.seats.to_string(),
            Setting::Seats,
        ),
    ];

    commands
        .spawn((LobbyRoot, screen_root(AppState::Lobby)))
        .with_children(|root| {
            root.spawn(text("LOBBY", 48.0, ACCENT));
            root.spawn(text(label.0.clone(), 18.0, DIM));
            root.spawn(Node {
                column_gap: Val::Px(24.0),
                margin: UiRect::vertical(Val::Px(12.0)),
                ..default()
            })
            .with_children(|cols| {
                // Roster.
                cols.spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::all(Val::Px(12.0)),
                        row_gap: Val::Px(2.0),
                        width: Val::Px(400.0),
                        ..default()
                    },
                    BackgroundColor(PANEL),
                ))
                .with_children(|list| {
                    list.spawn(text("Players", 22.0, TEXT));
                    for r in &info.roster {
                        let you = me.0 == Some(r.slot);
                        list.spawn(Node {
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(10.0),
                            height: Val::Px(40.0),
                            ..default()
                        })
                        .with_children(|row| {
                            row.spawn((
                                ImageNode::from_atlas_image(
                                    sprites.bomber.clone(),
                                    TextureAtlas {
                                        layout: sprites.bomber_layout.clone(),
                                        index: 0,
                                    },
                                )
                                .with_color(player_color(r.slot)),
                                Node {
                                    width: Val::Px(36.0),
                                    height: Val::Px(36.0),
                                    ..default()
                                },
                                Pickable::IGNORE,
                            ));
                            row.spawn((
                                text(player_name(r.slot), 20.0, player_color(r.slot)),
                                Node {
                                    width: Val::Px(36.0),
                                    ..default()
                                },
                            ));
                            row.spawn((
                                text(
                                    format!(
                                        "{}{}",
                                        kind_label(r.kind, *role, r.slot),
                                        if you { " (you)" } else { "" }
                                    ),
                                    18.0,
                                    if you { ACCENT } else { TEXT },
                                ),
                                Node {
                                    flex_grow: 1.0,
                                    ..default()
                                },
                            ));
                            let (mark, color) = match (r.kind, r.ready) {
                                (SeatKind::Bot, _) => ("", DIM),
                                (SeatKind::Keyboard, _) => ("JOINED", GOOD),
                                (_, true) => ("READY", GOOD),
                                (_, false) => ("not ready", BAD),
                            };
                            row.spawn(text(mark, 16.0, color));
                        });
                    }
                });
                // Settings.
                cols.spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::all(Val::Px(12.0)),
                        row_gap: Val::Px(4.0),
                        width: Val::Px(400.0),
                        ..default()
                    },
                    BackgroundColor(PANEL),
                ))
                .with_children(|panel| {
                    panel.spawn(text(
                        if host {
                            "Match settings (click to change)"
                        } else {
                            "Match settings (host decides)"
                        },
                        22.0,
                        TEXT,
                    ));
                    for (name, value, setting) in settings_rows {
                        panel
                            .spawn(Node {
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::SpaceBetween,
                                ..default()
                            })
                            .with_children(|row| {
                                row.spawn(text(name, 18.0, DIM));
                                button(row, value, UiAction::Change(setting), host);
                            });
                    }
                });
            });

            let status = match (info.countdown, my_ready) {
                (Some(n), _) => format!("Starting in {n}..."),
                (None, Some(false)) if *role == Role::Local => {
                    "Press Enter (or Ready) to start - P2 can join with Left Shift".into()
                }
                (None, Some(false)) => "Press Ready (or Enter) when you are set".into(),
                (None, Some(true)) => "Waiting for the other players to ready up...".into(),
                (None, None) => "Joining...".into(),
            };
            root.spawn(text(
                status,
                24.0,
                if info.countdown.is_some() {
                    ACCENT
                } else {
                    TEXT
                },
            ));
            root.spawn(Node {
                column_gap: Val::Px(12.0),
                margin: UiRect::top(Val::Px(8.0)),
                ..default()
            })
            .with_children(|row| {
                let ready_label = if my_ready == Some(true) {
                    "Unready"
                } else {
                    "Ready"
                };
                button(row, ready_label, UiAction::ToggleReady, my_ready.is_some());
                button(row, "Leave", UiAction::Leave, true);
            });
        });
}
