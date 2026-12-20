//! Small, pre-shaded mesh builder. All coordinates are in the XZ plane.
//! The top faces and chamfers are combined at startup, one mesh per rotating group.
use bevy::{asset::RenderAssetUsages, prelude::*, render::render_resource::PrimitiveTopology};
use std::f32::consts::TAU;

#[derive(Default)]
pub struct Steel {
    vertices: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
}

pub fn dir(angle: f32) -> Vec2 {
    Vec2::from_angle(angle)
}

fn color(rgb: u32, shade: f32) -> [f32; 4] {
    let mut c = Color::srgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8).to_linear();
    c.red *= shade;
    c.green *= shade;
    c.blue *= shade;
    c.to_f32_array()
}

impl Steel {
    fn triangle(&mut self, points: [(Vec2, f32); 3], c: [f32; 4]) {
        for (p, h) in points {
            self.vertices.push([p.x, h, p.y]);
            self.colors.push(c);
        }
    }

    // Convex clockwise outlines, with an optional bevel along the rim.
    pub fn plate(&mut self, points: &[Vec2], h: f32, bevel: f32, rgb: u32) {
        let center = points.iter().copied().sum::<Vec2>() / points.len() as f32;
        let inset = |p: Vec2| p.lerp(center, bevel);
        let top = color(rgb, 1.);
        for (i, &p) in points.iter().enumerate() {
            let q = points[(i + 1) % points.len()];
            let a = (inset(p), h);
            let b = (inset(q), h);
            self.triangle([(center, h), a, b], top);
            if bevel > 0. {
                let light = (q - p).normalize().dot(Vec2::new(0.85, -0.52));
                let rim = color(rgb, (0.75 + light).max(0.2).powi(2));
                let bottom = h - 0.018;
                self.triangle([(p, bottom), (q, bottom), a], rim);
                self.triangle([(q, bottom), b, a], rim);
            }
        }
    }

    pub fn bar(&mut self, a: Vec2, b: Vec2, width: f32, h: f32, rgb: u32) {
        let n = (b - a).normalize().perp() * width * 0.5;
        self.plate(&[a - n, b - n, b + n, a + n], h, 0., rgb);
    }

    pub fn disk(&mut self, p: Vec2, r: f32, h: f32, rgb: u32) {
        let n = if r < 0.15 { 20 } else { 128 };
        self.plate(
            &(0..n)
                .map(|i| p + dir(TAU * i as f32 / n as f32) * r)
                .collect::<Vec<_>>(),
            h,
            0.05,
            rgb,
        );
    }

    pub fn arc(&mut self, r: f32, width: f32, start: f32, length: f32, h: f32, rgb: u32) {
        let count = (length * 40.).ceil() as usize;
        for i in 0..count {
            let a = dir(start + length * i as f32 / count as f32);
            let b = dir(start + length * (i + 1) as f32 / count as f32);
            self.plate(
                &[a * r, b * r, b * (r - width), a * (r - width)],
                h,
                0.,
                rgb,
            );
        }
    }

    pub fn build(self) -> Mesh {
        let n = self.vertices.len();
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.vertices)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0., 1., 0.]; n])
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
    }
}
