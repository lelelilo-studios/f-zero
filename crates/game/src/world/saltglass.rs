//! Saltglass Strait.
use super::*;
use crate::mods::*;
use crate::orbit::{self, Air};
use crate::pipeline::*;
use sim::{Line, Track};
use std::f64::consts::PI;

pub struct Saltglass { base: V3, air: Air, road: trackmesh::TrackMesh, ter: terrain::Terrain, ground: Vec<Node>, gone: bool, wide: bool, climb: Vec<Node>, bea: Option<Node>, sea: Option<Node>, pit: Option<Node> }
/// how far one is inside the tunnel
pub fn inside(t: &Track, s: f64) -> f64 { let [a, b] = t.tunnel; ss(a - 12., a + 46., s) * (1. - ss(b - 46., b + 12., s)) }

impl Saltglass {
    pub async fn load(g: &mut Gfx, p: &mut Pipeline, l: &Loader, track: &Rc<Track>, line: &Rc<Line>) -> Result<Saltglass, String> {
        let t = Paint::new(g, l, &p.q); road_paint(g, l, &p.q); let i = l.tex(g, "sky.jpg", Pic::new(Samp::EDGE.wrap_s_only().aniso(4))); g.pic(SH, "uSkyTex", i);
        let sky = l.json("sky.json").await?; light(g, &sky, [1.03, 0.93, 1.]); mirrors(g, l, &sky, "env.webp", "horizon.png").await?; let base = V3::from(g.u.uSunE.map(|x| x as f64)); let lamps = l.json("light.json").await?;
        let up = lamps["sky"].nums(); let n = up.len(); let vis = |s: f64| { let x = s / track.length * n as f64; let i = x.floor() as usize % n; let t = x - x.floor(); let v = up[i] * (1. - t) + up[(i + 1) % n] * t; (0.25 + 0.85 * v).min(1.) * (1. - 0.93 * inside(track, s)) };
        trackmesh::shared(g, track); g.put(SH, "uCork", &track.corkscrew); g.put(SH, "uLoop", &track.loop_); trackmesh::track_texture(g, track, line, vis);
        // where the glass goes through the surface, no sea is drawn: a cylinder a hand wider than the tube, at each end
        let mut hole = (vec![], vec![]); for s in track.sea { let f = track.frame(s); let r = f.hw / PI; let c = f.p.mad(f.u, r); hole.0.extend([c.x, c.y, c.z, r + 0.12]); hole.1.extend([f.t.x, f.t.y, f.t.z]); } g.put(SH, "uHoleP", &hole.0); g.put(SH, "uHoleA", &hole.1);
        let road = trackmesh::build(g, track);
        // from high up the road one has climbed is drawn far below where it stands, so the usual test of what is in view would cut pieces out of it
        let mut climb = vec![]; for q in &road.pieces { let glass = q.kind == "glass"; let low = glass || { let mut s = q.s[0]; let mut low = true; while s <= q.s[1] { if track.frame(s).p.y > 420. { low = false; break; } s += 6.; } low }; if !low { climb.push(q.node); } if !glass { p.caster(g, q.node, None, false); } g.style(q.node).layers = layer::MAIN | if low { layer::LOW } else { 0 } | if glass { 0 } else { layer::STATIC | layer::REFLECT } | if q.kind == "shell" { layer::NEARCAST } else { 0 }; }
        let air = Air::new(g); p.sky = Some(sky::make(g, "sky")); p.planet = Some(air.mesh);
        let meta = l.json("cliffs.json").await?; let buf = l.bytes("mesh/cliffs.bin", false).await?; let mut ter = terrain::Terrain::load(g, p, &meta, &buf, &t).await?;
        let falls = falls::build(g, &meta["falls"]);
        let plants = foliage::baked(&meta, &buf).await?; let veg = l.json("veg.json").await?; let fol = foliage::make(g, p, &plants, &veg, &t, p.q.foliage); g.style(fol).layers = layer::MAIN | layer::LOW | layer::STATIC | if p.q.refl > 0.4 { layer::REFLECT } else { 0 };
        p.bounds = [-1450., 1450., -1400., 2560., 0., 235.]; let bea = beacons::build(g, track); g.style(bea).layers |= layer::LOW;
        let ground = vec![ter.near, ter.far, fol, falls.group, bea]; p.low = ground.clone(); p.low.push(road.group); ter.cull(g, None);
        Ok(Saltglass { base, air, road, ter, ground, gone: false, wide: false, climb, bea: Some(bea), sea: None, pit: None })
    }
}
impl World for Saltglass {
    fn cull(&mut self, g: &mut Gfx, cam: Option<&Cam>) { self.ter.cull(g, cam); }
    fn place(&mut self, g: &mut Gfx, p: &mut Pipeline, s: f64) {
        for q in &self.road.pieces { let Some(l) = q.lod else { continue }; let geo = g.at(q.node).geo.unwrap(); let b = g.geo_at(geo).sphere; let d = b.c.dist(p.cam.pos) - b.r; g.g(geo).range = l[if d > 2000. { 2 } else if d > 420. { 1 } else { 0 }]; }
        let h = orbit::set_altitude(g, self.base, p.cam.pos.y); p.space = g.u.uOrb[1] as f64; if g.u.uOrb[2] > 0.5 { self.air.update(g, h); }
    }
}
