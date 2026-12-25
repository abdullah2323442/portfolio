//! The ride: a rickshaw on a winding road, a garden that opens as it passes,
//! and one landmark for each chapter. Scrolling moves it along.

use crate::figure::{self, Act, Beat, Part, Stage, DONE, PARTS};
use crate::math::{ramp, times, turn, v3, Vec3};
use crate::mesh::{Mesh, STRIDE};
use crate::models::{self, Plant, Show, Thing, AXLES, LINES, PLANTS, SHOWS, THINGS, WHEEL};
use crate::person;
use crate::props::{self, Prop, PROPS};
use crate::renderer::{begin, Draft, Program, Random};
use crate::tale;
use crate::work::{self, Frame, View};
use content::{Rgb, BRAKE, CHAPTERS, CLASSES, LAST, SCENES, VISIT, VISITS};
use std::f32::consts::TAU;
use wasm_bindgen::JsValue;
use web_sys::{
    WebGl2RenderingContext as Gl, WebGlBuffer, WebGlFramebuffer, WebGlRenderbuffer, WebGlTexture,
    WebGlVertexArrayObject,
};

/// Road between two chapters.
const STEP: f32 = 40.0;
const START: f32 = 10.0;
const BEND: f32 = 0.0011; // must match ride.vert
/// Size, waking place, seed and sway of things that are simply there.
const PLAIN: [f32; 4] = [1.0, -1e4, 0.0, 0.0];
const PLANTED: usize = 160;
/// Drawn pixels beyond this add cost, not beauty.
const PIXELS: f32 = 2_300_000.0;

/// The middle of the road at depth `z`. Must match ride.frag.
fn road(z: f32) -> f32 {
    5.0 * (z * 0.045).sin() + 2.2 * (z * 0.11 + 1.0).sin()
}

/// Chapters as a number (0.5 is the middle of the first) to metres of road.
/// The rickshaw slows down where there is something to read.
fn along(q: f32) -> f32 {
    let q = if q < FINALE { q } else { FINALE + PARK / 2.0 * (1.0 - (1.0 - ((q - FINALE) / PARK).min(1.0)).powi(2)) };
    START + STEP * (q + 0.6 * (TAU * q).sin() / TAU)
}

/// Where he is when the page is at `u`: the chapter, as a number, and while he
/// visits an office or a class, which one and how far he is with it.
fn clock(u: f32) -> (f32, Option<(usize, f32)>) {
    let (mut q, half) = (u, BRAKE / 2.0);
    for (i, visit) in VISITS.into_iter().zip(VISIT) {
        let stop = i as f32 + 0.5;
        let t = q - (stop - half);
        if t <= 0.0 {
            break;
        }
        if t < BRAKE {
            return (stop - half * (1.0 - t / BRAKE).powi(2), None);
        }
        if t < BRAKE + visit {
            return (stop, Some((i, (t - BRAKE) / visit)));
        }
        if t < 2.0 * BRAKE + visit {
            return (stop + half * ((t - BRAKE - visit) / BRAKE).powi(2), None);
        }
        q -= visit + BRAKE;
    }
    (q, None)
}

/// Metres of road behind him.
pub fn travelled(u: f32) -> f32 {
    along(clock(u).0)
}

/// Seen from inside: a project's story or a class.
pub struct Indoors {
    /// The number of the story or class, and how many steps of it are over.
    pub tale: usize,
    pub at: f32,
    /// 1 when nothing can be seen but the colour behind it.
    pub fade: f32,
    pub back: Rgb,
    pub low: Rgb,
}

/// The way through the door and back out, in chapters.
const WAYS: (f32, f32) = (0.42, 0.3);
/// The light on the floor of each class.
const FLOORS: [Rgb; 7] =
    [[176, 44, 76], [150, 120, 224], [236, 122, 108], [58, 140, 214], [120, 196, 120], [86, 116, 226], [240, 118, 112]];
/// The buildings with a logo.
const SIGNED: [usize; 4] = [0, 4, 6, 7];

/// A visit to a class: which one, how many chapters it lasts, and how much of
/// that is over.
fn class(u: f32) -> Option<(usize, f32, f32)> {
    let (i, p) = clock(u).1?;
    let n = CLASSES.iter().position(|c| *c == i)?;
    let long = VISIT[VISITS.iter().position(|v| *v == i)?];
    Some((n, long, p * long))
}

/// The class he sits in, if he is past the door.
pub fn inside(u: f32) -> Option<Indoors> {
    let (n, long, over) = class(u)?;
    let (since, left) = (over - WAYS.0, long - WAYS.1 - over);
    if since < 0.0 || left < 0.0 {
        return None;
    }
    let tale = SCENES[n];
    Some(Indoors {
        tale,
        at: since / (since + left) * tale::steps(tale) as f32,
        fade: 1.0 - ramp(0.0, 0.1, since.min(left)),
        back: CHAPTERS[CLASSES[n]].look.sky,
        low: FLOORS[n],
    })
}

/// The class in front of him, and how close its door is, up to 1.
fn doorway(u: f32) -> Option<(usize, f32)> {
    let (n, long, over) = class(u)?;
    Some((CLASSES[n], (over / WAYS.0).min((long - over) / WAYS.1).min(1.0)))
}

/// The chapter that is up.
pub fn chapter(u: f32) -> usize {
    clock(u).0.max(0.0) as usize
}

/// When the rickshaw reaches a landmark, if it doesn't brake there.
fn arrival(chapter: usize) -> f32 {
    let before: f32 = VISITS.iter().zip(VISIT).filter(|v| *v.0 < chapter).map(|v| v.1 + BRAKE).sum();
    chapter as f32 + 0.5 + before
}

/// The moment that shows a chapter best in a single picture.
pub fn still(chapter: usize) -> f32 {
    let q = arrival(chapter);
    if let Some(n) = CLASSES.iter().position(|v| *v == chapter) {
        // The last subject but one, or two, says most about each class.
        let (long, all) = (VISIT[VISITS.iter().position(|v| *v == chapter).unwrap_or(0)], CHAPTERS[chapter].jobs.len());
        let at = [7.76, 2.7, 2.8, 1.8, 1.8, 2.8, 0.8][n] / all as f32;
        q + BRAKE / 2.0 + WAYS.0 + at * (long - WAYS.0 - WAYS.1)
    } else if let Some(n) = VISITS.iter().position(|v| *v == chapter) {
        // The first job is done, and everybody is glad.
        let (stage, long) = (stage(chapter), VISIT[n]);
        let glad = (0..=400).map(|k| k as f32 / 400.0).find(|p| stage.beat(*p).job(0) > DONE + 0.12);
        q + BRAKE / 2.0 + long * glad.unwrap_or(0.5)
    } else if chapter + 1 == CHAPTERS.len() {
        content::RIDE
    } else {
        q
    }
}

/// How many jobs of this chapter are done, and which one he is at.
pub fn progress(u: f32, chapter: usize) -> (usize, Option<usize>) {
    let (q, visit) = clock(u);
    let all = CHAPTERS[chapter].jobs.len();
    if all == 0 {
        return (0, None);
    }
    if CLASSES.contains(&chapter) {
        return match inside(u) {
            Some(room) if visit.is_some_and(|v| v.0 == chapter) => {
                let now = (room.at as usize).min(all - 1);
                (now, Some(now))
            }
            _ => (if u > still(chapter) { all } else { 0 }, None),
        };
    }
    let (scene, p) = play(q, visit);
    if scene != chapter || p <= 0.0 {
        return (if u > arrival(chapter) + BRAKE && FINALE != chapter as f32 { all } else { 0 }, None);
    }
    let beat = stage(chapter).beat(p);
    // The last one goes on for as long as he works.
    let ended = |k: &usize| beat.job(*k) >= if chapter + 1 == CHAPTERS.len() && k + 1 == all { 2.0 } else { DONE };
    let now = match beat {
        Beat::Walk(k, _) | Beat::Work(k, _) if k < all => Some(k),
        _ => None,
    };
    ((0..all).filter(ended).count(), now)
}

const LENGTH: f32 = CHAPTERS.len() as f32 - 1.0 + LAST;
const FINALE: f32 = CHAPTERS.len() as f32 - 1.0;
/// He brakes over this many chapters.
const PARK: f32 = 0.6;
/// Things on the roof.
const CARGO: usize = 9;

/// 0 while he drives, 1 when the job is done.
fn performance(q: f32) -> f32 {
    ((q - FINALE - PARK) / (LAST - PARK - 0.1)).clamp(0.0, 1.0)
}

fn on_road(s: f32, aside: f32) -> Vec3 {
    v3(road(-s) + aside, 0.0, -s)
}

/// How a chapter is filmed, relative to the rickshaw.
#[derive(Clone, Copy)]
struct Shot {
    /// Degrees around it: 0 is behind, 90 is its right side.
    around: f32,
    away: f32,
    up: f32,
    aim: f32,
    /// Where it stands in the picture, -1..1.
    at: (f32, f32),
}

const fn shot(around: f32, away: f32, up: f32, aim: f32, x: f32, y: f32) -> Shot {
    Shot { around, away, up, aim, at: (x, y) }
}

const WIDE: [Shot; 10] = [
    shot(160.0, 5.6, 1.6, 1.2, 0.2, -0.22),
    shot(86.0, 8.6, 2.0, 1.2, 0.3, -0.34),
    shot(84.0, 8.2, 2.1, 1.2, 0.36, -0.34),
    shot(9.0, 10.0, 2.7, 1.3, 0.48, -0.36),
    shot(62.0, 17.0, 3.6, 1.2, 0.02, -0.5),
    shot(86.0, 8.6, 2.0, 1.2, 0.3, -0.34),
    shot(56.0, 17.5, 3.2, 1.2, 0.03, -0.5),
    shot(72.0, 17.0, 3.0, 1.2, 0.16, -0.5),
    shot(86.0, 8.6, 2.0, 1.2, 0.3, -0.34),
    shot(76.0, 8.6, 2.3, 1.2, 0.2, -0.36),
];
const TALL: [Shot; 10] = [
    shot(160.0, 7.8, 1.8, 1.2, 0.04, -0.27),
    shot(82.0, 12.5, 3.2, 1.2, 0.06, -0.34),
    shot(80.0, 12.5, 3.2, 1.2, 0.06, -0.34),
    shot(-3.0, 13.0, 3.3, 1.3, 0.1, -0.4),
    shot(62.0, 22.0, 4.2, 1.2, -0.45, -0.42),
    shot(82.0, 12.5, 3.2, 1.2, 0.06, -0.34),
    shot(56.0, 22.0, 3.9, 1.2, -0.42, -0.42),
    shot(74.0, 23.0, 3.6, 1.2, -0.12, -0.42),
    shot(82.0, 12.5, 3.2, 1.2, 0.06, -0.34),
    shot(76.0, 13.0, 3.0, 1.2, 0.05, -0.3),
];

/// Aside from the road, ahead of the chapter's stop, turn, size.
const PLACES: [(f32, f32, f32, f32); 10] = [
    (-14.5, -14.5, 2.3, 1.0),
    (-12.5, 1.5, 1.6, 1.0),
    (-12.5, 1.5, 1.6, 1.0),
    (0.0, 8.5, 0.0, 1.16),
    (-6.6, 6.5, 0.0, 1.0),
    (-12.5, 1.5, 1.6, 1.0),
    (-6.6, 6.5, 0.0, 1.0),
    (-6.6, 6.5, 0.0, 1.0),
    (-12.5, 1.5, 1.6, 1.0),
    (-6.7, 5.4, 0.0, 1.0),
];

/// How far along the road each landmark stands.
fn stop(i: usize) -> f32 {
    let q = if i as f32 == FINALE { FINALE + PARK } else { i as f32 + 0.5 };
    along(q) + PLACES[i].1
}

fn heading(s: f32) -> f32 {
    let way = on_road(s + 1.0, 0.0).sub(on_road(s - 1.0, 0.0));
    -way.x.atan2(-way.z)
}

/// Where a landmark stands and how it is turned.
fn site(i: usize) -> (Vec3, f32) {
    let s = stop(i);
    let yaw = match i {
        // The gate stands square to the road, the rest faces it.
        3 => heading(s),
        4.. => heading(s) + std::f32::consts::FRAC_PI_2,
        _ => PLACES[i].2,
    };
    (on_road(s, PLACES[i].0), yaw)
}

/// What he does at landmark `i`, for a rickshaw that stands at `car`.
fn performer(i: usize, car: Vec3, body: [f32; 9], yaw: f32) -> Stage {
    let (at, turned) = site(i);
    let here = Frame(at, turned);
    let place = |p: Vec3| here.put(p);
    let mut tasks: Vec<_> = work::jobs(i).into_iter().map(|j| j.task).collect();
    for t in &mut tasks {
        for p in [&mut t.spot, &mut t.rest, &mut t.press, &mut t.friend] {
            *p = place(*p);
        }
        t.seat = t.seat.map(place);
        t.keys = t.keys.map(|k| k.map(place));
        for c in &mut t.carries {
            (c.from, c.to) = (place(c.from), place(c.to));
        }
        t.facing += turned;
    }
    let ahead = apply(&turn(yaw, 0.0, 1.0), v3(0.0, 0.0, -1.0));
    let side = car.add(v3(-ahead.z, 0.0, ahead.x).scale(1.12)).add(ahead.scale(0.15));
    let returns = VISITS.contains(&i);
    // Around the nose of the rickshaw, and to an office through its door.
    let nose = side.add(ahead.scale(if returns { 5.2 } else { 3.4 }));
    let mut legs: Vec<Vec<Vec3>> = Vec::new();
    // Between two jobs he walks around the front of the furniture.
    let lane = match i {
        7 => -0.95,
        _ if returns => -0.55,
        _ => 1.35,
    };
    let front = |p: Vec3, z: f32| {
        let local = Frame(v3(0.0, 0.0, 0.0), -turned).put(p.sub(at));
        place(v3(local.x, local.y, z))
    };
    if returns {
        let door = |z: f32, y: f32| place(v3(models::DOOR.x, y, z));
        let (first, last) = (tasks[0].spot, tasks[tasks.len() - 1].spot);
        let inside = figure::bend(door(-0.3, 0.08), door(-1.5, 0.08), front(first, -1.5), first);
        legs.push(figure::bend(side, nose, door(4.0, 0.0), door(0.8, 0.04)).chain(inside).collect());
        for w in tasks.windows(2) {
            let (a, b) = (w[0].spot, w[1].spot);
            legs.push(figure::bend(a, front(a, lane), front(b, lane), b).collect());
        }
        let out = figure::bend(last, front(last, lane - 0.4), door(-1.9, 0.08), door(-0.3, 0.08));
        legs.push(out.chain(figure::bend(door(0.8, 0.04), door(4.0, 0.0), nose, side)).collect());
    } else {
        let (a, b) = (tasks[0].spot, tasks[1].spot);
        legs.push(figure::bend(side, nose, front(a, 3.0), a).collect());
        legs.push(figure::bend(a, front(a, lane), front(b, lane), b).collect());
    }
    Stage { car, body, yaw, legs, tasks }
}

/// The scene at landmark `i` with the rickshaw parked for it.
fn stage(i: usize) -> Stage {
    let s = along(if i as f32 == FINALE { FINALE + PARK } else { i as f32 + 0.5 });
    let yaw = heading(s);
    performer(i, on_road(s, 0.0), turn(yaw, 0.0, 1.0), yaw)
}

/// The landmark he works at and how far he is. For a class he stays in his
/// rickshaw, and the story goes on indoors.
fn play(q: f32, visit: Option<(usize, f32)>) -> (usize, f32) {
    visit.filter(|v| !CLASSES.contains(&v.0)).unwrap_or((CHAPTERS.len() - 1, performance(q)))
}

fn pond() -> [f32; 4] {
    let at = on_road(along(4.5) - 15.0, -8.8);
    [at.x, at.z, 4.4, 7.5]
}

pub struct RideFrame {
    /// A project's story instead of the ride. Then `q` counts its steps.
    pub tale: Option<usize>,
    /// Chapters travelled.
    pub q: f32,
    /// Metres per second, for the draught and the shaking.
    pub speed: f32,
    pub time: f32,
    /// Seconds since the horn.
    pub horn: f32,
    pub lean: (f32, f32),
    /// The part of the window that shows the ride, 0 at the top.
    pub band: (f32, f32),
    /// Where the text ends, 0 at the top.
    pub text: f32,
}

type Color = [f32; 3];

/// The light at one moment, mixed from two chapters.
struct Mood {
    sky: Color,
    haze: Color,
    grass: Color,
    path: Color,
    water: Color,
    disc: Color,
    light: Color,
    shade: Color,
    night: f32,
    rays: f32,
}

fn unit(c: Rgb) -> Color {
    c.map(|v| v as f32 / 255.0)
}

/// The two chapters around `q` and the share of the second.
fn between(q: f32) -> (usize, usize, f32) {
    let x = (q - 0.5).clamp(0.0, CHAPTERS.len() as f32 - 1.0);
    let from = (x as usize).min(CHAPTERS.len() - 2);
    (from, from + 1, x - from as f32)
}

fn mood(q: f32) -> Mood {
    let (a, b, t) = between(q);
    let (a, b, t) = (&CHAPTERS[a].look, &CHAPTERS[b].look, ramp(0.25, 0.8, t));
    let mix = |a: f32, b: f32| a + (b - a) * t;
    let blend = |a: Color, b: Color| [mix(a[0], b[0]), mix(a[1], b[1]), mix(a[2], b[2])];
    // Halfway between two day skies there is haze, not grey.
    let bright = 0.75 * 4.0 * t * (1.0 - t) * (1.0 - a.night);
    let haze = blend(unit(a.haze), unit(b.haze));
    let sky = blend(unit(a.sky), unit(b.sky));
    Mood {
        sky: [0, 1, 2].map(|i| sky[i] + (haze[i] - sky[i]) * bright),
        haze,
        grass: blend(unit(a.grass), unit(b.grass)),
        path: blend(unit(a.path), unit(b.path)),
        water: blend(unit(a.water), unit(b.water)),
        disc: blend(unit(a.sun), unit(b.sun)),
        light: blend(a.light, b.light),
        shade: blend(a.shade, b.shade),
        night: mix(a.night, b.night),
        rays: mix(a.rays, b.rays),
    }
}

/// The colour of the sky behind the menu bar and the text.
pub fn sky(u: f32) -> Rgb {
    mood(clock(u).0).sky.map(|v| (v * 255.0).round() as u8)
}

/// Where the camera is, what it looks at, where that is in the picture, and
/// how much it enlarges.
#[derive(Clone, Copy)]
pub struct Look {
    pub eye: Vec3,
    pub aim: Vec3,
    pub at: (f32, f32),
    pub zoom: f32,
}

impl Look {
    pub fn mix(self, o: Look, t: f32) -> Look {
        let m = |a: f32, b: f32| a + (b - a) * t;
        let go = |a: Vec3, b: Vec3| a.add(b.sub(a).scale(t));
        Look {
            eye: go(self.eye, o.eye),
            aim: go(self.aim, o.aim),
            at: (m(self.at.0, o.at.0), m(self.at.1, o.at.1)),
            zoom: m(self.zoom, o.zoom),
        }
    }
}

/// From the road through the door of a class.
fn enter(i: usize, t: f32, aspect: f32, outside: Look) -> Look {
    let (at, turned) = site(i);
    let here = Frame(at, turned);
    let tall = aspect < 1.1;
    // The university has steps and columns, the training centre a glass door.
    let (eye, aim) = if i == 0 && tall {
        (v3(0.0, 3.0, 14.0), v3(0.0, 5.4, 0.0))
    } else if i == 0 {
        (v3(0.0, 2.8, 12.2), v3(0.0, 3.7, 0.0))
    } else if [1, 5, 8].contains(&i) {
        // Up to the ink bottle, the medicine or the market stall.
        (v3(0.0, 2.6, if tall { 10.5 } else { 6.4 }), v3(0.0, if tall { 3.0 } else { 2.0 }, 0.0))
    } else if i == 2 {
        // Through the scanner's frame into the sick leaf.
        (v3(0.0, 3.2, if tall { 10.5 } else { 4.6 }), v3(0.0, if tall { 3.8 } else { 3.2 }, 0.0))
    } else if i == 3 {
        // Under the gate of books.
        (v3(0.0, 2.5, if tall { 5.4 } else { 4.4 }), v3(0.0, 2.6, -6.0))
    } else {
        (v3(models::DOOR.x, 1.75, 2.6), v3(models::DOOR.x, 1.5, -2.0))
    };
    let door =
        Look { eye: here.put(eye), aim: here.put(aim), at: if tall { (0.0, -0.2) } else { (0.3, -0.08) }, zoom: 1.0 };
    let look = outside.mix(door, ramp(0.0, 1.0, t));
    let aside = if i == 0 { 3.4 } else { 5.6 } * (ramp(0.0, 1.0, t) * std::f32::consts::PI).sin();
    Look { eye: look.eye.add(here.put(v3(aside, 0.0, 0.0)).sub(at)), ..look }
}

/// Goes with him from the road to each job, and close to what he does there.
fn watch(i: usize, p: f32, aspect: f32, outside: Look, lean: (f32, f32)) -> Look {
    let (at, turned) = site(i);
    let here = Frame(at, turned);
    let jobs = work::jobs(i);
    let view = |k: usize, close: f32| {
        let View { eye, aim, at, close: detail, zoom } = if aspect < 1.1 { jobs[k].tall } else { jobs[k].wide };
        let eye = here.put(eye.add(v3(lean.0 * 3.0, lean.1, 0.0)));
        let far = Look { eye, aim: here.put(aim), at, zoom: 1.0 };
        far.mix(Look { aim: here.put(detail), zoom, ..far }, close)
    };
    // Between the road and the office it swings ahead, clear of the rickshaw.
    let swing = |from: Look, to: Look, t: f32| {
        let look = from.mix(to, t);
        let aside = here.put(v3(5.6 * (t * std::f32::consts::PI).sin(), 0.0, 0.0)).sub(at);
        Look { eye: look.eye.add(aside), ..look }
    };
    match stage(i).beat(p) {
        Beat::Out(_) | Beat::In(_) => outside,
        Beat::Walk(0, t) => swing(outside, view(0, 0.0), ramp(0.2, 1.0, t)),
        Beat::Walk(k, t) if k < jobs.len() => view(k - 1, 0.0).mix(view(k, 0.0), ramp(0.0, 1.0, t)),
        Beat::Walk(k, t) => swing(view(k - 1, 0.0), outside, ramp(0.0, 0.8, t)),
        Beat::Work(k, t) => {
            // The last picture of all stays close.
            let leaves = if i as f32 == FINALE && k + 1 == jobs.len() { 0.0 } else { ramp(0.68, 0.82, t) };
            view(k, ramp(0.06, 0.24, t) * (1.0 - leaves))
        }
    }
}

struct Camera {
    eye: Vec3,
    right: Vec3,
    up: Vec3,
    back: Vec3,
    lens: (f32, f32),
    at: (f32, f32),
}

impl Camera {
    fn new(u: f32, aspect: f32, lean: (f32, f32)) -> Self {
        let (q, visit) = clock(u);
        let shots = if aspect >= 1.1 { &WIDE } else { &TALL };
        let (a, b, t) = between(q);
        let (a, b, t) = (shots[a], shots[b], ramp(0.42, 1.0, t));
        let mix = |a: f32, b: f32| a + (b - a) * t;
        let s = along(q);
        let car = on_road(s, 0.0);
        let (scene, play) = play(q, visit);
        let frame = Shot {
            around: mix(a.around, b.around),
            away: mix(a.away, b.away),
            up: mix(a.up, b.up),
            aim: mix(a.aim, b.aim),
            at: (mix(a.at.0, b.at.0), mix(a.at.1, b.at.1)),
        };
        let angle = frame.around.to_radians() + lean.0;
        // The camera follows the bends of the road too, so it never cuts a corner.
        let there = s - angle.cos() * frame.away;
        let way = on_road(there + 1.0, 0.0).sub(on_road(there - 1.0, 0.0)).normalize();
        let eye = on_road(there, 0.0).add(v3(-way.z, 0.0, way.x).scale(angle.sin() * frame.away)).add(v3(
            0.0,
            (frame.up + lean.1).max(0.5),
            0.0,
        ));
        let aim = car.add(v3(0.0, frame.aim, 0.0));
        let outside = Look { eye, aim, at: frame.at, zoom: 1.0 };
        let look = match doorway(u) {
            Some((i, t)) => enter(i, t, aspect, outside),
            None if play > 0.0 => watch(scene, play, aspect, outside, lean),
            None => outside,
        };
        Camera::through(look, aspect)
    }

    fn through(look: Look, aspect: f32) -> Self {
        let back = look.eye.sub(look.aim).normalize();
        let right = v3(0.0, 1.0, 0.0).cross(back).normalize();
        let narrow = 0.40;
        let lens = look.zoom / narrow;
        Camera {
            eye: look.eye,
            right,
            up: back.cross(right),
            back,
            lens: (lens / aspect, lens),
            at: (look.at.0, look.at.1 + if aspect < 1.1 { 0.07 } else { 0.0 }),
        }
    }

    /// View and projection in one matrix, column by column.
    fn matrix(&self) -> [f32; 16] {
        let (near, far) = (0.3, 260.0);
        let (deep, shift) = ((far + near) / (near - far), 2.0 * far * near / (near - far));
        let (r, u, b, e) = (self.right, self.up, self.back, self.eye);
        let column = |r: f32, u: f32, b: f32, last: f32| {
            [self.lens.0 * r - self.at.0 * b, self.lens.1 * u - self.at.1 * b, deep * b + last, -b]
        };
        let columns = [
            column(r.x, u.x, b.x, 0.0),
            column(r.y, u.y, b.y, 0.0),
            column(r.z, u.z, b.z, 0.0),
            column(-r.dot(e), -u.dot(e), -b.dot(e), shift),
        ];
        let mut m = [0.0; 16];
        for (i, c) in columns.iter().enumerate() {
            m[i * 4..i * 4 + 4].copy_from_slice(c);
        }
        m
    }

    fn ray(&self, (x, y): (f32, f32)) -> Vec3 {
        let (x, y) = ((x - self.at.0) / self.lens.0, (y - self.at.1) / self.lens.1);
        self.right.scale(x).add(self.up.scale(y)).sub(self.back).normalize()
    }

    /// A direction to a place in the picture, if it lies ahead.
    fn see(&self, way: Vec3) -> Option<(f32, f32)> {
        let deep = -way.dot(self.back);
        (deep > 0.05).then(|| {
            (way.dot(self.right) / deep * self.lens.0 + self.at.0, way.dot(self.up) / deep * self.lens.1 + self.at.1)
        })
    }

    fn horizon(&self) -> f32 {
        self.at.1 + self.lens.1 * self.back.y / self.up.y
    }

    /// Where a point of the picture touches the ground.
    fn touch(&self, at: (f32, f32)) -> Option<Vec3> {
        let way = self.ray(at);
        let mut t = -self.eye.y / way.y.min(-1e-3);
        for _ in 0..6 {
            // The ground falls away with distance, so the ray lands further out.
            let drop = BEND * t * t * (way.x * way.x + way.z * way.z);
            t = (self.eye.y + drop) / -way.y.min(-1e-3);
        }
        let p = self.eye.add(way.scale(t));
        (way.y < 0.0 && t.is_finite() && t < 60.0).then_some(v3(p.x, 0.0, p.z))
    }
}

struct Solid {
    shape: WebGlVertexArrayObject,
    count: i32,
}

/// Many copies of one plant, in order along the road.
struct Bed {
    solid: Solid,
    copies: WebGlBuffer,
    along: Vec<f32>,
    kind: Plant,
}

/// Where each copy stands along the road, and its bytes.
type Copies = Vec<(f32, Vec<u8>)>;
const COPY: i32 = 36;
/// Draws one thing: its matrix, its place, and how far it has grown.
type Draw<'a> = &'a dyn Fn(&Solid, &[f32; 16], [f32; 4], [f32; 4]);
/// Draws one thing in a colour of its own.
type Dyed<'a> = &'a dyn Fn(&Solid, &[f32; 16], Rgb);

fn copy(at: Vec3, yaw: f32, grow: [f32; 4], [r, g, b]: Rgb) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(COPY as usize);
    for v in [at.x, at.y, at.z, yaw].into_iter().chain(grow) {
        bytes.extend(v.to_le_bytes());
    }
    bytes.extend([r, g, b, 255]);
    bytes
}

struct Target {
    size: (i32, i32),
    many: WebGlFramebuffer,
    one: WebGlFramebuffer,
    picture: WebGlTexture,
    ink: WebGlRenderbuffer,
    depth: WebGlRenderbuffer,
}

pub struct Ride {
    /// No vertex data at all. The sky needs none, and must not depend on what
    /// the particles left behind: a visitor can land here before they appear.
    nothing: WebGlVertexArrayObject,
    solid: Program,
    sky: Program,
    ground: Solid,
    rickshaw: Solid,
    wheel: Solid,
    cargo: Vec<Solid>,
    landmarks: Vec<Solid>,
    /// The parts of the driver and what he carries.
    parts: Vec<(Part, Solid)>,
    /// A wing of a door, and the signs.
    door: Solid,
    signs: Vec<Solid>,
    things: Vec<Solid>,
    shows: Vec<Solid>,
    lines: Vec<Solid>,
    /// The light of a running PC, the lamp of a printer, a page, a cable.
    alive: Solid,
    signals: [Solid; 2],
    sheet: Solid,
    link: Solid,
    fan: Solid,
    puff: Solid,
    spark: Solid,
    bouquet: Solid,
    beds: Vec<Bed>,
    /// Flowers planted by the visitor.
    gifts: Bed,
    planted: usize,
    target: Option<Target>,
    /// The stages of the projects' stories, and the faces with an app on them.
    props: Vec<Solid>,
    faces: Vec<(Prop, Solid)>,
    /// Phones skip the shadows of small flowers.
    small: bool,
}

const SOLID: [&str; 19] = [
    "uModel", "uView", "uEye", "uSun", "uCar", "uTime", "uHead", "uGust", "uMode", "uLight", "uShade", "uHaze",
    "uGrass", "uPath", "uWater", "uPond", "uNight", "uDot", "uFloor",
];
const SKY: [&str; 11] =
    ["uPicture", "uTop", "uHaze", "uDisc", "uSunAt", "uView", "uPart", "uDot", "uText", "uSide", "uFade"];

fn solid(gl: &Gl, mesh: &Mesh) -> Result<Solid, JsValue> {
    let shape = gl.create_vertex_array().ok_or("no vertex array")?;
    let buffer = gl.create_buffer().ok_or("no buffer")?;
    gl.bind_vertex_array(Some(&shape));
    gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&buffer));
    let (vertices, order) = mesh.indexed();
    gl.buffer_data_with_u8_array(Gl::ARRAY_BUFFER, &vertices, Gl::STATIC_DRAW);
    let corners = gl.create_buffer().ok_or("no buffer")?;
    gl.bind_buffer(Gl::ELEMENT_ARRAY_BUFFER, Some(&corners));
    let bytes: Vec<u8> = order.iter().flat_map(|i| i.to_le_bytes()).collect();
    gl.buffer_data_with_u8_array(Gl::ELEMENT_ARRAY_BUFFER, &bytes, Gl::STATIC_DRAW);
    for slot in 0..3 {
        gl.enable_vertex_attrib_array(slot);
    }
    gl.vertex_attrib_pointer_with_i32(0, 3, Gl::FLOAT, false, STRIDE, 0);
    gl.vertex_attrib_pointer_with_i32(1, 3, Gl::BYTE, true, STRIDE, 12);
    gl.vertex_attrib_pointer_with_i32(2, 4, Gl::UNSIGNED_BYTE, true, STRIDE, 16);
    gl.bind_vertex_array(None);
    Ok(Solid { shape, count: mesh.len() as i32 })
}

fn bed(gl: &Gl, kind: Plant, mut copies: Copies) -> Result<Bed, JsValue> {
    let solid = solid(gl, &models::plant(kind))?;
    copies.sort_by(|a, b| a.0.total_cmp(&b.0));
    let buffer = gl.create_buffer().ok_or("no buffer")?;
    gl.bind_vertex_array(Some(&solid.shape));
    gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&buffer));
    let bytes: Vec<u8> = copies.iter().flat_map(|c| c.1.iter().copied()).collect();
    gl.buffer_data_with_u8_array(Gl::ARRAY_BUFFER, &bytes, Gl::DYNAMIC_DRAW);
    for slot in 6..9 {
        gl.enable_vertex_attrib_array(slot);
        gl.vertex_attrib_divisor(slot, 1);
    }
    gl.bind_vertex_array(None);
    Ok(Bed { solid, copies: buffer, along: copies.iter().map(|c| c.0).collect(), kind })
}

const BLOOMS: [(Plant, [Rgb; 3]); 4] = [
    (Plant::Marigold, [[255, 138, 20], [255, 190, 30], [255, 104, 30]]),
    (Plant::Daisy, [[255, 246, 236], [255, 150, 186], [255, 214, 70]]),
    (Plant::Hibiscus, [[232, 24, 62], [255, 92, 120], [255, 120, 60]]),
    (Plant::Kash, [[255, 250, 240], [255, 238, 220], [255, 226, 214]]),
];

/// Decides what grows where. The same garden every time.
fn garden(small: bool) -> Vec<(Plant, Copies)> {
    let mut random = Random(0x51_7E_AD_01);
    let end = along(LENGTH) + 80.0;
    let mut beds: Vec<(Plant, Copies)> = PLANTS.iter().map(|p| (*p, Vec::new())).collect();
    let mut put = |kind: Plant, s: f32, at: Vec3, yaw: f32, grow: [f32; 4], tint: Rgb| {
        if let Some(bed) = beds.iter_mut().find(|b| b.0 == kind) {
            bed.1.push((s, copy(at, yaw, grow, tint)));
        }
    };
    let pond = pond();
    let wet =
        |p: Vec3, edge: f32| ((p.x - pond[0]) / pond[2]).powi(2) + ((p.z - pond[1]) / pond[3]).powi(2) < edge * edge;
    // Keep clear of buildings, and of the lane the camera flies along.
    let taken = |p: Vec3, room: f32| {
        // Offices keep their floor, their path and the view through the glass free.
        let office = SIGNED.iter().any(|i| {
            let (at, yaw) = site(*i);
            let p = apply(&turn(-yaw, 0.0, 1.0), p.sub(at));
            p.x.abs() < 5.4 && p.z > -6.2 && p.z < 3.0
        });
        office
            || (0..PLACES.len()).filter(|i| *i != 3).any(|i| {
                let d = p.sub(on_road(stop(i) + if i as f32 == FINALE { 1.2 } else { 0.0 }, PLACES[i].0));
                d.dot(d) < room * room
            })
    };

    let mut s = -45.0;
    while s < end {
        s += if small { 0.13 } else { 0.066 };
        let side = if random.unit() < 0.56 { -1.0 } else { 1.0 };
        let aside = side * (2.75 + random.unit().powf(1.9) * 17.0);
        let at = on_road(s, aside);
        if wet(at, 1.12) || taken(at, 4.5) {
            continue;
        }
        let (yaw, seed) = (random.unit() * TAU, random.unit());
        // Plants keep company: each stretch of road has its own flower.
        let stretch = ((s + side * 9.0 + 200.0) / 6.5) as usize;
        let (kind, tints) = BLOOMS[(stretch * 7 + stretch / 3) % 4];
        let size = 0.95 + 0.6 * random.unit();
        let tall = kind == Plant::Kash;
        let open = (s - stop(9)).abs() < 14.0;
        if random.unit() < 0.4 || (tall && open) || (tall && side > 0.0) || (tall && aside > -4.0) {
            let tint = if random.unit() < 0.5 { [52, 150, 66] } else { [112, 190, 70] };
            put(Plant::Grass, s, at, yaw, [size * 1.25, s, seed, 0.9], tint);
        } else {
            let tint = tints[(random.unit() * 2.99) as usize];
            put(kind, s, at, yaw, [size, s, seed, 1.0], tint);
        }
    }

    let mut s = -70.0;
    while s < end + 60.0 {
        s += 3.6;
        let side = if random.unit() < 0.62 { -1.0 } else { 1.0 };
        let aside = side * (if side < 0.0 { 11.0 } else { 19.0 } + random.unit() * 24.0);
        let at = on_road(s, aside);
        if !wet(at, 1.5) && !taken(at, 13.0) {
            let (yaw, seed, size) = (random.unit() * TAU, random.unit(), 0.8 + 0.5 * random.unit());
            if random.unit() < 0.52 {
                let tint =
                    [[232, 48, 40], [255, 92, 48], [240, 60, 96], [255, 170, 40]][(random.unit() * 3.99) as usize];
                put(Plant::Flame, s, at, yaw, [size, s - 22.0, seed, 0.12], tint);
            } else {
                put(Plant::Palm, s, at, yaw, [size, s - 22.0, seed, 0.16], [0, 0, 0]);
            }
        }
    }

    let mut s = -120.0;
    while s < end + 160.0 {
        s += 11.0;
        for side in [-1.0f32, 1.0] {
            let at = v3(side * (52.0 + random.unit() * 34.0), 0.0, -s);
            let tint = [[60, 150, 92], [40, 122, 96], [98, 170, 84]][(random.unit() * 2.99) as usize];
            put(Plant::Hill, s, at, 0.0, [15.0 + random.unit() * 13.0, -1e4, 0.0, 0.0], tint);
        }
        let x = (random.unit() - 0.5) * 170.0;
        let high = 21.0 + random.unit() * 16.0;
        put(
            Plant::Cloud,
            s,
            v3(x, high, -s),
            random.unit() * 0.8,
            [1.1 + random.unit(), -1e4, 0.0, 0.0],
            [255, 250, 244],
        );
    }

    for _ in 0..34 {
        let (a, r) = (random.unit() * TAU, random.unit().sqrt() * 0.84);
        let at = v3(pond[0] + a.cos() * r * pond[2], 0.0, pond[1] + a.sin() * r * pond[3]);
        let tint = if random.unit() < 0.6 { [255, 246, 250] } else { [255, 128, 170] };
        put(Plant::Lily, -at.z, at, a, [0.8 + random.unit() * 0.5, -at.z - 4.0, 0.0, 0.0], tint);
    }
    for _ in 0..90 {
        let s = random.unit() * 62.0 - 24.0;
        let aside = (random.unit() - 0.5) * 22.0;
        let at = on_road(s, aside).add(v3(0.0, 0.4 + random.unit() * 2.6, 0.0));
        put(Plant::Firefly, s, at, 0.0, [1.0, -1e4, random.unit(), 1.2], [0, 0, 0]);
    }
    beds
}

/// Flat ground, finely divided so that it can bend.
fn ground() -> Mesh {
    let edge = |i: i32| {
        // Finer near the camera.
        let t = i as f32 / 30.0;
        t.signum() * (t.abs() * 34.0 + t.abs().powi(4) * 180.0)
    };
    let rows: Vec<Vec<Vec3>> = (-30..=30).map(|i| (-30..=30).map(|j| v3(edge(j), 0.0, edge(i))).collect()).collect();
    let mut m = Mesh::new();
    m.sheet(&rows, false, crate::mesh::TINTED);
    m
}

pub fn tilt(a: f32) -> [f32; 9] {
    let (s, c) = a.sin_cos();
    [c, s, 0.0, -s, c, 0.0, 0.0, 0.0, 1.0]
}

fn model(m: [f32; 9], at: Vec3) -> [f32; 16] {
    [m[0], m[1], m[2], 0.0, m[3], m[4], m[5], 0.0, m[6], m[7], m[8], 0.0, at.x, at.y, at.z, 1.0]
}

fn apply(m: &[f32; 9], p: Vec3) -> Vec3 {
    v3(m[0] * p.x + m[3] * p.y + m[6] * p.z, m[1] * p.x + m[4] * p.y + m[7] * p.z, m[2] * p.x + m[5] * p.y + m[8] * p.z)
}

/// 0 to 1 with a bounce.
pub fn spring(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (-6.0 * t).exp() * (9.5 * t).cos()
}

/// Lays a thing that stands one metre tall along `way`.
fn beam(at: Vec3, way: Vec3) -> [f32; 16] {
    let y = way.normalize();
    let x = y.cross(if y.x.abs() > 0.8 { v3(0.0, 0.0, 1.0) } else { v3(1.0, 0.0, 0.0) }).normalize();
    let z = x.cross(y);
    model([x.x, x.y, x.z, way.x, way.y, way.z, z.x, z.y, z.z], at)
}

const STILL: [f32; 16] = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];

/// Builds the ride piece by piece, so no single frame has to wait for it all.
#[derive(Default)]
pub struct Builder {
    small: bool,
    programs: Vec<Program>,
    drafts: Vec<Draft>,
    plan: Option<Vec<(Plant, Copies)>>,
    beds: Vec<Bed>,
    solids: Vec<Solid>,
}

/// Every model that is not a plant, in the order the ride takes them.
const MODELS: usize =
    3 + CARGO + CHAPTERS.len() + PARTS.len() + THINGS.len() + SHOWS.len() + LINES + SINGLES + PROPS.len();

/// The door, the signs, and nine small things.
const SINGLES: usize = 1 + SIGNED.len() + 9;

fn piece(i: usize) -> Mesh {
    let (cargo, landmarks) = (3, 3 + CARGO);
    let parts = landmarks + CHAPTERS.len();
    let props = parts + PARTS.len();
    match i {
        0 => ground(),
        1 => models::rickshaw(),
        2 => models::wheel(),
        i if i < landmarks => models::cargo(i - cargo),
        i if i < parts => models::landmark(i - landmarks),
        i if i < props => person::body(PARTS[i - parts]),
        i if i < props + THINGS.len() => models::thing(THINGS[i - props]),
        i if i < props + THINGS.len() + SHOWS.len() => models::show(SHOWS[i - props - THINGS.len()]),
        i => match i - props - THINGS.len() - SHOWS.len() {
            i if i < LINES => models::line(i),
            i => match i - LINES {
                0 => models::door(),
                i @ 1..=4 => models::sign(SIGNED[i - 1]),
                5 => models::alive(),
                6 => models::signal(false),
                7 => models::signal(true),
                8 => models::sheet(),
                9 => models::link(),
                10 => models::fan(),
                11 => models::puff(),
                12 => models::spark(),
                13 => models::bouquet(),
                i => props::prop(PROPS[i - SINGLES]),
            },
        },
    }
}

impl Builder {
    pub fn new(small: bool) -> Self {
        Builder { small, ..Self::default() }
    }

    /// Makes one more piece, and hands over the ride after the last.
    pub fn step(&mut self, gl: &Gl) -> Result<Option<Ride>, JsValue> {
        let Some(plan) = &mut self.plan else {
            // The driver prepares both programs while the models are made.
            if self.drafts.is_empty() {
                self.drafts.push(begin(gl, include_str!("shaders/sky.vert"), include_str!("shaders/sky.frag"))?);
                self.drafts.push(begin(gl, include_str!("shaders/ride.vert"), include_str!("shaders/ride.frag"))?);
            } else {
                self.plan = Some(garden(self.small));
            }
            return Ok(None);
        };
        if let Some((kind, copies)) = plan.pop() {
            self.beds.push(bed(gl, kind, copies)?);
            return Ok(None);
        }
        if self.solids.len() < MODELS {
            self.solids.push(solid(gl, &piece(self.solids.len()))?);
            return Ok(None);
        }
        if let Some(draft) = self.drafts.pop() {
            let names: &[&str] = if self.programs.is_empty() { &SOLID } else { &SKY };
            self.programs.push(Program::new(gl, draft, names)?);
            return Ok(None);
        }
        let mut solids = std::mem::take(&mut self.solids).into_iter();
        let mut programs = std::mem::take(&mut self.programs).into_iter();
        let mut next = || solids.next().ok_or("a model is missing");
        let nothing = (0..PLANTED).map(|_| (0.0, copy(v3(0.0, -90.0, 0.0), 0.0, PLAIN, [0; 3]))).collect();
        Ok(Some(Ride {
            nothing: gl.create_vertex_array().ok_or("no vertex array")?,
            solid: programs.next().ok_or("no program")?,
            sky: programs.next().ok_or("no program")?,
            ground: next()?,
            rickshaw: next()?,
            wheel: next()?,
            cargo: (0..CARGO).map(|_| next()).collect::<Result<_, _>>()?,
            landmarks: (0..CHAPTERS.len()).map(|_| next()).collect::<Result<_, _>>()?,
            parts: PARTS.iter().map(|p| Ok((*p, next()?))).collect::<Result<_, &str>>()?,
            things: THINGS.iter().map(|_| next()).collect::<Result<_, _>>()?,
            shows: SHOWS.iter().map(|_| next()).collect::<Result<_, _>>()?,
            lines: (0..LINES).map(|_| next()).collect::<Result<_, _>>()?,
            door: next()?,
            signs: SIGNED.iter().map(|_| next()).collect::<Result<_, _>>()?,
            alive: next()?,
            signals: [next()?, next()?],
            sheet: next()?,
            link: next()?,
            fan: next()?,
            puff: next()?,
            spark: next()?,
            bouquet: next()?,
            props: PROPS.iter().map(|_| next()).collect::<Result<_, _>>()?,
            faces: PROPS
                .iter()
                .filter_map(|p| Some((*p, props::face(*p)?)))
                .map(|(p, mesh)| Ok((p, solid(gl, &mesh)?)))
                .collect::<Result<_, JsValue>>()?,
            beds: std::mem::take(&mut self.beds),
            gifts: bed(gl, Plant::Hibiscus, nothing)?,
            planted: 0,
            target: None,
            small: self.small,
        }))
    }
}

impl Ride {
    /// Plants a few flowers where the visitor pointed. Says if it was the rickshaw.
    pub fn touch(&mut self, gl: &Gl, f: &RideFrame, aspect: f32, at: (f32, f32)) -> bool {
        if inside(f.q).is_some() {
            return false;
        }
        let camera = Camera::new(f.q, aspect, f.lean);
        let car = on_road(travelled(f.q), 0.0).add(v3(0.0, 1.1, 0.0));
        let way = camera.ray(at);
        let to = car.sub(camera.eye);
        let miss = to.sub(way.scale(to.dot(way)));
        if miss.dot(miss) < 1.2 {
            return true;
        }
        let Some(spot) = camera.touch(at) else { return false };
        let mut random = Random(0x1234_5678 ^ (self.planted as u32 + 1).wrapping_mul(0x9E37_79B9));
        gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&self.gifts.copies));
        for i in 0..7 {
            let (a, r) = (i as f32 * 0.9 + random.unit(), if i == 0 { 0.0 } else { 0.35 + random.unit() * 0.5 });
            let p = spot.add(v3(a.cos() * r, 0.0, a.sin() * r));
            let tint =
                [[232, 24, 62], [255, 92, 140], [255, 196, 40], [255, 246, 236]][(random.unit() * 3.99) as usize];
            let grow = [1.2 + random.unit() * 0.8, f.time + i as f32 * 0.07, random.unit(), 1.0];
            let place = (self.planted % PLANTED) as i32 * COPY;
            gl.buffer_sub_data_with_i32_and_u8_array(Gl::ARRAY_BUFFER, place, &copy(p, a * 2.0, grow, tint));
            self.planted += 1;
        }
        false
    }

    /// Everything that changes where he works: parts, screens, cables, and the
    /// people who wait. `act` is what he does here, if this is where he is.
    fn scene(&self, i: usize, one: Draw, dyed: Dyed, act: Option<&Act>, time: f32, q: f32) {
        let (head, passed) = (along(q) + 25.0, q > i as f32 + 0.5);
        let (at, yaw) = site(i);
        let here = Frame(at, yaw);
        let jobs = work::jobs(i);
        // Whole while it stands on the ground: it wakes with its landmark.
        let awake = [1.0, stop(i) - 32.0, 0.0, 0.0];
        let put = |solid: &Solid, f: Frame| one(solid, &STILL, [f.0.x, f.0.y, f.0.z, f.1], awake);
        let far = |k: usize| act.map_or(if passed { 1.0 } else { 0.0 }, |a| a.beat.job(k));
        let done = |k: usize| far(k) >= DONE;
        let show = |kind: Show, f: Frame| {
            if let Some(n) = SHOWS.iter().position(|s| *s == kind) {
                put(&self.shows[n], f);
            }
        };

        let mut held = Vec::new();
        for (k, job) in jobs.iter().enumerate() {
            let t = far(k);
            for ((kind, turned), c) in job.things.iter().zip(&job.task.carries) {
                let place = match act {
                    Some(a) if t >= c.take && t < c.put => a.grip,
                    _ => here.put(if t < c.take { c.from } else { c.to }),
                };
                if let Some(n) = THINGS.iter().position(|s| s == kind) {
                    put(&self.things[n], Frame(place, yaw + turned));
                }
                held.push((*kind, place));
            }
            // A few sparks when it comes back to life.
            let since = (t - DONE) / 0.14;
            if act.is_some() && (0.0..1.0).contains(&since) && job.task.seat.is_none() {
                let from = here.put(job.task.press);
                for k in 0..16 {
                    let (s, c) = (k as f32 * 2.4).sin_cos();
                    let fly = v3(c * 0.3, 0.12 + 0.3 * (k as f32 * 0.618).fract(), s * 0.3).scale(since.sqrt());
                    let size = [0.45 * (1.0 - since), PLAIN[1], 0.0, 0.0];
                    one(&self.spark, &model(turn(0.0, 0.0, 1.0), from.add(fly)), [0.0; 4], size);
                }
            }
        }

        let bench = here.within((work::bench(i).0, work::bench(i).1));
        let screen = bench.within(models::MONITOR);
        {
            let table = if i == 7 { here.within(models::REPAIRS) } else { bench };
            let tower = table.within(models::TOWER);
            let runs = done(0);
            for fan in models::FANS {
                let spin = if runs { time * 15.0 } else { 0.4 };
                let axis = tower.put(fan);
                one(&self.fan, &model(times(turn(tower.1, 0.0, 1.0), tilt(spin)), axis), [0.0; 4], PLAIN);
            }
            if runs {
                put(&self.alive, tower);
            } else if far(0) < 0.3 {
                for k in 0..5 {
                    let u = (time * 0.3 + k as f32 / 5.0).fract();
                    let rise = v3((k as f32 * 2.1 + u * 3.0).sin() * 0.06, 0.48 + u * 0.55, 0.0);
                    let size = (0.05 + u * 0.22) * (1.0 - u * u);
                    one(&self.puff, &model(turn(0.0, 0.0, 1.0), tower.put(rise)), [0.0; 4], [size, PLAIN[1], 0.0, 0.0]);
                }
            }
        }
        match i {
            4 => {
                show(if done(0) { Show::Desk } else { Show::Dead }, screen);
                let copier = here.within(models::COPIER);
                let blink = !done(1) && (time * 1.6).fract() > 0.6;
                if !blink {
                    put(&self.signals[done(1) as usize], copier);
                }
                // Page after page slides into the tray.
                let pages = if done(1) { ((far(1) - DONE) * 26.0).clamp(0.0, 5.0) } else { 0.0 };
                for n in 0..pages.ceil() as usize {
                    let slide = 1.0 - ramp(0.0, 1.0, pages - n as f32);
                    let rest = models::TRAY.add(v3(0.06 - 0.3 * slide, n as f32 * 0.007, 0.0));
                    put(&self.sheet, copier.within((rest, (n as f32 * 1.7).sin() * 0.05)));
                }
            }
            7 => {
                show(if done(4) { Show::Open } else { Show::Locked }, screen);
                if done(5) {
                    let mount = here.within(models::WALL).within((models::MOUNT, 0.0));
                    let size = 1.0 + 0.08 * (time * 3.0).sin();
                    if let Some(n) = SHOWS.iter().position(|s| *s == Show::Waves) {
                        let place = [mount.0.x, mount.0.y, mount.0.z, mount.1];
                        one(&self.shows[n], &STILL, place, [size, awake[1], 0.0, 0.0]);
                    }
                }
                let state = [Show::Down, Show::Half, Show::Well][done(3) as usize + done(5) as usize];
                let dash = here.within((models::DASH, 0.0));
                if let Some(n) = SHOWS.iter().position(|s| *s == state) {
                    one(&self.shows[n], &STILL, [dash.0.x, dash.0.y, dash.0.z, dash.1], [1.6, awake[1], 0.0, 0.0]);
                }
                let cabinet = here.within(models::SWITCH);
                for (kind, plug) in &held {
                    let (root, tint) = match kind {
                        Thing::OldPlug => (v3(-0.27, 0.62, 0.36), [170, 110, 60]),
                        Thing::NewPlug => (v3(0.2, 0.62, 0.36), [40, 130, 255]),
                        _ => continue,
                    };
                    let tail = plug.add(apply(&turn(cabinet.1, 0.0, 1.0), v3(0.0, -0.005, 0.055)));
                    for w in work::rope(cabinet.put(root), tail).windows(2) {
                        let d = w[1].sub(w[0]);
                        dyed(&self.link, &beam(w[0], d), tint);
                    }
                }
            }
            _ => {
                if done(0) {
                    show(Show::Code, screen);
                    // He writes as long as he sits there; then the cursor blinks.
                    let written = (ramp(0.08, 0.85, far(1)) * LINES as f32) as usize;
                    for line in self.lines.iter().take(written) {
                        put(line, screen);
                    }
                    let open = head - 9.0 * ((far(1) - 0.1) * 2.0).clamp(0.0, 1.0);
                    if far(1) > 0.1 {
                        one(&self.bouquet, &STILL, [at.x, at.y, at.z, yaw], [1.0, open, 0.0, 0.4]);
                    }
                } else {
                    show(Show::Dead, screen);
                }
            }
        }

        // The people who wait for him.
        for client in work::clients(i) {
            let mut mate = client.mate;
            for p in [&mut mate.at, &mut mate.screen] {
                *p = here.put(*p);
            }
            mate.keys = mate.keys.map(|k| here.put(k));
            mate.facing += yaw;
            let watched = act.map_or(mate.screen, |a| if far(client.job) < DONE { a.grip } else { a.joints[1].at });
            for joint in figure::mate(&mate, far(client.job), watched, time) {
                if let Some((_, part)) = self.parts.iter().find(|p| p.0 == joint.part) {
                    let tint = client.scarf.filter(|_| joint.part == Part::Hijab).unwrap_or(client.shirt);
                    dyed(part, &model(joint.turn, joint.at), tint);
                }
            }
        }

        // The glass door slides aside for him.
        if i as f32 != FINALE {
            let door = here.put(models::DOOR);
            self.doors(i, act.map_or(0.0, |a| 1.0 - ramp(1.3, 2.6, a.at.sub(door).size())), one);
        }
    }

    /// The two wings of the glass door of landmark `i`.
    fn doors(&self, i: usize, open: f32, one: Draw) {
        let (at, yaw) = site(i);
        for side in [-1.0f32, 1.0] {
            let wing = models::DOOR.add(v3(side * (0.44 + 0.72 * open), 0.0, -0.07 - 0.02 * side));
            let p = Frame(at, yaw).put(wing);
            one(&self.door, &STILL, [p.x, p.y, p.z, yaw], [1.0, stop(i) - 32.0, 0.0, 0.0]);
        }
    }

    fn target(&mut self, gl: &Gl, size: (i32, i32)) -> Result<(), JsValue> {
        if self.target.as_ref().is_some_and(|t| t.size == size) {
            return Ok(());
        }
        if let Some(old) = self.target.take() {
            gl.delete_framebuffer(Some(&old.many));
            gl.delete_framebuffer(Some(&old.one));
            gl.delete_texture(Some(&old.picture));
            gl.delete_renderbuffer(Some(&old.ink));
            gl.delete_renderbuffer(Some(&old.depth));
        }
        let (w, h) = size;
        let picture = gl.create_texture().ok_or("no texture")?;
        gl.bind_texture(Gl::TEXTURE_2D, Some(&picture));
        // Smaller copies of the picture make the glow around lamps.
        let levels = 32 - w.max(h).leading_zeros() as i32;
        gl.tex_storage_2d(Gl::TEXTURE_2D, levels.min(8), Gl::RGBA8, w, h);
        gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_MIN_FILTER, Gl::LINEAR_MIPMAP_LINEAR as i32);
        gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_MAG_FILTER, Gl::LINEAR as i32);
        for name in [Gl::TEXTURE_WRAP_S, Gl::TEXTURE_WRAP_T] {
            gl.tex_parameteri(Gl::TEXTURE_2D, name, Gl::CLAMP_TO_EDGE as i32);
        }
        let (many, one) = (gl.create_framebuffer().ok_or("no target")?, gl.create_framebuffer().ok_or("no target")?);
        let samples = 4;
        let layer = |format: u32, place: u32| -> Result<WebGlRenderbuffer, JsValue> {
            let layer = gl.create_renderbuffer().ok_or("no layer")?;
            gl.bind_renderbuffer(Gl::RENDERBUFFER, Some(&layer));
            gl.renderbuffer_storage_multisample(Gl::RENDERBUFFER, samples, format, w, h);
            gl.framebuffer_renderbuffer(Gl::FRAMEBUFFER, place, Gl::RENDERBUFFER, Some(&layer));
            Ok(layer)
        };
        gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&many));
        let ink = layer(Gl::RGBA8, Gl::COLOR_ATTACHMENT0)?;
        let depth = layer(Gl::DEPTH_COMPONENT24, Gl::DEPTH_ATTACHMENT)?;
        gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&one));
        gl.framebuffer_texture_2d(Gl::FRAMEBUFFER, Gl::COLOR_ATTACHMENT0, Gl::TEXTURE_2D, Some(&picture), 0);
        gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
        self.target = Some(Target { size, many, one, picture, ink, depth });
        Ok(())
    }

    /// Gets everything ready to draw into the band of the window that belongs
    /// to the ride or a story. Says how large the picture is.
    fn begin(&mut self, gl: &Gl, f: &RideFrame, window: (i32, i32), full: (i32, i32)) -> Option<(i32, i32)> {
        let shrink = (PIXELS / (full.0 as f32 * full.1 as f32)).sqrt().min(1.0);
        let fit = |v: i32| ((v as f32 * shrink) as i32).max(1);
        self.target(gl, (fit(full.0), fit(full.1))).ok()?;
        let (w, h) = (fit(window.0), fit(window.1));
        gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&self.target.as_ref()?.many));
        gl.viewport(0, 0, w, h);
        // Only the visible band is drawn.
        let low = ((1.0 - f.band.1) * h as f32).floor() as i32;
        let high = ((1.0 - f.band.0) * h as f32).ceil() as i32;
        gl.enable(Gl::SCISSOR_TEST);
        gl.scissor(0, low, w, (high - low).max(1));
        gl.disable(Gl::BLEND);
        gl.clear(Gl::DEPTH_BUFFER_BIT);
        Some((w, h))
    }

    /// Draws the ride. `window` is the drawn part of the canvas, `full` the
    /// whole canvas.
    pub fn draw(&mut self, gl: &Gl, f: &RideFrame, window: (i32, i32), full: (i32, i32), logos: Option<&WebGlTexture>) {
        let Some((w, h)) = self.begin(gl, f, window, full) else { return };
        let aspect = window.0 as f32 / window.1 as f32;
        let camera = Camera::new(f.q, aspect, f.lean);
        let (q, visit) = clock(f.q);
        let mood = mood(q);
        let s = along(q);
        let sun = v3(0.42, 0.8, 0.36).normalize();
        let grain = (h as f32 / 260.0).max(3.0);

        let sky = &self.sky;
        let three = |p: &Program, name: &str, c: Color| gl.uniform3f(p.at(name), c[0], c[1], c[2]);
        gl.use_program(Some(&sky.program));
        three(sky, "uTop", mood.sky);
        three(sky, "uHaze", mood.haze);
        three(sky, "uDisc", mood.disc);
        // The sun stands over the end of the road.
        let disc = camera.see(v3(0.06, 0.12, -1.0).normalize()).filter(|_| mood.rays > 0.0);
        let (x, y) = disc.unwrap_or((9.0, 9.0));
        gl.uniform4f(sky.at("uSunAt"), x, y, 0.3 * mood.rays, if disc.is_some() { mood.rays } else { 0.0 });
        gl.uniform4f(sky.at("uView"), aspect, camera.horizon() - 0.12, mood.night, f.time);
        gl.uniform2f(sky.at("uPart"), 0.0, 0.0);
        gl.uniform1f(sky.at("uDot"), grain);
        gl.bind_vertex_array(Some(&self.nothing));
        gl.draw_arrays(Gl::TRIANGLE_STRIP, 0, 4);

        let p = &self.solid;
        gl.enable(Gl::DEPTH_TEST);
        gl.depth_func(Gl::LEQUAL);
        gl.use_program(Some(&p.program));
        let way = on_road(s + 1.0, 0.0).sub(on_road(s - 1.0, 0.0)).normalize();
        let car = on_road(s, 0.0);
        gl.uniform_matrix4fv_with_f32_array(p.at("uView"), false, &camera.matrix());
        gl.uniform3f(p.at("uEye"), camera.eye.x, camera.eye.y, camera.eye.z);
        gl.uniform3f(p.at("uSun"), sun.x, sun.y, sun.z);
        gl.uniform4f(p.at("uCar"), car.x, car.z, way.x, way.z);
        gl.uniform1f(p.at("uTime"), f.time);
        gl.uniform1f(p.at("uHead"), s + 25.0);
        gl.uniform1f(p.at("uGust"), (f.speed * 0.05).clamp(-0.5, 0.5).abs());
        gl.uniform1f(p.at("uNight"), mood.night);
        gl.uniform1f(p.at("uDot"), grain);
        for (name, c) in [
            ("uLight", mood.light),
            ("uShade", mood.shade),
            ("uHaze", mood.haze),
            ("uGrass", mood.grass),
            ("uPath", mood.path),
            ("uWater", mood.water),
        ] {
            three(p, name, c);
        }
        gl.uniform4fv_with_f32_array(p.at("uPond"), &pond());
        gl.uniform4f(p.at("uFloor"), 0.0, 0.0, 0.0, 0.0);

        let mode = |mode: i32| gl.uniform1i(p.at("uMode"), mode);
        let one = |solid: &Solid, model: &[f32; 16], place: [f32; 4], grow: [f32; 4]| {
            gl.uniform_matrix4fv_with_f32_array(p.at("uModel"), false, model);
            gl.vertex_attrib4fv_with_f32_array(6, &place);
            gl.vertex_attrib4fv_with_f32_array(7, &grow);
            gl.vertex_attrib4f(8, 1.0, 1.0, 1.0, 1.0);
            gl.bind_vertex_array(Some(&solid.shape));
            gl.draw_elements_with_i32(Gl::TRIANGLES, solid.count, Gl::UNSIGNED_INT, 0);
        };
        let dyed = |solid: &Solid, model: &[f32; 16], [r, g, b]: Rgb| {
            gl.uniform_matrix4fv_with_f32_array(p.at("uModel"), false, model);
            gl.vertex_attrib4fv_with_f32_array(6, &[0.0; 4]);
            gl.vertex_attrib4fv_with_f32_array(7, &PLAIN);
            // No alpha: only cloth takes the colour.
            gl.vertex_attrib4f(8, r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 0.0);
            gl.bind_vertex_array(Some(&solid.shape));
            gl.draw_elements_with_i32(Gl::TRIANGLES, solid.count, Gl::UNSIGNED_INT, 0);
        };
        mode(1);
        one(&self.ground, &STILL, [camera.eye.x, 0.0, camera.eye.z, 0.0], PLAIN);

        // The rickshaw: it trembles while it runs and jumps when it honks.
        let run = (f.speed.abs() * 0.12).min(1.0);
        let hop = if f.horn < 0.6 { (f.horn / 0.6 * std::f32::consts::PI).sin() } else { 0.0 };
        let shake = (f.time * 31.0).sin() * 0.004 + (s * 2.1).sin() * 0.012 * run;
        let yaw = heading(s);
        let ahead = on_road(s + 3.0, 0.0).sub(on_road(s + 1.0, 0.0)).normalize();
        let lean = (ahead.x - way.x) * run * 0.9 + (s * 1.3).sin() * 0.01 * run;
        let body = times(turn(yaw, 0.0, 1.0), tilt(-lean));
        let body = times(body, turn(0.0, -0.05 * hop, 1.0));
        let seat = car.add(v3(0.0, shake + 0.34 * hop, 0.0));
        let spin = turn(0.0, -s / WHEEL, 1.0);
        let load: Vec<(usize, Vec3, f32)> = (0..self.cargo.len())
            .map(|i| {
                (i, v3([-0.28, 0.28][i % 2], 1.98, 1.0 - (i / 2) as f32 * 0.42), spring((q - i as f32 - 0.3) / 0.35))
            })
            .filter(|l| q > l.0 as f32 + 0.3)
            .collect();
        let rickshaw = || {
            one(&self.rickshaw, &model(body, seat), [0.0; 4], PLAIN);
            for axle in AXLES {
                let down = v3(axle.x, axle.y - shake, axle.z);
                one(&self.wheel, &model(times(body, spin), seat.add(apply(&body, down))), [0.0; 4], PLAIN);
            }
            for (i, at, size) in &load {
                let grow = [*size, PLAIN[1], 0.0, 0.0];
                one(&self.cargo[*i], &model(body, seat.add(apply(&body, *at))), [0.0; 4], grow);
            }
        };
        let (scene, play) = play(q, visit);
        let act = figure::act(&performer(scene, seat, body, yaw), play, f.time);
        // Hair and beard add nothing to his shadow.
        let person = |shadow: bool| {
            for joint in &act.joints {
                if shadow && matches!(joint.part, Part::Glasses | Part::Hair | Part::Beard) {
                    continue;
                }
                if let Some((_, part)) = self.parts.iter().find(|p| p.0 == joint.part) {
                    one(part, &model(joint.turn, joint.at), [0.0; 4], PLAIN);
                }
            }
        };
        let landmarks = || {
            for (i, landmark) in self.landmarks.iter().enumerate() {
                if (stop(i) - s).abs() < 95.0 {
                    let (at, yaw) = site(i);
                    one(landmark, &STILL, [at.x, 0.0, at.z, yaw], [PLACES[i].3, stop(i) - 32.0, 0.0, 0.0]);
                }
            }
        };
        let plants = |shadow: bool| {
            gl.uniform_matrix4fv_with_f32_array(p.at("uModel"), false, &STILL);
            for bed in &self.beds {
                let (behind, before) = match bed.kind {
                    Plant::Cloud | Plant::Hill => (110.0, 170.0),
                    Plant::Flame | Plant::Palm => (75.0, 80.0),
                    _ => (36.0, 27.0),
                };
                let casts = match bed.kind {
                    Plant::Flame | Plant::Palm => true,
                    Plant::Marigold | Plant::Daisy | Plant::Hibiscus | Plant::Kash => !self.small,
                    _ => false,
                };
                if (shadow && !casts) || (bed.kind == Plant::Firefly && mood.night < 0.15) {
                    continue;
                }
                let first = bed.along.partition_point(|a| *a < s - behind);
                let last = bed.along.partition_point(|a| *a < s + before);
                bed.draw(gl, first, last);
            }
        };

        mode(2);
        gl.enable(Gl::POLYGON_OFFSET_FILL);
        gl.polygon_offset(-1.0, -4.0);
        landmarks();
        rickshaw();
        // Indoors the floor lies above his shadow.
        if act.at.y < 0.05 || visit.is_none() {
            person(true);
        }
        plants(true);
        gl.disable(Gl::POLYGON_OFFSET_FILL);
        mode(0);
        rickshaw();
        person(false);
        landmarks();
        for i in VISITS.into_iter().chain([CHAPTERS.len() - 1]) {
            if (stop(i) - s).abs() < 48.0 {
                let here = (i == scene && play > 0.0).then_some(&act);
                match i {
                    // The door opens for whoever comes with him.
                    6 => self.doors(i, doorway(f.q).map_or(0.0, |d| ramp(0.3, 0.8, d.1)), &one),
                    i if CLASSES.contains(&i) => {}
                    _ => self.scene(i, &one, &dyed, here, f.time, q),
                }
            }
        }
        if let Some(logos) = logos {
            mode(4);
            gl.bind_texture(Gl::TEXTURE_2D, Some(logos));
            for (sign, i) in self.signs.iter().zip(SIGNED) {
                if (stop(i) - s).abs() < 95.0 {
                    let (at, yaw) = site(i);
                    one(sign, &STILL, [at.x, 0.0, at.z, yaw], [1.0, stop(i) - 32.0, 0.0, 0.0]);
                }
            }
            mode(0);
        }
        plants(false);
        if self.planted > 0 {
            mode(3);
            self.gifts.draw(gl, 0, self.planted.min(PLANTED));
        }
        let fade = doorway(f.q).map_or(0.0, |d| ramp(0.72, 1.0, d.1));
        self.finish(gl, f, (w, h), window, (0.0, fade));
    }

    /// Smooths the picture and lays it into the window. `side` is how far to
    /// the right the text goes, `fade` how much of the picture is gone.
    fn finish(&self, gl: &Gl, f: &RideFrame, (w, h): (i32, i32), window: (i32, i32), (side, fade): (f32, f32)) {
        gl.bind_vertex_array(Some(&self.nothing));
        gl.disable(Gl::DEPTH_TEST);

        let Some(target) = &self.target else { return };
        // Smooth the edges, then lay the picture into the window.
        gl.disable(Gl::SCISSOR_TEST);
        gl.bind_framebuffer(Gl::READ_FRAMEBUFFER, Some(&target.many));
        gl.bind_framebuffer(Gl::DRAW_FRAMEBUFFER, Some(&target.one));
        gl.blit_framebuffer(0, 0, w, h, 0, 0, w, h, Gl::COLOR_BUFFER_BIT, Gl::NEAREST);
        gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
        gl.viewport(0, 0, window.0, window.1);
        gl.enable(Gl::SCISSOR_TEST);
        let low = ((1.0 - f.band.1) * window.1 as f32).round() as i32;
        let high = ((1.0 - f.band.0) * window.1 as f32).round() as i32;
        gl.scissor(0, low, window.0, (high - low).max(0));
        let sky = &self.sky;
        gl.use_program(Some(&sky.program));
        gl.bind_texture(Gl::TEXTURE_2D, Some(&target.picture));
        gl.generate_mipmap(Gl::TEXTURE_2D);
        let share = |part: i32, whole: i32| part as f32 / whole as f32;
        gl.uniform2f(sky.at("uPart"), share(w, target.size.0), share(h, target.size.1));
        gl.uniform1f(sky.at("uText"), 1.0 - 2.0 * f.text);
        gl.uniform1f(sky.at("uSide"), side);
        gl.uniform1f(sky.at("uFade"), fade);
        gl.draw_arrays(Gl::TRIANGLE_STRIP, 0, 4);
        gl.bind_vertex_array(None);
        gl.disable(Gl::SCISSOR_TEST);
        gl.enable(Gl::BLEND);
    }

    /// Draws a project's story or a class: a stage in a colour of its own.
    /// `app` is what its phones, screens and papers show.
    pub fn tell(
        &mut self,
        gl: &Gl,
        f: &RideFrame,
        window: (i32, i32),
        full: (i32, i32),
        stage: &Indoors,
        app: &WebGlTexture,
    ) {
        let Some((w, h)) = self.begin(gl, f, window, full) else { return };
        let aspect = window.0 as f32 / window.1 as f32;
        let scene = tale::scene(stage.tale, stage.at, f.time, aspect, f.lean);
        let camera = Camera::through(scene.look, aspect);
        let grain = (h as f32 / 260.0).max(3.0);
        let blend = |a: Color, b: Color, t: f32| [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t);
        let (back, low) = (unit(stage.back), unit(stage.low));
        let haze = blend(back, low, 0.2);

        let sky = &self.sky;
        let three = |p: &Program, name: &str, c: Color| gl.uniform3f(p.at(name), c[0], c[1], c[2]);
        gl.use_program(Some(&sky.program));
        three(sky, "uTop", back);
        three(sky, "uHaze", haze);
        three(sky, "uDisc", haze);
        gl.uniform4f(sky.at("uSunAt"), 9.0, 9.0, 0.0, 0.0);
        gl.uniform4f(sky.at("uView"), aspect, camera.horizon().max(-0.6), 0.0, f.time);
        gl.uniform2f(sky.at("uPart"), 0.0, 0.0);
        gl.uniform1f(sky.at("uDot"), grain);
        gl.bind_vertex_array(Some(&self.nothing));
        gl.draw_arrays(Gl::TRIANGLE_STRIP, 0, 4);
        // Lamps shine as brightly as at night, but there are no stars.
        gl.uniform4f(sky.at("uView"), aspect, 0.0, 0.7, f.time);

        let p = &self.solid;
        gl.enable(Gl::DEPTH_TEST);
        gl.depth_func(Gl::LEQUAL);
        gl.use_program(Some(&p.program));
        let sun = v3(0.42, 0.8, 0.5).normalize();
        let middle = tale::MIDDLE;
        let floor = blend(back, low, 0.55);
        gl.uniform_matrix4fv_with_f32_array(p.at("uView"), false, &camera.matrix());
        gl.uniform3f(p.at("uEye"), camera.eye.x, camera.eye.y, camera.eye.z);
        gl.uniform3f(p.at("uSun"), sun.x, sun.y, sun.z);
        gl.uniform4f(p.at("uCar"), middle.x, middle.z, 0.0, 1.0);
        gl.uniform1f(p.at("uTime"), f.time);
        gl.uniform1f(p.at("uHead"), 0.0);
        gl.uniform1f(p.at("uGust"), 0.0);
        gl.uniform1f(p.at("uNight"), 0.0);
        gl.uniform1f(p.at("uDot"), grain);
        gl.uniform4f(p.at("uFloor"), floor[0], floor[1], floor[2], 1.0);
        let dim = |c: Color| c.map(|v| v * scene.light);
        three(p, "uLight", dim([1.0, 0.97, 0.93]));
        three(p, "uShade", dim(blend([0.42, 0.42, 0.46], low, 0.22)));
        three(p, "uHaze", haze);
        three(p, "uGrass", floor);
        three(p, "uPath", back);

        let mode = |mode: i32| gl.uniform1i(p.at("uMode"), mode);
        // The last number is what the colour does: 0 dyes cloth, 2 shines.
        let one = |solid: &Solid, model: &[f32; 16], size: f32, [r, g, b]: Rgb, effect: f32| {
            gl.uniform_matrix4fv_with_f32_array(p.at("uModel"), false, model);
            gl.vertex_attrib4fv_with_f32_array(6, &[0.0; 4]);
            gl.vertex_attrib4fv_with_f32_array(7, &[size, PLAIN[1], 0.0, 0.0]);
            let part = |v: u8| v as f32 / 255.0;
            gl.vertex_attrib4f(8, part(r), part(g), part(b), effect);
            gl.bind_vertex_array(Some(&solid.shape));
            gl.draw_elements_with_i32(Gl::TRIANGLES, solid.count, Gl::UNSIGNED_INT, 0);
        };
        mode(1);
        one(&self.ground, &STILL, 1.0, [255; 3], 1.0);
        let things = |shadow: bool| {
            for item in &scene.items {
                // Light throws no shadow, and what floats in front needs none.
                let light = matches!(item.prop, Prop::Flash | Prop::Scan | Prop::Ring | Prop::Gap);
                let floats = item.size > 0.3 && matches!(item.prop, Prop::Phone | Prop::Print(_))
                    || item.at.z > 0.7 && item.prop == Prop::Packet;
                if shadow && (light || floats || item.floats) {
                    continue;
                }
                if let Some(n) = PROPS.iter().position(|p| *p == item.prop) {
                    one(
                        &self.props[n],
                        &model(item.turn, item.at),
                        item.size,
                        item.tint,
                        if item.lit { 2.0 } else { 1.0 },
                    );
                }
            }
            for person in &scene.people {
                for joint in &person.joints {
                    if let Some((_, part)) = self.parts.iter().find(|p| p.0 == joint.part) {
                        let tint = if joint.part == Part::Hijab { person.scarf } else { person.shirt };
                        one(part, &model(joint.turn, joint.at), 1.0, tint, 0.0);
                    }
                }
            }
        };
        mode(2);
        gl.enable(Gl::POLYGON_OFFSET_FILL);
        gl.polygon_offset(-1.0, -4.0);
        things(true);
        gl.disable(Gl::POLYGON_OFFSET_FILL);
        mode(0);
        things(false);
        mode(5);
        gl.bind_texture(Gl::TEXTURE_2D, Some(app));
        for item in &scene.items {
            if let Some((_, face)) = self.faces.iter().find(|p| p.0 == item.prop) {
                one(face, &model(item.turn, item.at), item.size, [255; 3], 1.0);
            }
        }
        mode(0);
        self.finish(gl, f, (w, h), window, (-0.14, stage.fade));
    }
}

impl Bed {
    fn draw(&self, gl: &Gl, first: usize, last: usize) {
        if last <= first {
            return;
        }
        gl.bind_vertex_array(Some(&self.solid.shape));
        gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&self.copies));
        let skip = first as i32 * COPY;
        gl.vertex_attrib_pointer_with_i32(6, 4, Gl::FLOAT, false, COPY, skip);
        gl.vertex_attrib_pointer_with_i32(7, 4, Gl::FLOAT, false, COPY, skip + 16);
        gl.vertex_attrib_pointer_with_i32(8, 4, Gl::UNSIGNED_BYTE, true, COPY, skip + 32);
        let many = (last - first) as i32;
        gl.draw_elements_instanced_with_i32(Gl::TRIANGLES, self.solid.count, Gl::UNSIGNED_INT, 0, many);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rickshaw_only_drives_forward() {
        let stops: Vec<f32> = (-20..=2500).map(|i| travelled(i as f32 / 100.0)).collect();
        assert!(stops.windows(2).all(|w| w[1] >= w[0]));
    }

    #[test]
    fn he_stops_at_each_office_and_drives_on() {
        let mut begin = BRAKE / 2.0 + 0.5;
        for (i, visit) in VISITS.into_iter().zip(VISIT) {
            let at = begin + i as f32;
            assert!(clock(at + 0.01).1.is_some_and(|v| v.0 == i && v.1 < 0.01));
            assert!(clock(at + visit - 0.01).1.is_some_and(|v| v.0 == i && v.1 > 0.99));
            assert!((clock(at).0 - clock(at + visit).0).abs() < 1e-4);
            begin += visit + BRAKE;
        }
        assert!((clock(content::RIDE).0 - LENGTH).abs() < 1e-4);
        for i in 0..CHAPTERS.len() {
            assert_eq!(chapter(still(i).min(content::RIDE - LAST + 0.9)), i);
        }
    }

    #[test]
    fn the_list_is_ticked_off_from_top_to_bottom() {
        for (i, c) in CHAPTERS.iter().enumerate() {
            let mut last = 0;
            for k in 0..=3000 {
                let u = content::RIDE * k as f32 / 3000.0;
                let (done, now) = progress(u, i);
                assert!(done >= last && now.is_none_or(|n| n + 1 >= done), "chapter {i} at {u}: {done}, {now:?}");
                last = done;
            }
            let all = c.jobs.len();
            assert!(CLASSES.contains(&i) || work::jobs(i).len() == all);
            assert_eq!(last, if i == 9 { all - 1 } else { all });
        }
    }

    #[test]
    fn his_hands_get_to_everything_he_needs() {
        for i in [4, 7, 9] {
            let stage = stage(i);
            for k in 0..=6000 {
                let a = figure::act(&stage, k as f32 / 6000.0, 0.0);
                let Beat::Work(n, t) = a.beat else { continue };
                let task = &stage.tasks[n];
                let mut stops: Vec<(f32, Vec3)> = vec![(DONE, task.press)];
                stops.extend(task.carries.iter().flat_map(|c| [(c.take, c.from), (c.put, c.to)]));
                for (when, place) in stops {
                    if task.keys.is_none() && (t - when).abs() < 0.001 {
                        let miss = a.grip.sub(place).size();
                        assert!(miss < 0.03, "place {i}, job {n}, at {when}: {miss} short");
                    }
                }
                if let (Some(keys), true) = (task.keys, (0.3..0.7).contains(&t)) {
                    assert!(a.grip.sub(keys[1]).size() < 0.05, "place {i}, job {n}: {:?}", a.grip.sub(keys[1]));
                }
            }
        }
    }

    #[test]
    fn he_goes_in_through_the_door_and_the_camera_stays_outside() {
        let mut begin = BRAKE / 2.0 + 0.5;
        for (i, visit) in VISITS.into_iter().zip(VISIT) {
            let (at, turned) = site(i);
            let inwards = |p: Vec3| apply(&turn(-turned, 0.0, 1.0), p.sub(at));
            let s = along(i as f32 + 0.5);
            let car = on_road(s, 0.0);
            if CLASSES.contains(&i) {
                begin += visit + BRAKE;
                continue;
            }
            let legs = stage(i).legs;
            let ends = [&legs[0], &legs[legs.len() - 1]];
            for leg in ends {
                let through: Vec<Vec3> = leg.iter().map(|p| inwards(*p)).filter(|p| p.z.abs() < 0.9).collect();
                assert!(through.len() > 1 && through.iter().all(|p| (p.x - models::DOOR.x).abs() < 0.3));
                for p in leg.iter().map(|p| p.sub(car)) {
                    let ahead = v3(-heading(s).sin(), 0.0, -heading(s).cos());
                    let (far, aside) = (p.dot(ahead), p.sub(ahead.scale(p.dot(ahead))).size());
                    assert!(far > 1.9 || aside > 0.85, "through the rickshaw: {far} {aside}");
                }
            }
            for k in 0..=400 {
                let u = begin + i as f32 + visit * k as f32 / 400.0;
                for aspect in [1.8, 0.5] {
                    let eye = Camera::new(u, aspect, (0.0, 0.0)).eye;
                    let (inside, near) = (inwards(eye), eye.sub(car));
                    assert!(inside.z > 0.5, "in the office: {inside:?}");
                    assert!(v3(near.x, 0.0, near.z).size() > 2.0, "in the rickshaw: {near:?} at {k}");
                }
            }
            begin += visit + BRAKE;
        }
    }

    #[test]
    fn the_way_into_a_class_is_free_and_ends_in_the_dark() {
        for k in 0..=(content::RIDE * 500.0) as usize {
            let u = k as f32 / 500.0;
            let Some((i, t)) = doorway(u) else {
                assert!(inside(u).is_none());
                continue;
            };
            assert!(inside(u).is_some() == (t >= 1.0) || (t - 1.0).abs() < 1e-4, "at {u}");
            let car = on_road(along(i as f32 + 0.5), 0.0);
            for aspect in [1.8, 0.5] {
                let eye = Camera::new(u, aspect, (0.0, 0.0)).eye;
                let near = v3(eye.x - car.x, 0.0, eye.z - car.z).size();
                assert!(near > 1.9 && eye.y > 0.9, "class {i} at {t}: {near} {eye:?}");
            }
        }
    }

    #[test]
    fn every_subject_gets_its_time() {
        for (n, i) in CLASSES.into_iter().enumerate() {
            let seen: Vec<usize> = (0..=(content::RIDE * 500.0) as usize)
                .filter_map(|k| inside(k as f32 / 500.0))
                .filter(|room| room.tale == SCENES[n])
                .map(|room| tale::moment(room.tale, room.at).0)
                .collect();
            for job in 0..CHAPTERS[i].jobs.len() {
                assert!(seen.iter().filter(|s| **s == job).count() > 200, "class {i}, subject {job}");
            }
            assert!(inside(still(i)).is_some_and(|room| room.fade == 0.0));
        }
    }

    #[test]
    fn he_walks_around_the_furniture() {
        for i in [4, 7, 9] {
            let (at, turned) = site(i);
            let tables = if i == 7 { vec![work::bench(i), models::REPAIRS.into()] } else { vec![work::bench(i)] };
            for (bench, leg) in tables.into_iter().flat_map(|b| stage(i).legs.into_iter().map(move |l| (b, l))) {
                for p in leg {
                    let p = apply(&turn(-turned, 0.0, 1.0), p.sub(at)).sub(bench.0);
                    let table = {
                        let end = if bench.0.x == models::REPAIRS.0.x { 1.06 } else { 0.76 };
                        (-0.66..end).contains(&p.x) && p.z.abs() < 0.42
                    };
                    let chair = bench.0.x != models::REPAIRS.0.x && v3(p.x, 0.0, p.z).sub(models::CHAIR).size() < 0.42;
                    assert!(!table && !chair, "place {i}: {p:?}");
                }
            }
        }
    }

    #[test]
    fn he_works_beside_the_road_and_not_on_it() {
        for task in [4, 7, 9].into_iter().flat_map(|i| stage(i).tasks) {
            assert!((task.spot.x - road(task.spot.z)).abs() > 3.0, "{:?}", task.spot);
        }
    }

    #[test]
    fn a_touch_lands_where_it_looks() {
        for q in [0.2, 0.5, 5.9, 6.9, 7.9, 9.3, 12.9, 16.9] {
            let camera = Camera::new(q, 1.8, (0.0, 0.0));
            let at = (0.1, -0.7);
            let spot = camera.touch(at).expect("ground");
            let far = spot.sub(camera.eye);
            let bent = v3(spot.x, -BEND * (far.x * far.x + far.z * far.z), spot.z);
            let seen = camera.see(bent.sub(camera.eye).normalize()).expect("in view");
            assert!((seen.0 - at.0).abs() < 0.02 && (seen.1 - at.1).abs() < 0.02, "{seen:?}");
        }
    }

    #[test]
    fn nothing_grows_on_the_road_or_in_the_camera() {
        for (kind, copies) in garden(false) {
            if matches!(kind, Plant::Cloud | Plant::Hill | Plant::Firefly) {
                continue;
            }
            for (_, bytes) in copies {
                let float = |i: usize| f32::from_le_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]);
                assert!((float(0) - road(float(8))).abs() > 2.6, "{kind:?}");
            }
        }
    }

    #[test]
    fn the_gate_lets_the_camera_through() {
        // Its towers stand 3.5 units from the middle of the road.
        let gate = stop(3);
        for i in 0..=(content::RIDE * 200.0) as usize {
            for shots in [1.8, 0.5] {
                let eye = Camera::new(i as f32 / 200.0, shots, (0.0, 0.0)).eye;
                if (-eye.z - gate).abs() < 1.6 {
                    let (at, yaw) = site(3);
                    let aside = apply(&turn(-yaw, 0.0, 1.0), eye.sub(at)).x;
                    assert!(aside.abs() < 3.2 && eye.y < 4.4, "{aside} {eye:?} at {i}");
                }
            }
        }
    }
}
