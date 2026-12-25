//! What there is to repair, place by place: where he stands, what he takes in
//! his hand, who waits for him, and where the camera watches from. All of it
//! is measured from the middle of the building's front, looking at it.

use crate::figure::{Carry, Mate, Task};
use crate::math::{turn, v3, Vec3};
use crate::models::{self, Thing};
use content::Rgb;
use std::f32::consts::{FRAC_PI_2, PI};

/// How the camera sees a job.
#[derive(Clone, Copy)]
pub struct View {
    pub eye: Vec3,
    pub aim: Vec3,
    /// Where that lies in the picture, -1..1.
    pub at: (f32, f32),
    /// What it looks at closely while he works, and how closely.
    pub close: Vec3,
    pub zoom: f32,
}

/// One job with everything around it.
pub struct Job {
    pub task: Task,
    /// What he carries, in the order of the task, and how it is turned.
    pub things: Vec<(Thing, f32)>,
    pub wide: View,
    pub tall: View,
}

/// Someone who waits, for which job, and what they wear.
pub struct Client {
    pub mate: Mate,
    pub job: usize,
    pub shirt: Rgb,
    pub scarf: Option<Rgb>,
}

/// A machine with its own middle and turn.
#[derive(Clone, Copy)]
pub struct Frame(pub Vec3, pub f32);

impl Frame {
    pub fn put(self, p: Vec3) -> Vec3 {
        let m = turn(self.1, 0.0, 1.0);
        self.0.add(v3(m[0] * p.x + m[6] * p.z, p.y, m[2] * p.x + m[8] * p.z))
    }

    /// A frame that stands inside this one.
    pub fn within(self, (at, yaw): (Vec3, f32)) -> Frame {
        Frame(self.put(at), self.1 + yaw)
    }
}

impl From<(Vec3, f32)> for Frame {
    fn from((at, yaw): (Vec3, f32)) -> Self {
        Frame(at, yaw)
    }
}

/// The way someone at `from` faces to look at `to`.
pub fn towards(from: Vec3, to: Vec3) -> f32 {
    let d = to.sub(from);
    (-d.x).atan2(-d.z)
}

pub fn bench(place: usize) -> Frame {
    let bench = match place {
        4 => 0,
        7 => 1,
        _ => 2,
    };
    models::BENCHES[bench].into()
}

const LONG: f32 = 0.58;

/// A place to stand, in front of a machine and to its left.
fn before(machine: Frame, spot: Vec3, look: Vec3) -> (Vec3, f32) {
    let floor = machine.put(v3(spot.x, 0.0, spot.z));
    (floor, towards(floor, machine.put(look)))
}

/// The camera in front of a bench or a machine.
fn views(middle: Vec3, close: Vec3, wide: f32) -> (View, View) {
    let aim = middle.add(v3(0.0, 1.14, 0.0));
    (
        View { eye: middle.add(v3(0.25, 1.7, wide + 0.3)), aim, at: (0.42, -0.16), close, zoom: 1.9 },
        View { eye: middle.add(v3(0.2, 1.95, wide + 2.5)), aim, at: (0.0, -0.27), close, zoom: 1.7 },
    )
}

/// He opens a PC and changes a part.
fn part(bench: Frame, slot: Vec3, things: [Thing; 2], greets: bool) -> Job {
    let tower = bench.within(models::TOWER);
    let (spot, facing) = before(bench, v3(-0.82, 0.0, 0.28), v3(-0.36, 0.0, 0.02));
    // The new part waits on the mat; the old one ends up on top of the PC.
    let mat = [tower.put(v3(0.02, 0.5, 0.0)), bench.put(v3(-0.36, 0.79, 0.27))];
    let slot = tower.put(slot);
    let close = tower.put(v3(0.02, 0.27, 0.0));
    let (wide, tall) = views(bench.put(v3(0.1, 0.0, 0.0)), close, 3.5);
    Job {
        task: Task {
            spot,
            facing,
            seat: None,
            lean: 0.24,
            carries: vec![
                Carry { from: slot, to: mat[0], take: 0.2, put: 0.34 },
                Carry { from: mat[1], to: slot, take: 0.45, put: 0.6 },
            ],
            keys: None,
            rest: tower.put(v3(-0.2, 0.47, 0.0)),
            press: tower.put(models::POWER.add(v3(0.0, 0.03, 0.0))),
            friend: bench.put(models::CHAIR.add(v3(0.0, 1.25, 0.0))),
            greets,
            long: LONG,
        },
        things: things.map(|t| (t, tower.1)).to_vec(),
        wide,
        tall,
    }
}

fn paper() -> Job {
    let copier = Frame::from(models::COPIER);
    let (spot, facing) = before(copier, v3(-0.32, 0.0, 0.66), v3(0.0, 0.0, 0.2));
    let (wide, tall) = views(copier.put(v3(0.2, 0.0, 0.0)), copier.put(v3(0.02, 0.85, 0.2)), 3.95);
    Job {
        task: Task {
            spot,
            facing,
            seat: None,
            lean: 0.42,
            carries: vec![Carry {
                from: copier.put(models::JAM),
                to: copier.put(v3(-0.16, 1.07, 0.1)),
                take: 0.28,
                put: 0.54,
            }],
            keys: None,
            rest: copier.put(v3(-0.28, 1.02, 0.18)),
            press: copier.put(models::START.add(v3(0.0, 0.03, 0.0))),
            friend: copier.put(v3(0.92, 1.45, 0.25)),
            greets: true,
            long: LONG,
        },
        things: vec![(Thing::Paper, copier.1)],
        wide,
        tall,
    }
}

/// He unlocks an account from his own laptop.
fn account() -> Job {
    let bench = bench(7);
    let laptop = bench.within(models::LAPTOP);
    let (spot, facing) = before(bench, v3(-0.8, 0.0, 0.34), v3(-0.38, 0.0, 0.1));
    let keys = [-0.08f32, 0.08].map(|x| laptop.put(v3(x, 0.07, 0.03)));
    let (wide, tall) = views(bench.put(v3(0.1, 0.0, 0.0)), bench.put(v3(0.0, 1.14, 0.0)), 3.5);
    Job {
        task: Task {
            spot,
            facing,
            seat: None,
            lean: 0.42,
            carries: vec![],
            keys: Some(keys),
            rest: keys[0],
            press: keys[1],
            friend: bench.put(models::CHAIR.add(v3(0.0, 1.25, 0.0))),
            greets: true,
            long: LONG,
        },
        things: vec![],
        wide: View { zoom: 1.6, ..wide },
        tall: View { zoom: 1.25, ..tall },
    }
}

fn cable() -> Job {
    let cabinet = Frame::from(models::SWITCH);
    let (spot, facing) = before(cabinet, v3(-0.32, 0.0, 0.84), v3(-0.02, 0.0, 0.3));
    let (wide, tall) = views(cabinet.put(v3(0.35, 0.22, 0.0)), cabinet.put(v3(0.0, 1.3, 0.3)), 4.0);
    let port = cabinet.put(models::PORT);
    let hooks = models::HOOKS.map(|h| cabinet.put(h));
    Job {
        task: Task {
            spot,
            facing,
            seat: None,
            lean: 0.12,
            carries: vec![
                Carry { from: port, to: hooks[0], take: 0.2, put: 0.34 },
                Carry { from: hooks[1], to: port, take: 0.45, put: 0.62 },
            ],
            keys: None,
            rest: cabinet.put(v3(-0.33, 1.25, 0.32)),
            press: port.add(v3(0.0, 0.0, 0.02)),
            friend: models::DASH,
            greets: false,
            long: LONG,
        },
        things: [Thing::OldPlug, Thing::NewPlug].map(|t| (t, cabinet.1)).to_vec(),
        wide,
        tall,
    }
}

/// He gives a laptop on its back a new battery.
fn battery() -> Job {
    let bench = Frame::from(models::REPAIRS);
    let laptop = bench.within(models::PATIENT);
    let (spot, facing) = before(bench, v3(1.24, 0.0, 0.04), v3(0.6, 0.0, 0.0));
    let bay = laptop.put(models::BATTERY);
    let (wide, tall) = views(bench.put(v3(0.45, 0.0, 0.0)), laptop.put(v3(0.0, 0.12, 0.0)), 3.5);
    Job {
        task: Task {
            spot,
            facing,
            seat: None,
            lean: 0.34,
            carries: vec![
                Carry { from: bay, to: bench.put(v3(0.97, 0.78, -0.27)), take: 0.2, put: 0.34 },
                Carry { from: bench.put(v3(0.97, 0.78, 0.0)), to: bay, take: 0.45, put: 0.6 },
            ],
            keys: None,
            rest: laptop.put(v3(-0.17, 0.05, 0.08)),
            press: bay.add(v3(0.03, 0.03, 0.0)),
            friend: laptop.put(v3(0.0, 0.05, 0.0)),
            greets: false,
            long: LONG,
        },
        things: [Thing::OldBattery, Thing::NewBattery].map(|t| (t, laptop.1)).to_vec(),
        wide,
        tall,
    }
}

/// Where the new colleague stands, seen from the table for repairs.
const NEWCOMER: Vec3 = v3(0.42, 0.0, 0.66);

/// He hands a laptop to somebody new.
fn handover() -> Job {
    let bench = Frame::from(models::REPAIRS);
    let (spot, facing) = before(bench, v3(1.24, 0.0, 0.52), NEWCOMER);
    let hands = bench.put(v3(0.78, 1.04, 0.6));
    let (wide, tall) = views(bench.put(v3(0.6, 0.0, 0.0)), bench.put(v3(0.8, 1.15, 0.5)), 3.7);
    Job {
        task: Task {
            spot,
            facing,
            seat: None,
            lean: 0.16,
            carries: vec![Carry { from: bench.put(models::FRESH), to: hands, take: 0.24, put: 0.54 }],
            keys: None,
            rest: bench.put(v3(1.0, 1.0, 0.72)),
            press: hands.add(v3(0.06, 0.03, 0.0)),
            friend: bench.put(NEWCOMER.add(v3(0.0, 1.55, 0.0))),
            greets: true,
            long: LONG,
        },
        things: vec![(Thing::Handover, FRAC_PI_2)],
        wide: View { zoom: 1.5, ..wide },
        tall: View { zoom: 1.35, ..tall },
    }
}

/// He puts an access point on the wall.
fn beacon() -> Job {
    let wall = Frame::from(models::WALL);
    let (spot, facing) = before(wall, v3(-0.24, 0.0, 0.5), v3(0.0, 0.0, 0.1));
    let mount = wall.put(models::MOUNT);
    // Seen past the posts of the door.
    let aim = wall.put(v3(-0.1, 1.35, 0.2));
    let wide = View { eye: v3(-0.5, 1.8, 0.65), aim, at: (0.42, -0.1), close: mount, zoom: 1.7 };
    let tall = View { eye: v3(0.6, 1.95, 1.6), aim, at: (0.0, -0.27), close: mount, zoom: 1.7 };
    Job {
        task: Task {
            spot,
            facing,
            seat: None,
            lean: 0.1,
            carries: vec![Carry { from: wall.put(models::SHELF), to: mount, take: 0.24, put: 0.56 }],
            keys: None,
            rest: wall.put(v3(-0.3, 1.3, 0.12)),
            press: mount.add(v3(0.0, -0.05, 0.04)),
            friend: models::DASH,
            greets: false,
            long: LONG,
        },
        things: vec![(Thing::Beacon, wall.1)],
        wide,
        tall,
    }
}

/// He sits down and writes code.
fn code() -> Job {
    let bench = bench(9);
    let chair = bench.put(models::CHAIR);
    let keys = [-0.09f32, 0.09].map(|z| bench.put(models::KEYS.add(v3(0.03, 0.05, -z))));
    let (wide, tall) = views(bench.put(v3(0.25, 0.0, 0.0)), bench.put(v3(0.55, 1.12, 0.0)), 3.5);
    Job {
        task: Task {
            spot: bench.put(v3(1.1, 0.0, 0.72)),
            facing: bench.1 + FRAC_PI_2,
            seat: Some(chair),
            lean: 0.0,
            carries: vec![],
            keys: Some(keys),
            rest: keys[0],
            press: keys[1],
            friend: bench.put(models::MONITOR.0),
            greets: false,
            long: 1.0,
        },
        things: vec![],
        wide: View { zoom: 1.35, ..wide },
        tall: View { zoom: 1.2, at: (-0.12, tall.at.1), ..tall },
    }
}

/// The jobs at a landmark, in the order he does them.
pub fn jobs(place: usize) -> Vec<Job> {
    match place {
        4 => vec![
            part(bench(4), models::SLOT.add(v3(0.0, 0.0, -0.015)), [Thing::OldStick, Thing::NewStick], true),
            paper(),
        ],
        7 => {
            let supply = part(models::REPAIRS.into(), models::SUPPLY, [Thing::OldSupply, Thing::NewSupply], false);
            vec![supply, battery(), handover(), cable(), account(), beacon()]
        }
        _ => vec![part(bench(9), models::LANE, [Thing::OldCard, Thing::NewCard], false), code()],
    }
}

/// The people who work there.
pub fn clients(place: usize) -> Vec<Client> {
    let sitting = |place: usize, veiled: bool| {
        let bench = bench(place);
        Mate {
            at: bench.put(models::CHAIR),
            facing: bench.1 + FRAC_PI_2,
            sits: true,
            veiled,
            takes: false,
            keys: [-0.09f32, 0.09].map(|z| bench.put(models::KEYS.add(v3(0.03, 0.05, -z)))),
            screen: bench.put(models::MONITOR.0),
        }
    };
    let copier = Frame::from(models::COPIER);
    match place {
        4 => vec![
            Client { mate: sitting(4, true), job: 0, shirt: [30, 128, 122], scarf: Some([222, 92, 128]) },
            Client {
                mate: Mate {
                    at: copier.put(v3(0.92, 0.0, 0.3)),
                    facing: copier.1 + FRAC_PI_2,
                    sits: false,
                    veiled: false,
                    takes: false,
                    keys: [v3(0.62, 0.98, 0.32), v3(0.62, 0.98, 0.12)].map(|p| copier.put(p)),
                    screen: copier.put(v3(0.1, 0.9, 0.2)),
                },
                job: 1,
                shirt: [240, 196, 84],
                scarf: None,
            },
        ],
        7 => {
            let table = Frame::from(models::REPAIRS);
            let newcomer = Mate {
                at: table.put(NEWCOMER),
                facing: -FRAC_PI_2,
                sits: false,
                veiled: true,
                takes: true,
                keys: [0.47f32, 0.73].map(|z| table.put(v3(0.76, 1.03, z))),
                screen: table.put(v3(0.78, 1.04, 0.6)),
            };
            vec![
                Client { mate: newcomer, job: 2, shirt: [54, 120, 200], scarf: Some([255, 214, 120]) },
                Client { mate: sitting(7, false), job: 4, shirt: [92, 150, 214], scarf: None },
            ]
        }
        _ => vec![],
    }
}

/// Points along a cable that hangs from `a` to `b`.
pub fn rope(a: Vec3, b: Vec3) -> Vec<Vec3> {
    let slack = 0.16 + 0.1 * b.sub(a).size();
    (0..=9)
        .map(|i| {
            let t = i as f32 / 9.0;
            a.add(b.sub(a).scale(t)).add(v3(0.0, -slack * (t * PI).sin(), 0.12 * (t * PI).sin()))
        })
        .collect()
}
