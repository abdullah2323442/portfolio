//! What the apps show while their story is told. It is drawn on a canvas in
//! the page's own fonts and wrapped around the phones, screens and papers of
//! the scene. All names and numbers on it are examples.

use crate::props::{INVOICE, LABEL, PHOTO, PRINTS, REPORT};
use std::f64::consts::{PI, TAU};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, Document, HtmlCanvasElement, WebGl2RenderingContext as Gl, WebGlTexture};

pub const SIZE: u32 = 1024;

/// Which story, which step, and how much of it can be read already.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Page {
    pub tale: usize,
    pub step: usize,
    pub shown: usize,
    /// Goes up when the fonts are there.
    pub fresh: u8,
}

/// Moments within a step at which something new appears on the screen.
fn moments(tale: usize, step: usize) -> &'static [f32] {
    match (tale, step) {
        // The pharmacy.
        (0, 0) => &[0.32, 0.42, 0.52, 0.62, 0.72],
        (0, 1) => &[0.2, 0.32, 0.44, 0.76],
        (0, 2) => &[0.5, 0.57, 0.64, 0.71, 0.8],
        (0, 3) => &[0.24, 0.36, 0.5, 0.66, 0.8],
        (0, 4) => &[0.16, 0.26, 0.36, 0.55, 0.6, 0.7, 0.78, 0.86],
        // The market.
        (1, 0) => &[0.14, 0.24, 0.34, 0.44, 0.62],
        (1, 1) => &[0.1, 0.2, 0.3, 0.48],
        (1, 2) => &[0.2, 0.36, 0.62, 0.78],
        (1, 3) => &[0.32, 0.44, 0.56, 0.78],
        (1, 4) => &[0.24, 0.32, 0.52, 0.72],
        // The thesis office.
        (2, 0) => &[0.16, 0.26, 0.36, 0.46, 0.56, 0.66],
        (2, 1) => &[0.3, 0.8],
        (2, 2) => &[0.2, 0.36, 0.5, 0.64, 0.76],
        (2, 3) => &[0.52, 0.6, 0.68, 0.76],
        (2, 4) => &[0.3, 0.42, 0.55, 0.68, 0.82],
        (2, 5) => &[0.47],
        // The plant.
        (3, 1) => &[0.2, 0.3, 0.4, 0.5, 0.86],
        (3, 2) => &[0.5, 0.58, 0.66, 0.74],
        (3, 3) => &[0.2, 0.3, 0.4, 0.5, 0.62],
        (3, 4) => &[0.22, 0.34, 0.46, 0.6],
        // The blog.
        (4, 0) => &[0.16, 0.34, 0.5, 0.62, 0.78],
        (4, 1) => &[0.16, 0.3, 0.52, 0.72],
        (4, 2) => &[0.26, 0.36, 0.46, 0.56, 0.66, 0.76],
        (4, 3) => &[0.2, 0.38, 0.56],
        (4, 4) => &[0.42],
        // The board in a class: what it is about, and what comes out.
        (5, 7) | (6, 3) => &[0.06, 0.7],
        (5.., _) => &[0.06, 0.8],
        _ => &[],
    }
}

pub fn page(tale: usize, step: usize, t: f32, fresh: u8) -> Page {
    Page { tale, step, shown: moments(tale, step).iter().filter(|m| t >= **m).count(), fresh }
}

pub struct Screen {
    canvas: HtmlCanvasElement,
    pen: Pen,
    texture: WebGlTexture,
    page: Option<Page>,
}

impl Screen {
    pub fn new(gl: &Gl, document: &Document) -> Result<Self, JsValue> {
        let canvas: HtmlCanvasElement = document.create_element("canvas")?.dyn_into()?;
        canvas.set_width(SIZE);
        canvas.set_height(SIZE);
        let context = canvas.get_context("2d")?.ok_or("no canvas")?.dyn_into()?;
        let texture = gl.create_texture().ok_or("no texture")?;
        gl.bind_texture(Gl::TEXTURE_2D, Some(&texture));
        gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_MIN_FILTER, Gl::LINEAR_MIPMAP_LINEAR as i32);
        gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_WRAP_S, Gl::CLAMP_TO_EDGE as i32);
        gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_WRAP_T, Gl::CLAMP_TO_EDGE as i32);
        Ok(Screen { canvas, pen: Pen(context), texture, page: None })
    }

    /// Draws the page if it is a new one, and hands over the picture.
    pub fn show(&mut self, gl: &Gl, page: Page) -> &WebGlTexture {
        if self.page != Some(page) {
            self.page = Some(page);
            match page.tale {
                0 => self.pen.pharmacy(page.step, page.shown),
                1 => self.pen.market(page.step, page.shown),
                2 => self.pen.thesis(page.step, page.shown),
                4 => self.pen.blog(page.step, page.shown),
                5 => self.pen.board("#0d2f2b", &UNIVERSITY[page.step], page.shown),
                6 => self.pen.board("#101c4a", &TRAINING[page.step], page.shown),
                _ => self.pen.plant(page.step, page.shown),
            }
            gl.bind_texture(Gl::TEXTURE_2D, Some(&self.texture));
            let _ = gl.tex_image_2d_with_u32_and_u32_and_html_canvas_element(
                Gl::TEXTURE_2D,
                0,
                Gl::RGBA as i32,
                Gl::RGBA,
                Gl::UNSIGNED_BYTE,
                &self.canvas,
            );
            gl.generate_mipmap(Gl::TEXTURE_2D);
        }
        &self.texture
    }
}

const WHITE: &str = "#fff";
const GOOD: &str = "#0b8f52";
const WRONG: &str = "#d3263c";

/// On the board for each subject: two lines, and what takes the place of the
/// second one in the end.
const UNIVERSITY: [[&str; 3]; 8] = [
    ["int rows = 5;", "while (rows > 0) lay(rows--);", "5 + 4 + 3 + 2 + 1 = 15"],
    ["lamp = A and B", "0 and 1 is 0", "1 and 1 is 1"],
    ["Binary search tree", "Where is 50?", "Found after 3 looks"],
    ["Selection sort", "Find the smallest that is left", "In order"],
    ["SELECT name, result FROM students", "JOIN results USING (id);", "3 rows"],
    ["Round robin", "Everyone gets the same time", "All 4 programs served"],
    ["TCP/IP", "6 packets, 3 ways", "Back in order"],
    ["What is on this leaf?", "Learning from examples", "Leaf spot"],
];
const TRAINING: [[&str; 3]; 4] = [
    ["192.168.10.0 /24", "Cut it into four", "4 networks /26, 62 hosts each"],
    ["VLAN 10 and VLAN 20", "One switch", "They never hear each other"],
    ["OSPF", "The lowest cost wins", "Link down, new way found"],
    ["MikroTik router", "Wi-Fi for guests", "Firewall: drop the rest"],
];

struct Pen(CanvasRenderingContext2d);

impl Pen {
    fn rect(&self, x: f64, y: f64, w: f64, h: f64, ink: &str) {
        self.0.set_fill_style_str(ink);
        self.0.fill_rect(x, y, w, h);
    }

    fn frame(&self, x: f64, y: f64, w: f64, h: f64, thick: f64, ink: &str) {
        self.0.set_stroke_style_str(ink);
        self.0.set_line_width(thick);
        self.0.stroke_rect(x, y, w, h);
    }

    fn line(&self, points: &[(f64, f64)], thick: f64, ink: &str) {
        self.0.set_stroke_style_str(ink);
        self.0.set_line_width(thick);
        self.0.begin_path();
        for (x, y) in points {
            self.0.line_to(*x, *y);
        }
        self.0.stroke();
    }

    fn dot(&self, x: f64, y: f64, (rx, ry): (f64, f64), ink: &str) {
        self.0.set_fill_style_str(ink);
        self.0.begin_path();
        let _ = self.0.ellipse(x, y, rx, ry, 0.0, 0.0, TAU);
        self.0.fill();
    }

    fn write(&self, font: &str, text: &str, x: f64, y: f64, ink: &str) {
        self.0.set_font(font);
        self.0.set_fill_style_str(ink);
        let _ = self.0.fill_text(text, x, y);
    }

    /// Plain text; `y` is its base line.
    fn text(&self, text: &str, x: f64, y: f64, size: u32, ink: &str) {
        self.write(&["500 ", &size.to_string(), "px 'Sofia Sans', sans-serif"].concat(), text, x, y, ink);
    }

    fn bold(&self, text: &str, x: f64, y: f64, size: u32, ink: &str) {
        self.write(&["800 ", &size.to_string(), "px 'Sofia Sans', sans-serif"].concat(), text, x, y, ink);
    }

    fn title(&self, text: &str, x: f64, y: f64, size: u32, ink: &str) {
        self.write(&["800 ", &size.to_string(), "px Anybody, sans-serif"].concat(), text, x, y, ink);
    }

    /// Ends at `x` instead of starting there.
    fn right(&self, text: &str, x: f64, y: f64, size: u32, ink: &str) {
        self.0.set_text_align("right");
        self.bold(text, x, y, size, ink);
        self.0.set_text_align("left");
    }

    fn tick(&self, x: f64, y: f64, size: f64, ink: &str) {
        let p = |a: f64, b: f64| (x + a * size, y + b * size);
        self.line(&[p(0.12, 0.52), p(0.4, 0.8), p(0.9, 0.18)], size * 0.17, ink);
    }

    /// A box that is ticked or still empty.
    fn mark(&self, x: f64, y: f64, done: bool, ink: &str) {
        if done {
            self.rect(x, y, 40.0, 40.0, ink);
            self.tick(x + 5.0, y + 5.0, 30.0, WHITE);
        } else {
            self.frame(x + 2.0, y + 2.0, 36.0, 36.0, 4.0, ink);
        }
    }

    /// The head of the app on a phone.
    fn phone(&self, back: &str, bar: &str, title: &str) {
        self.rect(0.0, 0.0, 512.0, 1024.0, back);
        self.rect(0.0, 0.0, 512.0, 130.0, bar);
        self.title(title, 32.0, 88.0, 40, WHITE);
    }

    /// The leaf as the phone saw it, in a square.
    fn leaf(&self, x: f64, y: f64, size: f64, found: bool) {
        let c = &self.0;
        self.rect(x, y, size, size, "#12401f");
        let p = |a: f64, b: f64| (x + a * size, y + b * size);
        self.dot(p(0.82, 0.2).0, p(0.82, 0.2).1, (size * 0.22, size * 0.16), "#1d5a2c");
        self.dot(p(0.14, 0.8).0, p(0.14, 0.8).1, (size * 0.2, size * 0.24), "#1d5a2c");
        let blade = |side: f64| {
            let (a, b, d) = (p(0.5 + side * 0.5, 0.66), p(0.5 + side * 0.36, 0.24), p(0.54, 0.06));
            c.bezier_curve_to(a.0, a.1, b.0, b.1, d.0, d.1);
        };
        for (side, ink) in [(-1.0, "#9cc247"), (1.0, "#86b13c")] {
            c.set_fill_style_str(ink);
            c.begin_path();
            c.move_to(p(0.5, 0.9).0, p(0.5, 0.9).1);
            blade(side);
            c.fill();
        }
        self.line(&[p(0.49, 0.98), p(0.5, 0.6), p(0.54, 0.07)], size * 0.014, "#e2f096");
        for i in 0..5 {
            let y = 0.76 - i as f64 * 0.13;
            let w = 0.21 - (i as f64 - 1.4).abs() * 0.035;
            self.line(&[p(0.5 - w, y - 0.12), p(0.503, y), p(0.51 + w, y - 0.12)], size * 0.007, "#d3e885");
        }
        let spots =
            [(0.38, 0.6, 0.06), (0.62, 0.46, 0.07), (0.43, 0.36, 0.045), (0.6, 0.68, 0.04), (0.33, 0.47, 0.035)];
        for (a, b, r) in spots {
            let (x, y) = p(a, b);
            self.dot(x, y, (r * size * 1.25, r * size * 1.15), "#c9a33b");
            self.dot(x, y, (r * size, r * size * 0.9), "#8f4322");
            self.dot(x, y, (r * size * 0.45, r * size * 0.4), "#33161a");
            if found {
                let k = r * 1.7;
                self.frame(x - k * size, y - k * size, 2.0 * k * size, 2.0 * k * size, size * 0.012, "#ff6a42");
            }
        }
    }

    /// A board in class. The model stands in front of its lower part.
    fn board(&self, back: &str, [head, line, end]: &[&str; 3], shown: usize) {
        self.rect(0.0, 0.0, 1024.0, 640.0, back);
        if shown > 0 {
            let size = if head.chars().count() > 22 { 46 } else { 62 };
            self.title(head, 44.0, 88.0, size, "#fff6de");
            self.bold(
                if shown > 1 { end } else { line },
                44.0,
                152.0,
                46,
                if shown > 1 { "#7dffb8" } else { "#ffd27a" },
            );
        }
    }

    fn label(&self, text: &str, back: &str, ink: &str) {
        let (x, y) = (PRINTS[LABEL].from.0 as f64 * 4.0, PRINTS[LABEL].from.1 as f64 * 4.0);
        self.rect(x, y, 512.0, 128.0, back);
        self.0.set_text_align("center");
        self.title(text, x + 254.0, y + 92.0, 76, ink);
        self.0.set_text_align("left");
    }

    fn plant(&self, step: usize, shown: usize) {
        let (paper, bar, ink) = ("#f3fae6", "#12401f", "#0c2b14");
        let photo = &PRINTS[PHOTO];
        self.leaf(photo.from.0 as f64 * 4.0, photo.from.1 as f64 * 4.0, 508.0, false);
        self.label("Plant.id", WHITE, "#12401f");
        match step {
            0 => {
                // The camera, with a button to press.
                self.rect(0.0, 0.0, 512.0, 1024.0, "#06170b");
                self.leaf(0.0, 150.0, 512.0, false);
                for (x, y) in [(60.0, 210.0), (452.0, 210.0), (60.0, 602.0), (452.0, 602.0)] {
                    let (a, b) = (if x < 256.0 { 50.0 } else { -50.0 }, if y < 400.0 { 50.0 } else { -50.0 });
                    self.line(&[(x + a, y), (x, y), (x, y + b)], 8.0, WHITE);
                }
                self.dot(256.0, 850.0, (76.0, 76.0), WHITE);
                self.dot(256.0, 850.0, (62.0, 62.0), "#06170b");
                self.dot(256.0, 850.0, (52.0, 52.0), WHITE);
            }
            1 => {
                self.phone(paper, bar, "New scan");
                self.leaf(32.0, 162.0, 448.0, false);
                for (i, line) in ["JPG or PNG", "Under 10 MB", "Photo stored"].into_iter().enumerate() {
                    let y = 646.0 + i as f64 * 66.0;
                    self.mark(32.0, y, shown > i, GOOD);
                    self.bold(line, 92.0, y + 33.0, 36, ink);
                }
                let sent = shown > 4;
                self.rect(32.0, 872.0, 448.0, 104.0, if sent { GOOD } else { bar });
                let text = ["Scan this photo", "Sending…", "Sent"][(shown > 3) as usize + sent as usize];
                self.title(text, 60.0, 938.0, 36, WHITE);
            }
            2 => {
                self.phone(paper, bar, "Result");
                self.leaf(32.0, 162.0, 448.0, shown > 0);
                if shown == 0 {
                    self.title("Looking…", 32.0, 700.0, 44, ink);
                }
                for (i, (name, sure)) in [("Leaf spot", 87.0), ("Blight", 9.0), ("Rust", 4.0)].into_iter().enumerate() {
                    if shown <= i + 1 {
                        break;
                    }
                    let y = 694.0 + i as f64 * 108.0;
                    let size = if i == 0 { 48 } else { 36 };
                    self.bold(name, 32.0, y, size, ink);
                    self.right(&[&(sure as u32).to_string(), "%"].concat(), 480.0, y, size, ink);
                    self.rect(32.0, y + 20.0, 448.0, 20.0, "#d6e5bf");
                    self.rect(32.0, y + 20.0, 4.48 * sure, 20.0, if i == 0 { "#e2502c" } else { "#7d9468" });
                }
            }
            3 => {
                self.phone(paper, bar, "Leaf spot");
                self.bold("Treatment", 32.0, 200.0, 34, "#b53a1c");
                self.bold("Prevention", 32.0, 690.0, 34, GOOD);
                let lines = [
                    (232.0, "Remove the sick parts", "and destroy them"),
                    (372.0, "Use a fungicide", "that suits the plant"),
                    (512.0, "Spray neem oil", "every 7 to 10 days"),
                    (720.0, "Let air move", "around the leaves"),
                    (856.0, "Water less often", "if the soil stays wet"),
                ];
                for (i, (y, first, second)) in lines.into_iter().enumerate() {
                    if shown > i {
                        self.rect(32.0, y, 448.0, 122.0, WHITE);
                        self.rect(32.0, y, 12.0, 122.0, if i < 3 { "#e2502c" } else { GOOD });
                        self.bold(first, 66.0, y + 52.0, 37, ink);
                        self.text(second, 66.0, y + 96.0, 33, "#3c5a44");
                    }
                }
            }
            _ => {
                self.phone(paper, bar, "My scans");
                let scans = [("Leaf spot", "Today", true), ("Healthy", "Last week", false), ("Rust", "In June", true)];
                for (i, (name, when, sick)) in scans.into_iter().enumerate() {
                    if shown > i {
                        let y = 162.0 + i as f64 * 196.0;
                        self.rect(32.0, y, 448.0, 176.0, WHITE);
                        self.leaf(48.0, y + 16.0, 144.0, false);
                        self.bold(name, 216.0, y + 76.0, 40, if sick { "#b53a1c" } else { GOOD });
                        self.text(when, 216.0, y + 124.0, 33, "#3c5a44");
                    }
                }
                if shown > 3 {
                    self.rect(32.0, 790.0, 448.0, 186.0, bar);
                    self.0.set_stroke_style_str("#d6ff8c");
                    self.0.set_line_width(12.0);
                    self.0.begin_path();
                    let _ = self.0.arc(104.0, 868.0, 26.0, PI, TAU);
                    self.0.stroke();
                    self.rect(64.0, 868.0, 80.0, 64.0, "#d6ff8c");
                    self.title("Only you", 176.0, 876.0, 38, WHITE);
                    self.text("can see these", 176.0, 924.0, 36, WHITE);
                }
            }
        }
    }

    /// Lines of print, as on a page that is too small to read.
    fn print(&self, x: f64, y: f64, w: f64, lines: usize, gap: f64, ink: &str) {
        for i in 0..lines {
            let long = if i % 5 == 4 { 0.55 } else { 0.9 + 0.1 * ((i * 7 % 3) as f64 / 2.0) };
            self.rect(x, y + i as f64 * gap, w * long, gap * 0.36, ink);
        }
    }

    fn report(&self, x: f64, y: f64, k: f64) {
        self.rect(x, y, 256.0 * k, 380.0 * k, WHITE);
        self.title("Smart", x + 22.0 * k, y + 52.0 * k, (30.0 * k) as u32, "#10186a");
        self.title("irrigation", x + 22.0 * k, y + 84.0 * k, (30.0 * k) as u32, "#10186a");
        self.print(x + 22.0 * k, y + 108.0 * k, 212.0 * k, 5, 13.0 * k, "#8d95c0");
        // A chart, as every report has one.
        self.rect(x + 22.0 * k, y + 186.0 * k, 212.0 * k, 78.0 * k, "#e4e8fb");
        for (i, h) in [22.0, 38.0, 30.0, 52.0, 64.0].into_iter().enumerate() {
            self.rect(x + (36.0 + i as f64 * 39.0) * k, y + (258.0 - h) * k, 26.0 * k, h * k, "#4664e6");
        }
        self.print(x + 22.0 * k, y + 282.0 * k, 212.0 * k, 6, 13.0 * k, "#8d95c0");
    }

    fn thesis(&self, step: usize, shown: usize) {
        let (paper, bar, ink, soft) = ("#f1f3ff", "#16269e", "#0d1450", "#55609c");
        let areas = ["#ffce46", "#ff7482", "#60d6e2"];
        self.rect(0.0, 0.0, 1024.0, 640.0, paper);
        self.rect(0.0, 0.0, 1024.0, 96.0, bar);
        let title = ["Groups", "Supervisor lottery", "Meeting", "Upload report", "Review", "Finished work"][step];
        self.title(title, 36.0, 66.0, 44, WHITE);
        match step {
            0 => {
                for (x, head) in [(36.0, "Group"), (330.0, "Students"), (560.0, "Area of interest")] {
                    self.bold(head, x, 142.0, 30, soft);
                }
                let rows = [
                    ("Group 1", "3", 0),
                    ("Group 2", "2", 1),
                    ("Group 3", "3", 2),
                    ("Group 4", "3", 0),
                    ("Group 5", "2", 2),
                    ("Group 6", "3", 1),
                ];
                for (i, (name, many, area)) in rows.into_iter().enumerate() {
                    let y = 164.0 + i as f64 * 76.0;
                    self.rect(36.0, y, 948.0, 66.0, if shown > i { WHITE } else { "#e2e6fb" });
                    if shown > i {
                        self.bold(name, 56.0, y + 45.0, 36, ink);
                        self.text(many, 350.0, y + 45.0, 36, ink);
                        self.rect(560.0, y + 17.0, 32.0, 32.0, areas[area]);
                        self.text(["Networks", "Machine learning", "Web systems"][area], 612.0, y + 45.0, 36, ink);
                    }
                }
            }
            1 => {
                let modes = [("Area of interest", true), ("Rank", false), ("Both", false)];
                let mut x = 36.0;
                for (name, on) in modes {
                    let w = 60.0 + name.len() as f64 * 17.0;
                    self.rect(x, 126.0, w, 64.0, if on { ink } else { "#d8ddf7" });
                    self.bold(name, x + 28.0, 169.0, 34, if on { WHITE } else { ink });
                    x += w + 18.0;
                }
                let people = [("Networks", "3 places"), ("Machine learning", "2 places"), ("Web systems", "3 places")];
                for (i, (area, room)) in people.into_iter().enumerate() {
                    let y = 224.0 + i as f64 * 94.0;
                    self.rect(36.0, y, 948.0, 80.0, WHITE);
                    self.rect(36.0, y, 16.0, 80.0, areas[i]);
                    self.bold(["Supervisor A", "Supervisor B", "Supervisor C"][i], 76.0, y + 53.0, 38, ink);
                    self.text(area, 400.0, y + 53.0, 36, ink);
                    self.right(room, 960.0, y + 53.0, 36, soft);
                }
                let text = ["Preview", "Preview: 6 of 6 matched", "Every group has a supervisor"][shown.min(2)];
                self.rect(36.0, 520.0, 948.0, 88.0, if shown > 1 { GOOD } else { ink });
                self.title(text, 68.0, 577.0, 38, WHITE);
            }
            2 => {
                self.bold("Group 2 with Supervisor B", 36.0, 160.0, 44, ink);
                self.text("Tuesday, 11:00", 36.0, 212.0, 36, soft);
                for i in 0..3 {
                    let y = 246.0 + i as f64 * 88.0;
                    self.rect(36.0, y, 948.0, 76.0, WHITE);
                    self.bold(["Student one", "Student two", "Student three"][i], 64.0, y + 51.0, 38, ink);
                    let here = shown > i + 1;
                    self.mark(916.0, y + 18.0, here, if here { GOOD } else { soft });
                    if here {
                        self.right("Present", 896.0, y + 51.0, 34, GOOD);
                    }
                }
                self.rect(36.0, 526.0, 948.0, 84.0, if shown > 4 { GOOD } else { "#d8ddf7" });
                self.title(
                    if shown > 4 { "Attendance saved" } else { "Save attendance" },
                    68.0,
                    581.0,
                    36,
                    if shown > 4 { WHITE } else { ink },
                );
            }
            3 => {
                self.0.set_line_dash(&js_sys::Array::of2(&26.0.into(), &18.0.into())).ok();
                self.frame(44.0, 132.0, 936.0, 320.0, 6.0, soft);
                self.0.set_line_dash(&js_sys::Array::new()).ok();
                if shown == 0 {
                    self.title("Drop the report here", 200.0, 290.0, 50, ink);
                    self.text("PDF, PPT or PPTX, up to 20 MB", 268.0, 348.0, 38, soft);
                } else {
                    self.report(92.0, 156.0, 0.72);
                    self.bold("final-report.pdf", 320.0, 270.0, 50, ink);
                    self.text("Version 1", 320.0, 330.0, 38, soft);
                }
                self.rect(44.0, 486.0, 936.0, 34.0, "#d8ddf7");
                self.rect(44.0, 486.0, 312.0 * shown.saturating_sub(1).min(3) as f64, 34.0, GOOD);
                let done = shown > 3;
                self.title(
                    if done { "Submitted" } else { "Waiting for the file" },
                    44.0,
                    592.0,
                    44,
                    if done { GOOD } else { soft },
                );
            }
            4 => {
                self.rect(0.0, 96.0, 420.0, 544.0, "#c3caf0");
                self.report(36.0, 112.0, 1.36);
                self.title("Comments", 456.0, 162.0, 38, ink);
                // The pen leaves its marks one after another.
                if shown > 0 {
                    self.rect(64.0, 292.0, 250.0, 20.0, "rgba(255,206,40,.75)");
                }
                if shown > 1 {
                    self.0.set_stroke_style_str(WRONG);
                    self.0.set_line_width(7.0);
                    self.0.begin_path();
                    let _ = self.0.ellipse(302.0, 420.0, 48.0, 62.0, 0.1, 0.0, TAU);
                    self.0.stroke();
                }
                if shown > 2 {
                    self.line(&[(66.0, 548.0), (140.0, 540.0), (214.0, 550.0), (300.0, 541.0)], 7.0, WRONG);
                }
                let notes = [
                    ("#ffce28", "Say why this matters."),
                    (WRONG, "Where is this from?"),
                    (WRONG, "Shorten this part."),
                ];
                for (i, (mark, note)) in notes.into_iter().enumerate() {
                    if shown > i {
                        let y = 190.0 + i as f64 * 102.0;
                        self.rect(456.0, y, 532.0, 88.0, WHITE);
                        self.rect(456.0, y, 14.0, 88.0, mark);
                        self.bold(note, 494.0, y + 57.0, 40, ink);
                    }
                }
                let text = ["Send feedback", "Feedback sent", "Version 2 is in"][shown.saturating_sub(3).min(2)];
                self.rect(456.0, 520.0, 532.0, 92.0, if shown > 3 { GOOD } else { ink });
                self.title(text, 490.0, 580.0, 42, WHITE);
            }
            _ => {
                self.rect(36.0, 126.0, 948.0, 70.0, WHITE);
                self.text("Search by title, author or year", 64.0, 173.0, 36, soft);
                for i in 0..3 {
                    let y = 220.0 + i as f64 * 132.0;
                    let fresh = i == 0;
                    self.rect(36.0, y, 948.0, 116.0, if fresh && shown == 0 { "#e2e6fb" } else { WHITE });
                    if !fresh || shown > 0 {
                        self.bold(
                            ["Smart irrigation", "Bangla handwriting", "Campus network plan"][i],
                            64.0,
                            y + 52.0,
                            40,
                            ink,
                        );
                        self.text(
                            ["Approved today", "Approved in 2025", "Approved in 2024"][i],
                            64.0,
                            y + 95.0,
                            33,
                            soft,
                        );
                        self.right("Download", 956.0, y + 72.0, 36, bar);
                    }
                }
            }
        }
        let page = &PRINTS[REPORT];
        let (x, y) = (page.from.0 as f64 * 4.0, page.from.1 as f64 * 4.0);
        self.report(x, y, 1.0);
        if step == 5 && shown > 0 {
            self.0.save();
            let _ = self.0.translate(x + 128.0, y + 212.0);
            let _ = self.0.rotate(-0.2);
            self.rect(-112.0, -34.0, 224.0, 68.0, WHITE);
            self.frame(-108.0, -30.0, 216.0, 60.0, 7.0, GOOD);
            self.0.set_text_align("center");
            self.title("Approved", 0.0, 13.0, 36, GOOD);
            self.0.set_text_align("left");
            self.0.restore();
        }
    }

    fn heart(&self, x: f64, y: f64, size: f64, ink: &str) {
        let c = &self.0;
        c.set_fill_style_str(ink);
        c.begin_path();
        c.move_to(x, y + size * 0.42);
        c.bezier_curve_to(x - size * 0.8, y - size * 0.1, x - size * 0.4, y - size * 0.62, x, y - size * 0.2);
        c.bezier_curve_to(x + size * 0.4, y - size * 0.62, x + size * 0.8, y - size * 0.1, x, y + size * 0.42);
        c.fill();
    }

    /// The pictures of three posts: rain, a hill, and tea.
    fn cover(&self, which: usize, x: f64, y: f64, w: f64, h: f64) {
        let (sky, sun, land) =
            [("#3a4a9c", "#c9d4ff", "#1b2358"), ("#ffb37a", "#fff0c4", "#2f8f63"), ("#ffd9df", "#e2186a", "#8b3f2a")]
                [which];
        self.rect(x, y, w, h, sky);
        let round = w.min(h);
        self.dot(x + w * 0.72, y + h * 0.36, (round * 0.17, round * 0.17), sun);
        self.0.set_fill_style_str(land);
        self.0.begin_path();
        for (a, b) in [(0.0, 1.0), (0.0, 0.76), (0.3, 0.5), (0.55, 0.74), (0.8, 0.6), (1.0, 0.8), (1.0, 1.0)] {
            self.0.line_to(x + a * w, y + b * h);
        }
        self.0.fill();
        if which == 0 {
            for i in 0..9 {
                let (a, b) = (x + (0.08 + i as f64 * 0.1) * w, y + (0.12 + (i * 5 % 4) as f64 * 0.12) * h);
                self.line(&[(a, b), (a - w * 0.03, b + h * 0.16)], round * 0.018, "#dfe6ff");
            }
        }
    }

    fn blog(&self, step: usize, shown: usize) {
        let (paper, ink, soft, hot, pale) = ("#f4f6fb", "#0c0e20", "#5a6080", "#d6145c", "#dde2ee");
        let titles = ["Rain over Chattogram", "A walk up the hill", "Tea at the station"];
        let french = step == 4 && shown > 0;
        self.rect(0.0, 0.0, 1024.0, 640.0, paper);
        self.rect(0.0, 0.0, 1024.0, 96.0, ink);
        self.title("InkByte", 36.0, 66.0, 46, WHITE);
        self.dot(262.0, 56.0, (11.0, 11.0), hot);
        if step == 0 {
            self.right("Admin panel", 984.0, 62.0, 36, WHITE);
        } else {
            for (x, name, on) in [(850.0, "EN", !french), (930.0, "FR", french)] {
                self.rect(x, 24.0, 66.0, 50.0, if on { hot } else { "#30344e" });
                self.bold(name, x + 13.0, 61.0, 33, WHITE);
            }
            self.bold(if french { "Accueil" } else { "Home" }, 540.0, 62.0, 36, WHITE);
            self.bold("Blog", 706.0, 62.0, 36, WHITE);
        }
        match step {
            0 => {
                self.bold("Title", 36.0, 140.0, 30, soft);
                self.rect(36.0, 154.0, 600.0, 74.0, WHITE);
                self.frame(36.0, 154.0, 600.0, 74.0, 4.0, pale);
                if shown > 0 {
                    self.bold(titles[0], 58.0, 205.0, 42, ink);
                }
                self.rect(36.0, 252.0, 600.0, 354.0, WHITE);
                if shown > 1 {
                    self.print(62.0, 282.0, 548.0, 9, 34.0, "#aab0c8");
                }
                self.bold("Picture", 676.0, 140.0, 30, soft);
                self.rect(676.0, 154.0, 308.0, 180.0, pale);
                if shown > 2 {
                    self.cover(0, 676.0, 154.0, 308.0, 180.0);
                }
                self.bold("Categories", 676.0, 378.0, 30, soft);
                for (i, name) in ["Travel", "Photos"].into_iter().enumerate() {
                    let x = 676.0 + i as f64 * 160.0;
                    self.rect(x, 394.0, 146.0, 62.0, if shown > 3 { ink } else { pale });
                    self.bold(name, x + 20.0, 436.0, 35, if shown > 3 { WHITE } else { soft });
                }
                let live = shown > 4;
                self.rect(676.0, 506.0, 308.0, 100.0, if live { GOOD } else { pale });
                self.mark(700.0, 536.0, live, if live { "#06683b" } else { soft });
                self.title("Published", 762.0, 569.0, 38, if live { WHITE } else { soft });
            }
            1 => {
                self.rect(36.0, 122.0, 560.0, 70.0, WHITE);
                self.frame(36.0, 122.0, 560.0, 70.0, 4.0, if shown > 0 { hot } else { pale });
                let word = ["Search by title", "ra", "rain", "rain", "rain"][shown.min(4)];
                self.text(word, 60.0, 170.0, 40, if shown > 0 { ink } else { soft });
                for (x, w, name, on) in [(620.0, 170.0, "Travel", shown > 2), (806.0, 178.0, "Popular", shown > 3)] {
                    self.rect(x, 122.0, w, 70.0, if on { ink } else { pale });
                    self.bold(name, x + 28.0, 169.0, 38, if on { WHITE } else { soft });
                }
                // What doesn't match goes, and the rest moves up.
                let rows = if shown > 1 { 1 } else { 3 };
                for i in 0..rows {
                    let y = 218.0 + i as f64 * 136.0;
                    self.rect(36.0, y, 948.0, 122.0, WHITE);
                    self.cover(i, 36.0, y, 180.0, 122.0);
                    self.bold(titles[i], 244.0, y + 55.0, 42, ink);
                    self.text(
                        ["Travel, 2 min read", "Travel, 3 min read", "Food, 1 min read"][i],
                        244.0,
                        y + 98.0,
                        32,
                        soft,
                    );
                    self.heart(890.0, y + 62.0, 40.0, hot);
                    self.right(["41", "27", "19"][i], 850.0, y + 75.0, 38, ink);
                }
                if shown > 1 {
                    self.title("1 post found", 36.0, 410.0, 40, hot);
                }
            }
            2 => {
                self.cover(0, 36.0, 122.0, 948.0, 270.0);
                self.title(titles[0], 36.0, 452.0, 48, ink);
                self.print(36.0, 482.0, 560.0, 4, 34.0, "#aab0c8");
                self.rect(676.0, 480.0, 308.0, 128.0, if shown > 0 { hot } else { WHITE });
                let (mark, words) = if shown > 0 { (WHITE, WHITE) } else { (hot, ink) };
                self.heart(748.0, 546.0, 76.0, mark);
                self.title(&(41 + shown).to_string(), 826.0, 570.0, 70, words);
            }
            3 => {
                self.title("Comments", 36.0, 162.0, 44, ink);
                let notes = [
                    ("Reader one", "Which bridge is that?", "#ffb03c"),
                    ("Reader two", "The one by the old port.", "#3c96dc"),
                    ("Reader one", "Going there on Friday!", "#ffb03c"),
                ];
                for (i, (who, says, face)) in notes.into_iter().enumerate() {
                    if shown > i {
                        let y = 190.0 + i as f64 * 142.0;
                        self.rect(36.0, y, 948.0, 126.0, WHITE);
                        self.dot(98.0, y + 63.0, (38.0, 38.0), face);
                        self.bold(who, 164.0, y + 52.0, 34, soft);
                        self.bold(says, 164.0, y + 99.0, 42, ink);
                    }
                }
            }
            _ => {
                self.title(if french { "Derniers articles" } else { "Latest posts" }, 36.0, 166.0, 50, ink);
                for i in 0..3 {
                    let x = 36.0 + i as f64 * 322.0;
                    self.rect(x, 196.0, 304.0, 412.0, WHITE);
                    self.cover(i, x, 196.0, 304.0, 210.0);
                    self.print(x + 20.0, 430.0, 264.0, 3, 30.0, "#aab0c8");
                    self.bold(if french { "Lire la suite" } else { "Read more" }, x + 20.0, 576.0, 38, hot);
                }
            }
        }
        // The posts as cards, on their way to the site and to its readers.
        for i in 0..3 {
            let page = &PRINTS[INVOICE + i];
            let (x, y) = (page.from.0 as f64 * 4.0, page.from.1 as f64 * 4.0);
            self.rect(x, y, 168.0, 240.0, WHITE);
            self.cover(i, x, y, 168.0, 118.0);
            self.rect(x + 14.0, y + 134.0, 130.0, 16.0, ink);
            self.print(x + 14.0, y + 164.0, 138.0, 4, 16.0, "#8d95b4");
        }
    }

    fn market(&self, step: usize, shown: usize) {
        let (paper, bar, ink, soft, pale) = ("#fff6ea", "#8a2408", "#2a0c04", "#8a5a44", "#f3dcc6");
        let sides = ["#ff6b4a", "#ffc02e", "#2f9e78", "#5a6cf0"];
        self.rect(0.0, 0.0, 1024.0, 640.0, paper);
        self.rect(0.0, 0.0, 1024.0, 96.0, bar);
        self.title(
            ["Price", "Search", "Counter", "Auction, as the seller sees it", "Payment"][step],
            36.0,
            66.0,
            44,
            WHITE,
        );
        match step {
            0 => {
                let rules = [
                    ("Rate for this customer", "none"),
                    ("Medicine", "100.00"),
                    ("Company", "less 5%"),
                    ("Tier: wholesale", "less 3%"),
                ];
                for (i, (name, says)) in rules.into_iter().enumerate() {
                    let y = 120.0 + i as f64 * 92.0;
                    self.rect(36.0, y, 948.0, 80.0, if shown > i { WHITE } else { pale });
                    if shown > i {
                        self.rect(36.0, y, 16.0, 80.0, sides[i]);
                        self.bold(name, 80.0, y + 54.0, 40, ink);
                        self.right(says, 956.0, y + 54.0, 40, soft);
                    }
                }
                let done = shown > 4;
                self.rect(36.0, 500.0, 948.0, 110.0, if done { GOOD } else { pale });
                self.title("Price", 76.0, 573.0, 50, if done { WHITE } else { soft });
                if done {
                    self.right("92.15", 950.0, 578.0, 64, WHITE);
                }
            }
            1 => {
                self.rect(36.0, 124.0, 948.0, 100.0, WHITE);
                self.frame(36.0, 124.0, 948.0, 100.0, 6.0, bar);
                let word = ["", "প্যারা", "প্যারাসি", "প্যারাসিটামল", "প্যারাসিটামল"][shown.min(4)];
                self.bold(
                    if shown == 0 { "Search" } else { word },
                    68.0,
                    194.0,
                    54,
                    if shown == 0 { soft } else { ink },
                );
                let rows = [("Paracetamol 500 mg", "Tablet"), ("Paracetamol 120 mg", "Syrup")];
                for (i, (name, kind)) in rows.into_iter().enumerate() {
                    if shown > 3 {
                        let y = 258.0 + i as f64 * 126.0;
                        self.rect(36.0, y, 948.0, 110.0, WHITE);
                        self.rect(36.0, y, 16.0, 110.0, if i == 0 { GOOD } else { "#ffc02e" });
                        self.bold(name, 84.0, y + 70.0, 46, ink);
                        self.right(kind, 950.0, y + 70.0, 38, soft);
                    }
                }
                if shown > 3 {
                    self.text("“Parasitamol” finds them too.", 36.0, 574.0, 42, soft);
                }
            }
            2 => {
                self.bold("In stock", 36.0, 172.0, 46, ink);
                let left = if shown > 2 { "0" } else { "1" };
                self.title(left, 880.0, 200.0, 100, if shown > 2 { WRONG } else { ink });
                let people = [
                    ("Buyer one", ["wants it", "holds the lock", "bought it"][shown.saturating_sub(1).min(2)], GOOD),
                    (
                        "Buyer two",
                        ["wants it", "has to wait", "has to wait", "Out of stock"][shown.saturating_sub(1).min(3)],
                        WRONG,
                    ),
                ];
                for (i, (who, says, tone)) in people.into_iter().enumerate() {
                    let y = 240.0 + i as f64 * 150.0;
                    let on = shown > i.min(shown) && shown > 0;
                    self.rect(36.0, y, 948.0, 130.0, if on { WHITE } else { pale });
                    self.bold(who, 76.0, y + 82.0, 46, ink);
                    if on {
                        let over = if i == 0 { shown > 1 } else { shown > 3 };
                        self.right(says, 946.0, y + 82.0, 46, if over { tone } else { soft });
                    }
                }
                self.text("One at a time: the stock row is locked.", 36.0, 594.0, 40, soft);
            }
            3 => {
                for (i, sum) in ["4,200", "4,650", "4,400"].into_iter().enumerate() {
                    let y = 124.0 + i as f64 * 118.0;
                    let best = i == 1 && shown > 3;
                    self.rect(
                        36.0,
                        y,
                        948.0,
                        104.0,
                        if best {
                            GOOD
                        } else if shown > i {
                            WHITE
                        } else {
                            pale
                        },
                    );
                    if shown > i {
                        self.bold(
                            ["Bidder 1", "Bidder 2", "Bidder 3"][i],
                            76.0,
                            y + 68.0,
                            44,
                            if best { WHITE } else { soft },
                        );
                        self.right(sum, 950.0, y + 70.0, 54, if best { WHITE } else { ink });
                    }
                }
                self.rect(36.0, 494.0, 948.0, 112.0, pale);
                self.text("No names. And each bidder sees", 68.0, 540.0, 38, ink);
                self.text("only their own bid.", 68.0, 586.0, 38, ink);
            }
            _ => {
                self.bold("Invoice 1024", 36.0, 168.0, 46, ink);
                self.right("92.15", 984.0, 168.0, 50, ink);
                for i in 0..3 {
                    let y = 204.0 + i as f64 * 92.0;
                    let here = shown > i + (i > 0) as usize;
                    self.rect(36.0, y, 948.0, 80.0, if here { WHITE } else { pale });
                    if here {
                        self.bold(["Report 1", "Report 2", "Report 3"][i], 72.0, y + 54.0, 40, ink);
                        let says = if i == 0 { "checked, counted" } else { "already counted" };
                        self.right(says, 952.0, y + 54.0, 40, if i == 0 { GOOD } else { soft });
                    }
                }
                let paid = shown > 1;
                self.rect(36.0, 500.0, 948.0, 110.0, if paid { GOOD } else { pale });
                self.title(
                    if paid { "Paid once" } else { "Waiting for payment" },
                    76.0,
                    573.0,
                    48,
                    if paid { WHITE } else { soft },
                );
            }
        }
    }

    fn pharmacy(&self, step: usize, shown: usize) {
        let (paper, bar, ink, soft) = ("#effbf6", "#00554b", "#04302a", "#40716a");
        let suppliers = ["#ffc446", "#ff7668", "#6cbeff"];
        self.label("Server", WHITE, bar);
        let goods = [
            ("Paracetamol", "12", "50", 2),
            ("Omeprazole", "4", "30", 1),
            ("Cetirizine", "0", "20", 1),
            ("Metformin", "7", "40", 2),
            ("Salbutamol", "2", "10", 0),
        ];
        for (i, back) in suppliers.into_iter().enumerate() {
            let (x, y) = (PRINTS[INVOICE + i].from.0 as f64 * 4.0, PRINTS[INVOICE + i].from.1 as f64 * 4.0);
            self.rect(x, y, 168.0, 240.0, WHITE);
            self.rect(x, y, 168.0, 56.0, back);
            self.title("Invoice", x + 14.0, y + 38.0, 28, ink);
            self.bold(["Supplier A", "Supplier B", "Supplier C"][i], x + 14.0, y + 88.0, 24, ink);
            let lines = goods.iter().filter(|g| g.3 == i);
            for (k, (name, _, need, _)) in lines.enumerate() {
                self.text(name, x + 14.0, y + 126.0 + k as f64 * 32.0, 21, ink);
                self.right(need, x + 156.0, y + 126.0 + k as f64 * 32.0, 21, ink);
            }
            if step == 1 && shown > 3 {
                self.dot(x + 134.0, y + 206.0, (24.0, 24.0), GOOD);
                self.tick(x + 118.0, y + 190.0, 32.0, WHITE);
            }
        }
        match step {
            0 | 1 => {
                self.phone(paper, bar, if step == 0 { "Short list" } else { "Orders" });
                if step == 0 {
                    self.bold("Left", 306.0, 186.0, 30, soft);
                    self.bold("Need", 400.0, 186.0, 30, soft);
                }
                for (i, (name, left, need, supplier)) in goods.into_iter().enumerate() {
                    if step == 0 && shown <= i {
                        break;
                    }
                    let y = 206.0 + i as f64 * 116.0;
                    self.rect(24.0, y, 464.0, 100.0, WHITE);
                    // Each line takes the colour of its supplier in turn.
                    let sorted = step == 1 && shown > supplier;
                    self.rect(24.0, y, if sorted { 464.0 } else { 0.0 }, 100.0, suppliers[supplier]);
                    self.bold(name, 44.0, y + 63.0, 37, ink);
                    if step == 0 {
                        self.right(left, 360.0, y + 63.0, 38, if left == "0" { WRONG } else { soft });
                    }
                    self.right(need, 466.0, y + 63.0, 42, ink);
                }
                let (text, back) = match (step, shown) {
                    (0, 5..) => ("Everything saved", GOOD),
                    (0, _) => ("Saving…", soft),
                    (_, 4..) => ("3 orders saved", GOOD),
                    _ => ("Sorting…", soft),
                };
                self.rect(24.0, 860.0, 464.0, 110.0, back);
                self.title(text, 52.0, 929.0, 36, WHITE);
            }
            2 => {
                self.phone(paper, bar, "Receive");
                self.bold("Ordered", 230.0, 186.0, 30, soft);
                self.bold("Came", 394.0, 186.0, 30, soft);
                let came = ["50", "30", "20", "40", "8"];
                for (i, (name, _, need, _)) in goods.into_iter().enumerate() {
                    let y = 206.0 + i as f64 * 116.0;
                    let counted = shown > i;
                    let short = came[i] != need;
                    self.rect(24.0, y, 464.0, 100.0, if counted && short { "#ffe3c2" } else { WHITE });
                    self.bold(name, 44.0, y + 63.0, 36, ink);
                    self.right(need, 344.0, y + 63.0, 38, soft);
                    if counted {
                        self.right(came[i], 466.0, y + 63.0, 42, if short { WRONG } else { GOOD });
                    }
                }
                let done = shown > 4;
                self.rect(24.0, 832.0, 464.0, 138.0, if done { WRONG } else { soft });
                self.title(if done { "2 still owed" } else { "Counting…" }, 52.0, 892.0, 38, WHITE);
                self.text(if done { "Salbutamol, Supplier A" } else { "Line by line" }, 52.0, 942.0, 32, WHITE);
            }
            3 => {
                self.phone(paper, bar, "Account");
                self.bold("Supplier B", 32.0, 196.0, 40, ink);
                let lines = [
                    ("Goods received", "9,600", "+", ink),
                    ("Discount", "480", "−", GOOD),
                    ("Paid", "5,000", "−", GOOD),
                    ("Paid twice by mistake", "5,000", "−", GOOD),
                    ("Correction", "5,000", "+", WRONG),
                ];
                for (i, (name, sum, sign, tone)) in lines.into_iter().enumerate() {
                    if shown > i {
                        let y = 222.0 + i as f64 * 112.0;
                        self.rect(24.0, y, 464.0, 98.0, if i == 4 { "#ffe3c2" } else { WHITE });
                        self.bold(name, 42.0, y + 41.0, 32, ink);
                        self.right(&[sign, " ৳", sum].concat(), 470.0, y + 84.0, 38, tone);
                    }
                }
                let left = ["৳0", "৳9,600", "৳9,120", "৳4,120", "−৳880", "৳4,120"][shown.min(5)];
                self.rect(24.0, 824.0, 464.0, 146.0, bar);
                self.text("Still to pay", 48.0, 880.0, 34, WHITE);
                self.title(left, 48.0, 942.0, 54, WHITE);
            }
            _ => {
                let online = shown > 3;
                self.phone(paper, if online { bar } else { "#3b4a48" }, if online { "Back online" } else { "Offline" });
                self.bold("Entries", 32.0, 196.0, 40, ink);
                for (i, name) in ["Short list, 3 lines", "Payment, ৳1,200", "Goods received"].into_iter().enumerate()
                {
                    if shown > i {
                        let y = 226.0 + i as f64 * 156.0;
                        let sent = shown > i + 4;
                        self.rect(24.0, y, 464.0, 138.0, WHITE);
                        self.rect(24.0, y, 14.0, 138.0, if sent { GOOD } else { "#ffb02e" });
                        self.bold(name, 62.0, y + 56.0, 38, ink);
                        self.text(
                            if sent { "Counted once" } else { "Waiting on this phone" },
                            62.0,
                            y + 104.0,
                            33,
                            if sent { GOOD } else { soft },
                        );
                        if sent {
                            self.tick(420.0, y + 46.0, 46.0, GOOD);
                        }
                    }
                }
                let (text, back) = match shown {
                    0..=3 => (["Nothing waiting", "1 waiting", "2 waiting", "3 waiting"][shown], "#b86a00"),
                    4..=6 => ("Sending…", soft),
                    _ => ("All sent", GOOD),
                };
                self.rect(24.0, 860.0, 464.0, 110.0, back);
                self.title(text, 52.0, 929.0, 38, WHITE);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_screen_only_ever_shows_more() {
        for (tale, project) in content::tales().enumerate() {
            for step in 0..project.story.len() {
                let m = moments(tale, step);
                assert!(m.windows(2).all(|w| w[0] < w[1]) && m.iter().all(|t| *t < 0.9), "{tale} {step}");
            }
        }
    }
}
