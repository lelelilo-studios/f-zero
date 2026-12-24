//! Saltglass Strait.
use super::*;
use crate::mods::*;
use crate::orbit::{self, Air};
use crate::pipeline::*;
use sim::{CineCam, Line, Track, Vis};
use std::f64::consts::PI;
use std::sync::Arc;

pub struct Saltglass {
    track: Arc<Track>, base: V3, air: Air, ocean: ocean::Ocean, clouds: clouds::Clouds, heaps: cumulus::Cumulus, road: trackmesh::TrackMesh, ter: terrain::Terrain, shoals: shoals::Shoals, /** the wave wall is the stage's to move; `hoops` is what one hears going by overhead */ pub st: structs::Structs,
    /** sun and open sky all round the road, as measured */ light: [Vec<f64>; 2], /** all that stands in the sea and is not seen from under it */ ground: Vec<Node>, climb: Vec<Node>, sea: Node, pit: Node, gone: bool, wide: bool,
}
/// how far one is inside the tunnel
pub fn inside(t: &Track, s: f64) -> f64 { let [a, b] = t.tunnel; ss(a - 12., a + 46., s) * (1. - ss(b - 46., b + 12., s)) }
/// a list of values all round the road, as it is at s
fn along(v: &[f64], t: &Track, s: f64) -> f64 { let n = v.len(); let x = s / t.length * n as f64; let i = x.floor().rem_euclid(n as f64) as usize; let t = x - x.floor(); v[i] * (1. - t) + v[(i + 1) % n] * t }
/// how much sky light falls on the road
fn sky_over(v: &[f64], t: &Track, s: f64) -> f64 { (0.25 + 0.85 * along(v, t, s)).min(1.) * (1. - 0.93 * inside(t, s)) }
/// piles and hulls disturb the water too: draw them into the map of how far it is to the shore. at: x, z, side
fn stamp_foam(px: &mut [u8], n: usize, list: &[[f64; 4]], [x0, z0, w]: [f64; 3]) {
    let k = w / n as f64; let byte = |x: f64| x.round_ties_even() as u8;
    for [x, z, r, a] in list {
        let (p, q) = ((x - x0) / k - 0.5, (z - z0) / k - 0.5); let reach = ((r + 14.) / k).ceil(); let span = |c: f64| ((c - reach).floor().max(0.) as usize, ((c + reach + 1.).floor() + 1.).clamp(0., n as f64) as usize); let ((i0, i1), (j0, j1)) = (span(p), span(q));
        for j in j0..j1 { for i in i0..i1 { let e = ((i as f64 - p).hypot(j as f64 - q) * k - r).max(0.); let w = (1. - e / 14.).max(0.); if w <= 0. { continue; } let d = &mut px[(j * n + i) * 4..][..3]; d[0] = byte((d[0] as f64).min(e.max((1. - w * w) * 64.) / 64. * 255.)); if w * a * 255. > d[1] as f64 { d[1] = byte(w * a * 255.); d[2] = 255; /* blue: foam without a reef under it */ } } }
    }
}

impl Saltglass {
    pub async fn load(g: &mut Gfx, p: &mut Pipeline, l: &Loader, track: &Arc<Track>, line: &Arc<Line>) -> Result<Saltglass, String> {
        let t = Paint::new(g, l, &p.q); road_paint(g, l, &p.q); let i = l.tex(g, "sky.jpg", Pic::new(Samp::EDGE.wrap_s_only().aniso(4))); g.pic(SH, "uSkyTex", i); let town = l.tex(g, "city.webp", Pic::new(Samp::EDGE.aniso(p.q.aniso)).srgb());
        let sky = l.json("sky.json").await?; light(g, &sky, [1.03, 0.93, 1.]); mirrors(g, l, &sky, "env.webp", "horizon.png").await?; let base = V3::from(g.u.uSunE.map(|x| x as f64)); let lamps = l.json("light.json").await?; let light = [lamps["sun"].nums(), lamps["sky"].nums()]; if light.iter().any(Vec::is_empty) { return Err("light.json is empty".into()); }
        trackmesh::shared(g, track); g.put(SH, "uCork", &track.corkscrew); g.put(SH, "uLoop", &track.loop_); trackmesh::track_texture(g, track, line, |s| sky_over(&light[1], track, s));
        // where the glass goes through the surface, no sea is drawn: a cylinder a hand wider than the tube, at each end
        let mut hole = (vec![], vec![]); for s in track.sea { let f = track.frame(s); let r = f.hw / PI; let c = f.p.mad(f.u, r); hole.0.extend([c.x, c.y, c.z, r + 0.12]); hole.1.extend([f.t.x, f.t.y, f.t.z]); } g.put(SH, "uHoleP", &hole.0); g.put(SH, "uHoleA", &hole.1);
        let road = trackmesh::build(g, track); let (mut low, mut climb) = (vec![], vec![]);
        for q in &road.pieces { let glass = q.kind == "glass"; let down = glass || { let n = ((q.s[1] - q.s[0]) / 6.).floor() as usize; (0..=n).all(|i| track.frame(q.s[0] + i as f64 * 6.).p.y <= 420.) }; if down { low.push(q.node); } else { climb.push(q.node); } if !glass { p.caster(g, q.node, None, false); } g.style(q.node).layers = layer::MAIN | if down { layer::LOW } else { 0 } | if glass { 0 } else { layer::STATIC | layer::REFLECT } | if q.kind == "shell" { layer::NEARCAST } else { 0 }; }
        let air = Air::new(g); p.planet = Some(air.mesh);
        // the big cloud and the clouds one looks down on
        let clouds = clouds::Clouds::new(g, track); let heaps = cumulus::Cumulus::new(g); p.heaps = Some(heaps.mesh); p.sky = Some(sky::make(g, "sky"));
        // the sea; and the photograph of a coast that is laid under the road where it is highest
        let ocean = ocean::Ocean::new(g); let i = l.tex(g, "orbit.webp", Pic::new(Samp::REPEAT.aniso(p.q.aniso as u8)).late()); g.pic(SH, "tOrbit", i);
        let meta = l.json("cliffs.json").await?; let buf = l.bytes("mesh/cliffs.bin", false).await?; let mut ter = terrain::Terrain::load(g, p, &meta, &buf, &t).await?; let falls = falls::build(g, &meta["falls"]);
        let at = meta["shore"].n::<3>(); let mut shore = l.pixels("shore.webp").await?; let bed = shoals::Bed::read(g, &l.pixels("bed.webp").await?, &shore, at)?; let mut shoals = shoals::Shoals::new(g, p, track, &bed, &t);
        let mut plants = foliage::baked(&meta, &buf).await?; plants.p.append(&mut shoals.scrub.p); plants.q.append(&mut shoals.scrub.q); let veg = l.json("veg.json").await?; let fol = foliage::make(g, p, &plants, &veg, &t, p.q.foliage); g.style(fol).layers = layer::MAIN | layer::LOW | layer::STATIC | if p.q.refl > 0.4 { layer::REFLECT } else { 0 };
        let (city, plan) = (l.json("city.json").await?, l.pixels("city_map.webp").await?); let mut st = structs::Structs::new(g, p, track, &bed, &shoals.palms, &t, (&city, &plan, town)).await;
        // the sea breaks all round the road where it goes in and where it comes out
        for c in track.sea2 {
            let hw = track.frame(c).hw + 1.6; let mut wet = |u: f64, h: f64| { let (mut a, mut b) = (1e9, ZERO); let mut s = c - 26.; while s < c + 26. { let f = track.surface(s, u); let q = f.p.mad(f.u, h); if q.y.abs() < a { a = q.y.abs(); b = q; } s += 0.7; } st.foam.push([b.x, b.z, 2.2, 0.95]); };
            let mut u = -hw; while u <= hw + 0.1 { for h in [0., -4.4] { wet(u, h); } u += hw / 6.; } for e in [-1., 1.] { for h in [-1.5, -3.] { wet(e * hw, h); } }
        }
        let bea = beacons::build(g, track); g.style(bea).layers |= layer::LOW;
        // everything near sea level. From a few hundred metres up it is drawn on its own, first, from the height the road stands for: see pipeline.rs. The sea belongs to it too
        let ground = vec![ter.near, ter.far, fol, st.group, shoals.group, falls.group]; p.low = ground.clone(); p.low.extend([bea, ocean.mesh]); p.low.append(&mut low);
        let mut under = |sea, life, piles: &[[f64; 4]]| undersea::build(g, track, &meta, &t, ter.far, p.q.lite, sea, life, piles); let (sea, pit) = (under(track.sea, &undersea::TUBE, &[]), under(track.sea2, &undersea::PIT, &st.foam));
        // from high up the road one has climbed is drawn far below where it stands, so the usual test of what is in view would cut pieces out of it
        climb.extend(g.at(st.tall).kids.iter().copied());
        // where the open road goes through the surface: the place, which way it runs down, how steeply and how wide it is
        let (mut ramp, mut steep) = (vec![], vec![]); for c in track.sea2 { let s = (0..160).map(|i| c - 40. + i as f64 * 0.5).min_by(|a, b| track.frame(*a).p.y.abs().total_cmp(&track.frame(*b).p.y.abs())).unwrap_or(c); let f = track.frame(s); let l = f.t.x.hypot(f.t.z); let k = if f.t.y < 0. { 1. / l } else { -1. / l }; ramp.extend([f.p.x, f.p.z, f.t.x * k, f.t.z * k]); steep.extend([f.hw + 0.9, f.t.y.abs() / l]); } g.put(SH, "uRamp", &ramp); g.put(SH, "uRampB", &steep);
        let n = shore.0; for list in [&st.foam, &falls.foam] { stamp_foam(&mut shore.2, n as usize, list, at); } let map = g.gpu.texture(TexDesc::new(n, n, Fmt::Rgba8, Samp::EDGE), Some(&shore.2)); g.pic(SH, "tShore", map); g.put(SH, "uShoreR", &[at[0], at[1], 1. / at[2], 1.]);
        p.bounds = [-1450., 1450., -1400., 2560., 0., 235.]; ter.cull(g, None); shoals.cull(g, None); shoals::far_shallows(g, &[ter.near, ter.far, st.land.node], vec![(st.land.node, st.land.mask)]);
        Ok(Saltglass { track: track.clone(), base, air, ocean, clouds, heaps, road, ter, shoals, st, light, ground, climb, sea, pit, gone: false, wide: false })
    }
}
impl World for Saltglass {
    fn cull(&mut self, g: &mut Gfx, cam: Option<&Cam>) { self.ter.cull(g, cam); self.shoals.cull(g, cam); }
    fn clouds(&mut self, g: &mut Gfx, cam: &Cam, mirror: bool, size: (u32, u32), scale: f64, steps: f64) { self.clouds.render(g, cam, mirror, size, scale, steps); }
    fn heaps(&mut self, g: &mut Gfx, _cam: &Cam, size: (u32, u32), q: (f64, f64)) { self.heaps.render(g, size, q); }
    // the ground from above is only photographed when it is about to be seen from there
    fn capture(&mut self, g: &mut Gfx, p: &mut Pipeline) { if self.air.ready || p.far.pos.y <= orbit::AIR - 260. { return; } self.place(g, p, -1e9); self.cull(g, None); let t = g.u.uTime as f64; self.ocean.update(g, t); let root = g.scene; g.update_world(root); self.air.capture(g, p, &mut self.ocean); }
    fn sea(&mut self, g: &mut Gfx, t: f64) { self.ocean.update(g, t); }
    fn has_sea(&self) -> bool { true }
    fn rest(&mut self, g: &mut Gfx, p: &mut Pipeline) { self.air.warm(g, p, (self.ocean.mesh, self.ocean.solid)); self.heaps.warm(g); }
    fn stir(&mut self, g: &mut Gfx, dt: f64, l: &[Glow]) { self.clouds.step(g, dt, l); }
    fn heal(&mut self) { self.clouds.reset(); }
    fn hoops(&self) -> &[f64] { &self.st.hoops }
    fn drive(&mut self, g: &mut Gfx, race: &sim::Race, dt: f64, time: f64) { self.st.wall.update(g, race, dt, time); }
    fn late(&self, g: &Gfx, l: &Loader) -> Late { Box::pin(self.ter.late(l, g.inbox())) }
    fn sight(&self, i: usize, t: f64, cam: &mut Cam, lead: &Vis) -> Option<(f64, Option<f64>)> {
        let tr = &self.track; const NOWHERE: Option<f64> = Some(-1e9);
        Some(match i {
            0 => { cam.pos = v3(-250. - t * 5., 45. + t * 2., 330. - t * 4.); cam.up = UP; cam.look_at(v3(-545., 84., 135.)); cam.fov = 58.; (9., NOWHERE) }
            1 => { CineCam::orbit(cam, lead, 0.55 + t * 0.10, 8.6 - t * 0.15, 1.5 + t * 0.08, 46., 0.8, 0.4); (7., None) }
            2 => { let s = tr.sea[0] + 210. + t * 46.; let f = tr.surface(s, 3.); cam.pos = f.p.mad(f.u, 11.); cam.up = f.u; let q = tr.surface(s + 70., 8.); cam.look_at(q.p.mad(q.u, 9.)); cam.fov = 66.; (8., Some(s)) }
            3 => { let f = tr.surface(tr.loop_[0] - 569. + t * 5., 0.); let q = tr.surface(tr.loop_[0] - 479. + t * 3., 0.); cam.pos = v3(f.p.x - f.r.x * 95., 16. + t, f.p.z - f.r.z * 95.); cam.up = UP; cam.look_at(q.p + UP * 4.); cam.fov = 54.; (8., NOWHERE) }
            4 => { CineCam::orbit(cam, lead, 2.75 - t * 0.05, 11.5, 2.6, 58., 2., 1.); (7., None) }
            _ => return None,
        })
    }
    fn fog(&self, y: f64) -> f64 { if y > 285. { clouds::Clouds::fog(y) } else { 0. } }
    fn here(&self, s: f64) -> Here { let t = &self.track; Here { sun: along(&self.light[0], t, s), sky: sky_over(&self.light[1], t, s), inside: inside(t, s), sand: 0. } }
    fn place(&mut self, g: &mut Gfx, p: &mut Pipeline, s: f64) {
        let (t, y) = (&self.track, p.cam.pos.y);
        for q in &self.road.pieces { let Some(l) = q.lod else { continue }; let Some(geo) = g.at(q.node).geo else { continue }; let b = g.geo_at(geo).sphere; let d = b.c.dist(p.cam.pos) - b.r; g.g(geo).range = l[if d > 2000. { 2 } else if d > 420. { 1 } else { 0 }]; }
        let h = orbit::set_altitude(g, self.base, y); p.space = g.u.uOrb[1] as f64; p.fall = ss(t.sky.over1 - 300., t.sky.over1 + 900., s) * (1. - ss(t.sea2[0] - 10., t.sea2[0] + 130., s)); // there the low sun stands square on the road: the eye is held to it
        let high = g.u.uOrb[2] > 0.5; if high { self.air.update(g, h); } let gone = high && self.air.full; if gone != self.gone { self.gone = gone; for n in &p.low { g.show(*n, !gone); } }
        let wide = y > 1900.; if wide != self.wide { self.wide = wide; for n in &self.climb { g.style(*n).cull = !wide; } }
        let in1 = s > t.sea[0] - 330. && s < t.tube[3] + 60.; let in2 = s > t.sea2[0] - 330. && s < t.sea2[1] + 90. && y < 200.; let deep = y < -40. && [t.sea, t.sea2].iter().any(|[a, b]| s > a + 60. && s < b - 60.); g.u.uDive = (in1 || in2) as u8 as f32;
        // the big cloud has drifted off by the time one comes back down: what lies under the fall is the town and the bay, and nothing stands in front of them
        self.clouds.away = s > t.sky.over0 && s < t.sea2[0] + 60.;
        g.u.uPit = (s > t.sky.over1 && s < t.sea2[1] + 400.) as u8 as f32; g.put(SH, "uSea", if in2 || s > t.sky.a && s < t.sky.b { &t.sea2 } else { &t.sea }); if gone { return; }
        // from below the surface is a mirror: what stands above it shows only as a broken bright line where the mirror ends
        g.show(self.sea, in1); g.show(self.pit, in2); for n in &self.ground { g.show(*n, !deep && (y >= -0.6 || *n == self.ter.near)); }
    }
}
