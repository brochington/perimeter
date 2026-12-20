use super::*;
use crate::rotation::BaseRotation;

fn add(shop: &mut Workshop, kind: Kind, x: i32, y: i32, turn: u8) {
    let m = shop
        .draft
        .mounts(kind)
        .into_iter()
        .find(|s| s.pos == IVec2::new(x, y))
        .unwrap();
    shop.install(kind, m, turn).unwrap();
}

#[test]
fn placement_is_atomic_and_undo_restores_mounts_and_budget() {
    let mut shop = Workshop::default();
    let s = shop.draft.mounts(Beam)[0];
    shop.install(Beam, s, 0).unwrap();
    assert!(shop.install(Beam, s, 0).is_err());
    assert_eq!(shop.credits(), 230);
    add(&mut shop, Gun, 0, 3, 0);
    add(&mut shop, Armor, 0, 4, 0);
    assert!(shop.draft.mounts(Gun).is_empty());
    assert_eq!(shop.credits(), 140);
    shop.undo(false);
    assert_eq!(shop.credits(), 170);
    shop.undo(true);
    assert_eq!(shop.credits(), 140);
    shop.remove(1);
    assert_eq!(shop.credits(), 240);
    shop.undo(false);
    assert_eq!(shop.draft.parts.len(), 3);
}

#[test]
fn disconnected_branches_drop_once_and_blueprint_survives() {
    let mut shop = Workshop::default();
    add(&mut shop, Beam, 0, 2, 0);
    add(&mut shop, Long, 0, 4, 0);
    add(&mut shop, Gun, 0, 6, 0);
    add(&mut shop, Beam, 0, -2, 0);
    shop.strike(1);
    let lost = shop.debris(0.);
    assert_eq!(lost.len(), 3);
    assert_eq!(shop.layout.parts.len(), 1);
    assert!(shop.debris(0.).is_empty());
    shop.restore();
    assert_eq!(shop.layout.parts.len(), 4);
}

#[test]
fn cycle_keeps_the_far_side_attached_and_rejects_overlaps() {
    let mut shop = Workshop::default();
    add(&mut shop, Cross, 0, 2, 0);
    add(&mut shop, Cross, 0, 4, 0);
    add(&mut shop, Cross, 1, 5, 0);
    add(&mut shop, Cross, 1, 3, 0);
    let old = shop.draft.clone();
    let blocked = shop
        .draft
        .mounts(Beam)
        .into_iter()
        .find(|s| s.pos == IVec2::new(2, 2))
        .unwrap();
    assert!(shop.install(Beam, blocked, 0).is_err());
    assert_eq!(old, shop.draft);
    shop.strike(2);
    shop.strike(2);
    assert_eq!(shop.debris(0.).len(), 1);
    assert_eq!(shop.layout.parts.len(), 3);
}

#[test]
fn armor_meets_incoming_drone_first_and_swept_arm_catches_crossing() {
    let mut shop = Workshop::default();
    add(&mut shop, Long, 0, 2, 0);
    add(&mut shop, Armor, 0, 6, 0);
    let mut rotation = BaseRotation::default();
    let axis = Vec2::from_angle(315f32.to_radians());
    let hits = damage::contacts(&shop.layout, shop.radius, axis * 7., axis * 5., &rotation);
    assert_eq!(hits.iter().min_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1, 2);
    rotation.sweep = 90.;
    let p = Vec2::NEG_Y * 4.;
    assert!(!damage::contacts(&shop.layout, shop.radius, p, p, &rotation).is_empty());
}

#[test]
fn credit_limit_rejects_a_purchase_without_changing_history() {
    let mut shop = Workshop::default();
    for i in 0..8 {
        add(&mut shop, Heavy, 0, 2 + 2 * i, 0);
    }
    let mount = shop.draft.mounts(Beam)[0];
    let old = shop.draft.clone();
    assert_eq!(shop.install(Beam, mount, 0), Err("Insufficient credits"));
    assert_eq!(old, shop.draft);
    shop.undo(false);
    assert_eq!(shop.credits(), 30);
}

#[test]
fn reclaiming_scrap_credits_once_and_distant_scrap_expires() {
    let mut app = App::new();
    app.init_resource::<Workshop>()
        .init_resource::<BaseRotation>()
        .add_systems(Update, damage::collect);
    for (pos, age) in [(Vec2::X, 18), (Vec2::X * 20., 479)] {
        app.world_mut().spawn(damage::Scrap { pos, age, value: 6 });
    }
    app.update();
    app.update();
    assert_eq!(app.world().resource::<Workshop>().salvaged, 6);
    assert_eq!(
        app.world_mut()
            .query::<&damage::Scrap>()
            .iter(app.world())
            .count(),
        0
    );
}
