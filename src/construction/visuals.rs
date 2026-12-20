use super::*;
use crate::{Tower, geometry::Steel};
use editor::Editor;

const GOLD: u32 = 0xffdb18;
const DARK: u32 = 0x0c0e10;

fn draw(m: &mut Steel, part: &Part, tint: Option<u32>) {
    let p = part.center();
    let d = part.dir.as_vec2();
    let side = d.perp();
    let steel = tint.unwrap_or(if part.hp < part.kind.stats().2 {
        0x954b36
    } else {
        0x747c83
    });
    let trim = tint.unwrap_or(0xb0b7bb);
    match part.kind {
        Armor => {
            m.bar(p - side * 0.88, p + side * 0.88, 0.56, 0.42, DARK);
            m.bar(p - side * 0.8, p + side * 0.8, 0.44, 0.44, steel);
            m.bar(
                p + d * 0.17 - side * 0.79,
                p + d * 0.17 + side * 0.79,
                0.08,
                0.46,
                trim,
            );
            for i in -2..=2 {
                let q = p + side * i as f32 * 0.27;
                m.bar(q - d * 0.19, q + d * 0.12 + side * 0.12, 0.13, 0.48, DARK);
            }
        }
        Gun => {
            m.disk(p, 0.55, 0.45, DARK);
            m.disk(p, 0.48, 0.47, steel);
            m.bar(p - d * 0.37, p + d * 0.94, 0.63, 0.50, DARK);
            m.bar(p - d * 0.31, p + d * 0.79, 0.46, 0.52, steel);
            m.bar(p - d * 0.15, p + d * 0.95, 0.24, 0.54, DARK);
            m.bar(p, p + d * 0.68, 0.09, 0.56, GOLD);
            m.bar(p + d * 0.88, p + d * 0.99, 0.25, 0.57, GOLD);
        }
        _ => {
            let w = if part.kind == Heavy { 0.96 } else { 0.7 };
            for s in part.ports() {
                let q = s.pos.as_vec2();
                m.bar(p, q, w + 0.09, 0.21, DARK);
                m.bar(p, q, w, 0.23, steel);
                m.bar(p, q, w * 0.64, 0.24, DARK);
                m.bar(p, q, w * 0.25, 0.25, 0x383b40);
                m.disk(q, 0.32, 0.30, DARK);
                m.disk(q, 0.26, 0.32, trim);
                m.disk(q, 0.17, 0.34, DARK);
            }
            m.disk(p, 0.43, 0.29, steel);
            m.disk(p, 0.32, 0.31, DARK);
            m.disk(p, 0.18, 0.33, trim);
            if part.kind == Heavy {
                for i in -1..=1 {
                    let q = p + d * 0.22 * i as f32;
                    m.bar(q - side * 0.3, q + side * 0.3 + d * 0.14, 0.12, 0.35, GOLD);
                }
            }
        }
    }
}

#[derive(Component)]
pub struct Assembly;

pub fn sync(
    mut commands: Commands,
    shop: Res<Workshop>,
    editor: Res<Editor>,
    tower: Single<Entity, With<Tower>>,
    old: Query<Entity, With<Assembly>>,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
    mut last: Local<(u64, Handle<StandardMaterial>)>,
) {
    if !editor.is_changed() && last.0 == shop.revision {
        return;
    }
    last.0 = shop.revision;
    for e in &old {
        commands.entity(e).despawn();
    }
    if shop.layout.parts.is_empty() && !editor.open {
        return;
    }
    if last.1 == Handle::default() {
        last.1 = materials.add(StandardMaterial {
            unlit: true,
            cull_mode: None,
            ..default()
        });
    }
    let mut m = Steel::default();
    let mut removed = HashSet::new();
    if editor.open {
        // A faint grid rotates with the tower. Spacing matches one beam.
        for i in -32..=32 {
            for axis in [Vec2::X, Vec2::Y] {
                let p = axis * i as f32 * 2.;
                let extent = axis.perp() * 64.;
                m.bar(p - extent, p + extent, 0.024, 0.006, 0x36383a);
            }
        }
        if editor.remove
            && let Some(s) = editor.selected
        {
            let mut copy = shop.draft.clone();
            copy.parts.retain(|p| p.id != s.host);
            removed.insert(s.host);
            removed.extend(copy.detach().iter().map(|p| p.id));
        }
    }
    for part in &shop.layout.parts {
        let removing = removed.contains(&part.id);
        draw(&mut m, part, removing.then_some(0xff4629));
    }
    if editor.open {
        let valid = editor.hint(&shop).is_ok();
        if let Some(part) = editor.preview(&shop) {
            draw(&mut m, &part, Some(if valid { GOLD } else { 0xff4727 }));
        }
        for socket in editor.choices(&shop.draft) {
            let p = socket.pos.as_vec2();
            let selected = editor.selected == Some(socket);
            let color = if selected {
                if valid && !editor.remove {
                    GOLD
                } else {
                    0xff4727
                }
            } else {
                0xc2d6df
            };
            m.disk(p, if selected { 0.48 } else { 0.35 }, 0.77, color);
            m.disk(p, if selected { 0.36 } else { 0.28 }, 0.79, DARK);
            for d in [Vec2::X, Vec2::Y] {
                m.bar(p - d * 0.19, p + d * 0.19, 0.075, 0.81, color);
            }
        }
    }

    commands.spawn((
        Assembly,
        ChildOf(*tower),
        Mesh3d(meshes.add(m.build())),
        MeshMaterial3d(last.1.clone()),
    ));
}

pub fn stage_visibility(
    editor: Res<Editor>,
    mut drones: Query<&mut Visibility, With<crate::combat::Drone>>,
) {
    for mut visible in &mut drones {
        visible.set_if_neq(if editor.open {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}
