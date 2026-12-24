//! Redwake Rift, on Ochra.
use super::*;
use crate::mods::balloons::Balloons;
use crate::mods::rift::{self, Land};
use crate::mods::riftworks::{self, GATES, Stones, Works};
use crate::mods::storm::{self, Flame, Grit, Storm};
use crate::mods::*;
use crate::pipeline::*;
use sim::{CineCam, Line, Track, Vis};
use std::sync::Arc;

const DUST: [f64; 3] = [0.16, 0.10, 0.07];
/// where the light is measured along the road, and how much sand lies there
struct Road { t: Arc<Track>, up: Vec<V3>, r: Vec<V3>, l: Vec<V3>, sun: Vec<f64>, sky: Vec<f64>, /** from metre, amount */ sand: Vec<(f64, f64)> }
impl Road {
    fn new(t: &Arc<Track>, j: &J) -> Road {
        let v = |k: &str| j[k].arr().iter().map(|q| q.n::<3>().into()).collect(); let m = |n: &str| t.mark(n); let sand = vec![(0., 0.30), (m("throat"), 0.42), (m("lantern"), 0.55), (m("window"), 0.5), (m("swell"), 1.), (m("ribs"), 0.9), (m("storm"), 1.), (m("pipe0") - 60., 0.85), (m("pipe"), 0.6), (m("well"), 0.5), (m("geode"), 0.16), (m("terrace"), 0.45), (m("leap"), 0.35), (m("chim"), 0.3), (m("top"), 0.4)];
        Road { t: t.clone(), up: v("up"), r: v("r"), l: v("l"), sun: j["sun"].nums(), sky: j["sky"].nums(), sand }
    }
    fn at<T: Copy + std::ops::Mul<f64, Output = T> + std::ops::Add<Output = T>>(&self, a: &[T], s: f64) -> T { let n = a.len(); let x = self.t.wrap(s) / self.t.length * n as f64; let i = x.floor() as usize % n; let t = x - x.floor(); a[i] * (1. - t) + a[(i + 1) % n] * t }
    fn sky(&self, s: f64) -> f64 { self.at(&self.sky, s) }
    fn sand(&self, s: f64) -> f64 { let q = &self.sand; let n = q.len(); for i in 0..n { let (a, b) = (q[i].0, if i + 1 < n { q[i + 1].0 } else { self.t.length }); if s >= a && s < b { let p = q[(i + n - 1) % n].1; return p + (q[i].1 - p) * ss(a - 1., a + 160., s); } } q[n - 1].1 }
    /// how far one is under rock: in the canyon, in the cave, in the chimney
    fn inside(&self, s: f64) -> f64 { let m = |n: &str| self.t.mark(n); let a = 0.62 * ss(m("throat") - 10., m("throat") + 60., s) * (1. - ss(m("window") - 10., m("window") + 40., s)); let b = ss(m("geode") - 10., m("geode") + 90., s) * (1. - ss(m("geode1") + 60., m("geode1") + 170., s)); let c = 0.7 * ss(m("chim"), m("chim") + 60., s) * (1. - ss(m("top") - 60., m("top"), s)); a.max(b).max(c) }
    /// the nearest place on the road, as the map shows it
    fn nearest(&self, x: f64, z: f64) -> f64 { let (mut b, mut m) = (0, 1e18); for i in (0..self.t.n).step_by(4) { let p = self.t.p[i]; let d = (p.x - x).powi(2) + (p.z - z).powi(2); if d < m { m = d; b = i; } } b as f64 * self.t.step }
}

pub struct Redwake { road: Road, pub mesh: trackmesh::TrackMesh, pub land: Land, works: Works, stones: Stones, balloons: Balloons, pub storm: Storm, grit: Grit, /** what makes a sound as one flies through it: gates, the bones, the rings that hold the pipe. Metres along the road */ pub hoops: Vec<f64>, /** a volume of smoke, for explosions too */ pub billows: Tex, /** stretches the distances at which things get coarser */ low: f64, /** where the sun map was made for */ at: V3, t0: f64 }

impl Redwake {
    pub async fn load(g: &mut Gfx, p: &mut Pipeline, l: &Loader, track: &Arc<Track>, line: &Arc<Line>) -> Result<Redwake, String> {
        let t = track; let m = |n: &str| t.mark(n); let q = p.q; let paint = rift::paint(g, l, q.aniso); road_paint(g, l, &q); let i = l.tex(g, "ochra/sky.jpg", Pic::new(Samp::EDGE.wrap_s_only().aniso(4))); g.pic(SH, "uSkyTex", i);
        let sky = l.json("ochra/sky.json").await?; light(g, &sky, [1.; 3]); g.u.uSunW = g.u.uSunDir; g.u.uFog = [0.000115, 1. / 330., 1., 0.]; g.u.uOrb = [0., 0., 0., 1.]; /* one stays on the ground here, but light and brushed steel are held back as they are high up on the other circuit */ mirrors(g, l, &sky, "ochra/env.webp", "ochra/horizon.png").await?; let meta = l.json("ochra/land.json").await?; let road = Road::new(t, &meta["road"]);
        // ---- the light along the road
        trackmesh::shared(g, t); { const W: usize = 2048; let s = |i: usize| (i as f64 + 0.5) / W as f64 * t.length; let mut v = Vec::with_capacity(W * 16); for a in [&road.up, &road.r, &road.l] { for i in 0..W { let s = s(i); let q = road.at(a, s) * (1. + 0.7 * (1. - ss(0.05, 0.5, road.sky(s)))); v.extend([q.x, q.y, q.z, 1.]); } } for i in 0..W { let s = s(i); v.extend([road.at(&road.sun, s), road.sky(s), road.sand(s), 1.]); } let i = g.gpu.texture(TexDesc::new(W as u32, 4, Fmt::Rgba16F, Samp::EDGE.wrap_s_only()), Some(&half_bytes(v.into_iter()))); g.pic(SH, "tAmb", i); }
        g.put(SH, "uGap", &t.gap); let gaps: Vec<f64> = t.gaps.iter().take(3).flat_map(|g| [g.a, g.b]).collect(); g.put(SH, "uGaps", &gaps); for n in ["uTunnel", "uSea", "uSea2", "uLoop", "uCork"] { g.put(SH, n, &[-1e6; 2]); } g.put(SH, "uPadT", &[-1e3; 32]); trackmesh::track_texture(g, t, line, |s| road.sky(s));
        let mesh = trackmesh::build(g, t); for q in &mesh.pieces { p.caster(g, q.node, None, false); g.style(q.node).layers = layer::MAIN | layer::STATIC | if q.kind == "shell" { layer::NEARCAST } else { 0 }; }
        let i = l.tex(g, "ochra/cirrus.jpg", Pic::new(Samp::EDGE.wrap_s_only().aniso(2))); p.sky = Some(sky::ring(g, i)); let billows = noise3::billows(g);
        { let (a, b) = (m("geode") + 105., m("geode1") + 20.); let cave: Vec<f64> = (0..6).flat_map(|i| { let q = t.frame(a + (b - a) * i as f64 / 5.).p; [q.x, q.y + 14., q.z] }).collect(); g.put(SH, "uCave", &cave); g.put(SH, "uWell", &rift::WELL); g.put(SH, "uCaveS", &[m("geode") + 30., m("geode1") + 120.]); g.put(SH, "uPoolS", &[m("lantern") - 190., m("window")]); }
        let buf = l.bytes("ochra/mesh/land.bin", false).await?; let land = Land::load(g, p, &meta, &buf, paint).await?; drop(buf);
        let props = l.json("ochra/props.json").await?; let (bones, rocks) = (l.bytes("ochra/mesh/bones.bin", false).await?, l.bytes("ochra/mesh/rocks.bin", false).await?); riftworks::letters().await; let works = Works::load(g, p, t, &props, &bones, paint).await?; let stones = Stones::load(g, p, t, &props, &rocks, paint).await?; riftworks::crystals(g, &props); rift::pool(g); let balloons = Balloons::new(g);
        // ---- everything that is in the air
        let mut storm = Storm::new(g, billows); let list = |k: &str| props[k].arr().iter().map(|q| q.n::<7>()).collect::<Vec<_>>(); storm::sandfalls(g, &list("falls"), &list("threads"), |x, z, big| { let a = road.at(&road.up, road.nearest(x, z)).arr(); [0, 1, 2].map(|k| (a[k] * if big { 0.8 } else { 1. }).max(DUST[k])) }); let grit = Grit::new(g, if q.lite { 380 } else { 900 });
        if !q.lite { let d = if q.name == "ultra" { 9. } else { 13. }; let mut at = vec![]; for (a, b) in [(m("throat") + 60., m("window") + 20.), (m("chim") + 60., m("top"))] { let mut s = a; while s < b { at.push(s); s += d; } } storm::shafts(g, t, &at); } // where the sun reaches into the canyon there is something for it to shine on
        let beams: Vec<[f64; 8]> = props["beams"].arr().iter().map(J::n).collect(); let of = |f: &dyn Fn(&[f64; 8]) -> [f64; 4]| beams.iter().take(13).flat_map(f).collect::<Vec<f64>>(); g.put(SH, "uBeamA", &of(&|q| [q[0], q[1], q[2], q[6] * 0.8])); g.put(SH, "uBeamB", &of(&|q| [q[3], q[4], q[5], q[7]]));
        let rays: Vec<[f64; 8]> = props["rays"].arr().iter().map(J::n).collect(); let pool: Vec<f64> = rays.iter().take(20).flat_map(|q| [q[3], q[4], q[5], q[6] * 1.35]).collect(); g.put(SH, "uPool", &pool); storm::beams(g, &rays); storm::devils(g, &[[-1500., 236., -3300., 150., 0.1], [-250., 238., -2550., 190., 0.45], [350., 238., -3000., 120., 0.72], [-900., 236., -4300., 170., 0.9]]);
        // the lamps on the posts, and three that still work on the wreck in the storm
        let mut lamps: Vec<[f64; 4]> = riftworks::posts(t).iter().map(|q| { let c = q.light(); [c.x, c.y, c.z, q.s] }).collect(); { let [x, y, z, yaw] = props["hulls"][0].n::<4>(); storm.wreck = Some(v3(x, y + 20., z)); for (a, h, k) in [(-88., 37., 1.), (-14., 24., 2.), (96., 30., 3.)] { lamps.push([x + yaw.cos() * a, y + h, z + yaw.sin() * a, -k]); } } storm::beacons(g, &lamps);
        let mut hoops: Vec<f64> = props["ribs"].arr().iter().chain(props["trestles"].arr()).map(|q| q[0].f()).chain(GATES.iter().map(|q| m(q.0) + q.1)).collect(); hoops.sort_by(f64::total_cmp);
        // the sun's own map is a window that is moved along with the race. In light space it is wide and low
        p.sun_box = Some([0., 0., 0., 1150., 575., 3200.]); Ok(Redwake { road, mesh, land, works, stones, balloons, storm, grit, hoops, billows, low: if q.lite { 0.72 } else { 1. }, at: v3(1e9, 0., 0.), t0: 0. })
    }
}
impl World for Redwake {
    fn late(&self, g: &Gfx, l: &Loader) -> Late { Box::pin(self.land.late(l, g.inbox())) }
    fn focus(&mut self, g: &mut Gfx, p: &mut Pipeline, s: f64) {
        let mut v = if s > -1e8 { self.road.t.frame(s + 330.).p } else { p.cam.pos.mad(p.cam.fwd(), 420.) }; v.y = v.y.min(560.); let l = V3::from(g.u.uSunDir.map(|x| x as f64)); let r = UP.cross(l).norm(); let u = l.cross(r); let d = v - self.at;
        if d.dot(r).abs() > 330. || d.dot(u).abs() > 170. { self.at = v; if let Some(b) = &mut p.sun_box { b[..3].copy_from_slice(&v.arr()); } p.static_dirty = true; }
    }
    fn cull(&mut self, g: &mut Gfx, cam: Option<&Cam>) { match cam { Some(c) => self.land.pick(g, c.pos, self.low), None => self.land.pick(g, self.at, 2.2) } }
    fn place(&mut self, g: &mut Gfx, p: &mut Pipeline, s: f64) {
        let eye = p.cam.pos; let t = g.u.uTime as f64; let q = &self.road; self.works.update(g, eye); self.stones.update(g, eye, self.low); self.balloons.update(g, t);
        for q in &self.mesh.pieces { let Some(l) = q.lod else { continue }; let geo = g.at(q.node).geo.unwrap(); let b = g.geo_at(geo).sphere; let d = b.c.dist(eye) - b.r; g.g(geo).range = l[if d > 2000. { 2 } else if d > 420. { 1 } else { 0 }]; }
        if s <= -1e8 { return; } let dt = clamp(t - self.t0, 0., 0.1); self.t0 = t; self.storm.update(g, dt, &p.cam); let k = self.storm.inside; g.u.uDust[3] = (0.0013 * k) as f32; self.grit.update(g, dt, eye, k.max(0.10 * q.sand(q.t.wrap(s)) * ss(0.45, 0.8, q.sky(s))));
        let (a, r, l) = (q.at(&q.up, s), q.at(&q.r, s), q.at(&q.l, s)); let low = a * 0.45 + (r + l) * 0.14; for (o, v) in g.u.uAmb.iter_mut().zip([a, r, l, v3(low.x * 0.95, low.y * 0.80, low.z * 0.72)]) { *o = v.w(0.).f32(); }
        let f = q.t.frame(s); g.u.uAmbF = [f.r.x, f.u.x, f.t.x, 0., f.r.y, f.u.y, f.t.y, 0., f.r.z, f.u.z, f.t.z, 0.].map(|x| x as f32);
    }
    fn clouds(&mut self, g: &mut Gfx, cam: &Cam, _mirror: bool, size: (u32, u32), scale: f64, steps: f64) { self.storm.render(g, cam, size.0, size.1, scale, steps); }
    fn stir(&mut self, g: &mut Gfx, _dt: f64, craft: &[Flame]) { self.storm.flames(g, craft); }
    fn here(&self, s: f64) -> Here { let q = &self.road; let s = q.t.wrap(s); Here { sun: q.at(&q.sun, s), sky: q.sky(s), inside: q.inside(s), sand: q.sand(s) } }
    fn hoops(&self) -> &[f64] { &self.hoops }
    fn strikes(&mut self) -> Vec<f64> { std::mem::take(&mut self.storm.struck) }
    fn sight(&self, i: usize, t: f64, cam: &mut Cam, lead: &Vis) -> Option<(f64, Option<f64>)> {
        let tr = &self.road.t; let m = |n: &str| tr.mark(n); const NOWHERE: Option<f64> = Some(-1e9);
        // from beside the road at one place to beside it at another; and along it, a little over the asphalt
        let from = |c: &mut Cam, s: f64, u: f64, h: f64, s1: f64, u1: f64, h1: f64, fov: f64| { let a = tr.surface(tr.wrap(s), 0.); let b = tr.surface(tr.wrap(s1), 0.); c.pos = a.p.mad(a.r, u) + UP * h; c.up = UP; c.look_at(b.p.mad(b.r, u1) + UP * h1); c.fov = fov; };
        let along = |c: &mut Cam, s: f64, u: f64, h: f64, ahead: f64, fov: f64| { let a = tr.surface(tr.wrap(s), u); let b = tr.surface(tr.wrap(s + ahead), u * 0.5); c.pos = a.p.mad(a.u, h); c.up = a.u; c.look_at(b.p.mad(b.u, h * 0.8)); c.fov = fov; };
        let chase = |c: &mut Cam, a: f64, d: f64, h: f64, f: f64| CineCam::orbit(c, lead, a, d, h, f, 0.8, 0.4);
        Some(match i {
            0 => { cam.pos = v3(1050. + t * 7., 505. - t * 4., -2210. + t * 9.); cam.up = UP; cam.look_at(v3(2150., 330., -2620.)); cam.fov = 52.; (9., NOWHERE) }
            1 => { let s = m("throat") + 90. + t * 52.; along(cam, s, -3., 7.5, 66., 68.); (8., Some(s)) }
            2 => { chase(cam, 0.55 + t * 0.10, 8.6 - t * 0.15, 1.5 + t * 0.08, 46.); (7., None) }
            3 => { from(cam, m("ribs") - 60. + t * 9., -74. + t * 2., 9. + t * 1.2, m("ribs") + 260., -6., 22., 58.); (8., NOWHERE) }
            4 => { let s = m("geode") + 130. + t * 34.; along(cam, s, 6., 9., 80., 70.); (8., Some(s)) }
            5 => { from(cam, m("swell") + 640., 210., 46. + t * 2., m("storm") + 200., -60., 90., 56.); (8., NOWHERE) }
            6 => { chase(cam, 2.75 - t * 0.05, 11.5, 2.6, 58.); (7., None) }
            _ => return None,
        })
    }
}
