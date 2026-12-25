//! WebGL2 drawing: one draw call that blends every particle between two shapes.

use crate::app::{self, Screen};
use crate::ride::{self, Builder, Indoors, Ride, RideFrame};
pub use crate::shapes::Random;
use crate::shapes::{self, Motion, Point, Pose};
use crate::tale;
use content::{Rgb, World};
use std::collections::HashMap;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{
    HtmlCanvasElement, HtmlImageElement, WebGl2RenderingContext as Gl, WebGlBuffer, WebGlContextAttributes,
    WebGlPowerPreference, WebGlProgram, WebGlShader, WebGlTexture, WebGlUniformLocation,
};

/// Positions are stored as 16-bit fractions of this. Must match points.vert.
const UNIT: f32 = 8.0;
/// From the eye to the middle of the scene. Must match points.vert.
const DISTANCE: f32 = 6.0;
/// Half the visible height, in world units, at the middle of the scene.
pub const HALF_HEIGHT: f32 = 1.8;
const STRIDE: i32 = 20;

/// The one shape that turns into a photo.
pub const PORTRAIT: &str = "portrait";

/// A shape where it stands right now.
#[derive(Clone, Copy)]
pub struct Placed {
    pub shape: &'static str,
    pub pose: Pose,
    pub offset: [f32; 3],
}

pub struct Frame {
    pub from: Placed,
    pub to: Placed,
    pub mix: f32,
    pub time: f32,
    pub birth: f32,
    /// The extra turn that follows the pointer.
    pub lean: (f32, f32),
    pub pointer: (f32, f32),
    pub push: f32,
    pub ripple: (f32, f32, f32),
    pub above: &'static World,
    pub below: &'static World,
    /// Where one world ends and the next begins, 0 at the top and 1 at the bottom.
    pub edge: f32,
    /// How far the photo has replaced the portrait dots.
    pub photo: f32,
    /// Share of the canvas to draw into, from its bottom left corner.
    pub quality: f32,
}

pub struct Program {
    pub program: WebGlProgram,
    uniforms: HashMap<&'static str, Option<WebGlUniformLocation>>,
}

impl Program {
    pub fn new(gl: &Gl, draft: Draft, names: &[&'static str]) -> Result<Self, JsValue> {
        let program = finish(gl, draft)?;
        let uniforms = names.iter().map(|n| (*n, gl.get_uniform_location(&program, n))).collect();
        Ok(Program { program, uniforms })
    }

    pub fn at(&self, name: &str) -> Option<&WebGlUniformLocation> {
        self.uniforms.get(name).and_then(|u| u.as_ref())
    }
}

pub struct Renderer {
    gl: Gl,
    points: Program,
    photo: Program,
    image: Option<WebGlTexture>,
    logos: Option<WebGlTexture>,
    /// What the apps in the projects' stories show.
    screen: Option<Screen>,
    /// Goes up when the fonts have arrived.
    pub fresh: u8,
    buffers: HashMap<&'static str, WebGlBuffer>,
    count: usize,
    ride: Option<Ride>,
    builder: Option<Builder>,
    /// Something the page relies on could not be built.
    pub broken: bool,
}

pub fn scaled((w, h): (i32, i32), quality: f32) -> (i32, i32) {
    let part = |v: i32| ((v as f32 * quality).round() as i32).max(1);
    (part(w), part(h))
}

const PHOTO_UNIFORMS: [&str; 6] = ["uPose", "uOffset", "uLens", "uShown", "uEdge", "uHome"];
const UNIFORMS: [&str; 25] = [
    "uPoseA", "uPoseB", "uOffsetA", "uOffsetB", "uWobbleA", "uWobbleB", "uMix", "uTime", "uBirth", "uPixels", "uPush",
    "uLens", "uPointer", "uRipple", "uLowA", "uHighA", "uHotA", "uLowB", "uHighB", "uHotB", "uGlowA", "uGlowB",
    "uEdge", "uPhoto", "uHome",
];

impl Renderer {
    pub fn new(canvas: &HtmlCanvasElement, count: usize) -> Result<Self, JsValue> {
        let options = WebGlContextAttributes::new();
        options.set_alpha(true);
        options.set_antialias(false);
        options.set_depth(false);
        // Without a real GPU the plain page is better than a slideshow.
        options.set_fail_if_major_performance_caveat(true);
        options.set_power_preference(WebGlPowerPreference::HighPerformance);
        let gl: Gl = canvas
            .get_context_with_context_options("webgl2", &options)?
            .ok_or("WebGL2 is not available")?
            .dyn_into()?;
        // Both are handed over before waiting for either.
        let points = begin(&gl, include_str!("shaders/points.vert"), include_str!("shaders/points.frag"))?;
        let photo = begin(&gl, include_str!("shaders/photo.vert"), include_str!("shaders/photo.frag"))?;
        let points = Program::new(&gl, points, &UNIFORMS)?;
        let photo = Program::new(&gl, photo, &PHOTO_UNIFORMS)?;
        for slot in 0..6 {
            gl.enable_vertex_attrib_array(slot);
        }
        gl.enable(Gl::BLEND);
        gl.blend_func(Gl::ONE, Gl::ONE_MINUS_SRC_ALPHA);
        gl.clear_color(0.0, 0.0, 0.0, 0.0);
        Ok(Renderer {
            gl,
            points,
            photo,
            image: None,
            logos: None,
            screen: None,
            fresh: 0,
            buffers: HashMap::new(),
            count,
            ride: None,
            builder: None,
            broken: false,
        })
    }

    /// Takes the portrait photo once it has loaded.
    pub fn show(&mut self, image: &HtmlImageElement) -> Result<(), JsValue> {
        self.image = Some(self.texture(image)?);
        Ok(())
    }

    /// Takes the logos of his employers once they have loaded.
    pub fn show_logos(&mut self, image: &HtmlImageElement) -> Result<(), JsValue> {
        self.logos = Some(self.texture(image)?);
        Ok(())
    }

    fn texture(&self, image: &HtmlImageElement) -> Result<WebGlTexture, JsValue> {
        let gl = &self.gl;
        let texture = gl.create_texture().ok_or("no texture")?;
        gl.bind_texture(Gl::TEXTURE_2D, Some(&texture));
        gl.pixel_storei(Gl::UNPACK_PREMULTIPLY_ALPHA_WEBGL, 1);
        gl.tex_image_2d_with_u32_and_u32_and_html_image_element(
            Gl::TEXTURE_2D,
            0,
            Gl::RGBA as i32,
            Gl::RGBA,
            Gl::UNSIGNED_BYTE,
            image,
        )?;
        gl.generate_mipmap(Gl::TEXTURE_2D);
        gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_MIN_FILTER, Gl::LINEAR_MIPMAP_LINEAR as i32);
        gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_WRAP_S, Gl::CLAMP_TO_EDGE as i32);
        gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_WRAP_T, Gl::CLAMP_TO_EDGE as i32);
        Ok(texture)
    }

    pub fn has_photo(&self) -> bool {
        self.image.is_some()
    }

    /// Builds the next piece of the ride. Says if there was anything to build.
    pub fn prepare_ride(&mut self) -> bool {
        if self.ride.is_some() || self.broken {
            return false;
        }
        let small = self.count < 40_000;
        match self.builder.get_or_insert_with(|| Builder::new(small)).step(&self.gl) {
            Ok(None) => {}
            Ok(ride) => (self.ride, self.builder) = (ride, None),
            Err(error) => {
                self.broken = true;
                web_sys::console::warn_2(&"The page continues without 3D.".into(), &error);
            }
        }
        true
    }

    /// Plants flowers at a point of the window. Says if it hit the rickshaw.
    pub fn touch(&mut self, f: &RideFrame, aspect: f32, at: (f32, f32)) -> bool {
        self.ride.as_mut().is_some_and(|ride| ride.touch(&self.gl, f, aspect, at))
    }

    pub fn is_ready(&self, shape: &str) -> bool {
        self.buffers.contains_key(shape)
    }

    /// Builds a shape and hands it to the GPU, once.
    pub fn prepare(&mut self, shape: &'static str) {
        if self.is_ready(shape) {
            return;
        }
        let Some(buffer) = self.gl.create_buffer() else { return };
        self.gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&buffer));
        self.gl.buffer_data_with_u8_array(Gl::ARRAY_BUFFER, &pack(&shapes::build(shape, self.count)), Gl::STATIC_DRAW);
        self.buffers.insert(shape, buffer);
    }

    fn at(&self, name: &str) -> Option<&WebGlUniformLocation> {
        self.points.at(name)
    }

    fn attach(&self, shape: &str, first_slot: u32) {
        let gl = &self.gl;
        gl.bind_buffer(Gl::ARRAY_BUFFER, self.buffers.get(shape));
        gl.vertex_attrib_pointer_with_i32(first_slot, 4, Gl::SHORT, true, STRIDE, 0);
        gl.vertex_attrib_pointer_with_i32(first_slot + 1, 4, Gl::SHORT, true, STRIDE, 8);
        gl.vertex_attrib_pointer_with_i32(first_slot + 2, 4, Gl::UNSIGNED_BYTE, true, STRIDE, 16);
    }

    fn hold(&self, side: &str, placed: &Placed, f: &Frame) {
        let gl = &self.gl;
        let pose = placed.pose;
        let yaw = pose.yaw + pose.swing * (f.time * 0.35).sin() + f.lean.0;
        let turned = crate::math::turn(yaw, pose.pitch + f.lean.1, pose.scale);
        let name = |n: &str| [n, side].concat();
        gl.uniform_matrix3fv_with_f32_array(self.at(&name("uPose")), false, &turned);
        gl.uniform3fv_with_f32_array(self.at(&name("uOffset")), &placed.offset);
        gl.uniform1f(self.at(&name("uWobble")), pose.wobble);
    }

    fn paint(&self, side: &str, world: &World) {
        let gl = &self.gl;
        for (name, [r, g, b]) in [("uLow", world.low), ("uHigh", world.high), ("uHot", world.hot)] as [(&str, Rgb); 3] {
            let part = |v: u8| v as f32 / 255.0;
            gl.uniform3f(self.at(&[name, side].concat()), part(r), part(g), part(b));
        }
        gl.uniform1f(self.at(&["uGlow", side].concat()), world.glow);
    }

    /// Draws the ride in its band of the window and the particles in the rest.
    pub fn render(&mut self, f: &Frame, ride: Option<&RideFrame>) {
        let full = (self.gl.drawing_buffer_width(), self.gl.drawing_buffer_height());
        let (w, h) = scaled(full, f.quality);
        let Some(r) = ride else { return self.particles(f, None) };
        // Someone who scrolls straight here gets the rest at once.
        while self.prepare_ride() {}
        // The ride is taller than the window, so what is left is one piece.
        let y = |v: f32| ((1.0 - v) * h as f32).round() as i32;
        let rest = if r.band.0 > 0.0 { (y(r.band.0), h) } else { (0, y(r.band.1)) };
        self.particles(f, Some((0, rest.0, w, rest.1 - rest.0)));
        let Some(ride) = &mut self.ride else { return };
        // A project's story, or a class in the middle of the ride.
        let stage = match r.tale {
            Some(n) => content::tales().nth(n).map(|p| Indoors {
                tale: n,
                at: r.q,
                fade: 0.0,
                back: p.world.bg,
                // On a light page the floor is only a little darker.
                low: if p.world.glow > 0.0 { p.world.low } else { [150, 162, 214] },
            }),
            None => ride::inside(r.q),
        };
        if let Some(stage) = stage {
            if self.screen.is_none() {
                let document = web_sys::window().and_then(|w| w.document());
                self.screen = document.and_then(|d| Screen::new(&self.gl, &d).ok());
            }
            let (step, t) = tale::moment(stage.tale, stage.at);
            if let Some(screen) = &mut self.screen {
                let app = screen.show(&self.gl, app::page(stage.tale, step, t, self.fresh));
                ride.tell(&self.gl, r, (w, h), full, &stage, app);
            }
        } else {
            ride.draw(&self.gl, r, (w, h), full, self.logos.as_ref());
        }
    }

    fn particles(&mut self, f: &Frame, part: Option<(i32, i32, i32, i32)>) {
        self.gl.clear(Gl::COLOR_BUFFER_BIT);
        let Some((x, y, w, h)) = part else { return self.points(f) };
        if h > 0 {
            self.gl.enable(Gl::SCISSOR_TEST);
            self.gl.scissor(x, y, w, h);
            self.points(f);
            self.gl.disable(Gl::SCISSOR_TEST);
        }
    }

    fn points(&mut self, f: &Frame) {
        self.prepare(f.from.shape);
        self.prepare(f.to.shape);
        let gl = &self.gl;
        let (w, h) = scaled((gl.drawing_buffer_width(), gl.drawing_buffer_height()), f.quality);
        gl.viewport(0, 0, w, h);
        gl.use_program(Some(&self.points.program));
        self.attach(f.from.shape, 0);
        self.attach(f.to.shape, 3);
        self.hold("A", &f.from, f);
        self.hold("B", &f.to, f);
        self.paint("A", f.above);
        self.paint("B", f.below);

        let aspect = w as f32 / h as f32;
        let tan = HALF_HEIGHT / DISTANCE;
        gl.uniform2f(self.at("uLens"), tan * aspect, tan);
        gl.uniform1f(self.at("uMix"), f.mix);
        gl.uniform1f(self.at("uTime"), f.time);
        gl.uniform1f(self.at("uBirth"), f.birth);
        // Fewer particles are drawn larger, so shapes stay solid on phones.
        let scale = f.from.pose.scale + (f.to.pose.scale - f.from.pose.scale) * f.mix;
        let grain = (60_000.0 / self.count as f32).sqrt();
        gl.uniform1f(self.at("uPixels"), h as f32 / (2.0 * HALF_HEIGHT) * 0.0092 * grain * scale);
        gl.uniform1f(self.at("uPush"), f.push);
        gl.uniform2f(self.at("uPointer"), f.pointer.0, f.pointer.1);
        gl.uniform3f(self.at("uRipple"), f.ripple.0, f.ripple.1, f.ripple.2);
        gl.uniform1f(self.at("uEdge"), (1.0 - f.edge) * h as f32);
        let home = |w: &World| if w.bg == content::HOME.bg { 1.0 } else { 0.0 };
        let photo_in_b = f.from.shape != PORTRAIT;
        gl.uniform2f(self.at("uHome"), home(f.above), home(f.below));
        gl.uniform2f(self.at("uPhoto"), f.photo, if photo_in_b { 1.0 } else { 0.0 });
        gl.draw_arrays(Gl::POINTS, 0, self.count as i32);

        let Some(image) = self.image.as_ref().filter(|_| f.photo > 0.0) else { return };
        let (from, to) = (&f.from, &f.to);
        let along = match (from.shape == PORTRAIT, to.shape == PORTRAIT) {
            (true, true) => f.mix,
            (true, false) => 0.0,
            _ => 1.0,
        };
        let blend = |a: f32, b: f32| a + (b - a) * along;
        let pose = crate::math::turn(f.lean.0, f.lean.1, blend(from.pose.scale, to.pose.scale));
        let offset = [0, 1, 2].map(|i| blend(from.offset[i], to.offset[i]));
        let photo = &self.photo;
        gl.use_program(Some(&photo.program));
        gl.bind_texture(Gl::TEXTURE_2D, Some(image));
        gl.uniform_matrix3fv_with_f32_array(photo.at("uPose"), false, &pose);
        gl.uniform3fv_with_f32_array(photo.at("uOffset"), &offset);
        gl.uniform2f(photo.at("uLens"), tan * aspect, tan);
        gl.uniform1f(photo.at("uShown"), f.photo);
        gl.uniform1f(photo.at("uEdge"), (1.0 - f.edge) * h as f32);
        gl.uniform2f(photo.at("uHome"), home(f.above), home(f.below));
        gl.draw_arrays(Gl::TRIANGLE_STRIP, 0, 4);
    }
}

fn pack(points: &[Point]) -> Vec<u8> {
    let mut random = 0x2545_F491u32;
    let mut bytes = Vec::with_capacity(points.len() * STRIDE as usize);
    for p in points {
        random = random.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let short = |v: f32| ((v / UNIT).clamp(-1.0, 1.0) * 32767.0) as i16;
        let (a, t) = (p.at, p.travel);
        let phase = (p.phase * 32767.0) as i16;
        for v in [short(a.x), short(a.y), short(a.z), short(p.size), short(t.x), short(t.y), short(t.z), phase] {
            bytes.extend(v.to_le_bytes());
        }
        let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u8;
        let motion = match p.motion {
            Motion::Still => 0,
            Motion::Flow => 128,
        };
        bytes.extend([byte(p.tone), byte(p.hot), (random >> 24) as u8, motion]);
    }
    bytes
}

/// A program the graphics driver is still working on.
pub struct Draft {
    program: WebGlProgram,
    vertex: WebGlShader,
    fragment: WebGlShader,
}

/// Hands a program to the driver, which prepares it in the background.
pub fn begin(gl: &Gl, vertex: &str, fragment: &str) -> Result<Draft, JsValue> {
    let shader = |kind: u32, source: &str| -> Result<WebGlShader, JsValue> {
        let shader = gl.create_shader(kind).ok_or("no shader")?;
        gl.shader_source(&shader, source);
        gl.compile_shader(&shader);
        Ok(shader)
    };
    let (vertex, fragment) = (shader(Gl::VERTEX_SHADER, vertex)?, shader(Gl::FRAGMENT_SHADER, fragment)?);
    let program = gl.create_program().ok_or("no program")?;
    gl.attach_shader(&program, &vertex);
    gl.attach_shader(&program, &fragment);
    gl.link_program(&program);
    Ok(Draft { program, vertex, fragment })
}

/// Waits until the driver is done with it.
fn finish(gl: &Gl, Draft { program, vertex, fragment }: Draft) -> Result<WebGlProgram, JsValue> {
    if gl.get_program_parameter(&program, Gl::LINK_STATUS).is_truthy() {
        return Ok(program);
    }
    let log = [gl.get_shader_info_log(&vertex), gl.get_shader_info_log(&fragment), gl.get_program_info_log(&program)];
    Err(log.into_iter().flatten().collect::<Vec<_>>().join("\n").into())
}
