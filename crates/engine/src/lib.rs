//! Brings the page to life: particles that take the shape of each section,
//! headlines that react to the pointer, and the pause switch. Without this
//! module the page still reads and navigates normally.

mod app;
mod figure;
mod kinetic;
mod lesson;
mod math;
mod mesh;
mod models;
mod person;
mod props;
mod renderer;
mod ride;
mod sculpt;
mod shapes;
mod tale;
mod work;

use content::{Rgb, World, CHAPTERS, HOME};
use kinetic::Headline;
use math::ramp;
use renderer::{Frame, Placed, Renderer, HALF_HEIGHT};
use ride::RideFrame;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use web_sys::{
    Document, Element, Event, EventTarget, FocusOptions, HtmlCanvasElement, HtmlElement, HtmlImageElement,
    PointerEvent, ScrollBehavior, ScrollIntoViewOptions, ScrollToOptions, Window,
};

type Shared = Rc<RefCell<Stage>>;
type Tick = Closure<dyn FnMut(f64)>;

/// A place in the page where a shape is fully formed.
struct Stop {
    element: Element,
    shape: &'static str,
    kind: Kind,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// The portrait, standing on the bottom of the window.
    Person,
    /// The portrait again, closer.
    Close,
    /// A project's opening, above its large name.
    Poster,
    /// A shape beside a short text.
    Beat,
}

struct Section {
    element: Element,
    world: &'static World,
    /// The menu entries that lead here.
    links: Vec<Element>,
}

/// A part of the page that plays while it scrolls: the ride, or the story of
/// a project.
struct Journey {
    /// Which project's story this is; none for the ride.
    tale: Option<usize>,
    element: Element,
    chapters: Vec<Element>,
    /// The list of repairs in each chapter, and what it says now.
    jobs: Vec<Vec<Element>>,
    marked: Vec<(usize, Option<usize>)>,
    button: Option<Element>,
    /// The chapter whose text is showing.
    shown: Option<usize>,
    /// Chapters travelled, trailing a little behind the scroll position.
    q: f32,
    s: f32,
    speed: f32,
    horn: f32,
    /// Where the text ends, 0 at the top of the window.
    text: f32,
    /// Where the page is while it scrolls by itself.
    driving: Option<f64>,
}

/// Chapters per second when the rickshaw drives by itself.
const CRUISE: f64 = 0.26;

struct Stage {
    window: Window,
    document: Document,
    root: HtmlElement,
    canvas: HtmlCanvasElement,
    /// Missing when the device can't draw in 3D.
    renderer: Option<Renderer>,
    stops: Vec<Stop>,
    sections: Vec<Section>,
    headlines: Vec<Headline>,
    journeys: Vec<Journey>,
    bar: (Rgb, Rgb),
    current: Option<usize>,
    pointer: Option<(f32, f32)>,
    /// The pointer in -1..1 units, trailing a little behind the real one.
    trail: (f32, f32),
    push: f32,
    ripple: (f32, f32, f32),
    position: f32,
    /// Set after a jump: the next shape should form in view, not fly past.
    arriving: bool,
    progress: i32,
    time: f32,
    birth: f32,
    /// Rises to 1 once the photo has loaded.
    developed: f32,
    waited: f32,
    last: f64,
    paused: bool,
    calm: bool,
    quality: f32,
    pace: Pace,
    stretched: (i32, i32, f32),
    /// Position, window size and world edge of the last still frame.
    drawn: Option<(f32, (i32, i32), f32, f32)>,
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let window = web_sys::window().ok_or("no window")?;
    let document = window.document().ok_or("no document")?;
    let Some(canvas) = document.get_element_by_id("stage") else { return Ok(()) };
    let canvas: HtmlCanvasElement = canvas.dyn_into()?;
    let root: HtmlElement = document.document_element().ok_or("no root")?.dyn_into()?;

    let small = canvas.client_width().min(canvas.client_height()) < 700;
    let renderer = match Renderer::new(&canvas, if small { 26_000 } else { 60_000 }) {
        Ok(renderer) => Some(renderer),
        Err(error) => {
            web_sys::console::warn_2(&"The page continues without 3D.".into(), &error);
            root.class_list().add_1("flat")?;
            None
        }
    };
    let calm = window.match_media("(prefers-reduced-motion: reduce)")?.is_some_and(|m| m.matches());
    let stage = Stage {
        stops: stops(&document)?,
        sections: sections(&document)?,
        headlines: if calm { Vec::new() } else { kinetic::find(&document) },
        last: window.performance().map_or(0.0, |p| p.now()),
        journeys: journeys(&document)?,
        bar: ([0; 3], [0; 3]),
        window,
        document,
        root,
        canvas,
        renderer,
        current: None,
        pointer: None,
        trail: (0.0, 0.0),
        push: 0.0,
        ripple: (0.0, 0.0, 9.0),
        position: -1.0,
        arriving: false,
        progress: -1,
        time: 2.0,
        birth: if calm { 1.0 } else { 0.0 },
        developed: 0.0,
        waited: 0.0,
        paused: false,
        calm,
        quality: 1.0,
        pace: Pace::default(),
        stretched: (0, 0, 1.0),
        drawn: None,
    };
    stage.root.class_list().add_1("live")?;
    let stage = Rc::new(RefCell::new(stage));
    connect(&stage)?;
    connect_menu(&stage)?;
    run(stage)
}

fn all(document: &Document, query: &str) -> Result<Vec<Element>, JsValue> {
    let list = document.query_selector_all(query)?;
    Ok((0..list.length()).filter_map(|i| list.get(i)?.dyn_into().ok()).collect())
}

fn stops(document: &Document) -> Result<Vec<Stop>, JsValue> {
    let stops = all(document, "[data-shape]")?.into_iter().filter_map(|element| {
        let name = element.get_attribute("data-shape")?;
        let shape = *shapes::NAMES.iter().find(|n| **n == name)?;
        let kind = match shape {
            "portrait" if element.class_list().contains("closing") => Kind::Close,
            "portrait" => Kind::Person,
            _ if element.class_list().contains("poster") => Kind::Poster,
            _ => Kind::Beat,
        };
        Some(Stop { element, shape, kind })
    });
    Ok(stops.collect())
}

fn journeys(document: &Document) -> Result<Vec<Journey>, JsValue> {
    all(document, ".journey")?.into_iter().map(journey).collect()
}

fn inside(element: &Element, query: &str) -> Result<Vec<Element>, JsValue> {
    let list = element.query_selector_all(query)?;
    Ok((0..list.length()).filter_map(|i| list.get(i)?.dyn_into().ok()).collect())
}

fn journey(element: Element) -> Result<Journey, JsValue> {
    let id = element.get_attribute("data-tale");
    let tale = id.and_then(|id| content::tales().position(|p| p.id == id));
    let (chapters, button) = (inside(&element, ".chapter")?, element.query_selector(".drive")?);
    let jobs = chapters.iter().map(|c| inside(c, ".jobs li")).collect::<Result<Vec<_>, _>>()?;
    let marked = vec![(0, None); chapters.len()];
    let (q, s, speed, horn) = (0.0, 0.0, 0.0, 9.0);
    Ok(Journey {
        tale,
        jobs,
        marked,
        element,
        chapters,
        button,
        shown: None,
        q,
        s,
        speed,
        horn,
        text: 0.0,
        driving: None,
    })
}

impl Journey {
    /// How long it is, in chapters.
    fn count(&self) -> f32 {
        if self.tale.is_some() {
            self.chapters.len() as f32
        } else {
            content::RIDE
        }
    }

    /// The chapter that is up at `q`, and the best picture of a chapter.
    fn chapter(&self, q: f32) -> usize {
        self.tale.map_or_else(|| ride::chapter(q), |n| tale::moment(n, q).0)
    }

    fn still(&self, chapter: usize) -> f32 {
        self.tale.map_or_else(|| ride::still(chapter), |n| tale::still(n, chapter))
    }

    fn invitation(&self) -> &'static str {
        if self.tale.is_some() {
            "Play"
        } else {
            "Drive for me"
        }
    }
}

fn sections(document: &Document) -> Result<Vec<Section>, JsValue> {
    let mut sections = Vec::new();
    for element in all(document, ".world")? {
        let id = element.id();
        let links = all(document, &["nav a[href='#", &id, "']"].concat())?;
        sections.push(Section { world: content::world(&id), links, element });
    }
    Ok(sections)
}

fn listen<E: JsCast + 'static>(target: &EventTarget, name: &str, f: impl FnMut(E) + 'static) -> Result<(), JsValue> {
    let mut f = f;
    let closure = Closure::<dyn FnMut(Event)>::new(move |e: Event| f(e.unchecked_into()));
    target.add_event_listener_with_callback(name, closure.as_ref().unchecked_ref())?;
    closure.forget(); // Listeners live as long as the page.
    Ok(())
}

fn connect(stage: &Shared) -> Result<(), JsValue> {
    let (document, root, canvas) = {
        let s = stage.borrow();
        (s.document.clone(), s.root.clone(), s.canvas.clone())
    };

    let s = stage.clone();
    listen(&document, "pointermove", move |e: PointerEvent| {
        if e.pointer_type() != "touch" {
            s.borrow_mut().pointer = Some((e.client_x() as f32, e.client_y() as f32));
        }
    })?;
    let s = stage.clone();
    listen(&root, "pointerleave", move |_: Event| s.borrow_mut().pointer = None)?;
    let s = stage.clone();
    listen(&document, "click", move |e: PointerEvent| {
        let mut s = s.borrow_mut();
        // A click made with the keyboard has no place on the screen.
        if !s.calm && !s.paused && e.detail() > 0 {
            let (x, y) = s.to_screen((e.client_x() as f32, e.client_y() as f32));
            s.ripple = (x, y, 0.0);
            let pressed = e.target().and_then(|t| t.dyn_into::<Element>().ok());
            if !pressed.is_some_and(|t| matches!(t.closest("a, button, [popover]"), Ok(Some(_)))) {
                s.touch((x, y));
            }
        }
    })?;

    // The photo is optional: until it arrives, the dots are the portrait.
    let image = HtmlImageElement::new()?;
    let (s, photo) = (stage.clone(), image.clone());
    listen(&image, "load", move |_: Event| {
        if let Some(renderer) = &mut s.borrow_mut().renderer {
            let _ = renderer.show(&photo);
        }
    })?;
    image.set_src("portrait.webp");

    // The logos in front of the offices. Their boards stay white without them.
    let image = HtmlImageElement::new()?;
    let (s, logos) = (stage.clone(), image.clone());
    listen(&image, "load", move |_: Event| {
        if let Some(renderer) = &mut s.borrow_mut().renderer {
            let _ = renderer.show_logos(&logos);
        }
    })?;
    image.set_src("logos.webp");

    let buttons: Vec<Option<Element>> = stage.borrow().journeys.iter().map(|j| j.button.clone()).collect();
    let moves = {
        let s = stage.borrow();
        !s.calm && s.renderer.is_some()
    };
    for (i, button) in buttons.into_iter().enumerate() {
        let Some(button) = button else { continue };
        if moves {
            button.remove_attribute("hidden")?;
        }
        let s = stage.clone();
        listen(&button, "click", move |_: Event| {
            let mut s = s.borrow_mut();
            let on = s.journeys[i].driving.is_none();
            s.stop_driving();
            if on {
                s.drive(i);
            }
        })?;
    }
    // Any sign that the visitor wants the wheel hands it over.
    for name in ["wheel", "touchmove", "keydown"] {
        let s = stage.clone();
        listen(&document, name, move |_: Event| {
            if let Ok(mut s) = s.try_borrow_mut() {
                s.stop_driving();
            }
        })?;
    }
    // By now the fonts are there: what the apps show is drawn again with them.
    let (s, window) = (stage.clone(), stage.borrow().window.clone());
    listen(&window, "load", move |_: Event| {
        let mut s = s.borrow_mut();
        s.drawn = None;
        if let Some(renderer) = &mut s.renderer {
            renderer.fresh = 1;
        }
    })?;

    if let Some(button) = document.get_element_by_id("pause") {
        let show = {
            let s = stage.borrow();
            !s.calm && s.renderer.is_some()
        };
        if show {
            button.remove_attribute("hidden")?;
        }
        let (s, target) = (stage.clone(), button.clone());
        listen(&button, "click", move |_: Event| {
            let mut s = s.borrow_mut();
            s.paused = !s.paused;
            let (label, text) =
                if s.paused { ("Resume the animation", "Resume") } else { ("Pause the animation", "Pause") };
            let _ = target.set_attribute("aria-label", label);
            target.set_text_content(Some(text));
        })?;
    }

    let s = stage.clone();
    listen(&canvas, "webglcontextlost", move |_: Event| {
        let mut s = s.borrow_mut();
        s.renderer = None;
        let _ = s.root.class_list().add_1("flat");
    })
}

/// The phone's tabs: the page jumps straight to the tapped section. A band in
/// the projects tray first fills the screen, then fades over the same colour.
fn connect_menu(stage: &Shared) -> Result<(), JsValue> {
    let (window, document, calm) = {
        let s = stage.borrow();
        (s.window.clone(), s.document.clone(), s.calm)
    };
    let Some(menu) = document.get_element_by_id("menu") else { return Ok(()) };
    let menu: HtmlElement = menu.dyn_into()?;
    let Some(tabs) = document.get_element_by_id("tabs") else { return Ok(()) };
    for bar in [Element::from(menu.clone()), tabs] {
        connect_links(stage, &bar, &menu, &window, &document, calm)?;
    }
    Ok(())
}

fn connect_links(
    stage: &Shared,
    bar: &Element,
    menu: &HtmlElement,
    window: &Window,
    document: &Document,
    calm: bool,
) -> Result<(), JsValue> {
    let (stage, target, window, document) = (stage.clone(), menu.clone(), window.clone(), document.clone());
    listen(bar, "click", move |e: Event| {
        let Some(tapped) = e.target().and_then(|t| t.dyn_into::<Element>().ok()) else { return };
        let Ok(Some(link)) = tapped.closest("a") else { return };
        let Some(address) = link.get_attribute("href") else { return };
        let Some(section) = document.get_element_by_id(address.trim_start_matches('#')) else { return };
        e.prevent_default();
        if target.class_list().contains("going") {
            return;
        }
        let grows = link.class_list().contains("band") && !calm;
        if grows {
            let _ = target.class_list().add_1("going");
            let _ = link.class_list().add_1("chosen");
        }
        let (stage, menu, w) = (stage.clone(), target.clone(), window.clone());
        let arrive = Closure::once_into_js(move || {
            let options = ScrollIntoViewOptions::new();
            options.set_behavior(ScrollBehavior::Instant);
            section.scroll_into_view_with_scroll_into_view_options(&options);
            if let Ok(history) = w.history() {
                let _ = history.push_state_with_url(&JsValue::NULL, "", Some(&address));
            }
            stage.borrow_mut().arriving = true;
            let _ = menu.hide_popover();
            if let Ok(section) = section.dyn_into::<HtmlElement>() {
                let options = FocusOptions::new();
                options.set_prevent_scroll(true);
                let _ = section.focus_with_options(&options);
            }
            // Back to normal once it is out of sight.
            let reset = Closure::once_into_js(move || {
                let _ = menu.class_list().remove_1("going");
                let _ = link.class_list().remove_1("chosen");
            });
            let _ = w.set_timeout_with_callback_and_timeout_and_arguments_0(reset.unchecked_ref(), 350);
        });
        let wait = if grows { 460 } else { 0 };
        let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(arrive.unchecked_ref(), wait);
    })
}

fn run(stage: Shared) -> Result<(), JsValue> {
    let window = stage.borrow().window.clone();
    let tick: Rc<RefCell<Option<Tick>>> = Rc::default();
    let (again, w) = (tick.clone(), window.clone());
    *tick.borrow_mut() = Some(Closure::new(move |now: f64| {
        stage.borrow_mut().frame(now);
        if let Some(f) = again.borrow().as_ref() {
            let _ = w.request_animation_frame(f.as_ref().unchecked_ref());
        }
    }));
    if let Some(f) = tick.borrow().as_ref() {
        window.request_animation_frame(f.as_ref().unchecked_ref())?;
    }
    Ok(())
}

fn css([r, g, b]: Rgb) -> String {
    format!("rgb({r} {g} {b})")
}

/// Where a shape stands in a window of this aspect ratio.
fn place(stop: &Stop, aspect: f32) -> Placed {
    let half = HALF_HEIGHT * aspect;
    // The same test the stylesheet uses to put text beside or below the shape.
    let wide = aspect >= 1.1;
    let (x, y, scale) = match (stop.kind, wide) {
        (Kind::Person, true) => {
            let scale = (half * 0.42).min(1.14);
            (half * 0.36, 1.5 * scale - HALF_HEIGHT - 0.02, scale)
        }
        (Kind::Close, true) => (half * 0.42, 0.08, (half * 0.42).min(1.1)),
        (Kind::Person, false) => (0.0, HALF_HEIGHT * 0.29, (half * 0.76).min(0.74)),
        (Kind::Close, false) => (0.0, HALF_HEIGHT * 0.12, (half * 0.98).min(0.98)),
        (Kind::Poster, true) => (half * 0.46, 0.28, (half * 0.3).min(0.84)),
        (Kind::Beat, true) => (half * 0.49, -0.05, (half * 0.275).min(1.0)),
        (_, false) => (0.0, HALF_HEIGHT * 0.37, (half * 0.56).min(0.54)),
    };
    let pose = shapes::pose_of(stop.shape);
    Placed { shape: stop.shape, pose: shapes::Pose { scale: pose.scale * scale, ..pose }, offset: [x, y, 0.0] }
}

impl Stage {
    fn size(&self) -> (f32, f32) {
        (self.canvas.client_width().max(1) as f32, self.canvas.client_height().max(1) as f32)
    }

    /// Window pixels to -1..1 units, y up.
    fn to_screen(&self, (x, y): (f32, f32)) -> (f32, f32) {
        let (w, h) = self.size();
        (x / w * 2.0 - 1.0, 1.0 - y / h * 2.0)
    }

    /// 0 at the first stop, 1 at the second, and so on.
    fn scroll_position(&self, height: f32) -> f32 {
        let tops = self.stops[1..].iter().map(|s| s.element.get_bounding_client_rect().top() as f32);
        tops.map(|top| (1.0 - top / height).clamp(0.0, 1.0)).sum()
    }

    /// The world above, the world below, and the line between them.
    fn worlds(&mut self, height: f32) -> (&'static World, &'static World, f32) {
        let (mut above, mut below, mut edge) = (&HOME, &HOME, 1.0);
        let mut current = 0;
        for (i, section) in self.sections.iter().enumerate() {
            let top = section.element.get_bounding_client_rect().top() as f32;
            if top <= 0.0 {
                (above, below) = (section.world, section.world);
            } else if top < height && edge == 1.0 {
                (below, edge) = (section.world, top / height);
            }
            if top <= 36.0 {
                current = i;
            }
        }
        // In the ride the bar takes the colour of the sky.
        let world = self.sections[current].world;
        let riding = self.journeys.iter().find(|j| j.element == self.sections[current].element);
        let bar = match riding {
            Some(j) if self.renderer.is_some() => (CHAPTERS[j.shown.unwrap_or(0)].look.text, ride::sky(j.q)),
            Some(j) => {
                let look = &CHAPTERS[j.shown.unwrap_or(0)].look;
                (look.text, look.sky)
            }
            None => (world.text, world.bg),
        };
        if self.bar != bar {
            self.bar = bar;
            let _ = self.root.style().set_property("--bar-text", &css(bar.0));
            let _ = self.root.style().set_property("--bar-bg", &css(bar.1));
        }
        if self.current != Some(current) {
            self.current = Some(current);
            // On phones the bar names the section you are in.
            if let Some(here) = self.document.get_element_by_id("here") {
                let name = self.sections[current].links.first().and_then(|l| l.text_content());
                let _ = if name.is_some() { here.remove_attribute("hidden") } else { here.set_attribute("hidden", "") };
                here.set_text_content(name.as_deref());
            }
            for (i, section) in self.sections.iter().enumerate() {
                for link in &section.links {
                    let _ = if i == current {
                        link.set_attribute("aria-current", "true")
                    } else {
                        link.remove_attribute("aria-current")
                    };
                }
            }
        }
        (above, below, edge)
    }

    /// Lets the page scroll by itself through a ride or a story.
    fn drive(&mut self, i: usize) {
        let here = self.window.scroll_y().unwrap_or(0.0);
        let journey = &mut self.journeys[i];
        journey.driving = Some(here.max(here + journey.element.get_bounding_client_rect().top()));
        if let Some(button) = &journey.button {
            button.set_text_content(Some("Stop"));
        }
    }

    fn stop_driving(&mut self) {
        for journey in &mut self.journeys {
            if journey.driving.take().is_some() {
                if let Some(button) = &journey.button {
                    button.set_text_content(Some(journey.invitation()));
                }
            }
        }
    }

    /// The visitor pressed on the scene: flowers, or the horn.
    fn touch(&mut self, at: (f32, f32)) {
        let (width, height) = self.size();
        let Some(f) = self.ride_frame(height).filter(|f| f.tale.is_none()) else { return };
        let y = (1.0 - at.1) / 2.0;
        if y < f.band.0 || y > f.band.1 {
            return;
        }
        let honk = self.renderer.as_mut().is_some_and(|r| r.touch(&f, width / height, at));
        if honk {
            for journey in &mut self.journeys {
                journey.horn = 0.0;
            }
        }
    }

    /// The ride or the story as it stands now, if any of it is in the window.
    fn ride_frame(&self, height: f32) -> Option<RideFrame> {
        let lean = (self.trail.0 * 0.1 * self.push, -self.trail.1 * 0.35 * self.push);
        self.journeys.iter().find_map(|j| {
            let rect = j.element.get_bounding_client_rect();
            let band = ((rect.top() as f32 / height).max(0.0), (rect.bottom() as f32 / height).min(1.0));
            (band.0 < 1.0 && band.1 > 0.0).then_some(RideFrame {
                tale: j.tale,
                q: j.q,
                speed: j.speed,
                time: self.time,
                horn: j.horn,
                lean,
                band,
                text: j.text,
            })
        })
    }

    /// Moves the ride and the stories to where the page is.
    fn travel(&mut self, height: f32, dt: f32, quick: f32) {
        for i in 0..self.journeys.len() {
            self.travel_in(i, height, dt, quick);
        }
    }

    fn travel_in(&mut self, i: usize, height: f32, dt: f32, quick: f32) {
        let (calm, flat, arriving) = (self.calm, self.renderer.is_none(), self.arriving);
        let j = &mut self.journeys[i];
        let count = j.count();
        let rect = j.element.get_bounding_client_rect();
        let (top, long) = (rect.top() as f32, (rect.height() as f32 - height).max(1.0));
        if let Some(at) = &mut j.driving {
            // A class takes its time.
            let pace = if j.tale.is_none() && ride::inside(j.q).is_some() { 0.6 } else { 1.0 };
            *at += (dt as f64) * CRUISE * pace * (long / count) as f64;
            // Smooth scrolling would start over every frame and never arrive.
            let options = ScrollToOptions::new();
            options.set_top(*at);
            options.set_behavior(ScrollBehavior::Instant);
            self.window.scroll_to_with_scroll_to_options(&options);
            if top + long <= 1.0 {
                self.stop_driving();
                return;
            }
        }
        let mut goal = -top / long * count;
        if top < height && top + long + height > 0.0 {
            // Chapters that don't share a window say themselves which one is up.
            let reading = |e: &Element| e.get_bounding_client_rect().top() < 60.0;
            let shown = if flat {
                j.chapters.iter().rposition(reading).unwrap_or(0)
            } else {
                j.chapter(goal).min(j.chapters.len().saturating_sub(1))
            };
            if j.shown != Some(shown) {
                j.shown = Some(shown);
                for (i, chapter) in j.chapters.iter().enumerate() {
                    let _ =
                        if i == shown { chapter.class_list().add_1("on") } else { chapter.class_list().remove_1("on") };
                }
            }
            if calm {
                // Without motion there is one still picture for each chapter.
                goal = j.still(shown);
            }
        }
        if let Some(chapter) = j.chapters.get(j.shown.unwrap_or(0)) {
            let end = chapter.get_bounding_client_rect().bottom() as f32 / height;
            j.text += (end - j.text) * quick;
        }
        let goal = goal.clamp(-0.4, count + 0.3);
        if calm || arriving || (goal - j.q).abs() > 1.6 {
            j.q = if calm { goal } else { goal - (goal - j.q).clamp(-0.5, 0.5) };
        }
        j.q += (goal - j.q) * quick * 0.8;
        // The list follows the picture, not the scroll bar.
        if let (Some(shown), false) = (j.shown, flat) {
            let all = j.jobs[shown].len();
            // A still picture comes with the finished list.
            let state = if calm || all == 0 { (all, None) } else { ride::progress(j.q, shown) };
            if j.marked[shown] != state {
                j.marked[shown] = state;
                let _ = j.chapters[shown].class_list().toggle_with_force("busy", state.0 > 0 || state.1.is_some());
                for (i, job) in j.jobs[shown].iter().enumerate() {
                    let _ = job.class_list().toggle_with_force("done", i < state.0);
                    let _ = job.class_list().toggle_with_force("now", i >= state.0 && state.1 == Some(i));
                }
            }
        }
        if (goal - j.q).abs() < 0.0002 {
            j.q = goal;
        }
        if j.tale.is_some() {
            return;
        }
        let s = ride::travelled(j.q);
        if dt > 0.0 {
            let speed = ((s - j.s) / dt).clamp(-40.0, 40.0);
            j.speed += (speed - j.speed) * quick.min(0.4);
        }
        j.s = s;
        j.horn += dt;
    }

    fn frame(&mut self, now: f64) {
        let raw = ((now - self.last) / 1000.0) as f32;
        self.last = now;
        if self.document.hidden() || self.stops.len() < 2 || self.sections.is_empty() {
            return;
        }
        // Easing may take large steps, so the scene keeps up on slow devices.
        // Moving things may not, or they would jump.
        let dt = raw.clamp(0.0, 0.5);
        let step = dt.min(0.05);
        let ease = |rate: f32| if self.calm { 1.0 } else { 1.0 - (-rate * dt).exp() };
        let (quick, slow) = (ease(9.0), ease(4.0));
        let (width, height) = self.size();

        let pointer = if self.paused { None } else { self.pointer };
        for headline in &mut self.headlines {
            headline.update(pointer, height, quick);
        }
        self.travel(height, dt, quick);
        let (above, below, edge) = self.worlds(height);
        let goal = self.scroll_position(height);
        let whole = (self.root.scroll_height() as f32 - height).max(1.0);
        let progress = (self.window.scroll_y().unwrap_or(0.0) as f32 / whole * 1000.0) as i32;
        if self.progress != progress {
            self.progress = progress;
            let _ = self.root.style().set_property("--progress", &progress.to_string());
        }
        if self.renderer.is_none() {
            return;
        }
        if std::mem::take(&mut self.arriving) && !self.calm {
            self.position = (goal - 0.6).max(0.0);
        }
        if self.position < 0.0 {
            self.position = goal;
        }
        self.position += (goal - self.position) * quick;
        if (goal - self.position).abs() < 0.001 {
            self.position = goal;
        }
        let still = self.calm || self.paused;
        if !still {
            self.time += step;
            let aim = self.pointer.map(|p| self.to_screen(p));
            let push = if aim.is_some() { 1.0 } else { 0.0 };
            self.push += (push - self.push) * slow;
            if let Some((x, y)) = aim {
                self.trail.0 += (x - self.trail.0) * quick;
                self.trail.1 += (y - self.trail.1) * quick;
            }
            self.ripple.2 += step;
        }
        if self.birth < 1.0 {
            self.birth = (self.birth + dt / 2.2).min(1.0);
        }

        if self.developed < 1.0 && self.birth > 0.8 && self.renderer.as_ref().is_some_and(|r| r.has_photo()) {
            self.developed = if self.calm { 1.0 } else { (self.developed + dt / 0.9).min(1.0) };
            self.drawn = None;
        }

        let size = self.fit();
        let ride = self.ride_frame(height);
        let look = (
            self.position,
            size,
            edge,
            ride.as_ref().map_or(0.0, |r| r.q + r.band.0 - r.band.1 + r.tale.map_or(0.0, |n| 100.0 * (n + 1) as f32)),
        );
        if still && self.birth == 1.0 && self.drawn == Some(look) {
            return;
        }
        self.drawn = Some(look);
        if !still && raw < 0.5 && self.birth == 1.0 {
            // Very long gaps are hidden or covered tabs, not slow drawing.
            self.quality = self.pace.next(raw, self.quality);
            // In the same frame, or the picture would jump.
            self.fit();
        }

        let from = (self.position as usize).min(self.stops.len() - 2);
        let part = self.position - from as f32;
        // Each shape holds for a moment before it gives way to the next.
        let mix = if self.calm { part.round() } else { ramp(0.12, 0.88, part) };
        let aspect = width / height;
        // How much of the picture is the portrait. A face is left alone: no
        // particles pushed aside, and it hardly turns.
        let is_face = |i: usize| self.stops[i].shape == renderer::PORTRAIT;
        let face = match (is_face(from), is_face(from + 1)) {
            (true, true) => 1.0,
            (true, false) => 1.0 - mix,
            (false, true) => mix,
            _ => 0.0,
        };
        let photo = ramp(0.55, 1.0, face) * self.developed;
        let push = self.push * (1.0 - face);
        let turn = self.push * (1.0 - 0.65 * face);
        let frame = Frame {
            from: place(&self.stops[from], aspect),
            to: place(&self.stops[from + 1], aspect),
            mix,
            time: self.time,
            birth: self.birth,
            photo,
            lean: (self.trail.0 * 0.13 * turn, -self.trail.1 * 0.09 * turn),
            pointer: self.trail,
            push,
            // A click far in the past: no ring.
            ripple: if face > 0.5 { (0.0, 0.0, 9.0) } else { self.ripple },
            above,
            below,
            edge,
            quality: self.quality,
        };
        let Some(renderer) = &mut self.renderer else { return };
        renderer.render(&frame, ride.as_ref());
        if renderer.broken {
            self.renderer = None;
            let _ = self.root.class_list().add_1("flat");
            return;
        }

        // Build the remaining shapes one at a time, before they are needed.
        if self.birth < 1.0 || renderer.prepare_ride() {
            return;
        }
        self.waited += step;
        if self.waited > 0.25 {
            self.waited = 0.0;
            if let Some(next) = self.stops.iter().find(|s| !renderer.is_ready(s.shape)) {
                renderer.prepare(next.shape);
            }
        }
    }

    /// Matches the canvas to the window and stretches the drawn part over it.
    fn fit(&mut self) -> (i32, i32) {
        let ratio = self.window.device_pixel_ratio().min(1.75) as f32;
        let (width, height) = self.size();
        let size = ((width * ratio) as i32, (height * ratio) as i32);
        if self.canvas.width() as i32 != size.0 || self.canvas.height() as i32 != size.1 {
            self.canvas.set_width(size.0 as u32);
            self.canvas.set_height(size.1 as u32);
        }
        // Resizing the canvas to lower the quality would freeze the picture in
        // some WebKit versions, so only a part of it is drawn and stretched.
        if self.stretched != (size.0, size.1, self.quality) {
            self.stretched = (size.0, size.1, self.quality);
            let part = renderer::scaled(size, self.quality);
            // JavaScript writes the numbers: Rust's float formatting would add 25 KB.
            let ratio = |whole: i32, part: i32| {
                String::from(js_sys::Object::from(js_sys::Number::from(whole as f64 / part as f64)).to_string())
            };
            let stretch = ["scale(", &ratio(size.0, part.0), ",", &ratio(size.1, part.1), ")"].concat();
            let _ = self.canvas.style().set_property("transform", if self.quality < 1.0 { &stretch } else { "none" });
        }
        size
    }
}

/// Lowers the resolution on slow devices until motion is smooth. If that
/// doesn't help, the screen itself is slow (30 Hz, low power mode), so the
/// sharp picture comes back and stays.
#[derive(Default)]
struct Pace {
    time: f32,
    frames: u32,
    before: Option<f32>,
    settled: bool,
}

impl Pace {
    const STEP: f32 = 0.8;

    fn next(&mut self, dt: f32, quality: f32) -> f32 {
        self.time += dt;
        self.frames += 1;
        if self.settled || (self.frames < 40 && self.time < 3.0) {
            return quality;
        }
        let mean = self.time / self.frames as f32;
        (self.time, self.frames) = (0.0, 0);
        if self.before.take().is_some_and(|before| mean > before * 0.92) {
            self.settled = true;
            return quality / Self::STEP;
        }
        if mean > 0.026 && quality > 0.5 {
            self.before = Some(mean);
            return quality * Self::STEP;
        }
        quality
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_for_a_while(frame_time: impl Fn(f32) -> f32) -> f32 {
        let (mut pace, mut quality) = (Pace::default(), 1.0);
        for _ in 0..2000 {
            quality = pace.next(frame_time(quality), quality);
        }
        quality
    }

    #[test]
    fn a_30_hz_screen_stays_sharp() {
        assert_eq!(run_for_a_while(|_| 1.0 / 30.0), 1.0);
    }

    #[test]
    fn a_fast_device_stays_sharp() {
        assert_eq!(run_for_a_while(|_| 1.0 / 60.0), 1.0);
    }

    #[test]
    fn a_slow_gpu_gets_fewer_pixels() {
        let quality = run_for_a_while(|q| 0.045 * q * q);
        assert!((0.5..0.85).contains(&quality), "{quality}");
    }
}
