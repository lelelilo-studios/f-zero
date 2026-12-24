//! Redwall: a front of dust three hundred metres high that stands across the road, and the lightning in it. And the dust that is on the move elsewhere: sand running over edges, sun in the haze of the canyon, grit on the wind.
//! The front is walked in the same way as the great cloud of the first circuit and handed to the same veil that every material looks through, so whatever is in it, or behind it, is lost in it by the right amount.
use crate::gfx::*;
use crate::gpu::*;
use m3::*;
use sim::Track;

/// middle, half-widths, top above the ground, ground: the same numbers as in shaders/storm.glsl
const C: [f64; 2] = [930., -5010.];
const RX: f64 = 770.;
const RZ: f64 = 1640.;
const RZ2: f64 = 3100.;
const TOP: f64 = 440.;
const GY: f64 = 236.;
const LO: V3 = v3(-60., 205., -8240.);
const HI: V3 = v3(1850., 960., -3180.);
/// points along a stroke, and how many strokes: the main one and its branches
const M: usize = 65;
const LS: usize = 6;

/// what of a craft shows in dust and cloud: where its flame is, how far along the lap, how strong, and its colour
pub use crate::pipeline::Glow as Flame;

fn dist(p: V3) -> f64 { p.dist(p.max(LO).min(HI)) }
fn in_sight(vp: &M4) -> bool { Frustum::of(vp).0.iter().all(|p| p.x * if p.x > 0. { HI.x } else { LO.x } + p.y * if p.y > 0. { HI.y } else { LO.y } + p.z * if p.z > 0. { HI.z } else { LO.z } + p.w >= 0.) }
/// how deep in the bank p is, metres: the same shape as bank() in the shader, for whoever asks from outside
fn depth(p: V3) -> f64 { let h = (p.y - GY) / TOP; let x = (p.x - C[0]) / RX; let z = (p.z - C[1]) / if p.z < C[1] { RZ2 } else { RZ }; let x = x + 0.075 * (sat(h) * 2.6).sin() * ss(0.2, -0.6, x); let e = x.hypot(z); ((1. - e) * RX).min(((1. - e.powi(4) * 0.97).max(0.).sqrt() * 0.84 * (1. - 0.5 * ss(0.38, 1., z)) - h) * TOP) }

pub struct Storm {
    /// how far in the eye is, 0..1: for the ear, the dust on the road and the sun
    pub inside: f64,
    /// how bright lightning makes everything just now
    pub flash: f64,
    /// strokes since last asked, how far from the eye
    pub struck: Vec<f64>,
    /// a ship lies in here. Strokes like to come down behind it, so that it stands out black against the light
    pub wreck: Option<V3>,
    pub bolt: Node, line: Geo, glow: Mat, march: Mat, pack: Mat, four: [Tex; 4], one: Tex, size: (u32, u32), at: V3, next: f64, age: f64, seed: i64, beats: [f64; 3], pow: f64, far: f64, pts: Vec<f32>, side: Vec<f32>,
}
impl Storm {
    pub fn new(g: &mut Gfx, billows: Tex) -> Storm {
        let half = |g: &mut Gfx| g.gpu.texture(TexDesc::target(1, 1, Fmt::Rgba16F, Samp::EDGE), None); let four = [half(g), half(g), half(g), half(g)]; let one = half(g); let march = g.mat("storm_march"); g.pic(march, "tN3", billows); g.put(march, "uInv", &M4::ID.0); for (n, v) in [("uSteps", 48.), ("uOut", 1.), ("uGrain", 1.)] { g.put1(march, n, v); } g.put(march, "uBolt", &[0.; 4]); g.put(march, "uGl", &[0.; 16]); g.put(march, "uGlC", &[0.; 12]);
        let pack = g.mat("cloud_soft"); for (n, t) in ["a", "b", "c", "d"].iter().zip(four) { g.pic(pack, n, t); } g.put1(pack, "uSoft", 1.); let (a, b) = (Self::into(&four), Target::to(one)); g.warm_full(march, &a); g.warm_full(pack, &b);
        let (pts, side) = (vec![0.; M * LS * 6], vec![0.; M * LS * 2]); let ix = (0..LS).flat_map(|l| (0..M - 1).flat_map(move |i| { let a = ((l * M + i) * 2) as u32; [a, a + 1, a + 3, a, a + 3, a + 2] })).collect(); let line = g.geo(Shape::new().live("position", 3, &pts).live("aS", 1, &side).index(ix)); let glow = g.mat("bolt"); g.put1(glow, "uK", 0.); let s = g.scene; let bolt = g.mesh(s, line, glow); let d = g.style(bolt); d.cull = false; d.visible = false; d.order = 46; d.name = "lightning".into();
        Storm { inside: 0., flash: 0., struck: vec![], wreck: None, bolt, line, glow, march, pack, four, one, size: (1, 1), at: ZERO, next: 2.5, age: 9., seed: 1, beats: [0.; 3], pow: 0., far: 1e4, pts, side }
    }
    fn into(four: &[Tex; 4]) -> Target { Target { color: four.iter().map(|t| (*t, 0, 0)).collect(), clear: Some([0.; 4]), ..Default::default() } }
    /// the flames of up to four craft light the dust round them
    pub fn flames(&mut self, g: &mut Gfx, craft: &[Flame]) { let (mut a, mut c) = ([0.; 16], [0.; 12]); for (k, f) in craft.iter().take(4).enumerate() { a[k * 4..k * 4 + 4].copy_from_slice(&[f.p.x, f.p.y, f.p.z, f.power]); c[k * 3..k * 3 + 3].copy_from_slice(&f.glow); } g.put(self.march, "uGl", &a); g.put(self.march, "uGlC", &c); }
    /// always from the same places at the same time of a race
    fn strike(&mut self, g: &mut Gfx, eye: V3, fwd: V3) {
        self.seed += 1; let mut r = Mulberry::new(self.seed * 7919); let near = self.inside > 0.3; let a = 2.0 + r.next() * 1.7; let fw = v3(fwd.x, 0., fwd.z).norm(); let ah = 230. + r.next() * 330.; let sd = (if r.next() < 0.5 { -1. } else { 1. }) * (70. + r.next() * 190.); let show = self.wreck.filter(|w| { let d = *w - eye; near && d.dot(fw) > 90. && d.len() < 620. });
        let (x, z) = if let Some(w) = show { (w.x + (r.next() - 0.5) * 120., w.z - 95. - r.next() * 60.) } else if near { (eye.x + fw.x * ah - fw.z * sd, eye.z + fw.z * ah + fw.x * sd) } else { (C[0] + a.cos() * RX * 0.86, C[1] + a.sin() * RZ * 0.80) };
        let top = v3(x + (r.next() - 0.5) * 60., GY + 210. + r.next() * 90., z); let bot = v3(x + (r.next() - 0.5) * 150., GY - 12., z + (r.next() - 0.5) * 150.); self.at = top.lerp(bot, 0.35); self.age = 0.; self.beats = [0., 0.09 + r.next() * 0.05, 0.19 + r.next() * 0.12]; self.pow = 0.7 + r.next() * 0.6; let d = eye.dist(self.at); let w = (d * 0.0095).max(2.2);
        // every stretch is broken in the middle, and each half again, as the air gives way
        fn walk(r: &mut Mulberry, a: V3, b: V3, rough: f64) -> [V3; M] { let mut p = [ZERO; M]; p[0] = a; p[M - 1] = b; let mut am = a.dist(b) * rough; let mut h = (M - 1) / 2; while h >= 1 { for i in (h..M).step_by(h * 2) { let q = p[i - h].lerp(p[i + h], 0.5 + (r.next() - 0.5) * 0.2); let (x, y, z) = ((r.next() - 0.5) * am, (r.next() - 0.5) * am * 0.4, (r.next() - 0.5) * am); p[i] = q + v3(x, y, z); } h /= 2; am *= 0.56; } p }
        let main = walk(&mut r, top, bot, 0.30); for l in 0..LS {
            let (mut p, mut k0) = (main, 1.); if l > 0 { let i0 = ((0.08 + 0.62 * r.next()) * M as f64).floor(); let a = main[i0 as usize]; let g = r.next() * 6.283; let len = (0.16 + 0.30 * r.next()) * (1. - i0 / M as f64 * 0.5); p = { let b = v3(a.x + g.cos() * len * 230., a.y - len * (60. + 170. * r.next()), a.z + g.sin() * len * 230.); walk(&mut r, a, b, 0.34) }; k0 = 0.5 - 0.06 * l as f64; }
            for i in 0..M { let t = (p[(i + 1).min(M - 1)] - p[i.saturating_sub(1)]).cross(eye - p[i]).norm(); let k = (l * M + i) * 2; let w = w * if l > 0 { k0 * (1. - 0.85 * i as f64 / (M - 1) as f64) } else { 1. }; for (e, s) in [-1., 1.].into_iter().enumerate() { self.pts[(k + e) * 3..(k + e) * 3 + 3].copy_from_slice(&p[i].mad(t, w * s).f32()); self.side[k + e] = s as f32; } }
        } g.rewrite(self.line, "position", 0, &self.pts); g.rewrite(self.line, "aS", 0, &self.side); self.far = d; if self.struck.len() < 8 { self.struck.push(d); }
    }
    /// before every picture. Strokes come in twos and threes, a few seconds apart
    pub fn update(&mut self, g: &mut Gfx, dt: f64, cam: &Cam) {
        let eye = cam.pos; self.inside = sat((depth(eye) + 25.) / 70.); self.next -= dt; self.age += dt; if self.next < 0. { let f = |k: f64| self.seed as f64 * k % 1.; self.next = if self.inside > 0.3 { 1.1 + f(0.37) * 1.5 } else { 3. + f(0.61) * 5.5 }; if dist(eye) < 3800. { self.strike(g, eye, cam.fwd()); } }
        let mut k = 0.; if self.age < 0.8 { for b in self.beats { if self.age > b { k += (-(self.age - b) * 16.).exp(); } } } k *= self.pow; let a = self.at; g.put(self.march, "uBolt", &[a.x, a.y, a.z, k * 1.15]); g.show(self.bolt, k > 0.02); g.put1(self.glow, "uK", k); self.flash = k * (700. / self.far.max(300.)).min(1.); g.u.uSunK = (1. - 0.93 * self.inside) as f32;
    }
    /// the front as this camera sees it, for the veil: how much of it lies before four distances
    pub fn render(&mut self, g: &mut Gfx, cam: &Cam, w: u32, h: u32, scale: f64, steps: f64) {
        let vp = cam.vp(); g.u.uClR[2] = 0.; if !in_sight(&vp) { return; } let (w, h) = (w as f64, h as f64); let near = (dist(cam.world.origin()) - 1.).max(0.); let scale = if near > 300. { (scale * 1.5).min(0.6) } else { scale }; let size = (round(w * scale).max(64.) as u32, round(h * scale).max(36.) as u32);
        if self.size != size { self.size = size; let d = |k: u32| TexDesc::target(size.0 * k, size.1 * k, Fmt::Rgba16F, Samp::EDGE); for t in self.four { g.gpu.remake(t, d(1)); } g.gpu.remake(self.one, d(2)); }
        let k = 1. - 0.6 * (near / 1600.).min(1.); g.put1(self.march, "uGrain", k); g.put1(self.pack, "uSoft", k); g.u.uClD = [near, near + 40., near + 120., near + 380.].map(|x| x as f32); g.u.uClF = (near + 1100.) as f32; g.put1(self.march, "uSteps", steps); g.putm(self.march, "uInv", &vp.inv());
        if g.full(self.march, &Self::into(&self.four)) && g.full(self.pack, &Target::to(self.one)) { g.pic(SH, "uClT", self.one); g.u.uClR = [1. / w, 1. / h, 1.].map(|x| x as f32); g.u.uClE = [1. / size.0 as f32, 1. / size.1 as f32]; }
    }
}

fn f32s(v: impl IntoIterator<Item = f64>) -> Vec<f32> { v.into_iter().map(|x| x as f32).collect() }
/// two triangles, x and y as given
fn quad(p: [[f32; 2]; 4]) -> Shape { Shape::new().f("position", 3, &p.map(|[x, y]| [x, y, 0.]).concat()).index(vec![0, 1, 2, 0, 2, 3]) }
const SQUARE: [[f32; 2]; 4] = [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]];
/// …from a foot upwards
const UPRIGHT: [[f32; 2]; 4] = [[-1., 0.], [1., 0.], [1., 1.], [-1., 1.]];
/// something without a place of its own: its shader puts it where it belongs
fn hang(g: &mut Gfx, parent: Node, s: Shape, m: Mat, order: i32, name: &str) -> Node { let q = g.geo(s); let n = g.mesh(parent, q, m); let d = g.style(n); d.cull = false; d.order = order; d.name = name.into(); n }

/// sand that has blown to an edge and runs over it: broad curtains into the sinkhole and the gorge, single threads in the canyon. [x, y, z, out x, out z, foot, width]. amb: the light at a place, and whether a curtain asks
pub fn sandfalls(g: &mut Gfx, falls: &[[f64; 7]], threads: &[[f64; 7]], amb: impl Fn(f64, f64, bool) -> [f64; 3]) -> Node {
    let (mut p, mut f, mut k, mut ae, mut ix): (Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<u32>) = Default::default(); let mut m: Vec<[f64; 9]> = vec![];
    for (n, ([x, y, z, dx, dz, y1, w], big)) in falls.iter().map(|f| (*f, true)).chain(threads.iter().map(|f| (*f, false))).enumerate() {
        let a = [-dz, dx]; let h = y - y1; const COLS: u32 = 6; let rows = round(h / 3.).max(12.) as u32; let e = amb(x, z, big); let pick = |a: f64, b: f64| if big { a } else { b };
        for l in 0..if big { 3 } else { 2 } {
            let b = (p.len() / 3) as u32; let lf = l as f64; for j in 0..=rows {
                let q = j as f64 / rows as f64; let fall = h * q.powf(1.25); let t = (2. * fall / 9.8).sqrt() * 1.15; let out = pick(7., 1.1).min(pick(1.9, 0.5) * t) + lf * pick(0.5, 0.12); let wd = w * if big { if l == 2 { 1.25 + 1.6 * q } else { 0.75 + 0.75 * q } } else { 0.30 + 1.25 * q.powf(1.4) } * 0.5;
                for i in 0..=COLS { let c = i as f64 / COLS as f64 * 2. - 1.; let o = out + (1. - c * c) * pick(0.7, 0.15); p.extend(f32s([x + dx * o + a[0] * c * wd, y - fall, z + dz * o + a[1] * c * wd])); f.extend(f32s([c, t, wd, q])); k.extend(f32s([lf, n as f64 * 3.7 + lf * 17.3, big as u8 as f64])); ae.extend(f32s(e)); }
                if j > 0 { for i in 0..COLS { let q = b + (j - 1) * (COLS + 1) + i; ix.extend([q, q + 1, q + COLS + 2, q, q + COLS + 2, q + COLS + 1]); } }
            }
        }
        for i in 0..if big { 9 } else { 4 } { let fi = i as f64; let (s, c) = (fi / 9. * 6.283).sin_cos(); m.push([x + dx * pick(7., 1.2) + c * w * 0.8, y1 + (i % 3) as f64 * pick(2.4, 0.7), z + dz * pick(7., 1.2) + s * w * 0.8, if big { 5. + w * (0.7 + (i % 4) as f64 * 0.3) } else { 1.6 + (i % 3) as f64 * 0.7 }, pick(0.55, 0.42), fi * 0.377 % 1., e[0], e[1], e[2]]); }
    }
    let s = g.scene; let group = g.node(s); let (run, puff) = (g.mat("sand_run"), g.mat("sand_puff")); hang(g, group, Shape::new().f("position", 3, &p).f("aF", 4, &f).f("aK", 3, &k).f("aE", 3, &ae).index(ix), run, 32, "sandfall"); let part = |a: usize, b: usize| f32s(m.iter().flat_map(|q| q[a..b].to_vec()));
    hang(g, group, quad(SQUARE).inst("iP", 4, &part(0, 4)).inst("iD", 2, &part(4, 6)).inst("iE", 3, &part(6, 9)), puff, 33, "sandmist"); group
}
/// the haze in the canyon, where the sun finds a way in: thin slices across the road, each lit only where the sun map says so
pub fn shafts(g: &mut Gfx, t: &Track, at: &[f64]) -> Node {
    let (mut p, mut q, mut ix) = (vec![], vec![], vec![]); for (i, s) in at.iter().enumerate() { let f = t.frame(*s); let b = i as u32 * 4; for (u, h) in [(-46., -3.), (46., -3.), (46., 120.), (-46., 120.)] { p.extend(f32s([f.p.x + f.r.x * u, f.p.y + h, f.p.z + f.r.z * u])); q.extend(f32s([u, h, i as f64 * 7.31 % 5.])); } ix.extend([b, b + 1, b + 2, b, b + 2, b + 3]); }
    let m = g.mat("beam"); g.put1(m, "uGain", 1.); let s = g.scene; hang(g, s, Shape::new().f("position", 3, &p).f("aQ", 3, &q).index(ix), m, 30, "shafts")
}
/// short streaks all round the eye that go with the wind, thick in the storm, a few over the dunes
pub struct Grit { pub node: Node, mat: Mat, v: V3, eye: V3 }
impl Grit {
    pub fn new(g: &mut Gfx, n: usize) -> Grit { let mut r = Mulberry::new(5); let a = f32s((0..n * 4).map(|_| r.next())); let mat = g.mat("grit"); g.put(mat, "uV", &[0.; 3]); g.put1(mat, "uAmt", 0.); g.put(mat, "uTint", &[0.5, 0.27, 0.15]); let s = g.scene; let node = hang(g, s, quad([[0., -1.], [1., -1.], [1., 1.], [0., 1.]]).inst("iR", 4, &a), mat, 44, "grit"); Grit { node, mat, v: ZERO, eye: v3(1e9, 0., 0.) } }
    /// amt: how much of it flies, 0..1
    pub fn update(&mut self, g: &mut Gfx, dt: f64, eye: V3, amt: f64) { let mut v = (eye - self.eye) / dt.max(1e-3); if dt == 0. || v.len() > 600. { v = ZERO; } self.eye = eye; self.v = self.v.lerp(v, 0.3); let v = self.v; g.put3(self.mat, "uV", v); g.put1(self.mat, "uAmt", amt); g.show(self.node, amt > 0.01); }
}
/// lamps on posts that lead through the storm: one after another they flare, always running the way the race goes. x, y, z, how far along; less than nothing: a red one that blinks by itself
pub fn beacons(g: &mut Gfx, list: &[[f64; 4]]) -> Node { let m = g.mat("flare"); let s = g.scene; hang(g, s, quad(SQUARE).inst("iB", 4, &f32s(list.concat())), m, 45, "beacons") }
/// where the roof of the canyon is open the sun comes down through the dust in bars. top x y z, foot x y z, half-width at the top, strength
pub fn beams(g: &mut Gfx, list: &[[f64; 8]]) -> Node { let m = g.mat("shaft"); let s = g.scene; let (a, f) = (f32s(list.iter().flat_map(|q| [q[0], q[1], q[2], q[6]])), f32s(list.iter().flat_map(|q| [q[3], q[4], q[5], q[7]]))); hang(g, s, quad(UPRIGHT).inst("iA", 4, &a).inst("iF", 4, &f), m, 31, "beams") }
/// dust devils wandering over the dunes. x, ground, z, height, seed
pub fn devils(g: &mut Gfx, list: &[[f64; 5]]) -> Node { let m = g.mat("dust_far"); let s = g.scene; let (d, e) = (f32s(list.iter().flat_map(|q| [q[0], q[1], q[2], q[3]])), f32s(list.iter().map(|q| q[4]))); hang(g, s, quad(UPRIGHT).inst("iD", 4, &d).inst("iE", 1, &e), m, 29, "devils") }
