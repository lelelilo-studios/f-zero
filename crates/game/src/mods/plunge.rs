//! A craft goes into the open sea out of a kilometre of free fall. What a hit like that throws up is one body of water, so everything here follows one law:
//! fluid leaves the rim of the hole at some moment, fast, is braked hard by the air and then falls. A sheet is all the fluid that left in one direction,
//! oldest at the top, where it has torn into ropes; the drops and the mist are what the ropes turn into. All of it is worked out in the shader from the clock.
use crate::gfx::*;
use m3::*;

pub struct Plunge { set: Set, m: [Node; 3], /** where and when */ up: [f64; 4] }
impl Plunge {
    /// fine 0..1: how much of it there is
    pub fn new(g: &mut Gfx, fine: f64) -> Plunge {
        let set = g.set(); let up = [0., 0., 0., -1e4]; g.put(set, "uP", &up); g.put(set, "uD", &[0., 1., 1., 0.]); g.put(set, "uCV", &[0.; 3]); g.put(set, "uMe", &[0., -1e4, 0.]); let s = g.scene;
        let add = |g: &mut Gfx, shape: Shape, prog: &str, order: i32| { let geo = g.geo(shape); let m = g.mat(prog); g.uses(m, set); let n = g.mesh(s, geo, m); let d = g.style(n); d.cull = false; d.order = order; d.name = "plunge".into(); d.rare = true; d.visible = false; n };
        let (n, m) = (round(110. + 110. * fine) as u32, round(14. + 16. * fine) as u32); let (mut p, mut ix) = (vec![], vec![]); let (q, i) = super::splash::grid(n, m); for l in [1., 0., 2.] { let b = (p.len() / 3) as u32; p.extend(q.chunks_exact(3).flat_map(|v| [v[0], v[1], l])); ix.extend(i.iter().map(|k| k + b)); }
        let sheet = add(g, Shape::new().f("position", 3, &p).index(ix), "plunge_rope", 35);
        let inst = |n: f64| { let a: Vec<f32> = (0..n as usize * 4).map(|_| rnd() as f32).collect(); super::fx::quad().inst("iR", 4, &a) };
        // mist: what the air makes of the ropes
        let mist = add(g, inst(round(56. + 74. * fine)), "plunge_mist", 36);
        // drops: close to the lens each is a little glass ball with the sky upside down in it
        let drops = add(g, inst(round(1300. + 4700. * fine)), "plunge_drop", 38); Plunge { set, m: [sheet, mist, drops], up }
    }
    /// at p, heading d
    pub fn go(&mut self, g: &mut Gfx, t: f64, p: V3, d: V3, size: f64) { let l = d.x.hypot(d.z); let l = if l > 0. { l } else { 1. }; self.up = [p.x, 0., p.z, t]; g.put(self.set, "uP", &self.up); g.put(self.set, "uD", &[d.x / l, d.z / l, size, (t * 7.31) % 10.]); }
    pub fn update(&mut self, g: &mut Gfx, t: f64) { let a = t - self.up[3]; for n in self.m { g.show(n, (0. ..3.8).contains(&a)); } }
    /// how the eye moves, and where the player's craft is: it drives a hole through the water it throws, and one looks along that hole
    pub fn see(&mut self, g: &mut Gfx, cam_vel: V3, me: Option<V3>) { g.put3(self.set, "uCV", cam_vel); if let Some(p) = me { g.put3(self.set, "uMe", p); } }
    pub fn reset(&mut self, g: &mut Gfx) { self.up[3] = -1e4; g.put(self.set, "uP", &self.up); }
}
