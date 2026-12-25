//! Everything the particles can become. Each shape is a list of points about
//! three units tall, centred on the origin. A point may stay put or travel
//! along a path (`Flow`); points that share a phase travel together, so a
//! handful of them reads as one solid object.

use crate::math::{ramp, v3, Vec3};
use crate::models;
use std::f32::consts::{PI, TAU};

/// The portrait: 0 is background, the low 7 bits are brightness, the top bit is the shirt.
const PORTRAIT: &[u8] = include_bytes!("portrait.gray");
const PORTRAIT_SIDE: usize = 240;

#[derive(Clone, Copy, PartialEq)]
pub enum Motion {
    Still,
    Flow,
}

#[derive(Clone, Copy)]
pub struct Point {
    pub at: Vec3,
    pub size: f32,
    pub travel: Vec3,
    pub phase: f32,
    /// 0 dim, 1 bright.
    pub tone: f32,
    pub hot: f32,
    pub motion: Motion,
}

const DOT: Point = Point {
    at: v3(0.0, 0.0, 0.0),
    size: 1.0,
    travel: v3(0.0, 0.0, 0.0),
    phase: 0.0,
    tone: 0.5,
    hot: 0.0,
    motion: Motion::Still,
};

/// How a shape is held and what the shader does to it.
#[derive(Clone, Copy)]
pub struct Pose {
    pub yaw: f32,
    pub pitch: f32,
    /// How far it turns back and forth on its own.
    pub swing: f32,
    pub wobble: f32,
    pub scale: f32,
}

const fn pose(yaw: f32, pitch: f32, swing: f32) -> Pose {
    Pose { yaw, pitch, swing, wobble: 0.0, scale: 1.0 }
}

pub const NAMES: [&str; 8] = ["rickshaw", "portrait", "network", "capsule", "sectors", "pages", "leaf", "ink"];

pub fn pose_of(name: &str) -> Pose {
    match name {
        "portrait" => pose(0.0, 0.0, 0.0),
        "rickshaw" => pose(0.7, 0.12, 0.25),
        "network" => Pose { scale: 0.86, ..pose(-0.35, 0.28, 0.22) },
        "capsule" => pose(0.3, 0.1, 0.9),
        "sectors" => Pose { scale: 0.74, ..pose(0.7, 0.55, 0.3) },
        "pages" => Pose { scale: 0.86, ..pose(0.5, 0.5, 0.5) },
        "leaf" => Pose { wobble: 0.03, ..pose(0.35, -0.15, 0.4) },
        "ink" => Pose { wobble: 0.02, ..pose(0.15, 0.1, 0.35) },
        _ => pose(0.0, 0.0, 0.0),
    }
}

/// Exactly `count` points of the named shape.
pub fn build(name: &str, count: usize) -> Vec<Point> {
    let mut c = Cloud { points: Vec::with_capacity(count * 5 / 4), random: Random(0x9E37_79B9), count };
    match name {
        "network" => c.network(),
        "rickshaw" => c.rickshaw(),
        "capsule" => c.capsule(),
        "sectors" => c.sectors(),
        "pages" => c.pages(),
        "leaf" => c.leaf(),
        "ink" => c.ink(),
        _ => c.portrait(),
    }
    c.finish()
}

pub struct Random(pub u32);

impl Random {
    pub fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }
    fn around(&mut self, spread: f32) -> f32 {
        (self.unit() - 0.5) * 2.0 * spread
    }
}

/// The `i`th point of an evenly spread sequence over the unit square.
fn spread(i: usize) -> (f32, f32) {
    let i = i as f64;
    ((0.5 + i * 0.754_877_666_246_693).fract() as f32, (0.5 + i * 0.569_840_290_998_053).fract() as f32)
}

struct Cloud {
    points: Vec<Point>,
    random: Random,
    count: usize,
}

impl Cloud {
    /// A share of the budget, as a number of points.
    fn part(&self, share: f32) -> usize {
        (self.count as f32 * share) as usize
    }

    fn finish(mut self) -> Vec<Point> {
        // Spread any surplus or shortage evenly over the whole shape.
        let have = self.points.len().max(1);
        let mut points: Vec<Point> = (0..self.count).map(|i| self.points[i * have / self.count]).collect();
        // Points are paired between shapes by their order. Sorting by height keeps
        // the change of shape fluid: the top becomes the top.
        let mut keyed: Vec<(f32, Point)> = points.drain(..).map(|p| (p.at.y + self.random.around(0.35), p)).collect();
        keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
        keyed.into_iter().map(|k| k.1).collect()
    }

    /// The rickshaw of the ride, scattered over its surface.
    fn rickshaw(&mut self) {
        let model = models::rickshaw();
        let area = |[a, b, c]: [Vec3; 3]| {
            let n = b.sub(a).cross(c.sub(a));
            n.dot(n).sqrt()
        };
        let total: f32 = model.triangles().map(|(t, _)| area(t)).sum();
        let (mut due, count) = (0.0, self.count as f32);
        for ([a, b, c], [red, green, blue, _]) in model.triangles() {
            due += area([a, b, c]) / total * count;
            while due >= 1.0 {
                due -= 1.0;
                let (mut u, mut v) = (self.random.unit(), self.random.unit());
                if u + v > 1.0 {
                    (u, v) = (1.0 - u, 1.0 - v);
                }
                let at = a.add(b.sub(a).scale(u)).add(c.sub(a).scale(v)).sub(v3(0.0, 1.0, 0.0)).scale(1.1);
                let bright = (red as f32 * 0.4 + green as f32 * 0.5 + blue as f32 * 0.1) / 255.0;
                self.points.push(Point { at, size: 0.8, tone: 0.15 + bright * 0.85, ..DOT });
            }
        }
    }

    fn portrait(&mut self) {
        let covered = PORTRAIT.iter().filter(|b| **b > 0).count() as f32 / PORTRAIT.len() as f32;
        let rows = (self.count as f32 * 0.98 / covered).sqrt() as usize;
        let read = |x: usize, y: usize| PORTRAIT[y.min(PORTRAIT_SIDE - 1) * PORTRAIT_SIDE + x.min(PORTRAIT_SIDE - 1)];
        for row in 0..rows {
            for column in 0..rows {
                // Every other row is shifted by half a step, like a printing screen.
                let u = (column as f32 + if row % 2 == 0 { 0.25 } else { 0.75 }) / rows as f32;
                let v = (row as f32 + 0.5) / rows as f32;
                let (fx, fy) = (u * PORTRAIT_SIDE as f32 - 0.5, v * PORTRAIT_SIDE as f32 - 0.5);
                let (x, y) = (fx.max(0.0) as usize, fy.max(0.0) as usize);
                let here = read((fx + 0.5) as usize, (fy + 0.5) as usize);
                if here == 0 {
                    continue;
                }
                let light = |x, y| match read(x, y) {
                    0 => (here & 127) as f32 / 127.0,
                    b => (b & 127) as f32 / 127.0,
                };
                let (tx, ty) = ((fx - x as f32).clamp(0.0, 1.0), (fy - y as f32).clamp(0.0, 1.0));
                let top = light(x, y) * (1.0 - tx) + light(x + 1, y) * tx;
                let low = light(x, y + 1) * (1.0 - tx) + light(x + 1, y + 1) * tx;
                let bright = top * (1.0 - ty) + low * ty;
                let shirt = here >= 128;

                // Flat, so that the dots land exactly on the photo that replaces them.
                // The shirt comes apart towards the bottom instead of ending in a line.
                let mut at = v3((u - 0.5) * 3.0, (0.5 - v) * 3.0, 0.0);
                let loose = ramp(0.8, 1.0, v);
                let mut size = 0.22 + bright.powf(1.15) * if shirt { 1.6 } else { 1.2 };
                if self.random.unit() < loose {
                    let fall = self.random.unit().powi(2) * loose;
                    at = at.add(v3(self.random.around(0.25) * fall, -0.55 * fall, self.random.around(0.6) * fall));
                    size *= 0.85 - 0.6 * self.random.unit() * loose;
                }
                self.points.push(Point {
                    at,
                    size,
                    tone: if shirt { bright * 0.5 } else { 0.12 + bright * 0.95 },
                    ..DOT
                });
            }
        }
        // The spare points hide: doubling some dots would leave bright specks.
        let drawn = self.points.len();
        for i in drawn..self.count {
            self.points.push(Point { size: 0.0, ..self.points[i * 7 % drawn] });
        }
    }

    /// A network switch and everything plugged into it.
    fn network(&mut self) {
        let dark = Point { tone: 0.5, ..DOT };
        let n = self.part(0.2);
        self.block(v3(0.0, 0.1, 0.0), v3(0.95, 0.17, 0.3), n, dark);
        for port in 0..24 {
            let (column, row) = (port % 12, port / 12);
            let at = v3(-0.8 + column as f32 * 0.145, 0.17 - row as f32 * 0.14, 0.31);
            let busy = port % 5 < 2;
            let n = self.part(0.004);
            self.block(at, v3(0.045, 0.04, 0.005), n, Point { hot: busy as u8 as f32, tone: 1.0, ..DOT });
        }
        // Laptops below.
        for i in 0..3 {
            let x = (i as f32 - 1.0) * 1.1;
            let n = self.part(0.055);
            self.sheet(v3(x, -0.86, -0.2), (0.38, 0.25), 5, n, Point { tone: 0.8, ..DOT });
            let n = self.part(0.035);
            self.block(v3(x, -1.14, 0.06), v3(0.42, 0.018, 0.25), n, dark);
            let n = self.part(0.035);
            let from = v3(x * 0.55, -0.1, 0.3);
            self.parcels(from, v3(x, -0.62, -0.1), 2, v3(0.04, 0.04, 0.04), n, Point { hot: 1.0, ..DOT });
        }
        // A desktop and a printer above.
        let n = self.part(0.075);
        self.block(v3(-1.25, 1.0, 0.0), v3(0.2, 0.42, 0.36), n, dark);
        let n = self.part(0.075);
        self.block(v3(1.25, 0.88, 0.0), v3(0.38, 0.2, 0.3), n, dark);
        let n = self.part(0.03);
        self.sheet(v3(1.25, 1.28, 0.0), (0.24, 0.2), 4, n, Point { tone: 0.8, ..DOT });
        for (from, to) in [(v3(-0.6, 0.28, 0.0), v3(-1.15, 0.56, 0.0)), (v3(0.6, 0.28, 0.0), v3(1.15, 0.66, 0.0))] {
            let n = self.part(0.035);
            self.parcels(from, to, 2, v3(0.04, 0.04, 0.04), n, Point { hot: 1.0, ..DOT });
        }
        // A wireless access point, with its signal spreading out above it.
        for i in 0..self.part(0.05) {
            let (u, v) = spread(i);
            let (a, r) = (u * TAU, 0.3 * v.sqrt());
            self.points.push(Point { at: v3(r * a.cos(), 0.86, r * a.sin()), tone: 0.6, ..DOT });
        }
        let n = self.part(0.03);
        self.parcels(v3(0.0, 0.28, 0.0), v3(0.0, 0.84, 0.0), 2, v3(0.04, 0.04, 0.04), n, Point { hot: 1.0, ..DOT });
        for ring in 0..3 {
            let radius = 0.24 + ring as f32 * 0.19;
            for _ in 0..self.part(0.018) {
                let a = PI * (0.25 + 0.5 * self.random.unit());
                let r = radius + self.random.around(0.012);
                self.points.push(Point { at: v3(r * a.cos(), 0.9 + r * a.sin(), 0.0), hot: 1.0, size: 1.1, ..DOT });
            }
        }
    }

    fn capsule(&mut self) {
        let (radius, straight, gap) = (0.6, 0.72, 0.2);
        let tilt = |p: Vec3| {
            let (s, c) = 0.55f32.sin_cos();
            v3(p.x * c + p.y * s, p.y * c - p.x * s, p.z)
        };
        for (side, share) in [(1.0f32, 0.42), (-1.0, 0.42)] {
            // Rings of evenly spaced dots: first the wall, then the dome.
            let budget = self.part(share);
            let length = straight + radius * PI / 2.0;
            let rings = (budget as f32 * length / (TAU * radius * 0.85)).sqrt() as usize;
            for ring in 0..rings {
                let along = (ring as f32 + 0.5) / rings as f32 * length;
                let (y, r) = if along < straight {
                    (along, radius)
                } else {
                    let a = (along - straight) / radius;
                    (straight + radius * a.sin(), radius * a.cos())
                };
                let dots = ((r / radius) * budget as f32 / (rings as f32 * 0.85)).max(1.0) as usize;
                for dot in 0..dots {
                    let a = (dot as f32 + (ring % 2) as f32 * 0.5) / dots as f32 * TAU;
                    let edge = along < 0.05;
                    self.points.push(Point {
                        at: tilt(v3(r * a.cos(), side * (y + gap), r * a.sin())),
                        size: if edge { 1.5 } else { 0.95 },
                        tone: if edge || side > 0.0 { 1.0 } else { 0.1 },
                        ..DOT
                    });
                }
            }
        }
        // Granules pouring from one half into the other.
        let grains = 90;
        for _ in 0..grains {
            let (a, r) = (self.random.unit() * TAU, self.random.unit().sqrt() * 0.42);
            let start = v3(r * a.cos(), 0.75, r * a.sin());
            let ball = Ball { at: tilt(start), radius: 0.035 + self.random.unit() * 0.03, tone: 1.0, hot: 1.0 };
            let travel = tilt(v3(0.0, -1.5, 0.0));
            let phase = self.random.unit();
            let n = self.part(0.16) / grains;
            self.ball(ball, n, travel, phase, Motion::Flow);
        }
    }

    fn ball(&mut self, ball: Ball, n: usize, travel: Vec3, phase: f32, motion: Motion) {
        for i in 0..n {
            let y = 1.0 - (i as f32 + 0.5) / n as f32 * 2.0;
            let (r, a) = ((1.0 - y * y).sqrt(), i as f32 * 2.399_963_2);
            let at = ball.at.add(v3(r * a.cos(), y, r * a.sin()).scale(ball.radius));
            self.points.push(Point { at, travel, phase, tone: ball.tone, hot: ball.hot, motion, ..DOT });
        }
    }

    /// A box drawn as dots, with brighter edges.
    fn block(&mut self, center: Vec3, half: Vec3, n: usize, look: Point) {
        let mut put = |p: Vec3, edge: bool| {
            self.points.push(Point {
                at: center.add(v3(p.x * half.x, p.y * half.y, p.z * half.z)),
                tone: if edge { (look.tone + 0.5).min(1.0) } else { look.tone },
                size: look.size * if edge { 1.15 } else { 0.8 },
                ..look
            });
        };
        let rims = n / 3;
        let lengths = half.x + half.y + half.z;
        for (axis, length) in [half.x, half.y, half.z].into_iter().enumerate() {
            let each = ((rims as f32 * length / lengths / 4.0) as usize).max(2);
            for corner in 0..4 {
                let (a, b) = ((corner % 2) as f32 * 2.0 - 1.0, (corner / 2) as f32 * 2.0 - 1.0);
                for k in 0..each {
                    let t = k as f32 / (each - 1) as f32 * 2.0 - 1.0;
                    put([v3(t, a, b), v3(a, t, b), v3(a, b, t)][axis], true);
                }
            }
        }
        let faces = [half.y * half.z, half.x * half.z, half.x * half.y];
        let total: f32 = faces.iter().sum();
        for (axis, area) in faces.into_iter().enumerate() {
            let each = ((n - rims) as f32 * area / total / 2.0) as usize;
            for k in 0..each * 2 {
                let (u, v) = spread(k / 2);
                let (a, b, side) = (u * 2.0 - 1.0, v * 2.0 - 1.0, (k % 2) as f32 * 2.0 - 1.0);
                put([v3(side, a, b), v3(a, side, b), v3(a, b, side)][axis], false);
            }
        }
    }

    /// A sheet facing the viewer: a border and lines of writing.
    fn sheet(&mut self, center: Vec3, (w, h): (f32, f32), rows: usize, n: usize, look: Point) {
        for i in 0..n {
            let at = if i % 4 == 0 {
                let t = self.random.around(1.0);
                let s = if self.random.unit() < 0.5 { -1.0 } else { 1.0 };
                if self.random.unit() < w / (w + h) {
                    v3(t * w, s * h, 0.0)
                } else {
                    v3(s * w, t * h, 0.0)
                }
            } else {
                let row = (self.random.unit() * rows as f32) as usize;
                // Lines of uneven length, so it reads as writing.
                let length = 0.5 + 0.5 * ((row * 7919 % 13) as f32 / 12.0);
                let x = -0.82 + spread(i).0 * 1.64 * length;
                let y = 0.84 - (row as f32 + 0.5) / rows as f32 * 1.68;
                v3(x * w, y * h + ((i / 4 % 3) as f32 - 1.0) * 0.009, 0.0)
            };
            self.points.push(Point { at: center.add(at), tone: if i % 4 == 0 { 1.0 } else { look.tone }, ..look });
        }
    }

    /// Small solid boxes that follow one another from `from` to `to`.
    fn parcels(&mut self, from: Vec3, to: Vec3, boxes: usize, half: Vec3, n: usize, look: Point) {
        let offset = self.random.unit();
        for i in 0..boxes {
            let phase = (offset + i as f32 / boxes as f32).fract();
            self.block(from, half, n / boxes, Point { travel: to.sub(from), phase, motion: Motion::Flow, ..look });
        }
        // The faint track they run along.
        for _ in 0..n / 4 {
            let phase = self.random.unit();
            self.points.push(Point {
                at: from,
                travel: to.sub(from),
                phase,
                motion: Motion::Flow,
                size: 0.55,
                tone: 0.2,
                hot: 0.0,
            });
        }
    }

    fn sectors(&mut self) {
        let heights = [0.9, 0.45, 0.7, 0.35, 1.25, 0.55, 0.6, 0.8, 0.4f32];
        let total: f32 = heights.iter().map(|h| h + 0.35).sum();
        for (i, h) in heights.iter().enumerate() {
            let (x, z) = ((i % 3) as f32 - 1.0, (i / 3) as f32 - 1.0);
            let n = self.part(0.86 * (h + 0.35) / total);
            let look = Point { tone: if i % 2 == 0 { 0.75 } else { 0.0 }, hot: (i == 4) as u8 as f32, ..DOT };
            self.block(v3(x * 0.92, h - 0.8, z * 0.92), v3(0.33, *h, 0.33), n, look);
        }
        for i in 0..6 {
            let line = (i % 3) as f32 - 1.0;
            let (from, to) = if i < 3 {
                (v3(-1.7, -0.78, line * 0.92 + 0.46), v3(1.7, -0.78, line * 0.92 + 0.46))
            } else {
                (v3(line * 0.92 + 0.46, -0.78, 1.7), v3(line * 0.92 + 0.46, -0.78, -1.7))
            };
            let n = self.part(0.022);
            self.parcels(from, to, 3, v3(0.05, 0.05, 0.05), n, Point { tone: 1.0, ..DOT });
        }
    }

    fn pages(&mut self) {
        let sheets = 13;
        for s in 0..sheets {
            let y = (s as f32 / (sheets - 1) as f32 - 0.5) * 2.3;
            let (sin, cos) = (y * 0.75).sin_cos();
            let marked = s == sheets - 4;
            for k in 0..self.count / sheets {
                let (x, z) = if k % 3 == 0 {
                    let (t, side) = (self.random.around(1.0), if self.random.unit() < 0.5 { -1.0 } else { 1.0 });
                    if self.random.unit() < 0.42 {
                        (t * 0.75, side * 1.05)
                    } else {
                        (side * 0.75, t * 1.05)
                    }
                } else {
                    let row = (self.random.unit() * 18.0) as usize;
                    let length = 0.55 + 0.45 * ((row * 31 + s * 17) % 11) as f32 / 10.0;
                    (-0.62 + self.random.unit() * 1.24 * length, -0.92 + row as f32 * 0.108)
                };
                self.points.push(Point {
                    at: v3(x * cos - z * sin, y, x * sin + z * cos),
                    tone: if k % 3 == 0 { 0.95 } else { 0.15 },
                    hot: marked as u8 as f32,
                    ..DOT
                });
            }
        }
    }

    fn leaf(&mut self) {
        // Half width of the blade at height t, 0 at the stem and 1 at the tip.
        let width = |t: f32| 0.98 * (PI * t.powf(0.72)).sin().max(0.0).powf(0.85);
        let bend = |x: f32, t: f32| 0.35 * x * x - 0.5 * (t - 0.45) * (t - 0.45) + 0.05 * (x * 9.0 - t * 20.0).sin();
        let spots = [(0.38, 0.5, 0.15), (-0.42, 0.36, 0.19), (-0.18, 0.68, 0.11), (0.3, 0.26, 0.1)];
        let blade = self.part(0.66);
        let mut placed = 0;
        for i in 0.. {
            if placed == blade {
                break;
            }
            let (u, t) = spread(i);
            let x = u * 2.0 - 1.0;
            let w = width(t);
            if x.abs() > w {
                continue;
            }
            placed += 1;
            // Sick patches have ragged edges.
            let sick = spots.iter().any(|&(sx, st, r): &(f32, f32, f32)| {
                let (dx, dy) = (x - sx, (t - st) * 2.9);
                let a = dy.atan2(dx);
                let ragged = 0.2 * (a * 2.0 + sx * 9.0).sin() + 0.13 * (a * 3.0 + st * 20.0).sin();
                (dx * dx + dy * dy).sqrt() < r * (0.95 + ragged + 0.05 * (a * 11.0).sin())
            });
            let rim = x.abs() > w - 0.025;
            self.points.push(Point {
                at: v3(x, (t - 0.5) * 2.9, bend(x, t)),
                tone: if rim { 1.0 } else { 0.05 + 0.3 * (1.0 - x.abs() / w.max(0.01)) },
                size: if sick { 1.35 } else { 0.9 },
                hot: if sick { 0.45 } else { 0.0 },
                ..DOT
            });
        }
        for k in 0..self.part(0.3) {
            let (x, t) = if k % 3 == 0 {
                (self.random.around(0.014), self.random.unit() * 1.1 - 0.12)
            } else {
                let vein = (k / 3 % 9) as f32 / 9.0 * 0.82 + 0.06;
                let side = if k % 2 == 0 { 1.0 } else { -1.0 };
                let along = self.random.unit();
                let t = vein + along * along * 0.13 + along * 0.06;
                (side * along * width(t.min(1.0)) * 0.95, t)
            };
            let at = v3(x, (t - 0.5) * 2.9, bend(x, t) + 0.015);
            self.points.push(Point { at, tone: 1.0, size: 1.0, ..DOT });
        }
    }

    fn ink(&mut self) {
        // A pen nib, leaning right, with its tip at the end of the line it writes.
        let tip = v3(0.55, -0.8, 0.0);
        let lean = |x: f32, up: f32, z: f32| {
            let (s, c) = 0.5f32.sin_cos();
            tip.add(v3(x * c + up * s, up * c - x * s, z))
        };
        let (shoulder, length) = (1.05, 2.15);
        let width = |up: f32| {
            if up < shoulder {
                0.46 * (up / shoulder).powf(1.25) + 0.012
            } else {
                0.472 - 0.14 * ramp(shoulder, length, up)
            }
        };
        let bow = |x: f32| -0.9 * x * x;
        let hole = |x: f32, up: f32| (x * x + (up - 0.98) * (up - 0.98)).sqrt();
        let plate = self.part(0.5);
        let mut placed = 0;
        for i in 0.. {
            if placed == plate {
                break;
            }
            let (u, v) = spread(i);
            let (x, up) = ((u - 0.5) * 0.96, v * length);
            if x.abs() > width(up) || hole(x, up) < 0.085 || (up < 0.98 && x.abs() < 0.008) {
                continue;
            }
            placed += 1;
            let shine = (1.0 - ((x + 0.17) / 0.09).abs()).max(0.0);
            self.points.push(Point { at: lean(x, up, bow(x)), tone: shine, size: 1.0 - 0.45 * shine, ..DOT });
        }
        for i in 0..self.part(0.1) {
            let t = self.random.unit();
            let (x, up) = match i % 5 {
                0 => (0.085 * (t * TAU).cos(), 0.98 + 0.085 * (t * TAU).sin()),
                k => {
                    let up = t * length;
                    (width(up) * if k % 2 == 0 { 1.0 } else { -1.0 }, up)
                }
            };
            self.points.push(Point { at: lean(x, up, bow(x)), tone: 0.0, size: 1.2, ..DOT });
        }
        // The line: looping handwriting that ends at the tip, still wet there.
        let line = |t: f32| {
            let (a, calm) = ((t - 1.0) * 6.0 * TAU, 1.0 - t.powi(6));
            let tall = 0.2 + 0.09 * (t * 23.0).sin();
            v3(tip.x - 2.1 * (1.0 - t) + 0.13 * a.sin() * calm, tip.y + tall * (1.0 - a.cos()) * calm, 0.0)
        };
        for k in 0..self.part(0.36) {
            let t = self.random.unit();
            let step = line(t + 0.002).sub(line(t)).normalize();
            let press = 0.012 + 0.035 * (-step.y).max(0.0);
            let bristle = (k % 9) as f32 / 4.0 - 1.0;
            let at = line(t).add(v3(0.92, -0.38, 0.0).scale(bristle * press));
            self.points.push(Point { at, tone: 0.0, size: 1.1, hot: ramp(0.55, 0.95, t), ..DOT });
        }
        for _ in 0..26 {
            let side = v3(self.random.around(0.5), self.random.around(0.35) - 0.1, self.random.around(0.3));
            let radius = 0.008 + 0.03 * self.random.unit().powi(3);
            let n = self.part(0.04) / 26;
            self.ball(
                Ball { at: tip.add(side), radius, tone: 0.0, hot: 1.0 },
                n,
                v3(0.0, 0.0, 0.0),
                0.0,
                Motion::Still,
            );
        }
    }
}

struct Ball {
    at: Vec3,
    radius: f32,
    tone: f32,
    hot: f32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_shape_fits_its_budget_and_its_box() {
        for name in NAMES {
            let points = build(name, 6000);
            assert_eq!(points.len(), 6000, "{name}");
            for p in points {
                for end in [p.at, p.at.add(p.travel)] {
                    let reach = end.x.abs().max(end.y.abs()).max(end.z.abs());
                    assert!(reach < 2.2, "{name} reaches {reach}");
                }
            }
        }
    }

    #[test]
    fn every_shape_on_the_page_exists() {
        for p in content::PROJECTS {
            assert!(NAMES.contains(&p.shape), "{}", p.shape);
            for b in p.beats {
                assert!(NAMES.contains(&b.shape), "{}", b.shape);
            }
        }
    }
}
