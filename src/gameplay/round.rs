//! Round loop: round clock, Sudden Death wall drops, win/draw detection and match scoring.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::animal::Animal;
use super::audio::SfxQueue;
use super::bomb::Bomb;
use super::grid::Arena;
use super::items::Item;
use super::player::{Dead, Player, SimPos};
use super::sprites::{ARENA_HARD, SpriteAssets};
use super::{AppState, RoundEntity, restart_round};
use crate::shared::*;

/// Sudden Death ("Hurry Up") starts with this much of the round left...
pub const SUDDEN_DEATH_AT_SECS: f32 = 60.0;
/// ...but never in the first seconds of a round: the spiral starts on the P1 spawn corner.
pub const SUDDEN_DEATH_GRACE_SECS: f32 = 15.0;
pub const WALL_DROP_SECS: f32 = 0.4;
/// Everyone remaining dying within this window of each other is a draw.
pub const DRAW_WINDOW_SECS: f32 = 0.15;
/// How long the win/draw screen stays up before the next round (or the lobby, after the match).
pub const ROUND_OVER_SECS: f32 = 3.0;
pub const MATCH_OVER_SECS: f32 = 6.0;
pub const HURRY_BANNER_SECS: f32 = 2.5;
const WALL_FALL_SECS: f32 = 0.25;
const WALL_FALL_HEIGHT: f32 = 160.0;
const ROUND_COUNTDOWN_SECS: f32 = 3.0;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoundOutcome {
    Win(u8),
    Draw,
}

#[derive(Resource, Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Scoreboard {
    /// Round wins per player slot.
    pub wins: Vec<u8>,
    pub wins_needed: u8,
    /// Result of the round that just ended; `None` while a round is being played.
    pub outcome: Option<RoundOutcome>,
    /// Match winner, once someone reaches `wins_needed`.
    pub champion: Option<u8>,
}

impl Scoreboard {
    pub fn new(wins_needed: u8) -> Self {
        Self {
            wins: vec![0; MAX_PLAYERS],
            wins_needed: wins_needed.max(1),
            outcome: None,
            champion: None,
        }
    }

    pub fn wins(&self, slot: usize) -> u8 {
        self.wins.get(slot).copied().unwrap_or(0)
    }

    /// Score a finished round. Draws score nothing.
    pub fn record(&mut self, outcome: RoundOutcome) {
        self.outcome = Some(outcome);
        if let RoundOutcome::Win(p) = outcome {
            let i = usize::from(p);
            if self.wins.len() <= i {
                self.wins.resize(i + 1, 0);
            }
            self.wins[i] += 1;
            if self.wins[i] >= self.wins_needed.max(1) {
                self.champion = Some(p);
            }
        }
    }
}

/// Decide the round once at most one player is left, but only after `DRAW_WINDOW_SECS` have
/// passed since the latest death: if the survivor dies within that window too, it's a draw.
/// Running out of time with several players alive is also a draw.
pub fn decide(
    participants: usize,
    alive: &[usize],
    last_death: Option<f32>,
    now: f32,
    time_up: bool,
) -> Option<RoundOutcome> {
    let settling = last_death.is_some_and(|t| now - t < DRAW_WINDOW_SECS);
    match alive {
        [_, _, ..] => time_up.then_some(RoundOutcome::Draw),
        _ if settling => None,
        [] => Some(RoundOutcome::Draw),
        [w] if participants >= 2 => Some(RoundOutcome::Win(*w as u8)),
        [_] => time_up.then_some(RoundOutcome::Draw),
    }
}

/// The interior of a `size` arena in an inward clockwise spiral, starting at the top-left corner.
pub fn spiral_order(size: IVec2) -> Vec<IVec2> {
    let (mut x0, mut y0, mut x1, mut y1) = (1, 1, size.x - 2, size.y - 2);
    let mut out = Vec::new();
    while x0 <= x1 && y0 <= y1 {
        out.extend((x0..=x1).map(|x| IVec2::new(x, y0)));
        out.extend((y0 + 1..=y1).map(|y| IVec2::new(x1, y)));
        if y0 < y1 {
            out.extend((x0..x1).rev().map(|x| IVec2::new(x, y1)));
        }
        if x0 < x1 {
            out.extend((y0 + 1..y1).rev().map(|y| IVec2::new(x0, y)));
        }
        (x0, y0, x1, y1) = (x0 + 1, y0 + 1, x1 - 1, y1 - 1);
    }
    out
}

/// Wall-drop schedule: one wall every `WALL_DROP_SECS` (the first immediately) along the spiral.
/// Cells that are already solid pillars are skipped without spending a step.
pub struct SuddenDeath {
    order: Vec<IVec2>,
    /// f64 so summing thousands of fixed ticks doesn't drift off the 0.4 s grid.
    elapsed: f64,
    steps: usize,
    next: usize,
}

impl SuddenDeath {
    pub fn new(size: IVec2) -> Self {
        Self {
            order: spiral_order(size),
            elapsed: 0.0,
            steps: 0,
            next: 0,
        }
    }

    /// Cells to turn into walls on this tick, then advance the clock by `dt`.
    pub fn advance(&mut self, dt: f32, is_hard: impl Fn(IVec2) -> bool) -> Vec<IVec2> {
        let due = (self.elapsed / f64::from(WALL_DROP_SECS) + 1e-6) as usize + 1;
        self.elapsed += f64::from(dt);
        let mut out = Vec::new();
        while self.steps < due {
            let Some(i) = (self.next..self.order.len()).find(|&i| !is_hard(self.order[i])) else {
                break;
            };
            out.push(self.order[i]);
            self.next = i + 1;
            self.steps += 1;
        }
        out
    }
}

/// Authoritative round bookkeeping. Clients only use `time_left` and `countdown` (from snapshots).
#[derive(Resource, Default)]
pub struct RoundState {
    pub countdown: f32,
    pub time_left: f32,
    clock: f32,
    sudden_death: Option<SuddenDeath>,
    deaths: Vec<(usize, f32)>,
    /// Seconds since the round was decided (the win/draw screen is up).
    over_for: Option<f32>,
}

impl RoundState {
    pub fn new(round_secs: u16) -> Self {
        Self {
            countdown: ROUND_COUNTDOWN_SECS,
            time_left: f32::from(round_secs),
            ..default()
        }
    }
    pub fn tick_countdown(&mut self, dt: f32) {
        self.countdown = (self.countdown - dt).max(0.0);
    }
}

/// Round time left at which Sudden Death begins.
pub fn sudden_death_start(round_secs: u16) -> f32 {
    SUDDEN_DEATH_AT_SECS.min(f32::from(round_secs) - SUDDEN_DEATH_GRACE_SECS)
}

/// Whether Sudden Death is running (works from the replicated clock alone).
pub fn sudden_death_active(settings: &MatchSettings, time_left: f32) -> bool {
    settings.sudden_death && time_left <= sudden_death_start(settings.round_secs)
}

/// Whether the "HURRY UP!" banner should show.
pub fn hurry_banner(settings: &MatchSettings, time_left: f32) -> bool {
    sudden_death_active(settings, time_left)
        && time_left > sudden_death_start(settings.round_secs) - HURRY_BANNER_SECS
}

/// One fixed tick of the round loop (after the simulation): clock, Sudden Death, deaths,
/// the win/draw decision, and moving on to the next round or back to the lobby.
pub fn tick_round(
    mut commands: Commands,
    time: Res<Time>,
    settings: Res<MatchSettings>,
    mut state: ResMut<RoundState>,
    mut score: ResMut<Scoreboard>,
    mut arena: ResMut<Arena>,
    sprites: Res<SpriteAssets>,
    mut sfx: ResMut<SfxQueue>,
    mut next_state: ResMut<NextState<AppState>>,
    players: Query<(Entity, &Player, &SimPos, Has<Dead>)>,
    bombs: Query<(Entity, &Bomb)>,
    items: Query<(Entity, &Item)>,
    mut animals: Query<&mut Animal>,
) {
    let dt = time.delta_secs();
    state.clock += dt;
    if let Some(over) = &mut state.over_for {
        *over += dt;
        if score.champion.is_some() {
            if *over >= MATCH_OVER_SECS {
                next_state.set(AppState::Lobby);
            }
        } else if *over >= ROUND_OVER_SECS {
            state.over_for = None;
            commands.run_system_cached(restart_round);
        }
        return;
    }

    state.time_left = (state.time_left - dt).max(0.0);
    let clock = state.clock;
    for (_, p, _, dead) in &players {
        if dead && !state.deaths.iter().any(|&(id, _)| id == p.id) {
            state.deaths.push((p.id, clock));
        }
    }

    if sudden_death_active(&settings, state.time_left) {
        if state.sudden_death.is_none() {
            sfx.push(Sfx::HurryUp);
        }
        let drops = state
            .sudden_death
            .get_or_insert_with(|| SuddenDeath::new(arena.size))
            .advance(dt, |c| arena.get(c) == Tile::HardBlock);
        if !drops.is_empty() {
            sfx.push(Sfx::WallDrop);
        }
        for cell in drops {
            arena.set(cell, Tile::HardBlock);
            if let Some(e) = arena.soft_entities.remove(&cell) {
                commands.entity(e).despawn();
            }
            spawn_wall(&mut commands, &sprites, cell);
            // Crush whatever is on the tile.
            for (e, _, pos, dead) in &players {
                if !dead && world_to_cell(pos.cur) == cell {
                    commands.entity(e).insert(Dead);
                }
            }
            for (e, b) in &bombs {
                if b.cell() == Some(cell) {
                    commands.entity(e).despawn();
                }
            }
            for mut animal in &mut animals {
                if world_to_cell(animal.pos) == cell {
                    animal.kill(&mut sfx);
                }
            }
            for (e, i) in &items {
                if i.cell == cell {
                    commands.entity(e).despawn();
                }
            }
        }
    }

    let alive: Vec<usize> = players
        .iter()
        .filter(|(.., dead)| !dead)
        .map(|(_, p, ..)| p.id)
        .collect();
    let last_death = state.deaths.iter().map(|d| d.1).reduce(f32::max);
    let time_up = state.time_left <= 0.0;
    if let Some(outcome) = decide(players.iter().len(), &alive, last_death, clock, time_up) {
        info!("Round over: {outcome:?}");
        score.record(outcome);
        state.over_for = Some(0.0);
    }
}

/// A Sudden Death pillar falling into place (render only).
#[derive(Component)]
pub struct WallFall {
    t: f32,
    target: Vec2,
}

pub fn spawn_wall(commands: &mut Commands, sprites: &SpriteAssets, cell: IVec2) {
    let target = cell_to_world(cell);
    commands.spawn((
        RoundEntity,
        WallFall { t: 0.0, target },
        sprites.tile(ARENA_HARD),
        Transform::from_translation((target + Vec2::Y * WALL_FALL_HEIGHT).extend(4.5)),
    ));
}

pub fn animate_walls(
    time: Res<Time>,
    mut commands: Commands,
    mut walls: Query<(Entity, &mut WallFall, &mut Transform)>,
) {
    for (e, mut fall, mut tf) in &mut walls {
        fall.t += time.delta_secs();
        let left = (1.0 - fall.t / WALL_FALL_SECS).max(0.0);
        let p = fall.target + Vec2::Y * WALL_FALL_HEIGHT * left * left;
        tf.translation = p.extend(if left > 0.0 { 4.5 } else { 1.0 });
        tf.scale = Vec3::new(1.0 + 0.4 * left, 1.0 + 0.4 * left, 1.0);
        if left == 0.0 {
            commands.entity(e).remove::<WallFall>();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::map::MapData;

    const TICK: f32 = 1.0 / 60.0;
    const CLASSIC: IVec2 = IVec2::new(17, 13);

    #[test]
    fn spiral_walks_the_interior_inward_clockwise() {
        let s = spiral_order(CLASSIC);
        assert_eq!(s.len(), 15 * 11);
        let unique: std::collections::HashSet<_> = s.iter().collect();
        assert_eq!(unique.len(), s.len());
        assert!(
            s.iter()
                .all(|c| (1..=15).contains(&c.x) && (1..=11).contains(&c.y))
        );
        // Top row left to right, then down the right edge, back along the bottom, up the left.
        assert_eq!(&s[..2], &[IVec2::new(1, 1), IVec2::new(2, 1)]);
        assert_eq!(s[14], IVec2::new(15, 1));
        assert_eq!(s[15], IVec2::new(15, 2));
        assert_eq!(s[24], IVec2::new(15, 11));
        assert_eq!(s[25], IVec2::new(14, 11));
        assert_eq!(s[38], IVec2::new(1, 11));
        assert_eq!(s[47], IVec2::new(1, 2));
        // Second ring starts just inside the first.
        assert_eq!(s[48], IVec2::new(2, 2));
        // The innermost ring is the middle row, ending right of center.
        assert_eq!(s.last(), Some(&IVec2::new(10, 6)));
        for w in s.windows(2) {
            let d = (w[1] - w[0]).abs();
            assert_eq!(d.x + d.y, 1, "spiral stays connected: {w:?}");
        }
    }

    /// Run Sudden Death for `secs` against `arena`, applying drops; returns (tick, cell) pairs.
    fn run(arena: &mut Arena, secs: f32) -> Vec<(u32, IVec2)> {
        let mut sd = SuddenDeath::new(CLASSIC);
        let mut log = Vec::new();
        for tick in 0..(secs / TICK).round() as u32 {
            for c in sd.advance(TICK, |c| arena.get(c) == Tile::HardBlock) {
                arena.set(c, Tile::HardBlock);
                log.push((tick, c));
            }
        }
        log
    }

    #[test]
    fn walls_drop_every_0_4s_skipping_pillars() {
        let mut arena = Arena::from_map(
            &MapData {
                soft_block_chance: 0.0,
                ..default()
            },
            &mut rand::rng(),
        );
        let log = run(&mut arena, 1.0);
        // t = 0, 0.4, 0.8 s -> ticks 0, 24, 48.
        assert_eq!(
            log,
            vec![
                (0, IVec2::new(1, 1)),
                (24, IVec2::new(2, 1)),
                (48, IVec2::new(3, 1)),
            ]
        );

        // The second ring passes pillars at even coordinates without spending a step on them.
        let mut arena = Arena::from_map(
            &MapData {
                soft_block_chance: 0.0,
                ..default()
            },
            &mut rand::rng(),
        );
        let pillars = spiral_order(CLASSIC)
            .into_iter()
            .filter(|&c| arena.get(c) == Tile::HardBlock)
            .count();
        assert_eq!(pillars, 35);
        let open = 15 * 11 - pillars;
        let log = run(&mut arena, open as f32 * WALL_DROP_SECS + 2.0);
        assert_eq!(log.len(), open, "every open cell gets exactly one wall");
        let gaps: Vec<_> = log.windows(2).map(|w| w[1].0 - w[0].0).collect();
        assert!(gaps.iter().all(|&g| g == 24), "{gaps:?}");
        assert!(log.iter().all(|&(_, c)| c.x % 2 == 1 || c.y % 2 == 1));
        let s = spiral_order(CLASSIC);
        assert!(
            log.windows(2).all(|w| {
                let pos = |c| s.iter().position(|&x| x == c).unwrap();
                pos(w[0].1) < pos(w[1].1)
            }),
            "drops follow the spiral"
        );
    }

    #[test]
    fn draw_window_decides_win_or_draw() {
        use RoundOutcome::*;
        // Several alive: keep playing; time up is a draw.
        assert_eq!(decide(4, &[0, 1], Some(1.0), 5.0, false), None);
        assert_eq!(decide(4, &[0, 1], None, 5.0, true), Some(Draw));
        // Last two died in the same tick: draw once the window has passed.
        assert_eq!(decide(2, &[], Some(3.0), 3.0, false), None);
        assert_eq!(
            decide(2, &[], Some(3.0), 3.0 + DRAW_WINDOW_SECS, false),
            Some(Draw)
        );
        // One survivor: no decision until the window passes, then a win.
        assert_eq!(decide(3, &[2], Some(3.0), 3.1, false), None);
        assert_eq!(decide(3, &[2], Some(3.0), 3.16, false), Some(Win(2)));
        // A solo round only ends on time.
        assert_eq!(decide(1, &[0], None, 9.0, false), None);
        assert_eq!(decide(1, &[0], None, 9.0, true), Some(Draw));
    }

    /// Feed a death timeline through `decide` tick by tick, like `tick_round` does.
    fn play_out(deaths: &[(usize, f32)]) -> RoundOutcome {
        let players = 3;
        for tick in 0..600 {
            let now = tick as f32 * TICK;
            let dead: Vec<_> = deaths.iter().filter(|d| d.1 <= now).collect();
            let alive: Vec<usize> = (0..players)
                .filter(|p| !dead.iter().any(|d| d.0 == *p))
                .collect();
            let last = dead.iter().map(|d| d.1).reduce(f32::max);
            if let Some(o) = decide(players, &alive, last, now, false) {
                return o;
            }
        }
        panic!("undecided");
    }

    #[test]
    fn deaths_within_0_15s_are_a_draw() {
        use RoundOutcome::*;
        assert_eq!(play_out(&[(0, 1.0), (1, 2.0), (2, 2.1)]), Draw);
        assert_eq!(play_out(&[(0, 1.0), (1, 2.0), (2, 2.0)]), Draw);
        assert_eq!(play_out(&[(0, 1.0), (1, 2.0), (2, 2.3)]), Win(2));
        assert_eq!(play_out(&[(0, 1.0), (2, 1.2)]), Win(1));
    }

    #[test]
    fn scoring_counts_wins_until_a_champion() {
        let mut s = Scoreboard::new(2);
        s.record(RoundOutcome::Win(3));
        assert_eq!((s.wins(3), s.champion), (1, None));
        s.record(RoundOutcome::Draw);
        assert_eq!(s.outcome, Some(RoundOutcome::Draw));
        assert_eq!(s.wins.iter().map(|&w| u32::from(w)).sum::<u32>(), 1);
        s.record(RoundOutcome::Win(1));
        s.record(RoundOutcome::Win(3));
        assert_eq!(s.champion, Some(3));
        assert_eq!((s.wins(1), s.wins(3)), (1, 2));
        // Best-of-1 ends on the first win.
        let mut s = Scoreboard::new(1);
        s.record(RoundOutcome::Win(9));
        assert_eq!(s.champion, Some(9));
    }

    #[test]
    fn hurry_banner_shows_when_sudden_death_starts() {
        let mut settings = MatchSettings::default();
        assert!(!hurry_banner(&settings, 61.0));
        assert!(hurry_banner(&settings, 60.0));
        assert!(!hurry_banner(&settings, 57.0));
        // Short rounds keep a grace period before the spiral starts on the spawn corners.
        settings.round_secs = 60;
        assert!(!sudden_death_active(&settings, 59.0));
        assert!(sudden_death_active(&settings, 45.0));
        assert!(hurry_banner(&settings, 44.0));
        settings.sudden_death = false;
        assert!(!hurry_banner(&settings, 44.0));
    }

    #[test]
    fn tick_countdown_goes_to_0() {
        let mut round = RoundState::new(60);
        for _ in 0..31 {
            round.tick_countdown(0.1);
        }
        assert_eq!(round.countdown, 0.0);
    }
}
