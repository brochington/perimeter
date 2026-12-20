//! Integer socket coordinates in the rotating assembly. Two mesh units = one beam.
pub mod damage;
pub mod editor;
pub mod visuals;

use Kind::*;
use bevy::prelude::*;
use std::collections::{HashMap, HashSet, VecDeque};

pub const KINDS: [Kind; 8] = [Beam, Long, Elbow, Tee, Cross, Heavy, Armor, Gun];
pub const BUDGET: u32 = 240;
const Y: IVec2 = IVec2::Y;
const ROOTS: [IVec2; 3] = [Y, IVec2::NEG_X, IVec2::NEG_Y]; // +X carries the starter.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Beam,
    Long,
    Elbow,
    Tee,
    Cross,
    Heavy,
    Armor,
    Gun,
}

impl Kind {
    pub fn stats(self) -> (&'static str, u32, u32) {
        match self {
            Beam => ("Beam", 10, 60),
            Long => ("Long beam", 16, 80),
            Elbow => ("Elbow", 10, 60),
            Tee => ("T-joint", 15, 75),
            Cross => ("Cross", 20, 90),
            Heavy => ("Reinforced", 30, 180),
            Armor => ("Armor", 30, 150),
            Gun => ("Gun", 60, 60),
        }
    }
    fn span(self) -> i32 {
        if self == Long { 2 } else { 1 }
    }
    pub fn structural(self) -> bool {
        !matches!(self, Armor | Gun)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Socket {
    pub pos: IVec2,
    pub dir: IVec2,
    pub host: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub id: u32,
    pub kind: Kind,
    pub pos: IVec2,
    pub dir: IVec2,
    pub host: u32,
    pub hp: u32,
}

impl Part {
    fn ports(&self) -> Vec<Socket> {
        let d = self.dir;
        let sides = match self.kind {
            Beam | Long | Heavy => vec![-d, d],
            Elbow => vec![-d, d.perp()],
            Tee => vec![-d, d, d.perp()],
            Cross => vec![-d, d, d.perp(), -d.perp()],
            _ => vec![],
        };
        sides
            .into_iter()
            .map(|dir| Socket {
                pos: self.pos + dir * self.kind.span(),
                dir,
                host: self.id,
            })
            .collect()
    }

    fn new(id: u32, kind: Kind, mount: Socket, turn: u8) -> Self {
        let mut dir = mount.dir;
        let mut pos = mount.pos;
        if kind.structural() {
            pos += dir * kind.span();
            if turn % 2 == 1 {
                // Flip the elbow, or put the T's branch on the opposite side.
                if kind == Elbow {
                    dir = dir.perp();
                }
                if kind == Tee {
                    dir = -dir;
                }
            }
            if kind == Tee && turn % 3 == 2 {
                dir = mount.dir.perp();
            }
        } else if kind == Gun {
            for _ in 0..turn % 4 {
                dir = dir.perp();
            }
        }
        Self {
            id,
            kind,
            pos,
            dir,
            host: if kind.structural() { 0 } else { mount.host },
            hp: kind.stats().2,
        }
    }

    pub fn center(&self) -> Vec2 {
        // Plate faces extend beyond the socket and intercept before the beam cap.
        self.pos.as_vec2()
            + if self.kind == Armor {
                self.dir.as_vec2() * 0.34
            } else {
                Vec2::ZERO
            }
    }

    // Center and short segments along each arm, shared by collision and clearance.
    pub fn hull(&self) -> Vec<Vec2> {
        let p = self.center();
        if self.kind == Armor {
            let side = self.dir.as_vec2().perp() * 0.58;
            return vec![p - side, p, p + side];
        }
        let mut points = vec![p];
        for socket in self.ports() {
            for step in 1..=self.kind.span() * 2 {
                points.push(p + socket.dir.as_vec2() * (step as f32 * 0.5));
            }
        }
        points
    }
}

#[derive(Default, Clone, Debug, PartialEq)]
pub struct Layout {
    pub parts: Vec<Part>,
    next: u32,
}

impl Layout {
    fn ports(&self) -> Vec<Socket> {
        let mut all: Vec<_> = ROOTS
            .iter()
            .map(|&dir| Socket {
                pos: dir * 2,
                dir,
                host: 0,
            })
            .collect();
        all.extend(self.parts.iter().flat_map(Part::ports));
        all
    }

    pub fn mounts(&self, kind: Kind) -> Vec<Socket> {
        if kind == Gun {
            return self
                .parts
                .iter()
                .filter(|p| {
                    p.kind.structural()
                        && !self.parts.iter().any(|q| q.kind == Gun && q.host == p.id)
                })
                .map(|p| Socket {
                    pos: p.pos,
                    dir: p.dir,
                    host: p.id,
                })
                .collect();
        }
        let all = self.ports();
        let mut free: Vec<_> = all
            .iter()
            .copied()
            .filter(|s| !all.iter().any(|t| s.pos == t.pos && s.host != t.host))
            .collect();
        if kind == Armor {
            free.retain(|s| s.host != 0);
            for p in &self.parts {
                if matches!(p.kind, Beam | Long | Heavy) {
                    for dir in [p.dir.perp(), -p.dir.perp()] {
                        free.push(Socket {
                            pos: p.pos + dir,
                            dir,
                            host: p.id,
                        });
                    }
                }
            }
        }
        free.retain(|s| !self.parts.iter().any(|p| p.kind == Armor && p.pos == s.pos));
        free
    }

    pub fn preview(&self, kind: Kind, mount: Socket, turn: u8) -> Part {
        Part::new(self.next + 1, kind, mount, turn)
    }

    pub fn validate(&self, part: &Part, credits: u32) -> Result<(), &'static str> {
        if credits < part.kind.stats().1 {
            return Err("Insufficient credits");
        }
        if part.kind == Gun {
            return Ok(());
        }
        let hull = part.hull();
        if hull
            .iter()
            .any(|p| p.length() < 1.99 || (p.x >= 1.8 && p.x < 4.2 && p.y.abs() < 1.25))
        {
            return Err("Core or barrel blocked");
        }
        for old in &self.parts {
            if old.kind == Gun || (part.kind == Armor && part.host == old.id) {
                continue;
            }
            let ports = old.ports();
            let shared: Vec<_> = part
                .ports()
                .into_iter()
                .filter(|s| ports.iter().any(|t| s.pos == t.pos && s.dir == -t.dir))
                .collect();
            for a in old.hull() {
                for b in &hull {
                    if a.distance_squared(*b) < 0.79 * 0.79
                        && !shared.iter().any(|s| {
                            a.distance(s.pos.as_vec2()) <= 0.51
                                && b.distance(s.pos.as_vec2()) <= 0.51
                        })
                    {
                        return Err("Overlapping parts");
                    }
                }
            }
        }
        Ok(())
    }

    // Rebuild only on destruction or removal. Equipment never bridges a gap.
    pub fn detach(&mut self) -> Vec<Part> {
        let mut ports = HashMap::new();
        let mut links: HashMap<u32, Vec<u32>> = HashMap::new();
        for s in self.ports() {
            if let Some(&other) = ports.get(&(s.pos, -s.dir)) {
                links.entry(other).or_default().push(s.host);
                links.entry(s.host).or_default().push(other);
            }
            ports.insert((s.pos, s.dir), s.host);
        }
        let mut live = HashSet::from([0]);
        let mut queue = VecDeque::from([0]);
        while let Some(id) = queue.pop_front() {
            for &neighbor in links.get(&id).into_iter().flatten() {
                if live.insert(neighbor) {
                    queue.push_back(neighbor);
                }
            }
        }
        self.parts
            .extract_if(.., |p| {
                !live.contains(&if p.kind.structural() { p.id } else { p.host })
            })
            .collect()
    }

    pub fn radius(&self) -> f32 {
        self.parts
            .iter()
            .map(|p| p.center().length() + p.kind.span() as f32 + 0.5)
            .fold(4., f32::max)
    }
}

#[derive(Resource, Default)]
pub struct Workshop {
    pub layout: Layout,
    pub draft: Layout,
    pub history: Vec<Layout>,
    pub redo: Vec<Layout>,
    pub bonus: u32,
    pub salvaged: u32,
    pub revision: u64,
    pub radius: f32,
}

impl Workshop {
    pub fn credits(&self) -> u32 {
        BUDGET + self.bonus
            - self
                .draft
                .parts
                .iter()
                .map(|p| p.kind.stats().1)
                .sum::<u32>()
    }

    pub fn restore(&mut self) {
        self.layout = self.draft.clone();
        self.radius = self.layout.radius();
        self.salvaged = 0;
        self.revision += 1;
    }

    pub fn install(&mut self, kind: Kind, mount: Socket, turn: u8) -> Result<(), &'static str> {
        if !self.draft.mounts(kind).contains(&mount) {
            return Err("Select a free mount");
        }
        let part = self.draft.preview(kind, mount, turn);
        self.draft.validate(&part, self.credits())?;
        self.history.push(self.draft.clone());
        self.redo.clear();
        self.draft.next = part.id;
        self.draft.parts.push(part);
        self.restore();
        Ok(())
    }

    pub fn remove(&mut self, id: u32) {
        if !self.draft.parts.iter().any(|p| p.id == id) {
            return;
        }
        self.history.push(self.draft.clone());
        self.redo.clear();
        self.draft.parts.retain(|p| p.id != id);
        self.draft.detach();
        self.restore();
    }

    pub fn undo(&mut self, redo: bool) {
        let (from, to) = if redo {
            (&mut self.redo, &mut self.history)
        } else {
            (&mut self.history, &mut self.redo)
        };
        if let Some(layout) = from.pop() {
            to.push(std::mem::replace(&mut self.draft, layout));
            self.restore();
        }
    }
}

#[cfg(test)]
mod tests;
