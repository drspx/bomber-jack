//! Screens: main menu, lobby, and the in-match HUD (timer, scores, Hurry Up, win/draw).
//! Each screen is rebuilt from scratch whenever what it shows changes; that's cheap at this size
//! and keeps the code free of per-widget update plumbing.

pub mod hud;
pub mod lobby;
pub mod menu;
pub mod pause;

use bevy::audio::{GlobalVolume, Volume};
use bevy::prelude::*;

use crate::gameplay::audio::{SoundAssets, play};
use crate::gameplay::lobby::{ToggleReady, cycle, list_maps};
use crate::gameplay::{AppState, MatchPhase, Role, restart_round};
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
    ChangeBack(Setting),
    Resume,
    RestartRound,
}

/// Keyboard focus, named by the focused item's `id` so it survives screen rebuilds.
#[derive(Resource, Default)]
pub struct NavFocus(pub Option<UiAction>);

/// A keyboard-focusable widget: `id` names it, `on_enter` fires when Enter is pressed on it.
#[derive(Component, Clone, Copy)]
pub struct NavItem {
    pub id: UiAction,
    pub on_enter: UiAction,
}

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<NavFocus>()
            .add_observer(handle_action)
            .add_systems(OnEnter(AppState::Menu), focus_on(UiAction::Local))
            .add_systems(OnEnter(AppState::Lobby), focus_on(UiAction::ToggleReady))
            .add_systems(
                Update,
                (keyboard_nav, highlight_focus).chain().run_if(
                    |app: Option<Res<State<AppState>>>, phase: Option<Res<State<MatchPhase>>>| {
                        app.is_some_and(|s| matches!(s.get(), AppState::Menu | AppState::Lobby))
                            || phase.is_some_and(|s| matches!(s.get(), MatchPhase::Paused))
                    },
                ),
            )
            .add_plugins((
                menu::MenuPlugin,
                lobby::LobbyUiPlugin,
                hud::HudPlugin,
                pause::PausePlugin,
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
    b.insert(NavItem {
        id: action,
        on_enter: action,
    })
    .observe(
        move |mut click: On<PointerClick>, mut commands: Commands, mut focus: ResMut<NavFocus>| {
            click.propagate(false);
            focus.0 = Some(action);
            commands.trigger(action);
        },
    )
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
pub fn screen_root<S: States>(state: S) -> impl Bundle {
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

fn focus_on(action: UiAction) -> impl Fn(ResMut<NavFocus>) {
    move |mut focus| focus.0 = Some(action)
}

/// Up/Down (and Left/Right) walk the focusable items in reading order, Enter activates the
/// focused one; on a lobby setting Left/Right cycle its value instead.
fn keyboard_nav(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mut focus: ResMut<NavFocus>,
    items: Query<(&NavItem, &UiGlobalTransform)>,
    sounds: Res<SoundAssets>,
) {
    let mut list: Vec<_> = items.iter().map(|(n, t)| (t.translation, *n)).collect();
    if list.is_empty() {
        return;
    }
    // Rounding y keeps side-by-side buttons on one row despite sub-pixel differences.
    list.sort_by(|(a, _), (b, _)| {
        ((a.y / 4.0).round() as i32, a.x)
            .partial_cmp(&((b.y / 4.0).round() as i32, b.x))
            .unwrap()
    });
    let cur = focus
        .0
        .and_then(|id| list.iter().position(|(_, n)| n.id == id));
    let current = cur.map(|i| list[i].1);
    let (left, right) = (
        keys.just_pressed(KeyCode::ArrowLeft),
        keys.just_pressed(KeyCode::ArrowRight),
    );
    let mut step = 0isize;
    if let Some(NavItem {
        id: UiAction::Change(setting),
        ..
    }) = current
    {
        if left {
            commands.trigger(UiAction::ChangeBack(setting));
        }
        if right {
            commands.trigger(UiAction::Change(setting));
        }
    } else {
        step += isize::from(right) - isize::from(left);
    }
    step += isize::from(keys.just_pressed(KeyCode::ArrowDown))
        - isize::from(keys.just_pressed(KeyCode::ArrowUp));
    if step != 0 {
        let n = list.len() as isize;
        let i = match cur {
            Some(i) => (i as isize + step).rem_euclid(n),
            None if step > 0 => 0,
            None => n - 1,
        };
        focus.0 = Some(list[i as usize].1.id);
        play(&mut commands, &sounds.click, 0.2);
    }
    if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter])
        && let Some(item) = current
    {
        commands.trigger(item.on_enter);
    }
}

fn highlight_focus(focus: Res<NavFocus>, mut items: Query<(&NavItem, &mut BorderColor)>) {
    for (item, mut border) in &mut items {
        let want = BorderColor::all(if focus.0 == Some(item.id) {
            ACCENT
        } else {
            BUTTON_HOVER
        });
        if *border != want {
            *border = want;
        }
    }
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
    form: Res<menu::MenuForm>,
    mut focus: ResMut<NavFocus>,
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
            focus.0 = Some(UiAction::Focus(field));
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
        UiAction::Change(setting) | UiAction::ChangeBack(setting) => {
            if *role != Role::Client {
                let forward = matches!(*action, UiAction::Change(_));
                change_setting(&mut settings, setting, forward);
            }
            Ok(())
        }
        UiAction::Resume => {
            commands.set_state(MatchPhase::Running);
            Ok(())
        }
        UiAction::RestartRound => {
            if *role != Role::Client {
                commands.run_system_cached(restart_round);
                commands.set_state(MatchPhase::Running);
            }
            Ok(())
        }
    };
    if let Err(e) = result {
        status.0 = e;
    }
}

pub fn change_setting(s: &mut MatchSettings, setting: Setting, forward: bool) {
    match setting {
        Setting::Map => s.map = cycle(&list_maps(), &s.map, forward),
        Setting::RoundTime => s.round_secs = cycle(&ROUND_SECS_CHOICES, &s.round_secs, forward),
        Setting::SuddenDeath => s.sudden_death = !s.sudden_death,
        Setting::Wins => s.wins_needed = cycle(&WINS_CHOICES, &s.wins_needed, forward),
        Setting::Seats => {
            let seats: Vec<u8> = (MIN_SEATS..=MAX_PLAYERS as u8).collect();
            s.seats = cycle(&seats, &s.seats, forward);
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
        change_setting(&mut s, Setting::RoundTime, true);
        change_setting(&mut s, Setting::Wins, true);
        change_setting(&mut s, Setting::SuddenDeath, true);
        assert_eq!(
            (s.round_secs, s.wins_needed, s.sudden_death),
            (120, 5, false)
        );
        s.seats = 10;
        change_setting(&mut s, Setting::Seats, true);
        assert_eq!(s.seats, MIN_SEATS);
        change_setting(&mut s, Setting::Seats, false);
        assert_eq!(usize::from(s.seats), MAX_PLAYERS);
        assert_eq!(format_clock(179.2), "3:00");
        assert_eq!(format_clock(0.0), "0:00");
    }
}
