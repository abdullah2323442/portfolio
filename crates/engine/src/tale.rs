//! How the projects work, acted out: a sick plant that gets a diagnosis,
//! thesis groups on their way to approval, a day at a pharmacy, a market
//! stall, and a post that finds its readers. A story runs from 0 to its number of steps, and every picture
//! follows from that one number. The classes of the ride use the same stage.

use crate::figure::{self, Guest, Joint, Part};
use crate::lesson;
use crate::math::{ramp, times, turn, v3, Vec3};
use crate::models;
use crate::props::{
    self, Prop, COUNTER, DRUM, GAPS, INVOICE, LABEL, PHOTO, PLANT, READERS, REPORT, SEATS, STALL, WALL, WRITER,
};
use crate::ride::{spring, tilt, Look};
use crate::work::towards;
use content::{Rgb, CHAPTERS, CLASSES, SCENES};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub struct Item {
    pub prop: Prop,
    pub turn: [f32; 9],
    pub at: Vec3,
    pub size: f32,
    pub tint: Rgb,
    /// Shines in its colour.
    pub lit: bool,
    /// Part of an idea in the air, which throws no shadow.
    pub floats: bool,
}

/// Which step is up, how far it is, and who is looking.
pub struct Watch {
    pub step: usize,
    pub t: f32,
    pub time: f32,
    pub tall: bool,
    pub lean: (f32, f32),
}

/// Someone with a shirt, and a scarf in its own colour.
pub struct Person {
    pub joints: Vec<Joint>,
    pub shirt: Rgb,
    pub scarf: Rgb,
}

pub struct Scene {
    pub items: Vec<Item>,
    pub people: Vec<Person>,
    pub look: Look,
    /// 1 in full light.
    pub light: f32,
}

/// The middle of each stage, for its light and its shadows.
pub const MIDDLE: Vec3 = v3(0.5, 0.0, 0.2);

const NONE: Rgb = [255, 255, 255];
const AMBER: Rgb = [255, 196, 70];
const CORAL: Rgb = [255, 118, 104];
const SKY: Rgb = [108, 190, 255];
const SUPPLIERS: [Rgb; 3] = [AMBER, CORAL, SKY];
const AREAS: [Rgb; 3] = [[255, 206, 70], [255, 116, 130], [96, 214, 226]];

pub fn mix(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    a.add(b.sub(a).scale(t))
}

/// From one place to another through the air.
pub fn throw(a: Vec3, b: Vec3, high: f32, t: f32) -> Vec3 {
    mix(a, b, t).add(v3(0.0, high * (t * PI).sin(), 0.0))
}

/// How far something is that starts at `from` and takes `long`.
pub fn part(t: f32, from: f32, long: f32) -> f32 {
    ((t - from) / long).clamp(0.0, 1.0)
}

/// Grows out of nothing with a bounce.
pub fn pop(t: f32, from: f32) -> f32 {
    if t <= from {
        0.0
    } else {
        spring((t - from) / 0.22)
    }
}

/// Where something is held: place, turn, size.
#[derive(Clone, Copy)]
struct Hold(Vec3, f32, f32);

impl Hold {
    fn to(self, o: Hold, t: f32) -> Hold {
        let m = |a: f32, b: f32| a + (b - a) * t;
        // It swings a little towards the viewer on its way.
        let out = v3(0.0, 0.05, 0.25).scale((t * PI).sin());
        Hold(mix(self.0, o.0, t).add(out), m(self.1, o.1), m(self.2, o.2))
    }
}

impl Scene {
    pub fn new() -> Self {
        let o = v3(0.0, 0.0, 0.0);
        let look = Look { eye: o, aim: o, at: (0.0, 0.0), zoom: 1.0 };
        Scene { items: Vec::new(), people: Vec::new(), look, light: 1.0 }
    }

    fn turned(&mut self, prop: Prop, turn: [f32; 9], at: Vec3, size: f32, tint: Rgb) {
        if size > 0.001 {
            self.items.push(Item { prop, turn, at, size, tint, lit: false, floats: false });
        }
    }

    /// A piece of an idea, with its size in its matrix.
    pub fn float(&mut self, prop: Prop, turn: [f32; 9], at: Vec3, tint: Rgb, lit: bool) {
        if turn.iter().map(|v| v.abs()).sum::<f32>() > 0.002 {
            self.items.push(Item { prop, turn, at, size: 1.0, tint, lit, floats: true });
        }
    }

    pub fn put(&mut self, prop: Prop, at: Vec3, yaw: f32, size: f32) {
        self.turned(prop, turn(yaw, 0.0, 1.0), at, size, NONE);
    }

    fn dyed(&mut self, prop: Prop, at: Vec3, yaw: f32, size: f32, tint: Rgb) {
        self.turned(prop, turn(yaw, 0.0, 1.0), at, size, tint);
    }

    fn hold(&mut self, prop: Prop, h: Hold, time: f32) {
        // Large things in the air are never quite still.
        let float = v3(0.0, 0.012 * (time * 1.3).sin(), 0.0).scale(ramp(0.3, 0.8, h.2));
        self.put(prop, h.0.add(float), h.1, h.2);
    }

    /// A short burst of light.
    fn sparks(&mut self, at: Vec3, t: f32, from: f32) {
        let since = part(t, from, 0.22);
        if since > 0.0 && since < 1.0 {
            for k in 0..18 {
                let (s, c) = (k as f32 * 2.4).sin_cos();
                let far = 0.25 + 0.45 * (k as f32 * 0.618).fract();
                let fly = v3(c * far, s * far, 0.1).scale(since.sqrt());
                self.put(Prop::Flash, at.add(fly), 0.0, 0.017 * (1.0 - since));
            }
        }
    }

    pub fn person(&mut self, who: &Guest, shirt: Rgb, scarf: Rgb, time: f32) {
        self.people.push(Person { joints: figure::guest(who, time), shirt, scarf });
    }

    /// The driver himself, with his glasses, his beard and his own shirt.
    pub fn he(&mut self, who: &Guest, time: f32) {
        let mut joints = figure::guest(who, time);
        let (turn, at) = (joints[1].turn, joints[1].at);
        joints.extend([Part::Glasses, Part::Beard].map(|part| Joint { part, turn, at }));
        self.people.push(Person { joints, shirt: [142, 28, 62], scarf: NONE });
    }

    /// The camera goes from the view of the step before to that of this one.
    /// On a tall window it steps back, and the scene stands under the text.
    pub fn watch(&mut self, views: &[(Vec3, Vec3, f32)], w: &Watch) {
        let Watch { step, t, tall, lean, .. } = *w;
        let view = |i: usize| {
            let (eye, aim, zoom) = views[i];
            let back = eye.sub(aim).scale(if tall { 1.62 } else { 1.0 });
            let eye = aim.add(back).add(v3(lean.0 * 3.0, lean.1, 0.0));
            let aim = if tall { v3(aim.x * 0.5 + 0.22, aim.y, aim.z) } else { aim };
            Look {
                eye,
                aim,
                at: if tall { (0.0, -0.42) } else { (0.46, -0.08) },
                zoom: if tall { zoom.min(1.25) } else { zoom },
            }
        };
        self.look = view(step.saturating_sub(1)).mix(view(step), ramp(0.0, 0.34, t));
    }
}

/// Everything there is to see when story `tale` has come to `u`.
pub fn scene(tale: usize, u: f32, time: f32, aspect: f32, lean: (f32, f32)) -> Scene {
    let (step, t) = moment(tale, u);
    let w = Watch { step, t, time, tall: aspect < 1.1, lean };
    let mut s = Scene::new();
    let tell = [pharmacy, market, thesis, plant, blog, lesson::university, lesson::training][tale];
    tell(&mut s, &w);
    s
}

/// How many steps a story or a class has.
pub fn steps(tale: usize) -> usize {
    match SCENES.iter().position(|s| *s == tale) {
        Some(class) => CHAPTERS[CLASSES[class]].jobs.len(),
        None => content::tales().nth(tale).map_or(1, |p| p.story.len()),
    }
}

/// The step that is up, and how far it is.
pub fn moment(tale: usize, u: f32) -> (usize, f32) {
    let step = (u.max(0.0) as usize).min(steps(tale) - 1);
    (step, (u - step as f32).clamp(0.0, 1.0))
}

/// The moment that shows a step best in a single picture.
pub fn still(tale: usize, step: usize) -> f32 {
    let best: &[f32] = match tale {
        0 => &[0.8, 0.8, 0.86, 0.86, 0.9],
        1 => &[0.8, 0.6, 0.62, 0.8, 0.8],
        2 => &[0.75, 0.8, 0.8, 0.5, 0.8, 0.75],
        3 => &[0.45, 0.62, 0.8, 0.62, 0.9],
        _ => &[0.7, 0.62, 0.62, 0.72, 0.7],
    };
    step as f32 + best[step]
}

const SHIRT_A: Rgb = [38, 142, 136];
const SCARF_A: Rgb = [240, 128, 150];

fn plant(s: &mut Scene, w: &Watch) {
    let Watch { step, t, time, tall, .. } = *w;
    let views = [
        (v3(0.1, 1.6, 3.7), v3(0.12, 1.02, 0.0), 1.0),
        (v3(0.25, 1.6, 4.1), v3(0.3, 1.22, 0.0), 1.0),
        (v3(0.2, 1.3, 3.2), v3(0.3, 1.08, 0.1), 1.0),
        (v3(0.75, 1.6, 4.0), v3(0.55, 1.05, 0.0), 1.0),
        (v3(0.35, 1.5, 4.3), v3(0.4, 1.1, 0.0), 1.0),
    ];
    s.watch(&views, w);
    s.put(Prop::Garden, v3(0.0, 0.0, 0.0), 0.0, 1.0);
    let at = |k: usize| {
        if step > k {
            1.0
        } else if step == k {
            t
        } else {
            0.0
        }
    };

    // The plant: one leaf is sick. It is cut off, and a new one grows.
    let grown = [
        (-0.62f32, 0.35f32, -0.06f32, 0.15f32, 0.72f32),
        (0.04, -0.1, -0.1, 0.17, 0.92),
        (-1.12, 0.2, -0.04, 0.12, 0.86),
        (1.05, 0.0, -0.14, 0.125, 0.95),
        (-0.25, 0.5, -0.12, 0.13, 1.0),
    ];
    for (i, (roll, yaw, z, size, y)) in grown.into_iter().enumerate() {
        let sway = 0.02 * (time * 1.1 + i as f32).sin();
        s.turned(Prop::Leaf, times(turn(yaw, 0.0, 1.0), tilt(roll + sway)), PLANT.add(v3(0.0, y, z)), size, NONE);
    }
    let (root, slant, size) = (PLANT.add(v3(0.0, 0.62, 0.04)), 0.62f32, 0.155);
    let cut = at(3);
    let held = root.add(v3(-slant.sin(), slant.cos(), 0.0).scale(1.6 * size));
    let basket = v3(-0.26, 0.0, 0.2);
    let drop = basket.add(v3(0.12, 0.72, -0.1));
    let taken = ramp(0.34, 0.58, cut);
    let fall = part(cut, 0.6, 0.14);
    let hand = throw(held, drop, 0.12, taken);
    let droop = slant + 0.9 * taken;
    let stem = v3(-droop.sin(), droop.cos(), 0.0).scale(1.6 * size);
    let leaf = hand.sub(stem).add(v3(0.0, -0.45 * fall * fall, 0.0));
    let sway = 0.02 * (time * 1.1).sin() * (1.0 - taken);
    s.turned(Prop::SickLeaf, tilt(droop + sway), leaf, size * (1.0 - 0.96 * ramp(0.7, 1.0, fall)), NONE);
    s.turned(Prop::Leaf, tilt(0.7), root, 0.13 * pop(cut, 0.72), NONE);
    if step >= 3 {
        s.put(Prop::Basket, basket, 0.0, pop(cut, 0.06));
    }
    for (i, (x, y, z)) in
        [(-0.42f32, 1.34f32, 0.16f32), (0.12, 1.72, 0.06), (0.46, 1.38, 0.12), (-0.05, 1.12, 0.2), (0.62, 1.05, 0.05)]
            .into_iter()
            .enumerate()
    {
        let open = pop(at(4), 0.1 + i as f32 * 0.09);
        s.dyed(
            Prop::Bloom,
            PLANT.add(v3(x, y, z)),
            0.2 * (x * 3.0).sin(),
            0.115 * open,
            [[255, 118, 150], [255, 236, 240], [255, 170, 70]][i % 3],
        );
    }

    // The gardener: takes the photo, reads, cuts the leaf, is glad.
    let stands = [v3(-0.48, 0.0, 0.05), v3(0.22, 0.0, -0.28)];
    // While the phone is in front she stands beside the plant.
    let beside = v3(0.12, 0.0, -0.42);
    let (goes, back) = (ramp(0.04, 0.26, at(3)), ramp(0.02, 0.24, at(4)));
    let aside = ramp(0.0, 0.26, at(1));
    let (spot, walks) = match step {
        0 | 1 => (mix(stands[0], beside, aside), aside),
        2 | 3 => (mix(beside, stands[1], goes), goes),
        _ => (mix(stands[1], beside, back), back),
    };
    let busy = 4.0 * walks * (1.0 - walks);
    let shown = v3(-0.03, 1.22, 0.09);
    let phone_hand = Hold(shown, -0.95, 0.24);
    let ahead = if step == 3 {
        towards(spot, hand)
    } else {
        towards(spot, mix(held, v3(-0.3, 0.0, 1.6), if step == 4 { back } else { aside * (1.0 - goes) }))
    };
    let shot = at(0);
    let lifts = ramp(0.08, 0.3, shot);
    // After the photo the phone comes to the front, large enough to read.
    let front = [
        phone_hand,
        Hold(if tall { v3(-0.2, 1.34, 0.9) } else { v3(-0.5, 1.2, 0.9) }, 0.2, 1.02),
        Hold(if tall { v3(-0.22, 1.28, 0.7) } else { v3(-0.5, 1.12, 0.7) }, 0.22, 0.95),
        if tall { Hold(v3(0.98, 1.42, 0.5), -0.12, 0.86) } else { Hold(v3(1.22, 1.24, 0.75), -0.2, 1.05) },
        if tall { Hold(v3(-0.2, 1.28, 0.9), 0.14, 0.95) } else { Hold(v3(-0.5, 1.2, 0.85), 0.16, 1.02) },
    ];
    let phone = front[step.saturating_sub(1)].to(front[step], if step == 0 { 1.0 } else { ramp(0.0, 0.2, t) });
    let phone = Hold(phone.0.sub(v3(0.0, 0.32 * (1.0 - if step == 0 { lifts } else { 1.0 }), 0.0)), phone.1, phone.2);
    s.hold(Prop::Phone, phone, time);

    let side_of = |x: f32, y: f32, z: f32| spot.add(apply(ahead, v3(x, y, z)));
    let lap = |side: f32| side_of(side * 0.2, 0.78, -0.06);
    let glad = pop(at(4), 0.3) * (1.0 - ramp(0.85, 1.0, at(4)) * 0.6);
    let clap = 0.04 + 0.05 * (time * 12.0).sin().abs();
    let hands = [-1.0f32, 1.0].map(|side| {
        let camera = shown.add(v3(-0.01, -0.05 - 0.32 * (1.0 - lifts), side * 0.055));
        let rest = lap(side);
        let read = mix(camera, rest, if step == 0 { 0.0 } else { ramp(0.0, 0.2, at(1)) });
        // The right hand takes the leaf to the basket.
        let work = if side > 0.0 { hand } else { lap(side) };
        let cuts = ramp(0.2, 0.34, cut) * (1.0 - ramp(0.62, 0.74, cut));
        let joy = side_of(side * clap, 1.24, -0.32);
        let glad = if step == 4 { glad.clamp(0.0, 1.0) } else { 0.0 };
        let holds = 1.0 - ramp(0.0, 0.2, at(1));
        let busy = holds.max(glad).max(if side > 0.0 { cuts } else { 0.0 });
        (mix(mix(read, work, cuts), joy, glad), 0.97 * busy)
    });
    let eyes = match step {
        0 => mix(held, shown, ramp(0.1, 0.3, t)),
        1 | 2 => phone.0,
        3 => hand,
        _ => v3(0.2, 1.5, 3.0),
    };
    let gardener = Guest {
        at: spot,
        facing: ahead,
        sits: false,
        veiled: true,
        lean: 0.05 + 0.2 * ramp(0.2, 0.34, cut) * (1.0 - ramp(0.62, 0.74, cut)),
        walks: (walks * 0.75, busy),
        hands,
        eyes,
    };
    s.person(&gardener, SHIRT_A, SCARF_A, time);

    // The flash, and the photo on its way to the service and back.
    if step == 0 {
        let flash = part(t, 0.56, 0.16);
        s.put(Prop::Flash, shown.add(v3(0.05, 0.05, 0.0)), 0.0, 0.09 * (flash * PI).sin());
        s.sparks(shown.add(v3(0.08, 0.05, 0.05)), t, 0.6);
    }
    let cloud = v3(if tall { 0.62 } else { 1.0 }, if tall { 2.25 } else { 2.05 }, -0.5);
    let here = pop(at(1), 0.1) * (1.0 - ramp(0.0, 0.16, at(3)));
    if step >= 1 {
        s.put(Prop::Cloud, cloud, 0.0, 0.26 * here);
        s.put(Prop::Print(LABEL), cloud.add(v3(0.0, -0.05, 0.24)), 0.0, 0.42 * here);
    }
    if step == 1 {
        let fly = ramp(0.52, 0.84, t);
        let from = phone.0.add(v3(0.0, 0.7, 0.05));
        if fly < 1.0 {
            s.put(Prop::Print(PHOTO), throw(from, cloud, 0.15, fly), 0.2, 0.36 * pop(t, 0.42) * (1.0 - 0.7 * fly));
        }
        s.sparks(cloud.add(v3(0.0, 0.0, 0.3)), t, 0.84);
    }
    if step == 2 {
        // The scan, on the leaf itself: every spot is found.
        let pass = part(t, 0.12, 0.34);
        if pass > 0.0 && pass < 1.0 {
            let y = 1.56 - 0.92 * (0.5 - 0.5 * (pass * PI).cos());
            s.put(Prop::Scan, v3(0.36, y, 0.42), 0.0, 0.9);
        }
        let blade = tilt(droop + sway);
        for (i, (spot, r)) in models::spots().into_iter().enumerate() {
            let p =
                v3(blade[0] * spot.x + blade[3] * spot.y, blade[1] * spot.x + blade[4] * spot.y, spot.z).scale(size);
            let found = pop(t, 0.2 + (1.56 - (leaf.y + p.y)).max(0.0) * 0.28);
            s.put(
                Prop::Ring,
                leaf.add(p).add(v3(0.0, 0.0, 0.05)),
                0.0,
                r * size * 1.5 * found * (1.0 + 0.05 * (time * 5.0 + i as f32).sin()),
            );
        }
        for k in 0..6 {
            let fly = part(t, 0.4 + k as f32 * 0.03, 0.14);
            if fly > 0.0 && fly < 1.0 {
                s.put(Prop::Flash, throw(cloud, phone.0, 0.2, fly), 0.0, 0.02);
            }
        }
    }
}

const SUPERVISORS: [(Rgb, Option<Rgb>); 3] =
    [([232, 178, 48], None), ([224, 84, 104], Some([255, 214, 220])), ([48, 164, 178], None)];
const STUDENTS: [(Rgb, Option<Rgb>); 3] =
    [([92, 128, 236], None), ([240, 236, 250], Some([96, 214, 226])), ([255, 140, 84], None)];
/// For each group: its area, which is also its supervisor, and the place it gets.
const GROUPS: [(usize, usize); 6] = [(0, 0), (1, 0), (2, 0), (0, 1), (2, 1), (1, 1)];

fn thesis(s: &mut Scene, w: &Watch) {
    let Watch { step, t, time, .. } = *w;
    let views = [
        (v3(0.45, 1.9, 4.0), v3(0.36, 1.5, -0.6), 1.12),
        (v3(0.3, 1.8, 4.0), v3(0.4, 1.28, -0.4), 1.12),
        (v3(0.2, 2.0, 4.0), v3(0.42, 1.32, -0.3), 1.05),
        (v3(0.5, 1.95, 4.0), v3(0.42, 1.4, -0.4), 1.08),
        (v3(0.45, 1.85, 2.3), v3(0.62, 1.74, -1.4), 1.2),
        (v3(0.5, 1.6, 4.3), v3(0.5, 1.22, 0.0), 1.0),
    ];
    s.watch(&views, w);
    s.put(Prop::Hall, v3(0.0, 0.0, 0.0), 0.0, 1.0);
    s.put(Prop::Board, WALL, 0.0, 1.0);
    let at = |k: usize| {
        if step > k {
            1.0
        } else if step == k {
            t
        } else {
            0.0
        }
    };

    // The drum turns while there is something in it to draw.
    let drawing = at(1);
    let spin = time * 0.5 + 9.0 * ramp(0.05, 0.85, drawing) + 0.4 * at(0);
    // Once everyone has a supervisor it makes room.
    let away = ramp(0.0, 0.2, at(2));
    let stand = v3(DRUM.x - 0.8 * away, 0.0, DRUM.z - 0.5 * away);
    let left = 1.0 - away;
    s.put(Prop::Posts, stand, 0.0, left);
    s.turned(Prop::Drum, turn(0.0, spin, 1.0), stand.add(v3(0.0, DRUM.y * left, 0.0)), 0.3 * left, NONE);
    for (i, (area, place)) in GROUPS.into_iter().enumerate() {
        let k = i as f32;
        // From its row on the screen into the drum, and from there to a supervisor.
        let row = WALL.add(v3(-0.62, 0.17 - k * 0.112, 0.08));
        let (s1, c1) = (spin * 1.3 + k * TAU / 6.0).sin_cos();
        let inside = DRUM.add(v3(0.13 * (k * 1.7).sin(), 0.15 * s1, 0.15 * c1));
        let enters = ramp(0.0, 1.0, part(t, 0.2 + k * 0.1, 0.22));
        let leaves = ramp(0.0, 1.0, part(drawing, 0.16 + k * 0.1, 0.2));
        let home = props::slot(area, place);
        let (p, size) = if step == 0 {
            (throw(row, inside, 0.25, enters), 0.062 * pop(t, 0.17 + k * 0.1).min(1.2))
        } else {
            (throw(inside, home, 0.22, leaves), 0.062)
        };
        s.dyed(Prop::Ball, p, 0.0, size, AREAS[area]);
        if step == 1 {
            s.sparks(home, t, 0.36 + k * 0.1);
        }
    }

    // Three supervisors. In the review one of them goes to the screen.
    let reviews = ramp(0.0, 0.2, at(4)) * (1.0 - ramp(0.0, 0.2, at(5)));
    for (i, x) in SEATS.into_iter().enumerate() {
        let (shirt, scarf) = SUPERVISORS[i];
        let seat = v3(x, 0.0, -0.86);
        let away = i == 0 && step >= 4 && reviews > 0.02;
        let last =
            GROUPS.iter().enumerate().filter(|(_, g)| g.0 == i).map(|(k, _)| 0.36 + k as f32 * 0.1).fold(0.0, f32::max);
        let happy = if step == 1 { pop(t, last).min(1.0) * (1.0 - ramp(0.9, 1.0, t)) } else { 0.0 };
        let cheers = if step == 5 { pop(t, 0.5).clamp(0.0, 1.0) } else { 0.0 };
        let glad = happy.max(cheers);
        let clap = 0.04 + 0.05 * (time * 12.0 + i as f32).sin().abs();
        let hands = [1.0f32, -1.0].map(|side| {
            let table = v3(x + side * 0.13, props::DESK.y + 0.06, -0.5);
            (mix(table, v3(x + side * clap, 0.95, -0.46), glad), 0.97)
        });
        let ball = GROUPS.iter().position(|g| g.0 == i).map_or(0.0, |k| part(drawing, 0.16 + k as f32 * 0.1, 0.2));
        let eyes = match step {
            0 => v3(0.4, 1.5, 2.0),
            1 => mix(DRUM, props::slot(i, 0), ball),
            2 => v3(0.5, 1.4, 0.9),
            _ => v3(0.5, 1.5, 1.2),
        };
        if away {
            // The right hand writes on the page, mark after mark.
            let page = |x: f32, y: f32| WALL.add(v3(-0.75 + x / 1020.0 * 1.5, 0.47 - y / 640.0 * 0.94, 0.08));
            let marks = [
                (0.1, page(70.0, 330.0)),
                (0.2, page(64.0, 302.0)),
                (0.3, page(312.0, 302.0)),
                (0.36, page(300.0, 360.0)),
                (0.42, page(302.0, 482.0)),
                (0.48, page(66.0, 548.0)),
                (0.56, page(300.0, 541.0)),
                (0.66, page(420.0, 560.0)),
            ];
            let mut pen = marks[0].1;
            for w in marks.windows(2) {
                pen = mix(pen, w[1].1, ramp(w[0].0, w[1].0, at(4)));
            }
            let spot = v3(-0.16, 0.0, -1.12);
            let writes = ramp(0.06, 0.16, at(4)) * (1.0 - ramp(0.68, 0.8, at(4)));
            let who = Guest {
                at: mix(seat, spot, reviews),
                facing: towards(spot, v3(0.42, 0.0, -1.5)),
                sits: false,
                veiled: false,
                lean: 0.1 * writes,
                walks: (reviews * 0.5, 4.0 * reviews * (1.0 - reviews)),
                hands: [(spot.add(v3(0.1, 0.9, -0.25)), 0.6), (pen, writes)],
                eyes: pen,
            };
            s.person(&who, shirt, NONE, time);
        } else {
            let who = Guest {
                at: seat,
                facing: PI,
                sits: true,
                veiled: scarf.is_some(),
                lean: 0.02,
                walks: (0.0, 0.0),
                hands,
                eyes,
            };
            s.person(&who, shirt, scarf.unwrap_or(NONE), time);
        }
    }

    // The students: they come to the meeting, hand in, and celebrate.
    if step >= 2 && step != 4 {
        let come = if step == 2 { ramp(0.0, 0.3, t) } else { 1.0 };
        let cheer = if step == 5 { pop(t, 0.48).clamp(0.0, 1.0) } else { 0.0 };
        for i in 0..3 {
            let (shirt, scarf) = STUDENTS[i];
            let x = match step {
                2 => [-0.2, 1.02, 1.5][i],
                3 => [-0.62, -0.1, 1.42][i],
                _ => [-0.38, 1.38, 1.0][i],
            };
            if step == 5 && i == 2 {
                continue;
            }
            let spot = v3(x + 1.9 * (1.0 - come), 0.0, if step == 5 { 0.25 } else { 0.62 });
            let facing = match step {
                2 => PI / 2.0 * (1.0 - come),
                3 => 0.35 * (x - 0.4),
                _ => PI + 0.5 * (x - 0.5),
            };
            let turned = turn(facing, 0.0, 1.0);
            let place =
                |x: f32, y: f32, z: f32| spot.add(v3(turned[0] * x + turned[6] * z, y, turned[2] * x + turned[8] * z));
            // "Here!" when the name is called.
            let called = pop(t, 0.3 + i as f32 * 0.14).clamp(0.0, 1.0) * (1.0 - ramp(0.5, 0.6, t - i as f32 * 0.14));
            let brings = if step == 3 && i == 1 { ramp(0.04, 0.2, t) * (1.0 - ramp(0.5, 0.66, t)) } else { 0.0 };
            let hands = [-1.0f32, 1.0].map(|side| {
                let down = place(side * 0.21, 0.76, -0.04);
                let paper = place(side * 0.17, 1.74, -0.14);
                let up = place(side * 0.24, 1.72 + 0.05 * (time * 9.0 + side + i as f32).sin(), -0.12);
                let raised = if step == 2 && side > 0.0 { called } else { cheer };
                (mix(mix(down, paper, brings), up, raised), 0.94 * brings.max(raised))
            });
            let who = Guest {
                at: spot,
                facing,
                sits: false,
                veiled: scarf.is_some(),
                lean: 0.02,
                walks: (come * 1.9, 4.0 * come * (1.0 - come)),
                hands,
                eyes: if step == 5 { v3(0.5, 1.4, 1.2) } else { WALL },
            };
            s.person(&who, shirt, scarf.unwrap_or(NONE), time);
        }
    }

    // The report: from their hands to the screen, and back as a finished one.
    if step == 3 {
        let up = ramp(0.26, 0.5, t);
        let hand = v3(-0.1, 1.95, 0.5);
        let slot = WALL.add(v3(-0.55, 0.05, 0.1));
        let size = 0.46 * pop(t, 0.04).min(1.1) * (1.0 - 0.45 * up);
        if up < 1.0 {
            s.put(Prop::Print(REPORT), throw(hand, slot, 0.2, up), 0.0, size);
        }
        s.sparks(slot, t, 0.5);
    }
    if step == 5 {
        let out = ramp(0.04, 0.3, t);
        let from = Hold(WALL.add(v3(-0.4, -0.1, 0.1)), 0.0, 0.3);
        let page = from.to(Hold(v3(0.5, 1.2, 0.95), -0.06, 0.92), out);
        s.hold(Prop::Print(REPORT), page, time);
        // The stamp comes down, leaves its mark and goes.
        let near = ramp(0.28, 0.46, t) * (1.0 - ramp(0.5, 0.64, t));
        let seal = page.0.add(v3(0.0, -0.06, 0.02 + 0.75 * (1.0 - near)));
        if t > 0.26 && t < 0.68 {
            s.turned(Prop::Stamp, times(turn(0.0, FRAC_PI_2, 1.0), turn(-0.2, 0.0, 1.0)), seal, 1.0, NONE);
        }
        for (i, x) in [-0.5f32, 0.0, 0.5].into_iter().enumerate() {
            s.sparks(page.0.add(v3(x, 0.45, 0.1)), t, 0.47 + i as f32 * 0.05);
        }
    }
}

/// What a price depends on: the customer, the medicine, the company, the tier.
const SIDES: [Rgb; 4] = [[255, 107, 74], [255, 192, 46], [47, 158, 120], [90, 108, 240]];
/// The seller and those who buy: shirt, scarf.
const SELLER: (Rgb, Rgb) = ([40, 140, 128], [255, 226, 150]);
const BUYERS: [Rgb; 3] = [[92, 108, 240], [255, 176, 60], [226, 84, 120]];

fn market(s: &mut Scene, w: &Watch) {
    let Watch { step, t, time, .. } = *w;
    let views = [
        (v3(0.4, 1.75, 4.1), v3(0.5, 1.5, -0.6), 1.05),
        (v3(0.5, 1.75, 4.0), v3(0.52, 1.5, -0.6), 1.08),
        (v3(0.3, 1.7, 3.9), v3(0.55, 1.42, -0.4), 1.05),
        (v3(0.6, 1.9, 4.3), v3(0.5, 1.45, -0.4), 1.0),
        (v3(0.45, 1.75, 3.9), v3(0.55, 1.42, -0.4), 1.08),
    ];
    s.watch(&views, w);
    s.put(Prop::Market, v3(0.0, 0.0, 0.0), 0.0, 1.0);
    s.put(Prop::Board, WALL, 0.0, 1.0);
    let plain = |size: f32| turn(0.0, 0.0, size);
    let counter = |x: f32| v3(x, STALL.y, -0.24);

    // The seller stands behind the counter.
    let glad = match step {
        3 => pop(t, 0.8).clamp(0.0, 1.0),
        4 => pop(t, 0.36).clamp(0.0, 1.0) * (1.0 - ramp(0.5, 0.6, t)),
        _ => 0.0,
    };
    let at = v3(-0.16, 0.0, -0.88);
    let hands = [1.0f32, -1.0].map(|side| {
        let clap = 0.04 + 0.05 * (time * 12.0).sin().abs();
        let rest = v3(at.x + side * 0.17, STALL.y + 0.05, -0.55);
        (mix(rest, v3(at.x + side * clap, 1.24, -0.54), glad), 0.97)
    });
    let who = Guest {
        at,
        facing: PI,
        sits: false,
        veiled: true,
        lean: 0.05,
        walks: (0.0, 0.0),
        hands,
        eyes: match step {
            0 => v3(0.4, 1.4, 0.3),
            2 => counter(0.5),
            _ => v3(0.5, 1.4, 1.6),
        },
    };
    s.person(&who, SELLER.0, SELLER.1, time);

    // The buyers come to both ends of the counter; for the bids there are three.
    let last = counter(0.5).add(v3(0.0, 0.1, 0.0));
    let wins = ramp(0.0, 1.0, part(t, 0.62, 0.16));
    let spots = [v3(-0.74, 0.0, 0.16), v3(1.7, 0.0, 0.14), v3(1.12, 0.0, 0.5)];
    let paper = |i: usize| spots[i].add(v3([0.2, -0.2, 0.05][i], 1.2, [-0.1, -0.1, -0.24][i]));
    for i in 0..3 {
        if i == 2 && step != 3 {
            continue;
        }
        let come = if i == 2 { ramp(0.0, 0.2, t) } else { 1.0 };
        let spot = spots[i].add(v3(1.4 * (1.0 - come), 0.0, 0.0));
        let facing = if come < 1.0 { FRAC_PI_2 } else { towards(spot, v3(0.5, 0.0, -0.9)) };
        let ahead = |x: f32, y: f32, z: f32| spot.add(apply(facing, v3(x, y, z)));
        let hands = [-1.0f32, 1.0].map(|side| match step {
            // Both reach for the last box. One of them takes it home.
            2 if (i == 0) == (side > 0.0) => {
                let reach = ramp(0.04, 0.2, t);
                let grab = last.add(v3([-0.1, 0.12][i], 0.02, 0.05));
                let home = ahead(0.0, 1.05, -0.32);
                let back = if i == 0 { wins } else { ramp(0.36, 0.5, t) };
                (mix(ahead(side * 0.21, 0.8, -0.06), mix(grab, home, back), reach), 0.96 * reach)
            }
            3 => {
                let writes = ramp(0.1, 0.24, t) * (1.0 - ramp(0.8, 0.95, t));
                (paper(i).add(v3(side * 0.07, -0.08, 0.02)), 0.96 * writes * come)
            }
            4 if i == 0 && side > 0.0 => {
                let gives = ramp(0.02, 0.14, t) * (1.0 - ramp(0.26, 0.4, t));
                (counter(-0.2).add(v3(0.0, 0.3, 0.05)), 0.96 * gives)
            }
            _ => (ahead(side * 0.21, 0.8, -0.06), 0.0),
        });
        let who = Guest {
            at: spot,
            facing,
            sits: false,
            veiled: false,
            lean: 0.03,
            walks: (come * 1.4, 4.0 * come * (1.0 - come)),
            hands,
            eyes: match step {
                2 => last,
                3 => paper(i),
                _ => WALL,
            },
        };
        s.person(&who, BUYERS[i], NONE, time);
    }

    match step {
        0 => {
            // Four things go into the price, and the same price comes out in
            // three places.
            let heart = v3(0.42, 1.38, 0.25);
            for (k, tint) in SIDES.into_iter().enumerate() {
                let from = 0.1 + k as f32 * 0.1;
                let goes = ramp(0.0, 1.0, part(t, from + 0.06, 0.16));
                let start = v3(-0.3 + k as f32 * 0.5, 2.28, 0.3);
                if goes < 1.0 {
                    let size = 0.15 * pop(t, 0.02 + k as f32 * 0.03).min(1.15) * (1.0 - 0.4 * goes);
                    let m = turn(time * 0.8 + k as f32, 0.4, size);
                    s.float(Prop::Cube, m, throw(start, heart, 0.1, goes), tint, false);
                }
            }
            let grown = [0.2f32, 0.3, 0.4, 0.5].iter().map(|f| ramp(*f, f + 0.12, t)).sum::<f32>() / 4.0;
            let splits = ramp(0.0, 1.0, part(t, 0.6, 0.18));
            if splits < 1.0 {
                let m = turn(time * 1.6, 0.5, 0.2 * grown * (1.0 - splits));
                s.float(Prop::Cube, m, heart, [255, 246, 214], true);
            }
            if splits > 0.0 {
                for to in [counter(-0.2), counter(0.62), counter(1.3)] {
                    let p = throw(heart, to.add(v3(0.0, 0.17, 0.12)), 0.3, splits);
                    s.turned(Prop::Coin, turn(0.0, FRAC_PI_2, 1.0), p, 2.0 * splits, NONE);
                    s.sparks(p, t, 0.78);
                }
            }
            s.sparks(heart, t, 0.58);
        }
        1 => {
            // Boxes from both shelves line up; the one that was meant stays.
            for k in 0..5 {
                let side = if k % 2 == 0 { -0.95 } else { 2.35 };
                let start = v3(side, 1.3 + 0.12 * k as f32, -1.2);
                let line = v3(-0.12 + k as f32 * 0.31, 1.32 + 0.02 * (time * 1.5 + k as f32).sin(), 0.25);
                let out = ramp(0.0, 1.0, part(t, 0.06 + k as f32 * 0.04, 0.2));
                let found = k == 2;
                let leaves = if found { 0.0 } else { ramp(0.48, 0.62, t) };
                let lands = if found { ramp(0.7, 0.88, t) } else { 0.0 };
                let grows = if found { 1.0 + 0.7 * ramp(0.48, 0.6, t) * (1.0 - lands) } else { 1.0 };
                let p = throw(mix(start, line, out), counter(0.5).add(v3(0.0, 0.12, 0.05)), 0.1, lands);
                let size = 1.25 * out * grows * (1.0 - leaves);
                let tint = [SKY, CORAL, [70, 200, 130], AMBER, SKY][k];
                s.dyed(Prop::Packet, p.add(v3(0.0, 0.0, -0.5 * leaves)), 0.0, size, tint);
                if found {
                    s.sparks(line, t, 0.5);
                }
            }
        }
        2 => {
            // The last box, and the lock that holds it for one of them.
            let home = spots[0].add(v3(0.24, 1.08, -0.2));
            let p = mix(last, home, wins);
            s.dyed(Prop::Packet, p, 0.0, 1.25, [70, 200, 130]);
            let lock = pop(t, 0.34) * (1.0 - ramp(0.8, 0.9, t));
            if lock > 0.0 {
                let at = last.add(v3(0.0, 0.42, 0.05));
                let gold = [255, 196, 50];
                let shut = ramp(0.36, 0.44, t);
                let up = 0.1 + 0.07 * (1.0 - shut);
                let mut bar = |x: f32, y: f32, w: f32, h: f32| {
                    let m = [w * lock, 0.0, 0.0, 0.0, h * lock, 0.0, 0.0, 0.0, 0.04 * lock];
                    s.float(Prop::Cube, m, at.add(v3(x, y, 0.0).scale(lock)), [96, 100, 130], false);
                };
                bar(-0.07, up, 0.035, 0.16);
                bar(0.07, up, 0.035, 0.16);
                bar(0.0, up + 0.08, 0.175, 0.035);
                s.float(
                    Prop::Cube,
                    [0.24 * lock, 0.0, 0.0, 0.0, 0.18 * lock, 0.0, 0.0, 0.0, 0.08 * lock],
                    at,
                    gold,
                    false,
                );
                s.float(Prop::Orb, plain(0.03 * lock), at.add(v3(0.0, 0.0, 0.04)), [60, 40, 20], false);
            }
            s.put(Prop::Good, spots[0].add(v3(0.0, 2.0, 0.0)), 0.0, 0.07 * pop(t, 0.7));
            s.put(Prop::Bad, spots[1].add(v3(0.0, 2.0, 0.0)), 0.0, 0.07 * pop(t, 0.78));
        }
        3 => {
            // Sealed bids fly over the counter to the seller's screen.
            for (i, tint) in BUYERS.into_iter().enumerate() {
                let row = [0usize, 1, 2][i] as f32;
                let up = ramp(0.0, 1.0, part(t, 0.24 + row * 0.12, 0.18));
                let slot = WALL.add(v3(-0.5, 0.21 - row * 0.17, 0.1));
                let size = 0.36 * pop(t, 0.12 + i as f32 * 0.03).min(1.1) * (1.0 - 0.6 * up);
                if up < 1.0 {
                    let m = [size, 0.0, 0.0, 0.0, size * 0.66, 0.0, 0.0, 0.0, size * 0.1];
                    let p = throw(paper(i), slot, 0.3, up);
                    s.float(Prop::Cube, m, p, [255, 250, 240], false);
                    s.float(
                        Prop::Orb,
                        [size * 0.13, 0.0, 0.0, 0.0, size * 0.13, 0.0, 0.0, 0.0, size * 0.06],
                        p.add(v3(0.0, 0.0, size * 0.06)),
                        tint,
                        false,
                    );
                }
                s.sparks(slot, t, 0.42 + row * 0.12);
            }
        }
        _ => {
            // The same payment is reported three times. The first one counts.
            let tray = counter(0.55).add(v3(0.0, 0.04, 0.0));
            for k in 0..3 {
                let from = [0.1f32, 0.36, 0.56][k];
                let fly = ramp(0.0, 1.0, part(t, from, 0.16));
                let start = if k == 0 { counter(-0.2).add(v3(0.0, 0.32, 0.05)) } else { v3(1.9, 2.3, 0.3) };
                if fly <= 0.0 {
                    continue;
                }
                if k == 0 {
                    s.turned(
                        Prop::Coin,
                        turn(0.0, FRAC_PI_2 * (1.0 - ramp(0.7, 1.0, fly)), 1.0),
                        throw(start, tray, 0.35, fly),
                        2.4,
                        NONE,
                    );
                    s.sparks(tray.add(v3(0.0, 0.1, 0.1)), t, 0.26);
                } else {
                    // It meets the shield, and falls away.
                    let edge = tray.add(v3(0.32, 0.42, 0.1));
                    let falls = ramp(0.0, 1.0, part(t, from + 0.16, 0.14));
                    let p = throw(start, edge, 0.1, fly).add(v3(0.7 * falls, -0.5 * falls * falls, 0.3 * falls));
                    s.turned(Prop::Coin, turn(time * 3.0, FRAC_PI_2, 1.0), p, 2.0 * (1.0 - falls), [200, 200, 200]);
                    s.sparks(edge, t, from + 0.15);
                }
            }
            let shield = pop(t, 0.3);
            s.float(Prop::Arc, plain(0.4 * shield), tray.add(v3(0.0, 0.05, 0.1)), [90, 255, 170], true);
        }
    }
}

const BLUE_INK: Rgb = [44, 52, 170];
const PINK_INK: Rgb = [226, 24, 104];
/// The two readers: shirt, scarf, and the colour of what they say.
const FANS: [(Rgb, Option<Rgb>); 2] = [([255, 176, 60], Some([255, 236, 214])), ([60, 150, 220], None)];

fn blog(s: &mut Scene, w: &Watch) {
    let Watch { step, t, time, .. } = *w;
    let views = [
        (v3(0.1, 1.75, 3.9), v3(0.3, 1.42, -0.5), 1.05),
        (v3(0.5, 1.75, 3.9), v3(0.45, 1.4, -0.5), 1.05),
        (v3(0.7, 1.7, 3.6), v3(0.62, 1.48, -0.6), 1.1),
        (v3(0.8, 1.6, 3.7), v3(0.62, 1.42, -0.5), 1.1),
        (v3(0.4, 1.8, 4.1), v3(0.45, 1.42, -0.5), 1.0),
    ];
    s.watch(&views, w);
    s.put(Prop::Study, v3(0.0, 0.0, 0.0), 0.0, 1.0);
    s.put(Prop::Board, WALL, 0.0, 1.0);
    let spin = |yaw: f32, size: f32| turn(yaw, 0.0, size);
    let cheer = if step == 4 { pop(t, 0.46).clamp(0.0, 1.0) } else { 0.0 };

    // He writes, and later sees what becomes of it.
    let types = if step == 0 { ramp(0.02, 0.1, t) * (1.0 - ramp(0.7, 0.8, t)) } else { 0.0 };
    let glad = match step {
        0 => pop(t, 0.8).clamp(0.0, 1.0),
        2 => pop(t, 0.5).clamp(0.0, 1.0),
        _ => cheer,
    };
    let keys = v3(WRITER.x, 0.83, -0.44);
    let hands = [1.0f32, -1.0].map(|side| {
        let tap = 0.025 * (time * 13.0 + side * 1.6).sin().max(0.0) * types;
        let clap = 0.04 + 0.05 * (time * 12.0).sin().abs();
        let rest = keys.add(v3(side * 0.1, tap, 0.0));
        (mix(rest, v3(WRITER.x + side * clap, 1.0, -0.46), glad), 0.97)
    });
    let who = Guest {
        at: WRITER,
        facing: PI,
        sits: true,
        veiled: false,
        lean: 0.04,
        walks: (0.0, 0.0),
        hands,
        eyes: if types > 0.5 { keys } else { v3(0.7, 1.35, 1.2) },
    };
    s.he(&who, time);

    // Two readers with their phones.
    let phones = READERS.map(|seat| seat.add(v3(0.0, 1.02, 0.34)));
    // Whose turn it is to say something.
    let turns = [(0usize, 0.16f32), (1, 0.34), (0, 0.52), (1, 0.66)];
    for (i, seat) in READERS.into_iter().enumerate() {
        let (shirt, scarf) = FANS[i];
        let taps = if step == 2 { (t * 10.0 + i as f32 * 0.5).fract() } else { 1.0 };
        let clap = 0.04 + 0.05 * (time * 12.0 + i as f32).sin().abs();
        let hands = [1.0f32, -1.0].map(|side| {
            let holds = phones[i].add(v3(side * 0.06, -0.06, -0.01));
            let holds = if side < 0.0 { holds.add(v3(0.0, 0.05 * (1.0 - taps).powi(2), 0.03)) } else { holds };
            (mix(holds, v3(seat.x + side * clap, 1.08, -0.42), cheer), 0.97)
        });
        let other = READERS[1 - i].add(v3(0.0, 1.3, 0.1));
        let who = Guest {
            at: seat,
            facing: PI,
            sits: true,
            veiled: scarf.is_some(),
            lean: 0.02,
            walks: (0.0, 0.0),
            hands,
            eyes: match step {
                3 if t > 0.16 => mix(phones[i], other, 0.6),
                4 if t > 0.4 => v3(0.6, 1.5, 2.0),
                0 => v3(-0.2, 1.2, 1.2),
                _ => phones[i],
            },
        };
        s.person(&who, shirt, scarf.unwrap_or(NONE), time);
        s.put(Prop::Phone, phones[i].add(v3(0.0, -0.28 * cheer, 0.0)), PI, 0.2);
    }

    match step {
        0 => {
            // Ink runs from the keyboard to the page, drop after drop.
            for k in 0..16 {
                let fly = part(t, 0.1 + k as f32 * 0.034, 0.16);
                if fly > 0.0 && fly < 1.0 {
                    let row = WALL.add(v3(-0.6 + (k % 5) as f32 * 0.16, 0.2 - (k / 5) as f32 * 0.16, 0.08));
                    let p = throw(keys.add(v3(0.0, 0.1, 0.05)), row, 0.35, ramp(0.0, 1.0, fly));
                    let tint = if k % 4 == 3 { PINK_INK } else { BLUE_INK };
                    s.float(Prop::Orb, spin(0.0, 0.035 * (1.0 - 0.4 * fly)), p, tint, false);
                }
            }
            for x in [0.35f32, 0.6] {
                s.sparks(WALL.add(v3(x, -0.35, 0.12)), t, 0.78);
            }
        }
        1 => {
            // The posts hang in the air. Those that don't match leave.
            for i in 0..3 {
                let k = i as f32;
                let goes = if i == 0 { 0.0 } else { ramp(0.3, 0.46, t) };
                let lands = if i == 0 { ramp(0.62, 0.86, t) } else { 0.0 };
                let hang = v3(-0.12 + k * 0.5, 0.74 + 0.02 * (time * 1.4 + k).sin(), 0.35);
                let middle = mix(hang, v3(0.38, 0.86, 0.6), if i == 0 { ramp(0.32, 0.48, t) } else { 0.0 });
                let p = throw(middle, phones[0].add(v3(0.0, 0.05, 0.06)), 0.1, lands).add(v3(0.0, -0.5 * goes, 0.0));
                let size = 0.4 * pop(t, 0.06 + k * 0.05).min(1.1) * (1.0 - goes) * (1.0 - 0.8 * lands);
                if lands < 1.0 {
                    s.put(Prop::Print(INVOICE + i), p, 0.1 - 0.1 * k, size);
                }
            }
            for (i, phone) in phones.iter().enumerate() {
                s.sparks(phone.add(v3(0.0, 0.1, 0.08)), t, 0.8 + i as f32 * 0.04);
            }
        }
        2 => {
            // A heart for every like, from the phones up to the button.
            let button = WALL.add(v3(0.46, -0.33, 0.12));
            for k in 0..6 {
                let from = 0.08 + k as f32 * 0.1;
                let fly = part(t, from, 0.2);
                if fly > 0.0 && fly < 1.0 {
                    let start = phones[k % 2].add(v3(0.0, 0.1, 0.1));
                    let sway = v3(0.09 * (fly * 7.0 + k as f32).sin(), 0.0, 0.0).scale(1.0 - fly);
                    let p = throw(start, button, 0.3, ramp(0.0, 1.0, fly)).add(sway);
                    let size = 0.24 * pop(t, from).min(1.1) * (1.0 - 0.45 * fly);
                    s.float(Prop::Heart, spin(0.3 * (time * 3.0 + k as f32).sin(), size), p, PINK_INK, false);
                }
            }
            // The one that stays beats.
            let beat = 1.0 + 0.07 * (time * 6.0).sin().max(0.0);
            let big = 0.52 * pop(t, 0.4).min(1.15) * beat;
            s.float(Prop::Heart, spin(-0.15, big), v3(-0.42, 1.78, -0.7), PINK_INK, false);
        }
        3 => {
            for (k, (who, from)) in turns.into_iter().enumerate() {
                let gone = ramp(0.0, 0.08, t - from - 0.34);
                let up = 0.1 * ramp(0.0, 0.3, t - from);
                let p = READERS[who].add(v3([-0.36, 0.42][who], 1.52 + up, 0.25));
                let yaw = if who == 0 { 0.12 } else { -0.12 };
                let size = 0.4 * pop(t, from).min(1.1) * (1.0 - gone);
                s.float(Prop::Bubble, spin(yaw, size), p, [PINK_INK, BLUE_INK][k % 2], false);
            }
            // A picture goes from phone to phone.
            let sent = ramp(0.0, 1.0, part(t, 0.7, 0.2));
            if sent > 0.0 && sent < 1.0 {
                let (a, b) = (phones[0].add(v3(0.0, 0.1, 0.1)), phones[1].add(v3(0.0, 0.1, 0.1)));
                s.put(Prop::Print(INVOICE + 1), throw(a, b, 0.28, sent), 0.0, 0.26 * (sent * PI).sin().max(0.2));
            }
            s.sparks(phones[1].add(v3(0.0, 0.1, 0.1)), t, 0.88);
        }
        _ => {
            // Blue, white and red wipe over the screen, and it speaks French.
            for (k, tint) in [[30, 60, 180], [250, 250, 255], [226, 34, 60]].into_iter().enumerate() {
                let pass = part(t, 0.24 + k as f32 * 0.035, 0.3);
                if pass > 0.0 && pass < 1.0 {
                    let x = -0.95 + 1.9 * (0.5 - 0.5 * (pass * PI).cos());
                    let m = [0.2, 0.0, 0.0, 0.0, 1.12 * (pass * PI).sin().sqrt(), 0.0, 0.0, 0.0, 0.03];
                    s.float(Prop::Cube, m, WALL.add(v3(x, 0.0, 0.1 + k as f32 * 0.01)), tint, false);
                }
            }
            for i in 0..5 {
                s.sparks(WALL.add(v3(-0.7 + i as f32 * 0.35, 0.5, 0.15)), t, 0.46 + i as f32 * 0.04);
            }
        }
    }
}

fn pharmacy(s: &mut Scene, w: &Watch) {
    let Watch { step, t, time, tall, .. } = *w;
    let views = [
        (v3(0.35, 1.65, 4.0), v3(0.4, 1.3, -0.2), 1.0),
        (v3(0.5, 1.6, 4.0), v3(0.42, 1.3, 0.0), 1.0),
        (v3(0.8, 1.7, 4.2), v3(0.5, 1.22, 0.0), 1.0),
        (v3(0.7, 1.55, 3.7), v3(0.45, 1.15, 0.0), 1.0),
        (v3(0.3, 1.7, 4.4), v3(0.45, 1.42, 0.0), 1.0),
    ];
    s.watch(&views, w);
    s.put(Prop::Shop, v3(0.0, 0.0, 0.0), 0.0, 1.0);
    let at = |k: usize| {
        if step > k {
            1.0
        } else if step == k {
            t
        } else {
            0.0
        }
    };

    // The phone: from the pharmacist's hand to the front.
    let mine = v3(0.24, 0.0, -0.66);
    let hand = v3(0.24, 1.2, -0.28);
    let x = if tall { -0.1 } else { -0.3 };
    let front = Hold(v3(x, if tall { 1.42 } else { 1.24 }, 0.95), 0.16, 1.06);
    let phone = Hold(hand, PI, 0.2).to(front, ramp(0.08, 0.3, at(0)));
    s.hold(Prop::Phone, phone, time);

    // Empty places on the shelves. All but one are filled when the goods come.
    let door = v3(0.96, COUNTER + 0.24, -0.02);
    for (i, (gap, supplier)) in GAPS.into_iter().enumerate() {
        let k = [1, 2, 0, 3, 4][i];
        let comes = ramp(0.0, 1.0, part(at(2), 0.42 + k as f32 * 0.08, 0.18));
        let short = i == 4;
        let filled = comes >= 1.0;
        if filled || comes > 0.0 {
            let p = throw(door, gap.add(v3(0.0, 0.0, 0.0)), 0.35, comes);
            s.dyed(Prop::Packet, p, 0.0, if short { 0.62 } else { 0.95 }, SUPPLIERS[supplier]);
        }
        let blink = 0.82 + 0.18 * (time * 4.0 + i as f32).sin();
        if !filled || short {
            s.put(Prop::Gap, gap.add(v3(0.0, 0.0, 0.08)), 0.0, blink * pop(at(0), 0.04 + i as f32 * 0.05));
        }
    }

    // One invoice for each supplier. They leave together, or not at all.
    if step == 1 {
        for i in 0..3 {
            let out = ramp(0.0, 1.0, part(t, 0.22 + i as f32 * 0.12, 0.2));
            let there = if tall { v3(0.38 + i as f32 * 0.38, 1.9, 0.4) } else { v3(0.5 + i as f32 * 0.46, 1.92, 0.42) };
            let gone = ramp(0.84, 1.0, t);
            let p = throw(phone.0.add(v3(0.0, 0.0, 0.05)), there, 0.12, out);
            let p = p.add(v3(1.3, 0.75, -0.6).scale(gone * gone));
            if out > 0.0 {
                s.put(Prop::Print(INVOICE + i), p, -0.08, if tall { 0.48 } else { 0.56 } * out * (1.0 - gone));
            }
        }
    }

    // The man who brings the goods, and who is paid for them later.
    let arrives = ramp(0.0, 0.26, at(2));
    let leaves = ramp(0.0, 0.3, at(4));
    if (step == 2 || step == 3 || step == 4) && leaves < 1.0 {
        let way = arrives * (1.0 - leaves);
        let spot = v3(1.24 + 1.7 * (1.0 - way), 0.0, 0.42);
        let gives = ramp(0.24, 0.36, at(2));
        let facing =
            if leaves > 0.0 { -FRAC_PI_2 } else { FRAC_PI_2 * (1.0 - ramp(0.8, 1.0, arrives)) + 0.35 * arrives };
        let carton = mix(spot.add(v3(-0.32, 1.0, 0.0)), door.sub(v3(0.0, 0.24, 0.0)), gives);
        s.put(Prop::Carton, carton, 0.0, if step == 2 { 1.0 } else { 1.0 - ramp(0.0, 0.14, at(3)) });
        // He holds the box, then waits; then he holds out a hand.
        let takes = if step == 3 { ramp(0.3, 0.42, t) * (1.0 - ramp(0.86, 0.98, t)) } else { 0.0 };
        let ahead = apply(facing, v3(0.0, 0.0, -1.0));
        let right = apply(facing, v3(1.0, 0.0, 0.0));
        let hands = [-1.0f32, 1.0].map(|side| {
            let rest = spot.add(right.scale(side * 0.21)).add(ahead.scale(0.04)).add(v3(0.0, 0.76, 0.0));
            let hold = carton.add(right.scale(side * 0.2)).add(v3(0.0, 0.1, 0.0));
            let palm = v3(0.98, COUNTER + 0.16, 0.2);
            let busy = if step == 2 { 1.0 - ramp(0.36, 0.48, t) } else { 0.0 };
            let takes = if side < 0.0 { takes } else { 0.0 };
            (mix(mix(rest, hold, busy), palm, takes), 0.95 * busy.max(takes))
        });
        let walks = if leaves > 0.0 { leaves } else { arrives };
        let who = Guest {
            at: spot,
            facing,
            sits: false,
            veiled: false,
            lean: 0.04,
            walks: (walks * 1.7, 4.0 * walks * (1.0 - walks)),
            hands,
            eyes: if step == 3 { v3(0.8, COUNTER, 0.1) } else { mine.add(v3(0.0, 1.5, 0.0)).add(ahead.scale(0.2)) },
        };
        s.person(&who, [70, 128, 214], NONE, time);
    }

    // Money: a payment, one too many by mistake, and its correction.
    if step == 3 {
        let (till, rep) = (v3(0.55, COUNTER, 0.02), v3(0.92, COUNTER, 0.06));
        for k in 0..12 {
            let (row, first) = (k / 4, 0.44 + (k % 4) as f32 * 0.015);
            let paid = ramp(
                0.0,
                1.0,
                part(
                    t,
                    if row == 0 {
                        first
                    } else if row == 1 {
                        first + 0.16
                    } else {
                        9.0
                    },
                    0.12,
                ),
            );
            let back = if row == 1 { ramp(0.0, 1.0, part(t, 0.78 + (k % 4) as f32 * 0.015, 0.12)) } else { 0.0 };
            let far = paid * (1.0 - back);
            let pile = |base: Vec3, n: usize| base.add(v3((n / 6) as f32 * 0.17, (n % 6) as f32 * 0.022, 0.0));
            let p = throw(pile(till, k), pile(rep, k), 0.28, far);
            s.put(Prop::Coin, p, k as f32, 1.0 * pop(t, 0.1 + k as f32 * 0.02));
        }
    }

    // The connection.
    let router = v3(1.2, COUNTER, -0.2);
    let cut = step == 4 && t < 0.54;
    let lights = if cut { 1.0 - 0.38 * ramp(0.04, 0.14, t) } else { 0.62 + 0.38 * ramp(0.54, 0.62, at(4)) };
    s.light = if step == 4 { lights } else { 1.0 };
    if step == 4 {
        s.put(Prop::Router, router, -0.2, pop(t, -0.05).max(0.4));
        let lamp = if cut && t > 0.06 { Prop::Bad } else { Prop::Good };
        for (i, x) in [-0.21f32, 0.21].into_iter().enumerate() {
            let beat = 1.0 + 0.2 * (time * 6.0 + i as f32).sin();
            s.put(lamp, router.add(v3(x, 0.42, -0.08)), 0.0, 0.03 * beat);
        }
        for i in 0..4 {
            s.put(lamp, router.add(v3(-0.12 + i as f32 * 0.08, 0.05, 0.13)), 0.0, 0.014);
        }
        let server = v3(if tall { 0.78 } else { 1.1 }, 2.2, -0.3);
        s.put(Prop::Cloud, server, 0.0, 0.24 * pop(t, 0.0));
        s.put(Prop::Print(LABEL), server.add(v3(0.0, -0.05, 0.22)), 0.0, 0.4 * pop(t, 0.0));
        // Entries wait above the phone; each one goes up once.
        for i in 0..3 {
            let k = i as f32;
            let wait = phone.0.add(v3(-0.18 + k * 0.19, 0.66, 0.0));
            let goes = ramp(0.0, 1.0, part(t, 0.58 + k * 0.08, 0.13));
            if goes < 1.0 {
                let float = v3(0.0, 0.015 * (time * 2.0 + k).sin(), 0.0);
                let p = throw(wait.add(float), server, 0.15, goes);
                s.dyed(
                    Prop::Packet,
                    p,
                    0.25 * (time + k).sin(),
                    1.1 * pop(t, 0.14 + k * 0.1) * (1.0 - 0.5 * goes),
                    AMBER,
                );
            }
            s.sparks(server.add(v3(0.0, 0.0, 0.25)), t, 0.71 + k * 0.08);
        }
    }

    // The pharmacist behind the counter.
    let points = if step == 0 { ramp(0.3, 0.42, t) * (1.0 - ramp(0.85, 0.95, t)) } else { 0.0 };
    let gap = GAPS[((t * 7.0) as usize) % 4].0;
    let reach = v3(0.62, 1.42 + 0.05 * (t * 40.0).sin(), -0.78);
    let pays = if step == 3 { ramp(0.36, 0.44, t) * (1.0 - ramp(0.92, 1.0, t)) } else { 0.0 };
    let glad = if step == 4 { pop(t, 0.8).clamp(0.0, 1.0) } else { 0.0 };
    let clap = 0.04 + 0.05 * (time * 12.0).sin().abs();
    let lifts = 1.0 - ramp(0.08, 0.2, at(0));
    let away = 0.9 * points;
    let hands = [1.0f32, -1.0].map(|side| {
        let table = mine.add(v3(side * 0.2, COUNTER + 0.05, 0.32));
        let screen = hand.add(v3(side * 0.05, -0.04, -0.02));
        let goal = mix(table, screen, lifts);
        let goal = if side > 0.0 { mix(goal, reach, points) } else { goal };
        let goal = if side > 0.0 { mix(goal, v3(0.66, COUNTER + 0.14, -0.12), pays) } else { goal };
        mix(goal, mine.add(v3(side * clap, 1.24, 0.3)), glad)
    });
    let eyes = match step {
        0 => mix(hand, gap, points),
        1 => phone.0,
        2 => door,
        3 => v3(0.8, COUNTER, 0.05),
        _ => {
            if glad > 0.5 {
                v3(0.4, 1.6, 2.0)
            } else {
                router
            }
        }
    };
    let who = Guest {
        at: mine,
        facing: PI + away,
        sits: false,
        veiled: false,
        lean: 0.04,
        walks: (0.0, 0.0),
        hands: hands.map(|h| (h, 0.96)),
        eyes,
    };
    s.person(&who, [246, 250, 248], NONE, time);
}

fn apply(yaw: f32, p: Vec3) -> Vec3 {
    let m = turn(yaw, 0.0, 1.0);
    v3(m[0] * p.x + m[6] * p.z, p.y, m[2] * p.x + m[8] * p.z)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(mut check: impl FnMut(usize, usize, f32, Scene)) {
        for tale in 0..7 {
            for k in 0..=steps(tale) * 200 {
                let u = k as f32 / 200.0;
                for aspect in [2.0, 0.5] {
                    check(tale, k, aspect, scene(tale, u, 1.0, aspect, (0.0, 0.0)));
                }
            }
        }
    }

    #[test]
    fn the_stories_are_told_in_the_order_of_the_page() {
        let ids: Vec<_> = content::tales().map(|p| p.id).collect();
        assert_eq!(ids, ["pharmacore", "commerce", "thesis", "plant", "inkbyte"]);
    }

    #[test]
    fn everything_has_a_place() {
        all(|tale, k, _, s| {
            for i in &s.items {
                assert!(i.at.size() < 6.0 && i.size.is_finite(), "{tale} at {k}: {:?} {:?}", i.prop, i.at);
                assert!(props::PROPS.contains(&i.prop), "{:?}", i.prop);
            }
            for p in &s.people {
                assert!(
                    p.joints.iter().all(|j| j.at.size() < 6.0 && j.turn.iter().all(|v| v.is_finite())),
                    "{tale} at {k}"
                );
            }
        });
    }

    #[test]
    fn the_camera_glides() {
        let mut last: Vec<(usize, f32, Vec3)> = Vec::new();
        all(|tale, k, aspect, s| {
            if let Some(l) = last.iter().find(|l| l.0 == tale && l.1 == aspect).filter(|_| k > 0) {
                assert!(s.look.eye.sub(l.2).size() < 0.12, "{tale} at {k}: jumps");
            }
            last.retain(|l| !(l.0 == tale && l.1 == aspect));
            last.push((tale, aspect, s.look.eye));
        });
    }

    #[test]
    fn hands_reach_what_they_hold() {
        // The gardener's right hand is on the leaf while it is carried.
        for k in 0..20 {
            let s = scene(3, 3.36 + k as f32 * 0.01, 0.0, 2.0, (0.0, 0.0));
            let fore = s.people[0].joints.iter().find(|j| j.part == figure::Part::Right).expect("an arm");
            let hand = fore.at.sub(v3(fore.turn[3], fore.turn[4], fore.turn[5]).scale(figure::ARM + 0.045));
            let leaf = s.items.iter().find(|i| i.prop == Prop::SickLeaf).expect("a leaf");
            let held = leaf.at.add(v3(leaf.turn[3], leaf.turn[4], leaf.turn[5]).scale(1.6 * leaf.size));
            assert!(hand.sub(held).size() < 0.12, "{k}: {hand:?} {held:?}");
        }
    }
}
