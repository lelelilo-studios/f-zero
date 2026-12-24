//! Where the road runs into the sea and out of it again. The surface closes across the tube like water across a slipway; whatever goes through tears it open.
//! The ocean shader draws the surface and the foam a hit leaves on it (`uHit`); this file throws the water: a crown that stands where each craft went in, and sheets that ride on the player's bow.
use crate::gfx::*;
use m3::*;

const HITS: usize = 8;
/// crowns that can stand at one time
const N: usize = 36;
const NEVER: f64 = -1e4;
const CALM: [f64; HITS * 4] = { let mut a = [0.; HITS * 4]; let mut i = 0; while i < HITS { a[i * 4 + 2] = NEVER; i += 1; } a };

/// n by m squares over 0..1 by 0..1
pub fn grid(n: u32, m: u32) -> (Vec<f32>, Vec<u32>) {
    let (mut p, mut i) = (vec![], vec![]); for y in 0..=m { for x in 0..=n { p.extend([(x as f64 / n as f64) as f32, (y as f64 / m as f64) as f32, 0.]); } }
    for y in 0..m { for x in 0..n { let a = y * (n + 1) + x; i.extend([a, a + 1, a + n + 2, a, a + n + 2, a + n + 1]); } } (p, i)
}
/// nobody has gone through the surface yet: `uHit`, x, z, when, how hard, for the ocean
pub fn calm(g: &mut Gfx) { g.put(SH, "uHit", &CALM); }

pub struct Splash {
    /** the world's clock */ pub t: f64, crown: Node, crowns: Geo, wings: Node, wing_mat: Mat, /** where and when each crown rose; which way, a thin jet or not, how hard */ ip: [f32; N * 4], id: [f32; N * 4], i: usize,
    hits: [f64; HITS * 4], h: usize, /** the sheets: strength, age, travel, half width */ uw: [f64; 4], k0: f64,
}
impl Splash {
    pub fn new(g: &mut Gfx) -> Splash {
        let s = g.scene; let add = |g: &mut Gfx, geo, mat, order, name: &str| { let n = g.mesh(s, geo, mat); let d = g.style(n); d.cull = false; d.order = order; d.name = name.into(); d.rare = true; n };
        // ---- crowns: a wall of water thrown up all round the hole, thinning into fingers and drops as it falls
        let mut ip = [0.; N * 4]; for q in ip.chunks_exact_mut(4) { q[3] = NEVER as f32; } let id = [0.; N * 4]; let (p, i) = grid(56, 9);
        let crowns = g.geo(Shape::new().f("position", 3, &p).index(i).live_inst("iP", 4, &ip).live_inst("iD", 4, &id)); let m = g.mat("crown"); let crown = add(g, crowns, m, 35, "crowns");
        // ---- bow sheets, in the player's own axes: water peeling off to either side for the second after a hit
        let (q, i) = grid(26, 9); let m = (q.len() / 3) as u32; let p: Vec<f32> = [-1., 1.].iter().flat_map(|e| q.chunks_exact(3).flat_map(move |v| [v[0], v[1], *e])).collect(); let idx: Vec<u32> = [0, m].iter().flat_map(|o| i.iter().map(move |k| k + o)).collect();
        let geo = g.geo(Shape::new().f("position", 3, &p).index(idx)); let wing_mat = g.mat("wings"); let uw = [0., 9., 0., 1.4]; g.put(wing_mat, "uW", &uw); let wings = add(g, geo, wing_mat, 37, "wings"); g.show(wings, false);
        calm(g); Splash { t: 0., crown, crowns, wings, wing_mat, ip, id, i: 0, hits: CALM, h: 0, uw, k0: 0. }
    }
    /// a craft goes through the surface at p, heading d; k: how hard. big: a dive into the open sea, whose size it is; else 0
    pub fn hit(&mut self, g: &mut Gfx, t: f64, p: V3, d: V3, k: f64, big: f64) {
        self.h = (self.h + 1) % HITS; self.hits[self.h * 4..][..4].copy_from_slice(&[p.x, p.z, t, if big > 0. { big } else { k.min(1.15) }]); g.put(SH, "uHit", &self.hits); if big > 0. { return; }
        let l = d.x.hypot(d.z); let l = if l > 0. { l } else { 1. };
        for (q, late) in [(k, 0.), (k * 0.62, 0.06)] { self.i = (self.i + 1) % N; let a = self.i * 4; self.ip[a..a + 4].copy_from_slice(&v4(p.x, 0., p.z, t + late).f32()); self.id[a..a + 4].copy_from_slice(&v4(d.x / l, 0., d.z / l, q).f32()); g.rewrite(self.crowns, "iP", self.i as u32, &self.ip[a..a + 4]); g.rewrite(self.crowns, "iD", self.i as u32, &self.id[a..a + 4]); }
    }
    /// sheets off the player's bow, in `lead` seconds
    pub fn bow(&mut self, k: f64, half: f64, lead: f64) { self.uw = [k, -lead, self.uw[2], half]; self.k0 = k; }
    pub fn update(&mut self, g: &mut Gfx, dt: f64, speed: f64) {
        let w = &mut self.uw; w[1] += dt; w[2] += speed * dt; w[0] = if w[1] < 0. { 0. } else { self.k0 * (1. - w[1] / 1.05).max(0.).powf(1.2) }; g.put(self.wing_mat, "uW", &self.uw); g.show(self.wings, self.uw[0] > 0.02);
        let t = self.t; g.show(self.crown, self.ip.iter().skip(3).step_by(4).any(|a| t - (*a as f64) < 3.4));
    }
    pub fn reset(&mut self, g: &mut Gfx) { for q in self.ip.chunks_exact_mut(4) { q[3] = NEVER as f32; } g.rewrite(self.crowns, "iP", 0, &self.ip); self.hits = CALM; calm(g); self.k0 = 0.; self.uw[0] = 0.; }
}
