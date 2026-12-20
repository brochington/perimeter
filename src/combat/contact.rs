//! Spatial hash broad phase and continuous circle contacts in relative motion.
use super::*;
use bevy::platform::collections::HashMap;
use bevy::platform::time::Instant;

const CORE: f32 = 2.;
const DRONE: f32 = 0.48;
const ROUND: f32 = 0.105;
const CELL: f32 = 1.5;

pub(crate) fn impact(offset: Vec2, step: Vec2, radius: f32) -> Option<f32> {
    let c = offset.length_squared() - radius * radius;
    if c <= 0. {
        return Some(0.);
    }
    let b = offset.dot(step);
    if b >= 0. {
        return None;
    }
    let a = step.length_squared();
    let discriminant = b * b - a * c;
    if discriminant < 0. {
        return None;
    }
    let t = c / (-b + discriminant.sqrt());
    (t <= 1.).then_some(t)
}

struct Contact {
    time: f32,
    drone: Entity,
    drone_id: u32,
    part: Option<u32>,
    round: Option<Entity>,
    round_id: u32,
}

#[derive(Default)]
pub(super) struct Contacts {
    cells: HashMap<IVec2, Vec<(Entity, Motion, u32)>>,
    hits: Vec<Contact>,
}

fn cell(p: Vec2) -> IVec2 {
    (p / CELL).floor().as_ivec2()
}

pub(super) fn resolve(
    mut commands: Commands,
    mut game: ResMut<Encounter>,
    mut drones: Query<(Entity, &mut Motion, &mut Drone), Without<Round>>,
    mut rounds: Query<(Entity, &mut Motion, &mut Round), Without<Drone>>,
    mut contacts: Local<Contacts>,
    mut stats: ResMut<stress::Metrics>,
    (mut tower, rotation): (ResMut<Workshop>, Res<BaseRotation>),
) {
    let start = Instant::now();
    let Contacts { cells, hits } = &mut *contacts;
    for bucket in cells.values_mut() {
        bucket.clear();
    }
    hits.clear();
    let mut max_step: f32 = 0.;
    for (entity, body, drone) in &drones {
        let delta = body.pos - body.prev;
        max_step = max_step.max(delta.length());
        cells
            .entry(cell(body.prev))
            .or_default()
            .push((entity, *body, drone.id));
        for (time, id) in
            damage::contacts(&tower.layout, tower.radius, body.prev, body.pos, &rotation)
        {
            hits.push(Contact {
                time,
                drone: entity,
                drone_id: drone.id,
                part: Some(id),
                round: None,
                round_id: u32::MAX - 1,
            });
        }
        if let Some(time) = impact(body.prev, delta, CORE + DRONE) {
            hits.push(Contact {
                time,
                drone: entity,
                drone_id: drone.id,
                part: None,
                round: None,
                round_id: u32::MAX,
            });
        }
    }

    // One entry per drone. Expand each swept query by both radii and drone travel.
    let pad = Vec2::splat(DRONE + ROUND + max_step);
    for (projectile, shot, round) in &rounds {
        let lo = cell(shot.prev.min(shot.pos) - pad);
        let hi = cell(shot.prev.max(shot.pos) + pad);
        for x in lo.x..=hi.x {
            for y in lo.y..=hi.y {
                let Some(bucket) = cells.get(&IVec2::new(x, y)) else {
                    continue;
                };
                for &(drone, body, drone_id) in bucket {
                    let relative = (shot.pos - shot.prev) - (body.pos - body.prev);
                    if let Some(time) = impact(shot.prev - body.prev, relative, DRONE + ROUND) {
                        hits.push(Contact {
                            time,
                            drone,
                            drone_id,
                            part: None,
                            round: Some(projectile),
                            round_id: round.id,
                        });
                    }
                }
            }
        }
    }

    // A destroyed target releases later rounds. Ties favor a last-moment save.
    hits.sort_unstable_by(|a, b| {
        a.time
            .total_cmp(&b.time)
            .then(a.round_id.cmp(&b.round_id))
            .then(a.drone_id.cmp(&b.drone_id))
            .then(a.part.cmp(&b.part))
    });
    for hit in hits.iter() {
        let (_, body, mut drone) = drones.get_mut(hit.drone).unwrap();
        if drone.hp == 0 {
            continue;
        }
        let kind = if let Some(entity) = hit.round {
            let (_, _, mut round) = rounds.get_mut(entity).unwrap();
            if round.remaining < 0. {
                continue;
            }
            round.remaining = -1.;
            drone.hp = drone.hp.saturating_sub(8);
            if drone.hp == 0 {
                game.kills += 1;
                Impact::Kill
            } else {
                Impact::Hit
            }
        } else if let Some(id) = hit.part {
            if !tower.strike(id) {
                continue;
            }
            game.kills += 1;
            drone.hp = 0;
            Impact::Kill
        } else {
            drone.hp = 0;
            if !game.stress {
                game.hp = game.hp.saturating_sub(BREACH_DAMAGE);
            }
            Impact::Breach
        };
        if !game.stress {
            commands.spawn(Burst {
                pos: body.prev.lerp(body.pos, hit.time),
                age: 0,
                kind,
            });
        }
    }
    if !tower.layout.parts.is_empty() {
        for scrap in tower.debris((rotation.bearing() - 90.).to_radians()) {
            commands.spawn(scrap);
        }
    }
    for (entity, mut body, mut drone) in &mut drones {
        if drone.hp == 0 {
            if game.stress {
                *body = stress::drone(drone.id, game.tick + 1);
                drone.hp = DRONE_HP;
            } else {
                commands.entity(entity).despawn();
            }
        }
    }
    for (entity, mut body, mut round) in &mut rounds {
        if round.remaining <= 0. {
            if game.stress {
                *body = stress::shot(round.id, game.tick + 1);
                round.remaining = ROUND_RANGE;
            } else {
                commands.entity(entity).despawn();
            }
        }
    }
    stats.collision_ms = start.elapsed().as_secs_f32() * 1000.;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sweep_includes_crossings_grazes_and_initial_overlap() {
        assert_eq!(impact(Vec2::ZERO, Vec2::ZERO, 1.), Some(0.));
        assert_eq!(impact(Vec2::X, Vec2::ZERO, 0.5), None);
        assert_eq!(impact(Vec2::X * -5., Vec2::X * 20., 1.), Some(0.2));
        assert_eq!(impact(Vec2::new(-5., 1.), Vec2::X * 10., 1.), Some(0.5));
        assert_eq!(impact(Vec2::new(-5., 1.01), Vec2::X * 10., 1.), None);
        assert_eq!(impact(Vec2::X * 3., -Vec2::X, 1.), None);
    }
}
