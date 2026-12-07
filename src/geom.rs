// Small maths shared by everything: points in space, colours, a little randomness.

use std::ops::{Add, Mul, Sub};

pub type Rgb = [f32; 3];
#[derive(Clone, Copy)]
pub struct V(pub f32, pub f32, pub f32);
impl Add for V { type Output = V; fn add(self, o: V) -> V { V(self.0 + o.0, self.1 + o.1, self.2 + o.2) } }
impl Sub for V { type Output = V; fn sub(self, o: V) -> V { V(self.0 - o.0, self.1 - o.1, self.2 - o.2) } }
impl Mul<f32> for V { type Output = V; fn mul(self, k: f32) -> V { V(self.0 * k, self.1 * k, self.2 * k) } }
pub fn dot(a: V, b: V) -> f32 { a.0 * b.0 + a.1 * b.1 + a.2 * b.2 }
pub fn norm(a: V) -> V { a * (1.0 / dot(a, a).sqrt().max(1e-9)) }
pub fn mix(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn mix3(a: Rgb, b: Rgb, t: f32) -> Rgb { [mix(a[0], b[0], t), mix(a[1], b[1], t), mix(a[2], b[2], t)] }
pub fn scale(a: Rgb, k: f32) -> Rgb { [a[0] * k, a[1] * k, a[2] * k] }
pub fn smooth(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
pub fn hash(x: i32, y: i32) -> f32 {
    let mut n = (x as u32).wrapping_mul(374761393) ^ (y as u32).wrapping_mul(668265263);
    n = (n ^ (n >> 13)).wrapping_mul(1274126177);
    ((n ^ (n >> 16)) & 0xffff) as f32 / 65535.0
}
// A wobbling net of bright lines, like sunlight through a rippled surface.
pub fn caust(x: f32, z: f32, t: f32) -> f32 {
    let a = (x * 1.7 + t * 0.6 + 1.5 * (z * 1.3 + t * 0.4).sin()).sin();
    let b = (z * 2.1 - t * 0.5 + 1.5 * (x * 1.1 - t * 0.3).sin()).sin();
    (1.0 - (a * b).abs()).powi(6)
}
pub const HAZE: Rgb = [16.0, 44.0, 74.0]; // the colour far things fade toward
// How much the water hides something that far away.
pub fn fog(z: f32) -> f32 { 1.0 - (-(z - 3.0).max(0.0) * 0.08).exp() }

pub struct Rng(pub u32);
impl Rng {
    pub fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13; self.0 ^= self.0 >> 17; self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16777216.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
}
