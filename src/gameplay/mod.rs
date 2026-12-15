pub mod animal;
pub mod audio;
pub mod bomb;
pub mod bots;
pub mod grid;
pub mod items;
pub mod lobby;
pub mod map;
pub mod player;
pub mod round;
pub mod sprites;

use bevy::camera::ScalingMode;
use bevy::prelude::*;

use crate::shared::*;
use bots::Bot;
use grid::Arena;
use items::{Powerup, apply_powerup};
use map::MapData;
use player::{
    Human, KEY_BINDINGS, KeyBindings, PassableBombs, Player, PlayerInput, Remote, SimPos,
};
use round::{RoundState, Scoreboard};
use sprites::{ARENA_EXPLOSIVE, ARENA_FLOOR, ARENA_HARD, ARENA_SOFT, BomberAnim, SpriteAssets};

/// Everything despawned on round reset.
#[derive(Component)]
pub struct RoundEntity;

/// Who controls each player slot (index = player id). Applied on every round start.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seat {
    Human(KeyBindings),
    Bot,
    Remote(u64),
}

#[derive(Resource)]
pub struct Seats(pub Vec<Seat>);

impl Default for Seats {
    /// Local mode: P1 on the keyboard (see `player::KEY_BINDINGS`), then 3 bots.
    fn default() -> Self {
        Self(vec![
            Seat::Human(KEY_BINDINGS[0]),
            Seat::Bot,
            Seat::Bot,
            Seat::Bot,
        ])
    }
}

/// Bumped on every round start; the server re-sends full state when it changes.
#[derive(Resource, Default)]
pub struct Round(pub u32);

/// Menu -> lobby -> match (-> lobby after the match is decided).
#[derive(States, Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AppState {
    #[default]
    Menu,
    Lobby,
    Match,
}

#[derive(SubStates, Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[source(AppState = AppState::Match)]
pub enum MatchPhase {
    #[default]
    Running,
    Paused,
}

/// What this window is. Local and Host run the simulation; a Client only mirrors the server.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    #[default]
    Local,
    Host,
    Client,
}

pub fn authoritative(role: Res<Role>) -> bool {
    *role != Role::Client
}

/// Test aid: a bot drives this window's player (host slot 0, or a client's seat) and readies up.
#[derive(Resource, Default)]
pub struct Autopilot(pub bool);

/// The authoritative fixed-tick simulation (local and host, during a match only).
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct SimSet;

pub struct GameplayPlugin;

impl Plugin for GameplayPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Time::<Fixed>::from_hz(FIXED_HZ))
            .init_state::<AppState>()
            .add_sub_state::<MatchPhase>()
            .insert_resource(load_map(&MatchSettings::default().map))
            .init_resource::<Arena>()
            .init_resource::<SpriteAssets>()
            .init_resource::<Seats>()
            .init_resource::<Round>()
            .init_resource::<Role>()
            .init_resource::<Autopilot>()
            .init_resource::<RoundState>()
            .init_resource::<Scoreboard>()
            .add_plugins((audio::AudioPlugin, lobby::LobbyPlugin))
            .configure_sets(
                FixedUpdate,
                SimSet
                    .run_if(in_state(AppState::Match))
                    .run_if(round_live)
                    .run_if(authoritative),
            )
            .add_systems(
                FixedUpdate,
                tick_countdown
                    .run_if(in_state(AppState::Match))
                    .run_if(in_state(MatchPhase::Running))
                    .run_if(authoritative),
            )
            .add_systems(Startup, setup_camera)
            .add_systems(
                Update,
                (
                    fit_camera,
                    player::gather_input,
                    player::sync_player_transforms,
                    sprites::animate_players,
                    sprites::animate_bombs,
                    sprites::animate_flames,
                    animal::animate_animals,
                    round::animate_walls,
                    in_game_pause_menu_on_key
                        .run_if(in_state(AppState::Match))
                        .run_if(authoritative),
                ),
            )
            .add_systems(OnEnter(AppState::Match), begin_match.run_if(authoritative))
            .add_systems(OnExit(AppState::Match), end_match)
            .add_systems(
                FixedUpdate,
                (
                    (
                        bots::bot_think,
                        bomb::player_actions,
                        player::move_players,
                        animal::move_animals,
                        animal::animal_attacks,
                        bomb::kick_bombs,
                        player::update_passable_bombs,
                        bomb::move_bombs,
                    )
                        .chain(),
                    (
                        bomb::ignite_bombs_in_flames,
                        bomb::tick_bombs,
                        bomb::detonate_bombs,
                        bomb::tick_flames,
                        items::burn_items,
                        items::pickup_items,
                        items::tick_diseases,
                        items::spread_diseases,
                        player::kill_players_in_flames,
                        animal::kill_animals_in_flames,
                    )
                        .chain(),
                    round::tick_round,
                )
                    .chain()
                    .in_set(SimSet),
            );
    }
}

fn tick_countdown(
    mut round: ResMut<RoundState>,
    time: Res<Time>,
    mut inputs: Query<&mut PlayerInput>,
) {
    // Presses are latched until the simulation consumes them; drop any made while frozen.
    if round.countdown > 0.0 {
        for mut input in &mut inputs {
            input.bomb = false;
            input.action = false;
        }
    }
    round.tick_countdown(time.delta_secs());
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

/// Zoom so the whole arena fits the window (`audio::shake_camera` keeps it centered).
fn fit_camera(arena: Res<Arena>, mut cameras: Query<&mut Projection, With<Camera2d>>) {
    if !arena.is_changed() || arena.size == IVec2::ZERO {
        return;
    }
    let scaling_mode = ScalingMode::AutoMin {
        min_width: arena.size.x as f32 * TILE_SIZE,
        min_height: arena.size.y as f32 * TILE_SIZE,
    };
    for mut projection in &mut cameras {
        if let Projection::Orthographic(ortho) = &mut *projection {
            ortho.scaling_mode = scaling_mode;
        }
    }
}

/// Read a map from `assets/maps/`, falling back to the built-in Classic layout.
pub fn load_map(file: &str) -> MapData {
    let full = bevy::asset::io::file::FileAssetReader::get_base_path()
        .join("assets")
        .join("maps")
        .join(file);
    let map = std::fs::read_to_string(&full)
        .map_err(|e| e.to_string())
        .and_then(|text| text.parse::<MapData>());
    match map {
        Ok(map) => {
            info!("Loaded map `{}` from {}", map.name, full.display());
            map
        }
        Err(e) => {
            warn!(
                "Failed to load {}: {e}; using built-in Classic map",
                full.display()
            );
            MapData::default()
        }
    }
}

/// Floor, pillar and soft-block sprites for the current arena (soft blocks are indexed for removal).
pub fn spawn_arena(commands: &mut Commands, arena: &mut Arena, sprites: &SpriteAssets) {
    arena.soft_entities.clear();
    for cell in arena.cells() {
        let pos = cell_to_world(cell);
        let tile = arena.get(cell);
        if tile != Tile::HardBlock {
            commands.spawn((
                RoundEntity,
                sprites.tile(ARENA_FLOOR),
                Transform::from_translation(pos.extend(0.0)),
            ));
        }
        let index = match tile {
            Tile::Floor => continue,
            Tile::HardBlock => ARENA_HARD,
            Tile::SoftBlock => ARENA_SOFT,
            Tile::ExplosiveBlock => ARENA_EXPLOSIVE,
        };
        let e = commands
            .spawn((
                RoundEntity,
                sprites.tile(index),
                Transform::from_translation(pos.extend(1.0)),
            ))
            .id();
        if tile.is_soft() {
            arena.soft_entities.insert(cell, e);
        }
    }
}

/// The rendered part of a player (shared by the simulation and network clients).
pub fn spawn_player<'a>(
    commands: &'a mut Commands,
    sprites: &SpriteAssets,
    player: Player,
    pos: Vec2,
) -> EntityCommands<'a> {
    commands.spawn((
        RoundEntity,
        SimPos::new(pos),
        BomberAnim::default(),
        sprites.bomber(player.id),
        Transform::from_translation(pos.extend(4.0)),
        player,
    ))
}

/// A simulated player at its map spawn, with born-with power-ups and its controller.
pub fn spawn_seat(
    commands: &mut Commands,
    sprites: &SpriteAssets,
    map: &MapData,
    id: usize,
    seat: Seat,
) {
    let Some(&spawn) = map.spawns.get(id) else {
        warn!("Map has no spawn point for player {id}");
        return;
    };
    let mut rng = rand::rng();
    let mut player = Player::new(id);
    for (kind, rule) in Powerup::ALL.into_iter().zip(&map.powerups) {
        for _ in 0..rule.start {
            apply_powerup(&mut player, kind, &map.powerups, &mut rng);
        }
    }
    let mut e = spawn_player(commands, sprites, player, cell_to_world(spawn));
    e.insert((PassableBombs::default(), PlayerInput::default()));
    match seat {
        Seat::Human(keys) => e.insert(Human {
            keys,
            held: Vec::new(),
        }),
        Seat::Bot => e.insert(Bot::default()),
        Seat::Remote(client_id) => e.insert(Remote::new(client_id)),
    };
}

fn start_round(
    mut commands: Commands,
    mut arena: ResMut<Arena>,
    map: Res<MapData>,
    mut sprites: ResMut<SpriteAssets>,
    seats: Res<Seats>,
    autopilot: Res<Autopilot>,
    settings: Res<MatchSettings>,
    mut round: ResMut<Round>,
    mut state: ResMut<RoundState>,
    mut score: ResMut<Scoreboard>,
) {
    sprites.use_theme(&map.theme);
    *arena = Arena::from_map(&map, &mut rand::rng());
    spawn_arena(&mut commands, &mut arena, &sprites);
    animal::spawn_animals(&mut commands, &sprites, &map);
    for (id, &seat) in seats.0.iter().enumerate() {
        let seat = match seat {
            Seat::Human(keys) if autopilot.0 && keys == KEY_BINDINGS[0] => Seat::Bot,
            seat => seat,
        };
        spawn_seat(&mut commands, &sprites, &map, id, seat);
    }
    round.0 += 1;
    *state = RoundState::new(settings.round_secs);
    score.outcome = None;
}

pub fn round_live(state: Res<RoundState>, current_state: Option<Res<State<MatchPhase>>>) -> bool {
    current_state.is_some_and(|p| *p.get() == MatchPhase::Running) && state.countdown <= 0.0
}

/// Despawn the current round and start a fresh one.
pub fn restart_round(
    mut commands: Commands,
    round_entities: Query<Entity, With<RoundEntity>>,
    arena: ResMut<Arena>,
    map: Res<MapData>,
    sprites: ResMut<SpriteAssets>,
    seats: Res<Seats>,
    autopilot: Res<Autopilot>,
    settings: Res<MatchSettings>,
    round: ResMut<Round>,
    state: ResMut<RoundState>,
    score: ResMut<Scoreboard>,
) {
    for e in &round_entities {
        commands.entity(e).despawn();
    }
    start_round(
        commands, arena, map, sprites, seats, autopilot, settings, round, state, score,
    );
}

/// Fresh scores and the chosen map, then the first round.
fn begin_match(mut commands: Commands, settings: Res<MatchSettings>) {
    info!(
        "Match start: {} · {} s rounds · sudden death {} · first to {}",
        settings.map, settings.round_secs, settings.sudden_death, settings.wins_needed
    );
    commands.insert_resource(load_map(&settings.map));
    commands.insert_resource(Scoreboard::new(settings.wins_needed));
    commands.run_system_cached(restart_round);
}

/// Leaving a match (to the lobby or the menu) clears the arena on every role.
pub fn end_match(
    mut commands: Commands,
    round_entities: Query<Entity, With<RoundEntity>>,
    mut state: ResMut<RoundState>,
) {
    for e in &round_entities {
        commands.entity(e).despawn();
    }
    *state = RoundState::default();
}

fn in_game_pause_menu_on_key(
    keys: Res<ButtonInput<KeyCode>>,
    current_state: Res<State<MatchPhase>>,
    mut next_state: ResMut<NextState<MatchPhase>>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        match current_state.get() {
            MatchPhase::Running => next_state.set(MatchPhase::Paused),
            MatchPhase::Paused => next_state.set(MatchPhase::Running),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    #[test]
    fn countdown_drops_latched_presses_until_live() {
        let mut world = World::new();
        world.insert_resource(Time::<()>::default());
        world.insert_resource(RoundState::new(60));
        let e = world
            .spawn(PlayerInput {
                dir: None,
                bomb: true,
                action: true,
            })
            .id();
        world.run_system_once(tick_countdown).unwrap();
        let input = world.get::<PlayerInput>(e).unwrap();
        assert!(!input.bomb && !input.action);

        world.resource_mut::<RoundState>().countdown = 0.0;
        world.get_mut::<PlayerInput>(e).unwrap().bomb = true;
        world.run_system_once(tick_countdown).unwrap();
        assert!(world.get::<PlayerInput>(e).unwrap().bomb);
    }
}
