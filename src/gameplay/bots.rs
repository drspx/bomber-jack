//! Basic AI bots for local testing: flee blast zones, bomb soft blocks or nearby enemies when an
//! escape route exists, collect items, otherwise wander.

use std::collections::{HashMap, HashSet, VecDeque};

use bevy::prelude::*;
use rand::RngExt;
use rand::prelude::IndexedRandom;
use rand::seq::SliceRandom;

use super::animal::Animal;
use super::bomb::{Bomb, Flame};
use super::grid::{Arena, propagate_explosion};
use super::items::{Disease, Item};
use super::player::{Dead, Player, PlayerInput, SimPos, hitbox_cells};
use crate::shared::*;

#[derive(Component, Default)]
pub struct Bot {
    wander: Option<IVec2>,
    wander_distance: Option<usize>,
    direction_order: Option<[Dir; 4]>,
}

fn reachable_cells(start: IVec2, walkable: impl Fn(IVec2) -> bool) -> Vec<(IVec2, usize)> {
    let mut seen = HashSet::from([start]);
    let mut queue = VecDeque::from([(start, 0)]);
    let mut reachable = Vec::new();

    while let Some((cell, distance)) = queue.pop_front() {
        reachable.push((cell, distance));
        for dir in Dir::ALL {
            let next = cell + dir.grid_delta();
            if seen.insert(next) && walkable(next) {
                queue.push_back((next, distance + 1));
            }
        }
    }
    reachable
}

fn choose_wander_target(
    start: IVec2,
    walkable: impl Fn(IVec2) -> bool,
    preferred_distance: usize,
    rng: &mut impl rand::Rng,
) -> Option<IVec2> {
    let reachable = reachable_cells(start, walkable);
    let distance = reachable
        .iter()
        .filter(|(_, distance)| *distance > 0)
        .map(|(_, distance)| *distance)
        .min_by_key(|distance| distance.abs_diff(preferred_distance))?;
    let targets: Vec<IVec2> = reachable
        .into_iter()
        .filter_map(|(cell, d)| (d == distance).then_some(cell))
        .collect();
    targets.choose(rng).copied()
}

/// Breadth-first search over `walkable` cells. Returns the first step from `start` toward the
/// nearest cell satisfying `goal` (`start` itself if it already does).
pub(super) fn first_step(
    start: IVec2,
    walkable: impl Fn(IVec2) -> bool,
    goal: impl Fn(IVec2) -> bool,
) -> Option<IVec2> {
    let mut rng = rand::rng();
    let mut direction_order = Dir::ALL;
    direction_order.shuffle(&mut rng);
    first_step_with_order(start, walkable, goal, direction_order)
}

fn first_step_with_order(
    start: IVec2,
    walkable: impl Fn(IVec2) -> bool,
    goal: impl Fn(IVec2) -> bool,
    direction_order: [Dir; 4],
) -> Option<IVec2> {
    let mut first: HashMap<IVec2, IVec2> = HashMap::from([(start, start)]);
    let mut queue = VecDeque::from([start]);

    while let Some(c) = queue.pop_front() {
        if goal(c) {
            return first.get(&c).copied();
        }
        for d in direction_order {
            let n = c + d.grid_delta();
            if !first.contains_key(&n) && walkable(n) {
                let step = if c == start { n } else { first[&c] };
                first.insert(n, step);
                queue.push_back(n);
            }
        }
    }
    None
}

fn first_step_outside(
    start: IVec2,
    walkable: impl Fn(IVec2) -> bool,
    forbidden: impl Fn(IVec2) -> bool,
    direction_order: [Dir; 4],
) -> Option<IVec2> {
    first_step_with_order(
        start,
        |cell| cell == start || (walkable(cell) && !forbidden(cell)),
        |cell| cell != start && !forbidden(cell),
        direction_order,
    )
}

/// Direction that moves a player at `pos` (in `cell`) toward `next`, first re-centering on the
/// lane so turns don't snag on pillar corners.
fn steer(pos: Vec2, cell: IVec2, next: IVec2) -> Option<Dir> {
    const SLACK: f32 = 5.0;
    let off = pos - cell_to_world(cell);
    let toward_center = |axis_x: bool| {
        let o = if axis_x { off.x } else { off.y };
        (o.abs() > SLACK).then_some(match (axis_x, o > 0.0) {
            (true, true) => Dir::Left,
            (true, false) => Dir::Right,
            (false, true) => Dir::Down,
            (false, false) => Dir::Up,
        })
    };
    let step = next - cell;
    if step == IVec2::ZERO {
        return toward_center(off.x.abs() > off.y.abs());
    }
    let dir = Dir::ALL.into_iter().find(|d| d.grid_delta() == step)?;
    toward_center(!dir.is_horizontal()).or(Some(dir))
}

pub fn bot_think(
    arena: Res<Arena>,
    bombs: Query<&Bomb>,
    flames: Query<&Flame>,
    items: Query<&Item>,
    players: Query<(Entity, &SimPos), (With<Player>, Without<Dead>)>,
    animals: Query<&Animal>,
    mut bots: Query<(Entity, &Player, &SimPos, &mut PlayerInput, &mut Bot), Without<Dead>>,
) {
    let grounded: Vec<(IVec2, &Bomb)> = bombs.iter().filter_map(|b| Some((b.cell()?, b))).collect();
    let fire: HashSet<IVec2> = flames.iter().map(|f| f.cell).collect();
    let mut danger = fire.clone();
    for &(cell, b) in &grounded {
        danger.extend(
            propagate_explosion(&arena, cell, b.range)
                .cells
                .iter()
                .map(|f| f.cell),
        );
    }
    // Keep clear of animals: their tile and the one they're heading for, and every tile next
    // to a lion or gorilla (one kills, the other has long arms).
    for animal in animals.iter().filter(|a| a.alive) {
        let cell = world_to_cell(animal.pos);
        danger.insert(cell);
        danger.insert(cell + animal.facing.grid_delta());
        if animal.species != Species::Dog {
            danger.extend(Dir::ALL.map(|d| cell + d.grid_delta()));
        }
    }
    let item_cells: HashSet<IVec2> = items.iter().map(|i| i.cell).collect();
    let mut rng = rand::rng();

    for (me, player, pos, mut input, mut bot) in &mut bots {
        let cell = world_to_cell(pos.cur);
        let walkable = |c: IVec2| {
            arena.get(c) == Tile::Floor
                && !fire.contains(&c)
                && (c == cell || !grounded.iter().any(|&(bc, _)| bc == c))
        };
        let safe = |c: IVec2| walkable(c) && !danger.contains(&c);
        let direction_order = *bot.direction_order.get_or_insert_with(|| {
            let mut order = Dir::ALL;
            order.shuffle(&mut rng);
            order
        });
        let enemies: Vec<IVec2> = players
            .iter()
            .filter(|&(e, _)| e != me)
            .map(|(_, p)| world_to_cell(p.cur))
            .collect();
        let next_to_soft = |c: IVec2| {
            Dir::ALL
                .iter()
                .any(|d| arena.get(c + d.grid_delta()).is_soft())
        };

        // Flames hit the whole hitbox, so any overlapped danger cell counts.
        let next = if hitbox_cells(pos.cur).any(|c| danger.contains(&c)) {
            first_step_with_order(
                cell,
                safe,
                |c| c != cell && !danger.contains(&c),
                direction_order,
            )
        } else {
            let own: Vec<&Bomb> = bombs.iter().filter(|b| b.owner == me).collect();
            if player.trigger && own.iter().any(|b| b.cell().is_some()) {
                input.action = true;
            }
            let centered = pos.cur.distance(cell_to_world(cell)) < 8.0;
            let enemy_close = enemies.iter().any(|e| {
                let d = (*e - cell).abs();
                (d.x == 0 || d.y == 0) && d.x + d.y <= 2
            });
            let bomb_here = (next_to_soft(cell) || enemy_close)
                && (own.len() as u32) < player.max_bombs
                && !player.diseases.has(Disease::Constipation)
                && {
                    let blast: HashSet<IVec2> =
                        propagate_explosion(&arena, cell, player.bomb_range())
                            .cells
                            .iter()
                            .map(|f| f.cell)
                            .collect();
                    first_step_outside(cell, safe, |c| blast.contains(&c), direction_order)
                        .is_some()
                };
            // Center on the tile first, then drop the bomb.
            input.bomb |= bomb_here && centered;
            bomb_here
                .then_some(cell)
                .or_else(|| {
                    first_step_with_order(cell, safe, |c| item_cells.contains(&c), direction_order)
                })
                .or_else(|| {
                    first_step_with_order(
                        cell,
                        safe,
                        |c| c != cell && next_to_soft(c),
                        direction_order,
                    )
                })
                .or_else(|| {
                    first_step_with_order(
                        cell,
                        safe,
                        |c| c != cell && enemies.iter().any(|e| (*e - c).abs().element_sum() == 1),
                        direction_order,
                    )
                })
                .or_else(|| {
                    if bot.wander.is_none_or(|w| w == cell) {
                        let preferred_distance = *bot
                            .wander_distance
                            .get_or_insert_with(|| rng.random_range(3..=7));
                        bot.wander = choose_wander_target(cell, safe, preferred_distance, &mut rng);
                    }
                    let target = bot.wander?;
                    let step = first_step_with_order(cell, safe, |c| c == target, direction_order);
                    if step.is_none() {
                        bot.wander = None;
                    }
                    step
                })
        };
        input.dir = next.and_then(|n| steer(pos.cur, cell, n));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bfs_finds_first_step_around_walls() {
        // Wall column at x=4 except a gap at y=5.
        let walkable =
            |c: IVec2| (0..17).contains(&c.x) && (0..13).contains(&c.y) && (c.x != 4 || c.y == 5);
        let step = first_step(IVec2::new(3, 3), walkable, |c| c == IVec2::new(6, 3));
        assert_eq!(step, Some(IVec2::new(3, 4)));
        assert_eq!(
            first_step(IVec2::new(3, 3), walkable, |c| c == IVec2::new(3, 3)),
            Some(IVec2::new(3, 3))
        );
    }

    #[test]
    fn bfs_keeps_tie_breaking_stable_with_a_fixed_direction_order() {
        let open = |cell: IVec2| (0..5).contains(&cell.x) && (0..5).contains(&cell.y);
        let order = [Dir::Right, Dir::Up, Dir::Left, Dir::Down];
        let start = IVec2::new(2, 2);
        let goal = IVec2::new(3, 3);
        assert_eq!(
            first_step_with_order(start, open, |c| c == goal, order),
            Some(start + Dir::Right.grid_delta())
        );
        assert_eq!(
            first_step_with_order(start, open, |c| c == goal, order),
            Some(start + Dir::Right.grid_delta())
        );
    }

    #[test]
    fn bfs_avoids_danger_cells_while_fleeing() {
        let safe = |cell: IVec2| {
            (0..3).contains(&cell.x) && (0..3).contains(&cell.y) && cell != IVec2::new(1, 1)
        };
        let start = IVec2::new(0, 1);
        let goal = IVec2::new(2, 1);
        let step = first_step_with_order(
            start,
            safe,
            |cell| cell != start && cell != IVec2::new(1, 1) && cell == goal,
            [Dir::Right, Dir::Up, Dir::Down, Dir::Left],
        );
        assert_eq!(step, Some(IVec2::new(0, 0)));
    }

    #[test]
    fn bomb_escape_check_does_not_count_paths_through_its_blast() {
        let corridor = |cell: IVec2| (0..3).contains(&cell.x) && cell.y == 0;
        let blast = |cell: IVec2| cell.x <= 1 && cell.y == 0;
        assert_eq!(
            first_step_outside(
                IVec2::ZERO,
                corridor,
                blast,
                [Dir::Right, Dir::Up, Dir::Down, Dir::Left],
            ),
            None
        );
    }

    #[test]
    fn wander_targets_are_reachable_and_match_preferred_distance() {
        let open = |cell: IVec2| (0..5).contains(&cell.x) && (0..5).contains(&cell.y);
        let start = IVec2::new(2, 2);
        let target = choose_wander_target(start, open, 3, &mut rand::rng()).unwrap();
        assert!(open(target));
        assert_eq!((target - start).abs().element_sum(), 3);
    }

    #[test]
    fn wander_target_uses_nearest_reachable_distance_when_preference_is_unavailable() {
        let corridor = |cell: IVec2| (0..4).contains(&cell.x) && cell.y == 0;
        let target = choose_wander_target(IVec2::ZERO, corridor, 7, &mut rand::rng()).unwrap();
        assert!((1..4).contains(&target.x));
        assert_eq!(target.y, 0);
    }

    #[test]
    fn steer_recenters_before_turning() {
        let cell = IVec2::new(3, 3);
        let pos = cell_to_world(cell) + Vec2::new(20.0, 0.0);
        assert_eq!(steer(pos, cell, cell + IVec2::Y), Some(Dir::Left));
        assert_eq!(
            steer(cell_to_world(cell), cell, cell + IVec2::Y),
            Some(Dir::Down)
        );
    }
}
