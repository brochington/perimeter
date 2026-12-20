//! Perimeter: shared native and WebGPU client.
mod blacksite;
mod camera;
mod combat;
mod construction;
mod controls;
mod effects;
mod geometry;
mod hud;
mod rotation;

use bevy::prelude::*;
use rotation::{BaseRotation, Steering};
use std::{
    f32::consts::{FRAC_PI_2, TAU},
    time::Duration,
};

pub fn app() -> App {
    let mut app = App::new();
    #[cfg(target_arch = "wasm32")]
    let stress = web::perimeterStress();
    #[cfg(not(target_arch = "wasm32"))]
    let stress = std::env::args().any(|arg| arg == "--stress");
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Perimeter   /   Blacksite     •     A/D or drag to turn   ·   Shift for precision   ·   Scroll to zoom   ·   R to reset".into(),
            resolution: (1440, 900).into(),
            canvas: Some("#game".into()),
            fit_canvas_to_parent: true,
            prevent_default_event_handling: false,
            ..default()
        }),
        ..default()
    }))
    .insert_resource(ClearColor(Color::srgb_u8(16, 17, 18)))
    .insert_resource(Time::<Fixed>::from_hz(60.))
    .insert_resource(Time::<Virtual>::from_max_delta(Duration::from_millis(100)))
    .init_resource::<BaseRotation>()
    .init_resource::<Steering>()
    .init_resource::<construction::editor::Editor>()
    .add_systems(Startup, (setup, camera::setup, effects::setup).chain())
    .add_systems(RunFixedMainLoop, (controls::pointer, controls::buttons, construction::editor::input)
        .chain().in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop))
    .add_plugins(combat::Combat)
    .add_systems(Update, construction::visuals::sync)
    .add_systems(Update, (camera::update, present, swivel, hud::update))
    .add_systems(Update, (effects::attach, effects::animate, effects::scrap_pose, construction::visuals::stage_visibility).chain());
    app.world_mut().resource_mut::<combat::Encounter>().stress = stress;
    #[cfg(not(target_arch = "wasm32"))]
    app.add_systems(Startup, hud::setup);
    app
}

#[derive(Component)]
struct Tower;
#[derive(Component)]
struct Rotor;
#[derive(Component)]
struct Gun;

#[cfg(target_arch = "wasm32")]
mod web {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = window)]
        pub fn perimeterStress() -> bool;
        #[wasm_bindgen(js_namespace = window)]
        pub fn perimeterHud(
            state: &str,
            action: &str,
            hp: u32,
            kills: u32,
            progress: u32,
            total: u32,
        );
        #[wasm_bindgen(js_namespace = window)]
        pub fn perimeterMetrics(line: &str);
        #[wasm_bindgen(js_namespace = window)]
        pub fn perimeterEdit() -> u32;
        #[wasm_bindgen(js_namespace = window)]
        pub fn perimeterWorkshop(
            open: bool,
            index: u32,
            credits: u32,
            installed: u32,
            salvage: u32,
            hint: &str,
            flags: u32,
        );
        #[wasm_bindgen(js_namespace = window)]
        pub fn perimeterControls() -> u32;
        #[wasm_bindgen(js_namespace = window)]
        pub fn perimeterOrigin() -> f32;
        #[wasm_bindgen(js_namespace = window)]
        pub fn perimeterFit() -> f32;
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
    let paint = materials.add(StandardMaterial {
        unlit: true,
        cull_mode: None,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(144., 144.))),
        MeshMaterial3d(materials.add(StandardMaterial {
            unlit: true,
            base_color_texture: Some(images.add(blacksite::ground())),
            ..default()
        })),
    ));
    let mut part = |mesh| (Mesh3d(meshes.add(mesh)), MeshMaterial3d(paint.clone()));
    commands.spawn(part(blacksite::dial()));
    let gun = commands.spawn((Gun, part(blacksite::gun()))).id();
    let rotor = commands.spawn((Rotor, part(blacksite::rotor()))).id();
    commands
        .spawn((Tower, part(blacksite::frame())))
        .add_children(&[rotor, gun]);
}

fn present(
    rotation: Res<BaseRotation>,
    steering: Res<Steering>,
    fixed: Res<Time<Fixed>>,
    time: Res<Time>,
    game: Res<combat::Encounter>,
    mut tower: Single<&mut Transform, With<Tower>>,
    mut rotor: Single<&mut Transform, (With<Rotor>, Without<Tower>)>,
) {
    if matches!(game.phase, combat::Phase::Ready | combat::Phase::Live) {
        rotor.rotate_y(-time.delta_secs() * TAU / 24.);
    }
    let bearing = rotation.displayed(&steering, fixed.overstep_fraction());
    tower.rotation = Quat::from_rotation_y(FRAC_PI_2 - bearing.to_radians());
}

fn swivel(game: Res<combat::Encounter>, mut gun: Single<&mut Transform, With<Gun>>) {
    gun.rotation = Quat::from_rotation_y(-game.tracking.to_radians());
}
