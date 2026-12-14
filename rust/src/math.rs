//! math.rs — vektor 3D & utilitas geometri untuk engine.
use serde::{Deserialize, Serialize};
use std::ops::{Add, Div, Mul, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);
    pub const ONE: Self = Self::new(1.0, 1.0, 1.0);
    pub const UP: Self = Self::new(0.0, 1.0, 0.0);

    pub fn add(self, o: Self) -> Self { Self::new(self.x + o.x, self.y + o.y, self.z + o.z) }
    pub fn sub(self, o: Self) -> Self { Self::new(self.x - o.x, self.y - o.y, self.z - o.z) }
    pub fn mul(self, s: f32) -> Self { Self::new(self.x * s, self.y * s, self.z * s) }
    pub fn dot(self, o: Self) -> f32 { self.x * o.x + self.y * o.y + self.z * o.z }
    pub fn cross(self, o: Self) -> Self {
        Self::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    pub fn len(self) -> f32 { self.dot(self).sqrt() }
    pub fn normalize(self) -> Self {
        let l = self.len();
        if l < 1e-8 { Self::ZERO } else { self.mul(1.0 / l) }
    }
    pub fn lerp(self, o: Self, t: f32) -> Self {
        self.add(o.sub(self).mul(t))
    }
    pub fn distance(self, o: Self) -> f32 { self.sub(o).len() }
    pub fn to_array(self) -> [f32; 3] { [self.x, self.y, self.z] }
    pub fn from_array(a: [f32; 3]) -> Self { Self::new(a[0], a[1], a[2]) }
}

impl Add for Vec3 { type Output = Self; fn add(self, o: Self) -> Self { self.add(o) } }
impl Sub for Vec3 { type Output = Self; fn sub(self, o: Self) -> Self { self.sub(o) } }
impl Mul<f32> for Vec3 { type Output = Self; fn mul(self, s: f32) -> Self { self.mul(s) } }
impl Div<f32> for Vec3 { type Output = Self; fn div(self, s: f32) -> Self { self.mul(1.0 / s) } }

/// Rotasi Euler (derajat) -> quaternion sederhana untuk interpolasi.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Quat { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }

impl Quat {
    pub fn identity() -> Self { Self { x: 0.0, y: 0.0, z: 0.0, w: 1.0 } }
    pub fn from_euler_deg(x: f32, y: f32, z: f32) -> Self {
        let (sx, cx) = ((x * 0.5).to_radians().sin(), (x * 0.5).to_radians().cos());
        let (sy, cy) = ((y * 0.5).to_radians().sin(), (y * 0.5).to_radians().cos());
        let (sz, cz) = ((z * 0.5).to_radians().sin(), (z * 0.5).to_radians().cos());
        Self {
            x: sx * cy * cz + cx * sy * sz,
            y: cx * sy * cz - sx * cy * sz,
            z: cx * cy * sz + sx * sy * cz,
            w: cx * cy * cz - sx * sy * sz,
        }
    }
    pub fn slerp(self, o: Self, t: f32) -> Self {
        let mut d = self.x * o.x + self.y * o.y + self.z * o.z + self.w * o.w;
        let mut q2 = o;
        if d < 0.0 { d = -d; q2 = Self { x: -o.x, y: -o.y, z: -o.z, w: -o.w }; }
        if d > 0.9995 {
            return Self {
                x: self.x + (q2.x - self.x) * t,
                y: self.y + (q2.y - self.y) * t,
                z: self.z + (q2.z - self.z) * t,
                w: self.w + (q2.w - self.w) * t,
            }.normalize();
        }
        let theta0 = d.acos();
        let theta = theta0 * t;
        let s0 = (theta0).sin();
        let s1 = theta.sin();
        let s2 = (theta0 - theta).sin();
        let a = s2 / s0;
        let b = s1 / s0;
        Self {
            x: self.x * a + q2.x * b,
            y: self.y * a + q2.y * b,
            z: self.z * a + q2.z * b,
            w: self.w * a + q2.w * b,
        }
    }
    fn normalize(self) -> Self {
        let l = (self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w).sqrt();
        if l < 1e-8 { Self::identity() } else {
            Self { x: self.x / l, y: self.y / l, z: self.z / l, w: self.w / l }
        }
    }
    pub fn to_euler_deg(self) -> [f32; 3] {
        // Konversi quaternion -> Euler XYZ (derajat)
        let sinr_cosp = 2.0 * (self.w * self.x + self.y * self.z);
        let cosr_cosp = 1.0 - 2.0 * (self.x * self.x + self.y * self.y);
        let x = sinr_cosp.atan2(cosr_cosp).to_degrees();
        let sinp = 2.0 * (self.w * self.y - self.z * self.x);
        let y = if sinp.abs() >= 1.0 {
            (90.0_f32).copysign(sinp)
        } else {
            sinp.asin().to_degrees()
        };
        let siny_cosp = 2.0 * (self.w * self.z + self.x * self.y);
        let cosy_cosp = 1.0 - 2.0 * (self.y * self.y + self.z * self.z);
        let z = siny_cosp.atan2(cosy_cosp).to_degrees();
        [x, y, z]
    }
}

pub fn clamp(v: f32, lo: f32, hi: f32) -> f32 { v.max(lo).min(hi) }

/// Bangun data geometri render dari mesh (posisi, normal, indeks).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct GeometryData {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub indices: Vec<u32>,
}
