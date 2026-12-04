//! Power-up drops and pickups, plus the Skull / Super Bad Disease state machine.

use bevy::prelude::*;
use rand::seq::{IndexedRandom, SliceRandom};
use rand::{Rng, RngExt};

use super::RoundEntity;
use super::audio::SfxQueue;
use super::bomb::Flame;
use super::map::{MapData, POWERUP_KINDS, PowerupRule};
use super::player::{Dead, Player, SimPos};
use super::sprites::SpriteAssets;
use crate::shared::*;

/// Power-up kinds; discriminants are the `items_sheet.png` indices. Maps refer to them by name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Deserialize)]
pub enum Powerup {
    ExtraBomb,
    Flame,
    Skull,
    Kick,
    Skate,
    Punch,
    Grab,
    Spooge,
    GoldenBoy,
    Trigger,
    Jelly,
    SuperBad,
    Random,
    /// Rare golden drop (`JACKPOT_CHANCE` of item drops): `JACKPOT_POWERUPS` random good power-ups.
    Jackpot,
}

impl Powerup {
    pub const ALL: [Powerup; POWERUP_KINDS] = [
        Powerup::ExtraBomb,
        Powerup::Flame,
        Powerup::Skull,
        Powerup::Kick,
        Powerup::Skate,
        Powerup::Punch,
        Powerup::Grab,
        Powerup::Spooge,
        Powerup::GoldenBoy,
        Powerup::Trigger,
        Powerup::Jelly,
        Powerup::SuperBad,
        Powerup::Random,
        Powerup::Jackpot,
    ];

    pub fn id(self) -> usize {
        self as usize
    }

    fn is_curse(self) -> bool {
        matches!(self, Powerup::Skull | Powerup::SuperBad)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Disease {
    Poops,
    Constipation,
    HyperSpeed,
    Sloth,
    Reverse,
    ShortFuse,
    ShortFlame,
}

impl Disease {
    pub const ALL: [Disease; 7] = [
        Disease::Poops,
        Disease::Constipation,
        Disease::HyperSpeed,
        Disease::Sloth,
        Disease::Reverse,
        Disease::ShortFuse,
        Disease::ShortFlame,
    ];

    fn bit(self) -> u8 {
        1 << self as u8
    }

    fn conflicts(self, other: Disease) -> bool {
        use Disease::*;
        matches!(
            (self, other),
            (Poops, Constipation)
                | (Constipation, Poops)
                | (HyperSpeed, Sloth)
                | (Sloth, HyperSpeed)
        )
    }
}

/// Active curses and the time left before they wear off.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Diseases {
    mask: u8,
    pub timer: f32,
}

impl Diseases {
    pub fn has(&self, d: Disease) -> bool {
        self.mask & d.bit() != 0
    }

    /// Bit mask of active curses, for the network snapshot.
    pub fn mask(&self) -> u8 {
        self.mask
    }

    /// Mirror of a remote player's curses (clients only use it for the green flash).
    pub fn from_mask(mask: u8) -> Self {
        Self {
            mask,
            timer: DISEASE_SECS,
        }
    }

    pub fn is_sick(&self) -> bool {
        self.mask != 0
    }

    /// Replace any active curses with `curses` for a fresh `DISEASE_SECS`.
    pub fn infect(&mut self, curses: &[Disease]) {
        self.mask = curses.iter().fold(0, |m, d| m | d.bit());
        self.timer = DISEASE_SECS;
    }

    pub fn cure(&mut self) {
        *self = Self::default();
    }

    pub fn tick(&mut self, dt: f32) {
        if self.is_sick() {
            self.timer -= dt;
            if self.timer <= 0.0 {
                self.cure();
            }
        }
    }

    /// Contact between two players: a sick one passes its curses to a healthy one.
    pub fn spread(a: &mut Diseases, b: &mut Diseases) {
        match (a.is_sick(), b.is_sick()) {
            (true, false) => {
                *b = Diseases {
                    mask: a.mask,
                    timer: DISEASE_SECS,
                }
            }
            (false, true) => {
                *a = Diseases {
                    mask: b.mask,
                    timer: DISEASE_SECS,
                }
            }
            _ => {}
        }
    }
}

/// Up to `n` distinct random curses, dropping ones that contradict an earlier pick.
pub fn random_curses(n: usize, rng: &mut impl Rng) -> Vec<Disease> {
    let mut all = Disease::ALL;
    all.shuffle(rng);
    let mut picked: Vec<Disease> = Vec::new();
    for d in all.into_iter().take(n) {
        if !picked.iter().any(|p| p.conflicts(d)) {
            picked.push(d);
        }
    }
    picked
}

/// `ITEM_DROP_CHANCE` roll, then a `JACKPOT_CHANCE` roll for the golden Jackpot (unless
/// forbidden), else a weighted pick among the map's non-forbidden power-ups.
pub fn roll_drop(rules: &[PowerupRule; POWERUP_KINDS], rng: &mut impl Rng) -> Option<Powerup> {
    if !rng.random_bool(ITEM_DROP_CHANCE) {
        return None;
    }
    if !rules[Powerup::Jackpot.id()].forbidden && rng.random_bool(JACKPOT_CHANCE) {
        return Some(Powerup::Jackpot);
    }
    // The Jackpot only drops through its own roll above, never by weight.
    let weight = |r: &PowerupRule| if r.forbidden { 0 } else { r.weight };
    let rules = &rules[..Powerup::Jackpot.id()];
    let total: u32 = rules.iter().map(weight).sum();
    if total == 0 {
        return None;
    }
    let mut roll = rng.random_range(0..total);
    for (kind, rule) in Powerup::ALL.into_iter().zip(rules) {
        if roll < weight(rule) {
            return Some(kind);
        }
        roll -= weight(rule);
    }
    None
}

/// Apply a picked-up (or born-with) power-up to a player.
pub fn apply_powerup(
    player: &mut Player,
    kind: Powerup,
    rules: &[PowerupRule; POWERUP_KINDS],
    rng: &mut impl Rng,
) {
    match kind {
        Powerup::Skull => return player.diseases.infect(&random_curses(1, rng)),
        Powerup::SuperBad => return player.diseases.infect(&random_curses(3, rng)),
        Powerup::Random => {
            let pool: Vec<Powerup> = Powerup::ALL
                .into_iter()
                .filter(|&k| {
                    k != Powerup::Random && k != Powerup::Jackpot && !rules[k.id()].forbidden
                })
                .collect();
            if let Some(&k) = pool.choose(rng) {
                apply_powerup(player, k, rules, rng);
            }
            return;
        }
        Powerup::Jackpot => {
            let pool: Vec<Powerup> = Powerup::ALL
                .into_iter()
                .filter(|&k| {
                    !k.is_curse()
                        && !matches!(k, Powerup::Random | Powerup::Jackpot)
                        && !rules[k.id()].forbidden
                })
                .collect();
            player.diseases.cure();
            for _ in 0..JACKPOT_POWERUPS {
                if let Some(&k) = pool.choose(rng) {
                    apply_powerup(player, k, rules, rng);
                }
            }
            return;
        }
        _ => {}
    }
    player.diseases.cure();
    match kind {
        Powerup::ExtraBomb => player.max_bombs = (player.max_bombs + 1).min(MAX_BOMBS_CAP),
        Powerup::Flame => player.flame_range = (player.flame_range + 1).min(MAX_FLAME_CAP),
        Powerup::Skate => {
            player.speed_tiles = (player.speed_tiles + SKATE_STEP_TILES).min(MAX_SPEED_TILES)
        }
        Powerup::GoldenBoy => {
            player.golden = true;
            player.flame_range = MAX_FLAME_CAP;
        }
        Powerup::Kick => player.kick = true,
        Powerup::Punch => player.punch = true,
        Powerup::Grab => player.grab = true,
        // Jelly, Spooge and Trigger are mutually exclusive bomb modes.
        Powerup::Jelly | Powerup::Spooge | Powerup::Trigger => {
            player.jelly = kind == Powerup::Jelly;
            player.spooge = kind == Powerup::Spooge;
            player.trigger = kind == Powerup::Trigger;
        }
        Powerup::Skull | Powerup::SuperBad | Powerup::Random | Powerup::Jackpot => unreachable!(),
    }
}

#[derive(Component)]
pub struct Item {
    pub cell: IVec2,
    pub kind: Powerup,
    pub grace: f32,
}

pub fn spawn_item(
    commands: &mut Commands,
    sprites: &SpriteAssets,
    cell: IVec2,
    kind: Powerup,
) -> Entity {
    commands
        .spawn((
            RoundEntity,
            Item {
                cell,
                kind,
                grace: ITEM_GRACE_SECS,
            },
            sprites.item(kind),
            Transform::from_translation(cell_to_world(cell).extend(1.5)),
        ))
        .id()
}

/// Flames destroy items once their spawn grace period is over.
pub fn burn_items(
    time: Res<Time>,
    mut commands: Commands,
    flames: Query<&Flame>,
    mut items: Query<(Entity, &mut Item)>,
) {
    for (entity, mut item) in &mut items {
        if item.grace <= 0.0 && flames.iter().any(|f| f.cell == item.cell) {
            commands.entity(entity).despawn();
        }
        item.grace -= time.delta_secs();
    }
}

pub fn pickup_items(
    mut commands: Commands,
    map: Res<MapData>,
    items: Query<(Entity, &Item)>,
    mut players: Query<(&mut Player, &SimPos), Without<Dead>>,
    mut sfx: ResMut<SfxQueue>,
) {
    let mut rng = rand::rng();
    for (entity, item) in &items {
        if let Some((mut player, _)) = players
            .iter_mut()
            .find(|(_, pos)| world_to_cell(pos.cur) == item.cell)
        {
            let before = player.diseases.mask();
            apply_powerup(&mut player, item.kind, &map.powerups, &mut rng);
            let infected = player.diseases.is_sick() && player.diseases.mask() != before;
            sfx.push(match item.kind {
                Powerup::Jackpot => Sfx::Jackpot,
                _ if infected => Sfx::Disease,
                _ => Sfx::Pickup,
            });
            commands.entity(entity).despawn();
        }
    }
}

pub fn tick_diseases(time: Res<Time>, mut players: Query<&mut Player>) {
    for mut player in &mut players {
        player.diseases.tick(time.delta_secs());
    }
}

/// Overlapping hitboxes pass curses between players.
pub fn spread_diseases(
    mut players: Query<(&mut Player, &SimPos), Without<Dead>>,
    mut sfx: ResMut<SfxQueue>,
) {
    let mut pairs = players.iter_combinations_mut();
    while let Some([(mut a, pa), (mut b, pb)]) = pairs.fetch_next() {
        let d = (pa.cur - pb.cur).abs();
        if d.x < PLAYER_HITBOX
            && d.y < PLAYER_HITBOX
            && a.diseases.is_sick() != b.diseases.is_sick()
        {
            Diseases::spread(&mut a.diseases, &mut b.diseases);
            sfx.push(Sfx::Disease);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    fn rules() -> [PowerupRule; POWERUP_KINDS] {
        MapData::default().powerups
    }

    #[test]
    fn drop_rate_and_forbidden_items() {
        let mut rules = rules();
        rules[Powerup::ExtraBomb.id()].forbidden = true;
        let mut rng = StdRng::seed_from_u64(1);
        let drops: Vec<_> = (0..20_000)
            .filter_map(|_| roll_drop(&rules, &mut rng))
            .collect();
        let rate = drops.len() as f64 / 20_000.0;
        assert!((rate - ITEM_DROP_CHANCE).abs() < 0.02, "drop rate {rate}");
        assert!(!drops.contains(&Powerup::ExtraBomb));
        // Flame (weight 10) should drop ~5x as often as Golden Boy (weight 2).
        let count = |k| drops.iter().filter(|&&d| d == k).count() as f64;
        let ratio = count(Powerup::Flame) / count(Powerup::GoldenBoy);
        assert!((ratio - 5.0).abs() < 1.0, "weight ratio {ratio}");
    }

    #[test]
    fn jackpot_is_rare_and_can_be_forbidden() {
        let mut rules = rules();
        let mut rng = StdRng::seed_from_u64(7);
        let drops: Vec<_> = (0..200_000)
            .filter_map(|_| roll_drop(&rules, &mut rng))
            .collect();
        let rate =
            drops.iter().filter(|&&d| d == Powerup::Jackpot).count() as f64 / drops.len() as f64;
        assert!((rate - JACKPOT_CHANCE).abs() < 0.003, "jackpot rate {rate}");
        rules[Powerup::Jackpot.id()].forbidden = true;
        assert!(
            (0..20_000)
                .filter_map(|_| roll_drop(&rules, &mut rng))
                .all(|d| d != Powerup::Jackpot)
        );
    }

    #[test]
    fn jackpot_grants_ten_good_powerups() {
        // Only Extra Bomb, Flame and the curses allowed: every pick must be a +1 bomb or flame.
        let mut rules = rules();
        for (k, r) in Powerup::ALL.into_iter().zip(&mut rules) {
            r.forbidden = !matches!(
                k,
                Powerup::ExtraBomb | Powerup::Flame | Powerup::Skull | Powerup::SuperBad
            );
        }
        let mut rng = StdRng::seed_from_u64(8);
        for _ in 0..50 {
            let mut p = Player::new(0);
            p.diseases.infect(&[Disease::Sloth]);
            // Start at zero so ten picks of one kind can't hit its cap of 10.
            (p.max_bombs, p.flame_range) = (0, 0);
            apply_powerup(&mut p, Powerup::Jackpot, &rules, &mut rng);
            assert!(!p.diseases.is_sick(), "jackpot never curses and cures");
            assert_eq!(p.max_bombs + p.flame_range, JACKPOT_POWERUPS as u32);
        }
    }

    #[test]
    fn no_drop_when_everything_forbidden() {
        let mut rules = rules();
        for r in &mut rules {
            r.forbidden = true;
        }
        let mut rng = StdRng::seed_from_u64(2);
        assert!((0..1000).all(|_| roll_drop(&rules, &mut rng).is_none()));
    }

    #[test]
    fn stackables_cap_and_golden_boy() {
        let mut rng = StdRng::seed_from_u64(3);
        let mut p = Player::new(0);
        for _ in 0..20 {
            apply_powerup(&mut p, Powerup::ExtraBomb, &rules(), &mut rng);
            apply_powerup(&mut p, Powerup::Skate, &rules(), &mut rng);
        }
        assert_eq!(p.max_bombs, MAX_BOMBS_CAP);
        assert_eq!(p.speed_tiles, MAX_SPEED_TILES);
        apply_powerup(&mut p, Powerup::GoldenBoy, &rules(), &mut rng);
        p.diseases.infect(&[Disease::ShortFlame]);
        assert_eq!(p.bomb_range(), MAX_FLAME_CAP);
        p.golden = false;
        assert_eq!(p.bomb_range(), 1);
    }

    #[test]
    fn trigger_overrides_jelly_and_spooge() {
        let mut rng = StdRng::seed_from_u64(4);
        let mut p = Player::new(0);
        apply_powerup(&mut p, Powerup::Jelly, &rules(), &mut rng);
        apply_powerup(&mut p, Powerup::Spooge, &rules(), &mut rng);
        assert!(p.spooge && !p.jelly);
        apply_powerup(&mut p, Powerup::Trigger, &rules(), &mut rng);
        assert!(p.trigger && !p.spooge && !p.jelly);
    }

    #[test]
    fn disease_timer_and_cure() {
        let mut rng = StdRng::seed_from_u64(5);
        let mut p = Player::new(0);
        apply_powerup(&mut p, Powerup::Skull, &rules(), &mut rng);
        assert!(p.diseases.is_sick());
        p.diseases.tick(DISEASE_SECS - 0.1);
        assert!(p.diseases.is_sick());
        p.diseases.tick(0.2);
        assert!(!p.diseases.is_sick());

        apply_powerup(&mut p, Powerup::SuperBad, &rules(), &mut rng);
        assert!(p.diseases.is_sick());
        apply_powerup(&mut p, Powerup::Kick, &rules(), &mut rng);
        assert!(!p.diseases.is_sick(), "non-skull pickup cures");
    }

    #[test]
    fn super_bad_curses_never_conflict() {
        let mut rng = StdRng::seed_from_u64(6);
        for _ in 0..200 {
            let c = random_curses(3, &mut rng);
            assert!((2..=3).contains(&c.len()));
            for a in &c {
                assert!(!c.iter().any(|b| a.conflicts(*b)));
            }
        }
    }

    #[test]
    fn contagion_copies_curses_and_resets_timer() {
        let mut a = Diseases::default();
        a.infect(&[Disease::Reverse, Disease::Sloth]);
        a.tick(5.0);
        let mut b = Diseases::default();
        Diseases::spread(&mut a, &mut b);
        assert!(b.has(Disease::Reverse) && b.has(Disease::Sloth));
        assert_eq!(b.timer, DISEASE_SECS);
        assert_eq!(a.timer, DISEASE_SECS - 5.0);
        // Both sick: nothing changes.
        b.tick(1.0);
        Diseases::spread(&mut a, &mut b);
        assert_eq!(b.timer, DISEASE_SECS - 1.0);
    }
}
