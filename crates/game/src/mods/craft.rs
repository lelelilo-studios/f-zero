//! The craft: clearcoat paint, twill carbon, heat-tinted alloy, an open cockpit edged in leather, animated airbrakes.
use super::damage::{self, Damage, Hull, NP, Parts};
use super::livery::{self, Pal};
use super::pilot::{self, CockpitGlass, PilotVisual, Pilots, Seat};
use crate::gfx::*;
use crate::mods::fx::Glow;
use crate::gpu::*;
use crate::load::*;
use m3::*;
use sim::mesh::{Mesh, Normals};
use sim::{Craft, Frame, J, SCALE, SHIPS, Ship, Snap, Track, Vis};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// hull floor relative to the simulated hover point
pub const ORIGIN_Y: f64 = -0.56 * SCALE;

/// one type of craft: its shapes in three sizes, what it breaks into, its paint
pub struct Entry { pub ship: &'static Ship, pub lods: [Geo; 3], /** the first two in memory, for the wreck */ pub hulls: Vec<Hull>, pub hinge: [f64; 2], pub liv: Tex, pub parts: Parts, pub glass: Geo, pub wrecks: [Cell<Option<Geo>>; 2] }
/// all four, in the order of SHIPS
pub struct Ships { pub e: Vec<Rc<Entry>>, pub dig: Tex, /** what they throw their shadows with */ pub depth: Mat, spare: RefCell<Vec<Set>> }
/// ships.json, the meshes that go with it, parts.json
pub struct ShipFiles { meta: J, parts: J, mesh: Vec<Vec<Mesh>> }
pub async fn fetch_ships(l: &Loader) -> Result<ShipFiles, String> {
    let meta = l.json("ships.json").await?; let buf = l.bytes("mesh/ships.bin", false).await?; let parts = l.json("parts.json").await?; let mut all = vec![];
    for s in &SHIPS { let mut q = vec![]; for m in meta[s.id]["lods"].arr() { q.push(mesh(m, &buf).await?); } all.push(q); } livery::lettering().await; Ok(ShipFiles { meta, parts, mesh: all })
}
pub async fn load_ships(g: &mut Gfx, l: &Loader) -> Result<Ships, String> { let f = fetch_ships(l).await?; Ok(Ships::new(g, f)) }
/// real places out of a packed mesh, in the box from lo to hi
pub fn places(m: &J, d: &Mesh) -> Vec<f32> { let (lo, hi) = (m["lo"].n::<3>(), m["hi"].n::<3>()); d.pos.chunks_exact(4).flat_map(|p| [0, 1, 2].map(|a| (lo[a] + p[a] as f64 / 65535. * (hi[a] - lo[a])) as f32)).collect() }
/// position, normal and colour of a packed mesh at its real size
pub fn real(pos: &[f32], d: Mesh) -> Shape {
    let s = Shape::new().f("position", 3, pos); let s = match &d.nor { Normals::I8(n) => s.raw("normal", 4, Kind::I8N, &n.iter().map(|x| *x as u8).collect::<Vec<u8>>()), Normals::I16(n) => s.raw("normal", 4, Kind::I16N, &n.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>()) };
    s.raw("color", 4, Kind::U8N, &d.col).index(d.idx).flat()
}
/// small whole numbers that the shader wants as they are
pub fn whole_bytes(v: &[u8]) -> Vec<u8> { v.iter().flat_map(|x| half(*x as f64).to_le_bytes()).collect() }
impl Ships {
    pub fn new(g: &mut Gfx, f: ShipFiles) -> Ships {
        let dig = livery::digit_atlas(g); let depth = g.mat("craft_depth"); let ShipFiles { meta, parts, mesh } = f; let mut e = vec![];
        for (ship, mesh) in SHIPS.iter().zip(mesh) {
            let m = &meta[ship.id]; let mut hulls: Vec<Hull> = mesh.iter().enumerate().map(|(i, d)| Hull { pos: places(m["lods"].idx(i), d), nor: match &d.nor { Normals::I8(n) => n.iter().map(|x| (*x as f64 / 127.) as f32).collect(), Normals::I16(n) => n.iter().map(|x| (*x as f64 / 32767.) as f32).collect() }, col: d.col.clone(), part: vec![], idx: d.idx.clone() }).collect();
            let p = Parts::fit(&mut hulls, &parts[ship.id]); let lods: Vec<Geo> = mesh.into_iter().zip(&hulls).map(|(d, h)| g.geo(real(&h.pos, d).raw("aPart", 4, Kind::F16, &whole_bytes(&h.part)))).collect(); hulls.truncate(2);
            let ws = [0, 1].map(|k| m["ws"].idx(k).arr().iter().map(|v| V3::from(v.n::<3>())).collect::<Vec<_>>()); let glass = pilot::glass_geometry(g, &ws, ship.seat.into(), ship.rim);
            e.push(Rc::new(Entry { ship, lods: [lods[0], lods[1], lods[2]], hulls, hinge: m["hinge"].n(), liv: livery::make_livery(g, ship.id), parts: p, glass, wrecks: Default::default() }));
        }
        Ships { e, dig, depth, spare: RefCell::default() }
    }
    pub fn of(&self, s: &Ship) -> &Rc<Entry> { self.e.iter().find(|e| e.ship.id == s.id).unwrap() }
    fn set(&self, g: &mut Gfx) -> Set { self.spare.borrow_mut().pop().unwrap_or_else(|| g.set()) }
}
/// what the paint is made of. share: a set for what the pilot and the glass want to know too; without one it stays with the material. wreck: the same paint on a hull in pieces, each with its own place and attitude (see wreck.rs)
pub fn craft_material(g: &mut Gfx, lib: &Ships, e: &Entry, pal: &Pal, num: u32, share: Option<Set>, wreck: bool) -> Mat {
    let m = g.mat(if wreck { "craft WRECK" } else { "craft" }); let s = e.ship; if let Some(s) = share { g.uses(m, s); } let vec4 = |v: [f64; 4]| v;
    if wreck { g.put1(m, "uFade", 1.); g.put(m, "uCc", &[0.; 4 * NP]); g.put(m, "uCq", &[0., 0., 0., 1.].repeat(NP)); g.put(m, "uCp", &[0., -500., 0., 0.].repeat(NP)); }
    let nz: Vec<f64> = (0..4).flat_map(|i| s.noz.get(i).copied().unwrap_or(vec4([0., 99., 0., 1.]))).collect(); g.put(m, "uNz", &nz); g.pic(m, "tLiv", e.liv); g.pic(m, "tDig", lib.dig); g.put(m, "uHinge", &e.hinge); g.put(m, "uNumT", &s.num_t); g.put(m, "uNumS", &s.num_s);
    for (n, c) in [("uBase", pal.base), ("uA", pal.a), ("uB", pal.b), ("uNumC", pal.num)] { g.put(m, n, &c); } g.put1(m, "uPM", pal.metal); g.put(m, "uDigit", &[if num >= 10 { (num / 10) as f64 } else { -1. }, (num % 10) as f64]);
    for n in ["uHeat", "uFlash", "uNear"] { g.put1(m, n, 0.); } g.put(m, "uFlap", &[0.; 2]); g.put(m, "uRot", &M4::ID.m3()); g.put(m, "uSeat", &s.seat); g.put(m, "uEye", &[0.; 3]); damage::whole(g, m, &e.parts.cuts);
    g.put(m, "uDR", &[1., 0., 0.]); g.put(m, "uDCol", &[0.1; 3]); g.put(m, "uDW", &[16., 0., 1., 1.]);
    let mut q = |n: &str, v: &[f64]| match share { Some(s) => g.put(s, n, v), None => g.put(m, n, v) }; q("uThr", &[0.]); q("uFlame", &pal.flame.unwrap_or([0.30, 0.52, 1.])); q("uSkyV", &[1.]); q("uWarm", &[0.]); q("uDP", &[0.; 3]); q("uDN", &[0., 1., 0.]); q("uDT", &[0., 0., 1.]); q("uRing", &[0.; 2]); m
}

/// a craft on the screen
pub struct CraftVisual {
    pub e: Rc<Entry>, /** what it sheds in bits */ pub cols: [[f64; 3]; 3], /** the stage sets pad and hit, the effects see to the rest */ pub s_e: Glow, /** one of its shapes is on */ pub drawn: bool, pub ship: &'static Ship, pub seed: f64, pub pal: Pal, pub num: u32,
    /// everything it is made of hangs from here
    pub root: Node, pub mat: Mat, /** what the pilot and the glass know of the light it stands in */ pub share: Set, pub lods: [Node; 3], pub shadow: Node, /** energy that clings to the bodywork; the effects switch it on and feed it: uE charge, pad, hit, warning; uF colour and strength of the flow; uFR how far that has run */ pub aura: Node, pub aura_mat: Mat,
    pub pilot: Option<PilotVisual>, pub glass: Option<CockpitGlass>, pub dmg: Damage,
    /// where it is drawn: the hull's own axes in the world, scaled
    pub m: M4, pub origin: V3, pub pos: V3, pub fwd: V3, pub up: V3, pub right: V3, /** the race's side of it, between two steps */ pub vis: Vis,
    roll: f64, roll_v: f64, pitch_v: f64, yaw_v: f64, yaw_vv: f64, hit0: f64, flap: [f64; 2], heat: f64, lon: f64, sp1: Option<f64>,
    pub thr: f64, pub flame: [f64; 3], pub hidden: bool, pub spin_dir: f64, /** how close to the eye it starts to dissolve, 0: never */ pub near: f64, pub cheer: bool, /** seconds it goes on dripping */ pub drip: f64,
}
impl CraftVisual {
    pub fn new(g: &mut Gfx, lib: &Ships, parent: Node, ship: &Ship, pal: Pal, num: u32, seed: f64, pilots: Option<(&Rc<Pilots>, usize)>) -> CraftVisual {
        let e = lib.of(ship).clone(); let ship = e.ship; let root = g.node(parent); g.style(root).name = "craft".into(); let share = lib.set(g); let mat = craft_material(g, lib, &e, &pal, num, Some(share), false); let lods = e.lods.map(|q| { let n = g.mesh(root, q, mat); g.show(n, false); n });
        let shadow = g.mesh(root, e.lods[1], mat); let d = g.style(shadow); d.layers = layer::DYNAMIC; d.depth = Some(lib.depth);
        let aura_mat = g.mat("aura"); g.put(aura_mat, "uE", &[0.; 4]); g.put(aura_mat, "uF", &[0.; 4]); g.put1(aura_mat, "uFR", 0.); let aura = g.mesh(root, e.lods[1], aura_mat); let d = g.style(aura); d.visible = false; d.order = 43;
        let (pilot, glass) = match pilots { Some((l, who)) => (Some(PilotVisual::new(g, l, who, &[share], ship.seat.into(), root, seed)), Some(CockpitGlass::new(g, &e, share, root))), None => (None, None) };
        CraftVisual { e, cols: [pal.base, pal.a, pal.b], s_e: Glow::default(), drawn: false, ship, seed, flame: pal.flame.unwrap_or([0.30, 0.52, 1.]), pal, num, root, mat, share, lods, shadow, aura, aura_mat, pilot, glass, dmg: Damage::default(), m: M4::ID, origin: ZERO, pos: ZERO, fwd: ZERO, up: ZERO, right: ZERO, vis: Vis { grounded: true, ..Default::default() }, roll: 0., roll_v: 0., pitch_v: 0., yaw_v: 0., yaw_vv: 0., hit0: 0., flap: [0.; 2], heat: 0., lon: 0., sp1: None,
            thr: 0., hidden: false, spin_dir: 1., near: 0., cheer: false, drip: 0. }
    }
    /// c: the race's craft; a: how far between its last state (pv) and this one, 0..1
    pub fn update(&mut self, g: &mut Gfx, tr: &Track, c: &Craft, pv: &Snap, a: f64, dt: f64, t: f64, cam: &Cam) {
        let v = Vis::between(tr, pv, c, a); self.vis = v; self.pos = v.pos;
        // the hull shows two things at once: what the thumb is doing this instant, and how hard the craft is really cornering. It points into the bend and leans on it
        let sp = (c.speed / 168.).min(1.3); let ab = c.ab_r - c.ab_l; let lean = (0.35 + 0.65 * sp).min(1.); let load = if c.grounded { clamp(c.yaw_rate / (1.75 - 1.09 * (c.speed / 165.).min(1.)), -1., 1.) } else { 0. };
        let want = ((c.inp.steer * 0.38 + v.steer * 0.20 + load * 0.42) * 0.34 + ab * 0.15 - v.slip * 0.22) * lean + if c.shunt_t > 0. { c.shunt_dir * 0.42 } else { 0. };
        let mut point = ((c.inp.steer * 0.42 + v.steer * 0.20 + load * 0.38) * 0.17 + ab * 0.03) * lean; if c.scrape > 0.2 && point * c.scrape_side > 0. { point *= 0.2; } // never through the rail
        // a knock rocks the hull, not the picture
        if c.hit > self.hit0 + 0.02 { let k = (c.hit * 1.7).min(1.); self.roll_v -= c.hit_side * k * 5.; self.yaw_vv -= c.hit_side * k * 2.4; if c.hit_side == 0. { self.pitch_v -= 0.03 * k; } } self.hit0 = c.hit;
        if dt > 0. { let w = 13.; let x = self.roll - want; let q = self.roll_v + w * x; let e = (-w * dt).exp(); self.roll = want + (x + q * dt) * e; self.roll_v = (self.roll_v - q * w * dt) * e; }
        // a shade under critical: each tap shows
        let n = (dt * 240.).ceil().max(0.); let h = dt / n.max(1.); for _ in 0..n as u32 { self.yaw_vv += (225. * (point - self.yaw_v) - 21. * self.yaw_vv) * h; self.yaw_v += self.yaw_vv * h; }
        let acc = if c.surge_t > 0. { 0.035 } else { 0. } - c.inp.brake * 0.04 * (sp * 2.).min(1.); self.pitch_v += (if c.grounded { acc } else { c.pitch * 0.9 } - c.land_q * 0.05 - self.pitch_v) * damp(8., dt);
        let s = self.seed; let bob = (((t * 2.1 + s).sin() * 0.035 + (t * 3.7 + s * 2.).sin() * 0.018) * (1.15 - sp.min(1.)) + (t * 41. + s).sin() * 0.004 * sp) * SCALE;
        let yaw = self.yaw_v + if c.spin_t > 0. { self.spin_dir * 12.56637 * (1. - (1. - c.spin_a).powf(2.2)) } else { 0. }; let f = v.fwd * yaw.cos() + v.right * yaw.sin(); let r0 = f.cross(v.up); let f = f * self.pitch_v.cos() + v.up * self.pitch_v.sin(); let u1 = r0.cross(f); let (sr, cr) = self.roll.sin_cos();
        self.fwd = f; self.up = u1 * cr + r0 * sr; self.right = f.cross(self.up); let o = self.pos.mad(v.up, ORIGIN_Y + bob + sr.abs() * 0.62); let m = M4::basis(self.right, self.up, -f); let rot = m.m3(); g.put(self.mat, "uRot", &rot); let m = m.scale(V3::all(SCALE)).pos(o); self.m = m; self.origin = o; g.n(self.root).local = Some(m);
        let near = cam.pos.dist(o) * (cam.fov * PI / 360.).tan() / 0.75; let ld = if near < 19. { 0 } else if near < 60. { 1 } else { 2 }; let show = !self.hidden && !(c.dead > 0.) && !(c.invuln > 0. && (t * 40.).sin() > 0.4); for (i, n) in self.lods.iter().enumerate() { g.show(*n, show && i == ld); } self.drawn = show; g.show(self.shadow, show);
        let k = damp(12., dt); for (f, ab) in self.flap.iter_mut().zip([c.ab_l, c.ab_r]) { *f += (ab.max(c.inp.brake * 0.8) - *f) * k; } g.put(self.mat, "uFlap", &self.flap); self.thr += (c.thrust_vis - self.thr) * damp(14., dt); g.put1(self.share, "uThr", self.thr); self.heat += ((0.25 * self.thr).max(self.thr - 0.55) - self.heat) * damp(1.4, dt); g.put1(self.mat, "uHeat", self.heat); self.dmg.update(g, self.mat, dt, c.hull / c.spec.hull);
        g.put1(self.mat, "uNear", self.near); g.put3(self.mat, "uEye", cam.pos.at(&m.inv()));
        if let Some(p) = &mut self.pilot {
            // what the seat does to a cushion: it leans out of a bend, sinks back under power, is squashed by a landing
            let lon = if dt > 0. { clamp((c.speed - self.sp1.unwrap_or(c.speed)) / dt / 55., -1., 1.) } else { self.lon }; self.sp1 = Some(c.speed); self.lon += (lon - self.lon) * damp(9., dt); let seal = c.wet || o.y > 420.;
            let st = Seat { lat: load * 0.9 + v.slip * 0.5 + if c.spin_t > 0. { self.spin_dir * 1.2 } else { 0. } + if c.shunt_t > 0. { c.shunt_dir } else { 0. }, lon: self.lon + if c.surge_t > 0. { 0.55 } else { 0. }, speed: sp, vert: if c.grounded { c.land_q * 1.2 } else { -0.5 }, steer: v.steer, wind: seal.then_some(0.06), cheer: self.cheer, wet: if self.drip > 0. && !seal { 1. } else { 0. }, free: false };
            p.update(g, dt, &st, if near < 13. { 0 } else if near < 46. { 1 } else { 2 }, show && near < 420., Some(&rot)); if let Some(q) = &mut self.glass { q.update(g, dt, if seal { 1. } else { 0. }, show && near < 90.); }
        }
    }
    /// is any of its hulls on the screen?
    pub fn seen(&self, g: &Gfx) -> bool { self.lods.iter().any(|n| g.at(*n).visible) }
    /// where the deck is, so the bodywork can reflect it: the road there, how far across it, sky and warm lamplight and sun that reach it, whether there is a rail, how far into the tunnel
    pub fn deck(&mut self, g: &mut Gfx, f: &Frame, u: f64, sky: f64, warm: f64, lit: f64, on: bool, ring: f64) {
        let (m, s) = (self.mat, self.share); g.put(s, "uRing", &[warm * 2., ring]); g.put3(s, "uDP", f.p); g.put3(s, "uDN", f.u); g.put3(s, "uDT", f.t); g.put3(m, "uDR", f.r); g.put(m, "uDW", &[f.hw, u, sky, if on { 1. } else { 0. }]); g.put1(s, "uSkyV", sky); g.put1(s, "uWarm", warm);
        let k = warm * 0.035; g.put(m, "uDCol", &[0.075 * sky + 0.06 * lit + 0.004 + k, 0.078 * sky + 0.05 * lit + 0.004 + 0.8 * k, 0.088 * sky + 0.032 * lit + 0.004 + 0.56 * k]);
    }
    /// off the screen for good; its materials go to the next one
    pub fn dispose(self, g: &mut Gfx, lib: &Ships) { if let Some(p) = self.pilot { p.dispose(g); } if let Some(p) = self.glass { p.dispose(g); } g.remove(self.root); g.drop_mat(self.mat); g.drop_mat(self.aura_mat); lib.spare.borrow_mut().push(self.share); }
}
/// colours and number: the player's craft wears those of its works, the i-th rival its own
pub fn palette_for(ship: &Ship, player: bool, i: usize) -> (Pal, u32) { if player { (livery::palette(ship.id), ship.number) } else { let p = livery::rival_palette(i); (p, p.n) } }

/// time-trial ghost: a pale shell of the craft that set the best lap, drawn additively so it never hides the road
pub struct Ghost { pub mesh: Node, mat: Mat }
impl Ghost {
    pub fn new(g: &mut Gfx, lib: &Ships, parent: Node, ship: &Ship) -> Ghost { let mat = g.mat("ghost"); g.put1(mat, "uFade", 0.); g.put1(mat, "uT", 0.); let mesh = g.mesh(parent, lib.of(ship).lods[1], mat); let d = g.style(mesh); d.cull = false; d.order = 50; d.visible = false; Ghost { mesh, mat } }
    /// d: flat list of s, u, h sampled every `step` seconds of the lap
    pub fn update(&mut self, g: &mut Gfx, d: &[f64], step: f64, lap: f64, tr: &Track, cam: &Cam, t: f64) {
        let n = d.len() / 3; let x = lap / step; let i = x.floor(); if !(i >= 0. && i < n as f64 - 1.) { g.show(self.mesh, false); return; } let q = x - i; let d = &d[i as usize * 3..]; let l = tr.length; let (mut a, mut b) = (d[0], d[3]); if b < a - l / 2. { b += l; } else if b > a + l / 2. { a += l; }
        let s = a + (b - a) * q; let u = d[1] + (d[4] - d[1]) * q; let h = d[2] + (d[5] - d[2]) * q; let f = tr.ride(tr.wrap(s), u); let fw = f.t.mad(f.r, (d[4] - d[1]) / (b - a).max(4.)).norm(); let r = fw.cross(f.u).norm(); let p = f.p.mad(f.u, h + ORIGIN_Y);
        g.n(self.mesh).local = Some(M4::basis(r, f.u, -fw).scale(V3::all(SCALE)).pos(p)); g.put1(self.mat, "uT", t); g.put1(self.mat, "uFade", sat((p.dist(cam.pos) - 5.) / 12.)); g.show(self.mesh, true);
    }
    pub fn dispose(self, g: &mut Gfx) { g.remove(self.mesh); g.drop_mat(self.mat); }
}
