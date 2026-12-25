//! What stands on the stage while a project shows how it works: a greenhouse,
//! a university room, a pharmacy, and the things that move through them.

use crate::lesson;
use crate::math::{v3, Vec3};
use crate::mesh::{flat, gloss, lamp, Mesh, Paint, TINTED};
use crate::models::{
    self, BARK, BLUE, CREAM, CRIMSON, DARK, GLOW, GREEN, INKY, LEAF, MAGENTA, MOSS, PINK, STEEL, YELLOW,
};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Prop {
    // The five stages, in the order of the projects.
    Shop,
    Hall,
    Garden,
    Study,
    Market,
    /// One unit tall, with the first page of the canvas on it.
    Phone,
    /// A screen on a wall, 1.5 wide.
    Board,
    /// Pieces of the canvas on paper or a sign: see `PRINTS`.
    Print(usize),
    Leaf,
    SickLeaf,
    Scan,
    Ring,
    Flash,
    Cloud,
    Basket,
    Bloom,
    Drum,
    /// What the drum hangs on.
    Posts,
    Ball,
    Stamp,
    Carton,
    Packet,
    Gap,
    Coin,
    Router,
    Good,
    Bad,
    // The classroom, the training lab, and what ideas are built from.
    Room,
    Lab,
    Cube,
    Orb,
    /// One unit long, upwards from its foot.
    Rod,
    Digit(u8),
    Gate,
    Chip,
    Computer,
    Switch,
    Arc,
    // One unit wide, for a like and for a word.
    Heart,
    Bubble,
}

/// Where a piece of the canvas lies (in 256ths) and how large it is in space.
pub struct Print {
    pub from: (u8, u8),
    pub to: (u8, u8),
    pub size: (f32, f32),
}

const fn print(from: (u8, u8), to: (u8, u8), size: (f32, f32)) -> Print {
    Print { from, to, size }
}

pub const PHOTO: usize = 0;
pub const LABEL: usize = 1;
/// Three of them, one for each supplier.
pub const INVOICE: usize = 2;
pub const REPORT: usize = 5;
pub const PRINTS: [Print; 6] = [
    print((128, 0), (255, 127), (1.0, 1.0)),
    print((128, 128), (255, 160), (1.0, 0.25)),
    print((128, 164), (170, 224), (0.7, 1.0)),
    print((170, 164), (212, 224), (0.7, 1.0)),
    print((212, 164), (254, 224), (0.7, 1.0)),
    print((0, 160), (64, 255), (0.674, 1.0)),
];

pub const PROPS: [Prop; 54] = [
    Prop::Shop,
    Prop::Hall,
    Prop::Garden,
    Prop::Phone,
    Prop::Board,
    Prop::Print(0),
    Prop::Print(1),
    Prop::Print(2),
    Prop::Print(3),
    Prop::Print(4),
    Prop::Print(5),
    Prop::Leaf,
    Prop::SickLeaf,
    Prop::Scan,
    Prop::Ring,
    Prop::Flash,
    Prop::Cloud,
    Prop::Basket,
    Prop::Bloom,
    Prop::Drum,
    Prop::Posts,
    Prop::Ball,
    Prop::Stamp,
    Prop::Carton,
    Prop::Packet,
    Prop::Gap,
    Prop::Coin,
    Prop::Router,
    Prop::Good,
    Prop::Bad,
    Prop::Room,
    Prop::Lab,
    Prop::Cube,
    Prop::Orb,
    Prop::Rod,
    Prop::Digit(0),
    Prop::Digit(1),
    Prop::Digit(2),
    Prop::Digit(3),
    Prop::Digit(4),
    Prop::Digit(5),
    Prop::Digit(6),
    Prop::Digit(7),
    Prop::Digit(8),
    Prop::Digit(9),
    Prop::Gate,
    Prop::Chip,
    Prop::Computer,
    Prop::Switch,
    Prop::Arc,
    Prop::Study,
    Prop::Market,
    Prop::Heart,
    Prop::Bubble,
];

/// The canvas on a flat piece that faces +z.
fn picture(m: &mut Mesh, at: Vec3, (w, h): (f32, f32), from: (u8, u8), to: (u8, u8)) {
    let out = v3(0.0, 0.0, 1.0);
    let corner = |x: f32, y: f32, u: u8, v: u8| (at.add(v3(x * w * 0.5, y * h * 0.5, 0.0)), out, [u, v, 0, 0]);
    let c = [
        corner(-1.0, -1.0, from.0, to.1),
        corner(1.0, -1.0, to.0, to.1),
        corner(1.0, 1.0, to.0, from.1),
        corner(-1.0, 1.0, from.0, from.1),
    ];
    m.patch([c[0], c[1], c[2]]);
    m.patch([c[0], c[2], c[3]]);
}

/// Pieces that show the canvas are drawn apart from the solid ones.
pub fn face(kind: Prop) -> Option<Mesh> {
    let mut m = Mesh::new();
    match kind {
        Prop::Phone => picture(&mut m, v3(0.0, 0.0, 0.026), (0.46, 0.92), (0, 0), (128, 255)),
        Prop::Board => picture(&mut m, v3(0.0, 0.0, 0.031), (1.5, 0.94), (0, 0), (255, 160)),
        Prop::Print(i) => {
            let p = &PRINTS[i];
            picture(&mut m, v3(0.0, 0.0, 0.007), p.size, p.from, p.to);
        }
        _ => return None,
    }
    Some(m)
}

pub fn prop(kind: Prop) -> Mesh {
    let mut m = Mesh::new();
    let o = v3(0.0, 0.0, 0.0);
    match kind {
        Prop::Shop => shop(&mut m),
        Prop::Hall => hall(&mut m),
        Prop::Garden => garden(&mut m),
        Prop::Study => study(&mut m),
        Prop::Market => market(&mut m),
        Prop::Phone => {
            m.block(o, v3(0.5, 0.98, 0.05), DARK);
            m.block(v3(0.0, 0.0, -0.004), v3(0.515, 0.965, 0.03), STEEL);
            m.block(v3(0.262, 0.2, 0.0), v3(0.012, 0.12, 0.02), STEEL);
            for y in [0.38f32, 0.28] {
                m.tube(
                    &[(v3(-0.14, y, -0.02), 0.045), (v3(-0.14, y, -0.045), 0.045), (v3(-0.14, y, -0.045), 0.0)],
                    12,
                    STEEL,
                );
                m.ball(v3(-0.14, y, -0.046), v3(0.03, 0.03, 0.008), 6, DARK);
            }
        }
        Prop::Board => {
            m.block(o, v3(1.6, 1.04, 0.06), DARK);
            m.block(v3(0.0, -0.535, 0.0), v3(1.6, 0.03, 0.08), STEEL);
        }
        Prop::Print(i) => {
            let (w, h) = PRINTS[i].size;
            m.block(o, v3(w + 0.02, h + 0.02, 0.012), flat(250, 250, 252));
        }
        Prop::Leaf => models::giant_leaf(&mut m, o, 1.0, flat(74, 178, 70), false),
        Prop::SickLeaf => models::giant_leaf(&mut m, o, 1.0, flat(150, 186, 62), true),
        Prop::Scan => {
            m.block(o, v3(1.0, 0.012, 0.012), lamp(214, 255, 140));
            for x in [-0.5f32, 0.5] {
                m.block(v3(x, 0.0, 0.0), v3(0.02, 0.07, 0.02), lamp(255, 255, 255));
            }
        }
        Prop::Ring => m.hoop(o, 1.0, 0.09, 28, lamp(255, 106, 66)),
        Prop::Flash => m.ball(o, v3(1.0, 1.0, 1.0), 8, lamp(255, 255, 246)),
        Prop::Cloud => {
            for (x, y, r) in [(0.0, 0.0, 1.0), (0.95, -0.2, 0.7), (-0.95, -0.22, 0.68), (0.4, 0.42, 0.72)] {
                m.ball(v3(x, y, 0.0), v3(r, r * 0.72, r * 0.6), 12, flat(246, 250, 255));
            }
        }
        Prop::Basket => {
            m.tube(
                &[
                    (o, 0.0),
                    (o, 0.17),
                    (v3(0.0, 0.34, 0.0), 0.22),
                    (v3(0.0, 0.34, 0.0), 0.2),
                    (v3(0.0, 0.05, 0.0), 0.15),
                ],
                18,
                flat(214, 158, 90),
            );
            for y in [0.09f32, 0.19, 0.29] {
                lying(&mut m, v3(0.0, y, 0.0), 0.17 + y * 0.15, 0.011, flat(160, 104, 56));
            }
        }
        Prop::Bloom => {
            for i in 0..8 {
                let (s, c) = (i as f32 / 8.0 * TAU).sin_cos();
                m.ball(v3(c * 0.6, s * 0.6, 0.0), v3(0.36, 0.36, 0.12), 6, TINTED);
            }
            m.ball(v3(0.0, 0.0, 0.08), v3(0.34, 0.34, 0.2), 7, YELLOW);
        }
        Prop::Drum => {
            // A cage that turns around x.
            for i in 0..6 {
                let mut hoop = Mesh::new();
                hoop.hoop(o, 1.0, 0.028, 32, STEEL);
                m.add(&hoop, o, 0.0, i as f32 / 6.0 * PI, 1.0);
            }
            for x in [-0.55f32, 0.0, 0.55] {
                let mut hoop = Mesh::new();
                hoop.hoop(o, (1.0 - x * x).sqrt(), 0.028, 32, STEEL);
                m.add(&hoop, v3(x, 0.0, 0.0), PI / 2.0, 0.0, 1.0);
            }
            m.pipe(v3(-1.25, 0.0, 0.0), v3(1.25, 0.0, 0.0), 0.05, YELLOW);
        }
        Prop::Posts => {
            for x in [-0.37f32, 0.37] {
                m.pipe(v3(x, DRUM.y, 0.0), v3(x, 0.0, -0.02), 0.022, STEEL);
                m.block(v3(x, 0.015, 0.0), v3(0.1, 0.03, 0.5), STEEL);
            }
        }
        Prop::Ball => {
            m.ball(o, v3(1.0, 1.0, 1.0), 10, TINTED);
            m.ball(v3(0.0, 0.0, 0.6), v3(0.52, 0.52, 0.45), 8, flat(255, 255, 255));
        }
        Prop::Stamp => {
            m.block(v3(0.0, 0.03, 0.0), v3(0.34, 0.06, 0.2), DARK);
            m.block(v3(0.0, 0.085, 0.0), v3(0.3, 0.05, 0.17), flat(196, 120, 66));
            m.tube(
                &[
                    (v3(0.0, 0.1, 0.0), 0.05),
                    (v3(0.0, 0.2, 0.0), 0.035),
                    (v3(0.0, 0.26, 0.0), 0.06),
                    (v3(0.0, 0.33, 0.0), 0.055),
                    (v3(0.0, 0.35, 0.0), 0.0),
                ],
                16,
                flat(196, 120, 66),
            );
        }
        Prop::Carton => {
            // Seen from its bottom, open at the top.
            let card = flat(206, 158, 104);
            m.block(v3(0.0, 0.01, 0.0), v3(0.42, 0.02, 0.3), card);
            for z in [-0.145f32, 0.145] {
                m.block(v3(0.0, 0.13, z), v3(0.42, 0.26, 0.012), card);
            }
            for x in [-0.205f32, 0.205] {
                m.block(v3(x, 0.13, 0.0), v3(0.012, 0.26, 0.3), card);
            }
            m.block(v3(0.0, 0.13, 0.153), v3(0.07, 0.26, 0.004), flat(236, 206, 150));
            m.block(v3(0.1, 0.18, 0.154), v3(0.13, 0.07, 0.004), flat(255, 250, 240));
        }
        Prop::Packet => {
            m.block(o, v3(0.13, 0.17, 0.12), TINTED);
            m.block(v3(0.0, 0.025, 0.0615), v3(0.1, 0.05, 0.003), flat(255, 255, 255));
            m.block(v3(0.0, -0.045, 0.0615), v3(0.06, 0.02, 0.003), flat(255, 255, 255));
        }
        Prop::Gap => {
            let ink = lamp(255, 190, 60);
            for (x, y, w, h) in
                [(0.0, 0.1, 0.17, 0.014), (0.0, -0.1, 0.17, 0.014), (0.08, 0.0, 0.014, 0.2), (-0.08, 0.0, 0.014, 0.2)]
            {
                m.block(v3(x, y, 0.0), v3(w, h, 0.014), ink);
            }
        }
        Prop::Coin => {
            let gold = gloss(255, 190, 50);
            m.tube(&[(o, 0.0), (o, 0.07), (v3(0.0, 0.02, 0.0), 0.07), (v3(0.0, 0.02, 0.0), 0.0)], 20, gold);
            lying(&mut m, v3(0.0, 0.02, 0.0), 0.06, 0.006, gloss(214, 140, 20));
        }
        Prop::Router => {
            m.block(v3(0.0, 0.05, 0.0), v3(0.4, 0.09, 0.24), gloss(240, 244, 248));
            for x in [-0.15f32, 0.15] {
                m.pipe(v3(x, 0.09, -0.08), v3(x * 1.4, 0.4, -0.08), 0.014, DARK);
            }
        }
        Prop::Good | Prop::Bad => {
            let ink = if kind == Prop::Good { lamp(110, 255, 160) } else { lamp(255, 70, 70) };
            m.ball(o, v3(1.0, 1.0, 1.0), 8, ink);
        }
        Prop::Room => room(&mut m, false),
        Prop::Lab => room(&mut m, true),
        Prop::Cube => m.block(o, v3(1.0, 1.0, 1.0), TINTED),
        Prop::Orb => m.ball(o, v3(1.0, 1.0, 1.0), 12, TINTED),
        Prop::Rod => m.tube(&[(o, 1.0), (v3(0.0, 1.0, 0.0), 1.0)], 8, TINTED),
        Prop::Digit(d) => digit(&mut m, d),
        Prop::Gate => {
            // The sign for "and": straight on the left, round on the right.
            let mut rim = vec![v3(-0.25, -0.45, 0.0)];
            rim.extend((0..=16).map(|i| {
                let (s, c) = (-PI / 2.0 + i as f32 / 16.0 * PI).sin_cos();
                v3(0.02 + c * 0.36, s * 0.45, 0.0)
            }));
            rim.push(v3(-0.25, 0.45, 0.0));
            let deep = v3(0.0, 0.0, 0.12);
            cookie(&mut m, &rim, deep);
            for x in [-0.13f32, 0.02, 0.17] {
                m.ball(v3(x, 0.0, 0.12), v3(0.035, 0.035, 0.02), 6, flat(255, 255, 255));
            }
        }
        Prop::Heart => {
            let rim: Vec<_> = (0..36)
                .map(|i| {
                    let t = -(i as f32) / 36.0 * TAU;
                    let y = 13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos();
                    v3(t.sin().powi(3) * 0.5, y / 32.0 + 0.04, 0.0)
                })
                .collect();
            cookie(&mut m, &rim, v3(0.0, 0.0, 0.1));
        }
        Prop::Bubble => {
            let rim: Vec<_> = (0..36)
                .map(|i| {
                    let (s, c) = (i as f32 / 36.0 * TAU).sin_cos();
                    v3(c.signum() * c.abs().powf(0.55) * 0.5, s.signum() * s.abs().powf(0.55) * 0.32, 0.0)
                })
                .collect();
            cookie(&mut m, &rim, v3(0.0, 0.0, 0.05));
            m.tri(v3(-0.3, -0.24, 0.045), v3(-0.02, -0.3, 0.045), v3(-0.3, -0.52, 0.045), TINTED);
            for x in [-0.22f32, 0.0, 0.22] {
                m.ball(v3(x, 0.0, 0.05), v3(0.06, 0.06, 0.025), 7, flat(255, 255, 255));
            }
        }
        Prop::Chip => {
            m.block(o, v3(0.56, 0.44, 0.1), DARK);
            m.block(v3(0.0, 0.0, 0.055), v3(0.36, 0.28, 0.02), TINTED);
            for i in 0..7 {
                let x = -0.21 + i as f32 * 0.07;
                for y in [-0.25f32, 0.25] {
                    m.block(v3(x, y, 0.0), v3(0.03, 0.07, 0.03), STEEL);
                }
            }
            for i in 0..5 {
                let y = -0.14 + i as f32 * 0.07;
                for x in [-0.31f32, 0.31] {
                    m.block(v3(x, y, 0.0), v3(0.07, 0.03, 0.03), STEEL);
                }
            }
        }
        Prop::Computer => {
            m.block(v3(0.0, 0.08, 0.0), v3(0.86, 0.58, 0.05), DARK);
            m.block(v3(0.0, 0.08, 0.027), v3(0.78, 0.5, 0.012), TINTED);
            m.block(v3(0.0, -0.27, -0.01), v3(0.1, 0.16, 0.04), STEEL);
            m.block(v3(0.0, -0.35, 0.02), v3(0.36, 0.03, 0.2), STEEL);
        }
        Prop::Switch => {
            m.block(o, v3(0.66, 0.2, 0.16), BLUE);
            for i in 0..8 {
                let x = -0.24 + i as f32 * 0.055 + if i > 3 { 0.1 } else { 0.0 };
                for y in [-0.04f32, 0.04] {
                    m.block(v3(x, y, 0.081), v3(0.04, 0.045, 0.006), flat(16, 14, 24));
                    m.block(v3(x, y + 0.03, 0.083), v3(0.018, 0.01, 0.006), lamp(110, 255, 160));
                }
            }
        }
        Prop::Arc => {
            // Waves that leave to both sides and upwards.
            let way: Vec<_> = (0..=20)
                .map(|i| {
                    let (s, c) = (0.35 + i as f32 / 20.0 * (PI - 0.7)).sin_cos();
                    (v3(c, s, 0.0), 0.026)
                })
                .collect();
            m.tube(&way, 6, TINTED);
        }
    }
    m
}

/// Cuts a shape out of something as thick as twice `deep`.
fn cookie(m: &mut Mesh, rim: &[Vec3], deep: Vec3) {
    for i in 0..rim.len() {
        let (a, b) = (rim[i], rim[(i + 1) % rim.len()]);
        m.tri(deep, a.add(deep), b.add(deep), TINTED);
        m.quad(a.sub(deep), b.sub(deep), b.add(deep), a.add(deep), TINTED);
    }
}

/// The counter of the market stall.
pub const STALL: Vec3 = v3(0.5, 0.9, -0.36);

fn market(m: &mut Mesh) {
    let (wood, dark, card) = (flat(222, 138, 82), flat(150, 78, 50), flat(214, 160, 100));
    let goods = [CRIMSON, YELLOW, BLUE, GREEN, PINK, CREAM];
    m.block(v3(0.5, 0.43, -0.36), v3(2.1, 0.86, 0.5), wood);
    m.block(v3(0.5, 0.88, -0.36), v3(2.24, 0.04, 0.62), CREAM);
    for i in 0..9 {
        m.block(v3(-0.42 + i as f32 * 0.23, 0.43, -0.1), v3(0.03, 0.8, 0.02), dark);
    }
    // The roof: stripes that hang over the front.
    for x in [-0.72f32, 1.72] {
        m.pipe(v3(x, 0.0, -0.2), v3(x, 2.75, -0.2), 0.03, DARK);
    }
    for i in 0..13 {
        let (x, paint) = (-0.93 + i as f32 * 0.22, [CRIMSON, CREAM][i % 2]);
        let p = |dx: f32, y: f32, z: f32| v3(x + dx, y, z);
        m.quad(p(0.0, 2.72, -0.1), p(0.22, 2.72, -0.1), p(0.22, 3.1, -1.7), p(0.0, 3.1, -1.7), paint);
        m.quad(p(0.0, 3.09, -1.7), p(0.22, 3.09, -1.7), p(0.22, 2.71, -0.1), p(0.0, 2.71, -0.1), paint);
        m.block(p(0.11, 2.66, -0.1), v3(0.22, 0.14, 0.015), paint);
        m.ball(p(0.11, 2.59, -0.1), v3(0.11, 0.07, 0.01), 7, paint);
    }
    // Shelves on both sides of the screen, each a shop of its own.
    for (side, x) in [-0.95f32, 2.35].into_iter().enumerate() {
        m.block(v3(x, 1.1, -1.72), v3(1.1, 2.2, 0.05), [flat(92, 48, 110), flat(36, 100, 96)][side]);
        for row in 0..4 {
            let y = 0.3 + row as f32 * 0.5;
            m.block(v3(x, y, -1.54), v3(1.1, 0.03, 0.34), CREAM);
            for i in 0..5 {
                let tall = 0.2 + ((i * 5 + row * 3) % 4) as f32 * 0.04;
                let paint = goods[(i * 3 + row * 4 + side) % 6];
                m.block(v3(x - 0.42 + i as f32 * 0.21, y + 0.015 + tall / 2.0, -1.54), v3(0.16, tall, 0.22), paint);
            }
        }
    }
    for (x, y, z, size) in [(-1.25f32, 0.2f32, -0.7f32, 0.4f32), (-1.2, 0.56, -0.72, 0.32), (2.3, 0.2, -0.7, 0.4)] {
        m.block(v3(x, y, z), v3(size, size, size), card);
        m.block(v3(x, y, z), v3(size * 0.18, size * 1.01, size * 1.01), CRIMSON);
    }
    for i in 0..10 {
        m.ball(
            v3(-0.72 + i as f32 * 0.271, 2.5 - 0.09 * (i as f32 / 9.0 * PI).sin(), -0.12),
            v3(0.03, 0.035, 0.03),
            6,
            GLOW,
        );
    }
}

/// Where the writer sits, and the two readers.
pub const WRITER: Vec3 = v3(-0.42, 0.0, -0.86);
pub const READERS: [Vec3; 2] = [v3(0.66, 0.0, -0.8), v3(1.3, 0.0, -0.8)];

/// A writer's room: his desk, a sofa for the readers, and far too much ink.
fn study(m: &mut Mesh) {
    let wood = flat(232, 176, 120);
    let x = WRITER.x;
    m.block(v3(x, 0.74, -0.34), v3(0.98, 0.05, 0.56), wood);
    m.block(v3(x, 0.44, -0.1), v3(0.9, 0.56, 0.03), INKY);
    for side in [-0.44f32, 0.44] {
        m.block(v3(x + side, 0.36, -0.34), v3(0.05, 0.72, 0.5), flat(170, 116, 78));
    }
    chair(m, v3(x, 0.0, -0.95));
    // His laptop, with a drop of ink on the lid.
    m.block(v3(x, 0.775, -0.38), v3(0.42, 0.02, 0.28), STEEL);
    let mut lid = Mesh::new();
    lid.block(v3(0.0, 0.14, 0.0), v3(0.42, 0.28, 0.016), STEEL);
    lid.ball(v3(0.0, 0.13, 0.01), v3(0.04, 0.045, 0.01), 7, MAGENTA);
    m.add(&lid, v3(x, 0.78, -0.24), 0.0, 0.2, 1.0);
    m.tube(&[(v3(x + 0.36, 0.765, -0.3), 0.04), (v3(x + 0.36, 0.86, -0.3), 0.045)], 12, MAGENTA);
    // The sofa.
    m.block(v3(0.98, 0.25, -0.82), v3(1.5, 0.42, 0.62), MAGENTA);
    m.block(v3(0.98, 0.62, -1.1), v3(1.5, 0.6, 0.16), MAGENTA);
    for x in [0.18f32, 1.78] {
        m.block(v3(x, 0.38, -0.84), v3(0.16, 0.62, 0.66), flat(176, 14, 78));
    }
    lying(m, v3(0.98, 0.02, -0.1), 0.62, 0.02, flat(255, 255, 255));
    // Ink, pens and books around them.
    models::ink(m, v3(2.42, 0.0, -1.05), 0.27);
    let books = [YELLOW, INKY, PINK, GREEN, CREAM];
    for (k, w) in [0.5f32, 0.44, 0.48, 0.4, 0.36].into_iter().enumerate() {
        m.block(v3(-1.3, 0.06 + k as f32 * 0.11, -0.7), v3(w, 0.1, 0.34), books[k]);
    }
    m.pipe(v3(-1.3, 0.0, -1.35), v3(-1.3, 1.9, -1.35), 0.025, DARK);
    m.tube(&[(v3(-1.3, 1.8, -1.35), 0.3), (v3(-1.3, 2.15, -1.35), 0.17), (v3(-1.3, 2.15, -1.35), 0.0)], 20, GLOW);
    // Pages hang on a line to dry.
    let line = |t: f32| v3(-1.5 + 4.3 * t, 2.95 - 0.5 * t * (1.0 - t), -1.7);
    for i in 0..16 {
        m.pipe(line(i as f32 / 16.0), line((i + 1) as f32 / 16.0), 0.008, DARK);
    }
    for i in 0..9 {
        let at = line(0.05 + i as f32 * 0.112).sub(v3(0.0, 0.17, 0.0));
        m.block(at, v3(0.25, 0.33, 0.01), flat(255, 255, 255));
        m.block(at.add(v3(0.0, 0.075, 0.008)), v3(0.2, 0.12, 0.006), [MAGENTA, INKY, YELLOW][i % 3]);
        for k in 0..3 {
            m.block(at.add(v3(0.0, -0.03 - k as f32 * 0.04, 0.008)), v3(0.2, 0.014, 0.006), flat(120, 126, 160));
        }
    }
}

/// A number as on a pocket calculator, one unit tall.
fn digit(m: &mut Mesh, d: u8) {
    // Top, upper right, lower right, bottom, lower left, upper left, middle.
    let on = [0x3Fu8, 0x06, 0x5B, 0x4F, 0x66, 0x6D, 0x7D, 0x07, 0x7F, 0x6F][d as usize % 10];
    let (w, h, thick) = (0.23f32, 0.225f32, 0.13f32);
    let bars = [
        (0.0, 2.0 * h, true),
        (w, h, false),
        (w, -h, false),
        (0.0, -2.0 * h, true),
        (-w, -h, false),
        (-w, h, false),
        (0.0, 0.0, true),
    ];
    for (i, (x, y, lies)) in bars.into_iter().enumerate() {
        if on >> i & 1 == 1 {
            // A one stands in the middle.
            let x = if d == 1 { 0.0 } else { x };
            let size = if lies { v3(2.0 * w + thick, thick, 0.1) } else { v3(thick, 2.0 * h + thick, 0.1) };
            m.block(v3(x, y, 0.0), size, TINTED);
        }
    }
}

/// Where he learns: a class at university, or the lab of the training centre.
fn room(m: &mut Mesh, lab: bool) {
    let wood = if lab { flat(246, 248, 252) } else { flat(206, 138, 92) };
    let foot = if lab { STEEL } else { flat(140, 84, 60) };
    m.block(v3(0.85, 0.74, -0.6), v3(1.7, 0.05, 0.5), wood);
    m.block(v3(0.85, 0.42, -0.4), v3(1.6, 0.6, 0.03), foot);
    for x in [0.04f32, 1.66] {
        m.block(v3(x, 0.36, -0.6), v3(0.05, 0.72, 0.46), foot);
    }
    for (i, x) in lesson::DESKS.into_iter().enumerate() {
        chair(m, v3(x, 0.0, -1.1));
        // A notebook lies open, or a cable tester stands ready.
        for side in [-1.0f32, 1.0] {
            m.block(v3(x + side * 0.075, 0.775, -0.6), v3(0.145, 0.014, 0.2), flat(255, 252, 244));
        }
        m.block(v3(x, 0.77, -0.6), v3(0.32, 0.008, 0.22), [CRIMSON, BLUE][i]);
    }
    if lab {
        // Two cabinets full of switches, and light along the wall.
        for (i, x) in [-0.92f32, 2.42].into_iter().enumerate() {
            models::rack(m, v3(x, 0.0, -1.7), 0.0, 1.15, i, true);
        }
        m.block(v3(0.85, 2.98, -1.62), v3(2.3, 0.04, 0.1), GLOW);
        for (i, y) in [0.8f32, 0.86, 0.92].into_iter().enumerate() {
            let paint = [YELLOW, BLUE, CRIMSON][i];
            m.block(v3(1.55, y - 0.005, -0.62), v3(0.24, 0.055, 0.16), paint);
        }
        return;
    }
    // Tall windows, lit from the evening outside, and books to borrow.
    for x in [-1.05f32, 2.62] {
        m.block(v3(x, 1.75, -1.75), v3(0.8, 2.1, 0.06), flat(96, 52, 70));
        for (dx, dy) in [(-0.18f32, -0.5f32), (0.18, -0.5), (-0.18, 0.5), (0.18, 0.5)] {
            m.block(v3(x + dx, 1.75 + dy, -1.71), v3(0.32, 0.92, 0.03), GLOW);
        }
        m.block(v3(x, 0.66, -1.68), v3(0.9, 0.05, 0.2), wood);
    }
    let books = [CRIMSON, YELLOW, GREEN, CREAM, PINK, BLUE];
    for (k, w) in [0.3f32, 0.27, 0.29, 0.24].into_iter().enumerate() {
        m.block(v3(1.56, 0.795 + k as f32 * 0.052, -0.6), v3(w, 0.048, 0.2), books[(k * 5) % 6]);
    }
}

/// A ring that lies flat.
fn lying(m: &mut Mesh, at: Vec3, radius: f32, thick: f32, paint: Paint) {
    let mut hoop = Mesh::new();
    hoop.hoop(v3(0.0, 0.0, 0.0), radius, thick, 24, paint);
    m.add(&hoop, at, 0.0, PI / 2.0, 1.0);
}

/// Where the sick plant stands.
pub const PLANT: Vec3 = v3(0.75, 0.0, 0.0);

fn pot(m: &mut Mesh, at: Vec3, size: f32, paint: Paint) {
    let p = |y: f32| at.add(v3(0.0, y * size, 0.0));
    let ring = |y: f32, r: f32| (p(y), r * size);
    m.tube(
        &[
            ring(0.0, 0.0),
            ring(0.0, 0.2),
            ring(0.36, 0.28),
            ring(0.36, 0.31),
            ring(0.46, 0.31),
            ring(0.46, 0.25),
            ring(0.4, 0.25),
        ],
        20,
        paint,
    );
    m.ball(p(0.4), v3(0.25, 0.04, 0.25).scale(size), 9, flat(70, 40, 34));
}

fn garden(m: &mut Mesh) {
    let clay = flat(206, 96, 58);
    pot(m, PLANT, 1.0, clay);
    m.tube(
        &[
            (PLANT.add(v3(0.0, 0.4, 0.0)), 0.035),
            (PLANT.add(v3(0.03, 0.8, 0.0)), 0.028),
            (PLANT.add(v3(0.0, 1.05, -0.02)), 0.016),
        ],
        7,
        LEAF,
    );
    // The glass house around her: arches, a ridge, and a warm string of lamps.
    let frame = gloss(196, 236, 214);
    let arch = |z: f32| -> Vec<(Vec3, f32)> {
        (0..=20)
            .map(|i| {
                let (s, c) = (i as f32 / 20.0 * PI).sin_cos();
                (v3(0.3 + c * 2.2, 1.1 + s * 1.55, z), 0.026)
            })
            .collect()
    };
    for z in [-2.3f32, -1.3] {
        m.tube(&arch(z), 7, frame);
        for x in [-1.9f32, 2.5] {
            m.pipe(v3(x, 0.0, z), v3(x, 1.1, z), 0.026, frame);
        }
    }
    for a in [0.0f32, 0.2, 0.4, 0.6, 0.8, 1.0] {
        let (s, c) = (a * PI).sin_cos();
        m.pipe(v3(0.3 + c * 2.2, 1.1 + s * 1.55, -2.3), v3(0.3 + c * 2.2, 1.1 + s * 1.55, -1.3), 0.016, frame);
    }
    for i in 0..11 {
        let t = i as f32 / 10.0;
        let sag = 0.22 * (t * 3.0 * PI).sin().abs();
        m.ball(v3(-1.6 + t * 3.8, 2.02 - sag, -1.25), v3(0.035, 0.045, 0.035), 6, GLOW);
    }
    // The bench at the back, full of seedlings.
    m.block(v3(0.3, 0.68, -1.75), v3(3.6, 0.05, 0.6), flat(176, 122, 78));
    for x in [-1.35f32, 0.3, 1.95] {
        m.block(v3(x, 0.33, -1.75), v3(0.07, 0.66, 0.5), BARK);
    }
    for i in 0..9 {
        let at = v3(-1.3 + i as f32 * 0.4, 0.7, -1.72 + (i % 2) as f32 * 0.12);
        pot(m, at, 0.34, [clay, CREAM, flat(64, 150, 140)][i % 3]);
        for k in 0..7 {
            let a = k as f32 * 0.9 + i as f32;
            models::leaf(m, at.add(v3(0.0, 0.14, 0.0)), a, 1.0 + (k % 3) as f32 * 0.3, 0.3, 0.06, [LEAF, MOSS][k % 2]);
        }
        if i % 2 == 0 {
            m.ball(at.add(v3(0.02, 0.36, 0.03)), v3(0.05, 0.05, 0.05), 6, [PINK, YELLOW, CRIMSON][i % 3]);
        }
    }
    // Two larger plants and a watering can close the picture.
    for (x, z, s) in [(-1.35f32, -0.75, 0.8), (1.85, -0.7, 0.95)] {
        let at = v3(x, 0.0, z);
        pot(m, at, s, CREAM);
        for k in 0..11 {
            let a = k as f32 * 2.4;
            models::leaf(
                m,
                at.add(v3(0.0, 0.42 * s, 0.0)),
                a,
                1.1 + (k % 4) as f32 * 0.28,
                0.85 * s,
                0.13,
                [LEAF, MOSS][k % 2],
            );
        }
    }
    let can = v3(1.5, 0.0, 0.35);
    m.tube(
        &[(can, 0.0), (can, 0.13), (can.add(v3(0.0, 0.25, 0.0)), 0.115), (can.add(v3(0.0, 0.25, 0.0)), 0.0)],
        16,
        BLUE,
    );
    m.pipe(can.add(v3(0.1, 0.08, 0.0)), can.add(v3(0.34, 0.3, 0.0)), 0.02, BLUE);
    m.ball(can.add(v3(0.35, 0.31, 0.0)), v3(0.045, 0.045, 0.045), 6, STEEL);
    let mut grip = Mesh::new();
    grip.hoop(v3(0.0, 0.0, 0.0), 0.1, 0.013, 16, BLUE);
    m.add(&grip, can.add(v3(-0.13, 0.17, 0.0)), 0.0, 0.0, 1.0);
}

/// The middle of the table, and where the three supervisors sit.
pub const DESK: Vec3 = v3(0.5, 0.74, -0.3);
pub const SEATS: [f32; 3] = [-0.2, 0.5, 1.2];
/// Middle of the screen on the wall, and of the drum.
pub const WALL: Vec3 = v3(0.78, 1.95, -1.5);
pub const DRUM: Vec3 = v3(-0.42, 2.0, -0.75);
/// Room for so many groups each.
pub const ROOM: [usize; 3] = [3, 2, 3];

/// The place for a group in front of a supervisor.
pub fn slot(seat: usize, n: usize) -> Vec3 {
    let first = -0.09 * (ROOM[seat] as f32 - 1.0);
    v3(SEATS[seat] + first + n as f32 * 0.18, DESK.y + 0.045, -0.13)
}

fn hall(m: &mut Mesh) {
    let wood = flat(214, 146, 92);
    m.block(DESK, v3(2.3, 0.05, 0.62), wood);
    m.block(v3(0.5, 0.4, -0.05), v3(2.2, 0.66, 0.03), flat(150, 92, 62));
    for x in [-0.6f32, 1.6] {
        m.block(v3(x, 0.36, -0.3), v3(0.05, 0.72, 0.56), flat(150, 92, 62));
    }
    for (i, x) in SEATS.into_iter().enumerate() {
        // Name plate, chair, and a cup for each group there is room for.
        m.block(v3(x, 0.52, -0.03), v3(0.42, 0.12, 0.012), AREAS[i]);
        for n in 0..ROOM[i] {
            lying(m, slot(i, n).add(v3(0.0, -0.014, 0.0)), 0.062, 0.011, flat(255, 255, 255));
        }
        chair(m, v3(x, 0.0, -0.95));
    }
    // Shelves full of earlier work, and tall windows between them.
    let books = [CRIMSON, YELLOW, flat(92, 150, 255), CREAM, GREEN, PINK, flat(255, 150, 80)];
    for x in [-1.55f32, 2.35] {
        m.block(v3(x, 1.35, -1.95), v3(1.1, 2.7, 0.05), flat(120, 74, 56));
        for side in [-0.55f32, 0.55] {
            m.block(v3(x + side, 1.35, -1.8), v3(0.05, 2.7, 0.34), wood);
        }
        for row in 0..6 {
            let y = 0.06 + row as f32 * 0.52;
            m.block(v3(x, y, -1.8), v3(1.1, 0.04, 0.34), wood);
            if row == 5 {
                break;
            }
            let mut left = -0.5;
            let mut k = row * 5 + (x > 0.0) as usize * 3;
            while left < 0.42 {
                let (w, h) = (0.045 + (k * 7 % 4) as f32 * 0.013, 0.28 + (k * 5 % 5) as f32 * 0.03);
                m.block(
                    v3(x + left + w / 2.0, y + 0.02 + h / 2.0, -1.78),
                    v3(w * 0.92, h, 0.24),
                    books[k % books.len()],
                );
                left += w;
                k += 1 + row % 2;
            }
        }
    }
    m.block(v3(0.45, 2.78, -1.7), v3(2.9, 0.05, 0.12), GLOW);
}

/// The colours of three areas of interest.
pub const AREAS: [Paint; 3] = [flat(255, 206, 70), flat(255, 116, 130), flat(96, 214, 226)];

fn chair(m: &mut Mesh, at: Vec3) {
    m.block(at.add(v3(0.0, 0.46, 0.06)), v3(0.42, 0.05, 0.4), DARK);
    m.block(at.add(v3(0.0, 0.78, -0.16)), v3(0.4, 0.5, 0.05), DARK);
    m.pipe(at.add(v3(0.0, 0.03, 0.06)), at.add(v3(0.0, 0.45, 0.06)), 0.03, STEEL);
    m.block(at.add(v3(0.0, 0.025, 0.06)), v3(0.44, 0.03, 0.44), STEEL);
}

/// The colours of the three suppliers.
pub const SUPPLIERS: [Paint; 3] = [flat(255, 196, 70), flat(255, 118, 104), flat(108, 190, 255)];
pub const COUNTER: f32 = 0.94;
/// Places on the shelves that have run empty, with their supplier.
pub const GAPS: [(Vec3, usize); 5] = [
    (v3(-0.2, 1.365, -1.14), 2),
    (v3(0.7, 1.815, -1.14), 1),
    (v3(0.85, 1.365, -1.14), 1),
    (v3(1.15, 1.815, -1.14), 2),
    (v3(1.3, 0.915, -1.14), 0),
];

fn shop(m: &mut Mesh) {
    let (white, shade) = (flat(236, 248, 242), flat(150, 206, 186));
    m.block(v3(0.5, 1.2, -1.36), v3(2.5, 2.4, 0.05), flat(12, 104, 90));
    for x in [-0.75f32, 0.5, 1.75] {
        m.block(v3(x, 1.2, -1.2), v3(0.05, 2.4, 0.32), white);
    }
    for row in 0..5 {
        let y = 0.36 + row as f32 * 0.45;
        m.block(v3(0.5, y, -1.2), v3(2.5, 0.035, 0.32), white);
        m.block(v3(0.5, y, -1.036), v3(2.5, 0.05, 0.01), shade);
        if row == 4 {
            break;
        }
        for i in 0..16 {
            let at = v3(-0.65 + i as f32 * 0.15, y + 0.105, -1.14);
            let near_post = (at.x - 0.5).abs() < 0.07;
            let empty = GAPS.iter().any(|(g, _)| v3(g.x - at.x, g.y - at.y, 0.0).size() < 0.09);
            if near_post || empty {
                continue;
            }
            // Goods of one supplier stand together.
            let supplier = (i / 5 + row) % 3;
            let tall = 0.15 + ((i * 5 + row * 3) % 3) as f32 * 0.03;
            let body = [SUPPLIERS[supplier], flat(250, 252, 250)][(i + row) % 2];
            let band = [flat(250, 252, 250), SUPPLIERS[supplier]][(i + row) % 2];
            m.block(v3(at.x, y + 0.018 + tall / 2.0, at.z), v3(0.125, tall, 0.12), body);
            m.block(v3(at.x, y + 0.018 + tall * 0.6, at.z + 0.0615), v3(0.125, tall * 0.28, 0.003), band);
        }
    }
    // The counter, and the green cross every pharmacy has.
    m.block(v3(0.5, COUNTER / 2.0 - 0.02, -0.12), v3(2.0, COUNTER - 0.04, 0.5), flat(24, 140, 118));
    m.block(v3(0.5, COUNTER - 0.02, -0.12), v3(2.1, 0.04, 0.6), white);
    for i in 0..9 {
        m.block(v3(-0.3 + i as f32 * 0.2, 0.44, 0.135), v3(0.02, 0.78, 0.012), flat(12, 104, 90));
    }
    let cross = v3(0.5, 2.72, -1.2);
    for size in [v3(0.5, 0.17, 0.06), v3(0.17, 0.5, 0.06)] {
        m.block(cross, size, lamp(96, 255, 170));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_prop_is_solid_and_affordable() {
        for (i, kind) in PROPS.into_iter().enumerate() {
            let m = prop(kind);
            assert!(m.len() > 0 && m.len() % 3 == 0 && m.len() < 40_000, "{kind:?}: {}", m.len());
            assert!(m.triangles().all(|(t, _)| t.iter().all(|p| p.size().is_finite())), "{kind:?}");
            assert!(PROPS[..i].iter().all(|p| *p != kind));
        }
    }

    #[test]
    fn a_ball_fits_in_every_slot() {
        let all: Vec<Vec3> = (0..3).flat_map(|s| (0..ROOM[s]).map(move |n| slot(s, n))).collect();
        for (i, a) in all.iter().enumerate() {
            assert!((a.x - DESK.x).abs() < 1.15, "off the table");
            assert!(all[i + 1..].iter().all(|b| b.sub(*a).size() > 0.15), "too close");
        }
    }
}
