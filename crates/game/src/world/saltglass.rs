//! Saltglass Strait.
use super::*;
use crate::mods::*;
use crate::orbit::{self, Air};
use crate::pipeline::*;
use sim::{Line, Track};
use std::f64::consts::PI;
use std::sync::Arc;

pub struct Saltglass { track: Arc<Track>, base: V3, air: Air, ocean: ocean::Ocean, clouds: clouds::Clouds, heaps: cumulus::Cumulus, road: trackmesh::TrackMesh, ter: terrain::Terrain, ground: Vec<Node>, gone: bool, wide: bool, climb: Vec<Node>, bea: Option<Node>, sea: Option<Node>, pit: Option<Node> }
/// how far one is inside the tunnel
pub fn inside(t: &Track, s: f64) -> f64 { let [a, b] = t.tunnel; ss(a - 12., a + 46., s) * (1. - ss(b - 46., b + 12., s)) }

impl Saltglass {
    pub async fn load(g: &mut Gfx, p: &mut Pipeline, l: &Loader, track: &Arc<Track>, line: &Arc<Line>) -> Result<Saltglass, String> {
        let t = Paint::new(g, l, &p.q); road_paint(g, l, &p.q); let i = l.tex(g, "sky.jpg", Pic::new(Samp::EDGE.wrap_s_only().aniso(4))); g.pic(SH, "uSkyTex", i);
        let sky = l.json("sky.json").await?; light(g, &sky, [1.03, 0.93, 1.]); mirrors(g, l, &sky, "env.webp", "horizon.png").await?; let base = V3::from(g.u.uSunE.map(|x| x as f64)); let lamps = l.json("light.json").await?;
        let up = lamps["sky"].nums(); let n = up.len(); let vis = |s: f64| { let x = s / track.length * n as f64; let i = x.floor() as usize % n; let t = x - x.floor(); let v = up[i] * (1. - t) + up[(i + 1) % n] * t; (0.25 + 0.85 * v).min(1.) * (1. - 0.93 * inside(track, s)) };
        trackmesh::shared(g, track); g.put(SH, "uCork", &track.corkscrew); g.put(SH, "uLoop", &track.loop_); trackmesh::track_texture(g, track, line, vis);
        // where the glass goes through the surface, no sea is drawn: a cylinder a hand wider than the tube, at each end
        let mut hole = (vec![], vec![]); for s in track.sea { let f = track.frame(s); let r = f.hw / PI; let c = f.p.mad(f.u, r); hole.0.extend([c.x, c.y, c.z, r + 0.12]); hole.1.extend([f.t.x, f.t.y, f.t.z]); } g.put(SH, "uHoleP", &hole.0); g.put(SH, "uHoleA", &hole.1);
        let road = trackmesh::build(g, track);
        // from high up the road one has climbed is drawn far below where it stands, so the usual test of what is in view would cut pieces out of it
        let mut climb = vec![]; for q in &road.pieces { let glass = q.kind == "glass"; let low = glass || { let mut s = q.s[0]; let mut low = true; while s <= q.s[1] { if track.frame(s).p.y > 420. { low = false; break; } s += 6.; } low }; if !low { climb.push(q.node); } if !glass { p.caster(g, q.node, None, false); } g.style(q.node).layers = layer::MAIN | if low { layer::LOW } else { 0 } | if glass { 0 } else { layer::STATIC | layer::REFLECT } | if q.kind == "shell" { layer::NEARCAST } else { 0 }; }
        let air = Air::new(g); p.sky = Some(sky::make(g, "sky")); p.planet = Some(air.mesh); let ocean = ocean::Ocean::new(g); let clouds = clouds::Clouds::new(g, track); let heaps = cumulus::Cumulus::new(g); p.heaps = Some(heaps.mesh); let i = l.tex(g, "orbit.webp", Pic::new(Samp::REPEAT.aniso(p.q.aniso as u8)).late()); g.pic(SH, "tOrbit", i);
        let meta = l.json("cliffs.json").await?; let buf = l.bytes("mesh/cliffs.bin", false).await?; let mut ter = terrain::Terrain::load(g, p, &meta, &buf, &t).await?;
        let falls = falls::build(g, &meta["falls"]);
        let plants = foliage::baked(&meta, &buf).await?; let veg = l.json("veg.json").await?; let fol = foliage::make(g, p, &plants, &veg, &t, p.q.foliage); g.style(fol).layers = layer::MAIN | layer::LOW | layer::STATIC | if p.q.refl > 0.4 { layer::REFLECT } else { 0 };
        p.bounds = [-1450., 1450., -1400., 2560., 0., 235.]; let bea = beacons::build(g, track); g.style(bea).layers |= layer::LOW;
        let ground = vec![ter.near, ter.far, fol, falls.group, bea]; p.low = ground.clone(); p.low.extend([ocean.mesh, road.group]); ter.cull(g, None);
        Ok(Saltglass { track: track.clone(), base, air, ocean, clouds, heaps, road, ter, ground, gone: false, wide: false, climb, bea: Some(bea), sea: None, pit: None })
    }
}
impl World for Saltglass {
    fn cull(&mut self, g: &mut Gfx, cam: Option<&Cam>) { self.ter.cull(g, cam); }
    fn clouds(&mut self, g: &mut Gfx, cam: &Cam, mirror: bool, size: (u32, u32), scale: f64, steps: f64) { self.clouds.render(g, cam, mirror, size, scale, steps); }
    fn heaps(&mut self, g: &mut Gfx, _cam: &Cam, size: (u32, u32), q: (f64, f64)) { self.heaps.render(g, size, q); }
    // the ground from above is only photographed when it is about to be seen from there
    fn capture(&mut self, g: &mut Gfx, p: &mut Pipeline) { if self.air.ready || p.far.pos.y <= orbit::AIR - 260. { return; } self.place(g, p, -1e9); self.cull(g, None); let t = g.u.uTime as f64; self.ocean.update(g, t); let root = g.scene; g.update_world(root); self.air.capture(g, p, &mut self.ocean); }
    fn sea(&mut self, g: &mut Gfx, t: f64) { self.ocean.update(g, t); }
    fn has_sea(&self) -> bool { true }
    fn rest(&mut self, g: &mut Gfx, p: &mut Pipeline) { self.air.warm(g, p, (self.ocean.mesh, self.ocean.solid)); self.heaps.warm(g); }
    fn stir(&mut self, g: &mut Gfx, dt: f64, l: &[clouds::Glow]) { self.clouds.step(g, dt, l); }
    fn fog(&self, y: f64) -> f64 { if y > 285. { clouds::Clouds::fog(y) } else { 0. } }
    fn place(&mut self, g: &mut Gfx, p: &mut Pipeline, s: f64) {
        for q in &self.road.pieces { let Some(l) = q.lod else { continue }; let geo = g.at(q.node).geo.unwrap(); let b = g.geo_at(geo).sphere; let d = b.c.dist(p.cam.pos) - b.r; g.g(geo).range = l[if d > 2000. { 2 } else if d > 420. { 1 } else { 0 }]; }
        let h = orbit::set_altitude(g, self.base, p.cam.pos.y); p.space = g.u.uOrb[1] as f64; if g.u.uOrb[2] > 0.5 { self.air.update(g, h); }
        // the big cloud has drifted off by the time one comes back down: what lies under the fall is the town and the bay, and nothing stands in front of them
        let k = &self.track.sky; self.clouds.away = s > k.over0 && s < self.track.sea2[0] + 60.;
    }
}
