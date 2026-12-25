//! Brings the page to life: the 3D port, its link with the text, and the
//! day/night and pause switches. Without this module the page still reads
//! and navigates normally.

mod labels;
mod math;
mod renderer;
mod scene;

use content::PROJECTS;
use math::{ray_box, v3, Vec3};
use renderer::{Camera, Frame, Renderer};
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use web_sys::{
    Document, Element, Event, EventTarget, HtmlCanvasElement, HtmlDetailsElement, HtmlElement, PointerEvent,
    ScrollBehavior, ScrollIntoViewOptions, ScrollLogicalPosition, Window,
};

type Shared = Rc<RefCell<Port>>;
/// Camera, canvas size, quality, night, clock and how far each container is out.
type Look = (Camera, (i32, i32), f32, f32, f32, Vec<f32>);
type Tick = Closure<dyn FnMut(f64)>;

struct Port {
    window: Window,
    document: Document,
    canvas: HtmlCanvasElement,
    /// The window onto the canvas. Measure this: the canvas itself may be stretched.
    view: Element,
    renderer: Renderer,
    /// Hero first, then one section per project.
    stops: Vec<Element>,
    pull: Vec<f32>,
    hovered: Option<usize>,
    focused: Option<usize>,
    pointer: Option<(f32, f32)>,
    sway: (f32, f32),
    position: f32,
    night: f32,
    clock: f32,
    last: f64,
    paused: bool,
    calm: bool,
    quality: f32,
    pace: Pace,
    /// What the last drawn frame looked like; identical frames are skipped.
    drawn: Option<Look>,
    shown: bool,
    lost: bool,
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let window = web_sys::window().ok_or("no window")?;
    let document = window.document().ok_or("no document")?;
    theme_switch(&window, &document)?;
    if let Some(canvas) = document.get_element_by_id("port") {
        open_port(window, document, canvas.dyn_into()?)?;
    }
    Ok(())
}

fn listen<E: JsCast + 'static>(target: &EventTarget, name: &str, f: impl FnMut(E) + 'static) -> Result<(), JsValue> {
    let mut f = f;
    let closure = Closure::<dyn FnMut(Event)>::new(move |e: Event| f(e.unchecked_into()));
    target.add_event_listener_with_callback(name, closure.as_ref().unchecked_ref())?;
    closure.forget(); // Listeners live as long as the page.
    Ok(())
}

fn prefers(window: &Window, query: &str) -> bool {
    window.match_media(query).ok().flatten().is_some_and(|m| m.matches())
}

fn is_night(window: &Window, document: &Document) -> bool {
    match document.document_element().and_then(|r| r.get_attribute("data-theme")).as_deref() {
        Some("night") => true,
        Some("day") => false,
        _ => prefers(window, "(prefers-color-scheme: dark)"),
    }
}

fn theme_switch(window: &Window, document: &Document) -> Result<(), JsValue> {
    let Some(button) = document.get_element_by_id("theme") else { return Ok(()) };
    let describe = |button: &Element, night: bool| {
        button.set_text_content(Some(if night { "Day" } else { "Night" }));
        let _ = button.set_attribute("aria-label", if night { "Switch to day" } else { "Switch to night" });
    };
    describe(&button, is_night(window, document));
    button.remove_attribute("hidden")?;
    let (window, document, target) = (window.clone(), document.clone(), button.clone());
    listen(&button, "click", move |_: Event| {
        let night = !is_night(&window, &document);
        let name = if night { "night" } else { "day" };
        if let Some(root) = document.document_element() {
            let _ = root.set_attribute("data-theme", name);
        }
        if let Ok(Some(storage)) = window.local_storage() {
            let _ = storage.set_item("theme", name);
        }
        describe(&target, night);
    })
}

fn open_port(window: Window, document: Document, canvas: HtmlCanvasElement) -> Result<(), JsValue> {
    let small = canvas.client_width() < 800;
    let renderer = Renderer::new(&canvas, small)?;

    let mut stops = Vec::new();
    for id in std::iter::once("top").chain(PROJECTS.iter().map(|p| p.id)) {
        stops.push(document.get_element_by_id(id).ok_or("missing section")?);
    }
    let now = window.performance().map_or(0.0, |p| p.now());
    let port = Rc::new(RefCell::new(Port {
        calm: prefers(&window, "(prefers-reduced-motion: reduce)"),
        night: if is_night(&window, &document) { 1.0 } else { 0.0 },
        pull: vec![0.0; scene::container_count()],
        renderer,
        stops,
        hovered: None,
        focused: None,
        pointer: None,
        sway: (0.0, 0.0),
        position: -1.0,
        clock: 3.0,
        last: now,
        paused: false,
        quality: 1.0,
        pace: Pace::default(),
        drawn: None,
        shown: false,
        lost: false,
        view: canvas.parent_element().ok_or("no view")?,
        window,
        document,
        canvas,
    }));
    connect(&port)?;
    paint_then_run(port);
    Ok(())
}

/// Paints the container names, then starts drawing. Waits for the font so the
/// names are painted once; if it fails to load, the fallback font is used.
fn paint_then_run(port: Shared) {
    let document = port.borrow().document.clone();
    wasm_bindgen_futures::spawn_local(async move {
        let _ = wasm_bindgen_futures::JsFuture::from(document.fonts().load(labels::FONT)).await;
        let painted = port.borrow().renderer.paint_labels(&document);
        if let Err(error) = painted.and_then(|()| run(port)) {
            web_sys::console::warn_1(&error);
        }
    });
}

fn module_element(document: &Document, index: usize) -> Option<HtmlDetailsElement> {
    let (p, m) = scene::from_flat(index)?;
    document.get_element_by_id(&format!("{}-{}", PROJECTS[p].id, m))?.dyn_into().ok()
}

/// The container a page element belongs to, if any.
fn module_of(event: &Event) -> Option<usize> {
    let element: Element = event.target()?.dyn_into().ok()?;
    element.closest("[data-container]").ok()??.get_attribute("data-container")?.parse().ok()
}

fn over_scene(event: &Event) -> bool {
    let target = event.target().and_then(|t| t.dyn_into::<Element>().ok());
    target.is_some_and(|t| {
        t.closest(".port").ok().flatten().is_some() && t.closest(".panel, a, button").ok().flatten().is_none()
    })
}

fn connect(port: &Shared) -> Result<(), JsValue> {
    let (window, document, canvas) = {
        let p = port.borrow();
        (p.window.clone(), p.document.clone(), p.canvas.clone())
    };

    let p = port.clone();
    listen(&document, "pointermove", move |e: PointerEvent| {
        if e.pointer_type() == "touch" {
            return;
        }
        let mut p = p.borrow_mut();
        let point = p.to_screen(&e);
        p.pointer = Some(point);
        p.hovered = if over_scene(&e) { p.pick(point) } else { module_of(&e) };
        let cursor = if over_scene(&e) && p.hovered.is_some() { "pointer" } else { "" };
        if let Some(body) = p.document.body() {
            let _ = body.style().set_property("cursor", cursor);
        }
    })?;

    let p = port.clone();
    // iPhones only send taps on plain elements to a listener on the element.
    let stage = canvas.closest(".port")?.ok_or("no stage")?;
    listen(&stage, "click", move |e: PointerEvent| {
        if !over_scene(&e) {
            return;
        }
        let picked = {
            let p = p.borrow();
            p.pick(p.to_screen(&e)).map(|i| (i, p.calm, p.document.clone()))
        };
        // The port must not be borrowed here: opening fires events.
        let Some((index, calm, document)) = picked else { return };
        let Some(details) = module_element(&document, index) else { return };
        details.set_open(true);
        let options = ScrollIntoViewOptions::new();
        options.set_behavior(if calm { ScrollBehavior::Instant } else { ScrollBehavior::Smooth });
        options.set_block(ScrollLogicalPosition::Center);
        details.scroll_into_view_with_scroll_into_view_options(&options);
        if let Ok(Some(summary)) = details.query_selector("summary") {
            if let Ok(summary) = summary.dyn_into::<HtmlElement>() {
                let options = web_sys::FocusOptions::new();
                options.set_prevent_scroll(true);
                let _ = summary.focus_with_options(&options);
            }
        }
    })?;

    let p = port.clone();
    listen(&document, "focusin", move |e: Event| p.borrow_mut().focused = module_of(&e))?;
    let p = port.clone();
    listen(&document, "focusout", move |_: Event| p.borrow_mut().focused = None)?;

    if let Some(button) = document.get_element_by_id("pause") {
        if !port.borrow().calm {
            button.remove_attribute("hidden")?;
        }
        let (p, target) = (port.clone(), button.clone());
        listen(&button, "click", move |_: Event| {
            let mut p = p.borrow_mut();
            p.paused = !p.paused;
            let _ = target
                .set_attribute("aria-label", if p.paused { "Resume the animation" } else { "Pause the animation" });
            target.set_text_content(Some(if p.paused { "Resume" } else { "Pause" }));
        })?;
    }

    let p = port.clone();
    let _ = &window;
    listen(&canvas, "webglcontextlost", move |_: Event| {
        let mut p = p.borrow_mut();
        p.lost = true;
        // The still picture behind the canvas takes over.
        let _ = p.canvas.class_list().remove_1("ready");
    })
}

fn run(port: Shared) -> Result<(), JsValue> {
    let window = port.borrow().window.clone();
    let tick: Rc<RefCell<Option<Tick>>> = Rc::default();
    let (again, w) = (tick.clone(), window.clone());
    *tick.borrow_mut() = Some(Closure::new(move |now: f64| {
        let alive = {
            let mut port = port.borrow_mut();
            port.frame(now);
            !port.lost
        };
        if alive {
            if let Some(f) = again.borrow().as_ref() {
                let _ = w.request_animation_frame(f.as_ref().unchecked_ref());
            }
        }
    }));
    if let Some(f) = tick.borrow().as_ref() {
        window.request_animation_frame(f.as_ref().unchecked_ref())?;
    }
    Ok(())
}

fn settle(value: &mut f32, goal: f32) {
    if (*value - goal).abs() < 0.001 {
        *value = goal;
    }
}

impl Port {
    fn aspect(&self) -> f32 {
        self.canvas.client_width().max(1) as f32 / self.canvas.client_height().max(1) as f32
    }

    /// Pointer position in -1..1 units, y up.
    fn to_screen(&self, e: &PointerEvent) -> (f32, f32) {
        let r = self.view.get_bounding_client_rect();
        let x = (e.client_x() as f64 - r.left()) / r.width().max(1.0);
        let y = (e.client_y() as f64 - r.top()) / r.height().max(1.0);
        ((x * 2.0 - 1.0) as f32, (1.0 - y * 2.0) as f32)
    }

    fn pick(&self, (x, y): (f32, f32)) -> Option<usize> {
        if self.lost {
            return None;
        }
        let camera = self.camera();
        let dir = camera.ray(x, y, self.aspect());
        let half = scene::BOX.scale(0.5);
        (0..scene::container_count())
            .filter_map(|i| {
                let (p, m) = scene::from_flat(i)?;
                ray_box(camera.eye, dir, scene::container_at(p, m, self.pull[i]), half).map(|d| (d, i))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, i)| i)
    }

    /// 0 at the hero, 1 at the first project, and so on.
    fn scroll_position(&self) -> f32 {
        let height = self.canvas.client_height().max(1) as f64;
        let top = self.view.get_bounding_client_rect().top();
        self.stops[1..]
            .iter()
            .map(|s| (1.0 - (s.get_bounding_client_rect().top() - top) / height).clamp(0.0, 1.0) as f32)
            .sum()
    }

    fn stop(&self, index: usize) -> Camera {
        let aspect = self.aspect();
        // The same test the stylesheet uses to put the text beside or below.
        let wide = !prefers(&self.window, "(max-aspect-ratio: 11/10)");
        if index == 0 {
            // Wide: the whole yard under the headline. Tall: a closer corner.
            return if wide {
                let back = Camera::distance_for(84.0, 1.0, aspect).max(56.0);
                let target = v3(3.0, 3.0, 1.0);
                Camera { eye: target.add(v3(-0.42, 0.2, 1.0).normalize().scale(back)), target, shift: (0.05, -0.46) }
            } else {
                let target = v3(-14.0, 4.0, 2.0);
                Camera { eye: target.add(v3(-0.5, 0.3, 1.0).normalize().scale(62.0)), target, shift: (0.0, -0.5) }
            };
        }
        let project = index - 1;
        let fraction = if wide { 0.46 } else { 0.86 };
        let distance = Camera::distance_for(10.6, fraction, aspect).max(19.0);
        let target = v3(scene::stack_x(project), scene::stack_height(project) * 0.55, scene::STACK_Z);
        Camera {
            eye: target.add(v3(0.3, 0.2, 1.0).normalize().scale(distance)),
            target,
            shift: if wide { (0.42, -0.12) } else { (0.0, 0.42) },
        }
    }

    fn camera(&self) -> Camera {
        let position = self.position.clamp(0.0, (self.stops.len() - 1) as f32);
        let from = (position as usize).min(self.stops.len() - 2);
        let t = math::ramp(0.0, 1.0, position - from as f32);
        let mut camera = self.stop(from).lerp(self.stop(from + 1), t);
        // Rise a little between stacks instead of sliding past them.
        let arc = (t * std::f32::consts::PI).sin();
        let distance = camera.eye.sub(camera.target);
        let sway = v3(self.sway.0, self.sway.1, 0.0).scale(distance.dot(distance).sqrt() * 0.045);
        camera.eye = camera.eye.add(sway).add(Vec3 { x: 0.0, y: arc * 1.2, z: arc * 4.0 });
        camera
    }

    fn frame(&mut self, now: f64) {
        let raw = ((now - self.last) / 1000.0) as f32;
        self.last = now;
        // Easing may take large steps, so the camera keeps up on slow devices.
        // The crane may not, or it would jump.
        let dt = raw.clamp(0.0, 0.5);

        let rect = self.view.get_bounding_client_rect();
        let height = self.window.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(0.0);
        if rect.bottom() <= 0.0 || rect.top() >= height || self.document.hidden() {
            return;
        }
        self.adapt(raw);

        let goal = self.scroll_position();
        let ease = |rate: f32| if self.calm { 1.0 } else { 1.0 - (-rate * dt).exp() };
        let (camera_ease, pull_ease, light_ease) = (ease(7.0), ease(10.0), ease(3.0));
        if self.position < 0.0 {
            self.position = goal;
        }
        self.position += (goal - self.position) * camera_ease;
        let night = if is_night(&self.window, &self.document) { 1.0 } else { 0.0 };
        self.night += (night - self.night) * light_ease;
        // Land exactly, so a scene at rest stops being redrawn.
        settle(&mut self.position, goal);
        settle(&mut self.night, night);

        if !self.calm {
            if !self.paused {
                self.clock += dt.min(0.05);
            }
            let (x, y) = self.pointer.unwrap_or_default();
            self.sway.0 += (x - self.sway.0) * camera_ease * 0.4;
            self.sway.1 += (y - self.sway.1) * camera_ease * 0.4;
            settle(&mut self.sway.0, x);
            settle(&mut self.sway.1, y);
        }

        for i in 0..self.pull.len() {
            let open = module_element(&self.document, i).is_some_and(|d| d.open());
            let out = open || self.hovered == Some(i) || self.focused == Some(i);
            let goal = if out { 1.0 } else { 0.0 };
            self.pull[i] += (goal - self.pull[i]) * pull_ease;
            settle(&mut self.pull[i], goal);
        }

        let ratio = self.window.device_pixel_ratio().min(1.75) as f32;
        let size = (
            ((self.canvas.client_width() as f32 * ratio) as i32).max(1),
            ((self.canvas.client_height() as f32 * ratio) as i32).max(1),
        );
        if self.canvas.width() as i32 != size.0 || self.canvas.height() as i32 != size.1 {
            self.canvas.set_width(size.0 as u32);
            self.canvas.set_height(size.1 as u32);
        }
        // Stretch the drawn part over the whole view. Resizing the canvas instead
        // would freeze the picture in some WebKit versions.
        if self.drawn.as_ref().is_none_or(|d| (d.1, d.2) != (size, self.quality)) {
            let part = renderer::scaled(size, self.quality);
            // JavaScript writes the numbers: Rust's float formatting would add 25 KB.
            let ratio = |whole: i32, part: i32| {
                String::from(js_sys::Object::from(js_sys::Number::from(whole as f64 / part as f64)).to_string())
            };
            let stretch = ["scale(", &ratio(size.0, part.0), ",", &ratio(size.1, part.1), ")"].concat();
            let _ = self.canvas.style().set_property("transform", if self.quality < 1.0 { &stretch } else { "none" });
        }
        let camera = self.camera();
        let look = (camera, size, self.quality, self.night, self.clock, self.pull.clone());
        if self.drawn.as_ref() == Some(&look) {
            return;
        }
        let moving = scene::moving(self.clock, &self.pull);
        self.renderer.render(&Frame {
            camera,
            quality: self.quality,
            night: self.night,
            time: self.clock,
            moving: &moving,
        });
        self.drawn = Some(look);
        if !self.shown {
            self.shown = true;
            let _ = self.canvas.class_list().add_1("ready");
        }
    }

    fn adapt(&mut self, dt: f32) {
        // Very long gaps are tab switches, not slow drawing.
        if dt < 1.0 {
            self.quality = self.pace.next(dt, self.quality);
        }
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
