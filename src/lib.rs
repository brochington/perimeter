//! Phase 0. One interactive inspection scene for native and WebGPU.
mod blacksite;
mod geometry;

use bevy::{
    camera::ScalingMode,
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    input::mouse::{AccumulatedMouseScroll, MouseScrollPixelsPerLine},
    prelude::*,
};
use std::f32::consts::{FRAC_PI_2, TAU};

pub fn app() -> App {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Perimeter   /   Blacksite     •     A/D or drag to turn   ·   Scroll to zoom   ·   R to reset".into(),
            resolution: (1120, 700).into(),
            canvas: Some("#game".into()),
            fit_canvas_to_parent: true,
            prevent_default_event_handling: false,
            ..default()
        }),
        ..default()
    }))
    .insert_resource(ClearColor(Color::srgb_u8(16, 17, 18)))
    .init_resource::<View>()
    .add_systems(Startup, setup)
    .add_systems(Update, (keyboard, pointer, present).chain());
    app
}

#[derive(Component)]
struct Tower;
#[derive(Component)]
struct Rotor;

#[derive(Resource)]
struct View {
    bearing: f32,
    scale: f32,
}

impl Default for View {
    fn default() -> Self {
        Self {
            bearing: 315.,
            scale: 1.,
        }
    }
}

impl View {
    fn turn(&mut self, degrees: f32) {
        self.bearing = (self.bearing + degrees).rem_euclid(360.);
    }

    fn zoom(&mut self, factor: f32) {
        self.scale = (self.scale * factor).clamp(0.60, 1.45);
    }
}

#[cfg(target_arch = "wasm32")]
mod web {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = window)]
        pub fn perimeterZoom() -> f32;
        #[wasm_bindgen(js_namespace = window)]
        pub fn perimeterFrame(bearing: f32, scale: f32);
    }
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    #[cfg(target_arch = "wasm32")]
    commands.insert_resource(View {
        scale: web::perimeterZoom(),
        ..default()
    });

    commands.spawn((
        Camera3d::default(),
        Tonemapping::None,
        DebandDither::Disabled,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin {
                min_width: 10.,
                min_height: 10.,
            },
            ..OrthographicProjection::default_3d()
        }),
        Transform::from_xyz(0., 20., 0.).looking_at(Vec3::ZERO, Vec3::NEG_Z),
    ));

    let paint = materials.add(StandardMaterial {
        unlit: true,
        cull_mode: None,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(24., 24.))),
        MeshMaterial3d(materials.add(StandardMaterial {
            unlit: true,
            base_color_texture: Some(images.add(blacksite::ground())),
            ..default()
        })),
    ));
    let mut part = |mesh| (Mesh3d(meshes.add(mesh)), MeshMaterial3d(paint.clone()));
    commands.spawn(part(blacksite::dial()));
    let rotor = commands.spawn((Rotor, part(blacksite::rotor()))).id();
    commands
        .spawn((Tower, part(blacksite::frame())))
        .add_child(rotor);
}

#[derive(Default)]
struct Drag {
    pointer: Option<Vec2>,
    span: Option<f32>,
}

fn keyboard(
    window: Single<&Window>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut view: ResMut<View>,
) {
    if !window.focused {
        return;
    }
    let right = keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight);
    let left = keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft);
    let seconds = time.delta_secs().min(0.05);
    if left != right {
        view.turn(if right { 150. } else { -150. } * seconds);
    }
    if keys.just_pressed(KeyCode::KeyR) {
        *view = View::default();
    }
}

fn pointer(
    window: Single<&Window>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    scroll: Res<AccumulatedMouseScroll>,
    mut view: ResMut<View>,
    mut drag: Local<Drag>,
) {
    if !window.focused {
        *drag = Drag::default();
        return;
    }
    let lines = scroll
        .to_lines(&MouseScrollPixelsPerLine::default())
        .delta
        .y;
    if lines != 0. {
        view.zoom((-0.13 * lines).exp());
    }
    let mut fingers = touches.iter().map(|t| t.position());
    let contact = fingers.next();
    if let (Some(a), Some(b)) = (contact, fingers.next()) {
        let span = a.distance(b).max(1.);
        if let Some(old) = drag.span.replace(span) {
            view.zoom(old / span);
        }
        drag.pointer = None;
    } else {
        drag.span = None;
        let pointer = contact.or_else(|| {
            window
                .cursor_position()
                .filter(|_| mouse.pressed(MouseButton::Left))
        });
        if let (Some(now), Some(last)) = (pointer, drag.pointer) {
            view.turn(360. * (now.x - last.x) / window.width().max(1.));
        }
        drag.pointer = pointer;
    }
}

fn present(
    view: Res<View>,
    time: Res<Time>,
    mut camera: Single<&mut Projection>,
    mut tower: Single<&mut Transform, With<Tower>>,
    mut rotor: Single<&mut Transform, (With<Rotor>, Without<Tower>)>,
) {
    rotor.rotate_y(-time.delta_secs().min(0.05) * TAU / 24.);
    if view.is_changed() {
        tower.rotation = Quat::from_rotation_y(FRAC_PI_2 - view.bearing.to_radians());
        if let Projection::Orthographic(lens) = &mut **camera {
            lens.scale = view.scale;
        }
        #[cfg(target_arch = "wasm32")]
        web::perimeterFrame(view.bearing, view.scale);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bearings_wrap_both_ways() {
        let mut view = View::default();
        view.turn(50.);
        assert_eq!(view.bearing, 5.);
        view.turn(-370.);
        assert_eq!(view.bearing, 355.);
    }

    #[test]
    fn zoom_is_bounded_and_reversible() {
        let mut view = View::default();
        view.zoom(0.8);
        view.zoom(1.25);
        assert_eq!(view.scale, 1.);
        view.zoom(0.);
        assert_eq!(view.scale, 0.6);
        view.zoom(999.);
        assert_eq!(view.scale, 1.45);
    }
}
