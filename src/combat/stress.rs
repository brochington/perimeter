//! Fixed population, deterministic by slot and tick, independent of ECS iteration order.
use super::*;
use bevy::platform::time::Instant;

pub const DRONES: u32 = 500;
pub const SHOTS: u32 = 2_000;
pub const PARTS: u32 = 300;
pub const PICKUPS: u32 = 200;

pub fn populate(commands: &mut Commands) {
    for id in 0..DRONES {
        commands.spawn((Drone { hp: DRONE_HP, id }, drone(id, 0)));
    }
    for id in 0..SHOTS {
        commands.spawn((
            Round {
                remaining: ROUND_RANGE,
                id,
            },
            shot(id, 0),
        ));
    }
}

pub fn scatter(id: u32, tick: u32) -> Vec2 {
    let mut seed = id.wrapping_mul(0x9e3779b9) ^ tick.wrapping_mul(0x85ebca6b) ^ 0xa289534d;
    seed = (seed ^ (seed >> 16)).wrapping_mul(0x7feb352d);
    seed = (seed ^ (seed >> 15)).wrapping_mul(0x846ca68b);
    seed ^= seed >> 16;
    direction((seed & 65535) as f32 * (360. / 65536.)) * (5. + 24. * (seed >> 16) as f32 / 65536.)
}

pub(super) fn drone(id: u32, tick: u32) -> Motion {
    let p = scatter(id, tick);
    Motion::new(p, -p.normalize() * DRONE_SPEED)
}

pub(super) fn shot(id: u32, tick: u32) -> Motion {
    let p = scatter(id + DRONES, tick);
    Motion::new(p, p.normalize() * ROUND_SPEED)
}

#[derive(Resource, Default)]
pub struct Metrics {
    start: Option<Instant>,
    pub tick_ms: f32,
    pub collision_ms: f32,
}

pub(super) fn start_timer(mut metrics: ResMut<Metrics>, game: Res<Encounter>) {
    if game.stress {
        metrics.start = Some(Instant::now());
    }
}

impl Metrics {
    pub(super) fn finish_tick(&mut self) {
        self.tick_ms = self.start.unwrap().elapsed().as_secs_f32() * 1000.;
    }
}
