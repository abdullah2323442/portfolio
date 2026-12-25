//! Solid models, built from code: a few primitives and a way to combine them.

use crate::math::{turn, v3, Vec3};
use std::collections::HashMap;
use std::f32::consts::TAU;

/// Bytes per vertex: position, normal, paint.
pub const STRIDE: i32 = 20;

/// A colour and how it behaves.
pub type Paint = [u8; 4];

pub const fn flat(r: u8, g: u8, b: u8) -> Paint {
    [r, g, b, 0]
}
/// Polished: car paint, metal, plastic. It mirrors the sky.
pub const fn gloss(r: u8, g: u8, b: u8) -> Paint {
    [r, g, b, 192]
}
/// An alpha of 64 is shaded smoothly instead of in dots: people.
/// Takes the colour of the single flower or tree it belongs to.
pub const TINTED: Paint = [255, 255, 255, 128];
/// Lit from within: windows, lamps, screens.
pub const fn lamp(r: u8, g: u8, b: u8) -> Paint {
    [r, g, b, 255]
}

#[derive(Clone, Copy)]
struct Vertex {
    at: Vec3,
    normal: Vec3,
    paint: Paint,
}

#[derive(Clone, Default)]
pub struct Mesh {
    vertices: Vec<Vertex>,
}

impl Mesh {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.vertices.len()
    }

    pub fn triangles(&self) -> impl Iterator<Item = ([Vec3; 3], Paint)> + '_ {
        self.vertices.chunks(3).map(|t| ([t[0].at, t[1].at, t[2].at], t[0].paint))
    }

    pub fn bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(self.vertices.len() * STRIDE as usize);
        for v in &self.vertices {
            for f in [v.at.x, v.at.y, v.at.z] {
                bytes.extend(f.to_le_bytes());
            }
            for f in [v.normal.x, v.normal.y, v.normal.z, 0.0] {
                bytes.push((f * 127.0) as i8 as u8);
            }
            bytes.extend(v.paint);
        }
        bytes
    }

    /// Every different vertex once, and the order in which triangles use them.
    /// A sculpted surface shrinks to a sixth.
    pub fn indexed(&self) -> (Vec<u8>, Vec<u32>) {
        const SIZE: usize = STRIDE as usize;
        let bytes = self.bytes();
        let mut seen: HashMap<[u8; SIZE], u32> = HashMap::with_capacity(self.len() / 3);
        let mut once = Vec::with_capacity(bytes.len() / 3);
        let order = bytes.as_chunks::<SIZE>().0.iter().map(|vertex| {
            let next = seen.len() as u32;
            *seen.entry(*vertex).or_insert_with(|| {
                once.extend(vertex);
                next
            })
        });
        let order = order.collect();
        (once, order)
    }

    /// Gives everything that would take a flower's own colour this one.
    pub fn dye(&mut self, paint: Paint) {
        for v in self.vertices.iter_mut().filter(|v| v.paint == TINTED) {
            v.paint = paint;
        }
    }

    /// A triangle whose corners have their own direction and colour.
    pub fn patch(&mut self, corners: [(Vec3, Vec3, Paint); 3]) {
        let [a, b, c] = corners;
        let across = b.0.sub(a.0).cross(c.0.sub(a.0));
        let outwards = across.dot(a.1.add(b.1).add(c.1)) >= 0.0;
        let order = if outwards { [a, b, c] } else { [a, c, b] };
        self.vertices.extend(order.map(|(at, normal, paint)| Vertex { at, normal, paint }));
    }

    pub fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, paint: Paint) {
        let normal = b.sub(a).cross(c.sub(a)).normalize();
        self.vertices.extend([a, b, c].map(|at| Vertex { at, normal, paint }));
    }

    pub fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, paint: Paint) {
        self.tri(a, b, c, paint);
        self.tri(a, c, d, paint);
    }

    pub fn block(&mut self, at: Vec3, size: Vec3, paint: Paint) {
        let h = size.scale(0.5);
        let p = |x: f32, y: f32, z: f32| at.add(v3(x * h.x, y * h.y, z * h.z));
        for (a, b, c, d) in [
            (p(-1., -1., 1.), p(1., -1., 1.), p(1., 1., 1.), p(-1., 1., 1.)),
            (p(1., -1., -1.), p(-1., -1., -1.), p(-1., 1., -1.), p(1., 1., -1.)),
            (p(1., -1., 1.), p(1., -1., -1.), p(1., 1., -1.), p(1., 1., 1.)),
            (p(-1., -1., -1.), p(-1., -1., 1.), p(-1., 1., 1.), p(-1., 1., -1.)),
            (p(-1., 1., 1.), p(1., 1., 1.), p(1., 1., -1.), p(-1., 1., -1.)),
            (p(-1., -1., -1.), p(1., -1., -1.), p(1., -1., 1.), p(-1., -1., 1.)),
        ] {
            self.quad(a, b, c, d, paint);
        }
    }

    /// A smooth surface through rows of points.
    pub fn sheet(&mut self, rows: &[Vec<Vec3>], closed: bool, paint: Paint) {
        let (n, m) = (rows.len(), rows[0].len());
        let cells = if closed { m } else { m - 1 };
        let mut normals = vec![v3(0.0, 0.0, 0.0); n * m];
        let corners = |i: usize, j: usize| [(i, j), (i, (j + 1) % m), (i + 1, (j + 1) % m), (i + 1, j)];
        for i in 0..n - 1 {
            for j in 0..cells {
                let c = corners(i, j);
                let p = c.map(|(i, j)| rows[i][j]);
                let normal = p[2].sub(p[0]).cross(p[3].sub(p[1]));
                for (i, j) in c {
                    normals[i * m + j] = normals[i * m + j].add(normal);
                }
            }
        }
        for i in 0..n - 1 {
            for j in 0..cells {
                let c = corners(i, j).map(|(i, j)| Vertex {
                    at: rows[i][j],
                    normal: normals[i * m + j].normalize(),
                    paint,
                });
                self.vertices.extend([c[0], c[1], c[2], c[0], c[2], c[3]]);
            }
        }
    }

    /// Joins closed rings and closes both ends.
    pub fn hull(&mut self, rings: &[Vec<Vec3>], paint: Paint) {
        self.sheet(rings, true, paint);
        for ring in [&rings[0], &rings[rings.len() - 1]] {
            let middle = ring.iter().fold(v3(0.0, 0.0, 0.0), |a, p| a.add(*p)).scale(1.0 / ring.len() as f32);
            for j in 0..ring.len() {
                self.tri(middle, ring[j], ring[(j + 1) % ring.len()], paint);
            }
        }
    }

    /// A pipe along a path; each point has its own radius.
    pub fn tube(&mut self, path: &[(Vec3, f32)], sides: usize, paint: Paint) {
        let last = path.len() - 1;
        let rings: Vec<Vec<Vec3>> = path
            .iter()
            .enumerate()
            .map(|(i, (at, radius))| {
                let along = path[(i + 1).min(last)].0.sub(path[i.saturating_sub(1)].0).normalize();
                let aside = if along.x.abs() > 0.8 { v3(0.0, 0.0, 1.0) } else { v3(1.0, 0.0, 0.0) };
                let u = along.cross(aside).normalize();
                let v = along.cross(u);
                let point = |j: usize| {
                    let (s, c) = (j as f32 / sides as f32 * TAU).sin_cos();
                    at.add(u.scale(c * radius)).add(v.scale(s * radius))
                };
                (0..sides).map(point).collect()
            })
            .collect();
        self.sheet(&rings, true, paint);
    }

    pub fn pipe(&mut self, a: Vec3, b: Vec3, radius: f32, paint: Paint) {
        self.tube(&[(a, radius), (b, radius)], 6, paint);
    }

    /// A ring of pipe around `at`, facing along z.
    pub fn hoop(&mut self, at: Vec3, radius: f32, thick: f32, sides: usize, paint: Paint) {
        let rows: Vec<Vec<Vec3>> = (0..=sides)
            .map(|i| {
                let (s, c) = (i as f32 / sides as f32 * TAU).sin_cos();
                (0..6)
                    .map(|j| {
                        let (t, d) = (j as f32 / 6.0 * TAU).sin_cos();
                        let r = radius + d * thick;
                        at.add(v3(c * r, s * r, t * thick))
                    })
                    .collect()
            })
            .collect();
        self.sheet(&rows, true, paint);
    }

    pub fn ball(&mut self, at: Vec3, size: Vec3, detail: usize, paint: Paint) {
        self.bowl(at, size, 0.0, 1.0, detail, paint);
    }

    /// The part of a ball between two heights: 0 is its top, 1 its bottom.
    pub fn bowl(&mut self, at: Vec3, size: Vec3, from: f32, to: f32, detail: usize, paint: Paint) {
        let rows: Vec<Vec<Vec3>> = (0..=detail)
            .map(|i| {
                let (s, c) = ((from + (to - from) * i as f32 / detail as f32) * TAU / 2.0).sin_cos();
                (0..detail * 2)
                    .map(|j| {
                        let (z, x) = (j as f32 / (detail * 2) as f32 * TAU).sin_cos();
                        at.add(v3(x * s * size.x, c * size.y, z * s * size.z))
                    })
                    .collect()
            })
            .collect();
        self.sheet(&rows, true, paint);
    }

    /// Turned by `yaw`, then `pitch`, scaled and moved.
    pub fn add(&mut self, other: &Mesh, at: Vec3, yaw: f32, pitch: f32, scale: f32) {
        let m = turn(yaw, pitch, 1.0);
        let spin = |p: Vec3| {
            v3(
                m[0] * p.x + m[3] * p.y + m[6] * p.z,
                m[1] * p.x + m[4] * p.y + m[7] * p.z,
                m[2] * p.x + m[5] * p.y + m[8] * p.z,
            )
        };
        self.vertices.extend(other.vertices.iter().map(|v| Vertex {
            at: spin(v.at).scale(scale).add(at),
            normal: spin(v.normal),
            paint: v.paint,
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ball_is_round_and_faces_outwards() {
        let mut mesh = Mesh::new();
        mesh.ball(v3(0.0, 0.0, 0.0), v3(2.0, 2.0, 2.0), 12, TINTED);
        for v in &mesh.vertices {
            let n = v.at.scale(0.5);
            let along = n.x * v.normal.x + n.y * v.normal.y + n.z * v.normal.z;
            assert!(along.abs() > 0.9, "{along}");
        }
        assert_eq!(mesh.bytes().len(), mesh.len() * STRIDE as usize);
        // Sharing vertices changes nothing about the triangles.
        let (once, order) = mesh.indexed();
        let size = STRIDE as usize;
        let again: Vec<u8> = order.iter().flat_map(|i| once[*i as usize * size..][..size].to_vec()).collect();
        assert!(again == mesh.bytes() && once.len() * 3 < again.len());
    }
}
