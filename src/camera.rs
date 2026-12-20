use bevy::{
    camera::ScalingMode,
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    prelude::*,
};

// Scale 1 shows a 32-unit short edge. Zoom in for precise socket placement.
const NEAR: f32 = 0.5;
const FAR: f32 = 3.5;
const RESPONSE: f32 = 18.;

#[derive(Resource)]
pub struct Zoom {
    pub scale: f32,
    pub target: f32,
}

impl Zoom {
    pub fn new(scale: f32) -> Self {
        let scale = scale.clamp(NEAR, FAR);
        Self {
            scale,
            target: scale,
        }
    }

    pub fn scroll(&mut self, lines: f32) {
        self.target = (self.target * (-0.12 * lines).exp()).clamp(NEAR, FAR);
    }

    pub fn pinch(&mut self, factor: f32) {
        // Keep the image locked to finger spacing and cancel residual wheel easing.
        *self = Self::new(self.scale * factor);
    }

    fn ease(&mut self, seconds: f32) {
        self.scale += (self.target - self.scale) * (1. - (-RESPONSE * seconds).exp());
        if (self.scale - self.target).abs() < 0.0001 {
            self.scale = self.target;
        }
    }
}

pub fn setup(mut commands: Commands) {
    #[cfg(target_arch = "wasm32")]
    let scale = crate::web::perimeterZoom();
    #[cfg(not(target_arch = "wasm32"))]
    let scale = 1.;
    commands.insert_resource(Zoom::new(scale));
    commands.spawn((
        Camera3d::default(),
        Tonemapping::None,
        DebandDither::Disabled,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin {
                min_width: 32.,
                min_height: 32.,
            },
            ..OrthographicProjection::default_3d()
        }),
        Transform::from_xyz(0., 20., 0.).looking_at(Vec3::ZERO, Vec3::NEG_Z),
    ));
}

pub fn update(
    game: Res<crate::combat::Encounter>,
    workshop: Res<crate::construction::Workshop>,
    time: Res<Time>,
    mut zoom: ResMut<Zoom>,
    mut camera: Single<&mut Projection>,
) {
    if zoom.target != zoom.scale {
        zoom.ease(time.delta_secs());
    }
    // The display fit is transient. Rotating a device must never overwrite user zoom.
    #[cfg(target_arch = "wasm32")]
    let fit = crate::web::perimeterFit();
    #[cfg(not(target_arch = "wasm32"))]
    let fit = 1.;
    if let Projection::Orthographic(lens) = &mut **camera {
        #[cfg(target_arch = "wasm32")]
        {
            lens.viewport_origin.y = crate::web::perimeterOrigin();
        }
        let framing = (workshop.radius + 5.).max(16.) / 16.;
        lens.scale = zoom.scale * if game.stress { 1.875 } else { fit * framing };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easing_is_independent_of_frame_rate() {
        let mut a = Zoom::new(1.);
        let mut b = Zoom::new(1.);
        a.scroll(-4.);
        b.scroll(-4.);
        for _ in 0..3 {
            a.ease(1. / 30.);
        }
        for _ in 0..12 {
            b.ease(1. / 120.);
        }
        assert!((a.scale - b.scale).abs() < 0.00001);
        assert!(a.scale > 1. && a.scale < a.target);
    }

    #[test]
    fn pinch_overrides_wheel_and_keeps_gun_in_view() {
        let mut lens = Zoom::new(1.);
        lens.scroll(-500.);
        assert_eq!(lens.target, FAR);
        lens.pinch(0.01);
        assert_eq!(lens.target, NEAR);
        assert_eq!(lens.scale, lens.target);
        assert!(lens.scale * 16. > 4.54);
        lens.pinch(100.);
        assert_eq!(lens.scale, FAR);
    }
}
