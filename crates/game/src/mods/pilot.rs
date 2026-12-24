//! The pilots: stuffed cushions in racing kit. Cloth, seams and gear come from tools/pilot_kit.py; here they are lit, and given a life of their own.
use super::craft::{Entry, places, real};
use crate::gfx::*;
use crate::gpu::*;
use crate::js::warn;
use crate::load::*;
use m3::*;
use sim::mesh::Mesh;
use sim::{J, PILOTS, SCALE};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// cushion units to hull units
pub const SIZE: f64 = 1.06;
/// how each of them sits: tilt, nod (+ is back), lean (+ is back), slouch, and how they fidget: how often, how much sideways, how much nodding
fn way(id: &str) -> [f64; 7] { match id {
    "nori" => [-0.05, 0.02, 0., 0.02, 0.8, 0.3, 0.2], "pip" => [0.03, -0.13, -0.07, 0.07, 2.6, 0.5, 0.5], "tansy" => [0.05, -0.02, -0.02, 0., 3.4, 1.5, 0.8], "mochi" => [0.13, 0.09, 0.05, 0.05, 0.6, 0.6, 0.3], "wren" => [-0.03, 0.03, 0.02, -0.04, 2.1, 0.7, 0.7],
    "biscuit" => [-0.10, 0.07, 0.04, 0.09, 0.9, 1.1, 0.4], "juno" => [-0.07, 0.12, 0.07, 0.04, 0.7, 0.7, 0.3], "quill" => [0.02, -0.15, -0.08, 0.03, 1.2, 0.2, 0.3], "sorrel" => [0.06, 0.03, 0., 0., 1.0, 1.7, 0.3], "moss" => [0.03, 0.05, 0.03, 0.05, 1.1, 0.3, 1.5], "marlow" => [0.08, 0.02, 0., -0.03, 1.4, 1.0, 0.5],
    _ => [0., -0.05, -0.04, 0., 1.7, 0.5, 0.3],
} }

/// one of the twelve: shapes in three sizes, colours and cloths
pub struct Kind_ { pub id: &'static str, pub lods: [Geo; 3], meta: J, full: Cell<bool> }
/// all of them, in the order of PILOTS
pub struct Pilots { /** the cloths as layers of one texture, so that no weave bleeds into its neighbour far off */ pub cloth: Tex, pub list: Vec<Kind_>, mats: Vec<String>, ids: J, depth: Mat, chute: Geo, lines: Geo, ball: Geo, spare: RefCell<Vec<Set>> }
/// pilots.json, the meshes that go with it, and the cloths
pub struct PilotFiles { meta: J, mesh: Vec<Vec<Mesh>>, first: usize, own: Mesh, cloth: (u32, u32, Vec<u8>) }
fn fits(m: &J, d: Mesh) -> Shape { let p = places(m, &d); let s = sphere_of(&p); real(&p, d).sphere(s.c, s.r * 1.4) }
/// first: the pilot in the player's own seat, wanted in full from the start. For the rest the second mesh stands in until late() has fetched the first
pub async fn fetch_pilots(l: &Loader, first: usize) -> Result<PilotFiles, String> {
    let meta = l.json("pilots.json").await?; let buf = l.bytes("mesh/pilots.bin", false).await?; let own = l.bytes(&format!("mesh/{}.bin", PILOTS[first].id), false).await?; let mut all = vec![]; for p in &PILOTS { let m = &meta["pilots"][p.id]["lods"]; all.push(vec![mesh(m.idx(1), &buf).await?, mesh(m.idx(2), &buf).await?]); }
    let own = mesh(meta["pilots"][PILOTS[first].id]["lods"].idx(0), &own).await?; let cloth = l.pixels("cloth.webp").await?; Ok(PilotFiles { meta, mesh: all, first, own, cloth })
}
pub async fn load_pilots(g: &mut Gfx, l: &Loader, first: usize) -> Result<Rc<Pilots>, String> { let f = fetch_pilots(l, first).await?; Ok(Pilots::new(g, f)) }
/// twelve cells of 512 x 512, four across, one below the other
pub fn cloth_array(g: &mut Gfx, w: u32, px: &[u8]) -> Tex {
    let n = 512usize; let mut o = Vec::with_capacity(n * n * 48); for k in 0..12 { for y in 0..n { let a = ((k >> 2) * n + y) * w as usize * 4 + (k % 4) * n * 4; o.extend_from_slice(&px[a..a + n * 4]); } } g.gpu.texture(TexDesc::new(512, 512, Fmt::Rgba8, Samp::REPEAT.aniso(8)).mips().array(12), Some(&o))
}
impl Pilots {
    pub fn new(g: &mut Gfx, f: PilotFiles) -> Rc<Pilots> {
        let cloth = cloth_array(g, f.cloth.0, &f.cloth.2); let meta = f.meta; let mut list = vec![]; for (p, d) in PILOTS.iter().zip(f.mesh) { let m = meta["pilots"][p.id].clone(); let mut d = d.into_iter().enumerate().map(|(i, d)| g.geo(fits(m["lods"].idx(i + 1), d))); let (a, b) = (d.next().unwrap(), d.next().unwrap()); drop(d); let stand = g.geo_with(a, Shape::new()); list.push(Kind_ { id: p.id, lods: [stand, a, b], meta: m, full: Cell::new(false) }); }
        let q = &list[f.first]; let full = g.geo(fits(q.meta["lods"].idx(0), f.own)); g.swap_geo(q.lods[0], full); q.full.set(true);
        let depth = g.mat("pilot_depth"); let chute = chute_geometry(g); let ball = { let s = sphere(0.98, 40, 28); g.geo(s) };
        // the lines of the parachute, drawn as slim ribbons, never thinner than a pixel and a bit
        let (mut a, mut b, mut e) = (vec![], vec![], vec![]); for i in 0..8 { let h = (i as f64 + 0.5) / 8. * 6.283; let p = [if i % 4 < 2 { 0.42f32 } else { -0.42 }, 0.10, 0.]; let q = [(h.cos() * 1.5) as f32, 2.85, (h.sin() * 1.5) as f32]; for d in [[0f32, -1.], [0., 1.], [1., 1.], [0., -1.], [1., 1.], [1., -1.]] { a.extend(p); b.extend(q); e.extend(d); } }
        let lines = g.geo(Shape::new().f("position", 3, &a).f("aQ", 3, &b).f("aE", 2, &e).sphere(v3(0., 1.5, 0.), 3.));
        Rc::new(Pilots { cloth, list, mats: meta["mats"].arr().iter().map(|m| m.str().to_string()).collect(), ids: meta["cloth"].clone(), depth, chute, lines, ball, spare: RefCell::default() })
    }
    /// fetch what stands in for the full meshes still, one after the other; each takes its place in every craft that uses it. Call it once, when the title is up. Pictures of it are drawn as soon as g.pump() has run
    pub fn late(self: &Rc<Self>, g: &Gfx, l: &Loader) {
        let (me, l, inbox) = (self.clone(), l.clone(), g.inbox()); wasm_bindgen_futures::spawn_local(async move { for i in 0..me.list.len() {
            let q = &me.list[i]; if q.full.get() { continue; } let m = q.meta["lods"].idx(0); let d = match l.bytes(&format!("mesh/{}.bin", q.id), true).await { Ok(b) => mesh(m, &b).await, Err(e) => Err(e) }; match d { Err(e) => warn(&e), Ok(d) => { let me = me.clone(); inbox.put(move |g| { let q = &me.list[i]; let s = fits(q.meta["lods"].idx(0), d); let full = g.geo(s); g.swap_geo(q.lods[0], full); q.full.set(true); }); } }
        } });
    }
    /// are all of them here in full?
    pub fn complete(&self) -> bool { self.list.iter().all(|q| q.full.get()) }
    fn set(&self, g: &mut Gfx) -> Set { self.spare.borrow_mut().pop().unwrap_or_else(|| g.set()) }
}
/// colour and cloth of every material (cloth -1: none), pattern, lantern and window: what the shader wants to know of one of them
fn look(g: &mut Gfx, lib: &Pilots, p: &Kind_, s: Set) {
    let l = &p.meta["look"]; let mut c = vec![[0.5, 0.5, 0.5, -1.]; lib.mats.len()]; let at = |m: &str| lib.mats.iter().position(|x| x == m).unwrap(); let id = |cl: &str| lib.ids[cl].f(); let mut set = |m: &str, h: &str, cl: &str| { let q = hex(h); c[at(m)] = [q[0], q[1], q[2], if cl.is_empty() { -1. } else { id(cl) }]; };
    let or = |a: &str, b: &str| -> (String, String) { let v = if l[a].is_null() { &l[b] } else { &l[a] }; (v.idx(0).str().into(), v.idx(1).str().into()) }; let one = |k: &str, d: &str| -> String { let s = l[k].str(); if s.is_empty() { d.into() } else { s.into() } };
    let body = or("body", "body"); set("body", &body.1, &body.0); for (m, a, b) in [("suit", "suit", "body"), ("scarf", "scarf", "trim"), ("trim", "trim", "trim")] { let q = or(a, b); set(m, &q.1, &q.0); }
    if l["hat"].is_null() { set("hat", "#efe2c4", "fleece"); } else { set("hat", l["hat"].idx(1).str(), l["hat"].idx(0).str()); } set("patch", &one("hat2", "#f3ead6"), "felt"); set("mitt", l["mitt"].str(), "felt"); set("leather", l["leather"].str(), "leather"); set("belt", l["belt"].str(), "web"); set("thread", l["thread"].str(), "");
    for m in ["smile", "openm", "wobble", "squint"] { set(m, "#2a1512", "felt"); } set("mouth", "#1b1a1c", "felt"); set("opent", "#e0685f", "felt"); set("white", "#ffffff", ""); set("eye", "#010101", ""); set("metal", l["metal"].str(), ""); set("glass", &one("lens", if l["shade"].b() { "#1f9a5a" } else { "#cfe6ee" }), "");
    set("plastic", &one("plastic", "#888888"), ""); set("plastic2", &one("plastic2", "#333333"), ""); set("lamp", if p.id == "pip" { "#fff0c4" } else { "#4fd8ff" }, ""); set("lid", &body.1, &body.0); for x in &mut c[at("lid")][..3] { *x *= 0.8; }
    g.put(s, "uMC", &c.concat()); let (pat, two) = if !l["plaid"].is_null() { (1., &l["plaid"]) } else if !l["panels"].is_null() { (2., &l["panels"]) } else { (0., &l["panels"]) }; g.put1(s, "uPat", pat); g.put(s, "uP1", &hex(two.idx(0).str())); g.put(s, "uP2", &hex(two.idx(1).str())); g.put1(s, "uGlow", if l["glow"].b() { 1. } else { 0. }); g.put1(s, "uClear", if l["clear"].b() { 1. } else { 0. });
    g.put(s, "uEyes", &p.meta["eyes"].idx(0).n::<3>()); for n in ["uSway", "uPose", "uAirP", "uFace"] { g.put(s, n, &[0.; 4]); } g.put(s, "uRotP", &M4::ID.m3()); g.put1(s, "uWet", 0.); g.pic(s, "tCloth", lib.cloth);
}
/// the windscreen, and a bubble that swings shut before water and space
pub fn glass_geometry(g: &mut Gfx, ws: &[Vec<V3>; 2], seat: V3, rim: f64) -> Geo {
    let (mut p, mut n, mut b, mut c, mut ix) = (vec![], vec![], vec![], vec![], Vec::<u32>::new()); let [a, e] = ws; let k = a.len(); let mut add = |v: V3, m: V3, k: f32| { p.extend(v.f32()); n.extend(m.f32()); b.push(k); c.extend([rim as f32, seat.z as f32]); };
    for i in 0..k { let t = a[(i + 1).min(k - 1)] - a[i.saturating_sub(1)]; let m = t.cross(e[i] - a[i]).norm(); add(a[i], m, 0.); add(e[i], m, 0.); if i > 0 { let i = i as u32 * 2; ix.extend([i - 2, i - 1, i, i, i - 1, i + 1]); } }
    let o = k as u32 * 2; let (nu, nv, r) = (40, 18, v3(0.88, 1.36, 0.90)); const FULL: f64 = 2.7; /* rounder than a ball at the shoulders: there are square cushions to be got under it */ let sw = |x: f64| x.max(0.).powf(2. / FULL); for j in 0..=nv { for i in 0..=nu { let (t, q) = (j as f64 / nv as f64 * PI * 0.5, i as f64 / nu as f64 * PI * 2.); let (h, c) = (sw(t.sin()), sw(t.cos())); let d = v3(h * q.sin(), c, h * q.cos()); let (hn, cn) = (h.powf(FULL - 1.), c.powf(FULL - 1.)); add(v3(d.x * r.x, rim + d.y * r.y, seat.z - 0.02 + d.z * r.z), v3(hn * q.sin() / r.x, cn / r.y, hn * q.cos() / r.z).norm(), 1.); if j > 0 && i > 0 { let x = o + j * (nu + 1) + i; ix.extend([x, x - 1, x - nu - 1, x - 1, x - nu - 2, x - nu - 1]); } } }
    g.geo(Shape::new().f("position", 3, &p).f("normal", 3, &n).f("aB", 1, &b).f("uv", 2, &c).index(ix))
}
/// a ball of w slices and h rings
pub fn sphere(r: f64, w: u32, h: u32) -> Shape {
    let (mut p, mut n, mut t, mut ix) = (vec![], vec![], vec![], vec![]); for y in 0..=h { let v = y as f64 / h as f64; let off = if y == 0 { 0.5 / w as f64 } else if y == h { -0.5 / w as f64 } else { 0. }; for x in 0..=w { let u = x as f64 / w as f64; let q = v3(-r * (u * TAU).cos() * (v * PI).sin(), r * (v * PI).cos(), r * (u * TAU).sin() * (v * PI).sin()); p.extend(q.f32()); n.extend(q.norm().f32()); t.extend([(u + off) as f32, (1. - v) as f32]); } }
    for y in 0..h { for x in 0..w { let g = |y: u32, x: u32| y * (w + 1) + x; let (a, b, c, d) = (g(y, x + 1), g(y, x), g(y + 1, x), g(y + 1, x + 1)); if y > 0 { ix.extend([a, b, d]); } if y < h - 1 { ix.extend([b, c, d]); } } } Shape::new().f("position", 3, &p).f("normal", 3, &n).f("uv", 2, &t).index(ix)
}
fn chute_geometry(g: &mut Gfx) -> Geo {
    let (mut p, mut c, mut ix) = (Vec::<f32>::new(), vec![], Vec::<u32>::new()); let (n, m) = (48u32, 12u32); for j in 0..=m { for i in 0..=n { let (a, t) = (i as f64 / n as f64 * PI * 2., j as f64 / m as f64 * 1.42); let seg = (a * 4.).sin().abs(); let r = t.sin() * (1. - 0.07 * (1. - seg) * t); let y = t.cos() * 0.80 - 0.06 * (1. - seg) * t * t; p.extend(v3(a.cos() * r, y, a.sin() * r).f32()); c.extend([(i as f64 / n as f64) as f32, (j as f64 / m as f64) as f32]); if i > 0 && j > 0 { let x = j * (n + 1) + i; ix.extend([x, x - 1, x - n - 1, x - 1, x - n - 2, x - n - 1]); } } }
    let nor = normals(&p, &ix); g.geo(Shape::new().f("position", 3, &p).f("normal", 3, &nor).f("uv", 2, &c).index(ix))
}
/// smooth ones: at each corner the faces round it, each by its size
pub fn normals(p: &[f32], ix: &[u32]) -> Vec<f32> {
    let mut o = vec![0f32; p.len()]; let at = |v: &[f32], i: u32| { let i = i as usize * 3; v3(v[i] as f64, v[i + 1] as f64, v[i + 2] as f64) }; for t in ix.chunks_exact(3) { let (a, b, c) = (at(p, t[0]), at(p, t[1]), at(p, t[2])); let n = (c - b).cross(a - b); for &i in t { let q = (at(&o, i) + n).f32(); let i = i as usize * 3; o[i..i + 3].copy_from_slice(&q); } }
    for i in 0..o.len() / 3 { let q = at(&o, i as u32).norm().f32(); o[i * 3..i * 3 + 3].copy_from_slice(&q); } o
}

/// what a pilot feels: sideways load, how it speeds up, speed 0..1.3, up and down, the wheel; wind (None: as fast as it goes), wet 0..1; free: out of the seat, hands off
#[derive(Clone, Copy, Debug, Default)]
pub struct Seat { pub lat: f64, pub lon: f64, pub speed: f64, pub vert: f64, pub steer: f64, pub wind: Option<f64>, pub cheer: bool, pub wet: f64, pub free: bool }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mood { Smile, /** joy */ Open, /** eyes shut */ Hurt, Worry }
pub struct PilotVisual {
    pub index: usize, way: [f64; 7], seed: f64, lib: Rc<Pilots>, pub node: Node, mat: Mat, /** what its shaders are told of it alone */ pub vals: Set, pub lods: [Node; 3], /** a visor one can see through */ pane: Option<(Node, Mat)>, pub shadow: Node,
    x: [f64; 8], v: [f64; 8], t: f64, blink: f64, look: f64, /** seconds it goes on looking */ pub look_t: f64, pub mood: Mood, mood_t: f64, air: f64, wet: f64,
}
fn spring(x: &mut f64, v: &mut f64, want: f64, w: f64, z: f64, dt: f64) { let n = (dt * 180.).ceil(); let h = dt / n; for _ in 0..n as u32 { *v += (w * w * (want - *x) - 2. * z * w * *v) * h; *x += *v * h; } }
impl PilotVisual {
    /// share: the values of the craft it sits in, so that both stand in the same light, the first before the second. root: what it moves with
    pub fn new(g: &mut Gfx, lib: &Rc<Pilots>, index: usize, share: &[Set], seat: V3, root: Node, seed: f64) -> PilotVisual {
        let p = &lib.list[index]; let vals = lib.set(g); look(g, lib, p, vals); let node = g.node(root); g.n(node).local = Some(M4::size(V3::all(SIZE)).pos(seat)); let mat = g.mat("pilot"); g.uses(mat, vals); for s in share { g.uses(mat, *s); } let lods = p.lods.map(|q| { let n = g.mesh(node, q, mat); g.show(n, false); n });
        let pane = p.meta["look"]["clear"].b().then(|| { let m = g.mat_with("pilot CLEAR", |s| { s.transparent = true; s.depth_write = false; s.blend = Some([SRC_ALPHA, ONE_MINUS_SRC_ALPHA, NIL, ONE]); }); g.uses(m, vals); for s in share { g.uses(m, *s); } let n = g.mesh(node, p.lods[0], m); g.style(n).order = 40; (n, m) });
        let shadow = g.mesh(node, p.lods[2], mat); let d = g.style(shadow); d.layers = layer::DYNAMIC; d.depth = Some(lib.depth);
        PilotVisual { index, way: way(p.id), seed, lib: lib.clone(), node, mat, vals, lods, pane, shadow, x: [0.; 8], v: [0.; 8], t: seed * 3.1, blink: 1. + seed % 2., look: 0., look_t: 0., mood: Mood::Smile, mood_t: 0., air: 0., wet: 0. }
    }
    pub fn feel(&mut self, m: Mood, secs: f64) { if self.mood_t > 0. && self.mood == Mood::Hurt && m == Mood::Worry { return; } self.mood = m; self.mood_t = secs; }
    pub fn kick(&mut self, x: f64, z: f64, sq: f64) { self.v[0] += x; self.v[1] += z; self.v[2] += sq; }
    pub fn glance(&mut self, a: f64, secs: f64) { if self.look_t <= 0. { self.look = a; self.look_t = secs; } }
    pub fn update(&mut self, g: &mut Gfx, dt: f64, st: &Seat, ld: usize, show: bool, rot: Option<&[f64; 9]>) {
        let z = self.seed; self.t += dt; let t = self.t; if self.mood_t > 0. { self.mood_t -= dt; if self.mood_t <= 0. { self.mood = Mood::Smile; } } if self.look_t > 0. { self.look_t -= dt; } let look = if self.look_t > 0. { self.look } else { 0. }; let [wt, wn, wl, wq, wf, wa, wb] = self.way; let calm = 1. - 0.6 * st.speed.min(1.); let wob = (t * wf + z).sin() * 0.024 * wa; let cheer = |x: f64| if st.cheer { x } else { 0. };
        if dt > 0. {
            let d = dt.min(0.1); let lon = clamp(st.lon, -1., 1.); let want = [(-st.lat * 0.17 + wob, 13., 0.30), (lon * 0.20 + 0.05 * st.speed, 12., 0.32), (clamp(st.vert, -1., 1.) * 0.16 + cheer(0.09 * (t * 13.).sin()), 19., 0.28), (look * 0.62 - st.steer * 0.30, 9., 0.85), (look * 0.55, 8., 0.9), (lon * 0.10 - 0.10 * st.speed, 10., 0.5), (-st.lat * 0.10 - st.steer * 0.09, 11., 0.45), (cheer(0.10 * (t * 6.5).sin().abs()), 16., 0.5)];
            for (k, (to, w, z)) in want.into_iter().enumerate() { spring(&mut self.x[k], &mut self.v[k], to, w, z, d); } self.air += (st.wind.unwrap_or((st.speed * 1.15).min(1.)) - self.air) * (1. - (-d * 3.).exp());
        }
        let (x, s) = (self.x, self.vals); let lim = |k: usize, m: f64| clamp(x[k], -m, m); g.put(s, "uSway", &[lim(0, 0.32), clamp(x[1] + wl, -0.34, 0.34), clamp(x[2] + wq, -0.22, 0.28), lim(7, 0.2)]);
        g.put(s, "uPose", &[clamp(x[3] + (t * wf * 0.37 + z * 2.).sin() * 0.10 * wa * calm, -1.5, 1.5), lim(4, 1.9), clamp(x[5] + wn + (t * wf * 1.3 + z).sin() * 0.030 * wb * calm, -0.4, 0.4), clamp(x[6] + wt + (t * wf * 0.8 + z).sin() * 0.030 * wa * calm, -0.35, 0.35)]); g.put(s, "uAirP", &[self.air, t % 1000., z, if st.free { 1. } else { 0. }]);
        self.blink -= dt; if self.blink < -0.16 { self.blink = 1.6 + 3.4 * rnd(); } let b = if self.blink < 0. { ((-self.blink / 0.16).min(1.) * PI).sin() } else { 0. }; g.put(s, "uFace", &[if self.mood == Mood::Open || st.cheer { 1. } else if self.mood == Mood::Smile { 0. } else { 2. }, b, if self.mood == Mood::Hurt { 1. } else { 0. }, clamp(look * 0.7 - st.steer * 0.8, -1., 1.)]);
        self.wet += (st.wet - self.wet) * (1. - (-dt * if st.wet > self.wet { 9. } else { 0.35 }).exp()); g.put1(s, "uWet", self.wet); for (i, n) in self.lods.iter().enumerate() { g.show(*n, show && i == ld); } g.show(self.shadow, show && ld < 2);
        if let Some((n, _)) = self.pane { g.show(n, show && ld < 2); if ld < 2 { let q = self.lib.list[self.index].lods[ld]; if g.at(n).geo != Some(q) { g.n(n).geo = Some(q); } } } if let Some(r) = rot { g.put(s, "uRotP", r); }
    }
    pub fn dispose(self, g: &mut Gfx) { g.remove(self.node); g.drop_mat(self.mat); if let Some((_, m)) = self.pane { g.drop_mat(m); } self.lib.spare.borrow_mut().push(self.vals); }
}
/// windscreen and bubble of one hull
pub struct CockpitGlass { mat: Mat, pub mesh: Node, /** 0..1: how far it is closed */ pub k: f64 }
impl CockpitGlass {
    pub fn new(g: &mut Gfx, e: &Entry, share: Set, root: Node) -> CockpitGlass { let mat = g.mat("glass"); g.uses(mat, share); g.put1(mat, "uShut", 0.); let mesh = g.mesh(root, e.glass, mat); g.style(mesh).order = 41; CockpitGlass { mat, mesh, k: 0. } }
    pub fn update(&mut self, g: &mut Gfx, dt: f64, shut: f64, show: bool) { self.k = clamp(self.k + sign(shut - self.k) * (shut - self.k).abs().min(dt * 2.6), 0., 1.); let e = self.k * self.k * (3. - 2. * self.k); g.put1(self.mat, "uShut", e * 1.02 - 0.02); g.show(self.mesh, show); }
    pub fn dispose(self, g: &mut Gfx) { g.remove(self.mesh); g.drop_mat(self.mat); }
}

// ---- when the ship goes, the pilot does not go with it
const FEATHERS: usize = 220;
/// the down that flies when a cushion is thrown about
pub struct Down { p: Vec<f32>, v: Vec<f32>, i: usize, last: f64, geo: Geo, mat: Mat, mesh: Node }
impl Down {
    pub fn new(g: &mut Gfx, scene: Node) -> Down {
        let p = vec![-99f32; FEATHERS * 4]; let geo = g.geo(Shape::new().f("position", 3, &[-1., 0., 0., 1., 0., 0., 1., 1., 0., -1., 1., 0.]).index(vec![0, 1, 2, 0, 2, 3]).live_inst("iP", 4, &p).live_inst("iV", 4, &p)); let mat = g.mat("feather"); g.put1(mat, "uT", 0.); g.put1(mat, "uSkyV", 1.);
        let mesh = g.mesh(scene, geo, mat); let d = g.style(mesh); d.cull = false; d.rare = true; d.order = 42; d.visible = false; Down { v: p.clone(), p, i: 0, last: -99., geo, mat, mesh }
    }
    pub fn burst(&mut self, g: &mut Gfx, t: f64, p: V3, v: V3, n: usize, spread: f64) {
        for _ in 0..n { self.i = (self.i + 1) % FEATHERS; let a = rnd() * 6.283; let c = rnd() * 2. - 1.; let q = (1. - c * c).sqrt(); let r = spread * (0.3 + 0.7 * rnd()); let i = self.i * 4; self.p[i..i + 4].copy_from_slice(&p.w(t).f32()); self.v[i..i + 4].copy_from_slice(&v4(v.x * 0.35 + a.cos() * q * r, v.y * 0.35 + c * r * 0.8 + spread * 0.3, v.z * 0.35 + a.sin() * q * r, rnd()).f32()); }
        g.rewrite(self.geo, "iP", 0, &self.p); g.rewrite(self.geo, "iV", 0, &self.v); self.last = t;
    }
    pub fn update(&mut self, g: &mut Gfx, t: f64) { g.put1(self.mat, "uT", t); g.show(self.mesh, t - self.last < 4.6); }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Medium { Air, Water, Space }
/// the pilot, thrown clear: up out of the smoke, a handkerchief of its own cloth opens over it, and it sails down waving. Under water and above the air it rides in its bubble
pub struct Bail { root: Node, pub pv: PilotVisual, own: Set, pub p: V3, pub v: V3, q: Q, w: V3, pub t: f64, pub mode: Medium, open: f64, /** the player's own */ pub me: bool, chute: Node, cm: Mat, lines: Node, lm: Mat, ball: Option<Mat> }
impl Bail {
    /// share: the values of the craft it sat in; o, q, v: where it is, which way up, how fast
    pub fn new(g: &mut Gfx, scene: Node, lib: &Rc<Pilots>, index: usize, share: Set, o: V3, q: Q, v: V3, mode: Medium, me: bool) -> Bail {
        let root = g.node(scene); let own = lib.set(g); g.put(own, "uRing", &[0.; 2]); g.put1(own, "uSkyV", 1.); let mut pv = PilotVisual::new(g, lib, index, &[own, share], ZERO, root, index as f64 * 1.3); let w = v3((rnd() - 0.5) * 7., (rnd() - 0.5) * 5., (rnd() - 0.5) * 7.); pv.feel(Mood::Hurt, 0.9);
        let c = match lib.list[index].id { "lumina" => "#d23b2a", "nori" => "#ff7a2f", "pip" => "#f0801f", "tansy" => "#8fb814", "mochi" => "#d8605a", "wren" => "#2f7f86", "biscuit" => "#c2412d", "juno" => "#1f6f63", "quill" => "#d8383a", "sorrel" => "#6f5b8c", "moss" => "#a33b35", _ => "#e8622a" };
        let cm = g.mat("chute"); g.put(cm, "uA", &hex("#fff1d6")); g.put(cm, "uB", &hex(c)); g.pic(cm, "tCloth", lib.cloth); g.put1(cm, "uK", 0.); let chute = g.mesh(root, lib.chute, cm); let d = g.n(chute); d.pos.y = 2.7; d.size(1.55); d.visible = false;
        let lm = g.mat("cord"); g.put(lm, "uRes", &[1600., 900.]); let lines = g.mesh(root, lib.lines, lm); g.show(lines, false); let ball = (mode != Medium::Air).then(|| { let m = g.mat("glass"); g.uses(m, own); g.put1(m, "uShut", 0.); let n = g.mesh(root, lib.ball, m); g.style(n).order = 41; m });
        Bail { root, pv, own, p: o, v, q, w, t: 0., mode, open: 0., me, chute, cm, lines, lm, ball }
    }
    /// ground: how high the road is under a place, if there is any; by: the place and speed of what it is to stay beside; size: of the picture, in pixels. False when it can go
    pub fn update(&mut self, g: &mut Gfx, dt: f64, cam: &Cam, ground: impl Fn(V3) -> Option<f64>, by: Option<(V3, V3)>, size: (u32, u32)) -> bool {
        if dt <= 0. { return true; } self.t += dt; let t = self.t; let m = self.mode; let air = m == Medium::Air;
        // your own stays beside what is left of the ship, so that you see it is all right
        if let (Some((p, v)), true) = (by, t > 0.12) { let n = (dt * 120.).ceil(); let h = dt / n; for _ in 0..n as u32 { self.v += (34. * (p - self.p) - 11. * (self.v - v)) * h; } }
        let sw = t > if self.me { 0.70 } else { 0.42 } && air; self.open += (if sw { 1. } else { 0. } - self.open) * (1. - (-dt * 5.).exp()); let k = if by.is_some() { 0. } else { match m { Medium::Water => 1.1, Medium::Space => 0.25, _ => 0.06 + if self.me { 0.34 } else { 0.42 } * self.open } };
        if by.is_none() { self.v.y += match m { Medium::Water => 5., Medium::Space => 0., _ => -9. } * dt; } let e = (-k * dt).exp(); self.v.x *= e; self.v.z *= e; self.v.y *= if air { (-if by.is_some() { 0. } else { 0.06 + 2.6 * self.open } * dt).exp() } else { e }; self.p = self.p.mad(self.v, dt); if let Some(h) = ground(self.p) { if self.p.y < h + 0.5 { self.p.y = h + 0.5; self.v.y = self.v.y.abs() * 0.35; } }
        let ww = self.w.len(); if ww > 1e-4 { self.q = Q::axis(self.w / ww, ww * dt) * self.q; } self.w *= (-dt * if air { 1.2 + 4. * self.open } else { 0.6 }).exp();
        if air { let a = (cam.pos.x - self.p.x).atan2(cam.pos.z - self.p.z) + PI; let want = Q::axis(UP, a) * Q::axis(v3(1., 0., 0.), (t * 2.2).sin() * 0.16) * Q::axis(v3(0., 0., 1.), (t * 1.9).cos() * 0.16); self.q = self.q.slerp(want, 1. - (-dt * 4. * self.open).exp()); }
        let d = g.n(self.root); d.pos = self.p; d.q = self.q; d.size(SCALE * if self.me { 1.02 + 0.5 * t.min(1.) } else { 1.2 }); let on = air && self.open > 0.06; g.show(self.chute, on); g.show(self.lines, on); g.put(self.lm, "uRes", &[size.0 as f64, size.1 as f64]); g.put1(self.cm, "uK", (self.open * 1.05).min(1.));
        let ln = if self.me { 0.74 } else { 1. }; let k = 0.15 + 0.85 * self.open; g.n(self.lines).scale = v3(k, ln, k); g.n(self.chute).pos.y = 2.7 * ln; if t > 0.95 && self.pv.mood == Mood::Smile { self.pv.feel(Mood::Open, 2.); }
        let d = cam.pos.dist(self.p); self.pv.update(g, dt, &Seat { lat: (t * 2.2).sin() * 0.5, wind: Some(if air { 0.55 } else { 0.1 }), free: true, ..Default::default() }, if d < 25. { 0 } else if d < 70. { 1 } else { 2 }, true, Some(&M4::of(self.q).m3())); t < 9. && d < 500.
    }
    pub fn dispose(self, g: &mut Gfx) { let lib = self.pv.lib.clone(); self.pv.dispose(g); g.remove(self.root); for m in [Some(self.cm), Some(self.lm), self.ball].into_iter().flatten() { g.drop_mat(m); } lib.spare.borrow_mut().push(self.own); }
}
