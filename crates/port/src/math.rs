//! The little linear algebra the port needs. Matrices are column-major.

pub type Mat4 = [f32; 16];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

pub const fn v3(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3 { x, y, z }
}

impl Vec3 {
    pub fn add(self, o: Self) -> Self {
        v3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
    pub fn sub(self, o: Self) -> Self {
        v3(self.x - o.x, self.y - o.y, self.z - o.z)
    }
    pub fn scale(self, s: f32) -> Self {
        v3(self.x * s, self.y * s, self.z * s)
    }
    pub fn dot(self, o: Self) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn cross(self, o: Self) -> Self {
        v3(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }
    pub fn normalize(self) -> Self {
        self.scale(1.0 / self.dot(self).sqrt().max(1e-6))
    }
    pub fn lerp(self, o: Self, t: f32) -> Self {
        self.add(o.sub(self).scale(t))
    }
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Smooth 0..1 ramp of `x` between `a` and `b`.
pub fn ramp(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut m = [0.0; 16];
    for c in 0..4 {
        for r in 0..4 {
            m[c * 4 + r] = (0..4).map(|k| a[k * 4 + r] * b[c * 4 + k]).sum();
        }
    }
    m
}

pub fn look_at(eye: Vec3, target: Vec3) -> Mat4 {
    let f = target.sub(eye).normalize();
    let s = f.cross(v3(0.0, 1.0, 0.0)).normalize();
    let u = s.cross(f);
    [s.x, u.x, -f.x, 0.0, s.y, u.y, -f.y, 0.0, s.z, u.z, -f.z, 0.0, -s.dot(eye), -u.dot(eye), f.dot(eye), 1.0]
}

/// Perspective with a lens shift, so the subject can sit beside the text
/// without turning the camera away from it.
pub fn perspective(tan_half: f32, aspect: f32, near: f32, far: f32, shift: (f32, f32)) -> Mat4 {
    let f = 1.0 / tan_half;
    let nf = 1.0 / (near - far);
    [
        f / aspect,
        0.0,
        0.0,
        0.0,
        0.0,
        f,
        0.0,
        0.0,
        -shift.0,
        -shift.1,
        (far + near) * nf,
        -1.0,
        0.0,
        0.0,
        2.0 * far * near * nf,
        0.0,
    ]
}

pub fn ortho(half_w: f32, half_h: f32, near: f32, far: f32) -> Mat4 {
    let d = 1.0 / (near - far);
    [1.0 / half_w, 0.0, 0.0, 0.0, 0.0, 1.0 / half_h, 0.0, 0.0, 0.0, 0.0, 2.0 * d, 0.0, 0.0, 0.0, (far + near) * d, 1.0]
}

/// Distance along the ray to an axis-aligned box, if it is hit.
pub fn ray_box(origin: Vec3, dir: Vec3, center: Vec3, half: Vec3) -> Option<f32> {
    let (mut near, mut far) = (0.0f32, f32::INFINITY);
    for (o, d, c, h) in
        [(origin.x, dir.x, center.x, half.x), (origin.y, dir.y, center.y, half.y), (origin.z, dir.z, center.z, half.z)]
    {
        let inv = 1.0 / if d.abs() < 1e-7 { 1e-7 } else { d };
        let (a, b) = ((c - h - o) * inv, (c + h - o) * inv);
        near = near.max(a.min(b));
        far = far.min(a.max(b));
    }
    (near <= far).then_some(near)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(m: &Mat4, p: Vec3) -> (f32, f32) {
        let w = m[3] * p.x + m[7] * p.y + m[11] * p.z + m[15];
        ((m[0] * p.x + m[4] * p.y + m[8] * p.z + m[12]) / w, (m[1] * p.x + m[5] * p.y + m[9] * p.z + m[13]) / w)
    }

    #[test]
    fn camera_target_lands_on_the_lens_shift() {
        let (eye, target) = (v3(3.0, 8.0, 30.0), v3(1.0, 2.0, -4.0));
        let m = mul(&perspective(0.3, 1.6, 0.5, 300.0, (0.4, -0.2)), &look_at(eye, target));
        let (x, y) = project(&m, target);
        assert!((x - 0.4).abs() < 1e-4 && (y + 0.2).abs() < 1e-4, "{x} {y}");
    }

    #[test]
    fn rays_hit_and_miss_boxes() {
        let (o, d) = (v3(0.0, 0.0, 10.0), v3(0.0, 0.0, -1.0));
        let half = v3(1.0, 1.0, 1.0);
        assert_eq!(ray_box(o, d, v3(0.0, 0.0, 0.0), half), Some(9.0));
        assert_eq!(ray_box(o, d, v3(3.0, 0.0, 0.0), half), None);
        assert_eq!(ray_box(o, d, v3(0.0, 0.0, 20.0), half), None);
    }

    #[test]
    fn ramp_is_clamped() {
        assert_eq!((ramp(0.2, 0.4, 0.0), ramp(0.2, 0.4, 1.0)), (0.0, 1.0));
    }
}
