pub mod bomb;
pub mod bots;
pub mod grid;
pub mod items;
pub mod player;
pub mod scheme;
pub mod sprites;

use bevy::camera::ScalingMode;
use bevy::prelude::*;

use crate::shared::*;
use bots::Bot;
use grid::Arena;
use items::{Powerup, apply_powerup};
use player::{Human, KEY_BINDINGS, PassableBombs, Player, PlayerInput, SimPos};
use scheme::SchemeData;
use sprites::{ARENA_FLOOR, ARENA_HARD, ARENA_SOFT, BomberAnim, SpriteAssets};

/// Everything despawned on round reset.
#[derive(Component)]
pub struct RoundEntity;

/// Shared-keyboard players (see `player::KEY_BINDINGS`), followed by AI bots.
const LOCAL_PLAYERS: usize = 2;
const BOT_PLAYERS: usize = 2;

const SCHEME_PATH: &str = "maps/classic.sch";

pub struct GameplayPlugin;

impl Plugin for GameplayPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Time::<Fixed>::from_hz(FIXED_HZ))
            .insert_resource(load_scheme(SCHEME_PATH))
            .init_resource::<Arena>()
            .init_resource::<SpriteAssets>()
            .add_systems(Startup, (setup_camera, start_round))
            .add_systems(
                Update,
                (
                    player::gather_input,
                    reset_round_on_key,
                    player::sync_player_transforms,
                    sprites::animate_players,
                    sprites::animate_bombs,
                    sprites::animate_flames,
                ),
            )
            .add_systems(
                FixedUpdate,
                (
                    (
                        bots::bot_think,
                        bomb::player_actions,
                        player::move_players,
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
                    )
                        .chain(),
                )
                    .chain(),
            );
    }
}

fn setup_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin {
                min_width: GRID_WIDTH as f32 * TILE_SIZE,
                min_height: GRID_HEIGHT as f32 * TILE_SIZE,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));
}

/// Read a scheme from the asset directory, falling back to the built-in Classic layout.
fn load_scheme(path: &str) -> SchemeData {
    let full = bevy::asset::io::file::FileAssetReader::get_base_path()
        .join("assets")
        .join(path);
    let scheme = std::fs::read_to_string(&full)
        .map_err(|e| e.to_string())
        .and_then(|text| text.parse::<SchemeData>());
    match scheme {
        Ok(scheme) => {
            info!("Loaded scheme `{}` from {}", scheme.name, full.display());
            scheme
        }
        Err(e) => {
            warn!(
                "Failed to load {}: {e}; using built-in Classic scheme",
                full.display()
            );
            SchemeData::default()
        }
    }
}

fn start_round(
    mut commands: Commands,
    mut arena: ResMut<Arena>,
    scheme: Res<SchemeData>,
    sprites: Res<SpriteAssets>,
) {
    *arena = Arena::from_scheme(&scheme, &mut rand::rng());

    for y in 0..GRID_HEIGHT {
        for x in 0..GRID_WIDTH {
            let cell = IVec2::new(x, y);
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
            };
            let e = commands
                .spawn((
                    RoundEntity,
                    sprites.tile(index),
                    Transform::from_translation(pos.extend(1.0)),
                ))
                .id();
            if tile == Tile::SoftBlock {
                arena.soft_entities.insert(cell, e);
            }
        }
    }

    let mut rng = rand::rng();
    for (id, spawn) in scheme
        .world_spawns()
        .into_iter()
        .take(LOCAL_PLAYERS + BOT_PLAYERS)
        .enumerate()
    {
        let mut player = Player::new(id);
        for (kind, rule) in Powerup::ALL.into_iter().zip(&scheme.powerups) {
            for _ in 0..rule.born_with {
                apply_powerup(&mut player, kind, &scheme.powerups, &mut rng);
            }
        }
        let pos = cell_to_world(spawn);
        let mut e = commands.spawn((
            RoundEntity,
            player,
            SimPos::new(pos),
            PassableBombs::default(),
            PlayerInput::default(),
            BomberAnim::default(),
            sprites.bomber(id),
            Transform::from_translation(pos.extend(4.0)),
        ));
        match KEY_BINDINGS.get(id).filter(|_| id < LOCAL_PLAYERS) {
            Some(&keys) => e.insert(Human {
                keys,
                held: Vec::new(),
            }),
            None => e.insert(Bot::default()),
        };
    }
}

fn reset_round_on_key(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    round: Query<Entity, With<RoundEntity>>,
    arena: ResMut<Arena>,
    scheme: Res<SchemeData>,
    sprites: Res<SpriteAssets>,
) {
    if !keys.just_pressed(KeyCode::KeyR) {
        return;
    }
    for e in &round {
        commands.entity(e).despawn();
    }
    start_round(commands, arena, scheme, sprites);
}
