//! Map animals: dogs (`-D`), lions (`-L`) and gorillas (`-G`). They trot tile to tile, chase
//! nearby players and attack them: dogs bite and gorillas punch (stun for `BITE_STUN_SECS`), lions
//! kill. Gorillas also climb onto soft blocks and walk across them. Bombs block them all, so two
//! bombs in a corridor pen one in, and flames or a Sudden Death wall kill them.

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
pub struct Animal {
    pub id: u8,
    pub species: Species,
    /// World px; `prev` is kept for render interpolation.
    pub pos: Vec2,
    pub prev: Vec2,
    pub facing: Dir,
    pub alive: bool,
    /// Remaining attack-pose time (the animal stands still while it's positive).
    pub attack: f32,
    /// Render height above the floor: a gorilla standing on a block or jumping on/off one.
    pub lift: f32,
    from: IVec2,
    to: IVec2,
    cooldown: f32,
}

impl Animal {
    pub fn new(id: u8, species: Species, cell: IVec2) -> Self {
        let pos = cell_to_world(cell);
        Self {
            id,
            species,
            pos,
            prev: pos,
            facing: Dir::Down,
            alive: true,
            attack: 0.0,
            lift: 0.0,
            from: cell,
            to: cell,
            cooldown: 0.0,
        }
    }

    /// Mark dead (flames, Sudden Death); returns whether it was alive.
    pub fn kill(&mut self, sfx: &mut SfxQueue) -> bool {
        let was = self.alive;
        if was {
            self.alive = false;
            sfx.push(self.species.death_sfx());
        }
        was
    }
}

/// Render-side animation clocks.
#[derive(Component, Default)]
pub struct AnimalAnim {
    clock: f32,
    dead_for: f32,
}

pub fn spawn_animal(commands: &mut Commands, sprites: &SpriteAssets, animal: Animal) {
    commands.spawn((
        RoundEntity,
        AnimalAnim::default(),
        sprites.animal(animal.species),
        Transform::from_translation(animal.pos.extend(3.5)),
        animal,
    ));
}

pub fn spawn_animals(commands: &mut Commands, sprites: &SpriteAssets, scheme: &SchemeData) {
    for (id, (species, cell)) in scheme.world_animals().into_iter().enumerate() {
        spawn_animal(commands, sprites, Animal::new(id as u8, species, cell));
    }
}

/// Whether `species` can stand on a tile (ignoring bombs and flames).
fn walkable(species: Species, tile: Tile) -> bool {
    tile == Tile::Floor || (species.climbs() && tile.is_soft())
}

/// Height of `species` standing on `tile`.
fn elevation(species: Species, tile: Tile) -> f32 {
    if species.climbs() && tile.is_soft() {
        GORILLA_BLOCK_LIFT
    } else {
        0.0
    }
}

/// Lift `t` (0..=1) of the way from a tile at height `a` to one at height `b`: straight along
/// a flat path, a hop when the height changes.
fn jump_lift(a: f32, b: f32, t: f32) -> f32 {
    let arc = if a == b {
        0.0
    } else {
        4.0 * t * (1.0 - t) * GORILLA_JUMP_ARC
    };
    a + (b - a) * t + arc
}

/// Next tile for an animal standing on `cell`: one step toward the nearest scented player,
/// otherwise a random open neighbour (preferring not to turn back).
fn choose_next(
    cell: IVec2,
    facing: Dir,
    scent: i32,
    open: impl Fn(IVec2) -> bool,
    prey: &[IVec2],
    rng: &mut impl rand::Rng,
) -> IVec2 {
    let near: Vec<IVec2> = prey
        .iter()
        .copied()
        .filter(|p| (*p - cell).abs().element_sum() <= scent)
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

/// Lions hunt anyone; dogs and gorillas leave players alone while they're stunned or in grace.
fn is_prey(species: Species, player: &Player) -> bool {
    species.kills() || player.stun <= 0.0
}

pub fn move_animals(
    time: Res<Time>,
    arena: Res<Arena>,
    bombs: Query<&Bomb>,
    flames: Query<&Flame>,
    players: Query<(&Player, &SimPos), Without<Dead>>,
    mut animals: Query<&mut Animal>,
) {
    let dt = time.delta_secs();
    let bomb_cells: HashSet<IVec2> = bombs.iter().filter_map(Bomb::cell).collect();
    let fire: HashSet<IVec2> = flames.iter().map(|f| f.cell).collect();
    let mut rng = rand::rng();
    for mut animal in &mut animals {
        animal.prev = animal.pos;
        animal.cooldown = (animal.cooldown - dt).max(0.0);
        if !animal.alive {
            continue;
        }
        let species = animal.species;
        let blocked = |c: IVec2| !walkable(species, arena.get(c)) || bomb_cells.contains(&c);
        if animal.attack > 0.0 {
            animal.attack -= dt;
        } else {
            if animal.to != animal.from && blocked(animal.to) {
                // Path closed mid-step (bomb dropped or kicked in): turn around.
                (animal.from, animal.to) = (animal.to, animal.from);
            }
            let target = cell_to_world(animal.to);
            let step = species.speed_tiles() * TILE_SIZE * dt;
            if animal.pos.distance(target) > step {
                let delta = (target - animal.pos).normalize() * step;
                animal.pos += delta;
            } else {
                animal.pos = target;
                animal.from = animal.to;
                let prey: Vec<IVec2> = players
                    .iter()
                    .filter(|(p, _)| is_prey(species, p))
                    .map(|(_, pos)| world_to_cell(pos.cur))
                    .collect();
                let open = |c: IVec2| !blocked(c) && !fire.contains(&c);
                let next = choose_next(
                    animal.from,
                    animal.facing,
                    species.scent_tiles(),
                    open,
                    &prey,
                    &mut rng,
                );
                animal.to = next;
                if let Some(d) = Dir::ALL
                    .into_iter()
                    .find(|d| d.grid_delta() == animal.to - animal.from)
                {
                    animal.facing = d;
                }
            }
        }
        let (a, b) = (
            elevation(species, arena.get(animal.from)),
            elevation(species, arena.get(animal.to)),
        );
        let t = if animal.from == animal.to {
            1.0
        } else {
            (1.0 - animal.pos.distance(cell_to_world(animal.to)) / TILE_SIZE).clamp(0.0, 1.0)
        };
        animal.lift = jump_lift(a, b, t);
    }
}

/// Bites and punches stun (`BITE_STUN_SECS` plus a `STUN_GRACE_SECS` bite-proof window); a lion
/// kills the player outright and stops to eat.
pub fn animal_attacks(
    mut commands: Commands,
    time: Res<Time>,
    mut animals: Query<&mut Animal>,
    mut players: Query<(Entity, &mut Player, &SimPos), Without<Dead>>,
    mut sfx: ResMut<SfxQueue>,
) {
    let dt = time.delta_secs();
    for (_, mut player, _) in &mut players {
        player.stun = (player.stun - dt).max(0.0);
    }
    // `Dead` is inserted via commands, so remember this tick's kills ourselves.
    let mut eaten = HashSet::new();
    for mut animal in &mut animals {
        if !animal.alive || animal.cooldown > 0.0 {
            continue;
        }
        let (species, at) = (animal.species, animal.pos);
        let Some((e, mut player, pos)) = players
            .iter_mut()
            .filter(|(e, p, pos)| {
                !eaten.contains(e) && is_prey(species, p) && pos.cur.distance(at) < species.reach()
            })
            .min_by(|a, b| a.2.cur.distance(at).total_cmp(&b.2.cur.distance(at)))
        else {
            continue;
        };
        if species.kills() {
            commands.entity(e).insert(Dead);
            eaten.insert(e);
        } else {
            player.stun = BITE_STUN_SECS + STUN_GRACE_SECS;
        }
        animal.cooldown = species.cooldown_secs();
        animal.attack = species.attack_pose_secs();
        let d = pos.cur - at;
        animal.facing = match (d.x.abs() > d.y.abs(), d.x > 0.0, d.y > 0.0) {
            (true, true, _) => Dir::Right,
            (true, false, _) => Dir::Left,
            (false, _, true) => Dir::Up,
            (false, _, false) => Dir::Down,
        };
        sfx.push(species.attack_sfx());
    }
}

pub fn kill_animals_in_flames(
    flames: Query<&Flame>,
    mut animals: Query<&mut Animal>,
    mut sfx: ResMut<SfxQueue>,
) {
    let reach = flame_reach();
    for mut animal in &mut animals {
        let hit = flames.iter().any(|f| {
            let d = (animal.pos - cell_to_world(f.cell)).abs();
            d.x < reach && d.y < reach
        });
        if hit {
            animal.kill(&mut sfx);
        }
    }
}

const COLS: usize = 4;
const ATTACK_ROW: usize = 4;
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

/// Interpolated position plus walk / attack / death frames (shared by host and clients).
pub fn animate_animals(
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    mut animals: Query<(
        &Animal,
        &mut AnimalAnim,
        &mut Sprite,
        &mut Transform,
        &mut Visibility,
    )>,
) {
    let dt = time.delta_secs();
    let alpha = fixed.overstep_fraction();
    for (animal, mut anim, mut sprite, mut tf, mut vis) in &mut animals {
        let p = animal.prev.lerp(animal.pos, alpha);
        tf.translation.x = p.x;
        tf.translation.y = p.y + animal.lift;
        let Some(atlas) = sprite.texture_atlas.as_mut() else {
            continue;
        };
        if !animal.alive {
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
        atlas.index = if animal.attack > 0.0 {
            ATTACK_ROW * COLS + frame
        } else if animal.pos != animal.prev {
            walk_row(animal.facing) * COLS + frame
        } else {
            walk_row(animal.facing) * COLS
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
            choose_next(cell, Dir::Right, DOG_SCENT_TILES, corridor, &near, &mut rng),
            IVec2::new(4, 1)
        );
        // Out of scent: wanders on (straight ahead is the only non-reversing option).
        let far = [IVec2::new(5 - DOG_SCENT_TILES - 1, 1)];
        assert_eq!(
            choose_next(cell, Dir::Right, DOG_SCENT_TILES, corridor, &far, &mut rng),
            IVec2::new(6, 1)
        );
    }

    #[test]
    fn penned_dog_turns_back_or_stays() {
        let mut rng = rand::rng();
        // Bomb at (6,1): the dog facing right must turn back.
        let open = |c: IVec2| corridor(c) && c != IVec2::new(6, 1);
        assert_eq!(
            choose_next(IVec2::new(5, 1), Dir::Right, 5, open, &[], &mut rng),
            IVec2::new(4, 1)
        );
        // Bombs on both sides: it stays put.
        let open = |c: IVec2| open(c) && c != IVec2::new(4, 1);
        assert_eq!(
            choose_next(IVec2::new(5, 1), Dir::Right, 5, open, &[], &mut rng),
            IVec2::new(5, 1)
        );
    }

    #[test]
    fn jump_lift_hops_between_heights() {
        let h = GORILLA_BLOCK_LIFT;
        assert_eq!(jump_lift(0.0, 0.0, 0.5), 0.0);
        assert_eq!(jump_lift(h, h, 0.5), h);
        assert_eq!(jump_lift(0.0, h, 1.0), h);
        assert_eq!(jump_lift(h, 0.0, 1.0), 0.0);
        assert!(jump_lift(0.0, h, 0.5) > h, "arcs above the block mid-jump");
    }

    /// Corridor arena plus optional soft blocks and stationary bombs.
    fn sim_app(animal: Animal, soft: &[IVec2], bombs: &[IVec2]) -> (App, Entity) {
        let mut app = App::new();
        app.insert_resource(Time::<()>::default())
            .init_resource::<Arena>()
            .init_resource::<SfxQueue>()
            .add_systems(
                Update,
                (move_animals, animal_attacks, kill_animals_in_flames).chain(),
            );
        let mut arena = Arena::default();
        for y in 0..GRID_HEIGHT {
            for x in 0..GRID_WIDTH {
                let c = IVec2::new(x, y);
                let tile = if !corridor(c) {
                    Tile::HardBlock
                } else if soft.contains(&c) {
                    Tile::SoftBlock
                } else {
                    Tile::Floor
                };
                arena.set(c, tile);
            }
        }
        app.insert_resource(arena);
        for &cell in bombs {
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
        let e = app.world_mut().spawn(animal).id();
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

    fn spawn_player_at(app: &mut App, cell: IVec2) -> Entity {
        app.world_mut()
            .spawn((Player::new(0), SimPos::new(cell_to_world(cell))))
            .id()
    }

    #[test]
    fn bite_stuns_player_once_then_grace() {
        let (mut app, _) = sim_app(Animal::new(0, Species::Dog, IVec2::new(5, 1)), &[], &[]);
        let p = spawn_player_at(&mut app, IVec2::new(5, 1));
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
        let dog = Animal::new(0, Species::Dog, IVec2::new(5, 1));
        let (mut app, dog) = sim_app(dog, &[], &[IVec2::new(7, 1), IVec2::new(3, 1)]);
        for _ in 0..20 {
            advance(&mut app, 0.25);
            let cell = world_to_cell(app.world().get::<Animal>(dog).unwrap().pos);
            assert!((4..=6).contains(&cell.x), "escaped to {cell}");
        }
    }

    #[test]
    fn lion_hunts_down_and_kills_even_a_stunned_player() {
        let lion = Animal::new(0, Species::Lion, IVec2::new(8, 1));
        let (mut app, lion) = sim_app(lion, &[], &[]);
        let p = spawn_player_at(&mut app, IVec2::new(3, 1));
        app.world_mut().get_mut::<Player>(p).unwrap().stun = BITE_STUN_SECS + STUN_GRACE_SECS;
        advance(&mut app, 2.5);
        assert!(app.world().get::<Dead>(p).is_some(), "eaten");
        let lion = app.world().get::<Animal>(lion).unwrap();
        assert!(lion.attack > 0.0 || lion.cooldown > 0.0, "busy eating");
    }

    #[test]
    fn gorilla_climbs_over_blocks_and_punches_without_killing() {
        // Blocks at (5,1)..(7,1) between the gorilla and the player: only a climber gets through.
        let gorilla = Animal::new(0, Species::Gorilla, IVec2::new(3, 1));
        let soft = [IVec2::new(5, 1), IVec2::new(6, 1), IVec2::new(7, 1)];
        let (mut app, gorilla) = sim_app(gorilla, &soft, &[]);
        let p = spawn_player_at(&mut app, IVec2::new(8, 1));
        let mut max_lift: f32 = 0.0;
        for _ in 0..60 {
            advance(&mut app, 0.05);
            max_lift = max_lift.max(app.world().get::<Animal>(gorilla).unwrap().lift);
            if app.world().get::<Player>(p).unwrap().stunned() {
                break;
            }
        }
        assert!(max_lift > GORILLA_BLOCK_LIFT, "jumped onto the blocks");
        assert!(app.world().get::<Player>(p).unwrap().stunned(), "punched");
        assert!(app.world().get::<Dead>(p).is_none(), "gorillas don't kill");
        let cell = world_to_cell(app.world().get::<Animal>(gorilla).unwrap().pos);
        assert!(cell.x >= 6, "walked across the blocks, now at {cell}");
    }

    #[test]
    fn dogs_cannot_climb_blocks() {
        let dog = Animal::new(0, Species::Dog, IVec2::new(3, 1));
        let (mut app, dog) = sim_app(dog, &[IVec2::new(5, 1)], &[]);
        spawn_player_at(&mut app, IVec2::new(7, 1));
        for _ in 0..12 {
            advance(&mut app, 0.25);
            let a = app.world().get::<Animal>(dog).unwrap();
            assert!(world_to_cell(a.pos).x <= 4 && a.lift == 0.0);
        }
    }
}
