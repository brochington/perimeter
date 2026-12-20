//! Render proxies for the combat simulation. Reuse the same handles for every wave.
use crate::{
    Tower, blacksite,
    combat::{Burst, Drone, Encounter, Impact, Motion, Phase, stress},
    construction::damage::Scrap,
};
use bevy::prelude::*;

#[derive(Resource)]
pub struct Art {
    paint: Handle<StandardMaterial>,
    drone: Handle<Mesh>,
    shot: Handle<Mesh>,
    scrap: Handle<Mesh>,
    sparks: Handle<Mesh>,
    damage: Handle<Mesh>,
}

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    game: Res<Encounter>,
    tower: Single<Entity, With<Tower>>,
) {
    let paint = materials.add(StandardMaterial {
        unlit: true,
        cull_mode: None,
        ..default()
    });
    if game.stress {
        // Rendering load only until actual parts and drops arrive.
        let part = meshes.add(blacksite::stress_marker(true));
        let pickup = meshes.add(blacksite::stress_marker(false));
        for i in 0..stress::PARTS {
            let angle = (i % 12) as f32 * std::f32::consts::TAU / 12.;
            let p = Vec2::from_angle(angle) * (3. + (i / 12) as f32);
            commands.spawn((
                Mesh3d(part.clone()),
                MeshMaterial3d(paint.clone()),
                ChildOf(*tower),
                Transform::from_xyz(p.x, 0., p.y).with_rotation(Quat::from_rotation_y(-angle)),
            ));
        }
        for i in 0..stress::PICKUPS {
            let p = stress::scatter(i, 1234);
            commands.spawn((
                Mesh3d(pickup.clone()),
                MeshMaterial3d(paint.clone()),
                Transform::from_xyz(p.x, 0., p.y),
            ));
        }
    }
    commands.insert_resource(Art {
        paint,
        drone: meshes.add(blacksite::drone()),
        shot: meshes.add(blacksite::tracer()),
        scrap: meshes.add(blacksite::stress_marker(false)),
        sparks: meshes.add(blacksite::sparks(false)),
        damage: meshes.add(blacksite::sparks(true)),
    });
}

type UnrenderedBody = (With<Motion>, Without<Mesh3d>);

pub fn attach(
    mut commands: Commands,
    art: Res<Art>,
    moving: Query<(Entity, Has<Drone>), UnrenderedBody>,
    scraps: Query<Entity, (With<Scrap>, Without<Mesh3d>)>,
    bursts: Query<(Entity, &Burst), Without<Mesh3d>>,
) {
    let mut add = |entity: Entity, mesh: &Handle<Mesh>| {
        commands
            .entity(entity)
            .insert((Mesh3d(mesh.clone()), MeshMaterial3d(art.paint.clone())));
    };
    for entity in &scraps {
        add(entity, &art.scrap);
    }
    for (entity, drone) in &moving {
        add(entity, if drone { &art.drone } else { &art.shot });
    }
    for (entity, burst) in &bursts {
        add(
            entity,
            if matches!(burst.kind, Impact::Breach) {
                &art.damage
            } else {
                &art.sparks
            },
        );
    }
}

pub fn animate(
    game: Res<Encounter>,
    fixed: Res<Time<Fixed>>,
    mut bodies: Query<(&Motion, &mut Transform)>,
    mut bursts: Query<(&Burst, &mut Transform), Without<Motion>>,
) {
    let alpha = if game.phase == Phase::Live {
        fixed.overstep_fraction()
    } else {
        1.
    };
    for (motion, mut pose) in &mut bodies {
        let p = motion.prev.lerp(motion.pos, alpha);
        pose.translation = Vec3::new(p.x, 0., p.y);
        pose.rotation = Quat::from_rotation_y(-motion.velocity.to_angle());
    }
    for (burst, mut pose) in &mut bursts {
        let size = match burst.kind {
            Impact::Fire => 0.32,
            Impact::Hit => 0.48,
            Impact::Kill => 1.,
            Impact::Breach => 1.65,
        };
        let age = (burst.age as f32 + alpha) / 15.;
        let scale = size * (1. - age) * (0.6 + 2. * age);
        pose.translation = Vec3::new(burst.pos.x, 0., burst.pos.y);
        pose.scale = Vec3::new(scale, 1., scale);
        pose.rotation = Quat::from_rotation_y(burst.pos.to_angle());
    }
}

pub fn scrap_pose(mut drops: Query<(&Scrap, &mut Transform)>) {
    for (scrap, mut pose) in &mut drops {
        pose.translation = Vec3::new(scrap.pos.x, 0.68, scrap.pos.y);
        pose.rotation = Quat::from_rotation_y(scrap.age as f32 * 0.04);
        pose.scale = Vec3::splat(1.45);
    }
}
