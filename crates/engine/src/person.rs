//! Abdullah, sculpted after the portrait on the page: round glasses, a full
//! beard, short hair, a maroon shirt with rolled sleeves. Each part hangs from
//! its joint: torso and head grow up from it, arms and legs hang down.

use crate::figure::{Part, ARM, LEG};
use crate::math::{v3, Vec3};
use crate::mesh::{flat, Mesh, Paint};
use crate::sculpt::{carve, cast, chain, curve, egg, limb, melt, step, Clay};
use std::f32::consts::{PI, TAU};

/// An alpha of 64 gives smooth, soft shading instead of printed dots.
const fn soft(r: u8, g: u8, b: u8) -> Paint {
    [r, g, b, 64]
}
const SKIN: Paint = soft(204, 142, 102);
/// Cloth has its own alpha: other people wear it in their own colour.
const SHIRT: Paint = [142, 28, 62, 72]; // must match ride.vert
const SEAM: Paint = [104, 16, 44, 72];
const JEANS: Paint = soft(58, 72, 124);
const HAIR: Paint = soft(30, 23, 25);
const SOLE: Paint = soft(238, 232, 222);
const SHOE: Paint = soft(250, 246, 238);
const FRAME: Paint = soft(72, 40, 30);
const GOLD: Paint = soft(226, 176, 100);
const STEEL: Paint = flat(170, 178, 196);
const DARK: Paint = soft(34, 28, 36);

fn blend(a: Paint, b: Paint, t: f32) -> Paint {
    let t = t.clamp(0.0, 1.0);
    std::array::from_fn(|i| if i == 3 { a[3] } else { (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t) as u8 })
}

/// The head is measured in half face widths, from between the eyes.
const HEAD: f32 = 0.094;
const EYES: Vec3 = v3(0.0, 0.215, -0.035);

/// The head without its features; hair and beard grow on it.
fn skull(p: Vec3) -> f32 {
    let p = v3(p.x.abs(), p.y, p.z);
    let dome = egg(p, v3(0.0, 0.4, 0.2), v3(1.0, 1.1, 1.22));
    let face = egg(p, v3(0.0, -0.35, -0.2), v3(0.88, 1.1, 0.82));
    let jaw = egg(p, v3(0.0, -0.9, -0.26), v3(0.68, 0.56, 0.64));
    melt(melt(dome, face, 0.35), jaw, 0.3)
}

fn neck(p: Vec3) -> f32 {
    limb(p, v3(0.0, -0.9, 0.22), v3(0.0, -2.5, 0.42), 0.6, 0.62)
}

fn face(p: Vec3) -> f32 {
    let q = v3(p.x.abs(), p.y, p.z);
    let mut d = skull(p);
    d = melt(d, limb(q, v3(0.12, 0.24, -0.95), v3(0.6, 0.27, -0.78), 0.1, 0.08), 0.16);
    d = melt(d, egg(q, v3(0.52, -0.36, -0.7), v3(0.28, 0.22, 0.26)), 0.22);
    d = carve(d, egg(q, v3(0.43, -0.01, -1.12), v3(0.27, 0.17, 0.24)), 0.16);
    // The nose: bridge, tip and wings.
    d = melt(d, limb(q, v3(0.0, 0.12, -0.98), v3(0.0, -0.34, -1.2), 0.085, 0.12), 0.13);
    d = melt(d, egg(q, v3(0.0, -0.39, -1.22), v3(0.15, 0.125, 0.14)), 0.07);
    d = melt(d, egg(q, v3(0.155, -0.44, -1.09), v3(0.085, 0.08, 0.11)), 0.06);
    d = carve(d, egg(q, v3(0.075, -0.52, -1.16), v3(0.045, 0.04, 0.06)), 0.03);
    // Lips, closed in half a smile.
    let lift = 0.09 * (q.x / 0.3) * (q.x / 0.3);
    let l = v3(q.x, q.y - lift, q.z);
    d = melt(d, egg(l, v3(0.0, -0.75, -0.97), v3(0.29, 0.075, 0.12)), 0.05);
    d = melt(d, egg(l, v3(0.0, -0.89, -0.94), v3(0.24, 0.085, 0.13)), 0.05);
    d = carve(d, egg(l, v3(0.0, -0.815, -1.09), v3(0.3, 0.018, 0.09)), 0.035);
    d = melt(d, egg(q, v3(0.0, -1.24, -0.74), v3(0.26, 0.2, 0.2)), 0.2);
    // Ears.
    let ear = egg(q, v3(1.03, -0.28, 0.1), v3(0.1, 0.36, 0.21));
    let ear = carve(ear, egg(q, v3(1.13, -0.24, 0.06), v3(0.07, 0.23, 0.12)), 0.05);
    d = melt(d, ear, 0.08);
    melt(d, neck(p), 0.25)
}

fn complexion(p: Vec3) -> Paint {
    let x = p.x.abs();
    let near = |c: Vec3, s: Vec3| 1.0 - step(0.35, 1.0, (egg(v3(x, p.y, p.z), c, s) / s.x.min(s.y) + 1.0).max(0.0));
    let mut c = SKIN;
    c = blend(c, soft(226, 164, 122), 0.7 * step(0.35, 0.9, p.y));
    c = blend(c, soft(206, 120, 88), 0.5 * near(v3(0.55, -0.4, -0.85), v3(0.45, 0.35, 0.5)));
    c = blend(c, soft(214, 140, 104), 0.6 * near(v3(0.0, -0.38, -1.2), v3(0.3, 0.3, 0.3)));
    c = blend(c, soft(150, 92, 68), 0.65 * near(v3(0.43, 0.0, -0.95), v3(0.36, 0.24, 0.4)));
    let lift = 0.09 * (x / 0.3) * (x / 0.3);
    let lips = step(0.1, 0.045, (p.y - lift + 0.82).abs() - 0.05) * step(0.33, 0.26, x) * step(-0.85, -0.93, p.z);
    c = blend(c, soft(176, 94, 82), lips);
    // The shadow of the beard on the skin beside it.
    c = blend(c, soft(120, 82, 66), 0.6 * step(0.14, 0.0, p.y - beard_line(x, p.z)) * step(0.3, 0.1, p.z));
    c
}

/// How high the beard reaches, from chin to sideburns.
fn beard_line(x: f32, z: f32) -> f32 {
    let front =
        curve(&[(0.0, -1.06), (0.14, -1.12), (0.26, -1.22), (0.55, -1.1), (0.72, -0.86), (0.84, -0.5), (0.95, 0.1)], x);
    // Seen from the side the sideburn is what counts.
    let side = curve(&[(-0.75, -1.2), (-0.52, -0.62), (-0.36, 0.0), (-0.2, 0.25)], z);
    front.max(side.min(curve(&[(0.5, -1.2), (0.8, 0.25)], x)))
}

fn curls(p: Vec3, size: f32) -> f32 {
    (p.x * 15.0 + (p.y * 7.0).sin()).sin() * (p.y * 14.0 + 1.0).sin() * (p.z * 13.0 + p.x * 4.0).sin() * size
}

fn beard(p: Vec3) -> f32 {
    let q = v3(p.x.abs(), p.y, p.z);
    let thick = curve(&[(-1.4, 0.2), (-0.9, 0.12), (-0.2, 0.05), (0.2, 0.035)], p.y);
    let mut d = skull(p) - thick;
    d = melt(d, egg(q, v3(0.0, -1.42, -0.46), v3(0.7, 0.62, 0.56)), 0.25);
    d = carve(d, (beard_line(q.x, p.z) - p.y) * 0.8, 0.08);
    d = carve(d, 0.05 - p.z, 0.06);
    d -= curls(p, 0.035);
    // The moustache frames the mouth.
    let hairs = [
        (v3(0.05, -0.61, -1.06), 0.05),
        (v3(0.24, -0.645, -1.01), 0.066),
        (v3(0.42, -0.76, -0.9), 0.066),
        (v3(0.48, -0.95, -0.82), 0.05),
        (v3(0.47, -1.18, -0.76), 0.06),
    ];
    d.min(chain(q, &hairs) - curls(p, 0.018))
}

/// Combed to the side, short at the temples.
fn hair(p: Vec3) -> f32 {
    let q = v3(p.x.abs(), p.y, p.z);
    let line = curve(
        &[(-1.0, 1.0), (-0.72, 0.86), (-0.5, 0.2), (-0.3, 0.0), (-0.1, 0.12), (0.2, 0.05), (0.45, -0.75), (1.4, -1.15)],
        p.z,
    );
    let line = line.max(2.96 * step(0.92, 0.62, q.x) * step(-0.45, -0.7, p.z) - 2.0);
    let thick = curve(&[(-0.8, 0.02), (0.1, 0.04), (0.7, 0.1), (1.2, 0.17)], p.y);
    let strands = 0.02 * (p.x * 9.0 - p.z * 16.0 + (p.y * 5.0).sin()).sin() * step(0.5, 1.0, p.y);
    let mut d = melt(skull(p), neck(p), 0.25) - thick - strands;
    d = melt(d, egg(p, v3(0.12, 1.24, -0.3), v3(0.78, 0.36, 0.74)) - strands, 0.2);
    d = carve(d, (line - p.y) * -0.8, 0.07);
    let brow = [(v3(0.17, 0.255, -1.05), 0.055), (v3(0.44, 0.32, -1.0), 0.062), (v3(0.74, 0.21, -0.81), 0.035)];
    d.min(chain(q, &brow))
}

fn head(m: &mut Mesh) {
    let mut h = Mesh::new();
    let clay = Clay { low: v3(-1.25, -2.4, -1.5), high: v3(1.25, 1.65, 1.6), cell: 0.072, depth: 0.16 };
    cast(&mut h, &clay, 1.0, face, complexion);
    let white = soft(246, 238, 228);
    for x in [-1.0f32, 1.0] {
        // Eyes, half under their lids, looking a little down.
        let eye = v3(x * 0.43, 0.0, -0.83);
        h.ball(eye, v3(0.19, 0.19, 0.19), 14, white);
        h.ball(eye.add(v3(0.0, -0.012, -0.115)), v3(0.088, 0.088, 0.085), 10, soft(74, 42, 28));
        h.ball(eye.add(v3(0.0, -0.012, -0.142)), v3(0.045, 0.045, 0.065), 8, soft(14, 10, 12));
        h.ball(eye.add(v3(0.03, 0.03, -0.2)), v3(0.014, 0.014, 0.008), 5, flat(255, 255, 255));
        h.bowl(eye, v3(0.212, 0.207, 0.212), 0.0, 0.405, 14, soft(166, 106, 78));
        h.bowl(eye, v3(0.206, 0.204, 0.206), 0.64, 1.0, 14, soft(182, 120, 88));
        let lash: Vec<(Vec3, f32)> = (0..=8)
            .map(|i| {
                let a = (0.12 + i as f32 / 8.0 * 0.76) * PI;
                (eye.add(v3(a.cos() * 0.204, 0.06, -a.sin() * 0.204)), 0.013)
            })
            .collect();
        h.tube(&lash, 5, HAIR);
    }
    m.add(&h, EYES, 0.0, 0.0, HEAD);
}

fn glasses(m: &mut Mesh) {
    let mut h = Mesh::new();
    for x in [-1.0f32, 1.0] {
        // Round tortoiseshell glasses on a gold bridge.
        let glass = v3(x * 0.455, -0.035, -1.2);
        h.hoop(glass, 0.325, 0.024, 30, FRAME);
        h.hoop(glass.add(v3(0.0, 0.0, 0.012)), 0.3, 0.01, 30, GOLD);
        h.tube(
            &[
                (v3(x * 0.78, 0.04, -1.18), 0.022),
                (v3(x * 0.98, 0.05, -1.06), 0.02),
                (v3(x * 1.05, 0.05, -0.3), 0.018),
                (v3(x * 1.06, 0.03, 0.12), 0.018),
                (v3(x * 1.02, -0.2, 0.3), 0.016),
            ],
            6,
            GOLD,
        );
    }
    let bridge: Vec<(Vec3, f32)> = (0..=6)
        .map(|i| {
            let t = i as f32 / 6.0;
            (v3(-0.15 + 0.3 * t, 0.03 + 0.07 * (t * PI).sin(), -1.2 - 0.05 * (t * PI).sin()), 0.017)
        })
        .collect();
    h.tube(&bridge, 6, GOLD);
    m.add(&h, EYES, 0.0, 0.0, HEAD);
}

/// A headscarf that falls over the shoulders. The brows come with it, as
/// they come with the hair of others.
fn hijab(m: &mut Mesh) {
    fn brows(p: Vec3) -> f32 {
        let q = v3(p.x.abs(), p.y, p.z);
        chain(q, &[(v3(0.17, 0.255, -1.05), 0.045), (v3(0.44, 0.32, -1.0), 0.05), (v3(0.74, 0.21, -0.81), 0.03)])
    }
    fn scarf(p: Vec3) -> f32 {
        let q = v3(p.x.abs(), p.y, p.z);
        let folds = 0.03 * (p.y * 5.0 + p.x * 3.4 + (p.z * 2.6).sin() * 1.4).sin() * step(-0.6, -1.6, p.y);
        let mut d = egg(q, v3(0.0, 0.22, 0.22), v3(1.3, 1.36, 1.4));
        d = melt(d, egg(q, v3(0.0, -1.25, 0.12), v3(1.0, 0.95, 1.05)), 0.3);
        d = melt(d, egg(q, v3(0.0, -2.75, 0.1), v3(1.95, 1.05, 1.5)), 0.7) + folds;
        d = carve(d, egg(q, v3(0.0, -0.36, -1.3), v3(0.84, 1.14, 1.12)), 0.08);
        d.min(brows(p))
    }
    let mut h = Mesh::new();
    let clay = Clay { low: v3(-2.2, -4.0, -1.75), high: v3(2.2, 1.85, 1.85), cell: 0.1, depth: 0.2 };
    cast(&mut h, &clay, 1.0, scarf, |p| if brows(p) < 0.04 { HAIR } else { SHIRT });
    m.add(&h, EYES, 0.0, 0.0, HEAD);
}

fn grown(m: &mut Mesh, shape: fn(Vec3) -> f32, low: Vec3, high: Vec3) {
    let mut h = Mesh::new();
    let clay = Clay { low, high, cell: 0.078, depth: 0.12 };
    // Light catches some strands more than others.
    let strands = |p: Vec3| {
        let shine = 0.5 + 0.5 * (p.x * 21.0 - p.z * 17.0 + p.y * 9.0 + (p.y * 13.0).sin()).sin();
        blend(HAIR, soft(74, 58, 58), shine * 0.45)
    };
    cast(&mut h, &clay, 1.0, shape, strands);
    m.add(&h, EYES, 0.0, 0.0, HEAD);
}

fn shirt(p: Vec3) -> f32 {
    let q = v3(p.x.abs(), p.y, p.z);
    let mut d = egg(q, v3(0.0, 0.31, 0.005), v3(0.178, 0.21, 0.118));
    d = melt(d, egg(q, v3(0.07, 0.34, -0.05), v3(0.09, 0.08, 0.07)), 0.05);
    d = melt(d, egg(q, v3(0.0, 0.1, -0.005), v3(0.162, 0.2, 0.122)), 0.08);
    d = melt(d, limb(q, v3(0.0, 0.435, 0.01), v3(0.17, 0.415, 0.005), 0.07, 0.062), 0.05);
    d = melt(d, limb(q, v3(0.0, 0.43, 0.01), v3(0.0, 0.5, 0.004), 0.085, 0.068), 0.05);
    // The hem hangs loose over the belt.
    let folds = 0.0035 * (p.y * 70.0 + p.x * 26.0 + (p.x * 19.0).sin() * 1.6).sin() * step(0.3, 0.08, p.y);
    carve(d + folds - 0.006 - 0.012 * step(0.1, -0.04, p.y), p.y + 0.055, 0.012).max(p.y - 0.508)
}

/// The point of the shirt's front at this height, lifted a little.
fn on_shirt(x: f32, y: f32, lift: f32) -> Vec3 {
    let (mut out, mut inside) = (-0.25, 0.0);
    for _ in 0..14 {
        let middle = (out + inside) / 2.0;
        if shirt(v3(x, y, middle)) > 0.0 {
            out = middle;
        } else {
            inside = middle;
        }
    }
    v3(x, y, inside - lift)
}

fn torso(m: &mut Mesh) {
    let shape = |p: Vec3| {
        let q = v3(p.x.abs(), p.y, p.z);
        let legs = limb(q, v3(0.08, -0.03, 0.0), v3(0.09, -0.08, 0.0), 0.08, 0.084);
        shirt(p).min(melt(egg(q, v3(0.0, -0.02, 0.005), v3(0.155, 0.11, 0.118)), legs, 0.05))
    };
    let clay = Clay { low: v3(-0.26, -0.2, -0.17), high: v3(0.26, 0.58, 0.17), cell: 0.0135, depth: 0.03 };
    cast(m, &clay, 1.0, shape, |p| if p.y < -0.052 { JEANS } else { SHIRT });

    // The strip with the buttons.
    let strip = |x0: f32, x1: f32, lift: f32| -> Vec<Vec<Vec3>> {
        (0..=16)
            .map(|i| {
                let y = -0.05 + i as f32 / 16.0 * 0.44;
                [x0, (x0 + x1) / 2.0, x1].map(|x| on_shirt(x, y, lift)).to_vec()
            })
            .collect()
    };
    m.sheet(&strip(-0.0175, 0.0175, 0.0014), false, SEAM);
    m.sheet(&strip(-0.0155, 0.0155, 0.0028), false, SHIRT);
    for i in 0..5 {
        m.ball(on_shirt(0.0, 0.345 - i as f32 * 0.08, 0.003), v3(0.0062, 0.0062, 0.0035), 6, soft(236, 214, 206));
    }
    // The open neck.
    let open: Vec<Vec<Vec3>> = (0..=8)
        .map(|i| {
            let y = 0.376 + i as f32 / 8.0 * 0.13;
            (0..=6).map(|j| on_shirt((j as f32 / 3.0 - 1.0) * (y - 0.375) * 0.52, y, 0.004)).collect()
        })
        .collect();
    m.sheet(&open, false, soft(190, 128, 92));

    // The collar: a band around the neck, folded over, and two points.
    let band: Vec<Vec<Vec3>> = [(0.45, 0.078), (0.512, 0.076), (0.519, 0.081), (0.512, 0.088), (0.462, 0.106)]
        .map(|(y, r)| {
            (0..=28)
                .map(|i| {
                    let (s, c) = (0.42 + (TAU - 0.84) * i as f32 / 28.0).sin_cos();
                    // Higher at the back than at the throat.
                    v3(s * r, y - 0.014 * c, 0.004 - c * r)
                })
                .collect()
        })
        .to_vec();
    m.sheet(&band, false, SHIRT);
    let cloth = blend(SHIRT, soft(186, 52, 90), 0.35);
    for x in [-1.0f32, 1.0] {
        // From the band to the edge, and from the throat to the shoulder.
        let (inner, outer) = ([(0.034, 0.5), (0.062, 0.386)], [(0.082, 0.5), (0.122, 0.434)]);
        for (lift, paint) in [(0.0045, SEAM), (0.009, cloth)] {
            let grow = if paint == SEAM { 0.004 } else { 0.0 };
            let rows: Vec<Vec<Vec3>> = (0..=5)
                .map(|i| {
                    let v = i as f32 / 5.0;
                    let edge =
                        |e: [(f32, f32); 2]| (e[0].0 + (e[1].0 - e[0].0) * v, e[0].1 + (e[1].1 - grow - e[0].1) * v);
                    let (a, b) = (edge(inner), edge(outer));
                    (0..=5)
                        .map(|j| {
                            let u = j as f32 / 5.0;
                            let flat = on_shirt(x * (a.0 + (b.0 - a.0) * u), a.1 + (b.1 - a.1) * u, lift);
                            // It leaves the band before it lies on the chest.
                            flat.add(v3(0.0, 0.0, -0.012 * (v * PI).sin()))
                        })
                        .collect()
                })
                .collect();
            m.sheet(&rows, false, paint);
        }
    }
}

/// A ring of cloth around an arm or a leg.
fn cuff(m: &mut Mesh, y: f32, radius: f32, thick: f32, paint: Paint) {
    let rows: Vec<Vec<Vec3>> = (0..=20)
        .map(|i| {
            let (s, c) = (i as f32 / 20.0 * TAU).sin_cos();
            (0..7)
                .map(|j| {
                    let (t, d) = (j as f32 / 7.0 * TAU).sin_cos();
                    let r = radius + d * thick * 0.6;
                    v3(c * r, y + t * thick, s * r)
                })
                .collect()
        })
        .collect();
    m.sheet(&rows, true, paint);
}

/// Four fingers around a handle, and a thumb. `side` is 1 for the right hand.
fn hand(m: &mut Mesh, side: f32) {
    let shape = |p: Vec3| {
        let p = v3(p.x * side, p.y + ARM, p.z);
        let mut d = egg(p, v3(0.012, 0.012, 0.0), v3(0.02, 0.05, 0.043));
        d = melt(d, limb(p, v3(0.002, 0.045, 0.0), v3(0.0, 0.1, 0.0), 0.024, 0.029), 0.03);
        for i in 0..4 {
            let z = -0.031 + i as f32 * 0.0205;
            let long = [0.94, 1.0, 0.95, 0.82][i];
            let finger = [
                (v3(0.016, -0.026, z), 0.0115),
                (v3(0.013, -0.026 - 0.036 * long, z), 0.0108),
                (v3(-0.012, -0.03 - 0.042 * long, z), 0.0102),
                (v3(-0.027, -0.026 - 0.022 * long, z), 0.0092),
            ];
            d = melt(d, chain(p, &finger), 0.007);
        }
        let thumb =
            [(v3(0.004, 0.026, -0.03), 0.016), (v3(-0.012, -0.004, -0.05), 0.0135), (v3(-0.026, -0.03, -0.045), 0.011)];
        melt(d, chain(p, &thumb), 0.012)
    };
    let paint = |p: Vec3| blend(SKIN, soft(196, 124, 92), step(-0.02, -0.07, p.y + ARM));
    let clay =
        Clay { low: v3(-0.06, -ARM - 0.095, -0.085), high: v3(0.06, -ARM + 0.1, 0.06), cell: 0.0068, depth: 0.012 };
    cast(m, &clay, 1.0, shape, paint);
}

fn forearm(m: &mut Mesh, side: f32) {
    let shape = |p: Vec3| {
        let arm = chain(
            p,
            &[
                (v3(0.0, 0.0, 0.0), 0.046),
                (v3(side * 0.004, -0.07, 0.004), 0.046),
                (v3(0.0, -0.17, 0.0), 0.034),
                (v3(0.0, -ARM + 0.06, 0.0), 0.028),
            ],
        );
        arm.min(limb(p, v3(0.0, 0.01, 0.0), v3(0.0, -0.03, 0.0), 0.056, 0.055))
    };
    let paint = |p: Vec3| if p.y > -0.05 { SHIRT } else { SKIN };
    let clay = Clay { low: v3(-0.08, -ARM + 0.04, -0.08), high: v3(0.08, 0.08, 0.08), cell: 0.0095, depth: 0.018 };
    cast(m, &clay, 1.0, shape, paint);
    // The sleeve, rolled up twice.
    cuff(m, -0.036, 0.054, 0.018, SHIRT);
    cuff(m, -0.062, 0.053, 0.017, blend(SHIRT, soft(186, 52, 90), 0.3));
    hand(m, side);
    if side < 0.0 {
        // His watch.
        let y = -ARM + 0.085;
        m.tube(&[(v3(0.0, y + 0.012, 0.0), 0.0345), (v3(0.0, y - 0.012, 0.0), 0.0345)], 22, DARK);
        m.ball(v3(-0.034, y, 0.0), v3(0.008, 0.018, 0.018), 9, STEEL);
        m.ball(v3(-0.037, y, 0.0), v3(0.0075, 0.0145, 0.0145), 9, soft(30, 44, 80));
    }
}

fn upper_arm(m: &mut Mesh) {
    let shape = |p: Vec3| {
        let folds = 0.0028 * (p.y * 95.0 + p.x * 40.0 + (p.z * 45.0).sin()).sin() * step(-0.06, -0.2, p.y);
        chain(p, &[(v3(0.0, 0.0, 0.0), 0.069), (v3(0.0, -0.1, 0.0), 0.062), (v3(0.0, -ARM, 0.0), 0.055)]) + folds
    };
    let clay = Clay { low: v3(-0.09, -ARM - 0.075, -0.09), high: v3(0.09, 0.09, 0.09), cell: 0.0115, depth: 0.02 };
    cast(m, &clay, 1.0, shape, |_| SHIRT);
}

fn thigh(m: &mut Mesh) {
    let shape = |p: Vec3| {
        let folds = 0.003 * (p.y * 80.0 + p.x * 30.0).sin() * step(-0.24, -0.4, p.y);
        chain(
            p,
            &[
                (v3(0.0, -0.01, 0.0), 0.076),
                (v3(0.0, -0.1, 0.0), 0.086),
                (v3(0.0, -0.18, -0.006), 0.082),
                (v3(0.0, -LEG, 0.0), 0.064),
            ],
        ) + folds
    };
    let clay = Clay { low: v3(-0.12, -LEG - 0.09, -0.12), high: v3(0.12, 0.12, 0.12), cell: 0.0145, depth: 0.025 };
    cast(m, &clay, 1.0, shape, |_| JEANS);
}

fn shin(m: &mut Mesh) {
    let ground = -LEG;
    let leg = |p: Vec3| {
        let folds = 0.0035 * (p.y * 95.0 + p.z * 25.0).sin() * step(ground + 0.22, ground + 0.08, p.y);
        let d = chain(
            p,
            &[(v3(0.0, 0.0, 0.0), 0.064), (v3(0.0, -0.13, 0.012), 0.062), (v3(0.0, ground + 0.06, 0.006), 0.056)],
        );
        carve(d + folds, p.y - ground - 0.062, 0.01)
    };
    let clay = Clay { low: v3(-0.09, ground + 0.03, -0.09), high: v3(0.09, 0.09, 0.1), cell: 0.0135, depth: 0.025 };
    cast(m, &clay, 1.0, leg, |p| blend(JEANS, soft(96, 112, 164), step(ground + 0.085, ground + 0.07, p.y)));

    let shoe = |p: Vec3| {
        let upper = [
            (v3(0.0, ground + 0.062, 0.03), 0.045),
            (v3(0.0, ground + 0.05, -0.06), 0.043),
            (v3(0.0, ground + 0.036, -0.135), 0.036),
        ];
        let d = chain(p, &upper);
        let d = melt(d, limb(p, v3(0.0, ground + 0.06, 0.02), v3(0.0, ground + 0.1, 0.012), 0.042, 0.04), 0.03);
        let sole = chain(
            p,
            &[
                (v3(0.0, ground + 0.02, 0.035), 0.048),
                (v3(0.0, ground + 0.02, -0.06), 0.045),
                (v3(0.0, ground + 0.02, -0.14), 0.041),
            ],
        );
        let sole = carve(carve(sole, p.y - ground - 0.002, 0.006), ground + 0.03 - p.y, 0.006);
        carve(d, p.y - ground - 0.02, 0.01).min(sole)
    };
    let paint = |p: Vec3| {
        let heel = step(0.03, 0.05, p.z) * step(ground + 0.03, ground + 0.036, p.y);
        if p.y < ground + 0.029 {
            SOLE
        } else {
            blend(SHOE, SHIRT, heel)
        }
    };
    let clay =
        Clay { low: v3(-0.065, ground - 0.02, -0.2), high: v3(0.065, ground + 0.15, 0.1), cell: 0.0088, depth: 0.018 };
    cast(m, &clay, 1.0, shoe, paint);
    for i in 0..4 {
        let z = -0.03 - i as f32 * 0.02;
        let y = ground + 0.093 - i as f32 * 0.0055;
        m.pipe(v3(-0.02, y, z), v3(0.02, y, z), 0.0035, soft(190, 184, 176));
    }
}

pub fn body(part: Part) -> Mesh {
    let mut m = Mesh::new();
    match part {
        Part::Torso => torso(&mut m),
        Part::Head => head(&mut m),
        Part::Glasses => glasses(&mut m),
        Part::Hijab => hijab(&mut m),
        // Long sleeves, for who wears them.
        Part::Sleeve => m.tube(
            &[(v3(0.0, 0.02, 0.0), 0.058), (v3(0.0, -0.1, 0.0), 0.057), (v3(0.0, -ARM + 0.055, 0.0), 0.047)],
            20,
            SHIRT,
        ),
        Part::Hair => grown(&mut m, hair, v3(-1.3, -1.2, -1.35), v3(1.3, 1.9, 1.75)),
        Part::Beard => grown(&mut m, beard, v3(-1.15, -2.25, -1.3), v3(1.15, 0.45, 0.3)),
        Part::Arm => upper_arm(&mut m),
        Part::Left => forearm(&mut m, -1.0),
        Part::Right => forearm(&mut m, 1.0),
        Part::Thigh => thigh(&mut m),
        Part::Shin => shin(&mut m),
        Part::Toolbox => {
            let (box_, trim) = (flat(255, 200, 40), flat(34, 20, 34));
            m.tube(
                &[
                    (v3(0.0, -0.13, 0.11), 0.01),
                    (v3(0.0, -0.05, 0.08), 0.012),
                    (v3(0.0, -0.05, -0.08), 0.012),
                    (v3(0.0, -0.13, -0.11), 0.01),
                ],
                7,
                trim,
            );
            m.block(v3(0.0, -0.215, 0.0), v3(0.17, 0.17, 0.38), box_);
            m.block(v3(0.0, -0.135, 0.0), v3(0.18, 0.025, 0.39), trim);
            for z in [-0.1f32, 0.1] {
                m.block(v3(0.09, -0.155, z), v3(0.012, 0.05, 0.04), STEEL);
            }
        }
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_part_is_solid_and_affordable() {
        let mut total = 0;
        for part in crate::figure::PARTS {
            let m = body(part);
            assert!(m.len() > 0 && m.len() < 70_000, "{part:?}: {}", m.len());
            assert!(m.triangles().all(|(t, _)| t.iter().all(|p| p.dot(*p).is_finite())), "{part:?}");
            total += m.len();
        }
        assert!(total < 285_000, "{total}");
    }
}
