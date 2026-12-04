//! Authoritative lobby: seats (bots fill empty ones), readiness, the start countdown and the
//! `LobbyInfo` every lobby screen shows. Network clients only mirror `LobbyInfo`.

use std::collections::HashSet;

use bevy::prelude::*;

use super::player::KEY_BINDINGS;
use super::{AppState, Autopilot, Role, Seat, Seats, authoritative};
use crate::shared::*;

pub const COUNTDOWN_SECS: f32 = 3.0;
/// Autopilot players ready up after this long, so the lobby is visible for a moment.
pub const AUTOPILOT_READY_SECS: f32 = 5.0;

#[derive(Resource, Default)]
pub struct LobbyState {
    pub host_ready: bool,
    /// Network clients (by renet id) that are ready.
    pub ready: HashSet<u64>,
    countdown: Option<f32>,
}

/// Local player (or a client via `ClientMessage::Ready`) toggles readiness.
#[derive(Event)]
pub struct ToggleReady;

/// The player slot this window controls (`None` while a client is connecting).
#[derive(Resource, Default)]
pub struct MySlot(pub Option<u8>);

pub struct LobbyPlugin;

impl Plugin for LobbyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LobbyState>()
            .init_resource::<LobbyInfo>()
            .init_resource::<MatchSettings>()
            .init_resource::<MySlot>()
            .add_observer(host_toggle_ready)
            .add_systems(OnEnter(AppState::Lobby), reset_lobby)
            .add_systems(
                Update,
                (
                    autopilot_ready,
                    p2_join_key.run_if(|role: Res<Role>| *role == Role::Local),
                    (fill_seats, tick_countdown, publish_lobby)
                        .chain()
                        .run_if(authoritative),
                )
                    .run_if(in_state(AppState::Lobby)),
            );
    }
}

/// Trim trailing bots or add bots so there are `n` seats (never removes humans).
pub fn fill_bots(seats: &mut Vec<Seat>, n: usize) {
    let n = n.clamp(1, MAX_PLAYERS);
    while seats.len() > n && seats.last() == Some(&Seat::Bot) {
        seats.pop();
    }
    while seats.len() < n {
        seats.push(Seat::Bot);
    }
}

/// Local games: the second keyboard player takes seat 2 (replacing its bot), or gives it back.
pub fn toggle_keyboard_p2(seats: &mut Vec<Seat>) {
    let p2 = Seat::Human(KEY_BINDINGS[1]);
    if let Some(i) = seats.iter().position(|&s| s == p2) {
        seats[i] = Seat::Bot;
    } else if seats.len() < 2 {
        seats.push(p2);
    } else {
        seats[1] = p2;
    }
}

/// P2's bomb key (Left Shift) joins or leaves; P2 never has to ready up.
fn p2_join_key(keys: Res<ButtonInput<KeyCode>>, mut seats: ResMut<Seats>) {
    if keys.just_pressed(KEY_BINDINGS[1].bomb) {
        toggle_keyboard_p2(&mut seats.0);
    }
}

pub fn roster(seats: &[Seat], lobby: &LobbyState) -> Vec<RosterEntry> {
    seats
        .iter()
        .enumerate()
        .map(|(slot, seat)| {
            let (kind, ready) = match *seat {
                Seat::Human(keys) if keys == KEY_BINDINGS[0] => (SeatKind::Host, lobby.host_ready),
                Seat::Human(_) => (SeatKind::Keyboard, true),
                Seat::Remote(id) => (SeatKind::Remote, lobby.ready.contains(&id)),
                Seat::Bot => (SeatKind::Bot, true),
            };
            RosterEntry {
                slot: slot as u8,
                kind,
                ready,
            }
        })
        .collect()
}

/// Every `.ron` map file in `assets/maps/`, sorted.
pub fn list_maps() -> Vec<String> {
    let dir = bevy::asset::io::file::FileAssetReader::get_base_path()
        .join("assets")
        .join("maps");
    let mut maps: Vec<String> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.to_ascii_lowercase().ends_with(".ron"))
        .collect();
    maps.sort();
    if maps.is_empty() {
        maps.push(MatchSettings::default().map);
    }
    maps
}

/// The next value after `cur` in `choices`, wrapping around.
/// Next (or previous) choice after `cur`, wrapping; an unknown `cur` restarts at the first.
pub fn cycle<T: PartialEq + Clone>(choices: &[T], cur: &T, forward: bool) -> T {
    let n = choices.len();
    let i = choices
        .iter()
        .position(|c| c == cur)
        .map_or(0, |i| if forward { i + 1 } else { i + n - 1 });
    choices[i % n].clone()
}

fn reset_lobby(mut lobby: ResMut<LobbyState>, mut info: ResMut<LobbyInfo>, role: Res<Role>) {
    lobby.host_ready = false;
    lobby.ready.clear();
    lobby.countdown = None;
    if *role != Role::Client {
        // Force a resend so clients coming back from a match switch to the lobby.
        info.set_changed();
    }
}

fn host_toggle_ready(_: On<ToggleReady>, role: Res<Role>, mut lobby: ResMut<LobbyState>) {
    if *role != Role::Client {
        lobby.host_ready = !lobby.host_ready;
    }
}

fn autopilot_ready(
    mut commands: Commands,
    time: Res<Time>,
    autopilot: Res<Autopilot>,
    mut waited: Local<f32>,
    info: Res<LobbyInfo>,
    me: Res<MySlot>,
) {
    if !autopilot.0 {
        return;
    }
    let ready =
        me.0.and_then(|s| info.roster.iter().find(|r| r.slot == s))
            .map(|r| r.ready);
    if ready != Some(false) {
        *waited = 0.0;
        return;
    }
    *waited += time.delta_secs();
    if *waited >= AUTOPILOT_READY_SECS {
        *waited = 0.0;
        commands.trigger(ToggleReady);
    }
}

fn fill_seats(mut seats: ResMut<Seats>, settings: Res<MatchSettings>) {
    let mut s = seats.0.clone();
    fill_bots(&mut s, settings.seats.into());
    if s != seats.0 {
        seats.0 = s;
    }
}

fn tick_countdown(
    time: Res<Time>,
    seats: Res<Seats>,
    mut lobby: ResMut<LobbyState>,
    mut next: ResMut<NextState<AppState>>,
) {
    let all_ready = roster(&seats.0, &lobby).iter().all(|r| r.ready);
    if !all_ready {
        lobby.countdown = None;
        return;
    }
    let left = lobby.countdown.get_or_insert(COUNTDOWN_SECS);
    *left -= time.delta_secs();
    if *left <= 0.0 {
        lobby.countdown = None;
        next.set(AppState::Match);
    }
}

fn publish_lobby(
    seats: Res<Seats>,
    lobby: Res<LobbyState>,
    settings: Res<MatchSettings>,
    mut info: ResMut<LobbyInfo>,
) {
    let new = LobbyInfo {
        roster: roster(&seats.0, &lobby),
        settings: settings.clone(),
        countdown: lobby.countdown.map(|t| t.ceil().max(1.0) as u8),
    };
    if *info != new {
        *info = new;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bots_fill_and_trim_around_humans() {
        let host = Seat::Human(KEY_BINDINGS[0]);
        let mut seats = vec![host];
        fill_bots(&mut seats, 4);
        assert_eq!(seats, vec![host, Seat::Bot, Seat::Bot, Seat::Bot]);
        seats[2] = Seat::Remote(7);
        fill_bots(&mut seats, 2);
        assert_eq!(seats, vec![host, Seat::Bot, Seat::Remote(7)], "humans stay");
        fill_bots(&mut seats, 99);
        assert_eq!(seats.len(), MAX_PLAYERS);
    }

    #[test]
    fn everyone_human_must_ready_up() {
        let seats = vec![
            Seat::Human(KEY_BINDINGS[0]),
            Seat::Human(KEY_BINDINGS[1]),
            Seat::Remote(5),
            Seat::Bot,
        ];
        let mut lobby = LobbyState::default();
        let ready = |l: &LobbyState| {
            roster(&seats, l)
                .iter()
                .map(|r| r.ready)
                .collect::<Vec<_>>()
        };
        assert_eq!(ready(&lobby), vec![false, true, false, true]);
        assert_eq!(roster(&seats, &lobby)[1].kind, SeatKind::Keyboard);
        lobby.host_ready = true;
        lobby.ready.insert(5);
        assert_eq!(ready(&lobby), vec![true; 4]);
    }

    #[test]
    fn keyboard_p2_opts_in_and_out_of_seat_two() {
        let host = Seat::Human(KEY_BINDINGS[0]);
        let p2 = Seat::Human(KEY_BINDINGS[1]);
        let mut seats = vec![host, Seat::Bot, Seat::Bot];
        toggle_keyboard_p2(&mut seats);
        assert_eq!(seats, vec![host, p2, Seat::Bot]);
        assert!(
            roster(&seats, &LobbyState::default())[1].ready,
            "P2 never blocks the start"
        );
        toggle_keyboard_p2(&mut seats);
        assert_eq!(seats, vec![host, Seat::Bot, Seat::Bot]);
        let mut solo = vec![host];
        toggle_keyboard_p2(&mut solo);
        assert_eq!(solo, vec![host, p2]);
    }

    #[test]
    fn settings_cycle_and_maps_are_listed() {
        assert_eq!(cycle(&ROUND_SECS_CHOICES, &180, true), 240);
        assert_eq!(cycle(&ROUND_SECS_CHOICES, &300, true), 60);
        assert_eq!(cycle(&ROUND_SECS_CHOICES, &60, false), 300);
        assert_eq!(
            cycle(&WINS_CHOICES, &7, true),
            1,
            "unknown values restart the cycle"
        );
        assert!(list_maps().contains(&"classic.ron".to_string()));
    }
}
