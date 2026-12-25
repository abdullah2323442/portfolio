//! WebGL2 drawing: a sun shadow pass, the instanced scene, then the sky.

use crate::labels;
use crate::math::{look_at, mul, ortho, perspective, v3, Mat4, Vec3};
use crate::scene::{self, Instances, HULL, LAMPS, STRIDE};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{
    Document, HtmlCanvasElement, WebGl2RenderingContext as Gl, WebGlBuffer, WebGlContextAttributes, WebGlFramebuffer,
    WebGlPowerPreference, WebGlProgram, WebGlShader, WebGlTexture, WebGlUniformLocation, WebGlVertexArrayObject,
};

const TAN_HALF_FOV: f32 = 0.2867; // 32 degrees, vertical

#[derive(Clone, Copy, PartialEq)]
pub struct Camera {
    pub eye: Vec3,
    pub target: Vec3,
    /// Where the target appears, in -1..1 screen units.
    pub shift: (f32, f32),
}

impl Camera {
    pub fn lerp(self, o: Self, t: f32) -> Self {
        Camera {
            eye: self.eye.lerp(o.eye, t),
            target: self.target.lerp(o.target, t),
            shift: (crate::math::lerp(self.shift.0, o.shift.0, t), crate::math::lerp(self.shift.1, o.shift.1, t)),
        }
    }

    /// Distance at which `width` world units fill `fraction` of the screen.
    pub fn distance_for(width: f32, fraction: f32, aspect: f32) -> f32 {
        width / fraction / 2.0 / (TAN_HALF_FOV * aspect)
    }

    fn basis(&self) -> (Vec3, Vec3, Vec3) {
        let f = self.target.sub(self.eye).normalize();
        let r = f.cross(v3(0.0, 1.0, 0.0)).normalize();
        (r, r.cross(f), f)
    }

    /// World direction through a screen point in -1..1 units.
    pub fn ray(&self, x: f32, y: f32, aspect: f32) -> Vec3 {
        let (r, u, f) = self.basis();
        f.add(r.scale((x - self.shift.0) * TAN_HALF_FOV * aspect))
            .add(u.scale((y - self.shift.1) * TAN_HALF_FOV))
            .normalize()
    }
}

struct Batch {
    vao: WebGlVertexArrayObject,
    instances: WebGlBuffer,
    vertices: i32,
    count: i32,
}

struct Program {
    program: WebGlProgram,
    uniforms: Vec<(&'static str, Option<WebGlUniformLocation>)>,
}

impl Program {
    fn at(&self, name: &str) -> Option<&WebGlUniformLocation> {
        self.uniforms.iter().find(|u| u.0 == name).and_then(|u| u.1.as_ref())
    }
}

pub struct Renderer {
    gl: Gl,
    main: Program,
    shadow: Program,
    sky: Program,
    sky_vao: WebGlVertexArrayObject,
    fixed: Batch,
    hull: Batch,
    stays: Batch,
    moving: Batch,
    labels: WebGlTexture,
    shadow_map: WebGlTexture,
    shadow_target: WebGlFramebuffer,
    shadow_size: i32,
}

pub fn scaled((w, h): (i32, i32), quality: f32) -> (i32, i32) {
    let part = |v: i32| ((v as f32 * quality).round() as i32).max(1);
    (part(w), part(h))
}

pub struct Frame<'a> {
    pub camera: Camera,
    /// Share of the canvas to draw into, from its bottom left corner.
    pub quality: f32,
    pub night: f32,
    pub time: f32,
    pub moving: &'a Instances,
}

impl Renderer {
    pub fn new(canvas: &HtmlCanvasElement, small_screen: bool) -> Result<Self, JsValue> {
        let options = WebGlContextAttributes::new();
        options.set_alpha(false);
        options.set_antialias(true);
        // Without a real GPU the still picture is better than a slideshow.
        options.set_fail_if_major_performance_caveat(true);
        options.set_power_preference(WebGlPowerPreference::HighPerformance);
        let gl: Gl = canvas
            .get_context_with_context_options("webgl2", &options)?
            .ok_or("WebGL2 is not available")?
            .dyn_into()?;

        let scene_vert = include_str!("shaders/scene.vert");
        let main = compile(&gl, scene_vert, include_str!("shaders/scene.frag"))?;
        let shadow = compile(&gl, scene_vert, include_str!("shaders/shadow.frag"))?;
        let sky = compile(&gl, include_str!("shaders/sky.vert"), include_str!("shaders/sky.frag"))?;

        let cube = cube_mesh();
        let fixed = batch(&gl, &cube, &scene::fixed())?;
        let moving = batch(&gl, &cube, &Instances(Vec::new()))?;
        let mut one = vec![0.0; STRIDE];
        one[3..6].fill(1.0);
        one[9] = HULL;
        one[10] = -1.0;
        let hull = batch(&gl, &scene::hull_mesh(), &Instances(one.clone()))?;
        one[6..9].copy_from_slice(&scene::linear([48, 62, 72]));
        one[9] = 0.0;
        let stays = batch(&gl, &scene::stays_mesh(), &Instances(one))?;

        let largest = gl.get_parameter(Gl::MAX_TEXTURE_SIZE)?.as_f64().unwrap_or(2048.0) as i32;
        let shadow_size = largest.min(if small_screen { 2048 } else { 4096 });
        let shadow_map = gl.create_texture().ok_or("no texture")?;
        gl.bind_texture(Gl::TEXTURE_2D, Some(&shadow_map));
        gl.tex_storage_2d(Gl::TEXTURE_2D, 1, Gl::DEPTH_COMPONENT24, shadow_size, shadow_size);
        for (key, value) in [
            (Gl::TEXTURE_COMPARE_MODE, Gl::COMPARE_REF_TO_TEXTURE),
            (Gl::TEXTURE_COMPARE_FUNC, Gl::LEQUAL),
            (Gl::TEXTURE_MIN_FILTER, Gl::LINEAR),
            (Gl::TEXTURE_MAG_FILTER, Gl::LINEAR),
            (Gl::TEXTURE_WRAP_S, Gl::CLAMP_TO_EDGE),
            (Gl::TEXTURE_WRAP_T, Gl::CLAMP_TO_EDGE),
        ] {
            gl.tex_parameteri(Gl::TEXTURE_2D, key, value as i32);
        }
        let shadow_target = gl.create_framebuffer().ok_or("no framebuffer")?;
        gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&shadow_target));
        gl.framebuffer_texture_2d(Gl::FRAMEBUFFER, Gl::DEPTH_ATTACHMENT, Gl::TEXTURE_2D, Some(&shadow_map), 0);
        gl.draw_buffers(&js_sys::Array::of1(&JsValue::from(Gl::NONE)));
        gl.bind_framebuffer(Gl::FRAMEBUFFER, None);

        let main = finish(
            &gl,
            main,
            &["uView", "uSun", "uEye", "uSunDir", "uNight", "uTime", "uLamps", "uLabels", "uShadow"],
        )?;
        let shadow = finish(&gl, shadow, &["uView"])?;
        let sky = finish(&gl, sky, &["uRight", "uUp", "uForward", "uTan", "uShift", "uSunDir", "uNight"])?;

        let labels = gl.create_texture().ok_or("no texture")?;
        let sky_vao = gl.create_vertex_array().ok_or("no vertex array")?;
        gl.enable(Gl::DEPTH_TEST);
        gl.depth_func(Gl::LEQUAL);

        Ok(Renderer {
            gl,
            main,
            shadow,
            sky,
            sky_vao,
            fixed,
            hull,
            stays,
            moving,
            labels,
            shadow_map,
            shadow_target,
            shadow_size,
        })
    }

    /// Call once the web font is ready.
    pub fn paint_labels(&self, document: &Document) -> Result<(), JsValue> {
        let gl = &self.gl;
        let canvas = labels::paint(document)?;
        gl.bind_texture(Gl::TEXTURE_2D, Some(&self.labels));
        gl.tex_image_2d_with_u32_and_u32_and_html_canvas_element(
            Gl::TEXTURE_2D,
            0,
            Gl::RGBA as i32,
            Gl::RGBA,
            Gl::UNSIGNED_BYTE,
            &canvas,
        )?;
        gl.generate_mipmap(Gl::TEXTURE_2D);
        gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_MIN_FILTER, Gl::LINEAR_MIPMAP_LINEAR as i32);
        if gl.get_extension("EXT_texture_filter_anisotropic")?.is_some() {
            const TEXTURE_MAX_ANISOTROPY: u32 = 0x84FE;
            gl.tex_parameterf(Gl::TEXTURE_2D, TEXTURE_MAX_ANISOTROPY, 8.0);
        }
        Ok(())
    }

    fn draw(&self, batch: &Batch) {
        self.gl.bind_vertex_array(Some(&batch.vao));
        self.gl.draw_arrays_instanced(Gl::TRIANGLES, 0, batch.vertices, batch.count);
    }

    fn draw_all(&self) {
        self.draw(&self.fixed);
        self.draw(&self.hull);
        self.draw(&self.stays);
        self.draw(&self.moving);
    }

    pub fn render(&mut self, frame: &Frame) {
        let gl = &self.gl;
        gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&self.moving.instances));
        upload(gl, &frame.moving.0, Gl::DYNAMIC_DRAW);
        self.moving.count = frame.moving.len() as i32;

        let sun_dir = v3(-0.5, 0.72, 0.52).normalize();
        let sun: Mat4 = mul(&ortho(58.0, 34.0, 1.0, 170.0), &look_at(sun_dir.scale(85.0), v3(0.0, 0.0, 0.0)));

        gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&self.shadow_target));
        gl.viewport(0, 0, self.shadow_size, self.shadow_size);
        gl.clear(Gl::DEPTH_BUFFER_BIT);
        gl.use_program(Some(&self.shadow.program));
        gl.uniform_matrix4fv_with_f32_array(self.shadow.at("uView"), false, &sun);
        gl.enable(Gl::POLYGON_OFFSET_FILL);
        gl.polygon_offset(1.5, 2.0);
        self.draw_all();
        gl.disable(Gl::POLYGON_OFFSET_FILL);

        // Browsers may give a smaller buffer than the canvas asked for.
        let (w, h) = (gl.drawing_buffer_width().max(1), gl.drawing_buffer_height().max(1));
        let (w, h) = scaled((w, h), frame.quality);
        let aspect = w as f32 / h as f32;
        let camera = frame.camera;
        let view =
            mul(&perspective(TAN_HALF_FOV, aspect, 1.0, 900.0, camera.shift), &look_at(camera.eye, camera.target));
        gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
        gl.viewport(0, 0, w, h);
        gl.clear(Gl::DEPTH_BUFFER_BIT | Gl::COLOR_BUFFER_BIT);

        let p = &self.main;
        gl.use_program(Some(&p.program));
        gl.uniform_matrix4fv_with_f32_array(p.at("uView"), false, &view);
        gl.uniform_matrix4fv_with_f32_array(p.at("uSun"), false, &sun);
        gl.uniform3f(p.at("uEye"), camera.eye.x, camera.eye.y, camera.eye.z);
        gl.uniform3f(p.at("uSunDir"), sun_dir.x, sun_dir.y, sun_dir.z);
        gl.uniform1f(p.at("uNight"), frame.night);
        gl.uniform1f(p.at("uTime"), frame.time);
        let lamps: Vec<f32> = LAMPS.iter().flat_map(|l| [l.x, l.y, l.z]).collect();
        gl.uniform3fv_with_f32_array(p.at("uLamps"), &lamps);
        gl.active_texture(Gl::TEXTURE1);
        gl.bind_texture(Gl::TEXTURE_2D, Some(&self.shadow_map));
        gl.uniform1i(p.at("uShadow"), 1);
        gl.active_texture(Gl::TEXTURE0);
        gl.bind_texture(Gl::TEXTURE_2D, Some(&self.labels));
        gl.uniform1i(p.at("uLabels"), 0);
        self.draw_all();

        let p = &self.sky;
        let (r, u, f) = camera.basis();
        gl.use_program(Some(&p.program));
        gl.uniform3f(p.at("uRight"), r.x, r.y, r.z);
        gl.uniform3f(p.at("uUp"), u.x, u.y, u.z);
        gl.uniform3f(p.at("uForward"), f.x, f.y, f.z);
        gl.uniform2f(p.at("uTan"), TAN_HALF_FOV * aspect, TAN_HALF_FOV);
        gl.uniform2f(p.at("uShift"), camera.shift.0, camera.shift.1);
        gl.uniform1f(p.at("uNight"), frame.night);
        gl.bind_vertex_array(Some(&self.sky_vao));
        gl.draw_arrays(Gl::TRIANGLES, 0, 3);
    }
}

/// Starts building a program. Nothing is waited for here, so the browser can
/// compile all of them side by side.
fn compile(gl: &Gl, vert: &str, frag: &str) -> Result<(WebGlProgram, [WebGlShader; 2]), JsValue> {
    let program = gl.create_program().ok_or("no program")?;
    let shader = |kind, source| -> Result<WebGlShader, JsValue> {
        let shader = gl.create_shader(kind).ok_or("no shader")?;
        gl.shader_source(&shader, source);
        gl.compile_shader(&shader);
        gl.attach_shader(&program, &shader);
        Ok(shader)
    };
    let shaders = [shader(Gl::VERTEX_SHADER, vert)?, shader(Gl::FRAGMENT_SHADER, frag)?];
    gl.link_program(&program);
    Ok((program, shaders))
}

fn finish(
    gl: &Gl,
    (program, shaders): (WebGlProgram, [WebGlShader; 2]),
    uniforms: &[&'static str],
) -> Result<Program, JsValue> {
    if !gl.get_program_parameter(&program, Gl::LINK_STATUS).is_truthy() {
        let mut log = gl.get_program_info_log(&program).unwrap_or_default();
        for shader in &shaders {
            log += &gl.get_shader_info_log(shader).unwrap_or_default();
        }
        return Err(log.into());
    }
    let uniforms = uniforms.iter().map(|&n| (n, gl.get_uniform_location(&program, n))).collect();
    Ok(Program { program, uniforms })
}

fn upload(gl: &Gl, data: &[f32], usage: u32) {
    // Copies into a JS-owned array: safe even if WebAssembly memory grows.
    let array = js_sys::Float32Array::from(data);
    gl.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &array, usage);
}

fn batch(gl: &Gl, mesh: &[f32], instances: &Instances) -> Result<Batch, JsValue> {
    let vao = gl.create_vertex_array().ok_or("no vertex array")?;
    gl.bind_vertex_array(Some(&vao));
    let vertex_buffer = gl.create_buffer().ok_or("no buffer")?;
    gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&vertex_buffer));
    upload(gl, mesh, Gl::STATIC_DRAW);
    for i in 0..2 {
        gl.enable_vertex_attrib_array(i);
        gl.vertex_attrib_pointer_with_i32(i, 3, Gl::FLOAT, false, 24, i as i32 * 12);
    }
    let instance_buffer = gl.create_buffer().ok_or("no buffer")?;
    gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&instance_buffer));
    upload(gl, &instances.0, Gl::STATIC_DRAW);
    for i in 0..4 {
        gl.enable_vertex_attrib_array(i + 2);
        gl.vertex_attrib_pointer_with_i32(i + 2, 3, Gl::FLOAT, false, STRIDE as i32 * 4, i as i32 * 12);
        gl.vertex_attrib_divisor(i + 2, 1);
    }
    Ok(Batch { vao, instances: instance_buffer, vertices: (mesh.len() / 6) as i32, count: instances.len() as i32 })
}

fn cube_mesh() -> Vec<f32> {
    let mut out = Vec::with_capacity(36 * 6);
    for axis in 0..3 {
        for sign in [-0.5f32, 0.5] {
            for (a, b) in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, -0.5), (0.5, 0.5), (-0.5, 0.5f32)] {
                let mut p = [0.0; 3];
                p[axis] = sign;
                p[(axis + 1) % 3] = a;
                p[(axis + 2) % 3] = b;
                let mut n = [0.0; 3];
                n[axis] = sign * 2.0;
                out.extend_from_slice(&p);
                out.extend_from_slice(&n);
            }
        }
    }
    out
}
