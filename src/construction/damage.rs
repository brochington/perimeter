//! Resolve a rotating assembly in local space and detach once per fixed tick.
use super::*;
use crate::{combat::contact::impact, rotation::BaseRotation};

#[derive(Component)]
pub struct Scrap {
    pub pos: Vec2,
    pub value: u32,
    pub age: u32,
}

pub fn contacts(
    layout: &Layout,
    radius: f32,
    start: Vec2,
    end: Vec2,
    rotation: &BaseRotation,
) -> Vec<(f32, u32)> {
    if layout.parts.is_empty() || end.length() > radius + 0.6 {
        return Vec::new();
    }
    let turn = rotation.sweep.to_radians();
    let angle = (rotation.bearing() - 90.).to_radians();
    let steps = (turn.abs() * radius / 0.35).ceil().max(1.) as usize;
    let local = |t: f32| Vec2::from_angle(turn * (1. - t) - angle).rotate(start.lerp(end, t));
    let mut hits = Vec::new();
    for part in &layout.parts {
        let hull = part.hull();
        let r = 0.48
            + match part.kind {
                Armor => 0.26,
                Gun => 0.42,
                Heavy => 0.46,
                _ => 0.34,
            };
        let mut a = local(0.);
        for step in 0..steps {
            let b = local((step + 1) as f32 / steps as f32);
            if let Some(t) = hull
                .iter()
                .filter_map(|p| impact(a - *p, b - a, r))
                .min_by(f32::total_cmp)
            {
                hits.push(((step as f32 + t) / steps as f32, part.id));
                break;
            }
            a = b;
        }
    }
    hits
}

impl Workshop {
    pub fn strike(&mut self, id: u32) -> bool {
        let Some(p) = self
            .layout
            .parts
            .iter_mut()
            .find(|p| p.id == id && p.hp > 0)
        else {
            return false;
        };
        p.hp = p.hp.saturating_sub(60);
        self.revision += 1;
        true
    }

    pub fn debris(&mut self, angle: f32) -> Vec<Scrap> {
        let mut lost: Vec<_> = self.layout.parts.extract_if(.., |p| p.hp == 0).collect();
        if lost.is_empty() {
            return vec![];
        }
        lost.extend(self.layout.detach());
        lost.into_iter()
            .map(|p| Scrap {
                pos: Vec2::from_angle(angle).rotate(p.center()),
                value: p.kind.stats().1.div_ceil(3),
                age: 0,
            })
            .collect()
    }
}

pub fn collect(
    mut commands: Commands,
    mut drops: Query<(Entity, &mut Scrap)>,
    mut tower: ResMut<Workshop>,
    rotation: Res<BaseRotation>,
) {
    let axis = Vec2::from_angle((90. - rotation.bearing()).to_radians());
    for (entity, mut drop) in &mut drops {
        drop.age += 1;
        let local = axis.rotate(drop.pos);
        if drop.age > 18
            && (local.length() < 2.5
                || tower
                    .layout
                    .parts
                    .iter()
                    .any(|p| p.hull().iter().any(|q| q.distance(local) < 0.95)))
        {
            tower.salvaged += drop.value;
            commands.entity(entity).despawn();
        } else if drop.age >= 480 {
            commands.entity(entity).despawn();
        } else {
            drop.pos = drop.pos.move_towards(Vec2::ZERO, 0.012);
        }
    }
}
