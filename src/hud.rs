use crate::{
    combat::{Encounter, Phase, TOTAL, stress},
    rotation::{BaseRotation, Steering},
};
use bevy::prelude::*;

#[cfg(not(target_arch = "wasm32"))]
pub fn setup(mut commands: Commands) {
    commands.spawn((
        Text::default(),
        TextFont {
            font_size: bevy::text::FontSize::Px(18.),
            ..default()
        },
        TextColor(Color::srgb_u8(255, 219, 24)),
        Node {
            position_type: PositionType::Absolute,
            top: px(22),
            left: px(26),
            ..default()
        },
    ));
}

#[derive(Default)]
pub struct Readout {
    elapsed: f32,
    frames: u32,
    metrics: String,
}

pub fn update(
    game: Res<Encounter>,
    (rotation, steering): (Res<BaseRotation>, Res<Steering>),
    time: Res<Time<Real>>,
    fixed: Res<Time<Fixed>>,
    metrics: Res<stress::Metrics>,
    mut readout: Local<Readout>,
    #[cfg(target_arch = "wasm32")] zoom: Res<crate::camera::Zoom>,
    #[cfg(not(target_arch = "wasm32"))] mut label: Single<&mut Text>,
) {
    let (state, action) = match game.phase {
        Phase::Ready => ("Wave 01", "Start wave"),
        Phase::Live => ("Wave 01", "Pause"),
        Phase::Paused => ("Paused", "Resume"),
        Phase::Clear => ("Wave clear", "Replay"),
        Phase::Lost => ("Core lost", "Retry"),
    };
    let bearing = rotation.displayed(&steering, fixed.overstep_fraction());
    if game.stress {
        readout.elapsed += time.delta_secs();
        readout.frames += 1;
        if readout.elapsed >= 0.5 {
            readout.metrics = format!(
                "{} drones  /  {} shots\n{} parts  /  {} drops\n{:.1} ms frame  /  {:.2} ms combat  /  {:.2} ms collision",
                stress::DRONES,
                stress::SHOTS,
                stress::PARTS,
                stress::PICKUPS,
                1000. * readout.elapsed / readout.frames as f32,
                metrics.tick_ms,
                metrics.collision_ms
            );
            readout.frames = 0;
            readout.elapsed = 0.;
            #[cfg(target_arch = "wasm32")]
            crate::web::perimeterMetrics(&readout.metrics);
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        crate::web::perimeterFrame(bearing, zoom.target);
        if game.is_changed() {
            crate::web::perimeterHud(state, action, game.hp, game.kills, game.resolved(), TOTAL);
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut text = format!(
            "{}    /    {:03.0} DEG\n",
            state.to_uppercase(),
            bearing.round() % 360.
        );
        if game.stress {
            text.push_str(&readout.metrics);
        } else {
            text.push_str(&format!(
                "Core {}%    /    {} kills    /    {} of {}",
                game.hp,
                game.kills,
                game.resolved(),
                TOTAL
            ));
        }
        text.push_str(&format!("\n[ENTER]  {action}"));
        if label.0 != text {
            label.0 = text;
        }
    }
}
