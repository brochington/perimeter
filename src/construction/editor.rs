//! The same commands drive keyboard, pointer and browser touch construction.
use super::*;
use crate::{
    Tower,
    combat::{Encounter, Phase},
};
use bevy::input::touch::{TouchInput, TouchPhase};

#[derive(Default, Resource)]
pub struct Editor {
    pub open: bool,
    pub index: usize,
    pub turn: u8,
    pub selected: Option<Socket>,
    pub remove: bool,
}

impl Editor {
    pub fn kind(&self) -> Kind {
        KINDS[self.index]
    }

    pub fn choices(&self, layout: &Layout) -> Vec<Socket> {
        if self.remove {
            return layout
                .parts
                .iter()
                .rev()
                .map(|p| Socket {
                    pos: p.pos,
                    dir: p.dir,
                    host: p.id,
                })
                .collect();
        }
        layout.mounts(self.kind())
    }

    pub fn preview(&self, shop: &Workshop) -> Option<Part> {
        let mount = self.selected?;
        if self.remove {
            return None;
        }
        Some(shop.draft.preview(self.kind(), mount, self.turn))
    }

    pub fn hint(&self, shop: &Workshop) -> Result<&'static str, &'static str> {
        if self.remove {
            return if self.selected.is_some() {
                Ok("Remove branch + refund")
            } else {
                Err("No parts installed")
            };
        }
        let Some(part) = self.preview(shop) else {
            return Err(match self.kind() {
                Gun => "Add a surface first",
                Armor => "No exposed edges",
                _ => "No free sockets",
            });
        };
        shop.draft.validate(&part, shop.credits())?;
        Ok(match self.kind() {
            Gun => "Surface mount",
            Armor => "Edge mount",
            _ => "Structural socket",
        })
    }

    fn edit(&mut self, shop: &mut Workshop, command: usize) {
        let mut advance = false;
        match command {
            1..=8 => {
                self.remove = false;
                self.index = command - 1;
                self.turn = 0;
            }
            9 => {
                let turns = match self.kind() {
                    Elbow => 2,
                    Tee => 3,
                    Gun => 4,
                    _ => 1,
                };
                self.turn = (self.turn + 1) % turns;
            }
            10 => shop.undo(false),
            11 => shop.undo(true),
            12 => self.remove = !self.remove,
            13 => {
                if let Some(s) = self.selected {
                    if self.remove {
                        shop.remove(s.host);
                    } else if shop.install(self.kind(), s, self.turn).is_err() {
                        return;
                    }
                    self.selected = None;
                    // Continue at the tip of a new arm.
                    if self.kind().structural() && !self.remove {
                        self.selected = shop
                            .draft
                            .mounts(self.kind())
                            .into_iter()
                            .find(|s| s.host == shop.draft.next);
                    }
                }
            }
            14 => advance = true,
            _ => {}
        }
        let choices = self.choices(&shop.draft);
        let current = choices.iter().position(|s| Some(*s) == self.selected);
        let index = current.map_or(0, |i| (i + usize::from(advance)) % choices.len());
        self.selected = choices.get(index).copied();
    }
}

#[derive(Default)]
pub struct Tap {
    start: Option<Vec2>,
    count: usize,
}

impl Tap {
    fn read(
        &mut self,
        touches: &mut MessageReader<TouchInput>,
        mouse: &ButtonInput<MouseButton>,
        window: &Window,
    ) -> Option<Vec2> {
        let mut click = None;
        let touch_frame = self.count > 0 || !touches.is_empty();
        for event in touches.read() {
            match event.phase {
                TouchPhase::Started => {
                    self.count += 1;
                    self.start = (self.count == 1).then_some(event.position);
                }
                TouchPhase::Moved => {
                    if self.start.is_some_and(|s| s.distance(event.position) > 10.) {
                        self.start = None;
                    }
                }
                TouchPhase::Ended | TouchPhase::Canceled => {
                    self.count = self.count.saturating_sub(1);
                    if self.start.take().is_some() && event.phase == TouchPhase::Ended {
                        click = Some(event.position);
                    }
                }
            }
        }
        if !touch_frame && mouse.just_pressed(MouseButton::Left) {
            click = window.cursor_position();
        }
        click
    }
}

pub fn input(
    mut editor: ResMut<Editor>,
    mut shop: ResMut<Workshop>,
    mut game: ResMut<Encounter>,
    (keys, mouse, window): (
        Res<ButtonInput<KeyCode>>,
        Res<ButtonInput<MouseButton>>,
        Single<&Window>,
    ),
    view: Single<(&Camera, &GlobalTransform)>,
    tower: Single<&GlobalTransform, With<Tower>>,
    (mut touches, mut tap): (MessageReader<TouchInput>, Local<Tap>),
) {
    let click = tap.read(&mut touches, &mouse, &window);
    #[cfg(target_arch = "wasm32")]
    let command = crate::web::perimeterEdit() as usize;
    #[cfg(not(target_arch = "wasm32"))]
    let command = 0;
    if game.stress || matches!(game.phase, Phase::Live | Phase::Paused) {
        if editor.open {
            editor.open = false;
        }
        return;
    }
    if !window.focused {
        return;
    }
    if keys.just_pressed(KeyCode::KeyB)
        || command == 15
        || (editor.open && keys.just_pressed(KeyCode::Escape))
    {
        editor.open = !editor.open;
        if editor.open {
            if matches!(game.phase, Phase::Lost | Phase::Clear) {
                game.rebuild = true;
            }
            editor.edit(&mut shop, 0);
        }
        return;
    }
    if !editor.open || game.phase != Phase::Ready {
        return;
    }
    use KeyCode::*;
    let keys_in_order = [
        Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, KeyQ, KeyZ, KeyY, KeyX,
        Space, KeyN,
    ];
    let cmd = keys_in_order
        .iter()
        .position(|k| keys.just_pressed(*k))
        .map_or(command, |i| i + 1);
    if cmd != 0 {
        editor.edit(&mut shop, cmd);
    }
    if let Some(point) = click {
        let (camera, transform) = *view;
        let Ok(ray) = camera.viewport_to_world(transform, point) else {
            return;
        };
        let local = tower.affine().inverse().transform_point3(ray.origin).xz();
        let choices = editor.choices(&shop.draft);
        let dist = |s: &Socket| s.pos.as_vec2().distance(local);
        let px = camera
            .viewport_to_world(transform, point + Vec2::X)
            .map_or(0., |r| r.origin.distance(ray.origin));
        if let Some(s) = choices.iter().min_by(|a, b| dist(a).total_cmp(&dist(b)))
            && dist(s) < (px * 24.).max(0.62)
        {
            editor.selected = Some(*s);
        }
    }
}
