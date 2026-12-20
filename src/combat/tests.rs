use super::*;
use crate::rotation::Steering;
use bevy::time::TimeUpdateStrategy;
use std::time::Duration;

fn simulation(fps: u32, stress: bool) -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(Time::<Fixed>::from_hz(60.))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_nanos(
            1_000_000_000_u64.div_ceil(fps.into()),
        )))
        .init_resource::<Steering>()
        .init_resource::<BaseRotation>()
        .add_plugins(Combat);
    app.world_mut().resource_mut::<Encounter>().stress = stress;
    app.update();
    app
}

fn count<T: Component>(app: &mut App) -> usize {
    app.world_mut().query::<&T>().iter(app.world()).count()
}

fn action(app: &mut App) {
    app.world_mut().resource_mut::<Encounter>().action();
}

#[test]
fn idle_defeat_is_reproducible_and_restart_cleans_up() {
    let mut results = Vec::new();
    for fps in [30, 60, 120] {
        let mut app = simulation(fps, false);
        action(&mut app);
        for _ in 0..15 * fps {
            app.update();
        }
        let game = app.world().resource::<Encounter>();
        assert_eq!(game.phase, Phase::Lost);
        assert_eq!((game.hp, game.kills), (0, 1));
        results.push(game.tick);
        action(&mut app);
        for _ in 0..fps / 15 {
            app.update();
        }
        let game = app.world().resource::<Encounter>();
        assert_eq!((game.hp, game.kills, game.phase), (100, 0, Phase::Live));
        assert_eq!(count::<Drone>(&mut app), 4);
        assert_eq!(count::<Round>(&mut app), 1);
    }
    assert!(results.windows(2).all(|pair| pair[0] == pair[1]));
}

#[test]
fn pause_freezes_motion_and_cooldowns() {
    let mut app = simulation(60, false);
    action(&mut app);
    app.update();
    action(&mut app);
    for _ in 0..120 {
        app.update();
    }
    let game = app.world().resource::<Encounter>();
    assert_eq!(
        (game.phase, game.tick, game.cooldown),
        (Phase::Paused, 1, 10)
    );
    assert_eq!(count::<Round>(&mut app), 1);
    action(&mut app);
    for _ in 0..36 {
        app.update();
    }
    assert_eq!(app.world().resource::<Encounter>().kills, 1);
}

#[test]
fn aiming_at_each_drone_can_clear_wave_without_damage() {
    let mut app = simulation(60, false);
    action(&mut app);
    for _ in 0..60 * 45 {
        let world = app.world_mut();
        let nearest = world
            .query_filtered::<&Motion, With<Drone>>()
            .iter(world)
            .min_by(|a, b| a.pos.length_squared().total_cmp(&b.pos.length_squared()))
            .map(|body| body.pos);
        if let Some(p) = nearest {
            let angle = world.resource::<BaseRotation>().bearing();
            world.resource_mut::<Steering>().drag_degrees =
                direction(angle).angle_to(p).to_degrees();
        }
        app.update();
    }
    let game = app.world().resource::<Encounter>();
    assert_eq!(
        (game.phase, game.kills, game.hp),
        (Phase::Clear, TOTAL, 100)
    );
    assert_eq!(count::<Drone>(&mut app), 0);
}

#[test]
fn stress_recycles_bodies_and_repeats_the_same_hits() {
    let results = [30, 60].map(|fps| {
        let mut app = simulation(fps, true);
        for _ in 0..fps {
            app.update();
        }
        assert_eq!(count::<Drone>(&mut app), stress::DRONES as usize);
        assert_eq!(count::<Round>(&mut app), stress::SHOTS as usize);
        let game = app.world().resource::<Encounter>();
        assert!(game.kills > 0);
        (game.tick, game.kills)
    });
    assert_eq!(results[0], results[1]);
}

#[test]
fn projectile_and_core_contacts_are_resolved_in_time_order() {
    // The drone crosses the core boundary halfway through this tick. The
    // projectile can reach it before or after that, depending on its start.
    for (origin, expected) in [(1.8, (100, 1)), (1.65, (80, 0))] {
        let mut app = App::new();
        app.init_resource::<Encounter>()
            .init_resource::<stress::Metrics>()
            .init_resource::<Workshop>()
            .init_resource::<BaseRotation>()
            .add_systems(Update, contact::resolve);
        app.world_mut().spawn((
            Drone { hp: 8, id: 0 },
            Motion {
                prev: Vec2::X * 2.58,
                pos: Vec2::X * 2.38,
                velocity: Vec2::NEG_X,
            },
        ));
        app.world_mut().spawn((
            Round {
                remaining: 1.,
                id: 0,
            },
            Motion {
                prev: Vec2::X * origin,
                pos: Vec2::X * (origin + 0.35),
                velocity: Vec2::X,
            },
        ));
        app.update();
        let game = app.world().resource::<Encounter>();
        assert_eq!((game.hp, game.kills), expected);
        assert_eq!(count::<Drone>(&mut app), 0);
    }
}

#[test]
fn single_round_only_hits_first_drone_even_in_reverse_spawn_order() {
    let mut app = App::new();
    app.init_resource::<Encounter>()
        .init_resource::<stress::Metrics>()
        .init_resource::<Workshop>()
        .init_resource::<BaseRotation>()
        .add_systems(Update, contact::resolve);
    for (id, x) in [(0, 8.), (1, 5.)] {
        app.world_mut()
            .spawn((Drone { hp: 8, id }, Motion::new(Vec2::X * x, Vec2::ZERO)));
    }
    app.world_mut().spawn((
        Round {
            remaining: 0.,
            id: 0,
        },
        Motion {
            prev: Vec2::X * 3.,
            pos: Vec2::X * 10.,
            velocity: Vec2::X,
        },
    ));
    app.update();
    assert_eq!(count::<Round>(&mut app), 0);
    assert_eq!(count::<Drone>(&mut app), 1);
    assert_eq!(
        app.world_mut()
            .query::<&Drone>()
            .single(app.world())
            .unwrap()
            .id,
        0
    );
}

#[test]
fn attached_beam_stops_drone_drops_scrap_and_returns_in_workshop() {
    let mut app = simulation(60, false);
    let mut shop = app.world_mut().resource_mut::<Workshop>();
    let mount = shop.draft.mounts(Kind::Beam)[0];
    shop.install(Kind::Beam, mount, 0).unwrap();
    action(&mut app);
    // First socket points northeast. Place a drone on the tip.
    let axis = direction(45.);
    app.world_mut().spawn((
        Drone { hp: 16, id: 99 },
        Motion::new(axis * 4.6, -axis * DRONE_SPEED),
    ));
    app.update();
    assert_eq!(app.world().resource::<Encounter>().hp, 100);
    assert!(app.world().resource::<Workshop>().layout.parts.is_empty());
    assert_eq!(count::<damage::Scrap>(&mut app), 1);
    for _ in 0..90 {
        app.update();
    }
    assert_eq!(app.world().resource::<Workshop>().salvaged, 4);
    app.world_mut().resource_mut::<Encounter>().rebuild = true;
    app.update();
    let shop = app.world().resource::<Workshop>();
    assert_eq!(shop.layout.parts.len(), 1);
    assert_eq!(shop.credits(), 234);
    assert_eq!(shop.salvaged, 0);
    assert_eq!(app.world().resource::<Encounter>().phase, Phase::Ready);
}
