//! Small 3D maths in f64. Conventions follow the JavaScript version of the game (three.js): column-major matrices, right-handed, cameras look down -Z.
pub mod js;
use std::cell::Cell;
use std::ops::*;
pub use std::f64::consts::PI;
pub const TAU: f64 = 2. * PI;

pub fn clamp(x: f64, a: f64, b: f64) -> f64 { if x < a { a } else if x > b { b } else { x } }
pub fn sat(x: f64) -> f64 { clamp(x, 0., 1.) }
pub fn lerp(a: f64, b: f64, t: f64) -> f64 { a + (b - a) * t }
/// smoothstep
pub fn ss(a: f64, b: f64, x: f64) -> f64 { let x = sat((x - a) / (b - a)); x * x * (3. - 2. * x) }
/// share of the way to a target covered in dt at rate r
pub fn damp(r: f64, dt: f64) -> f64 { 1. - (-r * dt).exp() }
/// JS Math.sign
pub fn sign(x: f64) -> f64 { if x > 0. { 1. } else if x < 0. { -1. } else { 0. } }
/// JS Math.round: halves go up
pub fn round(x: f64) -> f64 { (x + 0.5).floor() }
pub fn hypot3(x: f64, y: f64, z: f64) -> f64 { (x * x + y * y + z * z).sqrt() }
/// JS %
pub fn fmod(a: f64, b: f64) -> f64 { a % b }

thread_local!(static SEED: Cell<u32> = const { Cell::new(1234567) });
pub fn seed(s: u32) { SEED.with(|c| c.set(s.clamp(1, 2147483646))) }
/// 0 <= x < 1, for whatever only has to look random. The picture tests give the JS version the same one (Park and Miller's)
pub fn rnd() -> f64 { SEED.with(|c| { let x = (c.get() as u64 * 16807 % 2147483647) as u32; c.set(x); (x - 1) as f64 / 2147483646. }) }
/// the little generator the JS version seeds its builders with; the same numbers for the same seed
#[derive(Clone, Debug)]
pub struct Mulberry(pub i32);
impl Mulberry {
    pub fn new(a: i64) -> Self { Self(a as i32) }
    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6D2B79F5);
        let a = self.0;
        let mut t = (a ^ ((a as u32) >> 15) as i32).wrapping_mul(1 | a);
        t = t.wrapping_add((t ^ ((t as u32) >> 7) as i32).wrapping_mul(61 | t)) ^ t;
        ((t ^ ((t as u32) >> 14) as i32) as u32) as f64 / 4294967296.
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V2 { pub x: f64, pub y: f64 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V3 { pub x: f64, pub y: f64, pub z: f64 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V4 { pub x: f64, pub y: f64, pub z: f64, pub w: f64 }
pub const fn v2(x: f64, y: f64) -> V2 { V2 { x, y } }
pub const fn v3(x: f64, y: f64, z: f64) -> V3 { V3 { x, y, z } }
pub const fn v4(x: f64, y: f64, z: f64, w: f64) -> V4 { V4 { x, y, z, w } }
pub const UP: V3 = v3(0., 1., 0.);
pub const ZERO: V3 = v3(0., 0., 0.);

macro_rules! ops { ($t:ident, $($f:ident),+) => {
    impl Add for $t { type Output = $t; fn add(self, o: $t) -> $t { $t { $($f: self.$f + o.$f),+ } } }
    impl Sub for $t { type Output = $t; fn sub(self, o: $t) -> $t { $t { $($f: self.$f - o.$f),+ } } }
    impl Mul<f64> for $t { type Output = $t; fn mul(self, k: f64) -> $t { $t { $($f: self.$f * k),+ } } }
    impl Mul<$t> for f64 { type Output = $t; fn mul(self, k: $t) -> $t { k * self } }
    impl Mul for $t { type Output = $t; fn mul(self, o: $t) -> $t { $t { $($f: self.$f * o.$f),+ } } }
    impl Div<f64> for $t { type Output = $t; fn div(self, k: f64) -> $t { $t { $($f: self.$f / k),+ } } }
    impl Neg for $t { type Output = $t; fn neg(self) -> $t { $t { $($f: -self.$f),+ } } }
    impl AddAssign for $t { fn add_assign(&mut self, o: $t) { $(self.$f += o.$f;)+ } }
    impl SubAssign for $t { fn sub_assign(&mut self, o: $t) { $(self.$f -= o.$f;)+ } }
    impl MulAssign<f64> for $t { fn mul_assign(&mut self, k: f64) { $(self.$f *= k;)+ } }
    impl $t {
        pub fn dot(self, o: $t) -> f64 { let mut s = 0.; $(s += self.$f * o.$f;)+ s }
        pub fn len2(self) -> f64 { self.dot(self) }
        pub fn len(self) -> f64 { self.len2().sqrt() }
        /// three.js normalize(): a zero vector stays zero
        pub fn norm(self) -> $t { let l = self.len(); self / if l == 0. { 1. } else { l } }
        pub fn lerp(self, o: $t, t: f64) -> $t { $t { $($f: self.$f + (o.$f - self.$f) * t),+ } }
        pub fn dist(self, o: $t) -> f64 { (self - o).len() }
    }
} }
ops!(V2, x, y);
ops!(V3, x, y, z);
ops!(V4, x, y, z, w);
impl From<[f64; 3]> for V3 { fn from(a: [f64; 3]) -> V3 { v3(a[0], a[1], a[2]) } }
impl From<V3> for [f64; 3] { fn from(a: V3) -> [f64; 3] { [a.x, a.y, a.z] } }
impl From<&[f64]> for V3 { fn from(a: &[f64]) -> V3 { v3(a[0], a[1], a[2]) } }
impl Index<usize> for V3 { type Output = f64; fn index(&self, i: usize) -> &f64 { match i { 0 => &self.x, 1 => &self.y, _ => &self.z } } }
impl IndexMut<usize> for V3 { fn index_mut(&mut self, i: usize) -> &mut f64 { match i { 0 => &mut self.x, 1 => &mut self.y, _ => &mut self.z } } }
impl V3 {
    pub const fn all(k: f64) -> V3 { v3(k, k, k) }
    pub fn cross(self, b: V3) -> V3 { v3(self.y * b.z - self.z * b.y, self.z * b.x - self.x * b.z, self.x * b.y - self.y * b.x) }
    pub fn arr(self) -> [f64; 3] { [self.x, self.y, self.z] }
    pub fn f32(self) -> [f32; 3] { [self.x as f32, self.y as f32, self.z as f32] }
    pub fn w(self, w: f64) -> V4 { v4(self.x, self.y, self.z, w) }
    /// addScaledVector
    pub fn mad(self, v: V3, k: f64) -> V3 { v3(self.x + v.x * k, self.y + v.y * k, self.z + v.z * k) }
    /// applyQuaternion
    pub fn rot(self, q: Q) -> V3 {
        let (tx, ty, tz) = (2. * (q.y * self.z - q.z * self.y), 2. * (q.z * self.x - q.x * self.z), 2. * (q.x * self.y - q.y * self.x));
        v3(self.x + q.w * tx + q.y * tz - q.z * ty, self.y + q.w * ty + q.z * tx - q.x * tz, self.z + q.w * tz + q.x * ty - q.y * tx)
    }
    /// applyMatrix4, with the perspective divide
    pub fn at(self, m: &M4) -> V3 { let (e, w) = (&m.0, 1. / (m.0[3] * self.x + m.0[7] * self.y + m.0[11] * self.z + m.0[15])); v3((e[0] * self.x + e[4] * self.y + e[8] * self.z + e[12]) * w, (e[1] * self.x + e[5] * self.y + e[9] * self.z + e[13]) * w, (e[2] * self.x + e[6] * self.y + e[10] * self.z + e[14]) * w) }
    /// transformDirection: rotated by the upper 3x3 and normalised
    pub fn dir(self, m: &M4) -> V3 { let e = &m.0; v3(e[0] * self.x + e[4] * self.y + e[8] * self.z, e[1] * self.x + e[5] * self.y + e[9] * self.z, e[2] * self.x + e[6] * self.y + e[10] * self.z).norm() }
    pub fn min(self, o: V3) -> V3 { v3(self.x.min(o.x), self.y.min(o.y), self.z.min(o.z)) }
    pub fn max(self, o: V3) -> V3 { v3(self.x.max(o.x), self.y.max(o.y), self.z.max(o.z)) }
    pub fn axis(self, a: V3, ang: f64) -> V3 { self.rot(Q::axis(a, ang)) }
}
impl V4 { pub fn f32(self) -> [f32; 4] { [self.x as f32, self.y as f32, self.z as f32, self.w as f32] } pub fn xyz(self) -> V3 { v3(self.x, self.y, self.z) } }
impl V2 { pub fn f32(self) -> [f32; 2] { [self.x as f32, self.y as f32] } }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Q { pub x: f64, pub y: f64, pub z: f64, pub w: f64 }
impl Default for Q { fn default() -> Q { Q { x: 0., y: 0., z: 0., w: 1. } } }
impl Mul for Q { type Output = Q; fn mul(self, b: Q) -> Q { let a = self; Q { x: a.x * b.w + a.w * b.x + a.y * b.z - a.z * b.y, y: a.y * b.w + a.w * b.y + a.z * b.x - a.x * b.z, z: a.z * b.w + a.w * b.z + a.x * b.y - a.y * b.x, w: a.w * b.w - a.x * b.x - a.y * b.y - a.z * b.z } } }
impl Q {
    pub fn new(x: f64, y: f64, z: f64, w: f64) -> Q { Q { x, y, z, w } }
    pub fn axis(a: V3, ang: f64) -> Q { let (s, c) = (ang / 2.).sin_cos(); Q { x: a.x * s, y: a.y * s, z: a.z * s, w: c } }
    /// Euler angles, order XYZ
    pub fn euler(x: f64, y: f64, z: f64) -> Q { let ((s1, c1), (s2, c2), (s3, c3)) = ((x / 2.).sin_cos(), (y / 2.).sin_cos(), (z / 2.).sin_cos()); Q { x: s1 * c2 * c3 + c1 * s2 * s3, y: c1 * s2 * c3 - s1 * c2 * s3, z: c1 * c2 * s3 + s1 * s2 * c3, w: c1 * c2 * c3 - s1 * s2 * s3 } }
    pub fn inv(self) -> Q { Q { x: -self.x, y: -self.y, z: -self.z, w: self.w } }
    pub fn norm(self) -> Q { let l = (self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w).sqrt(); if l == 0. { Q::default() } else { Q { x: self.x / l, y: self.y / l, z: self.z / l, w: self.w / l } } }
    /// setFromUnitVectors
    pub fn between(a: V3, b: V3) -> Q { let r = a.dot(b) + 1.; if r < 1e-8 { if a.x.abs() > a.z.abs() { Q::new(-a.y, a.x, 0., 0.) } else { Q::new(0., -a.z, a.y, 0.) } } else { let c = a.cross(b); Q::new(c.x, c.y, c.z, r) }.norm() }
    pub fn of(m: &M4) -> Q {
        let e = &m.0; let (a, b, c, d, f, g, h, i, j) = (e[0], e[4], e[8], e[1], e[5], e[9], e[2], e[6], e[10]); let t = a + f + j;
        if t > 0. { let s = 0.5 / (t + 1.).sqrt(); Q::new((i - g) * s, (c - h) * s, (d - b) * s, 0.25 / s) }
        else if a > f && a > j { let s = 2. * (1. + a - f - j).sqrt(); Q::new(0.25 * s, (b + d) / s, (c + h) / s, (i - g) / s) }
        else if f > j { let s = 2. * (1. + f - a - j).sqrt(); Q::new((b + d) / s, 0.25 * s, (g + i) / s, (c - h) / s) }
        else { let s = 2. * (1. + j - a - f).sqrt(); Q::new((c + h) / s, (g + i) / s, 0.25 * s, (d - b) / s) }
    }
    pub fn slerp(self, mut b: Q, t: f64) -> Q {
        let a = self; let mut d = a.x * b.x + a.y * b.y + a.z * b.z + a.w * b.w; if d < 0. { b = Q::new(-b.x, -b.y, -b.z, -b.w); d = -d; }
        let (p, q) = if d < 0.9995 { let th = d.acos(); let s = th.sin(); (((1. - t) * th).sin() / s, (t * th).sin() / s) } else { (1. - t, t) };
        Q::new(a.x * p + b.x * q, a.y * p + b.y * q, a.z * p + b.z * q, a.w * p + b.w * q).norm()
    }
}

/// column-major, like the elements array of a THREE.Matrix4
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct M4(pub [f64; 16]);
impl Default for M4 { fn default() -> M4 { M4::ID } }
impl Mul for M4 { type Output = M4; fn mul(self, b: M4) -> M4 { let mut o = [0.; 16]; for c in 0..4 { for r in 0..4 { o[c * 4 + r] = self.0[r] * b.0[c * 4] + self.0[4 + r] * b.0[c * 4 + 1] + self.0[8 + r] * b.0[c * 4 + 2] + self.0[12 + r] * b.0[c * 4 + 3]; } } M4(o) } }
impl M4 {
    pub const ID: M4 = M4([1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.]);
    /// from numbers written row by row, as Matrix4.set() takes them
    pub fn rows(r: [f64; 16]) -> M4 { let mut o = [0.; 16]; for i in 0..4 { for j in 0..4 { o[j * 4 + i] = r[i * 4 + j]; } } M4(o) }
    pub fn basis(x: V3, y: V3, z: V3) -> M4 { M4([x.x, x.y, x.z, 0., y.x, y.y, y.z, 0., z.x, z.y, z.z, 0., 0., 0., 0., 1.]) }
    pub fn pos(mut self, p: V3) -> M4 { self.0[12] = p.x; self.0[13] = p.y; self.0[14] = p.z; self }
    pub fn origin(&self) -> V3 { v3(self.0[12], self.0[13], self.0[14]) }
    pub fn col(&self, i: usize) -> V3 { v3(self.0[i * 4], self.0[i * 4 + 1], self.0[i * 4 + 2]) }
    /// Matrix4.scale(): times a scale on the right
    pub fn scale(mut self, s: V3) -> M4 { for i in 0..4 { self.0[i] *= s.x; self.0[4 + i] *= s.y; self.0[8 + i] *= s.z; } self }
    pub fn shift(p: V3) -> M4 { M4::ID.pos(p) }
    pub fn size(s: V3) -> M4 { M4::ID.scale(s) }
    pub fn of(q: Q) -> M4 { M4::compose(ZERO, q, V3::all(1.)) }
    pub fn rot_y(a: f64) -> M4 { let (s, c) = a.sin_cos(); M4::rows([c, 0., s, 0., 0., 1., 0., 0., -s, 0., c, 0., 0., 0., 0., 1.]) }
    pub fn compose(p: V3, q: Q, s: V3) -> M4 {
        let (x2, y2, z2) = (q.x + q.x, q.y + q.y, q.z + q.z); let (xx, xy, xz, yy, yz, zz, wx, wy, wz) = (q.x * x2, q.x * y2, q.x * z2, q.y * y2, q.y * z2, q.z * z2, q.w * x2, q.w * y2, q.w * z2);
        M4([(1. - (yy + zz)) * s.x, (xy + wz) * s.x, (xz - wy) * s.x, 0., (xy - wz) * s.y, (1. - (xx + zz)) * s.y, (yz + wx) * s.y, 0., (xz + wy) * s.z, (yz - wx) * s.z, (1. - (xx + yy)) * s.z, 0., p.x, p.y, p.z, 1.])
    }
    /// Matrix4.lookAt(): rotation only, z from target to eye
    pub fn look(eye: V3, target: V3, up: V3) -> M4 {
        let mut z = eye - target; if z.len2() == 0. { z.z = 1.; } z = z.norm(); let mut x = up.cross(z);
        if x.len2() == 0. { if up.z.abs() == 1. { z.x += 0.0001; } else { z.z += 0.0001; } z = z.norm(); x = up.cross(z); } x = x.norm(); M4::basis(x, z.cross(x), z)
    }
    pub fn t(&self) -> M4 { M4::rows(self.0) }
    pub fn det3(&self) -> f64 { self.col(0).dot(self.col(1).cross(self.col(2))) }
    pub fn inv(&self) -> M4 {
        let m = &self.0; let mut o = [0.; 16];
        let s = |a: usize, b: usize, c: usize, d: usize| m[a] * m[d] - m[b] * m[c];
        let (b0, b1, b2, b3, b4, b5) = (s(0, 1, 4, 5), s(0, 2, 4, 6), s(0, 3, 4, 7), s(1, 2, 5, 6), s(1, 3, 5, 7), s(2, 3, 6, 7));
        let (b6, b7, b8, b9, b10, b11) = (s(8, 9, 12, 13), s(8, 10, 12, 14), s(8, 11, 12, 15), s(9, 10, 13, 14), s(9, 11, 13, 15), s(10, 11, 14, 15));
        let d = b0 * b11 - b1 * b10 + b2 * b9 + b3 * b8 - b4 * b7 + b5 * b6; if d == 0. { return M4([0.; 16]); } let d = 1. / d;
        o[0] = (m[5] * b11 - m[6] * b10 + m[7] * b9) * d; o[1] = (m[2] * b10 - m[1] * b11 - m[3] * b9) * d; o[2] = (m[13] * b5 - m[14] * b4 + m[15] * b3) * d; o[3] = (m[10] * b4 - m[9] * b5 - m[11] * b3) * d;
        o[4] = (m[6] * b8 - m[4] * b11 - m[7] * b7) * d; o[5] = (m[0] * b11 - m[2] * b8 + m[3] * b7) * d; o[6] = (m[14] * b2 - m[12] * b5 - m[15] * b1) * d; o[7] = (m[8] * b5 - m[10] * b2 + m[11] * b1) * d;
        o[8] = (m[4] * b10 - m[5] * b8 + m[7] * b6) * d; o[9] = (m[1] * b8 - m[0] * b10 - m[3] * b6) * d; o[10] = (m[12] * b4 - m[13] * b2 + m[15] * b0) * d; o[11] = (m[9] * b2 - m[8] * b4 - m[11] * b0) * d;
        o[12] = (m[5] * b7 - m[4] * b9 - m[6] * b6) * d; o[13] = (m[0] * b9 - m[1] * b7 + m[2] * b6) * d; o[14] = (m[13] * b1 - m[12] * b3 - m[14] * b0) * d; o[15] = (m[8] * b3 - m[9] * b1 + m[10] * b0) * d;
        M4(o)
    }
    /// longest of the three axes: what a bounding sphere grows by
    pub fn max_scale(&self) -> f64 { self.col(0).len2().max(self.col(1).len2()).max(self.col(2).len2()).sqrt() }
    /// WebGL's clip space (z from -1 to 1), as three.js builds it; the shaders' epilogue turns it into WebGPU's
    pub fn persp(l: f64, r: f64, t: f64, b: f64, n: f64, f: f64) -> M4 { M4([2. * n / (r - l), 0., 0., 0., 0., 2. * n / (t - b), 0., 0., (r + l) / (r - l), (t + b) / (t - b), -(f + n) / (f - n), -1., 0., 0., -2. * f * n / (f - n), 0.]) }
    pub fn ortho(l: f64, r: f64, t: f64, b: f64, n: f64, f: f64) -> M4 { let (w, h, p) = (1. / (r - l), 1. / (t - b), 1. / (f - n)); M4([2. * w, 0., 0., 0., 0., 2. * h, 0., 0., 0., 0., -2. * p, 0., -(r + l) * w, -(t + b) * h, -(f + n) * p, 1.]) }
    pub fn f32(&self) -> [f32; 16] { self.0.map(|x| x as f32) }
    /// the upper 3x3, column by column
    pub fn m3(&self) -> [f64; 9] { let e = &self.0; [e[0], e[1], e[2], e[4], e[5], e[6], e[8], e[9], e[10]] }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sphere { pub c: V3, pub r: f64 }
impl Sphere {
    /// as BufferGeometry.computeBoundingSphere(): centre of the box, then the farthest point
    pub fn of(p: impl Iterator<Item = V3> + Clone) -> Sphere { let (mut a, mut b) = (V3::all(f64::INFINITY), V3::all(f64::NEG_INFINITY)); for q in p.clone() { a = a.min(q); b = b.max(q); } if a.x > b.x { return Sphere::default(); } let c = (a + b) * 0.5; Sphere { c, r: p.map(|q| (q - c).len2()).fold(0., f64::max).sqrt() } }
    pub fn at(&self, m: &M4) -> Sphere { Sphere { c: self.c.at(m), r: self.r * m.max_scale() } }
    /// grown just so far that p is in it
    pub fn reach(self, p: V3) -> Sphere { let d = p - self.c; let l = d.len(); if l <= self.r { return self; } let k = (l - self.r) * 0.5; Sphere { c: self.c.mad(d, k / l), r: self.r + k } }
    /// grown till o is in it, as Sphere.union()
    pub fn join(self, o: Sphere) -> Sphere { let d = o.c - self.c; if d.len2() == 0. { return Sphere { c: self.c, r: self.r.max(o.r) }; } let e = d.norm() * o.r; self.reach(o.c + e).reach(o.c - e) }
    /// round a shape's sphere at every one of these places, as InstancedMesh.computeBoundingSphere()
    pub fn many(&self, at: &[M4]) -> Sphere { at.iter().map(|m| self.at(m)).reduce(Sphere::join).unwrap_or_default() }
}
/// six planes, normals inwards
#[derive(Clone, Copy, Debug)]
pub struct Frustum(pub [V4; 6]);
impl Frustum {
    pub fn of(vp: &M4) -> Frustum { let e = &vp.0; let r = |i: usize| v4(e[i], e[4 + i], e[8 + i], e[12 + i]); let (a, b, c, w) = (r(0), r(1), r(2), r(3)); Frustum([w - a, w + a, w + b, w - b, w - c, w + c].map(|p| p / p.xyz().len())) }
    pub fn sees(&self, s: &Sphere) -> bool { self.0.iter().all(|p| p.x * s.c.x + p.y * s.c.y + p.z * s.c.z + p.w >= -s.r) }
}

/// perspective or orthographic; world is where it stands, inv its inverse
#[derive(Clone, Debug)]
pub struct Cam {
    pub pos: V3, pub up: V3, pub q: Q, pub fov: f64, pub aspect: f64, pub near: f64, pub far: f64,
    /// setViewOffset(full w, full h, x, y, w, h)
    pub view: Option<[f64; 6]>,
    pub world: M4, pub inv: M4, pub proj: M4, pub proj_inv: M4,
}
impl Default for Cam { fn default() -> Cam { Cam::new(50., 1., 0.1, 2000.) } }
impl Cam {
    pub fn new(fov: f64, aspect: f64, near: f64, far: f64) -> Cam { let mut c = Cam { pos: ZERO, up: UP, q: Q::default(), fov, aspect, near, far, view: None, world: M4::ID, inv: M4::ID, proj: M4::ID, proj_inv: M4::ID }; c.project(); c }
    pub fn look_at(&mut self, t: V3) { self.q = Q::of(&M4::look(self.pos, t, self.up)); }
    /// updateProjectionMatrix
    pub fn project(&mut self) {
        let mut top = self.near * (self.fov * PI / 360.).tan(); let mut h = 2. * top; let mut w = self.aspect * h; let mut left = -0.5 * w;
        if let Some([fw, fh, x, y, vw, vh]) = self.view { left += x * w / fw; top -= y * h / fh; w *= vw / fw; h *= vh / fh; }
        self.proj = M4::persp(left, left + w, top, top - h, self.near, self.far); self.proj_inv = self.proj.inv();
    }
    /// updateMatrixWorld, from pos and q
    pub fn place(&mut self) { self.world = M4::compose(self.pos, self.q, V3::all(1.)); self.inv = self.world.inv(); }
    pub fn vp(&self) -> M4 { self.proj * self.inv }
    /// getWorldDirection
    pub fn fwd(&self) -> V3 { -self.world.col(2).norm() }
}

/// an sRGB colour "#rrggbb" as linear light, like THREE.Color
pub fn hex(s: &str) -> [f64; 3] { let n = u32::from_str_radix(s.trim_start_matches('#'), 16).unwrap_or(0); [16, 8, 0].map(|k| to_linear((n >> k & 255) as f64 / 255.)) }
pub fn to_linear(c: f64) -> f64 { if c < 0.04045 { c * 0.0773993808 } else { (c * 0.9478672986 + 0.0521327014).powf(2.4) } }
pub fn to_srgb(c: f64) -> f64 { if c < 0.0031308 { c * 12.92 } else { 1.055 * c.powf(0.41666) - 0.055 } }
/// THREE.Color.setHSL (linear working space after the sRGB step)
pub fn hsl(h: f64, s: f64, l: f64) -> [f64; 3] { let h = h.rem_euclid(1.); let q = if l <= 0.5 { l * (1. + s) } else { l + s - l * s }; let p = 2. * l - q; [h + 1. / 3., h, h - 1. / 3.].map(|mut t| { if t < 0. { t += 1. } if t > 1. { t -= 1. } to_linear(if t < 1. / 6. { p + (q - p) * 6. * t } else if t < 0.5 { q } else if t < 2. / 3. { p + (q - p) * 6. * (2. / 3. - t) } else { p }) }) }

/// a number as a half float, rounded the way THREE.DataUtils.toHalfFloat does (truncation)
pub fn half(v: f64) -> u16 {
    let f = (clamp(v, -65504., 65504.) as f32).to_bits(); let (s, e, m) = ((f >> 16 & 0x8000) as u16, (f >> 23 & 255) as i32 - 127, f & 0x7F_FFFF);
    if e < -27 { s } else if e < -14 { s | ((0x0400u32 >> (-e - 14)) + (m >> (-e - 1))) as u16 } else { s | (((e + 15) as u32) << 10) as u16 | (m >> 13) as u16 }
}
pub fn unhalf(h: u16) -> f64 { let (s, e, m) = (if h >> 15 == 1 { -1. } else { 1. }, (h >> 10 & 31) as i32, (h & 1023) as f64); s * match e { 0 => m * 2f64.powi(-24), 31 => f64::INFINITY, _ => (1. + m / 1024.) * 2f64.powi(e - 15) } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inverse_undoes() { let m = M4::compose(v3(3., -2., 9.), Q::euler(0.3, 1.1, -0.7), v3(2., 0.5, 1.5)); let i = m * m.inv(); for (a, b) in i.0.iter().zip(M4::ID.0) { assert!((a - b).abs() < 1e-12); } }
    #[test]
    fn mulberry_is_the_js_one() { let mut m = Mulberry::new(1234567); assert_eq!([m.next(), m.next(), m.next()], [0.6074679309967905, 0.19144689152017236, 0.43751312675885856]); }
    #[test]
    fn halves() { assert_eq!(half(1.), 15360); assert_eq!(half(0.), 0); assert!((unhalf(half(0.1)) - 0.1).abs() < 1e-4); assert!((unhalf(half(3e-5)) - 3e-5).abs() < 1e-7); }
    #[test]
    fn camera_looks_where_told() { let mut c = Cam::new(60., 1.5, 0.1, 100.); c.pos = v3(1., 2., 3.); c.look_at(v3(4., 2., 3.)); c.place(); assert!((c.fwd() - v3(1., 0., 0.)).len() < 1e-12); let p = v3(6., 2., 3.).at(&c.vp()); assert!(p.x.abs() < 1e-12 && p.y.abs() < 1e-12 && p.z < 1.); }
}
