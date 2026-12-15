//! In-match HUD on the arena's top wall row: round clock and score chips, plus the
//! HURRY UP banner and the win/draw scoreboard overlay.

use bevy::prelude::*;

use super::*;
use crate::gameplay::player::{Dead, Player};
use crate::gameplay::round::{
    MATCH_OVER_SECS, ROUND_OVER_SECS, RoundOutcome, RoundState, Scoreboard, hurry_banner,
};

#[derive(Component)]
struct HudRoot;

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, rebuild_hud.run_if(in_state(AppState::Match)));
    }
}

fn rebuild_hud(
    mut commands: Commands,
    round: Res<RoundState>,
    score: Res<Scoreboard>,
    settings: Res<MatchSettings>,
    players: Query<(&Player, Has<Dead>)>,
    roots: Query<Entity, With<HudRoot>>,
    mut shown: Local<String>,
) {
    let mut slots: Vec<(u8, bool)> = players
        .iter()
        .map(|(p, dead)| (p.id as u8, !dead))
        .collect();
    slots.sort();
    let hurry = hurry_banner(&settings, round.time_left) && score.outcome.is_none();
    let clock = format_clock(round.time_left);
    let count = round.countdown.ceil() as u8;
    let key = format!("{clock}|{count}|{slots:?}|{:?}|{hurry}", *score);
    if *shown == key && !roots.is_empty() {
        return;
    }
    *shown = key;
    for e in &roots {
        commands.entity(e).despawn();
    }
    let sudden = crate::gameplay::round::sudden_death_active(&settings, round.time_left);

    commands
        .spawn((
            HudRoot,
            DespawnOnExit(AppState::Match),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|root| {
            // Top bar over the arena's wall row.
            root.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(56.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    padding: UiRect::horizontal(Val::Px(12.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.55)),
            ))
            .with_children(|bar| {
                bar.spawn(Node {
                    column_gap: Val::Px(6.0),
                    ..default()
                })
                .with_children(|chips| {
                    for &(slot, alive) in &slots {
                        let color = player_color(slot);
                        chips
                            .spawn((
                                Node {
                                    padding: UiRect::axes(Val::Px(6.0), Val::Px(2.0)),
                                    border: UiRect::all(Val::Px(2.0)),
                                    ..default()
                                },
                                BorderColor::all(if alive { color } else { DIM }),
                                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.5)),
                            ))
                            .with_child(text(
                                format!("{} {}", player_name(slot), score.wins(slot.into())),
                                18.0,
                                if alive { color } else { DIM },
                            ));
                    }
                });
                bar.spawn(text(
                    format!(
                        "first to {}   {}",
                        score.wins_needed,
                        if sudden { "SUDDEN DEATH" } else { "" }
                    ),
                    16.0,
                    if sudden { BAD } else { DIM },
                ));
                bar.spawn(text(clock, 34.0, if sudden { BAD } else { TEXT }));
            });

            if hurry {
                root.spawn((
                    text("HURRY UP!", 72.0, BAD),
                    Node {
                        margin: UiRect::top(Val::Px(220.0)),
                        ..default()
                    },
                ));
            }

            if round.countdown > 0.0 {
                root.spawn((
                    text(count.to_string(), 120.0, TEXT),
                    Node {
                        margin: UiRect::top(Val::Px(200.0)),
                        ..default()
                    },
                ));
            }

            if let Some(outcome) = score.outcome {
                overlay(root, outcome, &score, &slots);
            }
        });
}

/// The win/draw screen, with the scores so far.
fn overlay(
    root: &mut ChildSpawnerCommands,
    outcome: RoundOutcome,
    score: &Scoreboard,
    slots: &[(u8, bool)],
) {
    let (headline, color) = match (score.champion, outcome) {
        (Some(c), _) => (
            format!("{} WINS THE MATCH!", player_name(c)),
            player_color(c),
        ),
        (None, RoundOutcome::Win(p)) => (
            format!("{} wins the round!", player_name(p)),
            player_color(p),
        ),
        (None, RoundOutcome::Draw) => ("DRAW!".to_string(), ACCENT),
    };
    let next = if score.champion.is_some() {
        format!("Back to the lobby in {MATCH_OVER_SECS:.0} s")
    } else {
        format!("Next round in {ROUND_OVER_SECS:.0} s")
    };
    root.spawn((
        Node {
            margin: UiRect::top(Val::Px(150.0)),
            padding: UiRect::all(Val::Px(24.0)),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(8.0),
            border: UiRect::all(Val::Px(3.0)),
            min_width: Val::Px(460.0),
            ..default()
        },
        BackgroundColor(BG),
        BorderColor::all(color),
    ))
    .with_children(|panel| {
        panel.spawn(text(headline, 44.0, color));
        let mut ranked: Vec<u8> = slots.iter().map(|s| s.0).collect();
        ranked.sort_by_key(|&s| std::cmp::Reverse(score.wins(s.into())));
        panel
            .spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                column_gap: Val::Px(14.0),
                row_gap: Val::Px(4.0),
                max_width: Val::Px(600.0),
                ..default()
            })
            .with_children(|list| {
                for s in ranked {
                    let wins = score.wins(s.into());
                    let plural = if wins == 1 { "" } else { "s" };
                    list.spawn(text(
                        format!("{} {wins} win{plural}", player_name(s)),
                        22.0,
                        player_color(s),
                    ));
                }
            });
        panel.spawn(text(next, 18.0, DIM));
    });
}
