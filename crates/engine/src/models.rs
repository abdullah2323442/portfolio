//! Everything that stands beside the road, and the rickshaw that drives on it.
//! One unit is about a metre. Forward is -z, up is y.

use crate::math::{v3, Vec3};
use crate::mesh::{flat, gloss, lamp, Mesh, Paint, TINTED};
use std::f32::consts::{PI, TAU};

pub const GREEN: Paint = gloss(0, 150, 96);
const DEEP: Paint = gloss(0, 88, 66);
pub const CRIMSON: Paint = gloss(214, 30, 66);
pub const YELLOW: Paint = flat(255, 200, 40);
pub const PINK: Paint = flat(255, 104, 150);
pub const CREAM: Paint = flat(255, 240, 220);
pub const DARK: Paint = gloss(34, 20, 34);
pub const STEEL: Paint = gloss(170, 178, 196);
pub const BLUE: Paint = gloss(36, 74, 214);
pub const LEAF: Paint = flat(46, 140, 62);
pub const MOSS: Paint = flat(24, 98, 58);
pub const INKY: Paint = gloss(30, 34, 104);
pub const MAGENTA: Paint = gloss(226, 24, 104);
pub const BARK: Paint = flat(116, 74, 54);
pub const GLOW: Paint = lamp(255, 224, 150);

/// A rounded box outline at depth `z`.
fn ring(z: f32, half: f32, low: f32, high: f32, round: f32) -> Vec<Vec3> {
    let round = round.min(half).min((high - low) / 2.0);
    let corners = [
        (half - round, high - round),
        (round - half, high - round),
        (round - half, low + round),
        (half - round, low + round),
    ];
    let mut points = Vec::with_capacity(16);
    for (i, (x, y)) in corners.into_iter().enumerate() {
        for j in 0..4 {
            let (s, c) = ((i as f32 + j as f32 / 3.0) * PI / 2.0).sin_cos();
            points.push(v3(x + c * round, y + s * round, z));
        }
    }
    points
}

/// Petals around a point on a wall that faces along x, as rickshaw painters do.
fn painted_flower(m: &mut Mesh, at: Vec3, side: f32, size: f32) {
    let point = |r: f32, a: f32, lift: f32| at.add(v3(side * lift, r * a.sin(), r * a.cos()));
    for (radius, count, paint, lift) in [(1.0, 8, PINK, 0.012), (0.68, 8, CREAM, 0.02), (0.36, 6, YELLOW, 0.028)] {
        for i in 0..count {
            let a = i as f32 / count as f32 * TAU;
            let (r, w) = (radius * size, 0.42);
            let (tip, left, right) = (point(r, a, lift), point(r * 0.66, a - w, lift), point(r * 0.66, a + w, lift));
            m.quad(point(0.0, 0.0, lift), left, tip, right, paint);
        }
    }
}

/// Turns around z, inside a PC.
pub fn fan() -> Mesh {
    let mut m = Mesh::new();
    for i in 0..7 {
        let (s, c) = (i as f32 / 7.0 * TAU).sin_cos();
        let (s2, c2) = (i as f32 / 7.0 * TAU + 0.62).sin_cos();
        m.quad(
            v3(c * 0.012, s * 0.012, 0.0),
            v3(c * 0.054, s * 0.054, 0.008),
            v3(c2 * 0.054, s2 * 0.054, -0.005),
            v3(c2 * 0.012, s2 * 0.012, 0.0),
            flat(210, 222, 240),
        );
    }
    m.ball(v3(0.0, 0.0, 0.0), v3(0.016, 0.016, 0.012), 6, DARK);
    m
}

pub fn puff() -> Mesh {
    let mut m = Mesh::new();
    m.ball(v3(0.0, 0.0, 0.0), v3(0.32, 0.28, 0.3), 7, flat(122, 92, 122));
    m
}

pub fn spark() -> Mesh {
    let mut m = Mesh::new();
    m.ball(v3(0.0, 0.0, 0.0), v3(0.045, 0.045, 0.045), 4, lamp(255, 240, 150));
    m
}

/// The flowers that open when it runs again.
pub fn bouquet() -> Mesh {
    let mut m = Mesh::new();
    for i in 0..34 {
        let t = i as f32 * 2.4;
        let (kind, tint) = [
            (Plant::Daisy, PINK),
            (Plant::Marigold, flat(255, 140, 24)),
            (Plant::Hibiscus, CRIMSON),
            (Plant::Daisy, CREAM),
            (Plant::Marigold, YELLOW),
        ][i % 5];
        let mut flower = plant(kind);
        flower.dye(tint);
        // Around the workshop, low where they stand before it.
        let along = (i as f32 * 0.618).fract();
        let (at, size) = match i % 3 {
            0 => (v3(-3.05 - 0.5 * t.sin().abs(), 0.0, -1.6 + along * 3.4), 1.1),
            1 => (v3(3.15 + 0.5 * t.sin().abs(), 0.0, -1.6 + along * 3.4), 1.1),
            _ => (v3(-2.8 + along * 5.8, 0.0, 2.05 + 0.2 * t.sin()), 0.5),
        };
        m.add(&flower, at, t, 0.0, size * (1.0 + 0.4 * t.cos().abs()));
    }
    m
}

/// The green three-wheeler of Chattogram's streets, without its wheels.
pub fn rickshaw() -> Mesh {
    let mut m = Mesh::new();
    let r = |z, half, low, high| ring(z, half, low, high, 0.12);
    m.hull(
        &[
            r(-1.32, 0.16, 0.5, 0.78),
            r(-1.27, 0.28, 0.4, 0.92),
            r(-1.05, 0.4, 0.34, 1.02),
            r(-0.8, 0.52, 0.3, 1.06),
            r(-0.62, 0.58, 0.28, 1.04),
        ],
        GREEN,
    );
    m.hull(&[r(-0.64, 0.6, 0.28, 0.56), r(0.34, 0.64, 0.28, 0.56)], DEEP);
    m.hull(&[r(0.3, 0.65, 0.28, 0.98), r(1.18, 0.65, 0.3, 0.98), r(1.3, 0.58, 0.36, 0.92)], GREEN);

    // The canopy: an arch over the cab, curving down behind the seat.
    let arch = |z: f32, half: f32, base: f32, top: f32| -> Vec<Vec3> {
        (0..=14)
            .map(|i| {
                let a = i as f32 / 14.0 * PI;
                let (s, c) = a.sin_cos();
                v3(c.signum() * c.abs().powf(0.45) * half, base + s.max(0.0).powf(0.6) * (top - base), z)
            })
            .collect()
    };
    m.sheet(
        &[
            arch(-0.92, 0.55, 1.62, 1.8),
            arch(-0.6, 0.64, 1.6, 1.9),
            arch(0.2, 0.68, 1.6, 1.94),
            arch(1.12, 0.68, 1.6, 1.9),
            arch(1.3, 0.62, 1.58, 1.8),
        ],
        false,
        CRIMSON,
    );
    m.sheet(&[arch(1.3, 0.62, 1.58, 1.8), arch(1.34, 0.62, 0.95, 1.6)], false, CRIMSON);
    m.quad(v3(-0.62, 0.95, 1.32), v3(0.62, 0.95, 1.32), v3(0.62, 1.6, 1.3), v3(-0.62, 1.6, 1.3), CRIMSON);
    // Fringe, in the colours of a rickshaw hood.
    for i in 0..22 {
        let z = -0.9 + i as f32 * 0.1;
        let paint = [YELLOW, CREAM, PINK][i % 3];
        for x in [-0.685f32, 0.685] {
            let x = if z < -0.6 { x * (0.82 + (z + 0.9) * 0.6) } else { x };
            m.tri(v3(x, 1.62, z), v3(x, 1.62, z + 0.1), v3(x, 1.48, z + 0.05), paint);
        }
    }
    for i in 0..11 {
        let x = -0.55 + i as f32 * 0.1;
        m.tri(v3(x, 1.63, -0.925), v3(x + 0.1, 1.63, -0.925), v3(x + 0.05, 1.5, -0.93), [YELLOW, CREAM, PINK][i % 3]);
    }

    for x in [-1.0f32, 1.0] {
        m.tube(&[(v3(x * 0.46, 1.0, -0.98), 0.028), (v3(x * 0.54, 1.62, -0.82), 0.028)], 6, DARK);
        m.tube(&[(v3(x * 0.63, 0.95, 0.36), 0.026), (v3(x * 0.64, 1.62, 0.36), 0.026)], 6, DARK);
        m.pipe(v3(x * 0.62, 0.95, 1.22), v3(x * 0.62, 1.62, 1.22), 0.026, DARK);
        // Trim, painted flowers and a lamp on each side.
        m.block(v3(x * 0.655, 0.93, 0.74), v3(0.02, 0.035, 0.86), YELLOW);
        m.block(v3(x * 0.655, 0.38, 0.74), v3(0.02, 0.035, 0.86), YELLOW);
        m.block(v3(x * 0.625, 0.42, -0.15), v3(0.02, 0.03, 0.9), YELLOW);
        painted_flower(&mut m, v3(x * 0.655, 0.66, 0.74), x, 0.22);
        painted_flower(&mut m, v3(x * 0.655, 0.62, 0.42), x, 0.1);
        painted_flower(&mut m, v3(x * 0.655, 0.62, 1.06), x, 0.1);
        m.ball(v3(x * 0.33, 0.74, -1.2), v3(0.055, 0.055, 0.05), 6, lamp(255, 150, 40));
        m.block(v3(x * 0.46, 0.7, 1.31), v3(0.12, 0.16, 0.04), lamp(255, 60, 50));
    }
    m.pipe(v3(-0.5, 1.02, -0.97), v3(0.5, 1.02, -0.97), 0.026, DARK);
    m.block(v3(0.0, 0.5, 1.33), v3(0.44, 0.13, 0.02), YELLOW);
    m.pipe(v3(-0.56, 0.3, 1.36), v3(0.56, 0.3, 1.36), 0.03, STEEL);

    // Face: one round headlight, a grille and a mudguard.
    m.tube(&[(v3(0.0, 0.8, -1.24), 0.15), (v3(0.0, 0.8, -1.4), 0.14)], 14, STEEL);
    m.ball(v3(0.0, 0.8, -1.39), v3(0.125, 0.125, 0.05), 8, lamp(255, 246, 210));
    for i in 0..3 {
        m.block(v3(0.0, 0.62 - i as f32 * 0.055, -1.33), v3(0.26, 0.022, 0.03), YELLOW);
    }
    let guard: Vec<Vec<Vec3>> = (0..=8)
        .map(|i| {
            let (s, c) = ((0.12 + i as f32 / 8.0 * 0.76) * PI).sin_cos();
            [-0.1f32, 0.0, 0.1].map(|x| v3(x, 0.22 + s * (0.31 - x.abs() * 0.2), -1.02 - c * 0.31)).to_vec()
        })
        .collect();
    m.sheet(&guard, false, YELLOW);

    m.block(v3(0.0, 0.78, 0.62), v3(1.1, 0.18, 0.5), CRIMSON);
    m.block(v3(0.0, 1.02, 0.98), v3(1.16, 0.56, 0.14), PINK);
    m.block(v3(0.0, 0.72, 0.05), v3(0.6, 0.14, 0.34), DARK);

    m.pipe(v3(-0.34, 1.0, -0.6), v3(0.34, 1.0, -0.6), 0.022, DARK);
    m.pipe(v3(0.0, 1.0, -0.6), v3(0.0, 0.7, -0.75), 0.03, DARK);

    // Mirrors, a chrome ring around the lamp and the windscreen's frame.
    m.hoop(v3(0.0, 0.8, -1.405), 0.14, 0.018, 24, STEEL);
    for x in [-1.0f32, 1.0] {
        m.pipe(v3(x * 0.5, 1.08, -0.94), v3(x * 0.72, 1.18, -0.98), 0.012, STEEL);
        m.ball(v3(x * 0.76, 1.2, -0.98), v3(0.062, 0.078, 0.022), 10, STEEL);
    }
    m.pipe(v3(-0.53, 1.6, -0.83), v3(0.53, 1.6, -0.83), 0.022, STEEL);

    // Roof rack.
    for x in [-0.42f32, 0.42] {
        m.pipe(v3(x, 1.99, -0.62), v3(x, 1.99, 1.18), 0.018, STEEL);
        for z in [-0.6f32, 0.0, 0.6, 1.16] {
            m.pipe(v3(x, 1.84, z), v3(x, 1.99, z), 0.014, STEEL);
        }
    }
    for z in [-0.6f32, 0.0, 0.6, 1.16] {
        m.pipe(v3(-0.42, 1.95, z), v3(0.42, 1.95, z), 0.014, STEEL);
    }
    m
}

pub const WHEEL: f32 = 0.23;
/// Where the three wheels turn.
pub const AXLES: [Vec3; 3] = [v3(0.0, WHEEL, -1.02), v3(-0.6, WHEEL, 0.78), v3(0.6, WHEEL, 0.78)];

/// Turns around x.
pub fn wheel() -> Mesh {
    let mut flat_wheel = Mesh::new();
    flat_wheel.hoop(v3(0.0, 0.0, 0.0), 0.17, 0.06, 16, DARK);
    for i in 0..6 {
        let (s, c) = (i as f32 / 6.0 * TAU).sin_cos();
        flat_wheel.pipe(v3(0.0, 0.0, 0.0), v3(c * 0.14, s * 0.14, 0.0), 0.02, YELLOW);
    }
    flat_wheel.ball(v3(0.0, 0.0, 0.0), v3(0.05, 0.05, 0.07), 6, CRIMSON);
    let mut m = Mesh::new();
    m.add(&flat_wheel, v3(0.0, 0.0, 0.0), PI / 2.0, 0.0, 1.0);
    m
}

/// What the road adds to the roof, one item per chapter, back to front.
pub fn cargo(chapter: usize) -> Mesh {
    let mut m = Mesh::new();
    let mut book = |y: f32, yaw: f32, size: Vec3, cover: Paint| {
        let mut b = Mesh::new();
        b.block(v3(0.0, 0.0, 0.0), size, cover);
        b.block(v3(0.02, 0.0, 0.0), v3(size.x, size.y * 0.66, size.z * 0.94), CREAM);
        m.add(&b, v3(0.0, y, 0.0), yaw, 0.0, 1.0);
    };
    match chapter {
        // First-year textbooks.
        0 => {
            book(0.05, 0.1, v3(0.5, 0.09, 0.36), BLUE);
            book(0.14, -0.15, v3(0.46, 0.08, 0.34), YELLOW);
            book(0.22, 0.3, v3(0.42, 0.08, 0.3), GREEN);
        }
        // Ink, and a pen to write with.
        1 => {
            m.tube(
                &[
                    (v3(0.0, 0.0, 0.0), 0.15),
                    (v3(0.0, 0.19, 0.0), 0.15),
                    (v3(0.0, 0.24, 0.0), 0.08),
                    (v3(0.0, 0.3, 0.0), 0.08),
                    (v3(0.0, 0.3, 0.0), 0.0),
                ],
                12,
                INKY,
            );
            m.pipe(v3(0.02, 0.26, 0.0), v3(0.2, 0.62, 0.05), 0.022, MAGENTA);
        }
        // A plant that needs a diagnosis.
        2 => {
            m.tube(&[(v3(0.0, 0.0, 0.0), 0.1), (v3(0.0, 0.2, 0.0), 0.14)], 10, flat(224, 104, 60));
            m.ball(v3(0.0, 0.2, 0.0), v3(0.13, 0.03, 0.13), 6, BARK);
            for i in 0..7 {
                let a = i as f32 / 7.0 * TAU;
                leaf(
                    &mut m,
                    v3(0.0, 0.18, 0.0),
                    a,
                    0.55 + (i % 3) as f32 * 0.25,
                    0.42,
                    0.09,
                    if i == 2 { YELLOW } else { LEAF },
                );
            }
        }
        // The bound thesis, with a cap on it.
        3 => {
            book(0.09, -0.12, v3(0.52, 0.17, 0.38), CRIMSON);
            m.tube(&[(v3(0.0, 0.17, 0.0), 0.12), (v3(0.0, 0.27, 0.0), 0.12)], 10, DARK);
            let mut top = Mesh::new();
            top.block(v3(0.0, 0.0, 0.0), v3(0.36, 0.02, 0.36), DARK);
            m.add(&top, v3(0.0, 0.28, 0.0), 0.7, 0.0, 1.0);
            m.tube(
                &[(v3(0.0, 0.3, 0.0), 0.008), (v3(0.19, 0.29, 0.03), 0.008), (v3(0.2, 0.16, 0.03), 0.02)],
                5,
                YELLOW,
            );
        }
        // A help desk laptop.
        4 => {
            m.block(v3(0.0, 0.03, 0.02), v3(0.44, 0.03, 0.3), STEEL);
            let mut lid = Mesh::new();
            lid.block(v3(0.0, 0.15, 0.0), v3(0.44, 0.3, 0.02), DARK);
            for z in [-0.012f32, 0.012] {
                lid.block(v3(0.0, 0.15, z), v3(0.4, 0.26, 0.004), lamp(120, 220, 255));
            }
            m.add(&lid, v3(0.0, 0.04, 0.16), 0.0, 0.25, 1.0);
        }
        // A box of medicine.
        5 => {
            m.block(v3(0.0, 0.13, 0.0), v3(0.42, 0.26, 0.3), CREAM);
            m.block(v3(0.0, 0.05, 0.0), v3(0.425, 0.05, 0.305), GREEN);
            for z in [-0.152f32, 0.152] {
                for size in [v3(0.13, 0.045, 0.008), v3(0.045, 0.13, 0.008)] {
                    m.block(v3(0.0, 0.17, z), size, GREEN);
                }
            }
        }
        // A coil of cable for practice.
        6 => {
            for i in 0..4 {
                let mut coil = Mesh::new();
                coil.hoop(v3(0.0, 0.0, 0.0), 0.2, 0.035, 26, if i % 2 == 0 { YELLOW } else { flat(255, 176, 30) });
                m.add(&coil, v3(0.0, 0.04 + i as f32 * 0.055, 0.0), 0.0, PI / 2.0, 1.0);
            }
            m.block(v3(0.0, 0.13, 0.2), v3(0.07, 0.25, 0.09), DARK);
        }
        // A switch with an antenna.
        7 => {
            m.block(v3(0.0, 0.08, 0.0), v3(0.62, 0.15, 0.3), BLUE);
            for i in 0..7 {
                let paint = [lamp(120, 255, 160), lamp(255, 210, 80)][i % 2];
                for z in [-0.155f32, 0.155] {
                    m.block(v3(-0.24 + i as f32 * 0.08, 0.08, z), v3(0.045, 0.045, 0.01), paint);
                }
            }
            for x in [-0.24f32, 0.24] {
                m.pipe(v3(x, 0.15, 0.0), v3(x * 1.3, 0.5, 0.0), 0.014, DARK);
                m.ball(v3(x * 1.3, 0.51, 0.0), v3(0.035, 0.035, 0.035), 5, lamp(255, 90, 90));
            }
        }
        // A parcel from the market.
        _ => {
            m.block(v3(0.0, 0.14, 0.0), v3(0.36, 0.28, 0.32), flat(214, 160, 100));
            m.block(v3(0.0, 0.14, 0.0), v3(0.07, 0.285, 0.325), CRIMSON);
            m.block(v3(0.0, 0.14, 0.0), v3(0.365, 0.285, 0.06), CRIMSON);
        }
    }
    m
}

/// A curved leaf or petal that starts at `at` and leans outwards.
pub fn leaf(m: &mut Mesh, at: Vec3, turn: f32, rise: f32, long: f32, wide: f32, paint: Paint) {
    let (s, c) = turn.sin_cos();
    let row = |t: f32, w: f32| {
        let out = long * t * (0.35 + 0.65 * (1.0 - rise * 0.5));
        let up = long * (rise * t - 0.55 * t * t);
        let middle = at.add(v3(c * out, up, s * out));
        let side = v3(-s, 0.0, c).scale(wide * w);
        vec![
            middle.add(side).add(v3(0.0, wide * w * 0.35, 0.0)),
            middle,
            middle.sub(side).add(v3(0.0, wide * w * 0.35, 0.0)),
        ]
    };
    m.sheet(&[row(0.0, 0.25), row(0.4, 1.0), row(0.75, 0.75), row(1.0, 0.0)], false, paint);
}

fn stem(m: &mut Mesh, height: f32) {
    m.tube(&[(v3(0.0, 0.0, 0.0), 0.014), (v3(0.02, height * 0.5, 0.0), 0.012), (v3(0.0, height, 0.0), 0.011)], 3, LEAF);
    for (y, turn) in [(0.25, 0.6), (0.42, 3.4)] {
        leaf(m, v3(0.01, height * y, 0.0), turn, 0.9, 0.2, 0.045, LEAF);
    }
}

/// A flat diamond petal: cheap, because there are thousands.
fn petal(m: &mut Mesh, at: Vec3, turn: f32, rise: f32, long: f32, wide: f32, paint: Paint) {
    let (s, c) = turn.sin_cos();
    let (sr, cr) = rise.sin_cos();
    let along = v3(c * cr, sr, s * cr);
    let side = v3(-s, 0.0, c).scale(wide);
    let belly = at.add(along.scale(long * 0.6)).add(v3(0.0, -0.1 * long, 0.0));
    m.quad(at, belly.add(side), at.add(along.scale(long)), belly.sub(side), paint);
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Plant {
    Marigold,
    Daisy,
    Hibiscus,
    Kash,
    Grass,
    Flame,
    Palm,
    Lily,
    Cloud,
    Hill,
    Firefly,
}

pub const PLANTS: [Plant; 11] = [
    Plant::Marigold,
    Plant::Daisy,
    Plant::Hibiscus,
    Plant::Kash,
    Plant::Grass,
    Plant::Flame,
    Plant::Palm,
    Plant::Lily,
    Plant::Cloud,
    Plant::Hill,
    Plant::Firefly,
];

pub fn plant(kind: Plant) -> Mesh {
    let mut m = Mesh::new();
    match kind {
        // Gada: the orange garland flower.
        Plant::Marigold => {
            stem(&mut m, 0.42);
            for (count, rise, long) in [(9, 0.05, 0.17), (8, 0.55, 0.15), (5, 1.1, 0.12)] {
                for i in 0..count {
                    petal(
                        &mut m,
                        v3(0.0, 0.42, 0.0),
                        (i as f32 + rise) / count as f32 * TAU,
                        rise,
                        long,
                        0.055,
                        TINTED,
                    );
                }
            }
        }
        Plant::Daisy => {
            stem(&mut m, 0.56);
            for i in 0..11 {
                petal(&mut m, v3(0.0, 0.56, 0.0), i as f32 / 11.0 * TAU, 0.22, 0.21, 0.045, TINTED);
            }
            m.bowl(v3(0.0, 0.56, 0.0), v3(0.07, 0.06, 0.07), 0.0, 0.5, 4, YELLOW);
        }
        // Joba, with its long stamen.
        Plant::Hibiscus => {
            stem(&mut m, 0.5);
            for i in 0..5 {
                leaf(&mut m, v3(0.0, 0.5, 0.0), i as f32 / 5.0 * TAU, 0.95, 0.24, 0.1, TINTED);
            }
            m.tube(&[(v3(0.0, 0.5, 0.0), 0.012), (v3(0.04, 0.72, 0.0), 0.018)], 4, YELLOW);
        }
        // Kashful: the white plumes of autumn riverbanks.
        Plant::Kash => {
            for (turn, height) in [(0.4, 1.35), (2.5, 1.1), (4.6, 1.55)] {
                let (s, c) = f32::sin_cos(turn);
                let bend = |t: f32| v3(c * 0.3 * t * t, height * t, s * 0.3 * t * t);
                m.tube(&[(bend(0.0), 0.012), (bend(0.6), 0.01)], 3, LEAF);
                m.tube(&[(bend(0.55), 0.01), (bend(0.7), 0.055), (bend(0.88), 0.045), (bend(1.0), 0.0)], 5, TINTED);
                leaf(&mut m, v3(0.0, 0.0, 0.0), turn + 1.0, 1.5, 0.8, 0.03, LEAF);
            }
        }
        Plant::Grass => {
            for i in 0..6 {
                let a = i as f32 * 1.05;
                petal(&mut m, v3(0.0, 0.0, 0.0), a, 1.15, 0.3 + (i % 3) as f32 * 0.07, 0.025, TINTED);
            }
        }
        // Krishnachura: a wide red crown over a forked trunk.
        Plant::Flame => {
            m.tube(&[(v3(0.0, 0.0, 0.0), 0.24), (v3(0.1, 1.1, 0.0), 0.16), (v3(0.0, 2.1, 0.1), 0.14)], 7, BARK);
            let crowns = [
                (1.5, 3.0, 0.3),
                (-1.4, 3.2, -0.3),
                (0.2, 3.7, 0.9),
                (0.1, 3.5, -1.2),
                (0.0, 4.1, 0.0),
                (1.0, 3.8, -0.8),
                (-0.9, 3.7, 1.0),
            ];
            for (i, (x, y, z)) in crowns.into_iter().enumerate() {
                m.tube(&[(v3(0.0, 1.9, 0.1), 0.1), (v3(x * 0.6, y - 0.5, z * 0.6), 0.05)], 5, BARK);
                m.ball(v3(x, y - 0.12, z), v3(1.0, 0.36, 0.95), 6, MOSS);
                m.ball(v3(x, y + 0.06, z), v3(1.02 - i as f32 * 0.03, 0.42, 1.0), 7, TINTED);
            }
        }
        Plant::Palm => {
            let bend = |t: f32| v3(0.9 * t * t, 5.4 * t, 0.0);
            let path: Vec<_> = (0..7).map(|i| (bend(i as f32 / 6.0), 0.17 - i as f32 * 0.012)).collect();
            m.tube(&path, 7, BARK);
            let top = bend(1.0);
            for i in 0..11 {
                leaf(
                    &mut m,
                    top,
                    i as f32 / 11.0 * TAU,
                    if i % 2 == 0 { 0.75 } else { 0.35 },
                    2.5,
                    0.26,
                    if i % 2 == 0 { LEAF } else { MOSS },
                );
            }
            for i in 0..4 {
                let (s, c) = (i as f32 * 1.6).sin_cos();
                m.ball(top.add(v3(c * 0.17, -0.18, s * 0.17)), v3(0.13, 0.15, 0.13), 5, flat(196, 150, 60));
            }
        }
        // Shapla, the national flower, on its pads.
        Plant::Lily => {
            for (x, z, r) in [(0.0, 0.0, 0.42), (0.6, 0.35, 0.3), (-0.45, 0.5, 0.34)] {
                for i in 0..11 {
                    let at = |i: i32| {
                        let (s, c) = (i as f32 / 12.0 * TAU + x).sin_cos();
                        v3(x + c * r, 0.05, z + s * r)
                    };
                    m.tri(v3(x, 0.03, z), at(i), at(i + 1), LEAF);
                }
            }
            for (count, rise, long) in [(9, 0.35, 0.3), (8, 0.8, 0.27), (5, 1.2, 0.22)] {
                for i in 0..count {
                    petal(&mut m, v3(0.0, 0.08, 0.0), (i as f32 + rise) / count as f32 * TAU, rise, long, 0.06, TINTED);
                }
            }
            m.ball(v3(0.0, 0.15, 0.0), v3(0.05, 0.06, 0.05), 4, YELLOW);
        }
        Plant::Cloud => {
            for (x, y, r) in [(0.0, 0.0, 2.2), (2.3, -0.3, 1.6), (-2.4, -0.35, 1.5), (0.9, 0.9, 1.6), (4.0, -0.6, 0.9)]
            {
                m.ball(v3(x, y, 0.0), v3(r, r * 0.55, r * 0.7), 8, TINTED);
            }
        }
        Plant::Hill => m.bowl(v3(0.0, -0.06, 0.0), v3(1.25, 0.36, 1.1), 0.0, 0.5, 12, TINTED),
        Plant::Firefly => m.ball(v3(0.0, 0.0, 0.0), v3(0.03, 0.03, 0.03), 5, lamp(255, 220, 110)),
    }
    m
}

/// A village house with a tin roof.
/// Lines of code on a dark screen that faces +z, in a frame.
fn screen(m: &mut Mesh, at: Vec3, w: f32, h: f32, seed: usize) {
    m.block(at, v3(w, h, 0.035), DARK);
    m.block(at.add(v3(0.0, 0.0, 0.014)), v3(w * 0.94, h * 0.9, 0.014), lamp(20, 32, 74));
    let inks = [lamp(120, 230, 255), lamp(255, 214, 90), lamp(130, 255, 170), lamp(255, 130, 170), lamp(240, 240, 255)];
    for i in 0..7 {
        let k = i * 5 + seed * 7;
        let (indent, long) = ((k % 3) as f32 * 0.07, 0.24 + (k * 3 % 7) as f32 * 0.07);
        let y = at.y + h * (0.33 - i as f32 * 0.11);
        let x = at.x - w * 0.42 + w * (indent + long / 2.0);
        m.block(v3(x, y, at.z + 0.024), v3(w * long, h * 0.045, 0.004), inks[k % inks.len()]);
    }
}

/// A PC with a window in its side and two lit fans.
fn tower(m: &mut Mesh, at: Vec3, yaw: f32) {
    let mut t = Mesh::new();
    t.block(v3(0.0, 0.24, 0.0), v3(0.22, 0.46, 0.46), DARK);
    t.block(v3(0.112, 0.24, 0.0), v3(0.006, 0.38, 0.38), lamp(60, 40, 120));
    for (y, glow) in [(0.34, lamp(90, 230, 255)), (0.15, lamp(255, 90, 170))] {
        t.hoop(v3(0.0, y, 0.234), 0.07, 0.011, 16, glow);
        for i in 0..3 {
            let (s, c) = (i as f32 / 3.0 * PI).sin_cos();
            t.pipe(v3(c * 0.055, y + s * 0.055, 0.234), v3(-c * 0.055, y - s * 0.055, 0.234), 0.006, STEEL);
        }
    }
    m.add(&t, at, yaw, 0.0, 1.0);
}

fn laptop(m: &mut Mesh, at: Vec3, yaw: f32, scale: f32, seed: usize) {
    let mut l = Mesh::new();
    l.block(v3(0.0, 0.012, 0.0), v3(0.38, 0.022, 0.26), STEEL);
    for i in 0..4 {
        l.block(v3(0.0, 0.025, -0.075 + i as f32 * 0.035), v3(0.32, 0.005, 0.024), DARK);
    }
    l.block(v3(0.0, 0.025, 0.09), v3(0.11, 0.004, 0.055), flat(130, 138, 156));
    let mut lid = Mesh::new();
    screen(&mut lid, v3(0.0, 0.13, 0.0), 0.38, 0.25, seed);
    l.add(&lid, v3(0.0, 0.02, -0.13), 0.0, -0.22, 1.0);
    m.add(&l, at, yaw, 0.0, scale);
}

fn keyboard(m: &mut Mesh, at: Vec3) {
    m.block(at, v3(0.44, 0.022, 0.15), CREAM);
    for i in 0..4 {
        m.block(at.add(v3(0.0, 0.014, -0.05 + i as f32 * 0.033)), v3(0.4, 0.008, 0.024), DARK);
    }
    m.ball(at.add(v3(0.33, 0.0, 0.01)), v3(0.032, 0.02, 0.05), 6, DARK);
}

fn printer(m: &mut Mesh, at: Vec3, yaw: f32) {
    let mut p = Mesh::new();
    p.block(v3(0.0, 0.14, 0.0), v3(0.48, 0.24, 0.4), CREAM);
    p.block(v3(0.0, 0.275, -0.02), v3(0.44, 0.04, 0.34), STEEL);
    p.block(v3(0.0, 0.12, 0.2), v3(0.36, 0.05, 0.02), DARK);
    p.block(v3(0.0, 0.1, 0.27), v3(0.28, 0.008, 0.2), flat(255, 255, 255));
    p.block(v3(0.15, 0.22, 0.202), v3(0.1, 0.04, 0.006), lamp(110, 255, 160));
    m.add(&p, at, yaw, 0.0, 1.0);
}

/// A desk with everything a working day needs. Its screens face +z.
fn workstation(m: &mut Mesh, at: Vec3, yaw: f32, scale: f32, seed: usize) {
    let mut d = Mesh::new();
    let top = 0.74;
    d.block(v3(0.0, top - 0.02, 0.0), v3(1.5, 0.045, 0.72), flat(226, 160, 100));
    for x in [-0.7f32, 0.7] {
        for z in [-0.3f32, 0.3] {
            d.pipe(v3(x, 0.0, z), v3(x, top - 0.04, z), 0.022, DARK);
        }
    }
    let mut show = |x: f32, turn: f32, seed: usize| {
        let mut s = Mesh::new();
        screen(&mut s, v3(0.0, 0.33, 0.0), 0.62, 0.38, seed);
        s.pipe(v3(0.0, 0.0, -0.05), v3(0.0, 0.2, -0.03), 0.02, STEEL);
        s.block(v3(0.0, 0.008, -0.03), v3(0.24, 0.016, 0.16), STEEL);
        d.add(&s, v3(x, top, -0.14), turn, 0.0, 1.0);
    };
    if seed % 3 == 2 {
        show(-0.12, 0.0, seed);
    } else {
        show(-0.38, 0.16, seed);
        show(0.3, -0.16, seed + 3);
    }
    keyboard(&mut d, v3(-0.1, top + 0.015, 0.18));
    if seed % 3 == 2 {
        tower(&mut d, v3(0.52, top, -0.02), 0.25);
    } else {
        tower(&mut d, v3(0.48, 0.0, 0.0), 0.2);
    }
    d.tube(&[(v3(0.6, top, 0.2), 0.036), (v3(0.6, top + 0.09, 0.2), 0.04)], 10, [CRIMSON, YELLOW, BLUE][seed % 3]);
    m.add(&d, at, yaw, 0.0, scale);
}

/// A server rack: lit from top to bottom, and never off.
pub fn rack(m: &mut Mesh, at: Vec3, yaw: f32, scale: f32, seed: usize, healthy: bool) {
    let mut r = Mesh::new();
    r.block(v3(0.0, 1.05, 0.0), v3(0.66, 2.1, 0.7), DARK);
    for i in 0..9 {
        let y = 0.2 + i as f32 * 0.21;
        r.block(v3(0.0, y, 0.352), v3(0.56, 0.17, 0.02), if i % 4 == 1 { BLUE } else { flat(64, 58, 84) });
        for j in 0..6 {
            let k = i * 3 + j * 5 + seed;
            let glow = match k % 4 {
                _ if !healthy => [lamp(255, 50, 60), lamp(90, 20, 40)][k % 2],
                2 => lamp(255, 200, 70),
                3 => lamp(90, 210, 255),
                _ => lamp(110, 255, 160),
            };
            r.block(v3(-0.21 + j as f32 * 0.055, y, 0.366), v3(0.03, 0.035, 0.01), glow);
        }
        r.block(v3(0.19, y, 0.366), v3(0.12, 0.09, 0.008), DARK);
    }
    m.add(&r, at, yaw, 0.0, scale);
}

/// An old monitor, as deep as it is wide.
fn tube_screen(m: &mut Mesh, at: Vec3, yaw: f32, seed: usize) {
    let mut c = Mesh::new();
    let case = gloss(232, 216, 190);
    c.block(v3(0.0, 0.25, 0.12), v3(0.48, 0.44, 0.12), case);
    c.block(v3(0.0, 0.25, -0.05), v3(0.36, 0.34, 0.26), case);
    c.block(v3(0.0, 0.015, 0.05), v3(0.3, 0.03, 0.3), case);
    screen(&mut c, v3(0.0, 0.27, 0.17), 0.38, 0.31, seed);
    m.add(&c, at, yaw, 0.0, 1.0);
}

fn house(m: &mut Mesh, at: Vec3, yaw: f32, wall: Paint, roof: Paint) {
    let mut h = Mesh::new();
    h.block(v3(0.0, 0.9, 0.0), v3(3.2, 1.8, 2.2), wall);
    h.block(v3(0.0, 0.7, 1.12), v3(0.6, 1.4, 0.06), DARK);
    for x in [-1.0f32, 1.0] {
        h.block(v3(x, 1.0, 1.12), v3(0.5, 0.5, 0.06), GLOW);
        h.tri(v3(x * 1.6, 1.8, -1.1), v3(x * 1.6, 1.8, 1.1), v3(x * 1.6, 2.7, 0.0), wall);
    }
    for z in [-1.0f32, 1.0] {
        h.quad(v3(-1.9, 1.65, z * 1.4), v3(1.9, 1.65, z * 1.4), v3(1.9, 2.75, 0.0), v3(-1.9, 2.75, 0.0), roof);
    }
    m.add(&h, at, yaw, 0.0, 1.0);
}

/// The place each chapter stops at. Its front faces +z; the road is on that side.
/// A bottle of ink with a drop on its label, and a pen in it. The bottle is
/// about four and a half units tall.
pub fn ink(m: &mut Mesh, at: Vec3, size: f32) {
    let mut b = Mesh::new();
    let up = |y: f32| v3(0.0, y, 0.0);
    b.tube(
        &[(up(0.0), 0.0), (up(0.0), 1.9), (up(0.15), 2.05), (up(2.7), 2.05), (up(3.25), 1.15), (up(3.4), 1.0)],
        28,
        INKY,
    );
    b.tube(
        &[(up(3.4), 1.0), (up(3.4), 1.12), (up(3.75), 1.12), (up(3.75), 0.86), (up(3.5), 0.8), (up(3.5), 0.0)],
        28,
        STEEL,
    );
    // The label follows the glass.
    let rows: Vec<Vec<Vec3>> = [0.55f32, 2.35]
        .into_iter()
        .map(|y| {
            (-8..=8)
                .map(|i| {
                    let (s, c) = (i as f32 / 8.0 * 0.82).sin_cos();
                    v3(s * 2.08, y, c * 2.08)
                })
                .collect()
        })
        .collect();
    b.sheet(&rows, false, CREAM);
    b.ball(v3(0.0, 1.25, 2.08), v3(0.46, 0.46, 0.09), 12, MAGENTA);
    b.tri(v3(-0.41, 1.44, 2.12), v3(0.41, 1.44, 2.12), v3(0.0, 2.12, 2.1), MAGENTA);
    b.ball(v3(-0.16, 1.16, 2.17), v3(0.09, 0.13, 0.03), 6, CREAM);
    // The pen leans on the rim.
    let pen = |t: f32| v3(-0.35 + 2.3 * t, 3.3 + 4.0 * t, 0.1);
    b.tube(&[(pen(0.0), 0.12), (pen(0.12), 0.2), (pen(0.5), 0.25), (pen(0.5), 0.29)], 14, MAGENTA);
    b.tube(&[(pen(0.5), 0.29), (pen(0.54), 0.29)], 14, YELLOW);
    b.tube(&[(pen(0.54), 0.27), (pen(0.95), 0.23), (pen(1.0), 0.1), (pen(1.0), 0.0)], 14, INKY);
    m.add(&b, at, 0.0, 0.0, size);
}

pub fn landmark(chapter: usize) -> Mesh {
    let mut m = Mesh::new();
    match chapter {
        // A university front: steps, columns, a gable and two wings.
        0 => {
            for i in 0..4 {
                let s = i as f32 * 0.45;
                m.block(v3(0.0, 0.12 + i as f32 * 0.24, 0.4 - s * 0.5), v3(10.0 - s, 0.24, 4.6 - s), CREAM);
            }
            for i in 0..6 {
                let x = -3.6 + i as f32 * 1.44;
                m.tube(&[(v3(x, 0.9, 1.3), 0.27), (v3(x, 4.2, 1.3), 0.22)], 12, CREAM);
                m.block(v3(x, 4.28, 1.3), v3(0.68, 0.2, 0.68), YELLOW);
            }
            m.block(v3(0.0, 2.6, -1.4), v3(8.2, 3.4, 2.6), PINK);
            // Tall windows, and a door that stands open.
            for i in [0, 1, 3, 4] {
                m.block(v3(-2.88 + i as f32 * 1.44, 2.5, -0.06), v3(0.72, 1.9, 0.08), GLOW);
            }
            m.block(v3(0.0, 2.2, -0.07), v3(1.1, 2.5, 0.08), GLOW);
            for x in [-1.0f32, 1.0] {
                m.block(v3(x * 0.62, 2.2, 0.0), v3(0.12, 2.6, 0.16), CRIMSON);
                m.block(v3(x * 0.84, 2.1, 0.3), v3(0.07, 2.3, 0.52), CRIMSON);
            }
            m.block(v3(0.0, 3.5, 0.0), v3(1.36, 0.14, 0.16), CRIMSON);
            m.block(v3(0.0, 4.66, 0.0), v3(9.2, 0.56, 4.0), CREAM);
            let (left, right, top) = (v3(-4.7, 4.94, 1.95), v3(4.7, 4.94, 1.95), v3(0.0, 6.7, 1.95));
            let back = |p: Vec3| p.add(v3(0.0, 0.0, -3.9));
            m.tri(left, right, top, YELLOW);
            m.quad(left, top, back(top), back(left), CRIMSON);
            m.quad(right, top, back(top), back(right), CRIMSON);
            boards(&mut m, 0);
            for x in [-1.0f32, 1.0] {
                m.block(v3(x * 7.9, 1.9, -1.4), v3(6.4, 3.8, 2.6), PINK);
                m.block(v3(x * 7.9, 3.95, -1.4), v3(6.8, 0.3, 3.0), CREAM);
                for i in 0..8 {
                    let (column, row) = ((i % 4) as f32, (i / 4) as f32);
                    let lit = if (i * 7 + 3) % 5 < 3 { GLOW } else { flat(80, 60, 120) };
                    m.block(v3(x * 7.9 - 2.25 + column * 1.5, 1.05 + row * 1.6, -0.08), v3(0.8, 0.95, 0.08), lit);
                }
            }
            // The computer lab moved outside for the night.
            for (i, x) in [-7.2f32, -4.6, 7.0, 9.4].into_iter().enumerate() {
                workstation(&mut m, v3(x, 0.0, 7.0 - x.abs() * 0.14), x * -0.03, 1.8, i);
            }
        }
        // A giant bottle of ink with its pen, and pages that fly off.
        1 => {
            ink(&mut m, v3(0.0, 0.0, 0.0), 1.0);
            let mut page = |at: Vec3, yaw: f32, pitch: f32, size: f32| {
                let mut p = Mesh::new();
                p.block(v3(0.0, 0.0, 0.0), v3(1.3, 1.8, 0.03), CREAM);
                p.block(v3(-0.2, 0.62, 0.02), v3(0.7, 0.16, 0.02), MAGENTA);
                for i in 0..6 {
                    let w = [1.0f32, 0.9, 1.0, 0.95, 1.0, 0.5][i];
                    p.block(v3((w - 1.0) / 2.0, 0.34 - i as f32 * 0.19, 0.02), v3(w, 0.06, 0.02), INKY);
                }
                m.add(&p, at, yaw, pitch, size);
            };
            page(v3(-4.4, 1.5, -0.6), 0.35, -0.16, 1.5);
            page(v3(4.6, 1.5, -0.8), -0.4, -0.16, 1.5);
            for i in 0..9 {
                let (s, c) = (i as f32 * 2.4).sin_cos();
                page(
                    v3(c * (2.6 + i as f32 * 0.35), 5.4 + s + (i % 3) as f32 * 0.8, s * 1.8 - 1.0),
                    i as f32,
                    0.4 + s,
                    0.5,
                );
            }
            laptop(&mut m, v3(3.6, 0.0, 3.6), -0.15, 4.6, 1);
            workstation(&mut m, v3(-4.2, 0.0, 3.8), 0.15, 1.7, 2);
        }
        // A bed of giant leaves, one of them sick and being scanned.
        2 => {
            for (i, (x, z, size)) in
                [(-5.0, -1.0, 0.8), (-2.6, -2.2, 1.0), (3.0, -2.0, 1.05), (5.4, -0.8, 0.82), (0.0, 0.0, 1.25)]
                    .into_iter()
                    .enumerate()
            {
                let sick = i == 4;
                giant_leaf(
                    &mut m,
                    v3(x, 0.0, z),
                    size,
                    if sick {
                        flat(150, 196, 60)
                    } else if i % 2 == 0 {
                        LEAF
                    } else {
                        MOSS
                    },
                    sick,
                );
            }
            // The scanner's frame, with its bright line.
            let scan = lamp(255, 74, 84);
            for (x, y) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let corner = v3(x * 2.1, 3.0 + y * 2.5, 0.7);
                m.block(corner.sub(v3(x * 0.4, 0.0, 0.0)), v3(0.9, 0.12, 0.12), scan);
                m.block(corner.sub(v3(0.0, y * 0.4, 0.0)), v3(0.12, 0.9, 0.12), scan);
            }
            m.block(v3(0.0, 3.35, 0.72), v3(3.9, 0.07, 0.07), scan);
            house(&mut m, v3(-10.5, 0.0, -4.0), 0.3, flat(255, 214, 160), CRIMSON);
            // The model runs on these.
            laptop(&mut m, v3(3.7, 0.0, 4.0), -0.15, 5.2, 2);
            workstation(&mut m, v3(-4.2, 0.0, 4.0), 0.15, 1.7, 1);
        }
        // A gate of books over the road. Its middle is the road's middle.
        3 => {
            let covers = [CRIMSON, BLUE, YELLOW, GREEN, PINK, flat(90, 50, 170)];
            let mut book = |at: Vec3, yaw: f32, size: Vec3, i: usize| {
                let mut b = Mesh::new();
                let (cover, t) = (covers[i % covers.len()], 0.07);
                for y in [-1.0f32, 1.0] {
                    b.block(v3(0.0, y * (size.y - t) / 2.0, 0.0), v3(size.x, t, size.z), cover);
                }
                b.block(v3(0.0, 0.0, size.z / 2.0 - t / 2.0), v3(size.x, size.y, t), cover);
                b.block(v3(0.0, 0.0, -0.05), v3(size.x * 0.94, size.y - t, size.z * 0.92), CREAM);
                b.block(v3(size.x * 0.28, 0.0, size.z / 2.0 + 0.01), v3(size.x * 0.06, size.y * 1.01, 0.03), CREAM);
                b.block(v3(-size.x * 0.28, 0.0, size.z / 2.0 + 0.01), v3(size.x * 0.06, size.y * 1.01, 0.03), CREAM);
                m.add(&b, at, yaw, 0.0, 1.0);
            };
            for x in [-1.0f32, 1.0] {
                let mut y = 0.0;
                for i in 0..7 {
                    let wobble = ((i * 5 + if x > 0.0 { 3 } else { 0 }) as f32 * 1.7).sin();
                    let thick = 0.56 + 0.12 * wobble;
                    book(
                        v3(x * 4.3 + wobble * 0.16, y + thick / 2.0, 0.0),
                        wobble * 0.2,
                        v3(2.5, thick, 1.8),
                        i + if x > 0.0 { 2 } else { 0 },
                    );
                    y += thick;
                }
            }
            book(v3(0.0, 4.3, 0.0), 0.04, v3(11.6, 0.72, 2.0), 0);
            book(v3(-0.6, 4.95, 0.0), -0.05, v3(8.4, 0.58, 1.8), 1);
            book(v3(0.4, 5.45, 0.0), 0.08, v3(5.2, 0.44, 1.6), 2);
            // Pages that never stay put.
            for i in 0..14 {
                let (s, c) = (i as f32 * 2.4).sin_cos();
                let mut page = Mesh::new();
                page.sheet(
                    &[
                        vec![v3(-0.3, 0.0, -0.4), v3(0.3, 0.1, -0.4)],
                        vec![v3(-0.3, 0.12, 0.0), v3(0.3, 0.0, 0.0)],
                        vec![v3(-0.3, 0.0, 0.4), v3(0.3, 0.14, 0.4)],
                    ],
                    false,
                    CREAM,
                );
                m.add(
                    &page,
                    v3(c * (3.0 + i as f32 * 0.5), 6.2 + s * 0.9 + (i % 4) as f32 * 0.5, s * 2.5),
                    i as f32,
                    0.5 + s,
                    1.0,
                );
            }
            for (i, x) in [-7.6f32, 7.6].into_iter().enumerate() {
                workstation(&mut m, v3(x, 0.0, 1.0), x * -0.05, 1.7, i);
            }
        }
        // A garment factory: offices below, a saw-tooth roof above.
        4 => {
            let wall = flat(244, 150, 108);
            office(&mut m, wall, CREAM, flat(255, 236, 206));
            boards(&mut m, 4);
            for i in 0..3 {
                let p = |x: f32, y: f32, z: f32| v3(-3.13 + i as f32 * 3.13 + x, y, z);
                let (f, b) = (0.0, -5.2);
                m.quad(p(-1.57, 5.8, f), p(-1.57, 7.3, f), p(-1.57, 7.3, b), p(-1.57, 5.8, b), lamp(190, 236, 255));
                m.quad(p(-1.57, 7.3, f), p(1.57, 5.8, f), p(1.57, 5.8, b), p(-1.57, 7.3, b), BLUE);
                m.tri(p(-1.57, 5.8, f), p(1.57, 5.8, f), p(-1.57, 7.3, f), wall);
            }
            m.tube(&[(v3(6.4, 0.0, -4.4), 0.7), (v3(6.4, 9.6, -4.4), 0.45)], 12, CREAM);
            m.tube(&[(v3(6.4, 8.2, -4.4), 0.55), (v3(6.4, 8.9, -4.4), 0.53)], 12, CRIMSON);
            for x in [-3.4f32, 3.4] {
                m.block(v3(x, 4.55, 0.02), v3(1.5, 1.3, 0.06), GLOW);
                m.block(v3(x, 4.55, 0.06), v3(0.07, 1.3, 0.04), DARK);
                m.block(v3(x, 4.55, 0.06), v3(1.5, 0.07, 0.04), DARK);
            }
            m.add(&bench(true), BENCHES[0].0, BENCHES[0].1, 0.0, 1.0);
            m.add(&copier(), COPIER.0, COPIER.1, 0.0, 1.0);
            // Desks along the back, and the printer everyone shares.
            for i in 0..3 {
                workstation(&mut m, v3(-3.5 + i as f32 * 1.75, 0.08, -4.5), 0.0, 1.05, i);
            }
            // Rolls of denim, stacked in the corner.
            for (i, (x, y)) in [(3.75, 0.27), (4.2, 0.27), (3.98, 0.64)].into_iter().enumerate() {
                let paint = [flat(48, 74, 140), flat(70, 104, 176), flat(40, 60, 116)][i];
                m.tube(&[(v3(x, y, -5.0), 0.21), (v3(x, y, -4.2), 0.21)], 22, paint);
                for (r, z, paint) in
                    [(0.21f32, -4.2f32, paint), (0.14, -4.195, flat(96, 130, 196)), (0.05, -4.19, CREAM)]
                {
                    m.tube(&[(v3(x, y, z), r), (v3(x, y, z + 0.004), 0.001)], 22, paint);
                }
            }
            // The last shirts dry outside.
            for x in [5.6f32, 10.2] {
                m.pipe(v3(x, 0.0, -0.6), v3(x, 2.6, -0.6), 0.06, BARK);
            }
            for i in 0..5 {
                let (x, y) = (6.1 + i as f32 * 0.9, 2.5 - (i as f32 / 4.0 * PI).sin() * 0.2);
                let paint = [CRIMSON, CREAM, BLUE, YELLOW, PINK][i];
                m.block(v3(x, y - 0.42, -0.6), v3(0.52, 0.8, 0.05), paint);
                for side in [-1.0f32, 1.0] {
                    m.quad(
                        v3(x + side * 0.24, y - 0.03, -0.58),
                        v3(x + side * 0.5, y - 0.34, -0.58),
                        v3(x + side * 0.4, y - 0.46, -0.58),
                        v3(x + side * 0.24, y - 0.28, -0.58),
                        paint,
                    );
                }
            }
            m.pipe(v3(5.6, 2.52, -0.6), v3(10.2, 2.52, -0.6), 0.014, DARK);
        }
        // A bottle of pills under the green cross, with capsules around it.
        5 => {
            let up = |y: f32| v3(0.0, y, 0.0);
            let glass = gloss(255, 150, 46);
            m.tube(
                &[(up(0.0), 0.0), (up(0.0), 1.75), (up(0.12), 1.85), (up(3.1), 1.85), (up(3.35), 1.5), (up(3.5), 1.45)],
                28,
                glass,
            );
            m.tube(&[(up(3.4), 1.7), (up(4.3), 1.7), (up(4.3), 0.0)], 28, CREAM);
            for i in 0..28 {
                let (s, c) = (i as f32 / 28.0 * TAU).sin_cos();
                m.pipe(v3(s * 1.71, 3.5, c * 1.71), v3(s * 1.71, 4.2, c * 1.71), 0.05, flat(214, 226, 220));
            }
            let rows: Vec<Vec<Vec3>> = [0.5f32, 2.8]
                .into_iter()
                .map(|y| {
                    (-8..=8)
                        .map(|i| {
                            let (s, c) = (i as f32 / 8.0 * 0.95).sin_cos();
                            v3(s * 1.88, y, c * 1.88)
                        })
                        .collect()
                })
                .collect();
            m.sheet(&rows, false, CREAM);
            for size in [v3(1.3, 0.42, 0.24), v3(0.42, 1.3, 0.24)] {
                m.block(v3(0.0, 1.65, 1.86), size, GREEN);
            }
            let mut capsule = |at: Vec3, yaw: f32, pitch: f32, size: f32, paint: Paint| {
                let mut c = Mesh::new();
                let half = |y: f32| v3(0.0, y, 0.0);
                c.tube(&[(half(0.0), 0.5), (half(0.7), 0.5), (half(0.98), 0.36), (half(1.15), 0.0)], 16, paint);
                c.tube(&[(half(-1.15), 0.0), (half(-0.98), 0.36), (half(-0.7), 0.5), (half(0.0), 0.5)], 16, CREAM);
                m.add(&c, at, yaw, pitch, size);
            };
            capsule(v3(-3.7, 0.55, 0.6), 0.5, PI / 2.0, 1.1, CRIMSON);
            capsule(v3(-4.4, 0.5, -1.6), 1.6, PI / 2.0, 1.0, BLUE);
            capsule(v3(3.7, 0.55, 0.2), -0.6, PI / 2.0, 1.1, GREEN);
            capsule(v3(4.6, 1.4, -1.4), 0.4, 0.35, 1.2, YELLOW);
            for i in 0..8 {
                let (s, c) = (i as f32 * 2.4).sin_cos();
                let paint = [PINK, YELLOW, CRIMSON, BLUE][i % 4];
                capsule(
                    v3(c * (2.4 + i as f32 * 0.3), 5.6 + s * 0.8 + (i % 3) as f32 * 0.7, s * 1.6 - 0.8),
                    i as f32,
                    0.6 + s,
                    0.42,
                    paint,
                );
            }
            // The notebook it replaces stays outside.
            workstation(&mut m, v3(-4.6, 0.0, 3.8), 0.15, 1.7, 1);
            laptop(&mut m, v3(4.0, 0.0, 3.6), -0.15, 4.4, 2);
        }
        // The training centre. On its roof lies the plug of a network cable.
        6 => {
            let wall = flat(250, 250, 255);
            office(&mut m, wall, BLUE, flat(214, 230, 255));
            boards(&mut m, 6);
            m.block(v3(0.0, 5.92, -2.6), v3(9.7, 0.2, 5.5), BLUE);
            let plug = v3(-1.2, 7.05, -2.4);
            m.block(plug, v3(3.4, 1.7, 2.3), gloss(206, 226, 250));
            m.block(plug.add(v3(-0.5, 0.0, 1.16)), v3(2.2, 1.3, 0.06), gloss(170, 198, 236));
            m.block(plug.add(v3(0.4, 1.0, 0.0)), v3(1.9, 0.16, 0.8), gloss(236, 244, 255));
            // Eight wires in the order of the standard, and their contacts.
            let (orange, green) = (flat(255, 140, 40), flat(44, 168, 92));
            let (blue, brown) = (flat(46, 108, 236), flat(134, 84, 52));
            let pale = |p: Paint| [p[0] / 2 + 127, p[1] / 2 + 127, p[2] / 2 + 127, 0];
            let wires = [pale(orange), orange, pale(green), blue, pale(blue), green, pale(brown), brown];
            for (i, wire) in wires.into_iter().enumerate() {
                let y = 0.53 - i as f32 * 0.15;
                m.block(plug.add(v3(-0.3, y, 1.2)), v3(2.0, 0.1, 0.07), wire);
                m.block(plug.add(v3(-1.5, y, 1.18)), v3(0.4, 0.09, 0.1), YELLOW);
            }
            // The cable runs over the roof and down the wall.
            let cable = [
                (plug.add(v3(1.6, 0.0, 0.0)), 0.42),
                (plug.add(v3(2.7, 0.05, 0.0)), 0.42),
                (plug.add(v3(4.2, -0.2, 0.4)), 0.42),
                (plug.add(v3(5.6, -0.9, 0.6)), 0.42),
                (plug.add(v3(6.35, -2.4, 0.4)), 0.42),
                (plug.add(v3(6.4, -4.6, 0.2)), 0.42),
                (plug.add(v3(6.4, -7.3, 0.0)), 0.42),
            ];
            m.tube(&cable, 12, YELLOW);
            for x in [-3.4f32, 3.4] {
                m.block(v3(x, 4.55, 0.02), v3(1.3, 1.3, 0.06), GLOW);
                m.block(v3(x, 4.55, 0.06), v3(0.07, 1.3, 0.04), DARK);
            }
            for i in 0..3 {
                workstation(&mut m, v3(-0.6 + i as f32 * 1.7, 0.08, -3.4), 0.0, 1.05, i);
                workstation(&mut m, v3(-0.6 + i as f32 * 1.7, 0.08, -4.5), 0.0, 1.05, i + 1);
            }
            for i in 0..2 {
                rack(&mut m, v3(-3.9 + i as f32 * 0.74, 0.08, -4.6), 0.0, 1.1, i, true);
            }
        }
        // The office in Chattogram, with a mast that never sleeps.
        7 => {
            office(&mut m, flat(250, 236, 222), CRIMSON, flat(236, 232, 240));
            boards(&mut m, 7);
            m.block(v3(0.0, 5.92, -2.6), v3(9.7, 0.2, 5.5), CRIMSON);
            m.block(v3(-2.0, 7.9, -3.4), v3(4.6, 3.9, 3.4), BLUE);
            for i in 0..12 {
                let (column, row) = ((i % 4) as f32, (i / 4) as f32);
                let lit = if (i * 11 + 2) % 7 < 5 { GLOW } else { flat(30, 40, 110) };
                m.block(v3(-3.62 + column * 1.08, 6.85 + row * 1.1, -1.68), v3(0.74, 0.72, 0.08), lit);
            }
            let mast = v3(-2.0, 9.85, -3.4);
            for (x, z) in [(-0.5f32, -0.5f32), (0.5, -0.5), (0.0, 0.5)] {
                m.pipe(mast.add(v3(x, 0.0, z)), mast.add(v3(0.0, 3.2, 0.0)), 0.05, DARK);
            }
            m.ball(mast.add(v3(0.0, 3.3, 0.0)), v3(0.2, 0.2, 0.2), 8, lamp(255, 60, 70));
            for r in [0.9f32, 1.6, 2.3] {
                for side in [0.0, PI] {
                    let arc: Vec<_> = (0..=8)
                        .map(|i| {
                            let (s, c) = (side - 0.62 + i as f32 / 8.0 * 1.24).sin_cos();
                            (mast.add(v3(c * r, 3.3 + s * r, 0.0)), 0.07)
                        })
                        .collect();
                    m.tube(&arc, 5, CRIMSON);
                }
            }
            for i in 0..4 {
                rack(&mut m, v3(0.3 + i as f32 * 0.72, 0.08, -4.7), 0.0, 1.1, i, true);
            }
            workstation(&mut m, v3(-1.4, 0.08, -4.5), 0.0, 1.05, 2);
            m.add(&bench(false), BENCHES[1].0, BENCHES[1].1, 0.0, 1.0);
            m.add(&switchboard(), SWITCH.0, SWITCH.1, 0.0, 1.0);
            m.add(&repairs(), REPAIRS.0, REPAIRS.1, 0.0, 1.0);
            m.add(&wall(), WALL.0, WALL.1, 0.0, 1.0);
            // The screen between them shows how everything is doing.
            m.block(DASH.sub(v3(0.0, 0.0, 0.03)), v3(1.12, 0.7, 0.05), DARK);
            m.pipe(DASH.add(v3(0.0, 0.3, -0.05)), v3(DASH.x, 3.2, DASH.z - 0.05), 0.02, STEEL);
        }
        // A market stall that sells a little of everything.
        8 => {
            m.block(v3(0.0, 0.75, 1.0), v3(6.2, 1.5, 1.3), flat(214, 128, 74));
            m.block(v3(0.0, 1.55, 1.0), v3(6.6, 0.14, 1.6), CREAM);
            for i in 0..7 {
                m.block(v3(-2.7 + i as f32 * 0.9, 0.75, 1.66), v3(0.12, 1.4, 0.04), flat(160, 86, 50));
            }
            m.block(v3(0.0, 2.3, -1.6), v3(6.4, 4.6, 0.16), flat(120, 54, 112));
            for x in [-3.1f32, 3.1] {
                m.pipe(v3(x, 0.0, 1.7), v3(x, 4.2, 1.7), 0.09, DARK);
            }
            // The striped roof.
            for i in 0..12 {
                let (x, paint) = (-3.3 + i as f32 * 0.6, [CRIMSON, CREAM][i % 2]);
                let p = |dx: f32, y: f32, z: f32| v3(x + dx, y, z);
                m.quad(p(0.0, 4.2, 2.3), p(0.6, 4.2, 2.3), p(0.6, 5.5, -1.7), p(0.0, 5.5, -1.7), paint);
                m.quad(p(0.0, 5.4, -1.7), p(0.6, 5.4, -1.7), p(0.6, 4.1, 2.3), p(0.0, 4.1, 2.3), paint);
                m.block(p(0.3, 4.0, 2.3), v3(0.6, 0.5, 0.05), paint);
                m.ball(p(0.3, 3.76, 2.3), v3(0.3, 0.2, 0.03), 8, paint);
            }
            let goods = [CRIMSON, YELLOW, BLUE, GREEN, PINK, CREAM];
            for row in 0..3 {
                let y = 1.95 + row as f32 * 0.82;
                m.block(v3(0.0, y - 0.05, -1.3), v3(6.0, 0.08, 0.6), CREAM);
                for i in 0..13 {
                    let tall = 0.38 + ((i * 5 + row * 3) % 4) as f32 * 0.08;
                    m.block(
                        v3(-2.7 + i as f32 * 0.45, y + tall / 2.0, -1.3),
                        v3(0.34, tall, 0.4),
                        goods[(i * 4 + row * 5) % 6],
                    );
                }
            }
            for i in 0..5 {
                let x = -2.4 + i as f32 * 1.2;
                m.block(v3(x, 1.86, 1.0), v3(0.85, 0.48, 0.8), flat(214, 160, 100));
                for k in 0..5 {
                    let (s, c) = (k as f32 * 1.3).sin_cos();
                    m.ball(v3(x + c * 0.22, 2.12, 1.0 + s * 0.2), v3(0.17, 0.17, 0.17), 8, goods[(i + 1) % 5]);
                }
            }
            // Parcels that leave.
            for (i, (x, y, z)) in
                [(-4.4, 0.5, 1.4), (-4.3, 1.4, 1.3), (-5.4, 0.45, 0.6), (4.5, 0.55, 1.2)].into_iter().enumerate()
            {
                let size = 1.0 - (i % 2) as f32 * 0.16;
                m.block(v3(x, y, z), v3(size, size * 0.9, size), flat(214, 160, 100));
                m.block(v3(x, y, z), v3(0.16, size * 0.91, size * 1.01), CRIMSON);
            }
            let bulb = |t: f32| v3(-3.1 + t * 6.2, 3.55 - 0.4 * (t * PI).sin(), 1.75);
            for i in 0..12 {
                m.ball(bulb(i as f32 / 11.0), v3(0.09, 0.11, 0.09), 6, GLOW);
            }
            laptop(&mut m, v3(4.9, 0.0, 4.0), -0.25, 4.4, 3);
        }
        // His own workshop, open to the garden.
        _ => {
            for i in 0..11 {
                m.block(v3(0.1, 0.03, -2.1 + i as f32 * 0.36), v3(5.4, 0.06, 0.34), [BARK, flat(134, 88, 64)][i % 2]);
            }
            m.add(&bench(true), BENCHES[2].0, BENCHES[2].1, 0.0, 1.0);
            // A wall of tools and spare parts.
            m.block(v3(0.1, 1.35, -2.0), v3(4.6, 2.5, 0.08), flat(40, 116, 112));
            for x in [-2.2f32, 2.4] {
                m.block(v3(x, 1.4, -2.0), v3(0.12, 2.8, 0.12), BARK);
            }
            for (y, w) in [(1.3f32, 1.7), (1.95, 1.7)] {
                m.block(v3(-1.2, y, -1.82), v3(w, 0.05, 0.3), flat(226, 160, 100));
            }
            tube_screen(&mut m, v3(-1.65, 1.32, -1.82), 0.1, 4);
            printer(&mut m, v3(-0.85, 1.32, -1.84), 0.0);
            for (i, x) in [-1.9f32, -1.72, -1.6, -1.4].into_iter().enumerate() {
                m.block(v3(x, 2.12, -1.82), v3(0.1, 0.28, 0.2), [CRIMSON, YELLOW, BLUE, CREAM][i]);
            }
            tower(&mut m, v3(-0.75, 1.97, -1.82), 0.4);
            for i in 0..5 {
                let x = 0.55 + i as f32 * 0.3;
                m.hoop(v3(x, 2.35, -1.94), 0.035, 0.012, 10, STEEL);
                m.block(v3(x, 2.16, -1.94), v3(0.035, 0.32, 0.03), STEEL);
                m.block(v3(x, 1.95, -1.94), v3(0.06, 0.2, 0.05), [CRIMSON, YELLOW, BLUE, PINK, GREEN][i]);
            }
            for i in 0..3 {
                m.hoop(v3(0.8 + i as f32 * 0.42, 1.55, -1.92), 0.13, 0.02, 18, [YELLOW, BLUE, CRIMSON][i]);
            }
            // Lights on a string.
            let bulb = |t: f32| v3(-2.4 + t * 5.0, 2.95 - 0.35 * (t * PI).sin(), -0.9);
            for x in [-2.4f32, 2.6] {
                m.pipe(v3(x, 0.0, -0.9), v3(x, 2.95, -0.9), 0.045, BARK);
            }
            let string: Vec<_> = (0..=14).map(|i| (bulb(i as f32 / 14.0), 0.008)).collect();
            m.tube(&string, 4, DARK);
            for i in 1..14 {
                m.ball(bulb(i as f32 / 14.0).sub(v3(0.0, 0.07, 0.0)), v3(0.05, 0.06, 0.05), 6, GLOW);
            }
            m.tube(&[(v3(-2.0, 0.06, 1.2), 0.17), (v3(-2.0, 0.45, 1.2), 0.24)], 10, CRIMSON);
            for i in 0..9 {
                let paint = [LEAF, MOSS][i % 2];
                leaf(&mut m, v3(-2.0, 0.4, 1.2), i as f32 * 0.7, 0.7 + (i % 3) as f32 * 0.25, 0.7, 0.14, paint);
            }
        }
    }
    m
}

/// Where the benches and machines stand in each place, and how they are turned.
pub const BENCHES: [(Vec3, f32); 3] =
    [(v3(0.75, 0.08, -2.45), 0.0), (v3(3.0, 0.08, -2.35), 0.0), (v3(0.1, 0.06, -0.55), 0.0)];
pub const COPIER: (Vec3, f32) = (v3(3.3, 0.08, -2.95), -0.2);
pub const SWITCH: (Vec3, f32) = (v3(1.7, 0.08, -3.0), -0.3);
/// The table where he repairs what people bring him, and the wall for the Wi-Fi.
pub const REPAIRS: (Vec3, f32) = (v3(-0.45, 0.08, -2.6), 0.0);
pub const WALL: (Vec3, f32) = (v3(-3.95, 0.08, -2.9), 0.6);
/// The middle of the screen on the ceiling.
pub const DASH: Vec3 = v3(2.55, 2.35, -3.1);
/// On a bench: the open PC, the screen, and the keyboard in front of the chair.
pub const TOWER: (Vec3, f32) = (v3(-0.36, 0.76, 0.02), -0.3);
pub const MONITOR: (Vec3, f32) = (v3(0.3, 1.12, -0.1), 0.86);
pub const KEYS: Vec3 = v3(0.62, 0.785, 0.1);
pub const CHAIR: Vec3 = v3(1.12, 0.0, 0.12);
pub const LAPTOP: (Vec3, f32) = (v3(-0.38, 0.76, 0.1), -1.0);

/// A table with a screen and a chair at its end; with a PC on it, or a laptop.
fn bench(pc: bool) -> Mesh {
    let mut m = Mesh::new();
    m.block(v3(0.05, 0.735, 0.0), v3(1.42, 0.05, 0.74), flat(226, 160, 100));
    for (x, z) in [(-0.6f32, -0.3f32), (-0.6, 0.3), (0.7, -0.3), (0.7, 0.3)] {
        m.pipe(v3(x, 0.0, z), v3(x, 0.72, z), 0.024, DARK);
    }
    let mut s = Mesh::new();
    s.block(v3(0.0, 0.0, -0.022), v3(0.68, 0.43, 0.035), DARK);
    s.pipe(v3(0.0, -0.35, -0.07), v3(0.0, 0.0, -0.05), 0.02, STEEL);
    s.block(v3(0.0, -0.352, -0.05), v3(0.26, 0.016, 0.18), STEEL);
    m.add(&s, MONITOR.0, MONITOR.1, 0.0, 1.0);
    let mut k = Mesh::new();
    keyboard(&mut k, v3(0.0, 0.0, 0.0));
    m.add(&k, KEYS.sub(v3(0.0, 0.012, 0.0)), PI / 2.0, 0.0, 0.85);
    m.tube(&[(v3(0.66, 0.76, -0.3), 0.034), (v3(0.66, 0.85, -0.3), 0.038)], 10, CRIMSON);
    m.add(&chair(), CHAIR, PI / 2.0, 0.0, 1.0);
    if pc {
        m.add(&open_tower(true), TOWER.0, TOWER.1, 0.0, 1.0);
        // Its cable, and a mat for loose parts.
        let path = [(-0.2f32, 0.95f32, -0.16f32), (-0.05, 0.8, -0.24), (0.12, 0.78, -0.22), (0.26, 0.98, -0.14)];
        m.tube(&path.map(|(x, y, z)| (v3(x, y, z), 0.009)), 6, DARK);
        m.block(v3(-0.2, 0.763, 0.26), v3(0.62, 0.006, 0.18), flat(48, 104, 190));
    } else {
        laptop(&mut m, LAPTOP.0, LAPTOP.1, 0.9, 3);
    }
    m
}

/// Sits facing -z.
fn chair() -> Mesh {
    let mut m = Mesh::new();
    m.block(v3(0.0, 0.43, 0.0), v3(0.46, 0.07, 0.46), BLUE);
    m.block(v3(0.0, 0.8, 0.25), v3(0.42, 0.5, 0.06), BLUE);
    m.pipe(v3(0.0, 0.44, 0.22), v3(0.0, 0.7, 0.26), 0.025, DARK);
    m.pipe(v3(0.0, 0.08, 0.0), v3(0.0, 0.42, 0.0), 0.03, STEEL);
    for i in 0..5 {
        let (s, c) = (i as f32 / 5.0 * TAU).sin_cos();
        m.pipe(v3(0.0, 0.1, 0.0), v3(c * 0.27, 0.06, s * 0.27), 0.018, DARK);
        m.ball(v3(c * 0.27, 0.035, s * 0.27), v3(0.035, 0.035, 0.035), 5, DARK);
    }
    m
}

/// Where the parts of a PC sit, seen from the middle of its foot.
pub const SLOT: Vec3 = v3(0.085, 0.335, -0.035);
pub const LANE: Vec3 = v3(-0.03, 0.17, 0.0);
pub const SUPPLY: Vec3 = v3(-0.13, 0.075, -0.01);
pub const POWER: Vec3 = v3(0.2, 0.475, 0.06);
pub const FANS: [Vec3; 3] = [v3(-0.045, 0.33, 0.0), v3(0.205, 0.33, 0.0), v3(0.205, 0.17, 0.0)];

/// A PC of ordinary size with its side off. The open side faces +z.
fn open_tower(powered: bool) -> Mesh {
    let mut m = Mesh::new();
    let case = gloss(58, 52, 70);
    m.block(v3(0.0, 0.012, 0.0), v3(0.48, 0.024, 0.22), case);
    m.block(v3(0.0, 0.462, 0.0), v3(0.48, 0.02, 0.22), case);
    m.block(v3(0.0, 0.24, -0.105), v3(0.48, 0.46, 0.012), case);
    m.block(v3(-0.235, 0.24, 0.0), v3(0.012, 0.46, 0.22), case);
    m.block(v3(0.238, 0.24, 0.0), v3(0.012, 0.46, 0.22), case);
    m.block(POWER, v3(0.035, 0.012, 0.035), CRIMSON);
    // The board, the chips and the slots on it.
    m.block(v3(-0.03, 0.29, -0.092), v3(0.33, 0.32, 0.01), flat(20, 112, 82));
    m.block(v3(-0.18, 0.36, -0.07), v3(0.035, 0.15, 0.045), STEEL);
    m.block(v3(0.02, 0.2, -0.082), v3(0.06, 0.05, 0.014), BLUE);
    m.block(v3(-0.05, 0.15, -0.08), v3(0.24, 0.012, 0.02), DARK);
    for i in 0..7 {
        m.block(v3(-0.13 + i as f32 * 0.026, 0.43, -0.078), v3(0.014, 0.018, 0.02), YELLOW);
    }
    // The cooler, behind its fan.
    m.block(v3(-0.045, 0.33, -0.05), v3(0.12, 0.12, 0.07), STEEL);
    for i in 0..4 {
        let x = SLOT.x - 0.036 + i as f32 * 0.018;
        m.block(v3(x, SLOT.y, -0.082), v3(0.01, 0.15, 0.012), DARK);
    }
    for i in [0, 1, 3] {
        let x = SLOT.x - 0.036 + i as f32 * 0.018;
        m.block(v3(x, SLOT.y, -0.05), v3(0.008, 0.135, 0.05), flat(90, 150, 230));
    }
    // Power supply, disk, and the wires between them.
    if powered {
        m.block(SUPPLY, v3(0.18, 0.1, 0.17), DARK);
        m.block(SUPPLY.add(v3(0.0, 0.0, 0.088)), v3(0.12, 0.05, 0.004), YELLOW);
    }
    m.block(v3(0.12, 0.06, -0.01), v3(0.12, 0.03, 0.14), STEEL);
    for (i, paint) in [CRIMSON, YELLOW, PINK, BLUE].into_iter().enumerate() {
        let k = i as f32 * 0.012;
        m.tube(
            &[
                (v3(-0.04, 0.08 + k, 0.03), 0.005),
                (v3(0.06 + k, 0.1, 0.055), 0.005),
                (v3(0.14 + k, 0.2, 0.02), 0.005),
                (v3(0.135, 0.26 + k, -0.08), 0.005),
            ],
            5,
            paint,
        );
    }
    for at in FANS {
        m.hoop(at.add(v3(0.0, 0.0, -0.004)), 0.06, 0.007, 20, DARK);
    }
    m
}

/// The light of a running PC, laid over the dark one.
pub fn alive() -> Mesh {
    let mut m = Mesh::new();
    for (at, paint) in FANS.into_iter().zip([lamp(90, 230, 255), lamp(255, 90, 170), lamp(255, 200, 70)]) {
        m.hoop(at.add(v3(0.0, 0.0, 0.004)), 0.061, 0.007, 20, paint);
    }
    m.block(v3(0.0, 0.448, 0.095), v3(0.44, 0.008, 0.01), lamp(120, 220, 255));
    m.block(v3(-0.03, 0.225, -0.085), v3(0.16, 0.006, 0.01), lamp(130, 255, 170));
    m.block(POWER.add(v3(0.0, 0.003, 0.0)), v3(0.038, 0.012, 0.038), lamp(110, 255, 160));
    m
}

/// What he carries in his hand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Thing {
    /// A stick of memory.
    OldStick,
    NewStick,
    OldCard,
    NewCard,
    Paper,
    OldPlug,
    NewPlug,
    OldSupply,
    NewSupply,
    OldBattery,
    NewBattery,
    /// A closed laptop for somebody new.
    Handover,
    /// What makes the Wi-Fi.
    Beacon,
}
pub const THINGS: [Thing; 13] = [
    Thing::OldStick,
    Thing::NewStick,
    Thing::OldCard,
    Thing::NewCard,
    Thing::Paper,
    Thing::OldPlug,
    Thing::NewPlug,
    Thing::OldSupply,
    Thing::NewSupply,
    Thing::OldBattery,
    Thing::NewBattery,
    Thing::Handover,
    Thing::Beacon,
];

pub fn thing(kind: Thing) -> Mesh {
    let mut m = Mesh::new();
    match kind {
        Thing::OldStick | Thing::NewStick => {
            let (board, chips, edge) = if kind == Thing::OldStick {
                (flat(110, 92, 72), flat(70, 58, 56), lamp(255, 60, 60))
            } else {
                (GREEN, DARK, lamp(120, 255, 190))
            };
            m.block(v3(0.0, 0.0, 0.0), v3(0.008, 0.135, 0.05), board);
            for i in 0..4 {
                m.block(v3(0.0, -0.047 + i as f32 * 0.031, 0.0), v3(0.013, 0.022, 0.03), chips);
            }
            m.block(v3(0.0, 0.0, 0.028), v3(0.01, 0.135, 0.008), edge);
        }
        Thing::OldCard | Thing::NewCard => {
            let old = kind == Thing::OldCard;
            let shell = if old { flat(120, 104, 92) } else { gloss(230, 236, 246) };
            m.block(v3(0.0, 0.0, 0.0), v3(0.27, 0.04, 0.12), shell);
            m.block(v3(0.0, 0.0, -0.062), v3(0.2, 0.012, 0.012), YELLOW);
            m.block(v3(-0.14, 0.0, 0.0), v3(0.008, 0.06, 0.12), STEEL);
            let light = if old { flat(80, 66, 60) } else { lamp(120, 255, 190) };
            m.block(v3(0.0, 0.0, 0.062), v3(0.22, 0.01, 0.004), light);
            for x in [-0.065f32, 0.065] {
                // Fans on the lower side.
                m.ball(v3(x, -0.02, 0.0), v3(0.05, 0.008, 0.05), 8, DARK);
            }
        }
        Thing::Paper => {
            let sheet = flat(255, 252, 244);
            for i in 0..5 {
                let a = i as f32 * 1.3;
                m.block(v3(0.0, (i as f32 - 2.0) * 0.02, 0.0), v3(0.2 - 0.02 * i as f32, 0.016, 0.1), sheet);
                m.ball(v3(a.cos() * 0.06, a.sin() * 0.04, 0.02), v3(0.055, 0.035, 0.05), 4, sheet);
            }
        }
        Thing::OldPlug | Thing::NewPlug => {
            let (sleeve, light) = if kind == Thing::OldPlug {
                (flat(170, 110, 60), flat(120, 60, 50))
            } else {
                (BLUE, lamp(120, 255, 170))
            };
            m.block(v3(0.0, 0.0, -0.015), v3(0.04, 0.035, 0.05), flat(226, 236, 246));
            m.block(v3(0.0, 0.0, 0.03), v3(0.046, 0.042, 0.05), sleeve);
            m.block(v3(0.0, 0.023, 0.03), v3(0.02, 0.006, 0.03), light);
        }
        Thing::OldSupply | Thing::NewSupply => {
            let old = kind == Thing::OldSupply;
            let (case, label) = if old { (flat(96, 84, 80), flat(170, 120, 60)) } else { (STEEL, YELLOW) };
            m.block(v3(0.0, 0.0, 0.0), v3(0.18, 0.1, 0.17), case);
            m.block(v3(0.0, 0.0, 0.088), v3(0.12, 0.05, 0.004), label);
            m.hoop(v3(-0.01, 0.052, 0.0), 0.05, 0.006, 14, DARK);
            let light = if old { lamp(255, 60, 60) } else { lamp(120, 255, 170) };
            m.block(v3(0.076, 0.03, 0.088), v3(0.014, 0.014, 0.006), light);
        }
        Thing::OldBattery | Thing::NewBattery => {
            let old = kind == Thing::OldBattery;
            m.block(v3(0.0, 0.0, 0.0), v3(0.2, 0.022, 0.09), if old { flat(120, 96, 88) } else { DARK });
            // How full it is.
            for i in 0..4 {
                let paint = match (old, i) {
                    (true, 0) => lamp(255, 60, 60),
                    (true, _) => flat(70, 54, 54),
                    _ => lamp(110, 255, 160),
                };
                m.block(v3(-0.066 + i as f32 * 0.044, 0.012, 0.0), v3(0.032, 0.006, 0.05), paint);
            }
        }
        Thing::Handover => {
            m.block(v3(0.0, 0.0, 0.0), v3(0.36, 0.028, 0.25), STEEL);
            m.block(v3(0.0, 0.015, 0.0), v3(0.35, 0.006, 0.24), gloss(206, 214, 228));
            m.ball(v3(0.0, 0.018, 0.0), v3(0.035, 0.004, 0.035), 8, CRIMSON);
        }
        Thing::Beacon => {
            m.ball(v3(0.0, 0.0, 0.0), v3(0.13, 0.13, 0.035), 12, CREAM);
            m.hoop(v3(0.0, 0.0, 0.03), 0.06, 0.008, 20, lamp(90, 210, 255));
        }
    }
    m
}

/// What a screen shows; it faces +z and measures 0.64 by 0.39.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Show {
    Dead,
    Desk,
    Locked,
    Open,
    Code,
    /// The network: all of it down, one half back, all well.
    Down,
    Half,
    Well,
    /// Wi-Fi in the air.
    Waves,
}
pub const SHOWS: [Show; 9] =
    [Show::Dead, Show::Desk, Show::Locked, Show::Open, Show::Code, Show::Down, Show::Half, Show::Well, Show::Waves];

pub fn show(kind: Show) -> Mesh {
    let mut m = Mesh::new();
    if kind == Show::Waves {
        for r in [0.24f32, 0.37, 0.5] {
            for side in [0.0, PI] {
                let arc: Vec<_> = (0..=10)
                    .map(|i| {
                        let (s, c) = (side - 0.6 + i as f32 / 10.0 * 1.2).sin_cos();
                        (v3(c * r, s * r, 0.0), 0.013)
                    })
                    .collect();
                m.tube(&arc, 5, lamp(70, 190, 255));
            }
        }
        return m;
    }
    let (white, red, green) = (lamp(244, 248, 255), lamp(255, 84, 92), lamp(96, 236, 150));
    let back = match kind {
        Show::Dead => lamp(24, 92, 214),
        Show::Desk | Show::Open => lamp(20, 116, 108),
        Show::Locked => lamp(96, 16, 44),
        Show::Code => lamp(20, 26, 66),
        _ => lamp(18, 24, 48),
    };
    m.block(v3(0.0, 0.0, 0.0), v3(0.64, 0.39, 0.012), back);
    let mut bar = |x: f32, y: f32, w: f32, h: f32, paint: Paint| m.block(v3(x, y, 0.009), v3(w, h, 0.004), paint);
    match kind {
        // The sad face every support desk knows.
        Show::Dead => {
            bar(-0.2, 0.12, 0.028, 0.028, white);
            bar(-0.2, 0.05, 0.028, 0.028, white);
            for (x, y) in [(-0.12, 0.135), (-0.135, 0.11), (-0.142, 0.085), (-0.135, 0.06), (-0.12, 0.035)] {
                bar(x, y, 0.024, 0.03, white);
            }
            for (y, w) in [(-0.04, 0.44), (-0.08, 0.36), (-0.12, 0.2)] {
                bar(-0.22 + w / 2.0, y, w, 0.018, white);
            }
        }
        Show::Desk => {
            bar(0.0, 0.165, 0.64, 0.03, lamp(236, 250, 244));
            bar(-0.14, -0.01, 0.3, 0.27, white);
            for (i, h) in [0.06f32, 0.1, 0.08, 0.15, 0.19].into_iter().enumerate() {
                let paint = [lamp(255, 170, 60), lamp(80, 190, 255)][i % 2];
                m.block(v3(-0.25 + i as f32 * 0.054, -0.12 + h / 2.0, 0.013), v3(0.036, h, 0.004), paint);
            }
            tick(&mut m, v3(0.18, -0.01, 0.012), 0.1, green);
        }
        Show::Locked | Show::Open => {
            let open = kind == Show::Open;
            let ink = if open { green } else { red };
            bar(0.0, -0.05, 0.17, 0.13, ink);
            bar(0.0, -0.05, 0.03, 0.05, back);
            let arch: Vec<_> = (0..=10)
                .map(|i| {
                    let (s, c) = (i as f32 / 10.0 * PI).sin_cos();
                    // An open lock hangs on one side.
                    let x = if open { 0.11 } else { 0.0 };
                    (v3(x + c * 0.055, 0.045 + s * 0.065, 0.012), 0.012)
                })
                .collect();
            m.tube(&arch, 6, ink);
            m.pipe(v3(0.055, 0.0, 0.012), v3(0.055, 0.05, 0.012), 0.012, ink);
            if !open {
                m.pipe(v3(-0.055, 0.0, 0.012), v3(-0.055, 0.05, 0.012), 0.012, ink);
            }
            for i in 0..5 {
                let x = -0.08 + i as f32 * 0.04;
                m.block(v3(x, -0.155, 0.009), v3(0.02, 0.02, 0.004), white);
            }
        }
        Show::Code => {
            bar(-0.29, 0.0, 0.035, 0.39, lamp(36, 44, 96));
        }
        Show::Waves => {}
        Show::Down | Show::Half | Show::Well => {
            // Machines and the lines between them.
            let spots = [(-0.22f32, 0.09f32), (-0.22, -0.09), (0.0, 0.0), (0.22, 0.09), (0.22, -0.09)];
            let up = |i: usize| match kind {
                Show::Down => i == 0,
                Show::Half => i != 4,
                _ => true,
            };
            for (i, (x, y)) in spots.into_iter().enumerate() {
                let ink = if up(i) { green } else { red };
                if i != 2 {
                    m.pipe(v3(x, y, 0.008), v3(0.0, 0.0, 0.008), 0.006, if up(i) && up(2) { green } else { red });
                }
                m.block(v3(x, y, 0.012), v3(0.09, 0.07, 0.008), ink);
                m.block(v3(x, y, 0.017), v3(0.06, 0.04, 0.004), back);
            }
        }
    }
    m
}

fn tick(m: &mut Mesh, at: Vec3, size: f32, paint: Paint) {
    let p = |x: f32, y: f32| at.add(v3(x, y, 0.0).scale(size));
    m.pipe(p(-0.6, 0.0), p(-0.15, -0.45), size * 0.13, paint);
    m.pipe(p(-0.15, -0.45), p(0.7, 0.55), size * 0.13, paint);
}

/// Lines of the program he writes, one after another.
pub const LINES: usize = 9;
pub fn line(i: usize) -> Mesh {
    let mut m = Mesh::new();
    let inks = [lamp(120, 230, 255), lamp(255, 214, 90), lamp(130, 255, 170), lamp(255, 130, 170), lamp(240, 240, 255)];
    let indent = [0.0f32, 0.04, 0.04, 0.08, 0.08, 0.04, 0.0, 0.0, 0.04][i];
    let mut x = -0.25 + indent;
    for (k, w) in [0.05 + (i * 3 % 5) as f32 * 0.014, 0.09 + (i * 7 % 4) as f32 * 0.02, 0.07].into_iter().enumerate() {
        m.block(v3(x + w / 2.0, 0.155 - i as f32 * 0.038, 0.009), v3(w, 0.018, 0.004), inks[(i + k * 2) % 5]);
        x += w + 0.015;
    }
    m
}

/// Where paper gets stuck, comes out, and where the button is.
pub const JAM: Vec3 = v3(-0.05, 0.72, 0.31);
pub const TRAY: Vec3 = v3(0.42, 0.68, 0.02);
pub const START: Vec3 = v3(0.1, 1.05, 0.25);

/// The printer a whole office shares.
fn copier() -> Mesh {
    let mut m = Mesh::new();
    let case = gloss(236, 232, 226);
    m.block(v3(0.0, 0.3, 0.0), v3(0.62, 0.56, 0.58), case);
    m.block(v3(0.0, 0.72, -0.05), v3(0.62, 0.3, 0.48), case);
    m.block(v3(0.0, 0.93, 0.0), v3(0.64, 0.12, 0.6), case);
    m.block(v3(0.0, 1.01, -0.05), v3(0.62, 0.05, 0.48), gloss(70, 76, 96));
    // The open door, and the dark behind it.
    m.block(v3(-0.05, 0.72, 0.195), v3(0.42, 0.22, 0.01), DARK);
    m.block(v3(-0.05, 0.585, 0.34), v3(0.44, 0.02, 0.2), BLUE);
    for y in [0.16f32, 0.36] {
        m.block(v3(0.0, y, 0.294), v3(0.54, 0.16, 0.012), flat(206, 202, 200));
        m.block(v3(0.0, y + 0.05, 0.303), v3(0.16, 0.022, 0.012), DARK);
    }
    m.block(v3(0.1, 1.02, 0.25), v3(0.36, 0.03, 0.12), DARK);
    m.block(TRAY.add(v3(0.06, -0.03, 0.0)), v3(0.36, 0.02, 0.36), flat(206, 202, 200));
    m
}

/// The light on the printer.
pub fn signal(good: bool) -> Mesh {
    let mut m = Mesh::new();
    let paint = if good { lamp(110, 255, 160) } else { lamp(255, 60, 60) };
    m.block(START.add(v3(0.0, -0.005, 0.0)), v3(0.05, 0.02, 0.05), paint);
    m.block(START.add(v3(-0.1, -0.008, 0.0)), v3(0.1, 0.012, 0.08), paint);
    m
}

pub fn sheet() -> Mesh {
    let mut m = Mesh::new();
    m.block(v3(0.0, 0.0, 0.0), v3(0.28, 0.004, 0.2), flat(255, 255, 255));
    for i in 0..4 {
        m.block(v3(0.0, 0.003, -0.06 + i as f32 * 0.035), v3(0.2, 0.003, 0.01), flat(90, 90, 120));
    }
    m
}

/// A port in the switchboard, and the hooks where cables wait.
pub const PORT: Vec3 = v3(-0.06, 1.36, 0.34);
pub const HOOKS: [Vec3; 2] = [v3(-0.24, 1.02, 0.42), v3(0.02, 1.08, 0.42)];

fn cupboard(m: &mut Mesh) {
    for x in [-0.33f32, 0.33] {
        m.block(v3(x, 1.0, 0.0), v3(0.04, 2.0, 0.6), DARK);
    }
    m.block(v3(0.0, 1.98, 0.0), v3(0.7, 0.04, 0.6), DARK);
    m.block(v3(0.0, 0.04, 0.0), v3(0.7, 0.08, 0.6), DARK);
    m.block(v3(0.0, 1.0, -0.28), v3(0.66, 1.96, 0.03), DARK);
}

/// The cabinet all network cables lead to.
fn switchboard() -> Mesh {
    let mut m = Mesh::new();
    cupboard(&mut m);
    for (row, y) in [1.36f32, 1.62, 0.6].into_iter().enumerate() {
        m.block(v3(0.0, y, 0.1), v3(0.6, 0.14, 0.4), if row == 0 { BLUE } else { flat(70, 78, 104) });
        for i in 0..8 {
            let x = -0.24 + i as f32 * 0.06;
            m.block(v3(x, y - 0.0, 0.303), v3(0.042, 0.042, 0.006), flat(16, 14, 24));
            if x != PORT.x && !(row == 0 && i == 3) {
                m.block(v3(x, y + 0.045, 0.303), v3(0.02, 0.012, 0.006), lamp(110, 255, 160));
            }
        }
    }
    // Cables that are fine.
    for i in 0..8 {
        if i == 3 {
            continue;
        }
        let x = -0.24 + i as f32 * 0.06;
        let paint = [YELLOW, PINK, CRIMSON, GREEN][i % 4];
        let side = if i < 4 { -0.29 } else { 0.29 };
        m.tube(
            &[
                (v3(x, 1.36, 0.31), 0.011),
                (v3(x, 1.33, 0.38), 0.011),
                (v3((x + side) / 2.0, 1.45, 0.4), 0.011),
                (v3(x, 1.57, 0.38), 0.011),
                (v3(x, 1.62, 0.31), 0.011),
            ],
            6,
            paint,
        );
    }
    m.block(v3(0.0, 0.98, 0.32), v3(0.62, 0.03, 0.06), STEEL);
    m
}

/// On the table for repairs: a laptop on its back, where its battery goes, and
/// the laptop that waits for somebody new.
pub const PATIENT: (Vec3, f32) = (v3(0.76, 0.76, -0.13), PI / 2.0);
pub const BATTERY: Vec3 = v3(0.0, 0.034, 0.02);
pub const FRESH: Vec3 = v3(0.86, 0.778, 0.22);

fn repairs() -> Mesh {
    let mut m = Mesh::new();
    m.block(v3(0.19, 0.735, 0.0), v3(1.7, 0.05, 0.74), flat(226, 160, 100));
    for (x, z) in [(-0.6f32, -0.3f32), (-0.6, 0.3), (0.98, -0.3), (0.98, 0.3)] {
        m.pipe(v3(x, 0.0, z), v3(x, 0.72, z), 0.024, DARK);
    }
    m.add(&open_tower(false), TOWER.0, TOWER.1, 0.0, 1.0);
    m.block(v3(-0.2, 0.763, 0.26), v3(0.62, 0.006, 0.18), flat(48, 104, 190));
    m.block(v3(0.83, 0.763, -0.13), v3(0.4, 0.006, 0.44), flat(48, 104, 190));
    let mut l = Mesh::new();
    l.block(v3(0.0, 0.014, 0.0), v3(0.38, 0.024, 0.26), STEEL);
    l.block(v3(BATTERY.x, 0.0265, BATTERY.z), v3(0.21, 0.002, 0.1), DARK);
    for (x, z) in [(-0.17f32, -0.11f32), (0.17, -0.11), (-0.17, 0.11), (0.17, 0.11)] {
        l.ball(v3(x, 0.027, z), v3(0.012, 0.006, 0.012), 5, DARK);
    }
    m.add(&l, PATIENT.0, PATIENT.1, 0.0, 1.0);
    // Laptops that gave their good parts, each with its label, under the table.
    m.block(v3(0.45, 0.16, 0.0), v3(0.62, 0.3, 0.46), flat(214, 160, 100));
    for i in 0..5 {
        let x = 0.23 + i as f32 * 0.11;
        m.block(v3(x, 0.32, 0.0), v3(0.03, 0.3, 0.38), if i % 2 == 0 { STEEL } else { DARK });
        m.block(v3(x, 0.4, 0.194), v3(0.034, 0.06, 0.004), [YELLOW, PINK][i % 2]);
    }
    m
}

/// Where the access point goes, and the shelf where it waits.
pub const MOUNT: Vec3 = v3(0.0, 1.62, 0.13);
pub const SHELF: Vec3 = v3(0.06, 1.06, 0.2);

/// A piece of wall with a cable that ends in nothing yet.
fn wall() -> Mesh {
    let mut m = Mesh::new();
    m.block(v3(0.0, 1.2, 0.0), v3(1.24, 2.4, 0.1), flat(58, 92, 190));
    m.block(v3(0.0, 0.08, 0.0), v3(1.28, 0.16, 0.14), DARK);
    m.block(v3(0.0, 2.4, 0.0), v3(1.28, 0.06, 0.14), DARK);
    m.tube(&[(MOUNT.sub(v3(0.0, 0.0, 0.08)), 0.1), (MOUNT.sub(v3(0.0, 0.0, 0.04)), 0.1)], 18, STEEL);
    m.pipe(v3(0.0, 1.7, 0.06), v3(0.0, 2.4, 0.06), 0.014, YELLOW);
    m.block(v3(0.06, 0.93, 0.18), v3(0.5, 0.03, 0.28), CREAM);
    for x in [-0.12f32, 0.24] {
        m.pipe(v3(x, 0.92, 0.28), v3(x, 0.72, 0.06), 0.012, DARK);
    }
    m
}

/// A piece of cable, from the ground up, one metre long.
pub fn link() -> Mesh {
    let mut m = Mesh::new();
    m.tube(&[(v3(0.0, 0.0, 0.0), 0.012), (v3(0.0, 1.0, 0.0), 0.012)], 7, crate::mesh::TINTED);
    m
}

/// The door of an office, seen from its middle.
pub const DOOR: Vec3 = v3(-2.4, 0.08, 0.0);

/// One wing of a sliding glass door, seen from its middle.
pub fn door() -> Mesh {
    let mut m = Mesh::new();
    for x in [-0.42f32, 0.42] {
        m.block(v3(x, 1.25, 0.0), v3(0.06, 2.5, 0.05), STEEL);
    }
    for y in [0.04f32, 2.47] {
        m.block(v3(0.0, y, 0.0), v3(0.84, 0.07, 0.05), STEEL);
    }
    m.block(v3(0.28, 1.15, 0.05), v3(0.04, 0.5, 0.04), DARK);
    m
}

/// A ground floor behind glass, open to the eye, with a full floor above it.
fn office(m: &mut Mesh, wall: Paint, trim: Paint, inside: Paint) {
    m.block(v3(0.0, 0.04, -2.6), v3(9.6, 0.08, 5.4), flat(206, 178, 170));
    m.block(v3(0.0, 1.6, -5.15), v3(9.4, 3.2, 0.1), inside);
    for x in [-4.65f32, 4.65] {
        m.block(v3(x, 1.6, -2.6), v3(0.12, 3.2, 5.2), wall);
        m.block(v3(x * 0.985, 1.6, -2.6), v3(0.02, 3.1, 5.1), inside);
    }
    m.block(v3(0.0, 4.5, -2.6), v3(9.5, 2.6, 5.2), wall);
    m.block(v3(0.0, 3.22, 0.32), v3(9.8, 0.14, 1.0), trim);
    for x in [-3.0f32, 0.0, 3.0] {
        m.block(v3(x, 3.17, -2.4), v3(1.7, 0.05, 0.3), GLOW);
    }
    for x in [-4.6f32, -3.3, -1.5, 4.6] {
        m.block(v3(x, 1.6, 0.0), v3(0.09, 3.2, 0.09), STEEL);
    }
    m.block(v3(0.0, 2.62, 0.0), v3(9.2, 0.07, 0.07), STEEL);
    // A clock, a plant, and a path from the road.
    m.ball(v3(-0.6, 2.5, -5.08), v3(0.26, 0.26, 0.03), 9, CREAM);
    m.block(v3(-0.6, 2.58, -5.04), v3(0.025, 0.16, 0.01), DARK);
    m.block(v3(-0.54, 2.5, -5.04), v3(0.12, 0.025, 0.01), DARK);
    m.tube(&[(v3(-4.1, 0.08, -0.7), 0.17), (v3(-4.1, 0.5, -0.7), 0.24)], 10, CRIMSON);
    for i in 0..9 {
        leaf(m, v3(-4.1, 0.45, -0.7), i as f32 * 0.7, 0.7 + (i % 3) as f32 * 0.25, 0.75, 0.15, [LEAF, MOSS][i % 2]);
    }
    for i in 0..5 {
        m.block(v3(DOOR.x, 0.02, 0.75 + i as f32 * 0.72), v3(1.7, 0.05, 0.58), CREAM);
    }
}

/// Which corner of its logo a point of a sign shows; the last number picks the logo.
fn print(u: f32, v: f32, logo: u8) -> Paint {
    [(u * 255.0).round() as u8, (v * 255.0).round() as u8, logo, 0]
}

/// The company's name in front of its office: on the front, and by the road.
/// These are the real logos, so they are drawn as they are.
pub fn sign(chapter: usize) -> Mesh {
    let mut m = Mesh::new();
    let out = v3(0.0, 0.0, 1.0);
    let mut disc = |at: Vec3, r: f32| {
        let edge = |i: usize| {
            let (s, c) = (i as f32 / 48.0 * TAU).sin_cos();
            (at.add(v3(c * r, s * r, 0.0)), out, print(0.5 + c * 0.497, 0.5 - s * 0.497, 0))
        };
        for i in 0..48 {
            m.patch([(at, out, print(0.5, 0.5, 0)), edge(i), edge(i + 1)]);
        }
    };
    if chapter == 4 {
        disc(v3(0.0, 4.62, 0.2), 1.12);
        disc(BOARD.add(v3(0.0, 1.55, 0.09)), 0.6);
        return m;
    }
    // First the empty board, in the same white as the logo's own ground.
    let (front, road) = (v3(0.0, 4.6, 0.2), BOARD.add(v3(0.0, 1.5, 0.09)));
    let back = v3(0.0, 0.0, 0.012);
    // The university's coat of arms is less than half as wide as the others.
    let (row, wide, places) = match chapter {
        0 => (
            191,
            0.455,
            [
                (CREST.add(v3(0.0, 0.0, 0.1)), 3.7, 2.8, 3.3, 2.42),
                (GATEPOST.add(v3(0.0, 0.0, 0.09)), 1.7, 1.3, 1.5, 1.1),
            ],
        ),
        6 => (127, 1.0, [(front, 5.3, 1.9, 4.7, 1.57), (road, 2.2, 0.95, 1.9, 0.633)]),
        _ => (255, 1.0, [(front, 5.3, 1.9, 4.7, 1.57), (road, 2.2, 0.95, 1.9, 0.633)]),
    };
    for (at, w, h, ink) in places.into_iter().flat_map(|(at, w, h, x, y)| [(at.sub(back), w, h, 0.0), (at, x, y, 1.0)])
    {
        let (x, y) = (w / 2.0, h / 2.0);
        let c = [(-x, -y, 0.0, 1.0), (x, -y, wide, 1.0), (x, y, wide, 0.0), (-x, y, 0.0, 0.0)]
            .map(|(x, y, u, v)| (at.add(v3(x, y, 0.0)), out, print(u * ink, v * ink, row)));
        m.patch([c[0], c[1], c[2]]);
        m.patch([c[0], c[2], c[3]]);
    }
    m
}

/// Where the sign by the road stands.
const BOARD: Vec3 = v3(6.0, 0.0, 2.3);

/// The coat of arms over the entrance of the university, and at its path.
const CREST: Vec3 = v3(0.0, 5.75, 2.1);
const GATEPOST: Vec3 = v3(4.3, 1.75, 6.4);

/// What holds the logos: white boards on the front and by the road.
fn boards(m: &mut Mesh, chapter: usize) {
    let white = flat(255, 255, 255);
    if chapter == 0 {
        m.block(CREST, v3(3.7, 2.8, 0.17), white);
        m.block(GATEPOST, v3(1.7, 1.3, 0.14), white);
        for x in [-0.6f32, 0.6] {
            m.block(GATEPOST.add(v3(x, -0.9, -0.05)), v3(0.1, 1.7, 0.1), DARK);
        }
        return;
    }
    if chapter == 4 {
        let round = |m: &mut Mesh, at: Vec3, r: f32| {
            let front = at.add(v3(0.0, 0.0, 0.12));
            m.tube(&[(at, r), (front, r)], 40, white);
            let edge = |i: usize| {
                let (s, c) = (i as f32 / 40.0 * TAU).sin_cos();
                front.add(v3(c * r, s * r, 0.0))
            };
            for i in 0..40 {
                m.tri(front, edge(i), edge(i + 1), white);
            }
        };
        round(m, v3(0.0, 4.62, 0.05), 1.2);
        round(m, BOARD.add(v3(0.0, 1.55, -0.06)), 0.66);
    } else {
        m.block(v3(0.0, 4.6, 0.09), v3(5.3, 1.9, 0.18), white);
        m.block(BOARD.add(v3(0.0, 1.5, 0.0)), v3(2.2, 0.95, 0.14), white);
    }
    for x in [-0.4f32, 0.4] {
        m.block(BOARD.add(v3(x, 0.5, -0.05)), v3(0.09, 1.0, 0.09), DARK);
    }
}

/// Width of a big leaf, its height and how far it leans forward, from base to tip.
fn outline(t: f32) -> (f32, f32, f32) {
    (1.7 * (t * PI).sin().max(0.0).powf(0.8) * (1.15 - 0.5 * t), 1.0 + t * 4.2, 0.5 * (t * 2.4).sin())
}

/// The sick spots of a big leaf: across, along, size.
const SPOTS: [(f32, f32, f32); 5] =
    [(-0.5, 0.35, 0.3), (0.45, 0.5, 0.36), (-0.35, 0.65, 0.22), (0.3, 0.25, 0.2), (-0.65, 0.5, 0.18)];

/// Where the spots are on a leaf of size 1, and how large.
pub fn spots() -> [(Vec3, f32); 5] {
    SPOTS.map(|(x, t, r)| {
        let (wide, up, lean) = outline(t);
        (v3(x * wide, up, lean - x.abs() * wide * 0.28), r)
    })
}

pub fn giant_leaf(m: &mut Mesh, at: Vec3, size: f32, paint: Paint, sick: bool) {
    let rows: Vec<Vec<Vec3>> = (0..=10)
        .map(|i| {
            let (wide, up, lean) = outline(i as f32 / 10.0);
            (-3..=3)
                .map(|j| {
                    let x = j as f32 / 3.0;
                    at.add(v3(x * wide, up, lean - x.abs() * wide * 0.28).scale(size))
                })
                .collect()
        })
        .collect();
    m.sheet(&rows, false, paint);
    let spine: Vec<_> = (-2..=10)
        .map(|i| {
            let (_, up, lean) = outline((i as f32 / 10.0).max(0.0));
            let up = if i < 0 { (i as f32 + 2.0) * 0.5 } else { up };
            (at.add(v3(0.0, up, lean + 0.03).scale(size)), 0.09 * size * (1.1 - i.max(0) as f32 / 10.0))
        })
        .collect();
    m.tube(&spine, 5, flat(226, 240, 150));
    for i in 2..9 {
        let (wide, up, lean) = outline(i as f32 / 10.0);
        for x in [-0.8f32, 0.8] {
            let tip = v3(x * wide, up + 0.42, lean - x.abs() * wide * 0.28 + 0.03);
            m.tube(
                &[(at.add(v3(0.0, up, lean + 0.03).scale(size)), 0.035 * size), (at.add(tip.scale(size)), 0.01 * size)],
                4,
                flat(226, 240, 150),
            );
        }
    }
    if sick {
        for (spot, r) in spots() {
            m.ball(at.add(spot.scale(size)), v3(r, r * 0.9, 0.09).scale(size), 6, flat(150, 62, 30));
            m.ball(at.add(spot.add(v3(0.0, 0.0, 0.05)).scale(size)), v3(r * 0.5, r * 0.45, 0.09).scale(size), 5, DARK);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_model_is_solid_and_affordable() {
        let props = [rickshaw(), wheel(), fan(), puff(), spark(), bouquet(), alive(), signal(true), sheet(), link()];
        let props = props.into_iter().chain([door(), sign(0), sign(4), sign(6), sign(7)]);
        let props = props.chain(THINGS.map(thing)).chain(SHOWS.map(show)).chain((0..LINES).map(line));
        let models = props.chain((0..10).flat_map(|i| [cargo(i.min(8)), landmark(i)]));
        for (i, m) in models.chain(PLANTS.map(plant)).enumerate() {
            assert!(m.len() > 0 && m.len() % 3 == 0 && m.len() < 40_000, "model {i}: {}", m.len());
            let broken = |v: f32| !v.is_finite();
            assert!(
                m.triangles().all(|(t, _)| t.iter().all(|p| !broken(p.x) && !broken(p.y) && !broken(p.z))),
                "model {i}"
            );
        }
    }

    #[test]
    fn small_flowers_stay_cheap() {
        for kind in [Plant::Marigold, Plant::Daisy, Plant::Hibiscus, Plant::Kash, Plant::Grass] {
            assert!(plant(kind).len() <= 440, "{kind:?}: {}", plant(kind).len());
        }
    }
}
