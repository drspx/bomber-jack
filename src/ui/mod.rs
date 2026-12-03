//! Screens: main menu, lobby, and the in-match HUD (timer, scores, Hurry Up, win/draw).
//! Each screen is rebuilt from scratch whenever what it shows changes; that's cheap at this size
//! and keeps the code free of per-widget update plumbing.

pub mod hud;
pub mod lobby;
pub mod menu;

use bevy::audio::{GlobalVolume, Volume};
use bevy::prelude::*;

use crate::gameplay::audio::{SoundAssets, play};
use crate::gameplay::lobby::{ToggleReady, cycle, list_maps};
use crate::gameplay::{AppState, Role};
use crate::network::{self, MenuStatus, client, server};
use crate::shared::*;

pub const BG: Color = Color::srgba(0.04, 0.04, 0.07, 0.94);
pub const PANEL: Color = Color::srgb(0.11, 0.11, 0.17);
pub const BUTTON: Color = Color::srgb(0.2, 0.22, 0.34);
pub const BUTTON_HOVER: Color = Color::srgb(0.32, 0.36, 0.55);
pub const BUTTON_OFF: Color = Color::srgb(0.14, 0.14, 0.18);
pub const TEXT: Color = Color::srgb(0.93, 0.93, 0.96);
pub const DIM: Color = Color::srgb(0.6, 0.6, 0.7);
pub const ACCENT: Color = Color::srgb(1.0, 0.78, 0.2);
pub const GOOD: Color = Color::srgb(0.35, 0.9, 0.45);
pub const BAD: Color = Color::srgb(1.0, 0.4, 0.35);

/// Fewest seats a match can have (one-player rounds could only end on time).
pub const MIN_SEATS: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Port,
    Address,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setting {
    Map,
    RoundTime,
    SuddenDeath,
    Wins,
    Seats,
}

#[derive(Event, Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiAction {
    Local,
    Host,
    Join,
    Quit,
    ToggleSound,
    Focus(Field),
    ToggleReady,
    Leave,
    Change(Setting),
}

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(handle_action).add_plugins((
            menu::MenuPlugin,
            lobby::LobbyUiPlugin,
            hud::HudPlugin,
        ));
    }
}

pub fn text(s: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(s),
        TextFont::from_font_size(size),
        TextColor(color),
        Pickable::IGNORE,
    )
}

/// A clickable button that fires `action` (or a greyed-out label when `enabled` is false).
pub fn button(
    parent: &mut ChildSpawnerCommands,
    label: impl Into<String>,
    action: UiAction,
    enabled: bool,
) {
    let mut b = parent.spawn((
        Node {
            padding: UiRect::axes(Val::Px(18.0), Val::Px(8.0)),
            margin: UiRect::all(Val::Px(4.0)),
            justify_content: JustifyContent::Center,
            border: UiRect::all(Val::Px(2.0)),
            ..default()
        },
        BackgroundColor(if enabled { BUTTON } else { BUTTON_OFF }),
        BorderColor::all(if enabled { BUTTON_HOVER } else { BUTTON_OFF }),
    ));
    b.with_child(text(label, 22.0, if enabled { TEXT } else { DIM }));
    if !enabled {
        return;
    }
    b.observe(move |mut click: On<PointerClick>, mut commands: Commands| {
        click.propagate(false);
        commands.trigger(action);
    })
    .observe(
        |over: On<PointerOver>, mut q: Query<&mut BackgroundColor>| {
            if let Ok(mut bg) = q.get_mut(over.entity) {
                bg.0 = BUTTON_HOVER;
            }
        },
    )
    .observe(|out: On<PointerOut>, mut q: Query<&mut BackgroundColor>| {
        if let Ok(mut bg) = q.get_mut(out.entity) {
            bg.0 = BUTTON;
        }
    });
}

/// Full-window root that disappears when leaving `state`.
pub fn screen_root(state: AppState) -> impl Bundle {
    (
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: Val::Px(6.0),
            ..default()
        },
        BackgroundColor(BG),
        DespawnOnExit(state),
    )
}

pub fn player_name(slot: u8) -> String {
    format!("P{}", slot + 1)
}

pub fn player_color(slot: u8) -> Color {
    PLAYER_COLORS[usize::from(slot) % MAX_PLAYERS]
}

fn handle_action(
    action: On<UiAction>,
    mut commands: Commands,
    mut form: ResMut<menu::MenuForm>,
    mut status: ResMut<MenuStatus>,
    role: Res<Role>,
    mut settings: ResMut<MatchSettings>,
    sounds: Res<SoundAssets>,
    mut volume: ResMut<GlobalVolume>,
    mut exit: MessageWriter<AppExit>,
) {
    play(&mut commands, &sounds.click, 0.4);
    let result = match *action {
        UiAction::Local => {
            network::start_local(&mut commands);
            Ok(())
        }
        UiAction::Host => form
            .port
            .trim()
            .parse::<u16>()
            .map_err(|_| format!("Bad port `{}`", form.port))
            .and_then(|port| server::start(&mut commands, port)),
        UiAction::Join => network::parse_addr(form.address.trim())
            .and_then(|addr| client::connect(&mut commands, addr, false)),
        UiAction::Quit => {
            exit.write(AppExit::Success);
            Ok(())
        }
        UiAction::ToggleSound => {
            let on = volume.volume.to_linear() > 0.0;
            volume.volume = Volume::Linear(if on { 0.0 } else { 1.0 });
            Ok(())
        }
        UiAction::Focus(field) => {
            form.focus = Some(field);
            Ok(())
        }
        UiAction::ToggleReady => {
            commands.trigger(ToggleReady);
            Ok(())
        }
        UiAction::Leave => {
            commands.set_state(AppState::Menu);
            Ok(())
        }
        UiAction::Change(setting) => {
            if *role != Role::Client {
                change_setting(&mut settings, setting);
            }
            Ok(())
        }
    };
    if let Err(e) = result {
        status.0 = e;
    }
}

pub fn change_setting(s: &mut MatchSettings, setting: Setting) {
    match setting {
        Setting::Map => s.map = cycle(&list_maps(), &s.map),
        Setting::RoundTime => s.round_secs = cycle(&ROUND_SECS_CHOICES, &s.round_secs),
        Setting::SuddenDeath => s.sudden_death = !s.sudden_death,
        Setting::Wins => s.wins_needed = cycle(&WINS_CHOICES, &s.wins_needed),
        Setting::Seats => {
            s.seats = if usize::from(s.seats) >= MAX_PLAYERS {
                MIN_SEATS
            } else {
                s.seats + 1
            }
        }
    }
}

pub fn format_clock(secs: f32) -> String {
    let s = secs.max(0.0).ceil() as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_cycle_through_their_choices() {
        let mut s = MatchSettings::default();
        change_setting(&mut s, Setting::RoundTime);
        change_setting(&mut s, Setting::Wins);
        change_setting(&mut s, Setting::SuddenDeath);
        assert_eq!(
            (s.round_secs, s.wins_needed, s.sudden_death),
            (240, 5, false)
        );
        s.seats = 10;
        change_setting(&mut s, Setting::Seats);
        assert_eq!(s.seats, MIN_SEATS);
        assert_eq!(format_clock(179.2), "3:00");
        assert_eq!(format_clock(0.0), "0:00");
    }
}
