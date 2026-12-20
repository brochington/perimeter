//! A procedural test fixture for the Blacksite visual direction.
use crate::geometry::{Steel, dir};
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use std::f32::consts::{FRAC_PI_2, TAU};

const INK: u32 = 0x090b0d;
const YELLOW: u32 = 0xffdb18;
const RIM: u32 = 0x98a0a2;
const STEEL: u32 = 0x43474a;
const O: Vec2 = Vec2::ZERO;

pub fn ground() -> Image {
    const N: u32 = 1536;
    let mut bytes = Vec::with_capacity((N * N * 4) as usize);
    let mut seed = 12418_u32;
    for y in 0..N as i32 {
        for x in 0..N as i32 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let u = x - 768;
            let v = y - 768;
            let radius = u * u + v * v;
            let grid = if x % 64 == 0 || y % 64 == 0 { 3 } else { 0 };
            let vignette = (radius / 23500).min(18);
            // Soften the edge of the arena and bake contact shadow under the hub.
            let distance_sq = (u - 6).pow(2) + (v - 11).pow(2);
            let shadow = ((23900 - distance_sq) / 440).clamp(0, 23);
            let grain = grid + (seed >> 28) as i32 - 7;
            let fade = ((768 - u.abs().max(v.abs())) / 8).min(16);
            let shade = (17 + (19 + grain - vignette) * fade / 16 - shadow).max(4) as u8;
            bytes.extend([shade - 1, shade, shade + 1, 255]);
        }
    }
    Image::new(
        Extent3d {
            width: N,
            height: N,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        bytes,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

pub fn dial() -> Mesh {
    let mut m = Steel::default();
    for i in -10..=10 {
        for j in -10..=10 {
            let p = Vec2::new(i as f32, j as f32) * 2.;
            if p.length() < 4.6 {
                continue;
            }
            for d in [Vec2::X, Vec2::Y] {
                m.bar(p - d * 0.062, p + d * 0.062, 0.011, 0.012, 0x535659);
            }
        }
    }
    for r in [3.18, 4.22] {
        m.arc(r, 0.012, 0., TAU, 0.014, 0x494b4d);
    }
    for i in 0..180 {
        let a = TAU * i as f32 / 180.;
        let (len, w, c) = if i % 45 == 0 {
            (0.24, 0.035, YELLOW)
        } else if i % 5 == 0 {
            (0.136, 0.022, 0x85878a)
        } else {
            (0.062, 0.012, 0x555659)
        };
        m.bar(dir(a) * 3.99, dir(a) * (3.99 + len), w, 0.02, c);
    }
    for i in 0..4 {
        let a = i as f32 * FRAC_PI_2;
        m.arc(3.23, 0.046, a - 0.09, 0.18, 0.03, 0x6d7071);
    }
    m.build()
}

fn socket(m: &mut Steel, p: Vec2, h: f32) {
    for (i, (r, c)) in [
        (0.267, INK),
        (0.233, RIM),
        (0.214, STEEL),
        (0.17, INK),
        (0.138, 0x606466),
    ]
    .into_iter()
    .enumerate()
    {
        m.disk(p, r, h + i as f32 * 0.012, c);
    }
    m.plate(
        &(0..6)
            .map(|i| p + dir(i as f32 * TAU / 6.) * 0.086)
            .collect::<Vec<_>>(),
        h + 0.065,
        0.16,
        INK,
    );
}

pub fn rotor() -> Mesh {
    let mut m = Steel::default();
    for i in 0..20 {
        let a = i as f32 * TAU / 20.;
        let blade = [
            dir(a) * 1.42,
            dir(a + 0.16) * 1.93,
            dir(a + 0.42) * 2.23,
            dir(a + 0.30) * 1.76,
            dir(a + 0.22) * 1.42,
        ];
        let h = 0.14;
        m.plate(&blade, h, 0.10, 0x3a4044);
        m.plate(
            &[blade[0], blade[1], blade[2], dir(a + 0.19) * 1.87],
            h + 0.003,
            0.,
            0x83898b,
        );
        m.plate(
            &[blade[0], dir(a + 0.19) * 1.87, blade[2], blade[3]],
            h + 0.005,
            0.,
            0x51555a,
        );
    }
    m.build()
}

pub fn frame() -> Mesh {
    let mut m = Steel::default();
    for (i, (r, c)) in [(1.94, 0x151719), (1.72, INK), (1.61, STEEL), (1.55, INK)]
        .into_iter()
        .enumerate()
    {
        m.disk(O, r, 0.05 + i as f32 * 0.017, c);
    }
    for i in 0..4 {
        let a = i as f32 * FRAC_PI_2;
        let d = dir(a);
        let p = d * 1.81;
        let q = |x, y| d * x + d.perp() * y;
        m.plate(
            &[
                q(1.25, -0.31),
                q(1.88, -0.31),
                q(2.12, -0.12),
                q(2.12, 0.12),
                q(1.88, 0.31),
                q(1.25, 0.31),
            ],
            0.19,
            0.11,
            0x54575a,
        );
        socket(&mut m, p, 0.21);
        m.arc(1.68, 0.064, a + 0.24, 0.32, 0.165, YELLOW);
        for j in 0..7 {
            m.arc(
                1.68,
                0.064,
                a + 0.63 + 0.093 * j as f32,
                0.055,
                0.165,
                0x777b7f,
            );
        }
    }
    for (i, (r, c)) in [
        (1.54, INK),
        (1.49, 0x787b7e),
        (1.44, 0x303336),
        (1.31, 0x17191c),
        (1.245, STEEL),
        (1.18, 0x16191d),
        (1.035, 0x777777),
        (1.01, 0x343639),
        (0.95, INK),
        (0.86, 0x56595c),
        (0.78, 0x1b1d1f),
        (0.63, 0x090a0c),
        (0.56, 0x433a19),
        (0.52, 0x151616),
    ]
    .into_iter()
    .enumerate()
    {
        m.disk(O, r, 0.24 + i as f32 * 0.016, c);
    }
    for i in 0..16 {
        let a = TAU * i as f32 / 16.;
        let p = dir(a) * 1.38;
        m.disk(p, 0.060, 0.287, INK);
        m.disk(p, 0.039, 0.292, 0x808182);
        m.arc(1.20, 0.042, a + 0.02, 0.28, 0.334, 0x646568);
    }
    for i in 0..4 {
        let d = dir(i as f32 * FRAC_PI_2);
        m.bar(d * 0.59, d * 1.13, 0.21, 0.415, INK);
        m.bar(d * 0.64, d * 1.13, 0.105, 0.42, STEEL);
        m.disk(d * 0.78, 0.055, 0.435, RIM);
    }
    // Luminous spindle and integrated starter gun. Forward is local +X.
    for (i, (width, c)) in [
        (0.33, 0x3f3411),
        (0.205, 0x87600a),
        (0.14, YELLOW),
        (0.055, 0xfff7ad),
    ]
    .into_iter()
    .enumerate()
    {
        m.bar(
            Vec2::NEG_X * 0.59,
            Vec2::X * 0.59,
            width,
            0.47 + i as f32 * 0.003,
            c,
        );
    }
    let x = Vec2::X;
    m.bar(x * 1.91, x * 3.43, 0.56, 0.18, INK);
    m.bar(x * 2.02, x * 3.37, 0.43, 0.197, STEEL);
    m.bar(x * 3.1, x * 3.65, 0.32, 0.214, 0x141517);
    m.bar(x * 3.6, x * 3.69, 0.27, 0.221, YELLOW);
    for side in [-1., 1.] {
        let d = Vec2::Y * side;
        m.bar(
            x * 2.21 + d * 0.244,
            x * 3.4 + d * 0.244,
            0.12,
            0.232,
            0x74797b,
        );
        m.bar(
            x * 2.21 + d * 0.285,
            x * 3.39 + d * 0.285,
            0.021,
            0.239,
            0xb1b4b5,
        );
        for i in 0..5 {
            let p = x * (2.26 + i as f32 * 0.13);
            m.bar(p + d * 0.19, p + d * 0.3, 0.05, 0.25, 0x1b1e22);
        }
    }
    m.bar(x * 2.26, x * 3.25, 0.28, 0.24, INK);
    m.bar(x * 2.37, x * 3.19, 0.075, 0.25, YELLOW);
    m.plate(
        &[
            Vec2::new(4.0, 0.),
            Vec2::new(3.81, 0.082),
            Vec2::new(3.81, -0.082),
        ],
        0.2,
        0.,
        YELLOW,
    );
    m.build()
}
