//! People as jointed figures: how he climbs out, walks from job to job, takes
//! things in his hand and puts them where they belong, and how the people he
//! helps react. Everything follows from one number, so scrolling back plays
//! it backwards.

use crate::math::{ramp, times, turn, v3, Vec3};
use std::f32::consts::{PI, TAU};

/// Lengths of the upper arm, forearm, thigh and shin.
pub const ARM: f32 = 0.27;
pub const LEG: f32 = 0.42;

/// Joint angles; positive swings forward.
#[derive(Clone, Copy)]
struct Pose {
    /// Height of the hips.
    hips: f32,
    lean: f32,
    nod: f32,
    look: f32,
    /// Left and right.
    thigh: [f32; 2],
    knee: [f32; 2],
    shoulder: [f32; 2],
    elbow: [f32; 2],
    spread: f32,
}

const DRIVE: Pose = Pose {
    hips: 0.68,
    lean: 0.06,
    nod: 0.0,
    look: 0.0,
    thigh: [1.45, 1.45],
    knee: [-0.75, -0.75],
    shoulder: [0.95, 0.95],
    elbow: [0.86, 0.86],
    spread: 0.1,
};
const STAND: Pose = Pose {
    hips: LEG * 2.0,
    lean: 0.0,
    nod: 0.0,
    look: 0.0,
    thigh: [0.0, 0.0],
    knee: [0.0, 0.0],
    shoulder: [0.0, 0.0],
    elbow: [0.2, 0.2],
    spread: 0.12,
};

impl Pose {
    fn mix(self, o: Pose, t: f32) -> Pose {
        let m = |a: f32, b: f32| a + (b - a) * t;
        let two = |a: [f32; 2], b: [f32; 2]| [m(a[0], b[0]), m(a[1], b[1])];
        Pose {
            hips: m(self.hips, o.hips),
            lean: m(self.lean, o.lean),
            nod: m(self.nod, o.nod),
            look: m(self.look, o.look),
            thigh: two(self.thigh, o.thigh),
            knee: two(self.knee, o.knee),
            shoulder: two(self.shoulder, o.shoulder),
            elbow: two(self.elbow, o.elbow),
            spread: m(self.spread, o.spread),
        }
    }
}

/// A step every 0.62 metres.
fn walk(distance: f32) -> Pose {
    let swing = (distance / 1.24 * TAU).sin();
    let lift = |s: f32| -0.12 - 0.85 * (s * 0.5 + 0.5) * (1.0 - s.abs() * 0.5);
    let bob = (distance / 0.62 * TAU).cos() * 0.018;
    Pose {
        hips: STAND.hips - 0.03 + bob,
        lean: 0.09,
        thigh: [swing * 0.55, -swing * 0.55],
        knee: [lift(-swing), lift(swing)],
        // The right hand carries the toolbox and hardly swings.
        shoulder: [-swing * 0.6, swing * 0.12],
        elbow: [0.5, 0.06],
        ..STAND
    }
}

/// On a chair, at a desk.
const SIT: Pose = Pose {
    hips: 0.54,
    lean: 0.06,
    nod: 0.0,
    look: 0.0,
    thigh: [1.5, 1.5],
    knee: [-1.45, -1.45],
    shoulder: [0.45, 0.45],
    elbow: [1.1, 1.1],
    spread: 0.08,
};

/// From the elbow to the middle of a closed hand.
const GRIP: f32 = ARM + 0.045;
/// When, within a job, the thing works again.
pub const DONE: f32 = 0.74;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part {
    Torso,
    Head,
    Glasses,
    Hair,
    Beard,
    Hijab,
    Arm,
    /// The forearm with its hand.
    Left,
    Right,
    Sleeve,
    Thigh,
    Shin,
    Toolbox,
}

pub const PARTS: [Part; 13] = [
    Part::Torso,
    Part::Head,
    Part::Glasses,
    Part::Hair,
    Part::Beard,
    Part::Hijab,
    Part::Arm,
    Part::Left,
    Part::Right,
    Part::Sleeve,
    Part::Thigh,
    Part::Shin,
    Part::Toolbox,
];

pub struct Joint {
    pub part: Part,
    pub turn: [f32; 9],
    pub at: Vec3,
}

fn apply(m: &[f32; 9], p: Vec3) -> Vec3 {
    v3(m[0] * p.x + m[3] * p.y + m[6] * p.z, m[1] * p.x + m[4] * p.y + m[7] * p.z, m[2] * p.x + m[5] * p.y + m[8] * p.z)
}

fn swing(a: f32) -> [f32; 9] {
    turn(0.0, a, 1.0)
}

/// Something he takes from one place and puts in another.
#[derive(Clone, Copy)]
pub struct Carry {
    pub from: Vec3,
    pub to: Vec3,
    pub take: f32,
    pub put: f32,
}

/// One job, from the moment he stands before it (0) to the last look (1).
#[derive(Clone)]
pub struct Task {
    /// Where he stops, and which way he faces there.
    pub spot: Vec3,
    pub facing: f32,
    /// The chair he sits down on, if he does.
    pub seat: Option<Vec3>,
    pub lean: f32,
    pub carries: Vec<Carry>,
    /// What each hand types on, for jobs done at a keyboard.
    pub keys: Option<[Vec3; 2]>,
    /// Where the left hand holds on.
    pub rest: Vec3,
    /// The button that starts it again.
    pub press: Vec3,
    /// What he looks at when it works, and whether that is somebody to greet.
    pub friend: Vec3,
    pub greets: bool,
    /// How long it takes, in windows of scrolling.
    pub long: f32,
}

/// Where the scene happens.
pub struct Stage {
    /// The rickshaw: its place, and the turn of its body.
    pub car: Vec3,
    pub body: [f32; 9],
    pub yaw: f32,
    /// The way to each task, and the way back if he drives on.
    pub legs: Vec<Vec<Vec3>>,
    pub tasks: Vec<Task>,
}

/// What he is doing, and how far he is with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Beat {
    Out(f32),
    Walk(usize, f32),
    Work(usize, f32),
    In(f32),
}

impl Stage {
    fn returns(&self) -> bool {
        self.legs.len() > self.tasks.len()
    }

    /// The moment `p`, from 0 to 1, of the whole scene.
    pub fn beat(&self, p: f32) -> Beat {
        const DOOR: f32 = 0.14;
        let walk = |k: usize| (length(&self.legs[k]) / 24.0).max(0.16);
        let mut kinds: Vec<(f32, bool, usize)> = Vec::new();
        for (k, task) in self.tasks.iter().enumerate() {
            kinds.push((walk(k), true, k));
            kinds.push((task.long, false, k));
        }
        if self.returns() {
            kinds.push((walk(self.tasks.len()), true, self.tasks.len()));
        }
        let doors = if self.returns() { 2.0 * DOOR } else { DOOR };
        let whole = doors + kinds.iter().map(|x| x.0).sum::<f32>();
        let mut left = p.clamp(0.0, 1.0) * whole;
        if left < DOOR {
            return Beat::Out(left / DOOR);
        }
        left -= DOOR;
        for (long, walks, k) in kinds {
            if left < long {
                return if walks { Beat::Walk(k, left / long) } else { Beat::Work(k, left / long) };
            }
            left -= long;
        }
        if self.returns() {
            Beat::In((left / DOOR).min(1.0))
        } else {
            Beat::Work(self.tasks.len() - 1, 1.0)
        }
    }
}

impl Beat {
    /// How far job `k` is: 0 before, 1 after.
    pub fn job(self, k: usize) -> f32 {
        match self {
            Beat::Work(now, t) if now == k => t,
            Beat::Out(_) => 0.0,
            Beat::Walk(next, _) | Beat::Work(next, _) => (next > k) as u8 as f32,
            Beat::In(_) => 1.0,
        }
    }
}

/// Even walking with a soft start and end.
fn stroll(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * 0.6 + ramp(0.0, 1.0, t) * 0.4
}

/// A hand on its way from one thing to the next: it rests at both, and
/// lifts in between.
fn hand_at(stops: &[(f32, Vec3)], t: f32) -> Vec3 {
    let next = stops.iter().position(|s| t < s.0).unwrap_or(stops.len());
    if next == 0 {
        return stops[0].1;
    }
    let Some(b) = stops.get(next) else { return stops[stops.len() - 1].1 };
    let a = stops[next - 1];
    let u = ramp(0.15, 0.9, (t - a.0) / (b.0 - a.0));
    a.1.add(b.1.sub(a.1).scale(u)).add(v3(0.0, 0.07 * (u * PI).sin(), 0.0))
}

/// Turns the upper arm and the forearm so that the hand closes around
/// `goal`, elbow down and out. `side` is 1 for the right arm.
fn reach(shoulder: Vec3, goal: Vec3, torso: &[f32; 9], side: f32) -> [[f32; 9]; 2] {
    let to = goal.sub(shoulder);
    let far = to.size().clamp(0.12, (ARM + GRIP) * 0.995);
    let way = to.normalize();
    // Along the line to the hand up to the elbow, then how far the elbow sticks out.
    let near = (far * far + ARM * ARM - GRIP * GRIP) / (2.0 * far);
    let out = (ARM * ARM - near * near).max(0.0).sqrt();
    let pole = apply(torso, v3(side * 0.55, -1.0, 0.25));
    let pole = pole.sub(way.scale(pole.dot(way))).normalize();
    let elbow = way.scale(near).add(pole.scale(out));
    let (upper, fore) = (elbow.normalize(), way.scale(far).sub(elbow).normalize());
    let hinge = upper.cross(fore).normalize();
    [frame(hinge, upper), frame(hinge, fore)]
}

/// A limb that hangs along `down` and bends around `hinge`.
fn frame(hinge: Vec3, down: Vec3) -> [f32; 9] {
    let y = down.scale(-1.0).normalize();
    let x = hinge.sub(y.scale(hinge.dot(y))).normalize();
    let z = x.cross(y);
    [x.x, x.y, x.z, y.x, y.y, y.z, z.x, z.y, z.z]
}

/// Between two turns of a limb.
fn between(a: [f32; 9], b: [f32; 9], t: f32) -> [f32; 9] {
    let mix = |i: usize| {
        let (p, q) = (v3(a[i], a[i + 1], a[i + 2]), v3(b[i], b[i + 1], b[i + 2]));
        p.add(q.sub(p).scale(t))
    };
    if t <= 0.0 {
        a
    } else {
        frame(mix(0), mix(3).scale(-1.0))
    }
}

/// Where the hands and the eyes go, and how much: 0 leaves them to the pose.
#[derive(Clone, Copy)]
struct Aim {
    hands: [(Vec3, f32); 2],
    eyes: (Vec3, f32),
}

struct Bones {
    joints: Vec<Joint>,
    /// The middle of each closed hand.
    grips: [Vec3; 2],
}

/// Hangs a body on its joints. `at` is the ground under it.
fn bones(base: [f32; 9], at: Vec3, pose: &Pose, aim: &Aim) -> Bones {
    let mut joints = Vec::with_capacity(16);
    let hips = at.add(apply(&base, v3(0.0, pose.hips, 0.0)));
    let torso = times(base, swing(-pose.lean));
    joints.push(Joint { part: Part::Torso, turn: torso, at: hips });
    let neck = hips.add(apply(&torso, v3(0.0, 0.5, 0.0)));
    // The head turns to what the eyes look at, as far as a neck goes.
    let to = aim.eyes.0.sub(neck.add(v3(0.0, 0.2, 0.0)));
    let to = v3(
        to.dot(v3(torso[0], torso[1], torso[2])),
        to.dot(v3(torso[3], torso[4], torso[5])),
        to.dot(v3(torso[6], torso[7], torso[8])),
    );
    let aside = (-to.x).atan2(-to.z).clamp(-1.15, 1.15);
    let rise = to.y.atan2(to.x.hypot(to.z)).clamp(-0.62, 0.35);
    let mix = |a: f32, b: f32| a + (b - a) * aim.eyes.1;
    let face = times(times(torso, turn(mix(-pose.look, aside), 0.0, 1.0)), swing(mix(-pose.nod, rise)));
    joints.push(Joint { part: Part::Head, turn: face, at: neck });
    let mut grips = [at; 2];
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let thigh = times(base, swing(pose.thigh[i]));
        let hip = hips.add(apply(&base, v3(side * 0.086, -0.01, 0.0)));
        joints.push(Joint { part: Part::Thigh, turn: thigh, at: hip });
        let knee = hip.add(apply(&thigh, v3(0.0, -LEG, 0.0)));
        joints.push(Joint { part: Part::Shin, turn: times(thigh, swing(pose.knee[i])), at: knee });

        let (s, c) = (side * pose.spread).sin_cos();
        let open = [c, s, 0.0, -s, c, 0.0, 0.0, 0.0, 1.0];
        let arm = times(times(torso, open), swing(pose.shoulder[i]));
        let fore = times(arm, swing(pose.elbow[i]));
        // A raised arm takes the shoulder with it.
        let raised = ramp(1.3, 2.6, pose.shoulder[i]);
        let shoulder = hips.add(apply(&torso, v3(side * (0.19 - 0.025 * raised), 0.41 + 0.05 * raised, 0.005)));
        let (goal, much) = aim.hands[i];
        let [upper, lower] = reach(shoulder, goal, &torso, side);
        let (arm, fore) = (between(arm, upper, much), between(fore, lower, much));
        joints.push(Joint { part: Part::Arm, turn: arm, at: shoulder });
        let elbow = shoulder.add(apply(&arm, v3(0.0, -ARM, 0.0)));
        joints.push(Joint { part: if side > 0.0 { Part::Right } else { Part::Left }, turn: fore, at: elbow });
        grips[i] = elbow.add(apply(&fore, v3(0.0, -GRIP, 0.0)));
    }
    Bones { joints, grips }
}

/// The whole performance from 0 (driving) to 1 (at his desk, or driving again).
pub struct Act {
    pub joints: Vec<Joint>,
    pub beat: Beat,
    /// Where he stands.
    pub at: Vec3,
    /// His right hand, for what he carries in it.
    pub grip: Vec3,
}

/// How fingers move over a keyboard.
fn typing(keys: [Vec3; 2], time: f32) -> [Vec3; 2] {
    [0, 1].map(|i| {
        let k = time * 11.0 + i as f32 * 2.2;
        keys[i].add(v3(0.016 * (time * 3.1 + i as f32).sin(), 0.012 * k.sin().max(0.0), 0.01 * (time * 2.3).cos()))
    })
}

pub fn act(stage: &Stage, p: f32, time: f32) -> Act {
    let beat = stage.beat(p);
    let seat = stage.car.add(apply(&stage.body, v3(0.0, 0.0, -0.12)));
    let nowhere = Aim { hands: [(seat, 0.0); 2], eyes: (seat, 0.0) };
    let forward = |yaw: f32| apply(&turn(yaw, 0.0, 1.0), v3(0.0, 0.0, -1.0));
    // The toolbox: in his hand at 0, on the floor at 1.
    let mut packed = 0.0;
    let (mut floor, mut lying) = (seat, 0.0);
    let (at, yaw, pose, aim) = match beat {
        Beat::Out(t) | Beat::In(t) => {
            let leaves = matches!(beat, Beat::Out(_));
            let out = if leaves { ramp(0.0, 1.0, t) } else { 1.0 - ramp(0.0, 1.0, t) };
            let leg = if leaves { &stage.legs[0] } else { &stage.legs[stage.legs.len() - 1] };
            let ground = if leaves { leg[0] } else { leg[leg.len() - 1] };
            let hop = v3(0.0, 0.16 * (out * PI).sin(), 0.0);
            let at = seat.add(ground.sub(seat).scale(out)).add(hop);
            (at, stage.yaw - 0.9 * (out * PI).sin(), DRIVE.mix(STAND, out), nowhere)
        }
        Beat::Walk(k, t) => {
            let leg = &stage.legs[k];
            let long = length(leg);
            let walked = stroll(t) * long;
            let way = along(leg, walked + 0.2).sub(along(leg, walked - 0.2)).normalize();
            let course = -way.x.atan2(-way.z);
            let before = if k == 0 { stage.yaw } else { stage.tasks[k - 1].facing };
            let after = stage.tasks.get(k).map_or(stage.yaw, |t| t.facing);
            // He turns on the first and the last steps.
            let soft = (0.55 / long).min(0.3);
            let yaw = before + turned(before, course) * ramp(0.0, soft, t);
            let yaw = yaw + turned(yaw, after) * ramp(1.0 - soft, 1.0, t);
            let moving = ramp(0.0, soft * 0.6, t) * (1.0 - ramp(1.0 - soft * 0.6, 1.0, t));
            (along(leg, walked), yaw, STAND.mix(walk(walked), moving), nowhere)
        }
        Beat::Work(k, t) => {
            let task = &stage.tasks[k];
            let last = k + 1 == stage.legs.len();
            let leaving = if last { 0.0 } else { ramp(0.92, 1.0, t) };
            let busy = ramp(0.0, 0.1, t) * (1.0 - leaving);
            let (at, pose) = match task.seat {
                Some(chair) => (task.spot.add(chair.sub(task.spot).scale(busy)), SIT),
                None => (task.spot, Pose { lean: task.lean, shoulder: [0.5, 0.5], elbow: [0.9, 0.9], ..STAND }),
            };
            let pose = STAND.mix(pose, busy);
            packed = ramp(0.02, 0.1, t) * (1.0 - leaving);
            let ahead = forward(task.facing);
            // On his left, out of the way of his feet.
            floor = task.spot.sub(ahead.scale(0.3)).add(v3(ahead.z, 0.0, -ahead.x).scale(0.38)).add(v3(0.0, 0.3, 0.0));
            lying = task.facing;

            let hold = ramp(0.06, 0.16, t);
            let let_go = if last { 0.0 } else { ramp(0.9, 0.97, t) };
            let aim = if let Some(keys) = task.keys {
                let ends = if last { 0.0 } else { ramp(DONE, DONE + 0.06, t) };
                let [left, right] = typing(keys, time);
                let watch = task.friend.sub(left).scale(ramp(DONE, DONE + 0.06, t));
                Aim { hands: [left, right].map(|h| (h, hold * (1.0 - ends))), eyes: (left.add(watch), hold - let_go) }
            } else {
                let mut stops = vec![];
                for c in &task.carries {
                    stops.extend([(c.take, c.from), (c.put, c.to)]);
                }
                stops.push((DONE, task.press));
                // A raised hand for whoever was waiting.
                let wave = v3(0.0, 0.05 * (time * 9.0).sin(), 0.0);
                let right = v3(-ahead.z, 0.0, ahead.x);
                let up = at.add(ahead.scale(0.42)).add(right.scale(0.24)).add(v3(0.0, 1.24, 0.0)).add(wave);
                if task.greets {
                    stops.push((DONE + 0.1, up));
                }
                let hand = hand_at(&stops, t);
                let lowers = if task.greets { ramp(0.9, 0.98, t) } else { ramp(DONE + 0.03, DONE + 0.13, t) };
                let rest = hold * (1.0 - ramp(DONE, DONE + 0.08, t));
                let watch = task.friend.sub(hand).scale(ramp(DONE + 0.02, DONE + 0.09, t));
                Aim {
                    hands: [(task.rest, rest), (hand, hold * (1.0 - lowers))],
                    eyes: (hand.add(watch), hold - let_go),
                }
            };
            (at, task.facing, pose, aim)
        }
    };
    let base = match beat {
        Beat::Out(0.0) | Beat::In(1.0) => stage.body,
        _ => turn(yaw, 0.0, 1.0),
    };
    let Bones { mut joints, grips } = bones(base, at, &pose, &aim);
    let face = joints[1].turn;
    let neck = joints[1].at;
    joints.extend([Part::Glasses, Part::Hair, Part::Beard].map(|part| Joint { part, turn: face, at: neck }));
    // Out of the rickshaw he has his tools with him.
    let brings = match beat {
        Beat::Out(t) => t > 0.55,
        Beat::In(t) => t < 0.45,
        _ => true,
    };
    if brings {
        let hand = grips[1];
        let turned = turn(yaw + turned(yaw, lying) * packed, 0.0, 1.0);
        joints.push(Joint { part: Part::Toolbox, turn: turned, at: hand.add(floor.sub(hand).scale(packed)) });
    }
    Act { joints, beat, at, grip: grips[1] }
}

/// Someone who waits for help.
pub struct Mate {
    pub at: Vec3,
    pub facing: f32,
    pub sits: bool,
    pub veiled: bool,
    /// Somebody who has nothing to complain about and only gets something handed.
    pub takes: bool,
    /// Where the hands belong when all is well, and what the eyes watch.
    pub keys: [Vec3; 2],
    pub screen: Vec3,
}

/// How someone takes it: at a loss before he comes, curious while he works
/// (`t` is the job, `watch` what he has in hand), delighted when it runs.
pub fn mate(who: &Mate, t: f32, watch: Vec3, time: f32) -> Vec<Joint> {
    let base = turn(who.facing, 0.0, 1.0);
    let ahead = apply(&base, v3(0.0, 0.0, -1.0));
    let right = apply(&base, v3(1.0, 0.0, 0.0));
    let mut pose = if who.sits { SIT } else { STAND };
    let (glad, calm, lost) = if who.takes {
        (0.0, ramp(0.4, 0.52, t), 0.0)
    } else {
        let glad = ramp(DONE, DONE + 0.05, t) * (1.0 - ramp(0.93, 1.0, t));
        (glad, ramp(0.93, 1.0, t), 1.0 - ramp(0.02, 0.12, t))
    };
    pose.lean += 0.1 * lost - 0.04 * glad + 0.01 * (time * 1.7).sin();
    let chest = who.at.add(v3(0.0, pose.hips + 0.36, 0.0)).add(ahead.scale(0.3));
    let head = who.at.add(v3(0.0, pose.hips + 0.74, 0.0)).add(ahead.scale(0.06));
    let clap = 0.035 + 0.07 * (time * 13.0).sin().abs();
    let keys = if who.takes { who.keys } else { typing(who.keys, time) };
    let hands = [-1.0f32, 1.0].map(|side| {
        let i = (side > 0.0) as usize;
        // Both hands on the head, then on the lap, then applause, then work.
        let worry = head.add(right.scale(side * 0.17));
        let lap = who.at.add(v3(0.0, pose.hips + 0.14, 0.0)).add(ahead.scale(0.3)).add(right.scale(side * 0.1));
        let joy = chest.add(right.scale(side * clap)).add(v3(0.0, 0.06, 0.0));
        let mix = |a: Vec3, b: Vec3, t: f32| a.add(b.sub(a).scale(t));
        (mix(mix(mix(worry, lap, 1.0 - lost), joy, glad), keys[i], calm), 1.0)
    });
    let idle = lost.max(calm);
    let eyes = watch.add(who.screen.sub(watch).scale(idle));
    let Bones { mut joints, .. } = bones(base, who.at, &pose, &Aim { hands, eyes: (eyes, 1.0) });
    dress(&mut joints, who.veiled);
    joints
}

/// Hair, or a scarf and long sleeves.
fn dress(joints: &mut Vec<Joint>, veiled: bool) {
    let (face, neck) = (joints[1].turn, joints[1].at);
    joints.push(Joint { part: if veiled { Part::Hijab } else { Part::Hair }, turn: face, at: neck });
    if veiled {
        let sleeves: Vec<Joint> = joints
            .iter()
            .filter(|j| matches!(j.part, Part::Left | Part::Right))
            .map(|j| Joint { part: Part::Sleeve, turn: j.turn, at: j.at })
            .collect();
        joints.extend(sleeves);
    }
}

/// Someone in a project's story, posed by hand.
pub struct Guest {
    pub at: Vec3,
    pub facing: f32,
    pub sits: bool,
    pub veiled: bool,
    pub lean: f32,
    /// Metres walked, and how much of a walk it is.
    pub walks: (f32, f32),
    /// Where each hand goes, and how much.
    pub hands: [(Vec3, f32); 2],
    pub eyes: Vec3,
}

pub fn guest(who: &Guest, time: f32) -> Vec<Joint> {
    let mut pose = if who.sits { SIT } else { STAND.mix(walk(who.walks.0), who.walks.1) };
    pose.lean += who.lean + 0.01 * (time * 1.7).sin();
    let aim = Aim { hands: who.hands, eyes: (who.eyes, 1.0) };
    let Bones { mut joints, .. } = bones(turn(who.facing, 0.0, 1.0), who.at, &pose, &aim);
    dress(&mut joints, who.veiled);
    joints
}

fn length(route: &[Vec3]) -> f32 {
    route.windows(2).map(|w| w[1].sub(w[0]).size()).sum()
}

/// The point `far` metres down a route.
fn along(route: &[Vec3], mut far: f32) -> Vec3 {
    far = far.max(0.0);
    for w in route.windows(2) {
        let step = w[1].sub(w[0]);
        let long = step.size();
        if far <= long {
            return w[0].add(step.scale(far / long.max(1e-6)));
        }
        far -= long;
    }
    route.last().copied().unwrap_or(v3(0.0, 0.0, 0.0))
}

/// A curve that leaves `a` towards `b` and arrives at `d` from `c`.
pub fn bend(a: Vec3, b: Vec3, c: Vec3, d: Vec3) -> impl Iterator<Item = Vec3> {
    (0..=24).map(move |i| {
        let t = i as f32 / 24.0;
        let u = 1.0 - t;
        a.scale(u * u * u).add(b.scale(3.0 * u * u * t)).add(c.scale(3.0 * u * t * t)).add(d.scale(t * t * t))
    })
}

/// The short way round from one heading to another.
fn turned(from: f32, to: f32) -> f32 {
    (to - from + PI).rem_euclid(TAU) - PI
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task(spot: Vec3, seat: Option<Vec3>) -> Task {
        let near = |x: f32, y: f32, z: f32| spot.add(v3(x, y, z));
        Task {
            spot,
            facing: 0.2,
            seat,
            lean: 0.1,
            carries: vec![Carry { from: near(0.1, 1.1, -0.45), to: near(0.2, 0.95, -0.4), take: 0.2, put: 0.5 }],
            keys: seat.map(|s| [-0.1, 0.1].map(|x| s.add(v3(x, 0.8, -0.45)))),
            rest: near(-0.2, 1.0, -0.4),
            press: near(0.1, 1.2, -0.4),
            friend: near(1.0, 1.2, -1.0),
            greets: true,
            long: 0.6,
        }
    }

    fn stage(returns: bool) -> Stage {
        let body = turn(0.3, 0.0, 1.0);
        let leg =
            |a: Vec3, d: Vec3| bend(a, a.add(v3(0.0, 0.0, -2.0)), d.add(v3(0.0, 0.0, 2.0)), d).collect::<Vec<_>>();
        let (side, a, b) = (v3(3.0, 0.0, -50.0), v3(-4.0, 0.0, -55.0), v3(-2.0, 0.0, -57.0));
        let mut legs = vec![leg(side, a), leg(a, b)];
        let mut tasks = vec![task(a, None), task(b, Some(b.add(v3(0.3, 0.0, 0.2))))];
        if returns {
            legs.push(leg(b, side));
            (tasks[1].seat, tasks[1].keys) = (None, None);
        }
        Stage { car: v3(2.0, 0.0, -50.0), body, yaw: 0.3, legs, tasks }
    }

    #[test]
    fn he_never_jumps_from_place_to_place() {
        for returns in [false, true] {
            let s = stage(returns);
            let start = act(&s, 0.0, 0.0);
            let bodies = |a: &Act| a.joints[..10].iter().map(|j| (j.part, j.at)).collect::<Vec<_>>();
            let mut last = act(&s, 0.0, 0.0);
            for i in 1..=4000 {
                let next = act(&s, i as f32 / 4000.0, 0.0);
                for (a, b) in bodies(&last).into_iter().zip(bodies(&next)) {
                    assert!(b.1.sub(a.1).size() < 0.09, "{:?} at {i}: {a:?} to {b:?}", next.beat);
                }
                assert!(next.grip.sub(last.grip).size() < 0.16, "his hand at {i}, {:?}", next.beat);
                last = next;
            }
            // In the end he sits at his work, or back in his seat.
            let goal = if returns { start.at } else { s.tasks[1].seat.expect("a chair") };
            assert!(last.beat.job(1) == 1.0 && last.at.sub(goal).size() < 0.1, "{:?}", last.at);
        }
    }

    #[test]
    fn his_hand_holds_what_he_carries() {
        let s = stage(true);
        for i in 0..4000 {
            let a = act(&s, i as f32 / 4000.0, 0.0);
            let Beat::Work(k, t) = a.beat else { continue };
            for c in &s.tasks[k].carries {
                for (when, place) in [(c.take, c.from), (c.put, c.to)] {
                    if (t - when).abs() < 0.002 {
                        assert!(a.grip.sub(place).size() < 0.02, "{t}: {:?} not {place:?}", a.grip);
                    }
                }
            }
        }
    }

    #[test]
    fn his_feet_stay_out_of_the_ground() {
        for returns in [false, true] {
            let s = stage(returns);
            for i in 0..=1000 {
                for time in [0.0, 0.2, 0.4] {
                    let a = act(&s, i as f32 / 1000.0, time);
                    if matches!(a.beat, Beat::Out(_) | Beat::In(_)) {
                        continue;
                    }
                    for j in a.joints.iter().filter(|j| j.part == Part::Shin) {
                        let foot = j.at.add(apply(&j.turn, v3(0.0, -LEG, 0.0)));
                        assert!(foot.y > -0.09, "at {i}: {foot:?}");
                    }
                }
            }
        }
    }
}
