//! Sprite-sheet handles, atlas indices (see `assets/sprites/MANIFEST.md`) and animation systems.

use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, PI};

use bevy::prelude::*;

use super::bomb::{Bomb, BombMotion, Flame};
use super::grid::FlamePart;
use super::items::Powerup;
use super::map::POWERUP_KINDS;
use super::player::{Dead, Player, SimPos};
use crate::shared::*;

const FRAME: u32 = 64;
const ITEM_FRAME: u32 = 48;

pub const ARENA_FLOOR: usize = 0;
pub const ARENA_HARD: usize = 1;
pub const ARENA_SOFT: usize = 2;
pub const ARENA_EXPLOSIVE: usize = 3;
const ARENA_TILES: u32 = 4;

/// Arena tilesets (`assets/sprites/arena_<theme>.png`) selected by a map's `theme`.
pub const THEMES: [&str; 9] = [
    "classic",
    "park",
    "ice",
    "lava",
    "keg",
    "track",
    "jungle",
    "gladiator",
    "pacman",
];

/// Animal sheets (`dog_sheet.png`, `lion_sheet.png`, `gorilla_sheet.png`) share one layout.
const ANIMAL_COLS: u32 = 4;
const ANIMAL_ROWS: u32 = 6;

pub const BOMBER_COLS: usize = 6;
const BOMBER_IDLE_ROW: usize = 0;
const BOMBER_DEATH_ROW: usize = 5;
const BOMBER_DEATH_FRAMES: usize = 6;
pub const WALK_FRAMES: usize = 4;

pub const FX_COLS: usize = 4;
pub const FX_BOMB_ROW: usize = 0;
const FX_CENTER_ROW: usize = 1;
const FX_BEAM_ROW: usize = 2;
const FX_TIP_ROW: usize = 3;
pub const FX_FRAMES: usize = 4;

const IDLE_FPS: f32 = 5.0;
pub const WALK_FPS: f32 = 10.0;
const DEATH_FRAME_SECS: f32 = 0.12;

#[derive(Resource)]
pub struct SpriteAssets {
    /// The current round's tileset (one of `themes`).
    pub arena: Handle<Image>,
    pub themes: HashMap<String, Handle<Image>>,
    pub arena_layout: Handle<TextureAtlasLayout>,
    pub bomber: Handle<Image>,
    pub bomber_layout: Handle<TextureAtlasLayout>,
    pub fx: Handle<Image>,
    pub fx_layout: Handle<TextureAtlasLayout>,
    pub items: Handle<Image>,
    pub items_layout: Handle<TextureAtlasLayout>,
    /// Indexed by `Species as usize`.
    pub animals: [Handle<Image>; 4],
    pub animal_layout: Handle<TextureAtlasLayout>,
}

impl FromWorld for SpriteAssets {
    fn from_world(world: &mut World) -> Self {
        let server = world.resource::<AssetServer>();
        let themes: HashMap<String, Handle<Image>> = THEMES
            .iter()
            .map(|t| (t.to_string(), server.load(format!("sprites/arena_{t}.png"))))
            .collect();
        let (bomber, fx, items) = (
            server.load("sprites/bomber_base.png"),
            server.load("sprites/fx_sheet.png"),
            server.load("sprites/items_sheet.png"),
        );
        let animals = ["dog", "lion", "gorilla", "ghost"]
            .map(|a| server.load(format!("sprites/{a}_sheet.png")));
        let mut layouts = world.resource_mut::<Assets<TextureAtlasLayout>>();
        let mut grid = |frame, cols, rows| {
            layouts.add(TextureAtlasLayout::from_grid(
                UVec2::splat(frame),
                cols,
                rows,
                None,
                None,
            ))
        };
        Self {
            arena_layout: grid(FRAME, ARENA_TILES, 1),
            bomber_layout: grid(FRAME, BOMBER_COLS as u32, 6),
            fx_layout: grid(FRAME, FX_COLS as u32, 4),
            items_layout: grid(ITEM_FRAME, POWERUP_KINDS as u32, 1),
            animal_layout: grid(FRAME, ANIMAL_COLS, ANIMAL_ROWS),
            arena: themes["classic"].clone(),
            themes,
            animals,
            bomber,
            fx,
            items,
        }
    }
}

impl SpriteAssets {
    fn sprite(image: &Handle<Image>, layout: &Handle<TextureAtlasLayout>, index: usize) -> Sprite {
        let mut sprite = Sprite::from_atlas_image(
            image.clone(),
            TextureAtlas {
                layout: layout.clone(),
                index,
            },
        );
        sprite.custom_size = Some(Vec2::splat(TILE_SIZE));
        sprite
    }

    /// Switch the arena tileset; unknown names fall back to `classic`.
    pub fn use_theme(&mut self, theme: &str) {
        let handle = self.themes.get(theme).or_else(|| {
            warn!("Unknown arena theme `{theme}`; using classic");
            self.themes.get("classic")
        });
        if let Some(handle) = handle {
            self.arena = handle.clone();
        }
    }

    pub fn animal(&self, species: Species) -> Sprite {
        let mut sprite = Self::sprite(&self.animals[species as usize], &self.animal_layout, 0);
        // The big cats and apes are drawn a bit larger than a tile.
        if species != Species::Dog {
            sprite.custom_size = Some(Vec2::splat(TILE_SIZE * 1.2));
        }
        sprite
    }

    pub fn tile(&self, index: usize) -> Sprite {
        Self::sprite(&self.arena, &self.arena_layout, index)
    }

    pub fn bomber(&self, player_id: usize) -> Sprite {
        let mut sprite = Self::sprite(&self.bomber, &self.bomber_layout, 0);
        sprite.color = PLAYER_COLORS[player_id];
        sprite
    }

    pub fn item(&self, kind: Powerup) -> Sprite {
        let mut sprite = Self::sprite(&self.items, &self.items_layout, kind.id());
        sprite.custom_size = Some(Vec2::splat(ITEM_FRAME as f32));
        sprite
    }

    pub fn bomb(&self) -> Sprite {
        Self::sprite(&self.fx, &self.fx_layout, FX_BOMB_ROW * FX_COLS)
    }

    /// Flame sprite and the rotation that orients it (sheet art points right / runs horizontally).
    pub fn flame(&self, part: FlamePart) -> (Sprite, Quat) {
        let (row, angle) = match part {
            FlamePart::Center => (FX_CENTER_ROW, 0.0),
            FlamePart::Beam(dir) => (
                FX_BEAM_ROW,
                if dir.is_horizontal() { 0.0 } else { FRAC_PI_2 },
            ),
            FlamePart::Tip(dir) => (FX_TIP_ROW, dir_angle(dir)),
        };
        (
            Self::sprite(&self.fx, &self.fx_layout, row * FX_COLS),
            Quat::from_rotation_z(angle),
        )
    }
}

/// Counter-clockwise rotation taking right-pointing art to `dir`.
fn dir_angle(dir: Dir) -> f32 {
    match dir {
        Dir::Right => 0.0,
        Dir::Up => FRAC_PI_2,
        Dir::Left => PI,
        Dir::Down => -FRAC_PI_2,
    }
}

pub fn walk_row(dir: Dir) -> usize {
    match dir {
        Dir::Down => 1,
        Dir::Up => 2,
        Dir::Left => 3,
        Dir::Right => 4,
    }
}

/// Per-player animation clocks.
#[derive(Component, Default)]
pub struct BomberAnim {
    clock: f32,
    dead_for: f32,
    walking: bool,
}

pub fn animate_players(
    time: Res<Time>,
    mut players: Query<(
        &Player,
        &SimPos,
        Has<Dead>,
        &mut BomberAnim,
        &mut Sprite,
        &mut Transform,
        &mut Visibility,
    )>,
) {
    let dt = time.delta_secs();
    let t = time.elapsed_secs();
    for (player, pos, dead, mut anim, mut sprite, mut tf, mut vis) in &mut players {
        // Diseased players flash a sickly green; bitten ones wobble and flash yellow.
        let blink = ((t * 8.0) as u32).is_multiple_of(2);
        let stunned = !dead && player.stunned();
        let sick = !dead && player.diseases.is_sick() && blink;
        tf.rotation = if stunned {
            Quat::from_rotation_z(0.25 * (t * 18.0).sin())
        } else {
            Quat::IDENTITY
        };
        sprite.color = if stunned && blink {
            Color::srgb(1.0, 0.95, 0.3)
        } else if sick {
            Color::srgb(0.4, 1.0, 0.2)
        } else {
            PLAYER_COLORS[player.id]
        };
        let Some(atlas) = sprite.texture_atlas.as_mut() else {
            continue;
        };
        if dead {
            anim.dead_for += dt;
            let frame = (anim.dead_for / DEATH_FRAME_SECS) as usize;
            if frame >= BOMBER_DEATH_FRAMES {
                *vis = Visibility::Hidden;
            } else {
                atlas.index = BOMBER_DEATH_ROW * BOMBER_COLS + frame;
            }
            continue;
        }
        let walking = pos.cur != pos.prev;
        if walking != anim.walking {
            // Restart the cycle so the first step frame shows immediately.
            anim.walking = walking;
            anim.clock = 0.0;
        }
        anim.clock += dt;
        let (row, fps) = if walking {
            (walk_row(player.facing), WALK_FPS)
        } else {
            (BOMBER_IDLE_ROW, IDLE_FPS)
        };
        let frame = (anim.clock * fps) as usize % WALK_FRAMES;
        atlas.index = row * BOMBER_COLS + frame;
    }
}

/// Position (interpolated, lifted when airborne/carried) plus a fuse pulse whose frame rate and
/// scale throb speed up as the fuse burns down. Remote (Trigger) bombs pulse by age instead.
pub fn animate_bombs(
    fixed: Res<Time<Fixed>>,
    mut bombs: Query<(&Bomb, &mut Sprite, &mut Transform)>,
) {
    let alpha = fixed.overstep_fraction();
    for (bomb, mut sprite, mut tf) in &mut bombs {
        let (lift, z) = match bomb.motion {
            BombMotion::Carried { .. } => (40.0, 5.0),
            BombMotion::Airborne { .. } => (bomb.height(), 5.0),
            _ => (0.0, 2.0),
        };
        let p = bomb.prev.lerp(bomb.pos, alpha) + Vec2::Y * lift;
        tf.translation = p.extend(z);
        let elapsed = if bomb.fuse.is_finite() {
            (BOMB_FUSE_SECS - bomb.fuse).max(0.0)
        } else {
            bomb.age % 1.0
        };
        let phase = elapsed * (5.0 + elapsed * 5.0);
        if let Some(atlas) = sprite.texture_atlas.as_mut() {
            atlas.index = FX_BOMB_ROW * FX_COLS + phase as usize % FX_FRAMES;
        }
        let s = 1.0 + 0.06 * (phase * PI / 2.0).sin();
        tf.scale = Vec3::new(s, s, 1.0);
    }
}

/// Explosion frames play once across the flame's lifetime (plasma burst to smoke).
pub fn animate_flames(mut flames: Query<(&Flame, &mut Sprite)>) {
    for (flame, mut sprite) in &mut flames {
        let progress = 1.0 - (flame.remaining / FLAME_DURATION_SECS).clamp(0.0, 1.0);
        let frame = ((progress * FX_FRAMES as f32) as usize).min(FX_FRAMES - 1);
        if let Some(atlas) = sprite.texture_atlas.as_mut() {
            atlas.index = atlas.index / FX_COLS * FX_COLS + frame;
        }
    }
}
