//! What stands where in the port, and how it moves.

use crate::math::{lerp, ramp, v3, Vec3};
use content::PROJECTS;

/// Floats per instance: position 3, size 3, colour 3, material, label, glow.
pub const STRIDE: usize = 12;

pub const BOX: Vec3 = v3(5.0, 1.25, 1.2);
pub const STACK_Z: f32 = 8.0;
pub const STACK_SPACING: f32 = 14.0;
/// Lamp posts stand between the stacks and light the yard at night.
pub const LAMPS: [Vec3; 4] = [v3(-21.0, 11.0, 5.0), v3(-7.0, 11.0, 5.0), v3(7.0, 11.0, 5.0), v3(21.0, 11.0, 5.0)];

const PLAIN: f32 = 0.0;
const CONTAINER: f32 = 1.0;
const GROUND: f32 = 2.0;
const WATER: f32 = 3.0;
const LAMP: f32 = 4.0;
pub const HULL: f32 = 5.0;
const WINDOWS: f32 = 6.0;

/// Kept right of centre, so the headline has open sky behind it.
const CRANE_X: f32 = 4.0;
const PARKED_X: f32 = 18.0;
const DECK_Y: f32 = 2.6;
const VEHICLE_Z: f32 = -1.0;
const CYCLE: f32 = 13.0;
const SLOTS: usize = 10;

const PAINTS: [[u8; 3]; 7] =
    [[15, 118, 104], [214, 84, 38], [28, 88, 160], [104, 128, 34], [142, 38, 68], [212, 214, 208], [58, 78, 92]];

pub fn linear(c: [u8; 3]) -> [f32; 3] {
    c.map(|v| (v as f32 / 255.0).powf(2.2))
}

pub fn stack_x(project: usize) -> f32 {
    (project as f32 - (PROJECTS.len() as f32 - 1.0) / 2.0) * STACK_SPACING
}

/// Resting centre of a module's container: two columns, filled from the top
/// left so the first module is at eye level.
pub fn container_home(project: usize, module: usize) -> Vec3 {
    let rows = PROJECTS[project].modules.len().div_ceil(2);
    let col = (module % 2) as f32;
    let row = (rows - 1 - module / 2) as f32;
    v3(stack_x(project) + (col - 0.5) * (BOX.x + 0.16), BOX.y * (row + 0.5) + 0.03 * row + 0.05, STACK_Z)
}

pub fn stack_height(project: usize) -> f32 {
    PROJECTS[project].modules.len().div_ceil(2) as f32 * BOX.y
}

/// Index of a module among all containers; also its cell in the label atlas.
pub fn flat_index(project: usize, module: usize) -> usize {
    PROJECTS[..project].iter().map(|p| p.modules.len()).sum::<usize>() + module
}

pub fn from_flat(mut index: usize) -> Option<(usize, usize)> {
    for (p, project) in PROJECTS.iter().enumerate() {
        if index < project.modules.len() {
            return Some((p, index));
        }
        index -= project.modules.len();
    }
    None
}

pub fn container_count() -> usize {
    flat_index(PROJECTS.len(), 0)
}

pub struct Instances(pub Vec<f32>);

impl Instances {
    fn push(&mut self, pos: Vec3, size: Vec3, color: [f32; 3], material: f32, label: f32, glow: f32) {
        self.0.extend_from_slice(&[
            pos.x, pos.y, pos.z, size.x, size.y, size.z, color[0], color[1], color[2], material, label, glow,
        ]);
    }
    fn solid(&mut self, pos: Vec3, size: Vec3, color: [u8; 3]) {
        self.push(pos, size, linear(color), PLAIN, -1.0, 0.0);
    }
    fn cargo(&mut self, pos: Vec3, paint: usize) {
        self.push(pos, BOX, linear(PAINTS[paint % PAINTS.len()]), CONTAINER, -1.0, 0.0);
    }
    pub fn len(&self) -> usize {
        self.0.len() / STRIDE
    }
}

fn hash(n: u32) -> u32 {
    let n = (n ^ 61) ^ (n >> 16);
    let n = n.wrapping_mul(9);
    let n = n ^ (n >> 4);
    let n = n.wrapping_mul(0x27d4_eb2d);
    n ^ (n >> 15)
}

/// Everything that never moves. Built once.
pub fn fixed() -> Instances {
    let mut s = Instances(Vec::with_capacity(STRIDE * 700));

    // Quay and sea. The sea is one large sheet, shaded per pixel.
    s.push(v3(0.0, -1.5, 45.5), v3(400.0, 3.0, 100.0), linear([150, 156, 154]), GROUND, -1.0, 0.0);
    s.push(v3(0.0, -1.7, -300.0), v3(1400.0, 0.02, 592.0), linear([30, 90, 105]), WATER, -1.0, 0.0);
    for i in -14..15 {
        s.solid(v3(i as f32 * 5.0, -0.7, -4.65), v3(0.7, 1.0, 0.35), [30, 34, 38]);
        s.solid(v3(i as f32 * 5.0 + 2.5, 0.16, -4.1), v3(0.3, 0.34, 0.3), [240, 178, 28]);
    }

    for lamp in LAMPS {
        s.solid(v3(lamp.x, lamp.y / 2.0, lamp.z), v3(0.16, lamp.y, 0.16), [92, 104, 110]);
        s.solid(v3(lamp.x, lamp.y, lamp.z), v3(1.7, 0.12, 0.5), [92, 104, 110]);
        s.push(v3(lamp.x, lamp.y - 0.1, lamp.z), v3(1.5, 0.1, 0.4), [1.0, 0.86, 0.6], LAMP, -1.0, 1.0);
    }

    crane(&mut s, CRANE_X);
    crane(&mut s, PARKED_X);
    // The second crane is parked, spreader up.
    spreader(&mut s, PARKED_X, -7.0, 11.0);

    ship(&mut s);

    // Unmarked cargo at both ends of the yard, so the port has an edge.
    for (block, x) in [(0u32, -48.0f32), (1, -42.6), (2, 42.6), (3, 48.0)] {
        for depth in 0..4u32 {
            let tiers = 2 + hash(block * 7 + depth) % 3;
            for tier in 0..tiers {
                let paint = hash(block * 31 + depth * 11 + tier * 5) as usize;
                s.cargo(v3(x, BOX.y * (tier as f32 + 0.5), 9.5 - depth as f32 * 1.3), paint);
            }
        }
    }
    s
}

fn crane(s: &mut Instances, x: f32) {
    const YELLOW: [u8; 3] = [240, 178, 28];
    const DARK: [u8; 3] = [48, 62, 72];
    let (sea, land, top) = (-3.6, 2.4, 13.5);
    for side in [-3.8, 3.8] {
        for z in [sea, land] {
            s.solid(v3(x + side, top / 2.0, z), v3(0.55, top, 0.55), YELLOW);
            s.solid(v3(x + side, 0.3, z), v3(1.7, 0.6, 0.7), DARK);
        }
        s.solid(v3(x + side, 7.2, -0.6), v3(0.4, 0.45, 6.0), YELLOW);
        s.solid(v3(x + side, top, -0.6), v3(0.5, 0.6, 6.5), YELLOW);
        s.solid(v3(x + side * 0.55, 16.8, sea), v3(0.4, 6.6, 0.4), YELLOW);
    }
    for z in [sea, land] {
        s.solid(v3(x, top, z), v3(8.0, 0.6, 0.5), YELLOW);
    }
    s.solid(v3(x, 20.0, sea), v3(4.7, 0.4, 0.45), YELLOW);
    // Boom, reaching over the ship.
    for side in [-0.75, 0.75] {
        s.solid(v3(x + side, top + 0.6, -6.2), v3(0.28, 0.65, 26.0), YELLOW);
    }
    for i in 0..9 {
        s.solid(v3(x, top + 0.75, -18.5 + i as f32 * 3.0), v3(1.5, 0.2, 0.2), YELLOW);
    }
    s.solid(v3(x, top + 1.8, 3.8), v3(3.0, 1.9, 3.4), [226, 230, 226]);
}

fn spreader(s: &mut Instances, x: f32, z: f32, y: f32) {
    let top = 14.0;
    s.solid(v3(x, top, z), v3(2.3, 0.45, 1.4), [48, 62, 72]);
    for dx in [-0.9, 0.9] {
        for dz in [-0.35, 0.35] {
            s.solid(v3(x + dx, (top + y) / 2.0, z + dz), v3(0.05, (top - y).max(0.01), 0.05), [30, 36, 42]);
        }
    }
    s.solid(v3(x, y + 0.12, z), v3(4.9, 0.24, 1.0), [214, 84, 38]);
}

fn row_z(row: usize) -> f32 {
    -8.4 - row as f32 * 1.3
}

fn ship(s: &mut Instances) {
    const WHITE: [u8; 3] = [232, 236, 232];
    s.solid(v3(4.0, DECK_Y - 0.05, -11.0), v3(50.0, 0.16, 7.2), [112, 62, 48]);
    // Bridge.
    let bx = 27.0;
    s.push(v3(bx, DECK_Y + 4.2, -11.0), v3(4.0, 8.4, 7.4), linear(WHITE), WINDOWS, -1.0, 0.0);
    s.solid(v3(bx, DECK_Y + 8.7, -11.0), v3(4.6, 0.4, 9.6), WHITE);
    s.solid(v3(bx - 0.4, DECK_Y + 10.4, -11.0), v3(0.3, 3.2, 0.3), WHITE);
    s.solid(v3(bx - 0.4, DECK_Y + 10.9, -11.0), v3(0.2, 0.2, 2.6), WHITE);
    s.solid(v3(bx + 3.4, DECK_Y + 3.6, -11.0), v3(2.0, 7.2, 2.6), [214, 84, 38]);
    s.solid(v3(bx + 3.4, DECK_Y + 7.4, -11.0), v3(2.1, 0.7, 2.7), [30, 36, 42]);
    s.solid(v3(-24.5, DECK_Y + 2.5, -11.0), v3(0.25, 5.0, 0.25), WHITE);

    for bay in 0..8u32 {
        let x = bay_x(bay);
        for row in 0..5u32 {
            let tiers = if bay == CRANE_BAY { 1 } else { 2 + hash(bay * 17 + row / 2) % 3 };
            for tier in 0..tiers {
                let pos = v3(x, DECK_Y + BOX.y * (tier as f32 + 0.5) + 0.05, row_z(row as usize));
                s.cargo(pos, hash(bay * 13 + row * 7 + tier * 3) as usize);
            }
        }
    }
}

/// The bay under the working crane.
const CRANE_BAY: u32 = 4;

fn bay_x(bay: u32) -> f32 {
    CRANE_X + (bay as f32 - CRANE_BAY as f32) * 5.4
}

/// Where the working crane puts container `i`: two tiers of five, back row first.
fn slot(i: usize) -> Vec3 {
    let tier = 1 + i / 5;
    v3(CRANE_X, DECK_Y + BOX.y * (tier as f32 + 0.5) + 0.05, row_z(4 - i % 5))
}

/// The working crane at `time` seconds. It loads ten containers, then unloads
/// them by running the same motion backwards, so nothing ever pops.
fn working_crane(s: &mut Instances, time: f32) {
    let length = SLOTS as f32 * CYCLE;
    let wrapped = time.rem_euclid(2.0 * length);
    let t = if wrapped < length { wrapped } else { 2.0 * length - wrapped };
    let current = ((t / CYCLE) as usize).min(SLOTS - 1);
    let u = (t / CYCLE - current as f32).clamp(0.0, 1.0);
    let target = slot(current);

    for i in 0..SLOTS {
        if i < current || (i == current && u >= 0.62) {
            s.cargo(slot(i), i * 3 + 1);
        }
    }

    let on_vehicle = v3(CRANE_X, 0.75 + BOX.y / 2.0, VEHICLE_Z);
    let high = 11.4;
    let half = BOX.y / 2.0;
    let out = ramp(0.28, 0.48, u) - ramp(0.76, 0.96, u);
    let z = lerp(VEHICLE_Z, target.z, out);
    let y = if u < 0.12 {
        lerp(high, on_vehicle.y + half, ramp(0.0, 0.12, u))
    } else if u < 0.48 {
        lerp(on_vehicle.y + half, high, ramp(0.14, 0.3, u))
    } else if u < 0.62 {
        lerp(high, target.y + half, ramp(0.46, 0.62, u))
    } else {
        lerp(target.y + half, high, ramp(0.64, 0.78, u))
    };
    spreader(s, CRANE_X, z, y);
    if (0.12..0.62).contains(&u) {
        s.cargo(v3(CRANE_X, y - half, z), current * 3 + 1);
    }

    // Driverless vehicle: leaves empty, and the next arrives loaded.
    let leaving = ramp(0.2, 0.52, u);
    let (vx, load) = if u < 0.55 {
        (CRANE_X + leaving * 90.0, (u < 0.12).then_some(current))
    } else {
        (CRANE_X - (1.0 - ramp(0.6, 0.98, u)) * 90.0, Some(current + 1))
    };
    s.solid(v3(vx, 0.5, VEHICLE_Z), v3(5.4, 0.45, 1.3), [48, 62, 72]);
    for wheel in [-2.0, -1.2, 1.2, 2.0] {
        s.solid(v3(vx + wheel, 0.25, VEHICLE_Z), v3(0.5, 0.5, 1.4), [22, 26, 30]);
    }
    if let Some(i) = load {
        s.cargo(v3(vx, on_vehicle.y, VEHICLE_Z), i * 3 + 1);
    }
}

/// Everything that can move this frame. `pull` holds 0..1 per container.
pub fn moving(time: f32, pull: &[f32]) -> Instances {
    let mut s = Instances(Vec::with_capacity(STRIDE * 80));
    working_crane(&mut s, time);
    for (p, project) in PROJECTS.iter().enumerate() {
        for m in 0..project.modules.len() {
            let i = flat_index(p, m);
            s.push(container_at(p, m, pull[i]), BOX, linear(project.color), CONTAINER, i as f32, pull[i]);
        }
    }
    s
}

pub fn container_at(project: usize, module: usize, pull: f32) -> Vec3 {
    container_home(project, module).add(v3(0.0, 0.0, pull * 1.5))
}

fn quad(out: &mut Vec<f32>, a: Vec3, b: Vec3, c: Vec3, d: Vec3) {
    let n = c.sub(a).cross(d.sub(b)).normalize();
    for p in [a, b, c, a, c, d] {
        out.extend_from_slice(&[p.x, p.y, p.z, n.x, n.y, n.z]);
    }
}

/// The cranes' slanted stays, the only parts that aren't upright boxes.
pub fn stays_mesh() -> Vec<f32> {
    let mut out = Vec::new();
    for x in [CRANE_X, PARKED_X] {
        for side in [-0.75, 0.75] {
            let head = v3(x + side, 20.0, -3.6);
            for end in [v3(x + side, 14.4, -17.8), v3(x + side, 14.4, -10.5), v3(x + side, 14.2, 5.8)] {
                let along = end.sub(head).normalize();
                let w = v3(0.07, 0.0, 0.0);
                let h = along.cross(v3(1.0, 0.0, 0.0)).scale(0.07);
                let corner = |p: Vec3, i: usize| match i % 4 {
                    0 => p.sub(w).sub(h),
                    1 => p.add(w).sub(h),
                    2 => p.add(w).add(h),
                    _ => p.sub(w).add(h),
                };
                for i in 0..4 {
                    quad(&mut out, corner(head, i), corner(head, i + 1), corner(end, i + 1), corner(end, i));
                }
            }
        }
    }
    out
}

/// Ship hull: cross-sections lofted from stern to bow.
/// Vertices are position then normal; triangles are flat shaded.
pub fn hull_mesh() -> Vec<f32> {
    const N: usize = 28;
    let (stern, bow) = (33.0f32, -28.5f32);
    let (keel, deck) = (-2.2, DECK_Y + 0.55);
    let ring = |i: usize| -> [Vec3; 4] {
        let t = i as f32 / (N - 1) as f32;
        let narrow = |from: f32, power: f32| {
            let b = ((t - from) / (1.0 - from)).clamp(0.0, 1.0);
            (1.0 - b.powf(power)).max(0.02) * (0.82 + 0.18 * ramp(0.0, 0.12, t))
        };
        let (wide, low) = (narrow(0.74, 2.2) * 4.1, narrow(0.62, 1.7) * 3.5);
        let x = lerp(stern, bow, t);
        // The bow leans forward and rises.
        let rise = ramp(0.8, 1.0, t) * 1.7;
        let lean = ramp(0.7, 1.0, t) * 3.0;
        [
            v3(x + lean, keel, -11.0 + low),
            v3(x, deck + rise, -11.0 + wide),
            v3(x, deck + rise, -11.0 - wide),
            v3(x + lean, keel, -11.0 - low),
        ]
    };
    let mut out = Vec::new();
    // Stern to bow runs towards -x, so faces wind the other way.
    let mut quad = |a, b, c, d| quad(&mut out, d, c, b, a);
    for i in 0..N - 1 {
        let (a, b) = (ring(i), ring(i + 1));
        quad(a[0], b[0], b[1], a[1]);
        quad(b[3], a[3], a[2], b[2]);
        // Deck plate, set just below the rail.
        let drop = v3(0.0, -0.5, 0.0);
        quad(a[1].add(drop), b[1].add(drop), b[2].add(drop), a[2].add(drop));
    }
    let s = ring(0);
    quad(s[3], s[0], s[1], s[2]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_index_round_trips() {
        for i in 0..container_count() {
            let (p, m) = from_flat(i).unwrap();
            assert_eq!(flat_index(p, m), i);
        }
        assert_eq!(from_flat(container_count()), None);
    }

    #[test]
    fn labels_fit_the_atlas() {
        assert!(container_count() <= crate::labels::CELLS);
    }

    /// Everything the crane moves must travel smoothly, including when loading
    /// turns into unloading. Vehicles swap far off screen, so skip those.
    #[test]
    fn crane_never_teleports() {
        let pull = vec![0.0; container_count()];
        let spreader_y = |t: f32| {
            let s = moving(t, &pull).0;
            let mut found = None;
            for i in s.chunks(STRIDE) {
                if i[3] == 4.9 {
                    found = Some((i[1], i[2]));
                }
            }
            found.unwrap()
        };
        let mut last = spreader_y(0.0);
        for step in 1..(2.0 * SLOTS as f32 * CYCLE * 30.0) as usize + 60 {
            let now = spreader_y(step as f32 / 30.0);
            let jump = (now.0 - last.0).abs() + (now.1 - last.1).abs();
            assert!(jump < 0.6, "jump of {jump} at step {step}");
            last = now;
        }
    }

    #[test]
    fn meshes_are_finite() {
        assert!(hull_mesh().iter().all(|v| v.is_finite()));
        assert_eq!(fixed().0.len() % STRIDE, 0);
    }
}
