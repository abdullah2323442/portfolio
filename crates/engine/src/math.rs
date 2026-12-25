//! The little linear algebra the engine needs.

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
    pub fn size(self) -> f32 {
        self.dot(self).sqrt()
    }
    pub fn normalize(self) -> Self {
        self.scale(1.0 / self.size().max(1e-6))
    }
}

/// Smooth 0..1 ramp of `x` between `a` and `b`.
pub fn ramp(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Turn by `yaw`, then tip towards the viewer by `pitch`, and scale. Column-major.
pub fn turn(yaw: f32, pitch: f32, scale: f32) -> [f32; 9] {
    let ((sy, cy), (sp, cp)) = (yaw.sin_cos(), pitch.sin_cos());
    [cy, sp * sy, -cp * sy, 0.0, cp, sp, sy, -sp * cy, cp * cy].map(|v| v * scale)
}

/// One turn after another, column-major.
pub fn times(a: [f32; 9], b: [f32; 9]) -> [f32; 9] {
    let mut m = [0.0; 9];
    for (i, v) in m.iter_mut().enumerate() {
        let (c, r) = (i / 3, i % 3);
        *v = a[r] * b[c * 3] + a[r + 3] * b[c * 3 + 1] + a[r + 6] * b[c * 3 + 2];
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ramp_is_clamped() {
        assert_eq!((ramp(0.2, 0.4, 0.0), ramp(0.2, 0.4, 1.0)), (0.0, 1.0));
    }

    #[test]
    fn turning_keeps_lengths() {
        let m = turn(0.7, -0.4, 2.0);
        for c in m.chunks(3) {
            assert!((c.iter().map(|v| v * v).sum::<f32>().sqrt() - 2.0).abs() < 1e-5);
        }
    }
}
