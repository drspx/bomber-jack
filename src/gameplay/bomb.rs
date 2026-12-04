//! Bomb placement, motion (kick/punch/grab/throw), fuses, flames and chain reactions.

use bevy::prelude::*;
use rand::Rng;
use rand::seq::IndexedRandom;

use super::RoundEntity;
use super::audio::SfxQueue;
use super::grid::{Arena, FlameCell, FlamePart, blast};
use super::items::{Disease, roll_drop, spawn_item};
use super::map::MapData;
use super::player::{Dead, PassableBombs, Player, PlayerInput, SimPos, hitbox_cells};
use super::sprites::SpriteAssets;
use crate::shared::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BombMotion {
    Stationary,
    /// Kicked; `kicker` may stop it with Action.
    Sliding {
        dir: Dir,
        kicker: Entity,
    },
    /// Punched or thrown, flying one tile per segment toward `to`.
    Airborne {
        to: IVec2,
        dir: Dir,
        /// Progress through the current one-tile segment (`0..1`).
        seg: f32,
        /// Tiles still to fly after `to`.
        left: u32,
        /// Segments done / total in the current arc (for the render height).
        done: u32,
        total: u32,
    },
    /// Held over a player's head; the fuse is paused.
    Carried {
        by: Entity,
    },
}

#[derive(Component)]
pub struct Bomb {
    pub owner: Entity,
    pub range: u32,
    pub fuse: f32,
    /// World position (and last tick's, for render interpolation).
    pub pos: Vec2,
    pub prev: Vec2,
    pub jelly: bool,
    /// Seconds since placement; Trigger detonates the oldest bomb first.
    pub age: f32,
    pub motion: BombMotion,
}

impl Bomb {
    /// Grid cell the bomb occupies; `None` while in the air or carried.
    pub fn cell(&self) -> Option<IVec2> {
        match self.motion {
            BombMotion::Stationary | BombMotion::Sliding { .. } => Some(world_to_cell(self.pos)),
            BombMotion::Airborne { .. } | BombMotion::Carried { .. } => None,
        }
    }

    pub fn is_stationary_at(&self, cell: IVec2) -> bool {
        self.motion == BombMotion::Stationary && world_to_cell(self.pos) == cell
    }

    /// Arc height in px for punched/thrown bombs.
    pub fn height(&self) -> f32 {
        match self.motion {
            BombMotion::Airborne {
                seg, done, total, ..
            } => (std::f32::consts::PI * (done as f32 + seg) / total as f32).sin() * 48.0,
            _ => 0.0,
        }
    }
}

#[derive(Component)]
pub struct Flame {
    pub cell: IVec2,
    pub part: FlamePart,
    pub remaining: f32,
}

pub fn spawn_flame(commands: &mut Commands, sprites: &SpriteAssets, flame: FlameCell) {
    let (sprite, rotation) = sprites.flame(flame.part);
    commands.spawn((
        RoundEntity,
        Flame {
            cell: flame.cell,
            part: flame.part,
            remaining: FLAME_DURATION_SECS,
        },
        sprite,
        Transform::from_translation(cell_to_world(flame.cell).extend(3.0)).with_rotation(rotation),
    ));
}

/// Start a flight of `tiles` tiles from `from` toward `dir`, in an arena of `size`.
pub fn launch(from: IVec2, dir: Dir, tiles: u32, size: IVec2) -> BombMotion {
    BombMotion::Airborne {
        to: wrap_interior(from + dir.grid_delta(), size),
        dir,
        seg: 0.0,
        left: tiles.saturating_sub(1),
        done: 0,
        total: tiles.max(1),
    }
}

/// Advance a kicked bomb by `dist` px. It stops centered on its cell when the next cell is
/// blocked; Jelly bombs bounce back instead. Returns the new position and direction (`None` = stopped).
pub fn slide_bomb(
    mut pos: Vec2,
    mut dir: Dir,
    mut dist: f32,
    jelly: bool,
    blocked: impl Fn(IVec2) -> bool,
) -> (Vec2, Option<Dir>) {
    for _ in 0..8 {
        let cell = world_to_cell(pos);
        let center = cell_to_world(cell);
        let ahead = (center - pos).dot(dir.world_vec());
        if ahead > 1e-3 {
            if dist <= ahead {
                return (pos + dir.world_vec() * dist, Some(dir));
            }
            pos = center;
            dist -= ahead;
            continue;
        }
        if blocked(cell + dir.grid_delta()) {
            pos = center;
            if !jelly || blocked(cell - dir.grid_delta()) {
                return (pos, None);
            }
            dir = dir.opposite();
            continue;
        }
        let to_next = TILE_SIZE + ahead;
        if dist <= to_next {
            return (pos + dir.world_vec() * dist, Some(dir));
        }
        pos = cell_to_world(cell + dir.grid_delta());
        dist -= to_next;
    }
    (pos, Some(dir))
}

/// Advance an airborne bomb by `segs` tiles of flight. Landing on an occupied tile bounces it one
/// tile further (Jelly bombs bounce in a random direction).
pub fn fly_bomb(
    motion: BombMotion,
    segs: f32,
    jelly: bool,
    size: IVec2,
    occupied: impl Fn(IVec2) -> bool,
    rng: &mut impl Rng,
) -> (Vec2, BombMotion) {
    let BombMotion::Airborne {
        mut to,
        mut dir,
        mut seg,
        mut left,
        mut done,
        mut total,
    } = motion
    else {
        panic!("fly_bomb on a grounded bomb");
    };
    seg += segs;
    while seg >= 1.0 {
        seg -= 1.0;
        done += 1;
        if left > 0 {
            left -= 1;
        } else if occupied(to) {
            if jelly {
                dir = *Dir::ALL.choose(rng).unwrap();
            }
            (done, total) = (0, 1);
        } else {
            return (cell_to_world(to), BombMotion::Stationary);
        }
        to = wrap_interior(to + dir.grid_delta(), size);
    }
    let pos = cell_to_world(to) - dir.world_vec() * TILE_SIZE * (1.0 - seg);
    let motion = BombMotion::Airborne {
        to,
        dir,
        seg,
        left,
        done,
        total,
    };
    (pos, motion)
}

/// Bomb button (place / Spooge line / Poops) and Action (throw, stop kick, grab, punch, Spooge, Trigger).
pub fn player_actions(
    mut commands: Commands,
    arena: Res<Arena>,
    sprites: Res<SpriteAssets>,
    mut bombs: Query<(Entity, &mut Bomb)>,
    mut players: Query<(Entity, &Player, &SimPos, &mut PlayerInput), Without<Dead>>,
    mut passables: Query<(&SimPos, &mut PassableBombs)>,
    mut sfx: ResMut<SfxQueue>,
) {
    let mut placed: Vec<Bomb> = Vec::new();
    for (e, player, pos, mut input) in &mut players {
        let pressed = std::mem::take(&mut input.bomb);
        let action = std::mem::take(&mut input.action);
        if player.stunned() {
            continue;
        }
        let cell = world_to_cell(pos.cur);
        let mut spooge = false;

        if action {
            let carried = bombs
                .iter_mut()
                .find(|(_, b)| b.motion == BombMotion::Carried { by: e });
            if let Some((_, mut b)) = carried {
                b.pos = cell_to_world(cell);
                b.motion = launch(cell, player.facing, THROW_TILES, arena.size);
                sfx.push(Sfx::Throw);
            } else if let Some((_, mut b)) = bombs.iter_mut().find(
                |(_, b)| matches!(b.motion, BombMotion::Sliding { kicker, .. } if kicker == e),
            ) {
                b.pos = cell_to_world(world_to_cell(b.pos));
                b.motion = BombMotion::Stationary;
            } else if let Some((_, mut b)) = bombs
                .iter_mut()
                .find(|(_, b)| player.grab && b.is_stationary_at(cell))
            {
                b.motion = BombMotion::Carried { by: e };
                sfx.push(Sfx::Grab);
            } else if let Some((_, mut b)) = bombs.iter_mut().find(|(_, b)| {
                player.punch && b.is_stationary_at(cell + player.facing.grid_delta())
            }) {
                let from = world_to_cell(b.pos);
                b.motion = launch(from, player.facing, PUNCH_TILES, arena.size);
                sfx.push(Sfx::Punch);
            } else if player.spooge && bombs.iter().any(|(_, b)| b.cell() == Some(cell)) {
                spooge = true;
            } else if player.trigger
                && let Some((_, mut b)) = bombs
                    .iter_mut()
                    .filter(|(_, b)| b.owner == e && b.fuse.is_infinite() && b.cell().is_some())
                    .max_by(|(_, a), (_, b)| a.age.total_cmp(&b.age))
            {
                b.fuse = 0.0;
            }
        }

        let poops = player.diseases.has(Disease::Poops);
        if !(pressed || poops || spooge) || player.diseases.has(Disease::Constipation) {
            continue;
        }
        let occupied: Vec<IVec2> = bombs
            .iter()
            .filter_map(|(_, b)| b.cell())
            .chain(placed.iter().map(|b| world_to_cell(b.pos)))
            .collect();
        let free = |c: IVec2| arena.get(c) == Tile::Floor && !occupied.contains(&c);
        let active = bombs.iter().filter(|(_, b)| b.owner == e).count()
            + placed.iter().filter(|b| b.owner == e).count();
        let mut remaining = (player.max_bombs.min(MAX_BOMBS_CAP) as usize).saturating_sub(active);

        let mut cells = Vec::new();
        if free(cell) {
            cells.push(cell);
        } else if player.spooge && occupied.contains(&cell) && (pressed || spooge) {
            // Spooge: the rest of the inventory in a line ahead, stopping at the first obstacle.
            let mut c = cell + player.facing.grid_delta();
            while remaining > cells.len() && free(c) {
                cells.push(c);
                c += player.facing.grid_delta();
            }
        }
        for c in cells {
            if remaining == 0 {
                break;
            }
            remaining -= 1;
            placed.push(Bomb {
                owner: e,
                range: player.bomb_range(),
                fuse: player.bomb_fuse(),
                pos: cell_to_world(c),
                prev: cell_to_world(c),
                jelly: player.jelly,
                age: 0.0,
                motion: BombMotion::Stationary,
            });
        }
    }

    for bomb in placed {
        let cell = world_to_cell(bomb.pos);
        let entity = commands
            .spawn((
                RoundEntity,
                sprites.bomb(),
                Transform::from_translation(bomb.pos.extend(2.0)),
                bomb,
            ))
            .id();
        for (pos, mut passable) in &mut passables {
            if hitbox_cells(pos.cur).any(|c| c == cell) {
                passable.0.push(entity);
            }
        }
    }
}

/// Kick players walking flush into a stationary bomb send it sliding.
pub fn kick_bombs(
    mut bombs: Query<(Entity, &mut Bomb)>,
    players: Query<(Entity, &Player, &SimPos, &PlayerInput, &PassableBombs), Without<Dead>>,
    mut sfx: ResMut<SfxQueue>,
) {
    for (e, player, pos, input, passable) in &players {
        if !player.kick || input.dir.is_none() || player.stunned() {
            continue;
        }
        let dir = player.facing;
        let ahead = world_to_cell(pos.cur) + dir.grid_delta();
        let offset = cell_to_world(ahead) - pos.cur;
        let gap = offset.dot(dir.world_vec());
        let side = (offset - dir.world_vec() * gap).length();
        if gap > TILE_SIZE / 2.0 + PLAYER_HALF + 1.0 || side >= TILE_SIZE / 2.0 {
            continue;
        }
        for (be, mut bomb) in &mut bombs {
            if bomb.is_stationary_at(ahead) && !passable.0.contains(&be) {
                bomb.motion = BombMotion::Sliding { dir, kicker: e };
                sfx.push(Sfx::Kick);
            }
        }
    }
}

pub fn move_bombs(
    time: Res<Time>,
    arena: Res<Arena>,
    players: Query<(Entity, &SimPos), (With<Player>, Without<Dead>)>,
    mut bombs: Query<(Entity, &mut Bomb)>,
) {
    let dt = time.delta_secs();
    let grounded: Vec<(Entity, IVec2)> = bombs
        .iter()
        .filter_map(|(e, b)| b.cell().map(|c| (e, c)))
        .collect();
    let mut rng = rand::rng();
    for (entity, mut bomb) in &mut bombs {
        bomb.prev = bomb.pos;
        let bomb_at = |c: IVec2| grounded.iter().any(|&(e, bc)| e != entity && bc == c);
        match bomb.motion {
            BombMotion::Stationary => {}
            BombMotion::Sliding { dir, kicker } => {
                let blocked = |c: IVec2| {
                    arena.get(c) != Tile::Floor
                        || bomb_at(c)
                        || players
                            .iter()
                            .any(|(_, p)| hitbox_cells(p.cur).any(|h| h == c))
                };
                let dist = KICK_SPEED_TILES * TILE_SIZE * dt;
                let (pos, dir) = slide_bomb(bomb.pos, dir, dist, bomb.jelly, blocked);
                bomb.pos = pos;
                bomb.motion = dir.map_or(BombMotion::Stationary, |dir| BombMotion::Sliding {
                    dir,
                    kicker,
                });
            }
            BombMotion::Airborne { .. } => {
                let occupied = |c: IVec2| {
                    arena.get(c) != Tile::Floor
                        || bomb_at(c)
                        || players.iter().any(|(_, p)| world_to_cell(p.cur) == c)
                };
                let (pos, motion) = fly_bomb(
                    bomb.motion,
                    AIR_SPEED_TILES * dt,
                    bomb.jelly,
                    arena.size,
                    occupied,
                    &mut rng,
                );
                (bomb.pos, bomb.motion) = (pos, motion);
                if bomb.pos.distance(bomb.prev) > TILE_SIZE {
                    // Wrapped across the arena: don't interpolate across the screen.
                    bomb.prev = bomb.pos;
                }
            }
            BombMotion::Carried { by } => match players.get(by) {
                Ok((_, p)) => bomb.pos = p.cur,
                Err(_) => {
                    // Carrier died: drop it where they stood.
                    bomb.pos = cell_to_world(world_to_cell(bomb.pos));
                    bomb.motion = BombMotion::Stationary;
                }
            },
        }
    }
}

/// Any bomb touched by an active flame detonates after the chain-reaction delay.
pub fn ignite_bombs_in_flames(flames: Query<&Flame>, mut bombs: Query<&mut Bomb>) {
    for mut bomb in &mut bombs {
        if let Some(cell) = bomb.cell()
            && flames.iter().any(|f| f.cell == cell)
        {
            bomb.fuse = bomb.fuse.min(CHAIN_REACTION_DELAY_SECS);
        }
    }
}

pub fn tick_bombs(time: Res<Time>, mut bombs: Query<&mut Bomb>) {
    let dt = time.delta_secs();
    for mut bomb in &mut bombs {
        bomb.age += dt;
        if !matches!(bomb.motion, BombMotion::Carried { .. }) {
            bomb.fuse -= dt;
        }
    }
}

/// Bombs whose fuse ran out explode once they're on the ground.
pub fn detonate_bombs(
    mut commands: Commands,
    mut arena: ResMut<Arena>,
    map: Res<MapData>,
    sprites: Res<SpriteAssets>,
    bombs: Query<(Entity, &Bomb)>,
) {
    let mut origins = Vec::new();
    for (entity, bomb) in &bombs {
        if let Some(cell) = bomb.cell().filter(|_| bomb.fuse <= 0.0) {
            commands.entity(entity).despawn();
            origins.push((cell, bomb.range));
        }
    }
    if origins.is_empty() {
        return;
    }
    let explosion = blast(&mut arena, &origins);
    for &flame in &explosion.cells {
        spawn_flame(&mut commands, &sprites, flame);
    }
    let mut rng = rand::rng();
    for cell in explosion.destroyed {
        if let Some(e) = arena.soft_entities.remove(&cell) {
            commands.entity(e).despawn();
        }
        if let Some(kind) = roll_drop(&map.powerups, &mut rng) {
            spawn_item(&mut commands, &sprites, cell, kind);
        }
    }
}

pub fn tick_flames(
    time: Res<Time>,
    mut commands: Commands,
    mut flames: Query<(Entity, &mut Flame)>,
) {
    let dt = time.delta_secs();
    for (entity, mut flame) in &mut flames {
        flame.remaining -= dt;
        if flame.remaining <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    const CLASSIC: IVec2 = IVec2::new(17, 13);
    const START: IVec2 = IVec2::new(3, 3);

    fn wall_at(x: i32) -> impl Fn(IVec2) -> bool {
        move |c: IVec2| c.x >= x
    }

    fn slide_until_stop(jelly: bool, blocked: impl Fn(IVec2) -> bool) -> (Vec2, Vec<Dir>) {
        let (mut pos, mut dir) = (cell_to_world(START), Some(Dir::Right));
        let mut dirs = Vec::new();
        for _ in 0..200 {
            let Some(d) = dir else { break };
            dirs.push(d);
            (pos, dir) = slide_bomb(pos, d, KICK_SPEED_TILES * TILE_SIZE / 60.0, jelly, &blocked);
        }
        (pos, dirs)
    }

    #[test]
    fn kicked_bomb_stops_centered_before_obstacle() {
        let (pos, dirs) = slide_until_stop(false, wall_at(7));
        assert_eq!(pos, cell_to_world(IVec2::new(6, 3)));
        assert!(dirs.iter().all(|&d| d == Dir::Right));
        // Blocked immediately: stays put.
        let (pos, dir) = slide_bomb(cell_to_world(START), Dir::Right, 10.0, false, wall_at(4));
        assert_eq!((pos, dir), (cell_to_world(START), None));
    }

    #[test]
    fn jelly_bomb_bounces_back() {
        let blocked = |c: IVec2| c.x >= 6 || c.x <= 1;
        let (pos, dir) = slide_bomb(
            cell_to_world(IVec2::new(5, 3)),
            Dir::Right,
            10.0,
            true,
            blocked,
        );
        assert_eq!(dir, Some(Dir::Left));
        assert!(pos.x < cell_to_world(IVec2::new(5, 3)).x);
        // Boxed in on both sides: stops.
        let (_, dir) = slide_bomb(
            cell_to_world(IVec2::new(5, 3)),
            Dir::Right,
            10.0,
            true,
            |c: IVec2| c.x != 5,
        );
        assert_eq!(dir, None);
    }

    fn fly(motion: BombMotion, occupied: impl Fn(IVec2) -> bool) -> (Vec2, BombMotion, u32) {
        let mut rng = StdRng::seed_from_u64(7);
        let mut m = motion;
        for tick in 1..1000 {
            let pos;
            (pos, m) = fly_bomb(
                m,
                AIR_SPEED_TILES / 60.0,
                false,
                CLASSIC,
                &occupied,
                &mut rng,
            );
            if m == BombMotion::Stationary {
                return (pos, m, tick);
            }
        }
        panic!("never landed");
    }

    #[test]
    fn punched_bomb_lands_three_tiles_ahead() {
        let (pos, _, ticks) = fly(launch(START, Dir::Right, PUNCH_TILES, CLASSIC), |_| false);
        assert_eq!(pos, cell_to_world(START + IVec2::new(3, 0)));
        assert_eq!(ticks, (3.0 * 60.0 / AIR_SPEED_TILES).round() as u32);
    }

    #[test]
    fn airborne_bomb_bounces_over_occupied_tiles() {
        let occupied = |c: IVec2| c == IVec2::new(7, 3) || c == IVec2::new(8, 3);
        let (pos, _, _) = fly(launch(START, Dir::Right, THROW_TILES, CLASSIC), occupied);
        assert_eq!(pos, cell_to_world(IVec2::new(9, 3)));
    }

    #[test]
    fn thrown_bomb_wraps_around_the_arena() {
        let (pos, _, _) = fly(
            launch(IVec2::new(14, 3), Dir::Right, THROW_TILES, CLASSIC),
            |_| false,
        );
        // 15 -> 1 -> 2 -> 3 after wrapping off the right edge.
        assert_eq!(pos, cell_to_world(IVec2::new(3, 3)));
    }

    #[test]
    fn grounded_cell_by_state() {
        let mut b = Bomb {
            owner: Entity::PLACEHOLDER,
            range: 2,
            fuse: 1.0,
            pos: cell_to_world(START),
            prev: cell_to_world(START),
            jelly: false,
            age: 0.0,
            motion: BombMotion::Stationary,
        };
        assert_eq!(b.cell(), Some(START));
        b.motion = BombMotion::Carried {
            by: Entity::PLACEHOLDER,
        };
        assert_eq!(b.cell(), None);
        b.motion = launch(START, Dir::Up, 3, CLASSIC);
        assert_eq!(b.cell(), None);
        assert!(b.height() == 0.0);
    }
}
