//! The land of Redwake Rift. Its shape, and the light that reaches every point of it by way of other rock, were worked out beforehand (tools/build_ochra.py) and lie in the vertices.
//! What is painted here is the stone itself: beds whose colour goes by height, finer and finer leaves within them, joints, varnish, dust, and wind-blown sand (shaders/rift.glsl).
use crate::gfx::*;
use crate::gpu::*;
use crate::load::*;
use crate::pipeline::Pipeline;
use m3::*;
use sim::mesh::Mesh;
use sim::J;
use std::cell::RefCell;
use std::rc::Rc;

/// the middle of the Well, and how high the water stands in it
pub const WELL: [f64; 2] = [2580.3, -2711.7];
const POOL: f64 = 50.8;
/// from here on a tile is drawn with its second mesh, and with its third
const NEAR: f64 = 300.;
const FAR: f64 = 1050.;

/// the scans that Ochra's rock and everything standing on it are painted with: tBeds, tCliff, tSmooth, tSand
pub fn paint(g: &mut Gfx, l: &Loader, aniso: u8) -> Set {
    let rep = Samp::REPEAT.aniso(aniso.min(6)); let s = g.set(); for (n, u) in [("tCliff", "cliff"), ("tSmooth", "smooth"), ("tSand", "sand")] { let t = l.tex(g, &format!("ochra/tex/{u}.jpg"), Pic::new(rep)); g.pic(s, n, t); }
    let t = l.tex(g, "ochra/tex/beds.png", Pic::new(Samp::EDGE).srgb()); g.pic(s, "tBeds", t); s
}
/// the last open water on Ochra: a pool on the floor of the Well, still enough to hold the whole round of sky above it
pub fn pool(g: &mut Gfx) -> Node {
    const N: u32 = 96; let mut p = vec![WELL[0] as f32, POOL as f32, WELL[1] as f32]; for i in 0..=N { let (s, c) = (i as f64 / N as f64 * PI * 2.).sin_cos(); p.extend(v3(WELL[0] + 168. * c, POOL, WELL[1] - 168. * s).f32()); }
    let geo = g.geo(Shape::new().f("position", 3, &p).index((1..=N).flat_map(|i| [i, i + 1, 0]).collect())); let m = g.mat("pool"); let s = g.scene; let n = g.mesh(s, geo, m); let d = g.style(n); d.order = 28; d.name = "pool".into(); n
}

/// one mesh of a tile: its corner and size, since it is stored in a unit box, and the shape once it is here
struct Lod { lo: V3, size: V3, geo: Option<Geo> }
struct Tile { node: Node, lods: [Lod; 3], at: usize, /** stretches the distances: a tile four times as wide is as coarse four times as far off */ k: f64, lo: V3, hi: V3 }
impl Tile {
    fn dist(&self, p: V3) -> f64 { (self.lo - p).max(p - self.hi).max(ZERO).len() }
    fn put(&mut self, g: &mut Gfx, i: usize) { let i = if self.lods[i].geo.is_none() { 1 } else { i }; if self.at != i { self.at = i; let l = &self.lods[i]; let (p, s) = (l.lo, l.size); g.style(self.node).geo = l.geo; let d = g.n(self.node); d.pos = p; d.scale = s; } }
}
pub struct Land { pub group: Node, pub mat: Mat, tiles: Rc<RefCell<Vec<Tile>>>, /** fine meshes that are still to come: which tile's, and where in the pack */ wait: Rc<RefCell<Vec<(usize, J)>>> }
/// the box a tile is stored in is squeezed, its normals are not; their fourth number says how much sand lies there
fn geo(g: &mut Gfx, m: Mesh) -> Geo { g.geo(shape_as(m, "normal+aSand")) }

impl Land {
    /// tiles with three meshes each. land.bin has what the title needs, `late` brings the fine meshes of the rest of the lap. `paint`: from `paint()`; uTop is added to it
    pub async fn load(g: &mut Gfx, p: &Pipeline, meta: &J, buf: &[u8], paint: Set) -> Result<Land, String> {
        let mat = g.mat("rift"); g.uses(mat, paint); g.put1(paint, "uTop", meta["top"].f()); let s = g.scene; let group = g.node(s); g.style(group).name = "land".into(); let (mut tiles, mut wait) = (vec![], vec![]);
        for (i, t) in meta["tiles"].arr().iter().enumerate() {
            let mut lods = vec![]; for (k, m) in t["m"].arr().iter().enumerate() { let (lo, hi): (V3, V3) = (m["lo"].n::<3>().into(), m["hi"].n::<3>().into()); let geo = if k == 0 && m.opt("late").is_some_and(|x| x.b()) { wait.push((i, m.clone())); None } else { let d = mesh(m, buf).await?; Some(geo(g, d)) }; lods.push(Lod { lo, size: hi - lo, geo }); }
            let lods: [Lod; 3] = lods.try_into().map_err(|_| "a tile without its three meshes")?; let node = g.mesh(group, lods[1].geo.ok_or("a tile without its middle mesh")?, mat); let d = g.n(node); d.pos = lods[1].lo; d.scale = lods[1].size; d.name = "land".into(); d.layers = layer::MAIN | layer::STATIC; p.caster(g, node, None, false);
            tiles.push(Tile { node, at: 1, k: (t["size"].f() / 256.).max(1.), lo: lods[0].lo, hi: lods[0].lo + lods[0].size, lods });
        }
        Ok(Land { group, mat, tiles: Rc::new(RefCell::new(tiles)), wait: Rc::new(RefCell::new(wait)) })
    }
    /// every tile as fine as the eye at `p` needs it; k stretches the distances. The step back to the finer mesh comes later than the step away from it, so nothing flips to and fro
    pub fn pick(&self, g: &mut Gfx, p: V3, k: f64) { for t in self.tiles.borrow_mut().iter_mut() { let d = t.dist(p) / k / t.k; let i = if d < NEAR * if t.at == 0 { 1.12 } else { 1. } { 0 } else if d < FAR * if t.at <= 1 { 1.1 } else { 1. } { 1 } else { 2 }; t.put(g, i); } }
    /// the fine meshes that came after the title, one between two frames
    pub fn late(&self, l: &Loader, inbox: Inbox) -> impl Future<Output = Result<(), String>> + use<> {
        let (l, tiles, wait) = (l.clone(), self.tiles.clone(), self.wait.clone()); async move { let buf = l.bytes("ochra/mesh/land-near.bin", true).await?; let list = std::mem::take(&mut *wait.borrow_mut()); for (i, m) in list { let d = mesh(&m, &buf).await?; let t = tiles.clone(); inbox.put(move |g| { let q = geo(g, d); t.borrow_mut()[i].lods[0].geo = Some(q); }); breath().await; } Ok(()) }
    }
}
