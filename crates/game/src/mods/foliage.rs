//! Scanned trees and shrubs as 16-angle impostors: per-pixel normals, translucency, canopy shadowing.
use super::Paint;
use crate::gfx::*;
use crate::load::inflate_raw;
use crate::pipeline::Pipeline;
use sim::J;
/// metres tall in the world
pub const SIZE: [f64; 8] = [5.6, 4.7, 6.0, 7.0, 3.6, 3.4, 3.7, 4.2];
const TONE: [[f64; 3]; 8] = [[0.86, 0.95, 0.92], [0.84, 0.95, 0.95], [0.78, 0.66, 0.66], [1.15, 1.2, 1.1], [0.86, 1.02, 0.95], [0.82, 1.0, 0.92], [0.80, 0.95, 0.85], [0.88, 1.02, 0.95]];
/// a plant each: x y z scale, and type yaw openness
#[derive(Default, Clone)]
pub struct Plants { pub p: Vec<f32>, pub q: Vec<f32> }
/// the plants baked with the rocks
pub async fn baked(meta: &J, buf: &[u8]) -> Result<Plants, String> {
    let v = &meta["veg"]; let b = inflate_raw(&buf[v["off"].u()..][..v["len"].u()]).await?; let n = v["n"].u(); let (lo, hi) = (v["lo"].n::<4>(), v["hi"].n::<4>()); let mut o = Plants { p: vec![0.; n * 4], q: Vec::with_capacity(n * 3) };
    for a in 0..4 { let mut p = 0i32; let (x, y) = (&b[a * 2 * n..][..n], &b[(a * 2 + 1) * n..][..n]); let k = (hi[a] - lo[a]) / 65535.; for i in 0..n { let z = x[i] as i32 | (y[i] as i32) << 8; p = (p + ((z >> 1) ^ -(z & 1))) & 65535; o.p[i * 4 + a] = (lo[a] + p as f64 * k) as f32; } }
    for i in 0..n { o.q.extend([b[8 * n + i] as f32, (b[9 * n + i] as f64 / 255.) as f32, (b[10 * n + i] as f64 / 255.) as f32]); } Ok(o)
}
/// all of them as one mesh
pub fn make(g: &mut Gfx, p: &Pipeline, o: &Plants, veg: &J, t: &Paint, dens: f64) -> Node {
    let geo = g.geo(Shape::new().f("position", 3, &[-0.5, -0.5, 0., 0.5, -0.5, 0., 0.5, 0.5, 0., -0.5, 0.5, 0.]).index(vec![0, 1, 2, 0, 2, 3]).inst("iP", 4, &o.p).inst("iQ", 3, &o.q)); let s = g.set(); g.pic(s, "tC", t.veg_c); g.pic(s, "tN", t.veg_n); let cell: Vec<f64> = veg.arr().iter().flat_map(|m| m.n::<2>()).collect(); g.put(s, "uCell", &cell); g.put(s, "uSize", &SIZE); g.put(s, "uTone", &TONE.concat()); g.put1(s, "uDens", dens);
    let (m, d) = (g.mat("foliage"), g.mat("foliage_depth")); g.uses(m, s); g.uses(d, s); let scene = g.scene; let n = g.mesh(scene, geo, m); p.caster(g, n, Some(d), true); let q = g.style(n); q.cull = false; q.name = "foliage".into(); q.order = 3; n
}
