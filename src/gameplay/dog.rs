//! Dog hazard (maps with `-D` spawns). Dogs trot tile to tile, chase nearby players and bite them
//! (stun for `BITE_STUN_SECS`). Bombs block them, so two bombs in a corridor pen a dog in, and
//! flames or a Sudden Death wall kill them.

use std::collections::HashSet;

use bevy::prelude::*;
use rand::RngExt;
use rand::seq::IndexedRandom;

use super::RoundEntity;
use super::audio::SfxQueue;
use super::bomb::{Bomb, Flame};
use super::bots::first_step;
use super::grid::Arena;
use super::player::{Dead, Player, SimPos, flame_reach};
use super::scheme::SchemeData;
use super::sprites::SpriteAssets;
use crate::shared::*;

#[derive(Component, Clone, Debug)]
pub struct Dog {
    pub id: u8,
    /// World px; `prev` is kept for render interpolation.
    pub pos: Vec2,
    pub prev: Vec2,
    pub facing: Dir,
    pub alive: bool,
    /// Remaining bite-pose time (the dog stands still while it's positive).
    pub bite: f32,
    from: IVec2,
    to: IVec2,
    cooldown: f32,
}

impl Dog {
    pub fn new(id: u8, cell: IVec2) -> Self {
        let pos = cell_to_world(cell);
        Self {
            id,
            pos,
            prev: pos,
            facing: Dir::Down,
            alive: true,
            bite: 0.0,
            from: cell,
            to: cell,
            cooldown: 0.0,
        }
    }
}

/// Render-side animation clocks.
#[derive(Component, Default)]
pub struct DogAnim {
    clock: f32,
    dead_for: f32,
}

pub fn spawn_dog(commands: &mut Commands, sprites: &SpriteAssets, dog: Dog) {
    commands.spawn((
        RoundEntity,
        DogAnim::default(),
        sprites.dog(),
        Transform::from_translation(dog.pos.extend(3.5)),
        dog,
    ));
}

pub fn spawn_dogs(commands: &mut Commands, sprites: &SpriteAssets, scheme: &SchemeData) {
    for (id, cell) in scheme.world_dogs().into_iter().enumerate() {
        spawn_dog(commands, sprites, Dog::new(id as u8, cell));
    }
}

/// Next tile for a dog standing on `cell`: one step toward the nearest scented player, otherwise a
/// random open neighbour (preferring not to turn back).
fn choose_next(
    cell: IVec2,
    facing: Dir,
    open: impl Fn(IVec2) -> bool,
    prey: &[IVec2],
    rng: &mut impl rand::Rng,
) -> IVec2 {
    let near: Vec<IVec2> = prey
        .iter()
        .copied()
        .filter(|p| (*p - cell).abs().element_sum() <= DOG_SCENT_TILES)
        .collect();
    if !near.is_empty()
        && let Some(step) = first_step(cell, &open, |c| near.contains(&c))
        && step != cell
    {
        return step;
    }
    let options: Vec<IVec2> = Dir::ALL
        .into_iter()
        .filter(|d| *d != facing.opposite())
        .map(|d| cell + d.grid_delta())
        .filter(|&c| open(c))
        .collect();
    // Keep trotting straight most of the time so the wander doesn't look jittery.
    let ahead = cell + facing.grid_delta();
    if options.contains(&ahead) && rng.random_bool(0.6) {
        return ahead;
    }
    match options.choose(rng) {
        Some(&c) => c,
        None if open(cell + facing.opposite().grid_delta()) => {
            cell + facing.opposite().grid_delta()
        }
        None => cell,
    }
}

pub fn move_dogs(
    time: Res<Time>,
    arena: Res<Arena>,
    bombs: Query<&Bomb>,
    flames: Query<&Flame>,
    players: Query<(&Player, &SimPos), Without<Dead>>,
    mut dogs: Query<&mut Dog>,
) {
    let dt = time.delta_secs();
    let bomb_cells: HashSet<IVec2> = bombs.iter().filter_map(Bomb::cell).collect();
    let fire: HashSet<IVec2> = flames.iter().map(|f| f.cell).collect();
    let blocked = |c: IVec2| arena.get(c) != Tile::Floor || bomb_cells.contains(&c);
    let prey: Vec<IVec2> = players
        .iter()
        .filter(|(p, _)| p.stun <= 0.0)
        .map(|(_, pos)| world_to_cell(pos.cur))
        .collect();
    let mut rng = rand::rng();
    for mut dog in &mut dogs {
        dog.prev = dog.pos;
        dog.cooldown = (dog.cooldown - dt).max(0.0);
        if !dog.alive {
            continue;
        }
        if dog.bite > 0.0 {
            dog.bite -= dt;
            continue;
        }
        if dog.to != dog.from && blocked(dog.to) {
            // Path closed mid-step (bomb dropped or kicked in): turn around.
            (dog.from, dog.to) = (dog.to, dog.from);
        }
        let target = cell_to_world(dog.to);
        let step = DOG_SPEED_TILES * TILE_SIZE * dt;
        if dog.pos.distance(target) > step {
            let delta = (target - dog.pos).normalize() * step;
            dog.pos += delta;
            continue;
        }
        dog.pos = target;
        dog.from = dog.to;
        let open = |c: IVec2| !blocked(c) && !fire.contains(&c);
        let next = choose_next(dog.from, dog.facing, open, &prey, &mut rng);
        dog.to = next;
        if let Some(d) = Dir::ALL
            .into_iter()
            .find(|d| d.grid_delta() == dog.to - dog.from)
        {
            dog.facing = d;
        }
    }
}

pub fn dog_bites(
    time: Res<Time>,
    mut dogs: Query<&mut Dog>,
    mut players: Query<(&mut Player, &SimPos), Without<Dead>>,
    mut sfx: ResMut<SfxQueue>,
) {
    let dt = time.delta_secs();
    for (mut player, _) in &mut players {
        player.stun = (player.stun - dt).max(0.0);
    }
    for mut dog in &mut dogs {
        if !dog.alive || dog.cooldown > 0.0 {
            continue;
        }
        let Some((mut player, pos)) = players
            .iter_mut()
            .filter(|(p, pos)| p.stun <= 0.0 && pos.cur.distance(dog.pos) < DOG_BITE_REACH)
            .min_by(|a, b| {
                a.1.cur
                    .distance(dog.pos)
                    .total_cmp(&b.1.cur.distance(dog.pos))
            })
        else {
            continue;
        };
        player.stun = BITE_STUN_SECS + STUN_GRACE_SECS;
        dog.cooldown = DOG_BITE_COOLDOWN_SECS;
        dog.bite = DOG_BITE_POSE_SECS;
        let d = pos.cur - dog.pos;
        dog.facing = match (d.x.abs() > d.y.abs(), d.x > 0.0, d.y > 0.0) {
            (true, true, _) => Dir::Right,
            (true, false, _) => Dir::Left,
            (false, _, true) => Dir::Up,
            (false, _, false) => Dir::Down,
        };
        sfx.push(Sfx::Bite);
    }
}

pub fn kill_dogs_in_flames(
    flames: Query<&Flame>,
    mut dogs: Query<&mut Dog>,
    mut sfx: ResMut<SfxQueue>,
) {
    let reach = flame_reach();
    for mut dog in &mut dogs {
        let hit = flames.iter().any(|f| {
            let d = (dog.pos - cell_to_world(f.cell)).abs();
            d.x < reach && d.y < reach
        });
        if dog.alive && hit {
            dog.alive = false;
            sfx.push(Sfx::Yelp);
        }
    }
}

const COLS: usize = 4;
const BITE_ROW: usize = 4;
const DEATH_ROW: usize = 5;
const DEATH_FRAME_SECS: f32 = 0.15;
const WALK_FPS: f32 = 8.0;

fn walk_row(dir: Dir) -> usize {
    match dir {
        Dir::Down => 0,
        Dir::Up => 1,
        Dir::Left => 2,
        Dir::Right => 3,
    }
}

/// Interpolated position plus walk / bite / death frames (shared by host and clients).
pub fn animate_dogs(
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    mut dogs: Query<(
        &Dog,
        &mut DogAnim,
        &mut Sprite,
        &mut Transform,
        &mut Visibility,
    )>,
) {
    let dt = time.delta_secs();
    let alpha = fixed.overstep_fraction();
    for (dog, mut anim, mut sprite, mut tf, mut vis) in &mut dogs {
        let p = dog.prev.lerp(dog.pos, alpha);
        tf.translation.x = p.x;
        tf.translation.y = p.y;
        let Some(atlas) = sprite.texture_atlas.as_mut() else {
            continue;
        };
        if !dog.alive {
            anim.dead_for += dt;
            let frame = (anim.dead_for / DEATH_FRAME_SECS) as usize;
            if frame >= COLS {
                *vis = Visibility::Hidden;
            } else {
                atlas.index = DEATH_ROW * COLS + frame;
            }
            continue;
        }
        anim.clock += dt;
        let frame = (anim.clock * WALK_FPS) as usize % COLS;
        atlas.index = if dog.bite > 0.0 {
            BITE_ROW * COLS + frame
        } else if dog.pos != dog.prev {
            walk_row(dog.facing) * COLS + frame
        } else {
            walk_row(dog.facing) * COLS
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Corridor along y=1 from x=1..=9 (everything else solid).
    fn corridor(c: IVec2) -> bool {
        c.y == 1 && (1..=9).contains(&c.x)
    }

    #[test]
    fn dog_chases_scented_player_and_ignores_far_ones() {
        let mut rng = rand::rng();
        let cell = IVec2::new(5, 1);
        let near = [IVec2::new(2, 1)];
        assert_eq!(
            choose_next(cell, Dir::Right, corridor, &near, &mut rng),
            IVec2::new(4, 1)
        );
        // Out of scent: wanders on (straight ahead is the only non-reversing option).
        let far = [IVec2::new(5 - DOG_SCENT_TILES - 1, 1)];
        assert_eq!(
            choose_next(cell, Dir::Right, corridor, &far, &mut rng),
            IVec2::new(6, 1)
        );
    }

    #[test]
    fn penned_dog_turns_back_or_stays() {
        let mut rng = rand::rng();
        // Bomb at (6,1): the dog facing right must turn back.
        let open = |c: IVec2| corridor(c) && c != IVec2::new(6, 1);
        assert_eq!(
            choose_next(IVec2::new(5, 1), Dir::Right, open, &[], &mut rng),
            IVec2::new(4, 1)
        );
        // Bombs on both sides: it stays put.
        let open = |c: IVec2| open(c) && c != IVec2::new(4, 1);
        assert_eq!(
            choose_next(IVec2::new(5, 1), Dir::Right, open, &[], &mut rng),
            IVec2::new(5, 1)
        );
    }

    fn sim_app(dog: Dog, bomb_at: Option<IVec2>) -> (App, Entity) {
        let mut app = App::new();
        app.insert_resource(Time::<()>::default())
            .init_resource::<Arena>()
            .init_resource::<SfxQueue>()
            .add_systems(Update, (move_dogs, dog_bites, kill_dogs_in_flames).chain());
        let mut arena = Arena::default();
        for y in 0..GRID_HEIGHT {
            for x in 0..GRID_WIDTH {
                let open = corridor(IVec2::new(x, y));
                arena.set(
                    IVec2::new(x, y),
                    if open { Tile::Floor } else { Tile::HardBlock },
                );
            }
        }
        app.insert_resource(arena);
        if let Some(cell) = bomb_at {
            app.world_mut().spawn(Bomb {
                owner: Entity::PLACEHOLDER,
                range: 1,
                fuse: f32::INFINITY,
                pos: cell_to_world(cell),
                prev: cell_to_world(cell),
                jelly: false,
                age: 0.0,
                motion: super::super::bomb::BombMotion::Stationary,
            });
        }
        let e = app.world_mut().spawn(dog).id();
        (app, e)
    }

    fn advance(app: &mut App, secs: f32) {
        let ticks = (secs * FIXED_HZ as f32) as usize;
        for _ in 0..ticks {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(std::time::Duration::from_secs_f64(1.0 / FIXED_HZ));
            app.update();
        }
    }

    #[test]
    fn bite_stuns_player_once_then_grace() {
        let (mut app, _) = sim_app(Dog::new(0, IVec2::new(5, 1)), None);
        let p = app
            .world_mut()
            .spawn((Player::new(0), SimPos::new(cell_to_world(IVec2::new(5, 1)))))
            .id();
        advance(&mut app, 0.05);
        let stun = app.world().get::<Player>(p).unwrap().stun;
        assert!(stun > BITE_STUN_SECS, "bitten: {stun}");
        assert!(app.world().get::<Player>(p).unwrap().stunned());
        advance(&mut app, BITE_STUN_SECS);
        let player = app.world().get::<Player>(p).unwrap();
        assert!(!player.stunned(), "stun wears off after 2 s");
        assert!(player.stun > 0.0, "still in the grace window");
    }

    #[test]
    fn bombs_pen_a_dog_in() {
        let (mut app, dog) = sim_app(Dog::new(0, IVec2::new(5, 1)), Some(IVec2::new(7, 1)));
        app.world_mut().spawn(Bomb {
            owner: Entity::PLACEHOLDER,
            range: 1,
            fuse: f32::INFINITY,
            pos: cell_to_world(IVec2::new(3, 1)),
            prev: cell_to_world(IVec2::new(3, 1)),
            jelly: false,
            age: 0.0,
            motion: super::super::bomb::BombMotion::Stationary,
        });
        for _ in 0..20 {
            advance(&mut app, 0.25);
            let cell = world_to_cell(app.world().get::<Dog>(dog).unwrap().pos);
            assert!((4..=6).contains(&cell.x), "escaped to {cell}");
        }
    }
}
