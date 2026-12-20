//! The first encounter. All distances are mesh coordinates (two per catalog unit).
pub(crate) mod contact;
use crate::construction::{Kind, Workshop, damage};
pub mod stress;

use crate::rotation::{BaseRotation, rotate};
use bevy::prelude::*;

const OPENING: [(f32, f32); 4] = [(315., 6.65), (35., 7.55), (112., 8.1), (248., 8.25)];
// Fixed spawn ticks and bearings. Introduce pairs, then tighten the final groups.
const LANES: [(u32, f32); 20] = [
    (165, 200.),
    (260, 142.),
    (360, 56.),
    (385, 75.),
    (530, 340.),
    (630, 265.),
    (655, 232.),
    (765, 178.),
    (900, 32.),
    (925, 8.),
    (975, 306.),
    (1095, 253.),
    (1230, 121.),
    (1255, 140.),
    (1290, 182.),
    (1430, 85.),
    (1575, 12.),
    (1620, 288.),
    (1725, 166.),
    (1755, 112.),
];
pub const TOTAL: u32 = (OPENING.len() + LANES.len()) as u32;
const DRONE_HP: u8 = 16;
const CORE_HP: u32 = 100;
const BREACH_DAMAGE: u32 = 20;
const MUZZLE: f32 = 3.69;
const ROUND_RANGE: f32 = 24.;
const ROUND_SPEED: f32 = 21.;
const DRONE_SPEED: f32 = 2.2;
pub const TRACK: f32 = 14.;
const SPAWN_RADIUS: f32 = 12.5;

pub struct Combat;

impl Plugin for Combat {
    fn build(&self, app: &mut App) {
        app.init_resource::<Encounter>()
            .init_resource::<Workshop>()
            .init_resource::<stress::Metrics>()
            .add_systems(Startup, setup)
            .add_systems(
                FixedUpdate,
                (
                    restart,
                    stage.run_if(ready),
                    rotate.run_if(can_aim),
                    (
                        stress::start_timer,
                        spawn,
                        fire,
                        travel,
                        contact::resolve,
                        damage::collect,
                        finish,
                    )
                        .chain()
                        .run_if(playing),
                )
                    .chain(),
            );
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Ready,
    Live,
    Paused,
    Clear,
    Lost,
}

#[derive(Resource)]
pub struct Encounter {
    pub phase: Phase,
    pub hp: u32,
    pub kills: u32,
    pub stress: bool,
    pub tick: u32,
    pub tracking: f32,
    spawned: u32,
    cooldown: u8,
    replay: bool,
    pub rebuild: bool,
}

impl Default for Encounter {
    fn default() -> Self {
        Self {
            phase: Phase::Ready,
            hp: CORE_HP,
            kills: 0,
            stress: false,
            tick: 0,
            spawned: 0,
            cooldown: 0,
            tracking: 0.,
            replay: false,
            rebuild: false,
        }
    }
}

impl Encounter {
    pub fn action(&mut self) {
        self.phase = match self.phase {
            Phase::Ready | Phase::Paused => Phase::Live,
            Phase::Live => Phase::Paused,
            Phase::Clear | Phase::Lost => {
                self.replay = true;
                self.phase
            }
        };
    }

    pub fn resolved(&self) -> u32 {
        self.kills + (CORE_HP - self.hp) / BREACH_DAMAGE
    }
}

fn playing(game: Res<Encounter>) -> bool {
    game.phase == Phase::Live
}
pub fn can_aim(game: Res<Encounter>) -> bool {
    matches!(game.phase, Phase::Live | Phase::Ready)
}

#[derive(Component, Clone, Copy)]
pub struct Motion {
    pub prev: Vec2,
    pub pos: Vec2,
    pub velocity: Vec2,
}

impl Motion {
    fn new(pos: Vec2, velocity: Vec2) -> Self {
        Self {
            prev: pos,
            pos,
            velocity,
        }
    }
}

#[derive(Component)]
pub struct Drone {
    hp: u8,
    id: u32,
}

#[derive(Component)]
pub struct Round {
    remaining: f32,
    id: u32,
}

#[derive(Component)]
pub struct Burst {
    pub pos: Vec2,
    pub age: u8,
    pub kind: Impact,
}

#[derive(Clone, Copy)]
pub enum Impact {
    Fire,
    Hit,
    Kill,
    Breach,
}

fn direction(bearing: f32) -> Vec2 {
    Vec2::from_angle((bearing - 90.).to_radians())
}

fn setup(mut commands: Commands, mut game: ResMut<Encounter>) {
    if game.stress {
        stress::populate(&mut commands);
        game.phase = Phase::Live;
    } else {
        opening(&mut commands, &mut game, 0.);
    }
}

fn opening(commands: &mut Commands, game: &mut Encounter, extra: f32) {
    for (bearing, radius) in OPENING {
        launch(commands, game, bearing, radius + 4.25 + extra);
    }
}

fn ready(game: Res<Encounter>) -> bool {
    game.phase == Phase::Ready
}
fn stage(workshop: Res<Workshop>, mut drones: Query<(&Drone, &mut Motion)>) {
    for (drone, mut body) in &mut drones {
        let (bearing, radius) = OPENING[drone.id as usize];
        let p = direction(bearing) * (radius + 4.25 + (workshop.radius - 8.).max(0.));
        body.pos = p;
        body.prev = p;
    }
}

type WaveEntity = Or<(With<Motion>, With<Burst>, With<damage::Scrap>)>;

fn restart(
    mut commands: Commands,
    mut game: ResMut<Encounter>,
    mut rotation: ResMut<BaseRotation>,
    old: Query<Entity, WaveEntity>,
    mut workshop: ResMut<Workshop>,
) {
    if !game.replay && !game.rebuild {
        return;
    }
    for entity in &old {
        commands.entity(entity).despawn();
    }
    *rotation = BaseRotation::default();
    if game.rebuild {
        workshop.bonus += workshop.salvaged;
    }
    workshop.restore();
    *game = Encounter {
        phase: if game.rebuild {
            Phase::Ready
        } else {
            Phase::Live
        },
        ..default()
    };
    opening(&mut commands, &mut game, (workshop.radius - 8.).max(0.));
}

fn launch(commands: &mut Commands, game: &mut Encounter, bearing: f32, radius: f32) {
    let axis = direction(bearing);
    commands.spawn((
        Drone {
            hp: DRONE_HP,
            id: game.spawned,
        },
        Motion::new(axis * radius, -axis * DRONE_SPEED),
    ));
    game.spawned += 1;
}

fn spawn(mut commands: Commands, mut game: ResMut<Encounter>, workshop: Res<Workshop>) {
    if game.stress || game.spawned >= TOTAL {
        return;
    }
    let (tick, bearing) = LANES[game.spawned as usize - OPENING.len()];
    if game.tick >= tick {
        launch(
            &mut commands,
            &mut game,
            bearing,
            SPAWN_RADIUS + (workshop.radius - 8.).max(0.),
        );
    }
}

fn fire(
    mut commands: Commands,
    mut game: ResMut<Encounter>,
    rotation: Res<BaseRotation>,
    drones: Query<(&Motion, &Drone)>,
    workshop: Res<Workshop>,
) {
    if game.stress {
        return;
    }
    game.cooldown = game.cooldown.saturating_sub(1);
    let forward = direction(rotation.bearing());
    if game.tick.is_multiple_of(10) {
        for part in workshop.layout.parts.iter().filter(|p| p.kind == Kind::Gun) {
            let origin = forward.rotate(part.center());
            let axis = forward.rotate(part.dir.as_vec2());
            let target = drones
                .iter()
                .filter_map(|(body, drone)| {
                    let offset = body.pos - origin;
                    let distance = offset.length();
                    (distance < ROUND_RANGE && axis.angle_to(offset).abs() < TRACK.to_radians())
                        .then_some((distance, drone.id, offset.normalize_or_zero()))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            if let Some((_, _, aim)) = target {
                commands.spawn((
                    Round {
                        remaining: ROUND_RANGE,
                        id: part.id,
                    },
                    Motion::new(origin, aim * ROUND_SPEED),
                ));
                commands.spawn(Burst {
                    pos: origin,
                    age: 0,
                    kind: Impact::Fire,
                });
            }
        }
    }
    let closest = drones
        .iter()
        .filter_map(|(motion, drone)| {
            let distance = motion.pos.length();
            let axis = motion.pos.normalize_or_zero();
            let angle = forward.angle_to(axis).to_degrees();
            (distance <= ROUND_RANGE + MUZZLE && angle.abs() <= TRACK)
                .then_some((distance, drone.id, axis, angle))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    game.tracking = closest.map_or(0., |(_, _, _, angle)| angle);
    if game.cooldown != 0 {
        return;
    }
    if let Some((distance, _, axis, _)) = closest {
        // Drones inside the barrel's reach take point-blank hits.
        let pos = axis * distance.min(MUZZLE);
        commands.spawn((
            Round {
                remaining: ROUND_RANGE,
                id: 0,
            },
            Motion::new(pos, axis * ROUND_SPEED),
        ));
        commands.spawn(Burst {
            pos,
            age: 0,
            kind: Impact::Fire,
        });
        game.cooldown = 10;
    }
}

fn travel(
    time: Res<Time<Fixed>>,
    mut moving: Query<(&mut Motion, Option<&mut Round>)>,
    mut bursts: Query<(Entity, &mut Burst)>,
    mut commands: Commands,
) {
    for (mut body, round) in &mut moving {
        body.prev = body.pos;
        let mut delta = body.velocity * time.delta_secs();
        if let Some(mut round) = round {
            delta = delta.clamp_length_max(round.remaining);
            round.remaining = (round.remaining - delta.length()).max(0.);
        }
        body.pos += delta;
    }
    for (entity, mut burst) in &mut bursts {
        burst.age += 1;
        if burst.age >= 14 {
            commands.entity(entity).despawn();
        }
    }
}

fn finish(mut game: ResMut<Encounter>, mut stats: ResMut<stress::Metrics>) {
    game.tick += 1;
    if game.stress {
        stats.finish_tick();
        return;
    }
    if game.hp == 0 {
        game.phase = Phase::Lost;
    } else if game.resolved() == TOTAL {
        game.phase = Phase::Clear;
    }
}

#[cfg(test)]
mod tests;
