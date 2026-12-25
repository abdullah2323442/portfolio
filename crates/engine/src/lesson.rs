//! What he learns in class, one subject after the other. He stands beside a
//! model of the idea, large in the air, while two others watch from their
//! desk. Built from the same pieces as the stories of the projects.

use crate::figure::Guest;
use crate::math::{ramp, turn, v3, Vec3};
use crate::props::Prop;
use crate::tale::{mix, part, pop, throw, Scene, Watch};
use crate::work::towards;
use content::Rgb;
use std::f32::consts::{PI, TAU};

const AMBER: Rgb = [255, 196, 70];
const CORAL: Rgb = [255, 118, 104];
const SKY: Rgb = [92, 178, 255];
const MINT: Rgb = [84, 222, 160];
const LILAC: Rgb = [186, 140, 255];
const WHITE: Rgb = [255, 250, 240];
const RED: Rgb = [255, 66, 74];
/// Something without current, or not in use.
const DULL: Rgb = [112, 104, 132];

/// The middle of the model.
const SHOW: Vec3 = v3(0.8, 1.84, -0.3);
/// The middle of the board on the wall.
pub const BOARD: Vec3 = v3(0.86, 2.14, -1.5);
/// Where the two others sit.
pub const DESKS: [f32; 2] = [0.45, 1.25];
/// Where he stands.
const HIS: Vec3 = v3(-0.52, 0.0, -0.06);

/// A model in the air: `k` is how much of it is there.
struct Model<'a> {
    s: &'a mut Scene,
    k: f32,
}

impl Model<'_> {
    fn at(&self, p: Vec3) -> Vec3 {
        SHOW.add(p.scale(self.k))
    }

    /// A piece of any proportions in one colour; `lit` ones shine.
    fn cube(&mut self, p: Vec3, size: Vec3, tint: Rgb, lit: bool) {
        let (k, at) = (self.k, self.at(p));
        let m = [size.x * k, 0.0, 0.0, 0.0, size.y * k, 0.0, 0.0, 0.0, size.z * k];
        self.s.float(Prop::Cube, m, at, tint, lit);
    }

    fn orb(&mut self, p: Vec3, r: f32, tint: Rgb, lit: bool) {
        let m = turn(0.0, 0.0, r * self.k);
        self.s.float(Prop::Orb, m, self.at(p), tint, lit);
    }

    /// A flat round piece that a number fits on.
    fn disc(&mut self, p: Vec3, r: f32, tint: Rgb, lit: bool) {
        let k = r * self.k;
        let m = [k, 0.0, 0.0, 0.0, k, 0.0, 0.0, 0.0, k * 0.3];
        self.s.float(Prop::Orb, m, self.at(p), tint, lit);
    }

    fn rod(&mut self, a: Vec3, b: Vec3, thick: f32, tint: Rgb, lit: bool) {
        let way = b.sub(a);
        let long = way.size();
        if long < 1e-4 {
            return;
        }
        let y = way.scale(1.0 / long);
        let x = y.cross(v3(0.0, 0.0, 1.0)).normalize();
        let z = x.cross(y);
        let (w, l) = (thick * self.k, long * self.k);
        let m = [x.x * w, x.y * w, x.z * w, y.x * l, y.y * l, y.z * l, z.x * w, z.y * w, z.z * w];
        self.s.float(Prop::Rod, m, self.at(a), tint, lit);
    }

    fn piece(&mut self, prop: Prop, p: Vec3, yaw: f32, size: f32, tint: Rgb, lit: bool) {
        let m = turn(yaw, 0.0, size * self.k);
        self.s.float(prop, m, self.at(p), tint, lit);
    }

    /// A router, tipped forward so its top can be seen.
    fn router(&mut self, p: Vec3, size: f32) {
        self.s.float(Prop::Router, turn(0.0, 0.55, size * self.k), self.at(p), [255; 3], false);
    }

    /// Digits and dots, centred on `p`.
    fn number(&mut self, text: &str, p: Vec3, size: f32, tint: Rgb, lit: bool) {
        let wide = |c: char| if c == '.' { 0.36 } else { 0.74 } * size;
        let mut x = p.x - text.chars().map(wide).sum::<f32>() / 2.0;
        for c in text.chars() {
            let at = v3(x + wide(c) / 2.0, p.y, p.z);
            match c.to_digit(10) {
                Some(d) => self.piece(Prop::Digit(d as u8), at, 0.0, size, tint, lit),
                None => self.cube(at.sub(v3(0.0, size * 0.44, 0.0)), v3(0.14, 0.14, 0.14).scale(size), tint, lit),
            }
            x += wide(c);
        }
    }
}

/// Up at `from`, down again at `to`, both within a tenth.
fn during(t: f32, from: f32, to: f32) -> f32 {
    ramp(from, from + 0.06, t) * (1.0 - ramp(to - 0.06, to, t))
}

/// The place at share `t` of a way with bends.
fn along(way: &[Vec3], t: f32) -> Vec3 {
    let whole: f32 = way.windows(2).map(|w| w[1].sub(w[0]).size()).sum();
    let mut left = whole * t.clamp(0.0, 1.0);
    for w in way.windows(2) {
        let long = w[1].sub(w[0]).size();
        if left <= long {
            return mix(w[0], w[1], left / long.max(1e-6));
        }
        left -= long;
    }
    way[way.len() - 1]
}

fn at(x: f32, y: f32) -> Vec3 {
    v3(x, y, 0.0)
}

/// The class around the model; `focus` is what everyone looks at.
fn class(s: &mut Scene, w: &Watch, focus: Vec3) {
    // Each subject is seen from a slightly different side.
    let views: Vec<_> = (0..8)
        .map(|i| {
            let side = [0.1f32, 0.75, -0.1, 0.55][i % 4];
            (v3(side, 1.75, 4.0 - 0.12 * (i % 3) as f32), v3(0.42, 1.5, 0.0), 1.0)
        })
        .collect();
    s.watch(&views, w);
    let (t, time) = (w.t, w.time);
    s.put(Prop::Board, BOARD, 0.0, 1.55);

    // His near hand points at what happens.
    let facing = towards(HIS, v3(1.0, 0.0, 1.1));
    let turned = turn(facing, 0.0, 1.0);
    let near = |x: f32, y: f32, z: f32| HIS.add(v3(turned[0] * x + turned[6] * z, y, turned[2] * x + turned[8] * z));
    let shoulder = near(0.2, 1.26, 0.0);
    let points = shoulder.add(focus.sub(shoulder).normalize().scale(0.5));
    let up = during(t, 0.06, 0.94);
    let talks = v3(0.0, 0.03 * (time * 3.1).sin(), 0.02 * (time * 2.3).cos());
    let hands =
        [(near(-0.17, 1.0, -0.28).add(talks), 0.85), (mix(near(0.22, 0.78, -0.05), points, up), 0.5 + 0.45 * up)];
    let eyes = mix(v3(0.3, 1.6, 3.6), focus, during(t, 0.12, 0.88));
    let him = Guest { at: HIS, facing, sits: false, veiled: false, lean: 0.03, walks: (0.0, 0.0), hands, eyes };
    s.he(&him, time);

    let others: [(Rgb, Option<Rgb>); 2] = [([240, 236, 250], Some([96, 214, 226])), ([255, 176, 84], None)];
    for (i, (shirt, scarf)) in others.into_iter().enumerate() {
        let x = DESKS[i];
        // They write along, and look up again.
        let writes = 0.03 * (time * 6.0 + i as f32 * 2.0).sin();
        let table = |side: f32, dx: f32| v3(x + side * 0.12 + dx, 0.82, -0.68);
        let who = Guest {
            at: v3(x, 0.0, -1.02),
            facing: PI,
            sits: true,
            veiled: scarf.is_some(),
            lean: 0.02,
            walks: (0.0, 0.0),
            hands: [(table(1.0, 0.0), 0.97), (table(-1.0, writes), 0.97)],
            eyes: focus,
        };
        s.person(&who, shirt, scarf.unwrap_or(WHITE), time);
    }
}

/// How much of the model stands there: it comes, and makes room for the next.
fn there(t: f32, last: bool) -> f32 {
    pop(t, 0.02) * if last { 1.0 } else { 1.0 - ramp(0.93, 1.0, t) }
}

/// The subjects at university, in the order of the list on the page.
pub fn university(s: &mut Scene, w: &Watch) {
    s.put(Prop::Room, v3(0.0, 0.0, 0.0), 0.0, 1.0);
    let k = there(w.t, w.step == 7) * if w.tall { 0.8 } else { 0.86 };
    let mut m = Model { s, k };
    let subject = [program, logic, search, sort, join, share, send, learn][w.step.min(7)];
    let focus = subject(&mut m, w.t, w.time);
    let focus = m.at(focus);
    class(s, w, focus);
}

/// The training at Skill Zone.
pub fn training(s: &mut Scene, w: &Watch) {
    s.put(Prop::Lab, v3(0.0, 0.0, 0.0), 0.0, 1.0);
    let k = there(w.t, w.step == 3) * if w.tall { 0.8 } else { 0.86 };
    let mut m = Model { s, k };
    let subject = [subnet, vlan, route, guard][w.step.min(3)];
    let focus = subject(&mut m, w.t, w.time);
    let focus = m.at(focus);
    class(s, w, focus);
}

/// `while (rows > 0) lay(rows--);`
fn program(m: &mut Model, t: f32, _: f32) -> Vec3 {
    let (mut n, mut last) = (0, at(0.0, 0.0));
    for row in 0..5 {
        let many = 5 - row;
        for i in 0..many {
            let falls = part(t, 0.16 + n as f32 * 0.042, 0.1);
            if falls > 0.0 {
                let home = at((i as f32 - (many as f32 - 1.0) / 2.0) * 0.225, -0.5 + row as f32 * 0.205);
                let p = home.add(v3(0.0, 0.7 * (1.0 - falls * falls), 0.0));
                m.cube(p, v3(0.21, 0.19, 0.21), [CORAL, AMBER, MINT, SKY, LILAC][row], false);
                last = p;
            }
            n += 1;
        }
    }
    // The variable counts down.
    let laid = [5, 9, 12, 14, 15].iter().filter(|k| t > 0.2 + **k as f32 * 0.042).count();
    m.number(["5", "4", "3", "2", "1", "0"][laid], at(0.68, 0.26), 0.3, WHITE, true);
    last
}

/// Two switches, a gate and a lamp, in all four positions.
fn logic(m: &mut Model, t: f32, time: f32) -> Vec3 {
    let phase = ((t - 0.1) / 0.2).clamp(0.0, 3.0) as usize;
    let on = [phase > 1, phase % 2 == 1];
    let lamp = on[0] && on[1];
    let ink = |on: bool| if on { AMBER } else { DULL };
    for (i, y) in [0.22f32, -0.22].into_iter().enumerate() {
        m.number(if on[i] { "1" } else { "0" }, at(-0.82, y), 0.26, ink(on[i]), on[i]);
        m.rod(at(-0.66, y), at(-0.2, y), 0.022, ink(on[i]), on[i]);
        if on[i] {
            let far = (time * 1.3 + i as f32 * 0.4).fract();
            m.orb(at(-0.66 + 0.46 * far, y), 0.042, WHITE, true);
        }
    }
    m.piece(Prop::Gate, at(0.0, 0.0), 0.0, 0.8, SKY, false);
    m.rod(at(0.3, 0.0), at(0.62, 0.0), 0.022, ink(lamp), lamp);
    let glow = if lamp { 0.2 + 0.012 * (time * 9.0).sin() } else { 0.17 };
    m.orb(at(0.8, 0.02), glow, ink(lamp), lamp);
    m.cube(at(0.8, -0.2), v3(0.16, 0.1, 0.16), DULL, false);
    if lamp {
        at(0.8, 0.0)
    } else {
        at(-0.6, 0.1)
    }
}

/// Looking for 50 in a tree: right, left, found.
fn search(m: &mut Model, t: f32, time: f32) -> Vec3 {
    let nodes = [
        ("40", 0.0, 0.42),
        ("20", -0.46, 0.02),
        ("60", 0.46, 0.02),
        ("10", -0.7, -0.4),
        ("30", -0.23, -0.4),
        ("50", 0.23, -0.4),
        ("70", 0.7, -0.4),
    ];
    let path = [0, 2, 5];
    let looks = path.iter().enumerate().filter(|(i, _)| t > 0.34 + *i as f32 * 0.17).count();
    let seen = |i: usize| path.iter().take(looks).any(|p| *p == i);
    let spot = |i: usize| at(nodes[i].1, nodes[i].2);
    for i in 1..7 {
        let up = (i - 1) / 2;
        let hot = seen(i);
        m.rod(spot(up), spot(i), if hot { 0.022 } else { 0.013 }, if hot { AMBER } else { DULL }, hot);
    }
    for (i, (name, ..)) in nodes.into_iter().enumerate() {
        let size = 0.155 * pop(t, 0.04 + i as f32 * 0.03);
        let found = i == 5 && looks == 3;
        let beat = if found { 1.12 + 0.05 * (time * 7.0).sin() } else { 1.0 };
        let tint = if found {
            MINT
        } else if seen(i) {
            AMBER
        } else {
            SKY
        };
        m.disc(spot(i), size * beat, tint, false);
        m.number(name, spot(i).add(v3(0.0, 0.0, size * beat * 0.3)), size * 0.95, [44, 14, 40], false);
    }
    spot(path[looks.saturating_sub(1)])
}

/// Selection sort: the smallest that is left goes to the front.
fn sort(m: &mut Model, t: f32, _: f32) -> Vec3 {
    let mut bars = [4usize, 7, 2, 6, 1, 5, 3];
    let mut swaps = Vec::new();
    let mut sorted = bars;
    for i in 0..7 {
        let j = (i..7).min_by_key(|j| sorted[*j]).unwrap_or(i);
        if i != j {
            sorted.swap(i, j);
            swaps.push((i, j));
        }
    }
    let long = 0.72 / swaps.len() as f32;
    let mut moving = None;
    let mut done = 0;
    for (k, (i, j)) in swaps.iter().enumerate() {
        let far = part(t, 0.12 + k as f32 * long, long * 0.86);
        if far >= 1.0 {
            bars.swap(*i, *j);
            done = i + 1;
        } else if far > 0.0 {
            moving = Some((*i, *j, ramp(0.1, 0.95, far)));
        }
    }
    let done = if t > 0.85 { 7 } else { done };
    let x = |slot: usize| (slot as f32 - 3.0) * 0.25;
    let mut focus = at(x(done.min(6)), 0.0);
    for (slot, high) in bars.into_iter().enumerate() {
        let (mut p, mut near) = (x(slot), 0.0);
        if let Some((i, j, far)) = moving {
            // One passes in front, the other behind.
            let (to, side) = match slot {
                s if s == i => (j, -1.0),
                s if s == j => (i, 1.0),
                _ => (slot, 0.0),
            };
            p += (x(to) - x(slot)) * far;
            near = side * 0.26 * (far * PI).sin();
            if slot == j {
                focus = at(p, -0.2);
            }
        }
        let tall = 0.12 + high as f32 * 0.125;
        let tint = if slot < done {
            MINT
        } else if moving.is_some_and(|(i, j, _)| slot == i || slot == j) {
            AMBER
        } else {
            CORAL
        };
        m.cube(v3(p, -0.52 + tall / 2.0, near), v3(0.19, tall, 0.19), tint, false);
    }
    focus
}

/// Rows of two tables meet where their keys are the same.
fn join(m: &mut Model, t: f32, _: f32) -> Vec3 {
    let keys = [AMBER, CORAL, LILAC];
    let right = [2usize, 0, 1];
    let row = |i: usize| 0.46 - i as f32 * 0.17;
    let mut focus = at(0.0, 0.3);
    for (i, key) in keys.into_iter().enumerate() {
        let j = right.iter().position(|k| *k == i).unwrap_or(0);
        let (left_at, right_at) = (at(-0.52, row(i)), at(0.5, row(j)));
        for (p, body) in [(left_at, SKY), (right_at, MINT)] {
            m.cube(p.add(v3(-0.26, 0.0, 0.0)), v3(0.13, 0.13, 0.1), key, false);
            m.cube(p.add(v3(0.09, 0.0, 0.0)), v3(0.52, 0.13, 0.1), body, false);
        }
        let far = ramp(0.0, 1.0, part(t, 0.2 + i as f32 * 0.2, 0.2));
        if far > 0.0 {
            let home = at(0.0, -0.17 - i as f32 * 0.17);
            let out = v3(0.0, 0.0, 0.14);
            let a = throw(left_at.add(out), home.add(v3(-0.33, 0.0, 0.0)), 0.06, far);
            let b = throw(right_at.add(out), home.add(v3(0.37, 0.0, 0.0)), 0.06, far);
            m.cube(a.add(v3(-0.26, 0.0, 0.0)), v3(0.13, 0.13, 0.1), key, true);
            m.cube(a.add(v3(0.09, 0.0, 0.0)), v3(0.52, 0.13, 0.1), SKY, false);
            // The key is there once, not twice.
            let left = 1.0 - ramp(0.7, 1.0, far);
            if left > 0.01 {
                m.cube(b.add(v3(-0.26, 0.0, 0.0)), v3(0.13, 0.13, 0.1).scale(left), key, true);
            }
            m.cube(b.add(v3(0.09 - 0.07 * far, 0.0, 0.0)), v3(0.52, 0.13, 0.1), MINT, false);
            focus = mix(a, b, 0.5);
        }
    }
    focus
}

/// Every program gets a moment on the processor, then waits again.
fn share(m: &mut Model, t: f32, time: f32) -> Vec3 {
    let tints = [AMBER, CORAL, SKY, LILAC];
    let turn_ = ((t - 0.1) / 0.098).max(0.0);
    let (now, far) = (turn_ as usize, turn_.fract());
    let busy = turn_ > 0.0 && now < 8;
    let on = if busy { ramp(0.0, 0.3, far) * (1.0 - ramp(0.72, 1.0, far)) } else { 0.0 };
    m.piece(Prop::Chip, at(0.0, -0.12), 0.0, 1.0, if busy { tints[now % 4] } else { DULL }, on > 0.5);
    let mut focus = at(0.0, 0.0);
    for (i, tint) in tints.into_iter().enumerate() {
        let wait = at([-0.72f32, 0.72][i % 2], [0.32f32, -0.36][i / 2]);
        let mine = busy && now % 4 == i;
        let p = if mine { throw(wait, v3(0.0, -0.02, 0.2), 0.1, on) } else { wait };
        // What is left of its work gets less with every turn.
        let turns = (now.min(8) + 3 - i) / 4;
        let left = 1.0 - 0.34 * turns as f32 - if mine { 0.34 * far } else { 0.0 };
        let left = left.max(0.3);
        let float = v3(0.0, 0.012 * (time * 2.0 + i as f32).sin(), 0.0);
        m.cube(p.add(float), v3(0.27, 0.27, 0.2).scale(left), tint, mine && on > 0.5);
        m.rod(wait, mix(wait, at(0.0, -0.12), 0.62), 0.01, DULL, false);
        if mine {
            focus = p;
        }
    }
    focus
}

/// Six packets take three ways and are put back in order.
fn send(m: &mut Model, t: f32, _: f32) -> Vec3 {
    let (a, b) = (at(-0.8, -0.02), at(0.8, -0.02));
    let hops = [at(-0.28, 0.36), at(0.26, 0.42), at(-0.02, 0.0), at(-0.24, -0.38), at(0.3, -0.36)];
    let ways: [Vec<Vec3>; 3] = [vec![a, hops[0], hops[1], b], vec![a, hops[2], b], vec![a, hops[3], hops[4], b]];
    for way in &ways {
        for w in way.windows(2) {
            m.rod(w[0], w[1], 0.011, DULL, false);
        }
    }
    m.rod(hops[0], hops[2], 0.011, DULL, false);
    m.rod(hops[2], hops[4], 0.011, DULL, false);
    for p in hops {
        m.orb(p, 0.062, SKY, false);
    }
    let whole = t > 0.8;
    m.piece(Prop::Computer, a, 0.25, 0.46, if t < 0.5 { AMBER } else { SKY }, true);
    m.piece(Prop::Computer, b, -0.25, 0.46, if whole { MINT } else { SKY }, true);
    let mut focus = a;
    for i in 0..6 {
        let tint = [CORAL, AMBER, MINT, SKY, LILAC, WHITE][i];
        // The longer ways take longer: they arrive in another order.
        let far = ramp(0.0, 1.0, part(t, 0.16 + i as f32 * 0.055, [0.34, 0.2, 0.3][i % 3]));
        let stack = |x: f32| v3(x - 0.17 + (i % 3) as f32 * 0.17, 0.5 - (i / 3) as f32 * 0.16, 0.08);
        let p = if far <= 0.0 {
            stack(a.x)
        } else if far < 1.0 {
            along(&ways[i % 3], far).add(v3(0.0, 0.0, 0.1))
        } else {
            stack(b.x)
        };
        m.cube(p, v3(0.14, 0.13, 0.1), tint, far > 0.0 && far < 1.0);
        let name = ["1", "2", "3", "4", "5", "6"][i];
        m.number(name, p.add(v3(0.0, 0.0, 0.056)), 0.09, [44, 14, 40], false);
        if far > 0.0 && far < 1.0 {
            focus = p;
        }
    }
    if whole {
        focus = b;
    }
    focus
}

/// A picture of a leaf runs through the layers of a network.
fn learn(m: &mut Model, t: f32, time: f32) -> Vec3 {
    let layers: [(f32, usize); 4] = [(-0.36, 4), (0.0, 5), (0.36, 4), (0.74, 2)];
    let spot = |l: usize, i: usize| {
        let (x, many) = layers[l];
        at(x, (i as f32 - (many as f32 - 1.0) / 2.0) * -0.225)
    };
    // It passes several times while it learns, and is sure in the end.
    let wave = if t < 0.62 { ((t - 0.12).max(0.0) / 0.125).fract() * 5.0 - 0.6 } else { (t - 0.62) / 0.12 * 5.0 - 0.6 };
    let sure = t > 0.72;
    for l in 0..3 {
        for i in 0..layers[l].1 {
            for j in 0..layers[l + 1].1 {
                let strong = (i * 5 + j * 3 + l) % 3 == 0;
                let passing = (wave - l as f32 - 0.5).abs() < 0.55 && t > 0.12;
                // In the end only the answer is left.
                let hot = strong && if sure { l < 2 || j == 0 } else { passing };
                m.rod(spot(l, i), spot(l + 1, j), if hot { 0.011 } else { 0.005 }, if hot { AMBER } else { DULL }, hot);
            }
        }
    }
    for (l, (_, many)) in layers.into_iter().enumerate() {
        for i in 0..many {
            let lit = (wave - l as f32).abs() < 0.5 && t > 0.12 && (i + l) % 2 == 0 && !sure;
            let answer = l == 3 && i == 0 && sure;
            let grow = pop(t, 0.03 + l as f32 * 0.03) * if answer { 1.35 + 0.08 * (time * 7.0).sin() } else { 1.0 };
            let tint = if answer {
                CORAL
            } else if lit {
                AMBER
            } else {
                [SKY, LILAC, LILAC, MINT][l]
            };
            m.orb(spot(l, i), 0.068 * grow, tint, lit || answer);
        }
    }
    m.piece(Prop::SickLeaf, at(-0.78, -0.42), 0.2, 0.15, WHITE, false);
    if t > 0.1 && !sure {
        let far = (t * 7.0).fract();
        m.cube(v3(-0.76, -0.24 + 0.62 * far, 0.12), v3(0.5, 0.014, 0.014), MINT, true);
    }
    if sure {
        spot(3, 0)
    } else {
        at(-0.4 + 0.2 * wave.clamp(0.0, 4.0), 0.1)
    }
}

/// 192.168.10.0/24 becomes four networks of the same size.
fn subnet(m: &mut Model, t: f32, time: f32) -> Vec3 {
    let tints = [AMBER, CORAL, MINT, LILAC];
    m.number("192.168.10.0", at(0.0, 0.42), 0.19, WHITE, true);
    let cut = ramp(0.0, 1.0, part(t, 0.24, 0.24));
    for (i, tint) in tints.into_iter().enumerate() {
        let x = (i as f32 - 1.5) * (0.42 + 0.06 * cut);
        let c = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * cut) as u8;
        let tint = [c(SKY[0], tint[0]), c(SKY[1], tint[1]), c(SKY[2], tint[2])];
        let rises = 0.05 * (part(t, 0.24 + i as f32 * 0.05, 0.16) * PI).sin();
        m.cube(at(x, 0.08 + rises), v3(0.42, 0.24, 0.2), tint, false);
        let name = pop(t, 0.5 + i as f32 * 0.06);
        m.number(["0", "64", "128", "192"][i], v3(x, 0.08 + rises, 0.11), 0.14 * name, [30, 16, 44], false);
        // The devices of each network talk among themselves.
        for n in 0..3 {
            let p = at(x + (n as f32 - 1.0) * 0.14, -0.34 - 0.06 * (n % 2) as f32);
            let grow = pop(t, 0.6 + i as f32 * 0.05 + n as f32 * 0.02);
            m.orb(p, 0.05 * grow, tint, (time * 2.0 + (i * 3 + n) as f32 * 0.7).sin() > 0.5 && grow > 0.9);
            if grow > 0.9 {
                m.rod(at(x, -0.05), p, 0.008, tint, false);
            }
        }
    }
    at((t * 1.4 - 0.7) * 0.9, 0.08)
}

/// Three computers hear the message, the other three never do.
fn vlan(m: &mut Model, t: f32, _: f32) -> Vec3 {
    let hub = at(0.0, -0.02);
    m.piece(Prop::Switch, hub, 0.0, 1.0, WHITE, false);
    let tints = [AMBER, SKY];
    let seat = |i: usize| at(([-0.68f32, 0.0, 0.68])[i % 3], [0.34f32, -0.46][i / 3]);
    let member = |i: usize| i % 2;
    // First one network talks, then the other.
    let mut focus = hub;
    let mut hears = [false; 6];
    for (group, from) in [(0usize, 0.2f32), (1, 0.56)] {
        let sender = group;
        let (up, down) = (ramp(0.0, 1.0, part(t, from, 0.13)), ramp(0.0, 1.0, part(t, from + 0.14, 0.15)));
        if up > 0.0 {
            hears[sender] = true;
        }
        if up > 0.0 && up < 1.0 {
            focus = mix(seat(sender), hub, up);
            m.cube(focus.add(v3(0.0, 0.0, 0.16)), v3(0.12, 0.09, 0.05), tints[group], true);
        }
        for i in (0..6).filter(|i| member(*i) == group && *i != sender) {
            if down > 0.0 && down < 1.0 {
                focus = mix(hub, seat(i), down);
                m.cube(focus.add(v3(0.0, 0.0, 0.16)), v3(0.12, 0.09, 0.05), tints[group], true);
            }
            hears[i] |= down >= 1.0;
        }
    }
    for (i, heard) in hears.into_iter().enumerate() {
        let (p, tint) = (seat(i), tints[member(i)]);
        let port = hub.add(v3((i % 3) as f32 * 0.16 - 0.16, if i < 3 { 0.07 } else { -0.07 }, 0.06));
        if t > 0.1 {
            m.rod(p, port, 0.013, tint, false);
        }
        m.piece(Prop::Computer, p, 0.0, 0.4 * pop(t, 0.03 + i as f32 * 0.02), if heard { tint } else { DULL }, heard);
    }
    focus
}

/// The cheapest way wins until it breaks.
fn route(m: &mut Model, t: f32, time: f32) -> Vec3 {
    let (a, top, b) = (at(-0.8, -0.02), at(0.0, 0.36), at(0.8, -0.02));
    let (low, right) = (at(-0.32, -0.42), at(0.36, -0.42));
    let broken = t > 0.44;
    let found = t > 0.6;
    let first = [a, top, b];
    let second = [a, low, right, b];
    let line = |m: &mut Model, p: Vec3, q: Vec3, used: bool| {
        m.rod(p, q, if used { 0.02 } else { 0.012 }, if used { MINT } else { DULL }, used);
    };
    line(m, a, top, !broken);
    if broken {
        // Two loose ends.
        let hang = v3(0.0, -0.1 * pop(t, 0.44).min(1.2), 0.0);
        m.rod(top, mix(top, b, 0.36).add(hang), 0.016, RED, true);
        m.rod(b, mix(b, top, 0.36).add(hang), 0.016, RED, true);
    } else {
        line(m, top, b, true);
    }
    for w in second.windows(2) {
        line(m, w[0], w[1], found);
    }
    for (p, cost) in [(at(-0.5, 0.3), "10"), (at(0.5, 0.3), "10")] {
        m.number(cost, p, 0.12, if broken && p.x > 0.0 { RED } else { WHITE }, true);
    }
    for (p, cost) in [(at(-0.68, -0.34), "10"), (at(0.02, -0.28), "20"), (at(0.72, -0.34), "10")] {
        m.number(cost, p, 0.12, WHITE, true);
    }
    for (i, p) in [a, top, b, low, right].into_iter().enumerate() {
        m.router(p.sub(v3(0.0, 0.05, 0.0)), 0.72 * pop(t, 0.03 + i as f32 * 0.025));
    }
    // Traffic, on whichever way is open.
    let way: Option<&[Vec3]> = if !broken {
        Some(&first)
    } else if found {
        Some(&second)
    } else {
        None
    };
    let mut focus = at(0.4, 0.17);
    if let Some(way) = way.filter(|_| t > 0.16) {
        for i in 0..3 {
            let p = along(way, (time * 0.35 + i as f32 / 3.0).fract()).add(v3(0.0, 0.0, 0.15));
            m.cube(p, v3(0.1, 0.09, 0.06), AMBER, true);
        }
        focus = way[1];
    }
    if broken && !found {
        let since = part(t, 0.44, 0.14);
        for k in 0..8 {
            let (s, c) = (k as f32 / 8.0 * TAU).sin_cos();
            m.orb(at(0.4 + c * 0.3 * since, 0.17 + s * 0.3 * since), 0.028 * (1.0 - since), RED, true);
        }
    }
    focus
}

/// A router with Wi-Fi for guests, and a wall that knows whom to refuse.
fn guard(m: &mut Model, t: f32, time: f32) -> Vec3 {
    let hub = at(0.18, -0.34);
    m.router(hub, 1.2);
    for i in 0..3 {
        let far = (time * 0.45 + i as f32 / 3.0).fract();
        let tint = if far < 0.6 { SKY } else { DULL };
        m.piece(Prop::Arc, hub.add(v3(0.0, 0.32, -0.06)), 0.0, 0.1 + 0.52 * far, tint, true);
    }
    // Three devices join, one after the other.
    for (i, p) in [at(0.0, 0.42), at(0.52, 0.4), at(0.84, 0.0)].into_iter().enumerate() {
        let joined = t > 0.24 + i as f32 * 0.09;
        m.piece(
            Prop::Computer,
            p,
            -0.1,
            0.36 * pop(t, 0.06 + i as f32 * 0.04),
            if joined { MINT } else { DULL },
            joined,
        );
    }
    // The wall, brick by brick.
    let gap = 1;
    for row in 0..5 {
        for i in 0..2 {
            let up = pop(t, 0.12 + (row * 2 + i) as f32 * 0.018);
            let p = v3(-0.34, -0.42 + row as f32 * 0.2, (i as f32 - 0.5) * 0.24 + (row % 2) as f32 * 0.06);
            let open = row == gap && during(t, 0.6, 0.82) > 0.5;
            m.cube(p, v3(0.13, 0.18, 0.22).scale(up), if open { MINT } else { CORAL }, open);
        }
    }
    let mut focus = hub.add(v3(0.0, 0.4, 0.0));
    // Strangers bounce off; the one who may pass goes through.
    for i in 0..4 {
        let far = part(t, 0.38 + i as f32 * 0.05, 0.18);
        if far > 0.0 && far < 1.0 {
            let y = [0.3f32, -0.02, 0.42, 0.12][i];
            let from = at(-1.0, y);
            let hit = v3(-0.46, y, 0.05);
            let p = if far < 0.5 {
                mix(from, hit, far * 2.0)
            } else {
                throw(hit, at(-0.86, y - 0.5), 0.12, far * 2.0 - 1.0)
            };
            m.orb(p, 0.06 * (1.0 - ramp(0.8, 1.0, far)), RED, true);
            focus = p;
        }
    }
    let passes = ramp(0.0, 1.0, part(t, 0.6, 0.18));
    if passes > 0.0 {
        let p = along(&[at(-1.0, -0.22), at(-0.34, -0.22), hub], passes);
        m.orb(p.add(v3(0.0, 0.0, 0.05)), 0.06 * (1.0 - ramp(0.94, 1.0, passes)), MINT, true);
        focus = p;
    }
    focus
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_way_starts_and_ends_where_it_says() {
        let way = [at(0.0, 0.0), at(1.0, 0.0), at(1.0, 1.0)];
        assert!(along(&way, 0.0).sub(way[0]).size() < 1e-5);
        assert!(along(&way, 0.5).sub(way[1]).size() < 1e-5);
        assert!(along(&way, 1.0).sub(way[2]).size() < 1e-5);
    }

    #[test]
    fn the_bars_end_in_order() {
        let mut s = Scene::new();
        sort(&mut Model { s: &mut s, k: 1.0 }, 0.9, 0.0);
        let tall: Vec<f32> = s.items.iter().map(|i| i.turn[4]).collect();
        assert_eq!(tall.len(), 7);
        assert!(tall.windows(2).all(|w| w[0] < w[1]), "{tall:?}");
        assert!(s.items.windows(2).all(|w| w[0].at.x < w[1].at.x));
    }

    #[test]
    fn a_pyramid_has_fifteen_blocks() {
        let mut s = Scene::new();
        program(&mut Model { s: &mut s, k: 1.0 }, 0.92, 0.0);
        assert_eq!(s.items.iter().filter(|i| i.prop == Prop::Cube).count(), 15);
    }

    #[test]
    fn the_lamp_needs_both() {
        for (t, lamp) in [(0.15, false), (0.35, false), (0.55, false), (0.8, true)] {
            let mut s = Scene::new();
            logic(&mut Model { s: &mut s, k: 1.0 }, t, 0.0);
            let last = s.items.iter().rfind(|i| i.prop == Prop::Orb).expect("a lamp");
            assert_eq!(last.lit, lamp, "at {t}");
        }
    }
}
