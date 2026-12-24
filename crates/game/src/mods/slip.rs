//! Air made visible, and only where the craft makes it so. Every thread is traced over the real bodywork: it is born on a leading edge, runs back over the
//! nose, the canopy, the pods or the wing, lets go where the surface drops away faster than air can follow, and is drawn into the wake. Under a burst the
//! craft sheds its own outline: rings of light that hug the hull, station by station, from nose to tail, then peel off, swell and fall behind.
use crate::gfx::*;
use crate::gpu::*;
use crate::load::f32_bytes;
use m3::*;
/// threads, points along each; the height map they are traced over, across and along; the outline, stations along the hull and angles round it. The shader has them as numbers
const N: usize = 128;
const K: usize = 34;
const W: usize = 72;
const D: usize = 120;
const J: usize = 40;
const A0: usize = 56;
/// rings that are shed while a burst lasts
const RN: u32 = 6;

/// a hull as the air meets it: the middle one of its shapes, what part of the craft and what material each corner belongs to (four bytes each, the first counts), and its outline seen from above
pub struct Hull<'a> { pub id: &'static str, pub pos: &'a [f32], pub part: &'a [u8], pub col: &'a [u8], pub idx: &'a [u32], /** its box: half as wide, from nose to tail */ pub x1: f64, pub z0: f64, pub z1: f64, /** the outermost point at each station along it, left and right */ pub side: [&'a [Option<V3>]; 2] }

/// how high the bodywork stands at each place, seen from above; -9 where there is none
struct Top { v: Vec<f32>, x1: f64, z0: f64, z1: f64 }
impl Top {
    fn cell(&self, x: f64, z: f64) -> Option<usize> { let (i, j) = (((x + self.x1) / (2. * self.x1) * W as f64).floor(), ((z - self.z0) / (self.z1 - self.z0) * D as f64).floor()); if i < 0. || i >= W as f64 || j < 0. || j >= D as f64 { None } else { Some(j as usize * W + i as usize) } }
    fn put(&mut self, x: f64, y: f64, z: f64) { if let Some(i) = self.cell(x, z) { self.v[i] = (self.v[i] as f64).max(y) as f32; } }
    fn at(&self, x: f64, z: f64) -> f64 { self.cell(x, z).map_or(-9., |i| self.v[i] as f64) }
    /// the leading edge at x: how far along, how high
    fn first(&self, x: f64) -> Option<(f64, f64)> { (0..D).find_map(|j| { let z = self.z0 + (j as f64 + 0.5) / D as f64 * (self.z1 - self.z0); let y = self.at(x, z); (y > 0.15).then_some((z, y)) }) }
}
/// N threads of K points over the hull, in hull space, each with how far along the thread it is; and the outline of the hull at each station, as a radius round its axis
pub fn trace(s: &Hull) -> (Vec<f32>, Vec<f32>) {
    let (x1, z0, z1) = (s.x1 + 0.1, s.z0 - 0.05, s.z1 + 0.05); let top = || Top { v: vec![-9.; W * D], x1, z0, z1 }; let (mut hull, mut wing) = (top(), top()); let mut pr = vec![0f32; J * A0]; let p = |i: u32| { let q = &s.pos[i as usize * 3..]; v3(q[0] as f64, q[1] as f64, q[2] as f64) };
    for t in s.idx.chunks_exact(3) {
        let k = t[0] as usize * 4; if matches!(s.col[k], 4 | 5) { continue; } let m = if matches!(s.part[k], 14 | 15 | 22 | 23) { &mut wing } else { &mut hull }; let (a, b, c) = (p(t[0]), p(t[1]), p(t[2])); let e = (a.x - b.x).hypot(a.z - b.z).max((a.x - c.x).hypot(a.z - c.z)); let n = (e / 0.045).ceil().min(40.) as usize; let d = n.max(1) as f64;
        for i in 0..=n { for j in 0..=n - i {
            let (u, v) = (i as f64 / d, j as f64 / d); let w = 1. - u - v; let (x, y, z) = (a.x * w + b.x * u + c.x * v, a.y * w + b.y * u + c.y * v, a.z * w + b.z * u + c.z * v); m.put(x, y, z);
            let an = (y - 0.25).atan2(x); let al = if an < -1.6 { an + 6.2832 } else { an } + 0.35; let ia = (al / 3.8416 * A0 as f64).floor(); if ia >= 0. && ia < A0 as f64 { let jj = clamp(((z - z0) / (z1 - z0) * J as f64).floor(), 0., J as f64 - 1.) as usize; let q = &mut pr[jj * A0 + ia as usize]; *q = (*q as f64).max(x.hypot(y - 0.25)) as f32; }
        } }
    }
    let mut sd = 11u64; let mut r = move || { sd = sd * 16807 % 2147483647; sd as f64 / 2147483647. }; let mut out = vec![0f32; N * K * 4]; let winged = wing.v.iter().any(|y| *y as f64 > 0.9); let end = s.z1 + 5.6; let (mut n, mut guard) = (0, 0); let sn = s.side[0].len(); let along = |z: f64| clamp(((z - s.z0) / (s.z1 - s.z0) * sn as f64).floor(), 0., sn as f64 - 1.) as usize;
    // one thread from here back: over the surface, `lift` clear of it, or free where it falls away
    let lay = |out: &mut [f32], n: &mut usize, r: &mut dyn FnMut() -> f64, mut x: f64, mut y: f64, mut z: f64, m: &Top, lift: f64| {
        let l = end + r() * 2.4 - z; let dz = l / (K as f64 - 1.); let dx = x * 0.018 + (r() - 0.5) * 0.02; let mut vy = 0.;
        for k in 0..K {
            let h = m.at(x, z).max(m.at(x, z + dz * 0.5)); let top = if h > -5. { h + lift } else { -9. };
            if k > 0 { let fall = y - 0.085 * dz * (1. + 2.4 * vy); vy = f64::min(1., vy + 0.05); if top > fall { y = top.min(y + dz * 1.15); vy = 0.; } else { y = fall.max(0.30); } }
            out[(*n * K + k) * 4..][..4].copy_from_slice(&v4(x, y, z, k as f64 / (K as f64 - 1.)).f32()); z += dz; x += if z < s.z1 { dx * dz * 1.6 } else { -x * 0.035 * dz };
        } *n += 1;
    };
    while n < N && guard < 4000 {
        guard += 1; let k = n as f64 / N as f64; let x = (r() * 2. - 1.) * s.x1 * 0.985;
        if winged && k > 0.74 { if let Some((z, y)) = wing.first(x) { if y > 0.7 { lay(&mut out, &mut n, &mut r, x, y + 0.03, z, &wing, 0.035); } } }
        else if k > 0.56 {
            // along the flanks, following the outline
            let e = (r() >= 0.5) as usize; let d = e as f64 * 2. - 1.; let j = (r() * sn as f64 * 0.45).floor() as usize; let Some(q) = s.side[e][j] else { continue }; let z = s.z0 + (j as f64 + 0.5) / sn as f64 * (s.z1 - s.z0); let h = 0.22 + 0.45 * r(); lay(&mut out, &mut n, &mut r, q.x + 0.05 * d, h, z, &hull, -5.);
            let b = (n - 1) * K; for i in 0..K { let zz = out[(b + i) * 4 + 2] as f64; if let (true, true, Some(o)) = (zz < s.z1, i > 0, s.side[e][along(zz)]) { let was = out[(b + i - 1) * 4] as f64; out[(b + i) * 4] = (was * 0.55 + 0.45 * ((o.x.abs() + 0.05).max(was.abs() - 0.05) * d)) as f32; } else if i > 0 { /* off the tail: on from where it left the hull */ let (was, z0) = (out[(b + i - 1) * 4] as f64, out[(b + i - 1) * 4 + 2] as f64); out[(b + i) * 4] = (was * (1. - 0.035 * (zz - z0))) as f32; } out[(b + i) * 4 + 1] = h as f32; }
        } else if let Some((z, y)) = hull.first(x) { lay(&mut out, &mut n, &mut r, x, y + 0.025, z, &hull, 0.035); }
    }
    for n in n..N { out.copy_within(0..K * 4, n * K * 4); }
    // round off the steps the grid left
    for i in 0..N { for _ in 0..2 { let mut a = [out[i * K * 4] as f64, out[i * K * 4 + 1] as f64]; for k in 1..K - 1 { for c in 0..2 { let j = (i * K + k) * 4 + c; let v = (a[c] + 2. * out[j] as f64 + out[j + 4] as f64) / 4.; a[c] = out[j] as f64; out[j] = v as f32; } } } }
    // the outline, pulled taut like a sheet over a frame
    let g = |q: &[f32], a: isize, b: isize| q[a.clamp(0, J as isize - 1) as usize * A0 + b.clamp(0, A0 as isize - 1) as usize] as f64; let mut mx = vec![0f32; J * A0]; for j in 0..J as isize { for i in 0..A0 as isize { let mut v = 0f64; for b in -1..=1 { for c in -1..=1 { v = v.max(g(&pr, j + b, i + c)); } } mx[j as usize * A0 + i as usize] = v as f32; } }
    let mut q = mx.clone(); let mut o = q.clone(); for _ in 0..26 { for j in 0..J as isize { for i in 0..A0 as isize { let at = j as usize * A0 + i as usize; let (l, r) = (g(&q, j, i - 1), g(&q, j, i + 1)); o[at] = (mx[at] as f64 * 0.97).max((l + r) * 0.5).max(q[at] as f64 * 0.2 + 0.8 * (l + r + 0.5 * g(&q, j - 1, i) + 0.5 * g(&q, j + 1, i)) / 3.) as f32; } } std::mem::swap(&mut q, &mut o); }
    (out, q)
}

/// n + 1 pairs of corners along y (or x), as a strip of triangles
fn strip(n: u32, f: impl Fn(f32, f32) -> [f32; 3]) -> Shape { let p: Vec<f32> = (0..=n).flat_map(|i| { let t = (i as f64 / n as f64) as f32; f(-1., t).into_iter().chain(f(1., t)) }).collect(); Shape::new().f("position", 3, &p).index((0..n).flat_map(|i| { let q = i * 2; [q, q + 1, q + 3, q, q + 3, q + 2] }).collect()) }

pub struct Slip { set: Set, threads: Node, cone: Node, /** hulls already traced: threads, outline, nose and tail */ seen: Vec<(&'static str, Tex, Tex, [f64; 2])>, fitted: bool, /** since the last burst began, and how strong it was */ t: f64, k: f64 }
impl Slip {
    pub fn new(g: &mut Gfx) -> Slip {
        let set = g.set(); for (n, v) in [("uRush", &[1., 0.1, 0.5, 0.][..]), ("uAir", &[0.]), ("uRun", &[0.]), ("uZs", &[-3., 3.]), ("uPop", &[9., 0.]), ("uCC", &[1.; 3])] { g.put(set, n, v); } g.putm(set, "uM", &M4::ID);
        let s = g.scene; let add = |g: &mut Gfx, shape: Shape, prog: &str, order: i32, name: &str| { let geo = g.geo(shape); let m = g.mat(prog); g.uses(m, set); let n = g.mesh(s, geo, m); let d = g.style(n); d.cull = false; d.order = order; d.name = name.into(); d.rare = true; d.visible = false; n };
        let r: Vec<f32> = (0..N * 2 * 4).map(|_| rnd() as f32).collect(); let threads = add(g, strip(12, |e, t| [e, t, 0.]).inst("iR", 4, &r), "slip_thread", 45, "threads");
        // the outline: rings on a steady beat while the burst lasts, and one great one at the instant it begins
        let cone = add(g, strip(84, |e, t| [t, e, 0.]).count(RN + 1), "slip_cone", 46, "outline"); Slip { set, threads, cone, seen: vec![], fitted: false, t: 9., k: 1. }
    }
    /// which hull the air is running over
    pub fn fit(&mut self, g: &mut Gfx, s: &Hull) {
        let i = self.seen.iter().position(|q| q.0 == s.id).unwrap_or_else(|| { let (path, prof) = trace(s); let mut t = |w, h, f, v: &[f32]| g.gpu.texture(TexDesc::new(w as u32, h as u32, f, Samp::NEAREST), Some(&f32_bytes(v))); let q = (t(K, N, Fmt::Rgba32F, &path), t(A0, J, Fmt::R32F, &prof)); self.seen.push((s.id, q.0, q.1, [s.z0, s.z1])); self.seen.len() - 1 });
        let q = &self.seen[i]; g.pic(self.set, "tPath", q.1); g.pic(self.set, "tProf", q.2); g.put(self.set, "uZs", &q.3); self.fitted = true; self.t = 9.;
    }
    /// still air
    pub fn reset(&mut self, g: &mut Gfx) { g.put(self.set, "uRush", &[1., 0.1, 0.5, 0.]); g.put1(self.set, "uAir", 0.); }
    /// everything it has is thrown off at once
    pub fn burst(&mut self, g: &mut Gfx, col: [f64; 3], k: f64) { self.t = 0.; self.k = k; g.put(self.set, "uCC", &col); }
    /// m: the hull's place. rush: colour of the burst, and how much of one there is; air: how much of the air shows; run: how far it has run
    pub fn update(&mut self, g: &mut Gfx, dt: f64, m: &M4, on: bool, wet: bool, rush: [f64; 4], air: f64, run: f64) {
        self.t += dt; let s = self.set; g.putm(s, "uM", m); g.put(s, "uRush", &rush); g.put1(s, "uAir", air); g.put1(s, "uRun", run); let on = on && self.fitted; g.show(self.threads, on && (rush[3] > 0.004 || air > 0.02));
        let a = if self.t < 0.48 { self.k * if wet { 0.4 } else { 1. } } else { 0. }; g.show(self.cone, on && (a > 0.004 || rush[3] > 0.01)); g.put(s, "uPop", &[self.t, a]);
    }
}
