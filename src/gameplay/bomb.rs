//! Bomb placement, fuses, flames and chain reactions.

use bevy::prelude::*;

use super::RoundEntity;
use super::grid::{Arena, propagate_explosion};
use super::player::{Dead, LocalInput, PassableBombs, Player, SimPos, hitbox_cells};
use super::sprites::SpriteAssets;
use crate::shared::*;

#[derive(Component)]
pub struct Bomb {
    pub cell: IVec2,
    pub owner: Entity,
    pub range: u32,
    pub fuse: f32,
}

#[derive(Component)]
pub struct Flame {
    pub cell: IVec2,
    pub remaining: f32,
}

pub fn place_bombs(
    mut commands: Commands,
    mut input: ResMut<LocalInput>,
    arena: Res<Arena>,
    sprites: Res<SpriteAssets>,
    bombs: Query<&Bomb>,
    mut players: Query<(Entity, &Player, &SimPos, &mut PassableBombs, Has<Dead>)>,
) {
    if !std::mem::take(&mut input.bomb_queued) {
        return;
    }
    let Some((owner, player, pos)) = players
        .iter()
        .find(|(_, p, _, _, dead)| p.id == 0 && !dead)
        .map(|(e, p, pos, _, _)| (e, p, pos.cur))
    else {
        return;
    };

    let cell = world_to_cell(pos);
    let active = bombs.iter().filter(|b| b.owner == owner).count() as u32;
    if active >= player.max_bombs.min(MAX_BOMBS_CAP)
        || arena.get(cell) != Tile::Floor
        || bombs.iter().any(|b| b.cell == cell)
    {
        return;
    }
    let range = player.flame_range.min(MAX_FLAME_CAP);

    let bomb = commands
        .spawn((
            RoundEntity,
            Bomb {
                cell,
                owner,
                range,
                fuse: BOMB_FUSE_SECS,
            },
            sprites.bomb(),
            Transform::from_translation(cell_to_world(cell).extend(2.0)),
        ))
        .id();

    for (_, _, pos, mut passable, _) in &mut players {
        if hitbox_cells(pos.cur).any(|c| c == cell) {
            passable.0.push(bomb);
        }
    }
}

/// Any bomb touched by an active flame detonates after the chain-reaction delay.
pub fn ignite_bombs_in_flames(flames: Query<&Flame>, mut bombs: Query<&mut Bomb>) {
    for mut bomb in &mut bombs {
        if flames.iter().any(|f| f.cell == bomb.cell) {
            bomb.fuse = bomb.fuse.min(CHAIN_REACTION_DELAY_SECS);
        }
    }
}

pub fn tick_bombs(time: Res<Time>, mut bombs: Query<&mut Bomb>) {
    let dt = time.delta_secs();
    for mut bomb in &mut bombs {
        bomb.fuse -= dt;
    }
}

pub fn detonate_bombs(
    mut commands: Commands,
    mut arena: ResMut<Arena>,
    sprites: Res<SpriteAssets>,
    bombs: Query<(Entity, &Bomb)>,
) {
    // Propagate every bomb against the same pre-explosion grid, then apply destruction.
    let mut destroyed = Vec::new();
    for (entity, bomb) in &bombs {
        if bomb.fuse > 0.0 {
            continue;
        }
        commands.entity(entity).despawn();
        let explosion = propagate_explosion(&arena, bomb.cell, bomb.range);
        for flame in &explosion.cells {
            let (sprite, rotation) = sprites.flame(flame.part);
            commands.spawn((
                RoundEntity,
                Flame {
                    cell: flame.cell,
                    remaining: FLAME_DURATION_SECS,
                },
                sprite,
                Transform::from_translation(cell_to_world(flame.cell).extend(3.0))
                    .with_rotation(rotation),
            ));
        }
        destroyed.extend(explosion.destroyed);
    }

    for cell in destroyed {
        arena.set(cell, Tile::Floor);
        if let Some(e) = arena.soft_entities.remove(&cell) {
            commands.entity(e).despawn();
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
