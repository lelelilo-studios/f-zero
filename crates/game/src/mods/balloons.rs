//! Hot-air balloons over the mesa: on race days half of Ochra comes to watch from up there. Patched and striped cloth, a flame that lights the envelope from inside now and then, and a slow drift that shows how still the high air is above all that speed.
use crate::gfx::*;
use m3::*;

/// x, y, z, height in metres, pattern, colour, colour, colour. None within seventy metres of the road
const AT: [[f64; 8]; 16] = [
    [-1010., 655., -120., 30., 0., 0., 3., 5.], [-1290., 760., -420., 34., 3., 2., 5., 1.], [-1160., 610., 210., 28., 1., 1., 3., 0.], [-1560., 700., -60., 36., 2., 5., 2., 3.], [-1480., 880., -760., 30., 4., 4., 5., 3.],
    [-420., 640., 190., 30., 3., 0., 1., 7.], [-60., 760., 330., 34., 0., 7., 3., 5.], [210., 628., 236., 27., 1., 2., 3., 5.], [620., 700., 250., 32., 4., 1., 0., 3.],
    [-120., 690., -560., 33., 2., 0., 3., 1.], [420., 780., -820., 30., 0., 2., 3., 6.], [880., 652., -520., 30., 3., 5., 7., 0.], [1330., 720., 90., 33., 1., 4., 5., 3.], [1120., 840., -560., 28., 2., 6., 3., 4.], [-620., 860., -620., 36., 3., 1., 5., 2.], [-1840., 640., -620., 32., 0., 5., 3., 1.],
];
#[derive(Default)]
struct Form { p: Vec<f64>, n: Vec<f64>, t: Vec<f64>, i: Vec<u32> }
impl Form {
    /// basket, burner and the lines that carry them; w says which: 2 wicker, 3 steel, 4 rope
    fn block(&mut self, c: [f64; 3], h: [f64; 3], w: f64) {
        for [d, s, t] in [[0, 1, 2], [1, 2, 0], [2, 0, 1]] { for e in [-1., 1.] {
            let k = (self.p.len() / 3) as u32; let mut nn = [0.; 3]; nn[d] = e; for (f, g) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] { let mut q = c; q[d] += e * h[d]; q[s] += f * h[s]; q[t] += g * h[t]; self.p.extend(q); self.n.extend(nn); self.t.extend([f * 0.5 + 0.5, w + (g * 0.5 + 0.5) * 0.9]); }
            self.i.extend(if e > 0. { [k, k + 1, k + 2, k, k + 2, k + 3] } else { [k, k + 2, k + 1, k, k + 3, k + 2] });
        } }
    }
}
fn shape(gores: u32, rows: u32) -> Form {
    let mut o = Form::default(); let gf = gores as f64;
    // from the mouth up: a cone that swells into a dome, as cloth does that hangs from its own lift
    let r = |q: f64| if q < 0.46 { 0.062 + 0.333 * (q / 0.46 * 1.5708).sin().powf(1.12) } else { 0.395 * (1. - ((q - 0.46) / 0.54).powf(2.25)).max(0.).sqrt() };
    let at = |g: f64, q: f64| { let w = g * PI * 2.; let e = 1. + 0.045 * (g * gf * PI).cos().abs().powf(0.7) * ((q * 1.15).min(1.) * 3.1416).sin() - 0.012; v3(w.cos() * r(q) * e, q, w.sin() * r(q) * e) }; let m = gores * 4;
    for j in 0..=rows {
        let q = 1. - (1. - j as f64 / rows as f64).powf(1.25);
        for i in 0..=m { let g = i as f64 / m as f64; let p = at(g, q); let e = 1e-3; let a = at(g + e, q) - p; let top = (q + e).min(0.9995); let b = at(g, top) - at(g, top - e); let mut n = b.cross(a).norm(); if j == rows { n = UP; } o.p.extend([p.x, p.y, p.z]); o.n.extend([n.x, n.y, n.z]); o.t.extend([g, q]); }
    }
    for j in 0..rows { for i in 0..m { let k = j * (m + 1) + i; o.i.extend([k, k + m + 1, k + 1, k + 1, k + m + 1, k + m + 2]); } }
    o.block([0., -0.215, 0.], [0.046, 0.024, 0.034], 2.); o.block([0., -0.100, 0.], [0.012; 3], 3.); for (x, z) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] { o.block([x * 0.040, -0.148, z * 0.029], [0.0016, 0.046, 0.0016], 4.); }
    for i in 0..8 {
        let (s, c) = (i as f64 / 8. * 6.2832).sin_cos(); let k = (o.p.len() / 3) as u32; let (x0, z0, x1, z1, tx, tz) = (c * 0.061, s * 0.061, c * 0.034, s * 0.026, -s * 0.0013, c * 0.0013);
        for [x, y, z, e] in [[x0, 0.002, z0, 1.], [x0, 0.002, z0, -1.], [x1, -0.104, z1, -1.], [x1, -0.104, z1, 1.]] { o.p.extend([x + tx * e, y, z + tz * e]); o.n.extend([c, 0., s]); o.t.extend([0., 4.5]); } o.i.extend([k, k + 1, k + 2, k, k + 2, k + 3]);
    }
    o
}
pub struct Balloons { pub mesh: Node, geo: Geo, m: Vec<f32> }
impl Balloons {
    pub fn new(g: &mut Gfx) -> Balloons {
        let f = shape(20, 26); let v = |l: &[f64]| l.iter().map(|x| *x as f32).collect::<Vec<f32>>(); let a: Vec<f32> = AT.iter().flat_map(|q| [q[4], q[5], q[6], q[7]].map(|x| x as f32)).collect(); let b: Vec<f32> = AT.iter().enumerate().flat_map(|(i, q)| [(i as f64 * 1.37 % 1.) as f32, q[3] as f32]).collect(); let m = places(0.);
        let geo = g.geo(Shape::new().f("position", 3, &v(&f.p)).f("normal", 3, &v(&f.n)).f("uv", 2, &v(&f.t)).index(f.i).inst("iA", 4, &a).inst("iB", 2, &b).live_inst("instanceMatrix", 16, &m)); let mat = g.mat("balloon USE_INSTANCING"); let s = g.scene; let mesh = g.mesh(s, geo, mat); let d = g.style(mesh); d.cull = false; d.name = "balloons".into(); Balloons { mesh, geo, m }
    }
    /// before every picture: they drift and turn a little
    pub fn update(&mut self, g: &mut Gfx, t: f64) { self.m.clear(); fill(&mut self.m, t); g.rewrite(self.geo, "instanceMatrix", 0, &self.m); }
}
fn places(t: f64) -> Vec<f32> { let mut o = Vec::with_capacity(AT.len() * 16); fill(&mut o, t); o }
fn fill(o: &mut Vec<f32>, t: f64) {
    for (i, q) in AT.iter().enumerate() {
        let f = i as f64 * 2.1; let p = v3(q[0] + 9. * (t * 0.043 + f).sin(), q[1] + 5. * (t * 0.061 + f * 1.7).sin(), q[2] + 9. * (t * 0.037 + f).cos());
        let e = Q::euler(0.022 * (t * 0.31 + f).sin(), f + t * 0.012 * if i % 2 == 1 { 1. } else { -1. }, 0.022 * (t * 0.27 + f).cos()); o.extend(M4::compose(p, e, V3::all(q[3])).f32());
    }
}
