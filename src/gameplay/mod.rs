pub mod bomb;
pub mod grid;
pub mod player;

use bevy::camera::ScalingMode;
use bevy::prelude::*;

use crate::shared::*;
use grid::{Arena, classic_spawns};
use player::{LocalInput, PassableBombs, Player, SimPos};

/// Everything despawned on round reset.
#[derive(Component)]
pub struct RoundEntity;

const FLOOR_COLOR: Color = Color::srgb(0.18, 0.42, 0.22);
const HARD_COLOR: Color = Color::srgb(0.45, 0.45, 0.5);
const SOFT_COLOR: Color = Color::srgb(0.62, 0.4, 0.2);

/// Phase 1 local prototype: one keyboard-controlled player on a procedural arena.
const LOCAL_PLAYERS: usize = 1;

pub struct GameplayPlugin;

impl Plugin for GameplayPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Time::<Fixed>::from_hz(FIXED_HZ))
            .init_resource::<Arena>()
            .init_resource::<LocalInput>()
            .add_systems(Startup, (setup_camera, start_round))
            .add_systems(
                Update,
                (
                    player::gather_input,
                    reset_round_on_key,
                    player::sync_player_transforms,
                    bomb::pulse_bombs,
                ),
            )
            .add_systems(
                FixedUpdate,
                (
                    bomb::place_bombs,
                    player::move_players,
                    player::update_passable_bombs,
                    bomb::ignite_bombs_in_flames,
                    bomb::tick_bombs,
                    bomb::detonate_bombs,
                    bomb::tick_flames,
                    player::kill_players_in_flames,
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

fn start_round(mut commands: Commands, mut arena: ResMut<Arena>) {
    let spawns = classic_spawns();
    *arena = Arena::generate_classic(&spawns, &mut rand::rng());

    commands.spawn((
        RoundEntity,
        Sprite::from_color(
            FLOOR_COLOR,
            Vec2::new(GRID_WIDTH as f32, GRID_HEIGHT as f32) * TILE_SIZE,
        ),
        Transform::default(),
    ));

    for y in 0..GRID_HEIGHT {
        for x in 0..GRID_WIDTH {
            let cell = IVec2::new(x, y);
            let color = match arena.get(cell) {
                Tile::Floor => continue,
                Tile::HardBlock => HARD_COLOR,
                Tile::SoftBlock => SOFT_COLOR,
            };
            let e = commands
                .spawn((
                    RoundEntity,
                    Sprite::from_color(color, Vec2::splat(TILE_SIZE - 2.0)),
                    Transform::from_translation(cell_to_world(cell).extend(1.0)),
                ))
                .id();
            if arena.get(cell) == Tile::SoftBlock {
                arena.soft_entities.insert(cell, e);
            }
        }
    }

    for (id, &spawn) in spawns.iter().take(LOCAL_PLAYERS).enumerate() {
        let pos = cell_to_world(spawn);
        commands.spawn((
            RoundEntity,
            Player::new(id),
            SimPos::new(pos),
            PassableBombs::default(),
            Sprite::from_color(PLAYER_COLORS[id], Vec2::splat(PLAYER_HITBOX)),
            Transform::from_translation(pos.extend(4.0)),
        ));
    }
}

fn reset_round_on_key(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    round: Query<Entity, With<RoundEntity>>,
    mut input: ResMut<LocalInput>,
    arena: ResMut<Arena>,
) {
    if !keys.just_pressed(KeyCode::KeyR) {
        return;
    }
    for e in &round {
        commands.entity(e).despawn();
    }
    input.bomb_queued = false;
    start_round(commands, arena);
}
