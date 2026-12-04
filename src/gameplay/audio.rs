//! Sound effects and camera shake. Purely presentational: every role plays sounds for what it
//! sees. Sounds that can't be inferred from replicated state come from `SfxQueue`, which the
//! simulation fills and the server forwards to clients as `ServerMessage::Sfx`.

use bevy::audio::Volume;
use bevy::prelude::*;
use rand::RngExt;

use super::bomb::{Bomb, Flame};
use super::grid::FlamePart;
use super::player::Dead;
use super::round::{RoundOutcome, Scoreboard};
use super::{AppState, Role};
use crate::shared::Sfx;

#[derive(Resource, Default)]
pub struct SfxQueue {
    /// To play on this machine.
    pub play: Vec<Sfx>,
    /// To forward to network clients (drained by the server's broadcast).
    pub send: Vec<Sfx>,
}

impl SfxQueue {
    pub fn push(&mut self, sfx: Sfx) {
        self.play.push(sfx);
        self.send.push(sfx);
    }
}

#[derive(Resource)]
pub struct SoundAssets {
    pub bomb_drop: Handle<AudioSource>,
    pub fuse_hiss: Handle<AudioSource>,
    pub explosion: Handle<AudioSource>,
    pub pickup: Handle<AudioSource>,
    pub disease: Handle<AudioSource>,
    pub kick: Handle<AudioSource>,
    pub punch: Handle<AudioSource>,
    pub throw: Handle<AudioSource>,
    pub grab: Handle<AudioSource>,
    pub death: Handle<AudioSource>,
    pub wall_drop: Handle<AudioSource>,
    pub hurry_up: Handle<AudioSource>,
    pub round_win: Handle<AudioSource>,
    pub draw: Handle<AudioSource>,
    pub click: Handle<AudioSource>,
    pub bite: Handle<AudioSource>,
    pub yelp: Handle<AudioSource>,
    pub roar: Handle<AudioSource>,
    pub pound: Handle<AudioSource>,
    pub groan: Handle<AudioSource>,
    pub jackpot: Handle<AudioSource>,
}

impl FromWorld for SoundAssets {
    fn from_world(world: &mut World) -> Self {
        let server = world.resource::<AssetServer>();
        let load = |name: &str| server.load(format!("audio/{name}.wav"));
        Self {
            bomb_drop: load("bomb_drop"),
            fuse_hiss: load("fuse_hiss"),
            explosion: load("explosion"),
            pickup: load("pickup"),
            disease: load("disease"),
            kick: load("kick"),
            punch: load("punch"),
            throw: load("throw"),
            grab: load("grab"),
            death: load("death"),
            wall_drop: load("wall_drop"),
            hurry_up: load("hurry_up"),
            round_win: load("round_win"),
            draw: load("draw"),
            click: load("click"),
            bite: load("bite"),
            yelp: load("yelp"),
            roar: load("roar"),
            pound: load("pound"),
            groan: load("groan"),
            jackpot: load("jackpot"),
        }
    }
}

impl SoundAssets {
    fn of(&self, sfx: Sfx) -> (&Handle<AudioSource>, f32) {
        match sfx {
            Sfx::Kick => (&self.kick, 0.6),
            Sfx::Punch => (&self.punch, 0.7),
            Sfx::Throw => (&self.throw, 0.6),
            Sfx::Grab => (&self.grab, 0.5),
            Sfx::Pickup => (&self.pickup, 0.6),
            Sfx::Disease => (&self.disease, 0.7),
            Sfx::WallDrop => (&self.wall_drop, 0.7),
            Sfx::HurryUp => (&self.hurry_up, 0.9),
            Sfx::Bite => (&self.bite, 0.8),
            Sfx::Yelp => (&self.yelp, 0.7),
            Sfx::Roar => (&self.roar, 0.9),
            Sfx::Pound => (&self.pound, 0.8),
            Sfx::Groan => (&self.groan, 0.8),
            Sfx::Jackpot => (&self.jackpot, 0.9),
        }
    }
}

pub fn play(commands: &mut Commands, sound: &Handle<AudioSource>, volume: f32) {
    commands.spawn((
        AudioPlayer(sound.clone()),
        PlaybackSettings::DESPAWN.with_volume(Volume::Linear(volume)),
    ));
}

pub struct AudioPlugin;

impl Plugin for AudioPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SfxQueue>()
            .init_resource::<SoundAssets>()
            .init_resource::<Shake>()
            .add_systems(
                Update,
                (
                    play_queued,
                    (bomb_sounds, explosion_sounds, death_sounds, outcome_sounds)
                        .run_if(in_state(AppState::Match)),
                    shake_camera,
                ),
            );
    }
}

fn play_queued(
    mut commands: Commands,
    mut queue: ResMut<SfxQueue>,
    sounds: Res<SoundAssets>,
    role: Res<Role>,
) {
    let mut played = Vec::new();
    for sfx in std::mem::take(&mut queue.play) {
        // Several identical triggers in one frame (e.g. a wall drop crushing items) play once.
        if !played.contains(&sfx) {
            let (sound, volume) = sounds.of(sfx);
            play(&mut commands, sound, volume);
            played.push(sfx);
        }
    }
    if *role != Role::Host {
        queue.send.clear();
    }
}

/// A clunk when a bomb appears, plus a quiet fuse hiss that stops when the bomb despawns.
fn bomb_sounds(
    mut commands: Commands,
    sounds: Res<SoundAssets>,
    bombs: Query<Entity, Added<Bomb>>,
) {
    let mut first = true;
    for e in &bombs {
        if first {
            play(&mut commands, &sounds.bomb_drop, 0.5);
            first = false;
        }
        commands.entity(e).insert((
            AudioPlayer(sounds.fuse_hiss.clone()),
            PlaybackSettings::LOOP.with_volume(Volume::Linear(0.08)),
        ));
    }
}

/// Explosion booms (capped so chain reactions don't clip) and the shake they cause.
fn explosion_sounds(
    mut commands: Commands,
    sounds: Res<SoundAssets>,
    mut shake: ResMut<Shake>,
    flames: Query<&Flame, Added<Flame>>,
) {
    let centers = flames
        .iter()
        .filter(|f| f.part == FlamePart::Center)
        .count();
    for _ in 0..centers.min(2) {
        play(&mut commands, &sounds.explosion, 0.8);
    }
    for _ in 0..centers {
        shake.explosion();
    }
}

fn death_sounds(mut commands: Commands, sounds: Res<SoundAssets>, dead: Query<(), Added<Dead>>) {
    if !dead.is_empty() {
        play(&mut commands, &sounds.death, 0.8);
    }
}

fn outcome_sounds(
    mut commands: Commands,
    sounds: Res<SoundAssets>,
    score: Res<Scoreboard>,
    mut last: Local<Option<RoundOutcome>>,
) {
    if !score.is_changed() || score.outcome == *last {
        return;
    }
    *last = score.outcome;
    match score.outcome {
        Some(RoundOutcome::Win(_)) => play(&mut commands, &sounds.round_win, 0.9),
        Some(RoundOutcome::Draw) => play(&mut commands, &sounds.draw, 0.9),
        None => {}
    }
}

/// Camera shake for chain reactions: single bombs don't shake, several in quick succession do.
#[derive(Resource, Default)]
pub struct Shake {
    /// Recent explosions, decaying over time.
    chain: f32,
    trauma: f32,
}

const CHAIN_DECAY_PER_SEC: f32 = 4.0;
const CHAIN_SHAKE_THRESHOLD: f32 = 1.5;
const TRAUMA_PER_BLAST: f32 = 0.3;
const TRAUMA_DECAY_PER_SEC: f32 = 1.6;
const MAX_SHAKE_PX: f32 = 14.0;

impl Shake {
    pub fn explosion(&mut self) {
        self.chain += 1.0;
        if self.chain > CHAIN_SHAKE_THRESHOLD {
            self.trauma = (self.trauma + TRAUMA_PER_BLAST).min(1.0);
        }
    }

    pub fn tick(&mut self, dt: f32) {
        self.chain = (self.chain - CHAIN_DECAY_PER_SEC * dt).max(0.0);
        self.trauma = (self.trauma - TRAUMA_DECAY_PER_SEC * dt).max(0.0);
    }

    /// Offset magnitude: quadratic in trauma so small shakes stay subtle.
    pub fn amplitude(&self) -> f32 {
        self.trauma * self.trauma * MAX_SHAKE_PX
    }
}

fn shake_camera(
    time: Res<Time>,
    mut shake: ResMut<Shake>,
    arena: Res<super::grid::Arena>,
    mut cameras: Query<&mut Transform, With<Camera2d>>,
) {
    shake.tick(time.delta_secs());
    let amp = shake.amplitude();
    let mut rng = rand::rng();
    let offset = if amp > 0.0 {
        Vec2::new(rng.random_range(-1.0..=1.0), rng.random_range(-1.0..=1.0)) * amp
    } else {
        Vec2::ZERO
    };
    let pos = arena.center() + offset;
    for mut tf in &mut cameras {
        tf.translation.x = pos.x;
        tf.translation.y = pos.y;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_chains_shake_the_camera() {
        let mut s = Shake::default();
        s.explosion();
        assert_eq!(s.amplitude(), 0.0, "a lone bomb doesn't shake");
        s.tick(1.0);
        s.explosion();
        assert_eq!(s.amplitude(), 0.0, "spaced-out bombs don't either");
        s.explosion();
        s.explosion();
        assert!(s.amplitude() > 0.0, "a quick chain does");
        s.tick(1.0);
        assert_eq!(s.amplitude(), 0.0, "and it settles");
    }
}
