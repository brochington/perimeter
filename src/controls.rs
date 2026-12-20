//! Collect intent once per displayed frame.
use crate::{
    camera::Zoom,
    combat::{Encounter, Phase},
    rotation::{BaseRotation, Steering},
};
use bevy::{
    input::{
        mouse::{AccumulatedMouseScroll, MouseScrollPixelsPerLine},
        touch::{TouchInput, TouchPhase},
    },
    prelude::*,
};

#[derive(Default)]
pub struct Gestures {
    fingers: Vec<(u64, Vec2)>,
    mouse_x: Option<f32>,
    pinching: bool,
    size: Vec2,
}

impl Gestures {
    fn touch(&mut self, id: u64, phase: TouchPhase, p: Vec2, zoom: &mut Zoom) -> f32 {
        match phase {
            TouchPhase::Started => {
                self.fingers.push((id, p));
                if self.fingers.len() == 2 {
                    self.pinching = true;
                    zoom.pinch(1.);
                }
            }
            TouchPhase::Canceled | TouchPhase::Ended => {
                self.fingers.retain(|(finger, _)| *finger != id);
                // Don't let a lingering finger turn the gun as a pinch ends.
                if self.fingers.is_empty() {
                    self.pinching = false;
                }
            }
            TouchPhase::Moved => {
                let Some(i) = self.fingers.iter().position(|(finger, _)| *finger == id) else {
                    return 0.;
                };
                let old = std::mem::replace(&mut self.fingers[i].1, p);
                if self.fingers.len() == 2 {
                    let anchor = self.fingers[1 - i].1;
                    zoom.pinch(old.distance(anchor).max(12.) / p.distance(anchor).max(12.));
                } else if !self.pinching {
                    return p.x - old.x;
                }
            }
        }
        0.
    }
}

pub fn pointer(
    (window, editor): (Single<&Window>, Res<crate::construction::editor::Editor>),
    mouse: Res<ButtonInput<MouseButton>>,
    mut fingers: MessageReader<TouchInput>,
    scroll: Res<AccumulatedMouseScroll>,
    mut gesture: Local<Gestures>,
    mut input: ResMut<Steering>,
    mut zoom: ResMut<Zoom>,
) {
    let size = window.size();
    if !window.focused || size != gesture.size {
        *gesture = Gestures { size, ..default() };
        input.drag_degrees = 0.;
        input.dragging = false;
    }
    if !window.focused {
        fingers.clear();
        return;
    }
    let lines = scroll
        .to_lines(&MouseScrollPixelsPerLine::default())
        .delta
        .y;
    if lines != 0. {
        zoom.scroll(lines);
    }
    let mut pixels = 0.;
    let touch_frame = !gesture.fingers.is_empty() || !fingers.is_empty();
    for event in fingers.read() {
        pixels += gesture.touch(event.id, event.phase, event.position, &mut zoom);
    }
    let cursor = window
        .cursor_position()
        .filter(|_| !touch_frame && mouse.pressed(MouseButton::Left));
    let x = cursor.map(|p| p.x);
    if let (Some(old), Some(now)) = (gesture.mouse_x, x) {
        pixels += now - old;
    }
    gesture.mouse_x = x;
    if editor.open {
        input.dragging = false;
        input.drag_degrees = 0.;
        return;
    }
    input.dragging = x.is_some() || !gesture.fingers.is_empty();
    // Use logical pixels and the short edge so rotating the device keeps the same sensitivity.
    let travel = size.min_element().clamp(320., 840.);
    input.drag_degrees += pixels * 270. / travel;
}

// Bit assignments match the HTML controls. Physical inputs share the same motor.
const LEFT: u32 = 1;
const RIGHT: u32 = 2;
const RESET: u32 = 4;
const PRESS_LEFT: u32 = 8;
const PRESS_RIGHT: u32 = 16;
const ACTION: u32 = 32;

pub fn buttons(
    window: Single<&Window>,
    keys: Res<ButtonInput<KeyCode>>,
    mut input: ResMut<Steering>,
    mut rotation: ResMut<BaseRotation>,
    mut game: ResMut<Encounter>,
    mut zoom: ResMut<Zoom>,
) {
    #[cfg(target_arch = "wasm32")]
    let pad = crate::web::perimeterControls();
    #[cfg(not(target_arch = "wasm32"))]
    let pad = 0u32;
    if !window.focused {
        if game.phase == Phase::Live {
            game.action();
        }
    } else if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter])
        || pad & ACTION != 0
        || (keys.just_pressed(KeyCode::Escape) && matches!(game.phase, Phase::Live | Phase::Paused))
    {
        game.action();
    }
    if !window.focused || !matches!(game.phase, Phase::Ready | Phase::Live) {
        *input = Steering::default();
        rotation.stop();
        return;
    }
    if keys.just_pressed(KeyCode::KeyR) || pad & RESET != 0 {
        *input = Steering::default();
        *rotation = BaseRotation::default();
        game.tracking = 0.;
        zoom.target = 1.;
        return;
    }

    let right = [KeyCode::KeyD, KeyCode::ArrowRight];
    let left = [KeyCode::KeyA, KeyCode::ArrowLeft];
    let cw = keys.any_pressed(right) || pad & RIGHT != 0;
    let ccw = keys.any_pressed(left) || pad & LEFT != 0;
    input.held = (cw as i8 - ccw as i8) as f32;
    input.precision = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let cw_press = keys.any_just_pressed(right) || pad & PRESS_RIGHT != 0;
    let ccw_press = keys.any_just_pressed(left) || pad & PRESS_LEFT != 0;
    if cw_press || ccw_press {
        input.tap = if cw && ccw {
            0.
        } else {
            (cw_press as i8 - ccw_press as i8) as f32
        };
    }
    if keys.any_just_pressed([KeyCode::Equal, KeyCode::NumpadAdd]) {
        zoom.scroll(1.);
    }
    if keys.any_just_pressed([KeyCode::Minus, KeyCode::NumpadSubtract]) {
        zoom.scroll(-1.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use TouchPhase::*;

    #[test]
    fn pinch_does_not_turn_the_base_or_leak_into_next_swipe() {
        let mut g = Gestures::default();
        let mut z = Zoom::new(1.);
        let mut touch = |i, phase, x| g.touch(i, phase, Vec2::new(x, 20.), &mut z);
        assert_eq!(touch(0, Started, 50.), 0.);
        assert_eq!(touch(0, Moved, 55.), 5.);
        assert_eq!(touch(2, Started, 255.), 0.);
        assert_eq!(touch(2, Moved, 215.), 0.);
        assert_eq!(touch(0, Ended, 55.), 0.);
        assert_eq!(touch(2, Moved, 150.), 0.);
        touch(2, Canceled, 150.);
        touch(5, Started, 50.);
        assert_eq!(touch(5, Moved, 27.), -23.);
        assert_eq!(z.scale, 1.25);
    }
}
