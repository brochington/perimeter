//! Clockwise degrees from north. Keep the signed step for wrap-safe interpolation.
use bevy::prelude::*;

const START: f32 = 315.;
const CRUISE: f32 = 240.;
const PRECISION: f32 = 60.;
const ACCELERATION: f32 = CRUISE / 0.10;
const BRAKING: f32 = CRUISE / 0.05;

#[derive(Resource, Default)]
pub struct Steering {
    pub held: f32,
    pub precision: bool,
    pub dragging: bool,
    pub drag_degrees: f32,
    // Keep a press that starts and ends between two simulation ticks.
    pub tap: f32,
}

#[derive(Resource)]
pub struct BaseRotation {
    bearing: f32,
    speed: f32,
    last_step: f32,
    pub sweep: f32,
}

impl Default for BaseRotation {
    fn default() -> Self {
        Self {
            bearing: START,
            speed: 0.,
            last_step: 0.,
            sweep: 0.,
        }
    }
}

impl BaseRotation {
    pub fn bearing(&self) -> f32 {
        self.bearing
    }
    pub fn stop(&mut self) {
        self.speed = 0.;
        self.last_step = 0.;
    }

    fn advance(&mut self, steering: &mut Steering, dt: f32) {
        let tap = std::mem::take(&mut steering.tap);
        let drag = std::mem::take(&mut steering.drag_degrees);
        if steering.dragging || drag != 0. {
            // Absolute displacement belongs to one tick, even on a slow frame.
            self.stop();
            self.sweep = drag;
            self.bearing = (self.bearing + drag).rem_euclid(360.);
            return;
        }

        let axis = if steering.held != 0. {
            steering.held
        } else {
            tap
        };
        let target = axis
            * if steering.precision {
                PRECISION
            } else {
                CRUISE
            };
        if target * self.speed < 0. {
            // Reverse on the very next tick rather than coasting past a target.
            self.speed = 0.;
        }
        let rate = if target.abs() < self.speed.abs() {
            BRAKING
        } else {
            ACCELERATION
        };
        self.speed = self.speed.move_towards(target, rate * dt);
        self.last_step = self.speed * dt;
        self.sweep = self.last_step;
        self.bearing = (self.bearing + self.last_step).rem_euclid(360.);
    }

    pub fn displayed(&self, steering: &Steering, fraction: f32) -> f32 {
        // Preview a drag immediately even if no tick ran on this frame.
        let offset = if steering.dragging || steering.drag_degrees != 0. {
            steering.drag_degrees
        } else {
            -self.last_step * (1. - fraction)
        };
        (self.bearing + offset).rem_euclid(360.)
    }
}

pub fn rotate(
    fixed: Res<Time<Fixed>>,
    mut steering: ResMut<Steering>,
    mut rotation: ResMut<BaseRotation>,
) {
    rotation.advance(&mut steering, fixed.delta_secs());
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1. / 60.;

    #[test]
    fn held_turn_matches_at_different_render_rates() {
        use bevy::time::TimeUpdateStrategy;
        use std::time::Duration;

        for fps in [30, 60, 120] {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .insert_resource(Time::<Fixed>::from_hz(60.))
                .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
                    1. / fps as f64,
                )))
                .init_resource::<Steering>()
                .init_resource::<BaseRotation>()
                .add_systems(FixedUpdate, rotate);
            app.update();
            app.world_mut().resource_mut::<Steering>().held = 1.;
            for _ in 0..fps {
                app.update();
            }
            let rotation = app.world().resource::<BaseRotation>();
            let alpha = app.world().resource::<Time<Fixed>>().overstep_fraction();
            let angle = rotation.displayed(app.world().resource(), alpha);
            // 240 degrees minus 10 for the six-tick ramp and 4 for interpolation.
            assert!(
                (angle - 181.).abs() < 0.01,
                "{fps} FPS gave {angle} degrees"
            );
        }
    }

    #[test]
    fn accelerates_in_six_ticks_then_brakes_within_three() {
        let mut r = BaseRotation::default();
        let mut input = Steering {
            held: 1.,
            ..default()
        };
        for _ in 0..6 {
            r.advance(&mut input, DT);
        }
        assert_eq!(r.speed, CRUISE);
        input.held = 0.;
        for _ in 0..3 {
            r.advance(&mut input, DT);
        }
        assert_eq!(r.speed, 0.);
    }

    #[test]
    fn reversal_is_immediate_and_precision_speed_is_limited() {
        let mut r = BaseRotation {
            speed: CRUISE,
            ..default()
        };
        let mut input = Steering {
            held: -1.,
            precision: true,
            ..default()
        };
        r.advance(&mut input, DT);
        assert!(r.bearing < START);
        for _ in 0..60 {
            r.advance(&mut input, DT);
        }
        assert_eq!(r.speed, -PRECISION);
    }

    #[test]
    fn crossing_north_never_interpolates_the_long_way() {
        let mut r = BaseRotation {
            bearing: 358.,
            speed: CRUISE,
            ..default()
        };
        let mut input = Steering {
            held: 1.,
            ..default()
        };
        r.advance(&mut input, DT);
        assert_eq!(r.displayed(&input, 0.5), 0.);
        assert_eq!(r.displayed(&input, 1.), 2.);
    }

    #[test]
    fn drag_is_previewed_and_consumed_exactly_once() {
        let mut r = BaseRotation::default();
        let mut input = Steering {
            drag_degrees: 55.,
            ..default()
        };
        assert_eq!(r.displayed(&input, 0.3), 10.);
        for _ in 0..5 {
            r.advance(&mut input, DT);
        }
        assert_eq!(r.bearing, 10.);
        input.tap = -1.;
        r.advance(&mut input, DT);
        assert!(r.bearing < 10.);
        assert_eq!(input.tap, 0.);
    }
}
