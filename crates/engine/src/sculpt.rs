//! Organic forms. A shape is a function that says how far a point is from its
//! surface; blends melt parts into each other, and a net is laid over the
//! result. That is how the driver gets a face instead of a ball.

use crate::math::{v3, Vec3};
use crate::mesh::{Mesh, Paint};

pub fn length(p: Vec3) -> f32 {
    p.dot(p).sqrt()
}

pub fn step(from: f32, to: f32, v: f32) -> f32 {
    let t = ((v - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn egg(p: Vec3, at: Vec3, size: Vec3) -> f32 {
    let q = p.sub(at);
    let a = length(v3(q.x / size.x, q.y / size.y, q.z / size.z));
    let b = length(v3(q.x / (size.x * size.x), q.y / (size.y * size.y), q.z / (size.z * size.z)));
    if b < 1e-6 {
        return -size.x.min(size.y).min(size.z);
    }
    a * (a - 1.0) / b
}

/// A limb: round at both ends, each with its own radius.
pub fn limb(p: Vec3, a: Vec3, b: Vec3, ra: f32, rb: f32) -> f32 {
    let (pa, ba) = (p.sub(a), b.sub(a));
    let t = (pa.dot(ba) / ba.dot(ba)).clamp(0.0, 1.0);
    length(pa.sub(ba.scale(t))) - (ra + (rb - ra) * t)
}

/// Limbs through a row of points.
pub fn chain(p: Vec3, path: &[(Vec3, f32)]) -> f32 {
    path.windows(2).fold(f32::MAX, |d, w| d.min(limb(p, w[0].0, w[1].0, w[0].1, w[1].1)))
}

/// Joins two shapes with a soft seam of width `k`.
pub fn melt(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}

/// Takes `b` out of `a`, with a soft edge.
pub fn carve(a: f32, b: f32, k: f32) -> f32 {
    -melt(-a, b, k)
}

/// Reads a height from a row of (position, height) points.
pub fn curve(points: &[(f32, f32)], x: f32) -> f32 {
    for w in points.windows(2) {
        if x < w[1].0 {
            return w[0].1 + (w[1].1 - w[0].1) * step(w[0].0, w[1].0, x);
        }
    }
    points[points.len() - 1].1
}

pub struct Clay {
    pub low: Vec3,
    pub high: Vec3,
    /// The size of one knot of the net.
    pub cell: f32,
    /// How deep the folds go dark: the reach of the shade between surfaces.
    pub depth: f32,
}

/// Lays a net over `shape` and adds it to the mesh, `scale` times as big.
pub fn cast(mesh: &mut Mesh, clay: &Clay, scale: f32, shape: impl Fn(Vec3) -> f32, paint: impl Fn(Vec3) -> Paint) {
    let (low, cell) = (clay.low, clay.cell);
    let size = clay.high.sub(low);
    let n = [size.x, size.y, size.z].map(|s| (s / cell).ceil() as usize + 1);
    let at = |x: usize, y: usize, z: usize| low.add(v3(x as f32, y as f32, z as f32).scale(cell));
    let index = |x: usize, y: usize, z: usize| x + n[0] * (y + n[1] * z);

    // Far from the surface one look is enough for a whole block of points.
    const BLOCK: usize = 5;
    let mut field = vec![0.0f32; n[0] * n[1] * n[2]];
    let reach = BLOCK as f32 * cell * 0.87 * 1.7;
    for bz in (0..n[2]).step_by(BLOCK) {
        for by in (0..n[1]).step_by(BLOCK) {
            for bx in (0..n[0]).step_by(BLOCK) {
                let half = (BLOCK - 1) as f32 * 0.5 * cell;
                let middle = shape(at(bx, by, bz).add(v3(half, half, half)));
                for z in bz..(bz + BLOCK).min(n[2]) {
                    for y in by..(by + BLOCK).min(n[1]) {
                        for x in bx..(bx + BLOCK).min(n[0]) {
                            field[index(x, y, z)] = if middle.abs() > reach { middle } else { shape(at(x, y, z)) };
                        }
                    }
                }
            }
        }
    }

    // One knot in every cell the surface runs through.
    let mut knots = Vec::new();
    let mut knot = vec![u32::MAX; field.len()];
    for z in 0..n[2] - 1 {
        for y in 0..n[1] - 1 {
            for x in 0..n[0] - 1 {
                let corner = |i: usize| (x + (i & 1), y + (i >> 1 & 1), z + (i >> 2));
                let value = |i: usize| {
                    let (x, y, z) = corner(i);
                    field[index(x, y, z)]
                };
                let (mut sum, mut count) = (v3(0.0, 0.0, 0.0), 0.0);
                for i in 0..8 {
                    for axis in [1, 2, 4] {
                        if i & axis != 0 {
                            continue;
                        }
                        let (a, b) = (value(i), value(i | axis));
                        if (a < 0.0) != (b < 0.0) {
                            let (p, q) = (corner(i), corner(i | axis));
                            let (p, q) = (at(p.0, p.1, p.2), at(q.0, q.1, q.2));
                            sum = sum.add(p.add(q.sub(p).scale(a / (a - b))));
                            count += 1.0;
                        }
                    }
                }
                if count > 0.0 {
                    let mut p = sum.scale(1.0 / count);
                    let e = cell * 0.5;
                    let slope = |p: Vec3| {
                        let (x, y, z) = (v3(e, 0.0, 0.0), v3(0.0, e, 0.0), v3(0.0, 0.0, e));
                        v3(
                            shape(p.add(x)) - shape(p.sub(x)),
                            shape(p.add(y)) - shape(p.sub(y)),
                            shape(p.add(z)) - shape(p.sub(z)),
                        )
                        .add(v3(0.0, 1e-7, 0.0))
                        .normalize()
                    };
                    let normal = slope(p);
                    p = p.sub(normal.scale(shape(p).clamp(-cell, cell) * 0.8));
                    // Where another surface is close, less light gets in.
                    let open = (shape(p.add(normal.scale(clay.depth))) / clay.depth).clamp(0.0, 1.0);
                    let [r, g, b, a] = paint(p);
                    let dim = |v: u8| (v as f32 * (0.62 + 0.38 * open)) as u8;
                    knot[index(x, y, z)] = knots.len() as u32;
                    knots.push((p.scale(scale), normal, [dim(r), dim(g), dim(b), a]));
                }
            }
        }
    }

    // A patch across every grid line that crosses the surface.
    for z in 1..n[2] - 1 {
        for y in 1..n[1] - 1 {
            for x in 1..n[0] - 1 {
                let here = field[index(x, y, z)] < 0.0;
                let sides = [
                    (index(x + 1, y, z), [(0, 1, 1), (0, 0, 1), (0, 0, 0), (0, 1, 0)]),
                    (index(x, y + 1, z), [(1, 0, 1), (0, 0, 1), (0, 0, 0), (1, 0, 0)]),
                    (index(x, y, z + 1), [(1, 1, 0), (0, 1, 0), (0, 0, 0), (1, 0, 0)]),
                ];
                for (other, around) in sides {
                    if here == (field[other] < 0.0) {
                        continue;
                    }
                    let ids = around.map(|(i, j, k)| knot[index(x - i, y - j, z - k)]);
                    if ids.contains(&u32::MAX) {
                        continue;
                    }
                    let [a, b, c, d] = ids.map(|i| knots[i as usize]);
                    mesh.patch([a, b, c]);
                    mesh.patch([a, c, d]);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::flat;

    #[test]
    fn a_cast_ball_is_closed_round_and_faces_outwards() {
        let mut m = Mesh::new();
        let clay = Clay { low: v3(-1.3, -1.3, -1.3), high: v3(1.3, 1.3, 1.3), cell: 0.1, depth: 0.1 };
        cast(&mut m, &clay, 2.0, |p| length(p) - 1.0, |_| flat(9, 9, 9));
        let mut volume = 0.0;
        for ([a, b, c], _) in m.triangles() {
            assert!((length(a) - 2.0).abs() < 0.03);
            volume += a.dot(b.cross(c)) / 6.0;
        }
        // Holes or patches that face inwards would show in the volume.
        assert!((volume / 33.51 - 1.0).abs() < 0.03, "{volume}");
    }
}
