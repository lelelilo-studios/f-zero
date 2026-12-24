//! What people have built on Ochra, and what was there before them: legs and brackets under the road, the old water main, sails, mirrors and their tower, stranded ships, and the bones of Leviathan.
//! Where each thing stands was found on the land beforehand (tools/build_ochra.py dress); here it is given its shape.
use super::kit::{Beam, Col, Kit, SMOOTH, Sweep, UV};
use crate::gfx::*;
use crate::gpu::*;
use crate::js::*;
use crate::load::*;
use crate::pipeline::Pipeline;
use m3::*;
use sim::mesh::{Mesh, Normals};
use sim::{Frame, J, Track};
use wasm_bindgen::JsCast;

/// what a surface is made of, the first number of its colour
mod r { pub const CONC: u8 = 0; pub const STEEL: u8 = 1; pub const WHITE: u8 = 2; pub const PIPE: u8 = 3; pub const BONE: u8 = 4; pub const LAMP: u8 = 5; pub const SAIL: u8 = 6; pub const SIGN: u8 = 7; pub const DARK: u8 = 8; pub const HULL: u8 = 9; pub const CHEV: u8 = 10; pub const GLOW: u8 = 11; pub const TOWER: u8 = 12; pub const START: u8 = 13; }
/// the colours of the lamps
const WARM: f64 = 0.;
const LEFT: f64 = 1.;
const RIGHT: f64 = 2.;
const RED: f64 = 3.;
const AMBER: f64 = 5.;
pub const NAMES: [&str; 8] = ["REDWAKE RIFT", "THE THROAT", "LEVIATHAN", "REDWALL", "OLD MAIN", "THE WELL", "GRAND TERRACE", "THE LEAP"];
/// once round, as the shapes were drawn with it
const RD: f64 = 6.2832;

fn col(m: u8) -> Col { super::kit::mat(m) }
fn shade(m: u8, idx: f64, ao: f64) -> Col { super::kit::col(m, idx, ao, 0.) }
fn lamp(c: f64, p: f64) -> Col { super::kit::col(r::LAMP, c, 1., p) }
fn rope(p: f64) -> Col { super::kit::col(r::DARK, 0., 1., p) }
/// the same place at another height
fn y(p: V3, y: f64) -> V3 { v3(p.x, y, p.z) }
fn level(p: V3) -> V3 { v3(p.x, 0., p.z).norm() }
const PLAIN: Beam = Beam { up: UP, ch: 0.12, s1: 1. };
fn ch(ch: f64) -> Beam { Beam { ch, ..PLAIN } }
fn up(up: V3) -> Beam { Beam { up, ..PLAIN } }
fn s1(s1: f64) -> Beam { Beam { s1, ..PLAIN } }
const FLAT: Sweep = Sweep { closed: true, cap: true, smooth: false };
/// the i-th point in a list of numbers whose first is something else
fn pt(q: &[f64], i: usize) -> V3 { v3(q[1 + i * 3], q[2 + i * 3], q[3 + i * 3]) }
fn oct(c: V3, x: V3, z: V3, a: f64, b: f64) -> Vec<V3> { (0..8).map(|j| { let (s, k) = ((j as f64 + 0.5) / 8. * RD).sin_cos(); c.mad(x, k * a).mad(z, s * b) }).collect() }
fn bez(a: V3, b: V3, c: V3, d: V3, t: f64) -> V3 { let u = 1. - t; (a * (u * u * u)).mad(b, 3. * u * u * t).mad(c, 3. * u * t * t).mad(d, t * t * t) }
fn road(t: &Track, s: f64) -> Frame { t.surface(t.wrap(s), 0.) }
/// beside, above and ahead of a place on the road
trait At { fn at(&self, a: f64, h: f64) -> V3; fn at3(&self, a: f64, h: f64, l: f64) -> V3; }
impl At for Frame { fn at(&self, a: f64, h: f64) -> V3 { self.p.mad(self.r, a).mad(self.u, h) } fn at3(&self, a: f64, h: f64, l: f64) -> V3 { self.at(a, h).mad(self.t, l) } }
impl Kit {
    /// faces for a grid of points that were just made, row by row from vertex b on
    fn weave(&mut self, b: u32, rows: u32, cols: u32) { for i in 0..rows { for j in 0..cols { let a = b + i * (cols + 1) + j; self.i.extend([a, a + 1, a + cols + 2, a, a + cols + 2, a + cols + 1]); } } }
    /// a sheet given by a function of (0..1, 0..1); flut: how much it gives to the wind
    fn sheet(&mut self, f: impl Fn(f64, f64) -> V3, nu: u32, nv: u32, c: Col, flut: impl Fn(f64, f64) -> f64) {
        let b = self.count; let e = 1e-3; for j in 0..=nv { for i in 0..=nu { let (a, q) = (i as f64 / nu as f64, j as f64 / nv as f64); let p = f(a, q); let n = (f(a + e, q) - p).cross(f(a, q + e) - p).norm(); self.vert(p, n, a, q, [c[0], c[1], c[2], flut(a, q)]); } } self.weave(b, nv, nu);
    }
    /// a block with the edges most things here have
    fn bit(&mut self, c: V3, x: V3, y: V3, z: V3, col: Col) { self.block(c, x, y, z, col, 0.06); }
}
/// so many things to a mesh: the kit the n-th goes into
fn share(kits: &mut Vec<Kit>, n: usize, each: usize) -> &mut Kit { if n % each == 0 { kits.push(Kit::new()); } kits.last_mut().unwrap() }

/// a mesh out of a pack at its real size
fn cast(m: &J, d: &Mesh) -> Shape {
    let (lo, hi) = (m["lo"].n::<3>(), m["hi"].n::<3>()); let p: Vec<f32> = d.pos.chunks_exact(4).flat_map(|p| [0, 1, 2].map(|k| (lo[k] + p[k] as f64 / 65535. * (hi[k] - lo[k])) as f32)).collect(); let s = Shape::new().f("position", 3, &p).index(d.idx.clone());
    match &d.nor { Normals::I8(n) => s.raw("normal", 4, Kind::I8N, &n.iter().map(|x| *x as u8).collect::<Vec<u8>>()), Normals::I16(n) => s.raw("normal", 4, Kind::I16N, &n.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>()) }
}
/// a shape at many places, with what else each of them has of its own; left out when none is in view
fn many(g: &mut Gfx, parent: Node, form: Shape, at: &[M4], more: Shape, m: Mat) -> Node { let v: Vec<f32> = at.iter().flat_map(|m| m.f32()).collect(); let q = g.geo(form); let b = g.geo_at(q).sphere.many(at); let q = g.geo_with(q, more.inst("instanceMatrix", 16, &v).sphere(b.c, b.r)); g.mesh(parent, q, m) }

/// the names on the gates, one under the other. The font has to be there already: `letters`
fn signs(g: &mut Gfx) -> Tex {
    let c = canvas(1024, 1024); let x = call1(&c, "getContext", &"2d".into()); set(&x, "fillStyle", &"#000".into()); let _ = js_sys::Reflect::apply(&get(&x, "fillRect").unchecked_into::<js_sys::Function>(), &x, &ja![0, 0, 1024, 1024]); set(&x, "textBaseline", &"middle".into()); set(&x, "fillStyle", &"#fff".into());
    for (i, n) in NAMES.iter().enumerate() { let mut z = 104; set(&x, "letterSpacing", &"12px".into()); loop { set(&x, "font", &format!("700 {z}px \"Saira X\"").into()); z -= 2; if num(&call1(&x, "measureText", &(*n).into()), "width") <= 960. { break; } } set(&x, "textAlign", &"center".into()); call3(&x, "fillText", &(*n).into(), &512.into(), &(i as u32 * 128 + 68).into()); }
    let t = g.gpu.later(TexDesc::new(1, 1, Fmt::Rgba8, Samp::EDGE.aniso(8)).mips()); g.gpu.picture(t, &c, 0); t
}
/// wait for the font of the signs; without it they are written in another
pub async fn letters() { let f = get(&get(&web_sys::window().unwrap(), "document"), "fonts"); if f.is_truthy() { let _ = wait(call1(&f, "load", &"700 90px \"Saira X\"".into())).await; } }

/// a thing with a fine and a coarse form, and from how far off the coarse one will do
struct Two { near: Node, far: Node, c: V3, d: f64 }
pub struct Works { pub group: Node, two: Vec<Two>, /** where the mirrors throw the sun */ pub hot: V3 }

impl Works {
    /// paint: `rift::paint`. pr: props.json, bones: the pack of Leviathan's. The start lamps are uLights in the shared set: how many are lit, and whether they are green
    pub async fn load(g: &mut Gfx, p: &Pipeline, t: &Track, pr: &J, bones: &[u8], paint: Set) -> Result<Works, String> {
        let scene = g.scene; let group = g.node(scene); g.style(group).name = "works".into(); g.put(SH, "uLights", &[0., 0.]); let own = g.set(); let s = signs(g); g.pic(own, "tSign", s); g.put(own, "uWreck", &pr["hulls"][0].n::<3>());
        let mats = ["works", "works USE_INSTANCING"].map(|n| { let m = g.mat(n); g.uses(m, own); g.uses(m, paint); m }); let mut rng = Mulberry::new(17); let mut kits = vec![]; under(&mut kits, t, pr); pipe(&mut kits, t, pr); gates(&mut kits, t); sails(&mut kits, pr, &mut rng); beat(&mut kits, t); lamps(&mut kits, t, pr); intake(&mut kits, t, pr, &mut rng); ships(&mut kits, pr, &mut rng); ribs(&mut kits, t, pr, &mut rng);
        let add = |g: &mut Gfx, n: Node, name: &str, inst: bool| { let d = g.style(n); d.layers = layer::MAIN | layer::STATIC; d.name = name.into(); p.caster(g, n, None, inst); }; let mut two = vec![];
        {   // the backbone and the skull are casts of a sculpted shape, each in two forms
            let mut form = vec![]; for m in pr["bones"].arr() { let d = mesh(m, bones).await?; let c: Vec<u8> = d.col.chunks_exact(4).flat_map(|c| [r::BONE, 0, (40. + c[0] as f64 * 0.84) as u8, 0]).collect(); let n = d.pos.len() / 4; form.push(cast(m, &d).raw("color", 4, Kind::U8N, &c).f("uv", 2, &vec![0.; n * 2])); }
            let [k0, k1, b0, b1]: [Shape; 4] = form.try_into().map_err(|_| "four bones are wanted")?; let at = spine(t, &mut rng);
            let [near, far] = [b0, b1].map(|s| { let n = many(g, group, s, &at, Shape::new(), mats[1]); add(g, n, "spine", true); n }); let b = g.geo_at(g.at(near).geo.unwrap()).sphere; two.push(Two { near, far, c: b.c, d: 340. + b.r });
            let f = road(t, 5492.); let m = M4::basis(f.r * 1.12, f.u, f.t).pos(f.at(0., -1.2)); let [near, far] = [k0, k1].map(|s| { let q = g.geo(s); let n = g.mesh(group, q, mats[0]); g.n(n).local = Some(m); add(g, n, "skull", false); n }); two.push(Two { near, far, c: f.at3(0., 20., 30.), d: 420. }); for q in &two { g.show(q.near, false); }
        }
        for k in kits { if k.count > 0 { let n = k.mesh(g, group, mats[0], ""); add(g, n, "works", false); } }
        let hot = mirrors(g, group, &pr["helio"], &add); { let mut k = Kit::new(); tower(&mut k, pr["helio"]["tower"].n::<3>().into()); let n = k.mesh(g, group, mats[0], ""); add(g, n, "tower", false); } Ok(Works { group, two, hot })
    }
    pub fn update(&self, g: &mut Gfx, eye: V3) { for l in &self.two { let n = eye.dist(l.c) < l.d; g.show(l.near, n); g.show(l.far, !n); } }
}

/// what carries the road: legs, and brackets where it goes round the Well
fn under(kits: &mut Vec<Kit>, t: &Track, pr: &J) {
    // twin tapered shafts, a saddle under the girder, a plinth where they meet the ground
    for (n, q) in pr["legs"].arr().iter().enumerate() {
        let k = share(kits, n, 16); let q = q.nums(); let f = road(t, q[0]); let x = level(f.r); let z = x.cross(UP); let c = shade(r::CONC, 0., 0.95); k.beam(f.at(-f.hw * 0.62, -3.4), f.at(f.hw * 0.62, -3.4), 3.2, 1.9, c, Beam { ch: 0.2, ..up(f.u) });
        for i in [0, 2] { let (a, b) = (pt(&q, i), pt(&q, i + 1)); let h = a.y - b.y; let w = 1.05 + h * 0.012; k.sweep(&[0., 0.12, 0.5, 1.].map(|e: f64| { let g = if e == 0. { 1.35 } else { 1. + 0.45 * e * e }; oct(y(a.lerp(b, e), a.y + 0.9 - (h + 1.4) * e), x, z, w * g * 0.85, w * g * 1.25) }), c, FLAT); if h > 5. { k.sweep(&[oct(y(b, b.y + 1.5), x, z, w * 2.1, w * 2.4), oct(y(b, b.y - 2.), x, z, w * 2.5, w * 2.9)], c, FLAT); } }
        let [a, b, a2, b2] = [0, 1, 2, 3].map(|i| pt(&q, i)); let h = (a.y - b.y).min(a2.y - b2.y); let mut e = 26.; while e < h - 8. { let l = a.y - e; k.beam(y(a.lerp(b, e / (a.y - b.y)), l), y(a2.lerp(b2, e / (a2.y - b2.y)), l), 1.6, 2.4, c, ch(0.2)); e += 30.; }
    }
    // the sinkhole's wall carries the road round it: struts below, ties behind
    for (n, q) in pr["brackets"].arr().iter().enumerate() {
        let k = share(kits, n, 14); let q = q.nums(); let [a, b, c, d] = [0, 1, 2, 3].map(|i| pt(&q, i)); let f = road(t, q[0]); let s = shade(r::STEEL, 0., 0.9); k.beam(a, b, 1.5, 2.3, s, Beam { ch: 0.1, ..s1(1.25) }); k.beam(c, d, 0.8, 1.1, s, PLAIN); k.beam(f.at(-f.hw * 0.6, -3.3), f.at(f.hw * 0.6, -3.3), 1.7, 1.5, s, up(f.u)); k.beam(a.lerp(b, 0.5), c.lerp(d, 0.62), 0.6, 0.7, s, PLAIN);
        for (from, e, w) in [(a, b, 5.2), (c, d, 3.2)] { let n = level(e - from); k.beam(e.mad(n, -2.4), e.mad(n, 1.5), w, w * 0.8, shade(r::CONC, 0., 0.8), PLAIN); }
    }
}
/// the old main hangs in rings now, held off by the same field that holds the craft: nothing touches the skin they fly on
fn pipe(kits: &mut Vec<Kit>, t: &Track, pr: &J) {
    let [t0, t1, t2, t3] = t.tube; let (s, dark) = (shade(r::STEEL, 0., 0.95), shade(r::DARK, 0., 0.9)); const RR: f64 = 25.5;
    for (n, q) in pr["trestles"].arr().iter().enumerate() {
        let k = share(kits, n, 3); let q = q.nums(); let c = road(t, q[0]); let (c, x) = (c.at(0., -16.), level(c.r)); let zt = x.cross(UP); let whole = q[0] > t1 - 60. && q[0] < t2 + 60.; // where the road is still opening out, the ring is a cradle and stays under it
        let ang = |a: f64| (x * a.cos()).mad(UP, a.sin()); let sec = |a: f64| -> Vec<V3> { let e = ang(a); let o = c.mad(e, RR); [[-1., -1.5], [1., -1.5], [1.35, -1.1], [1.35, 1.1], [1., 1.5], [-1., 1.5], [-1.35, 1.1], [-1.35, -1.1]].iter().map(|[i, j]| o.mad(e, *i).mad(zt, *j)).collect() };
        let rings: Vec<Vec<V3>> = if whole { (0..49).map(|i| sec(i as f64 / 48. * RD)).collect() } else { (0..25).map(|i| sec(3.1416 + 0.16 + i as f64 / 24. * 2.8216)).collect() }; k.sweep(&rings, s, Sweep { cap: !whole, ..FLAT });
        for i in 0..12 { let a = (i as f64 + 0.5) / 12. * RD; let e = ang(a); let tn = e.cross(zt); let o = c.mad(e, RR - 1.9); if !whole && a.sin() > -0.2 { continue; } k.block(o, tn * 4.6, e * 1.5, zt * 4.4, shade(r::WHITE, 1., 0.95), 0.12); k.bit(o.mad(e, -0.80), tn * 3.9, e * 0.12, zt * 0.5, lamp(if a.cos() < 0. { LEFT } else { RIGHT }, 0.30)); k.bit(c.mad(e, RR + 1.7), tn * 1.4, e * 1.2, zt * 2.2, dark); }
        let legs: Vec<(V3, V3)> = [[-1., -1.], [-1., 1.], [1., -1.], [1., 1.]].iter().enumerate().map(|(i, [a, b])| (c.mad(x, a * RR * 0.80).mad(UP, -RR * 0.62).mad(zt, b * 1.4), pt(&q, i))).collect(); for (a, b) in &legs { k.beam(*a, *b, 1.9, 1.9, s, Beam { ch: 0.1, ..s1(1.35) }); k.sweep(&[oct(y(*b, b.y + 3.), x, zt, 3., 3.), oct(y(*b, b.y - 6.), x, zt, 4., 4.)], shade(r::CONC, 0., 0.9), FLAT); }
        let hh = legs.iter().map(|(a, b)| a.y - b.y).fold(f64::MIN, f64::max); let at = |i: usize, l: f64| { let (a, b) = legs[i]; let e = (a.y - l) / (a.y - b.y); (e <= 1.).then(|| a.lerp(b, e)) }; let top = legs[0].0.y; let (mut y0, mut st) = (top - 13., 17f64);
        while y0 > top - hh { for (i, j) in [(0, 1), (2, 3), (0, 2), (1, 3)] { let (a, b, a2, b2) = (at(i, y0), at(j, y0), at(i, y0 - st), at(j, y0 - st)); for (p, q, w) in [(a, b, 0.9), (a, b2, 0.45), (b, a2, 0.45)] { if let (Some(p), Some(q)) = (p, q) { k.beam(p, q, w, w, s, PLAIN); } } } y0 -= st; st = (st + 1.5).min(28.); }
    }
    // and at both ends it goes on into the ground, as it always did, where the road leaves it
    for [s0, s1] in [[t0 - 70., t1 + 3.], [t2 - 3., t3 + 90.]] {
        let mut k = Kit::new(); let n = ((s1 - s0) / 9.).ceil() as u32; const M: u32 = 40; for i in 0..=n { let s = s0 + (s1 - s0) * i as f64 / n as f64; let f = road(t, s); let c = f.at(0., -16.); for j in 0..=M { let a = j as f64 / M as f64 * RD; let e = (f.u * a.cos()).mad(f.r, a.sin()); k.vert(c.mad(e, 15.55), e, s, a / RD * 8., shade(r::PIPE, 0., 0.8)); } } k.weave(0, n, M); kits.push(k);
    }
}
/// two leaning blades of weathered plate, a dark beam between them with the name of what comes next
fn gate(k: &mut Kit, t: &Track, s: f64, id: usize, h: f64, w: f64) {
    let f = road(t, s); let e0 = f.hw + 3.2; let dark = col(r::DARK);
    for e in [-1., 1.] { let sec = |h: f64, u: f64, a: f64, b: f64| -> Vec<V3> { [[-a, -b], [a, -b * 0.4], [a, b * 0.4], [-a, b]].iter().map(|[i, j]| f.at3(e * (u + i), h, *j)).collect() }; k.sweep(&[sec(-9., e0 + 0.4, 1.6, 3.4), sec(0., e0 + 0.2, 1.4, 3.0), sec(h * 0.7, e0 + 0.9, 1.0, 2.2), sec(h + 7., e0 + 3.4, 0.28, 0.8)], col(r::STEEL), FLAT); k.beam(f.at3(e * (e0 - 1.3), 1.4, -2.2), f.at3(e * (e0 - 0.25), h * 0.72, -1.75), 0.10, 0.16, lamp(if e < 0. { LEFT } else { RIGHT }, 0.5), PLAIN); }
    k.beam(f.at(-e0 - 0.6, h + 1.0), f.at(e0 + 0.6, h + 1.0), 1.5, 1.1, dark, up(f.u)); k.beam(f.at(-e0 - 0.4, h - 2.4), f.at(e0 + 0.4, h - 2.4), 0.5, 0.45, dark, up(f.u));
    for (z, sg) in [(-0.95, 1.), (0.95, -1.)] { k.quad([f.at3(-w * sg, h - 2.15, z), f.at3(w * sg, h - 2.15, z), f.at3(w * sg, h + 0.45, z), f.at3(-w * sg, h + 0.45, z)], shade(r::SIGN, id as f64, 1.), UV, Some(f.t * -sg)); } k.block(f.at(0., h - 0.85), f.r * (w * 2. + 0.7), f.u * 3.0, f.t * 1.7, dark, 0.05);
}
fn gates(kits: &mut Vec<Kit>, t: &Track) {
    let mut k = Kit::new(); for (i, s) in GATES.iter().enumerate() { gate(&mut k, t, t.mark(s.0) + s.1, i + 1, 13.2, 11.5); } kits.push(k);
    // the start: two raked masts and a pair of sails crossed over the road, with the sun behind them
    let mut k = Kit::new(); let f = road(t, t.start + 9.); gate(&mut k, t, t.start + 9., 0, 14.6, 15.5);
    for e in [-1., 1.] {
        let mast: Vec<V3> = (0..12).map(|i| { let q = i as f64 / 11.; f.at3(e * (27. + 11. * q * q), -8. + 66. * q, -3. - 9. * q * q) }).collect(); let rr: Vec<f64> = (0..12).map(|i| 0.95 - 0.62 * i as f64 / 11.).collect(); k.tube(&mast, 1., col(r::WHITE), 10, Some(&rr)); let a0 = mast[11].lerp(mast[10], 0.3); let b = f.at3(e * 26.5, 19., -3.); let c = f.at3(-e * 11., 18.6 + if e > 0. { 2.6 } else { 0. }, -3. + e * 7.5);
        k.sheet(|a, q| b.lerp(c, a).lerp(a0, q).mad(f.t, (PI * a).sin() * (PI * (q * 1.15).min(1.)).sin() * 4.2).mad(f.u, -(PI * a).sin() * (1. - q) * 1.9), 22, 22, shade(r::SAIL, if e < 0. { 48. } else { 49. }, 1.), |a, q| (PI * a).sin() * (1. - q) * 0.32 + a * q * 0.12);
        k.tube(&[c, f.at(-e * (f.hw + 3.6), 14.2)], 0.07, rope(0.28), 5, None); k.tube(&[a0, f.at3(e * 44., -6., 14.)], 0.09, rope(0.36), 5, None); k.tube(&[a0, f.at3(e * 40., -6., -34.)], 0.09, rope(0.36), 5, None); k.bit(mast[11].mad(UP, 0.5), v3(0.7, 0., 0.), v3(0., 0.9, 0.), v3(0., 0., 0.7), lamp(RED, 0.5));
    }
    for i in 0..5 { for q in [0., 1.] { let c = f.at3((i as f64 - 2.) * 1.9, 10.6 - q * 0.95, -1.6); k.block(c, f.r * 1.7, f.u * 0.9, f.t * 0.5, col(r::DARK), 0.1); let p = |a: f64, h: f64| c.mad(f.r, a).mad(f.u, h).mad(f.t, -0.30); k.quad([p(-0.72, -0.36), p(0.72, -0.36), p(0.72, 0.36), p(-0.72, 0.36)], shade(r::START, i as f64, 1.), UV, Some(-f.t)); } } kits.push(k);
}
/// where the named gates stand: how far from which mark
pub const GATES: [(&str, f64); 7] = [("throat", -60.), ("ribs", -95.), ("storm", -70.), ("pipe0", -24.), ("well0", 62.), ("terrace", 40.), ("leap", -40.)];
/// wind sails along the edge of the mesa, one for every team and then some
fn sails(kits: &mut Vec<Kit>, pr: &J, rng: &mut Mulberry) {
    let d = v3(-0.86, 0., 0.5); let nn = d.cross(UP);
    for (n, q) in pr["sails"].arr().iter().enumerate() {
        let k = share(kits, n, 9); let [x, y0, z, h, tx, tz] = q.n::<6>(); let o = v3(x, y0 - 1.5, z); let lean = v3(tx, 0., tz).cross(UP) * (0.04 * h); let top = (o + lean).mad(UP, h + 1.5); let tk = |q: f64| o.lerp(top, q).mad(d, (q * 3.1).sin() * h * 0.018);
        k.tube(&(0..9).map(|i| tk(i as f64 / 8.)).collect::<Vec<_>>(), 1., col(r::WHITE), 8, Some(&(0..9).map(|i| (0.42 - 0.30 * i as f64 / 8.) * (h / 42.)).collect::<Vec<_>>())); k.sweep(&[oct(o.mad(UP, 3.), d, nn, 1.3, 1.3), oct(o.mad(UP, -2.5), d, nn, 2., 2.)], col(r::CONC), FLAT);
        let c = n % 8; let c2 = [3, 3, 3, 1, 5, 3, 3, 3][c]; let w = h * (0.40 + 0.05 * rng.next()); let y0 = 0.13; k.tube(&[tk(y0).mad(d, -0.4), tk(y0).mad(d, w * 1.02).mad(UP, 0.5)], 0.16, col(r::WHITE), 6, None); let side = if n % 2 == 1 { 1. } else { -1. };
        k.sheet(|a, q| { let e = (1. - q).powf(0.82); tk(y0 + 0.012 + (0.985 - y0) * q).mad(d, a * w * e + 0.25).mad(UP, a * (1. - q) * 0.5 - (PI * a).sin() * (1. - q).powi(6) * w * 0.018).mad(nn, (PI * a).sin() * (1. - q).powi(3) * w * 0.05 * side).mad(nn, (PI * (a * 0.85 + 0.08).min(1.)).sin() * (1. - q * 0.6) * w * 0.13 * side) }, 12, 20, shade(r::SAIL, (c + 16 * c2) as f64, 1.), |a, q| a * a * (0.16 + 0.5 * (1. - q) * a) * 0.8);
        k.bit(top.mad(UP, 0.3), v3(0.45, 0., 0.), v3(0., 0.6, 0.), v3(0., 0., 0.45), lamp(RED, 0.35)); for g in [-1., 1.] { let e = o.mad(nn, g * h * 0.26).mad(d, -h * 0.10); k.tube(&[tk(0.78), e], 0.05, rope(0.20), 4, None); k.block(e.mad(UP, 0.35), d * 1.5, UP * 2.6, nn * 1.5, shade(r::CONC, 0., 0.8), 0.12); }
        for i in 0..9 { let a = 0.06 + i as f64 / 8. * 0.9; let (p, q) = (tk(y0).mad(d, a * w).mad(UP, 0.5 * a), tk(y0 + 0.012).mad(d, a * w + 0.25).mad(UP, a * 0.5 - (PI * a).sin() * w * 0.018).mad(nn, ((PI * (a * 0.85 + 0.08)).sin() * 0.4 * 0.13 + (PI * a).sin() * 0.05) * w * side)); k.tube(&[p, q.mad(UP, 0.25)], 0.035, rope(0.5), 4, None); }
    }
}
/// fins along the rail give the speed a beat; boards with running arrows stand outside the bends
fn beat(kits: &mut Vec<Kit>, t: &Track) {
    let m = |n: &str| t.mark(n); let slot = |s: f64| s > m("throat") + 20. && s < m("window") + 60. || s > m("geode") + 20. && s < m("geode1") + 170. || s > m("chim") - 10. && s < m("top") + 20.; let f = |s: f64, u: f64| t.surface(t.wrap(s), u);
    let (mut n, mut s) = (0, 30.); while s < t.length {
        if !(slot(s) || s > t.tube[0] - 20. && s < t.tube[3] + 20. || t.gaps.iter().any(|g| s > g.a - 14. && s < g.b + 14.) || s > m("storm") - 60. && s < m("pipe0") - 30.) {
            let k = share(kits, n, 30); n += 1; for e in [-1., 1.] { let g = f(s, e * f(s, 0.).hw); let (b, o) = (g.at(e * 1.05, 0.9), g.at3(e * 2.5, 4.9, 0.9)); let sec = |o: V3, w: f64, d: f64| -> Vec<V3> { [[-w, -d], [w, -d * 0.2], [w, d * 0.2], [-w, d]].iter().map(|[a, c]| o.mad(g.t, *a).mad(g.r, *c)).collect() }; k.sweep(&[sec(b, 0.75, 0.13), sec(o, 0.22, 0.04)], col(r::STEEL), FLAT); k.beam(b.lerp(o, 0.12).mad(g.t, -0.72), b.lerp(o, 0.95).mad(g.t, -0.28), 0.07, 0.10, lamp(if e < 0. { LEFT } else { RIGHT }, 0.55), up(g.r)); }
        } s += 48.;
    }
    let mut i = 0; while i < t.n {
        if t.k[i].abs() < 0.0042 { i += 1; continue; } let mut j = i; while j < t.n && t.k[j].abs() > 0.0038 && t.k[j] * t.k[i] > 0. { j += 1; }
        if (j - i) as f64 * t.step > 60. {
            let e = if t.k[i] > 0. { 1. } else { -1. }; let mut k = Kit::new(); let mut s = i as f64 * t.step + 6.; let (h0, h1, o) = (2., 4., 2.);
            while s < j as f64 * t.step - 4. {
                let hw = f(s, 0.).hw; let (g, g2) = (f(s, e * hw), f(s + 7.5, e * hw)); let (a, b, c, d) = (g.at(e * o, h0), g2.at(e * o, h0), g2.at(e * (o + 0.5), h1), g.at(e * (o + 0.5), h1)); k.quad([a, b, c, d], shade(r::CHEV, if e < 0. { 0. } else { 1. }, 1.), if e < 0. { [0., 0., 4., 0., 4., 1., 0., 1.] } else { [4., 0., 0., 0., 0., 1., 4., 1.] }, Some(g.r * -e));
                k.beam(a.lerp(d, 0.5).mad(g.r, e * 0.16), b.lerp(c, 0.5).mad(g.r, e * 0.16), 0.2, 2.2, col(r::DARK), up(g.u)); for q in [&g, &g2] { k.beam(q.at(e * 1.5, 0.6), q.at(e * (o + 0.42), h1 - 0.2), 0.22, 0.3, col(r::STEEL), PLAIN); } s += 23.;
            } kits.push(k);
        } i = j + 1;
    }
}
/// where a beacon of the storm stands: the road there, how far beside its middle, on which side, and how far along the lap
pub struct Post { pub f: Frame, pub u: f64, pub side: f64, pub s: f64 }
impl Post { /** the lamp on it */ pub fn light(&self) -> V3 { self.f.at(self.u, 7.4) } }
pub fn posts(t: &Track) -> Vec<Post> { let mut o = vec![]; let mut s = t.mark("storm") - 90.; while s < t.mark("pipe0") - 40. { for side in [-1., 1.] { let f = road(t, s); let u = side * (f.hw + 2.6); o.push(Post { f, u, side, s }); } s += 56.; } o }
fn lamps(kits: &mut Vec<Kit>, t: &Track, pr: &J) {
    // the posts of the beacons that lead through the storm: their light is storm.rs's
    let mut k = Kit::new(); for q in posts(t) { let (f, u, e) = (&q.f, q.u, q.side); k.tube(&[f.at(u + e * 0.5, -1.5), f.at(u + e * 0.4, 3.), f.at(u, 6.9)], 0.16, col(r::STEEL), 7, Some(&[0.24, 0.18, 0.13])); k.block(q.light(), f.r * 0.42, f.u * 0.5, f.t * 0.42, lamp(AMBER, 0.4), 0.1); k.bit(f.at(u, 8.0), f.r * 0.62, f.u * 0.10, f.t * 0.62, col(r::DARK)); } kits.push(k);
    // lamps on the rail that light the canyon's walls from below
    for (n, q) in pr["lamps"].arr().iter().enumerate() { let k = share(kits, n, 20); let q = q.nums(); let (c, d) = (v3(q[0], q[1], q[2]), v3(q[3], q[4], q[5])); let x = road(t, q[8]).t; let y = d.cross(x).norm(); k.block(c.mad(d, -0.35), x * 2.3, y * 0.9, d * 0.7, col(r::DARK), 0.1); k.bit(c.mad(d, 0.02), x * 2.0, y * 0.62, d * 0.08, lamp(WARM, 0.75)); }
}
/// the intake: the sea went in at the top of it for as long as there was one
fn intake(kits: &mut Vec<Kit>, t: &Track, pr: &J, rng: &mut Mulberry) {
    let wt: V3 = pr["well"].n::<3>().into(); let mut k = Kit::new(); let y1 = road(t, t.mark("well0")).p.y + 34.; let h = y1 - wt.y; const C: u32 = 48; let ring = |a: f64| v3(a.cos(), 0., a.sin());
    let prof = [[27., -6.], [25., 8.], [21., 26.], [19.2, 60.], [18., h * 0.55], [17.4, h - 14.], [20.5, h - 9.], [20.5, h], [15., h + 1.2], [0., h + 3.]];
    for (i, [q, l]) in prof.iter().enumerate() { let (a, d) = (prof[i.saturating_sub(1)], prof[(i + 1).min(prof.len() - 1)]); let n = (d[0] - a[0]).hypot(d[1] - a[1]); let (nr, ny) = ((d[1] - a[1]) / n, -(d[0] - a[0]) / n); for j in 0..=C { let an = j as f64 / C as f64 * RD; let (s, c) = an.sin_cos(); k.vert(v3(wt.x + c * q, wt.y + l, wt.z + s * q), v3(c * nr, ny, s * nr), an * 18., *l, shade(r::TOWER, 0., 0.95)); } } k.weave(0, prof.len() as u32 - 1, C);
    for i in 0..6 { let e = ring(i as f64 / 6. * RD + 0.3); k.beam(y(wt.mad(e, 34.), wt.y - 5.), y(wt.mad(e, 17.), wt.y + h * 0.5), 3.2, 4.4, shade(r::STEEL, 0., 0.9), Beam { ch: 0.08, ..s1(0.5) }); }
    let (mut l, mut i) = (34., 0); while l < h - 16. {
        let q = 20.4 - l / h * 1.6; let rings: Vec<Vec<V3>> = (0..49).map(|j| { let e = ring(j as f64 / 48. * RD); [[0., -0.7], [2.6, -0.35], [2.6, 0.1], [0., 0.1]].iter().map(|[o, dy]| y(wt.mad(e, q + o - 1.2), wt.y + l + dy)).collect() }).collect(); k.sweep(&rings, shade(r::STEEL, 0., 0.85), Sweep { cap: false, ..FLAT });
        for j in 0..24 { let e = ring((j as f64 + 0.5 * (i % 2) as f64) / 24. * RD); if rng.next() < 0.30 { continue; } let c = super::kit::col(if rng.next() < 0.72 { r::LAMP } else { r::DARK }, WARM, 1., 0.16); k.block(y(wt.mad(e, q - 0.75), wt.y + l + 7.), v3(-e.z, 0., e.x) * 1.5, v3(0., 2.6, 0.), e * 0.5, c, 0.2); } l += 31.; i += 1;
    }
    // the inlet it once drank through, broken off, and the crane they lower cameras with
    let d = v3(0.62, 0., -0.785).norm(); let c = y(wt, wt.y + h * 0.70); const M: u32 = 24; let mut ks = Kit::new(); for i in 0..=7 { for j in 0..=M { let a = j as f64 / M as f64 * RD; let e = (UP * a.cos()).mad(d.cross(UP), a.sin()); let rag = if i == 7 { (a * 3.).sin() * 2.4 + (a * 7. + 1.).sin() * 1.4 } else { 0. }; ks.vert(c.mad(d, 12. + i as f64 * 5.2 + rag).mad(e, 7.4), e, i as f64 * 5.2, a * 1.3, shade(r::PIPE, 0., 0.9)); } } ks.weave(0, 7, M);
    let top = y(wt, y1 + 2.); let at = |x: f64, y: f64, z: f64| top + v3(x, y, z); let (steel, dark) = (col(r::STEEL), col(r::DARK)); k.beam(top, y(top, y1 + 15.), 2.2, 2.2, steel, PLAIN); k.beam(at(-14., 13., 5.), at(44., 17., -16.), 1.3, 1.9, steel, PLAIN); k.beam(at(0., 21., 0.), at(0., 13., 0.), 0.8, 0.8, steel, PLAIN); for e in [at(43., 17., -16.), at(-13., 13., 5.)] { k.tube(&[at(0., 21., 0.), e], 0.14, dark, 5, None); } k.tube(&[at(42., 16., -15.5), at(42., -30., -15.5)], 0.1, dark, 5, None);
    for (c, s, m) in [(at(42., -31., -15.5), 2.2, col(r::WHITE)), (at(0., 21.6, 0.), 1.2, lamp(RED, 0.6))] { k.bit(c, v3(s, 0., 0.), v3(0., s, 0.), v3(0., 0., s), m); } kits.push(k); kits.push(ks);
}
/// ships that were still afloat when the sea left
fn ships(kits: &mut Vec<Kit>, pr: &J, rng: &mut Mulberry) {
    const NS: u32 = 46; const NQ: u32 = 13; let hull = |i: f64, ao: f64| shade(r::HULL, i, ao);
    for (n, q) in pr["hulls"].arr().iter().enumerate() {
        let [x, y, z, yaw, ln, lean] = q.n::<6>(); let mut k = Kit::new(); let (b, d) = (ln * 0.080, ln * 0.135); let q = 25. / d; let ((sy, cy), (sl, cl)) = (yaw.sin_cos(), lean.sin_cos()); let (xx, z0) = (v3(cy, 0., sy), v3(-sy, 0., cy)); let (high, side) = ((UP * cl).mad(z0, sl), (z0 * cl).mad(UP, -sl)); let o = v3(x, y - d * (0.30 + 0.05 * n as f64), z); let p = |a: f64, b: f64, h: f64| o.mad(xx, a).mad(side, b).mad(high, h);
        let wide = |e: f64, h: f64| { let (bow, st) = (((e - 0.60) / 0.40).max(0.), ((0.16 - e) / 0.16).max(0.)); b * (1. - bow.powf(2.1 + 1.5 * h)).powf(0.8) * (1. - 0.42 * st.powi(2) * (1.2 - h)) * (1. - (1. - (h / 0.30).min(1.)).powi(3) * (0.30 + 0.5 * bow + 0.6 * st)) }; let deck = |e: f64| d * (1. + 0.16 * ((e - 0.72) / 0.28).max(0.).powf(1.6) + 0.07 * ((0.2 - e) / 0.2).max(0.)); let rake = |e: f64| ((e - 0.8) / 0.2).max(0.);
        for sd in [-1., 1.] { let f = |e: f64, h: f64| p((e - 0.5 + 0.055 * h * rake(e)) * ln, sd * wide(e, h), h * deck(e)); let at = k.count; for i in 0..=NS { for j in 0..=NQ { let (e, h) = (i as f64 / NS as f64, j as f64 / NQ as f64); let mut nn = (f((e + 0.012).min(1.), h) - f((e - 0.012).max(0.), h)).cross(f(e, (h + 0.04).min(1.)) - f(e, (h - 0.04).max(0.))).norm(); if nn.dot(side) * sd < 0. { nn = -nn; } k.vert(f(e, h), nn, e * ln * q, h * 25., hull(0., 0.9)); } } k.weave(at, NS, NQ); }
        let at = k.count; for i in 0..=NS { for sd in [-1., 1.] { let e = i as f64 / NS as f64; k.vert(p((e - 0.5 + 0.055 * rake(e)) * ln, sd * wide(e, 1.), deck(e) - 1.1), high, e * ln * q, sd * 6. + 14., hull(0., 0.75)); } } k.weave(at, NS, 1);
        let bx = |k: &mut Kit, a: f64, h: f64, l: f64, w: f64, t: f64, m: Col| k.block(p(a * ln, 0., d + h + t / 2.), xx * l, high * t, side * w, m, 0.02); let house = hull(1., 0.95); bx(&mut k, -0.32, -1., ln * 0.15, b * 1.55, 6.4, house); bx(&mut k, -0.315, 5.4, ln * 0.12, b * 1.4, 5.6, house); bx(&mut k, -0.30, 11., ln * 0.08, b * 1.7, 4.4, house); bx(&mut k, -0.37, 11., ln * 0.045, b * 0.55, 9.5, hull(0., 0.9));
        for a in [-0.10, 0.10, 0.27] { bx(&mut k, a, -1., ln * 0.10, b * 1.05, 2.6, hull(0., 0.85)); let m = (a + 0.085) * ln; k.beam(p(m, 0., d), p(m, 0., d + 17. + 5. * rng.next()), 1.1, 1.1, hull(0., 0.9), s1(0.6)); k.beam(p(m, 0., d + 3.), p((a - 0.02) * ln, b * (rng.next() - 0.5), d + 13.), 0.7, 0.7, hull(0., 0.9), PLAIN); }
        k.beam(p(-0.29 * ln, 0., d + 15.), p(-0.29 * ln, 0., d + 29.), 0.7, 0.7, hull(0., 0.9), s1(0.4)); kits.push(k);
    }
}
/// how high over the road Leviathan's backbone lies
fn roof(t: &Track, s: f64) -> f64 { 33. + 3.2 * ((s - t.mark("ribs")) / 470. * 3.1).sin() }
/// Leviathan's ribs, each swept along a curve from the backbone to the ground. A few are broken
fn ribs(kits: &mut Vec<Kit>, t: &Track, pr: &J, rng: &mut Mulberry) {
    let mut two = [Kit::new(), Kit::new()]; let bone = col(r::BONE); let list = pr["ribs"].arr();
    for (n, q) in list.iter().enumerate() {
        let q = q.nums(); let s = q[0]; let f = road(t, s); let h0 = roof(t, s); let grow = 0.72 + 0.28 * ((n as f64 + 1.5) / list.len() as f64 * 3.0).sin();
        for (i, e) in [-1., 1.].into_iter().enumerate() {
            let ft = pt(&q, i); let a = f.at(e * 2.6, h0 + 1.2); let w = (ft - f.p).dot(f.r).abs(); let b = f.at(e * (w * 0.62), h0 + 9.5); let c = f.at3(e * (w * 1.42), h0 * 0.62, 2.); let d = ft.mad(UP, -4.).mad(f.t, 5.); let brk = if (n * 7 + i * 3) % 17 == 4 || n == 9 && i == 1 { 0.34 + 0.12 * rng.next() } else { 1. }; let wob = rng.next() * 6.;
            let ring = |q: f64, s0: f64| -> Vec<V3> { let p = bez(a, b, c, d, q); let t = (bez(a, b, c, d, (q + 0.01).min(1.)) - bez(a, b, c, d, (q - 0.01).max(0.))).norm(); let x = t.cross(f.t).norm(); let y = x.cross(t); let wd = (1.55 + 0.75 * (q * 3.1416 * 0.85).sin() - 0.55 * q) * grow * s0; let th = wd * 0.60; (0..12).map(|j| { let an = j as f64 / 12. * RD; let l = 1. + 0.05 * (an * 2. + q * 30. + wob).sin() + 0.035 * (q * 83. + an + wob).sin(); p.mad(y, an.cos() * wd * l * 1.25).mad(x, an.sin() * th * l * if an.sin() < 0. { 0.7 } else { 1. }) }).collect() };
            let k = &mut two[(n >= 9) as usize]; let rings: Vec<Vec<V3>> = (0..34).map(|i| i as f64 / 33.).filter(|q| *q <= brk).map(|q| ring(q, if q > brk - 0.035 && brk < 1. { 0.55 + rng.next() * 0.3 } else { 1. })).collect(); k.sweep(&rings, bone, SMOOTH);
            if brk < 1. { let q0 = brk + 0.30; let rings: Vec<Vec<V3>> = (0..12).map(|i| ring(q0 + (1. - q0) * i as f64 / 11., if i == 0 { 0.4 } else { 1. })).collect(); k.sweep(&rings, bone, SMOOTH); }
        }
    } kits.extend(two);
}
/// one vertebra after the other, from the ground beside the road up to over it, each a little out of true
fn spine(t: &Track, rng: &mut Mulberry) -> Vec<M4> {
    let mut list: Vec<(V3, f64, V3)> = vec![]; let (s0, s1) = (t.mark("ribs") - 74., 5478.); let mut s = s0; while s < s1 { let q = (s - s0) / (s1 - s0); let z = 2.5 + 4.6 * (q * 2.2).min(1.) - 1.0 * (q - 0.8).max(0.) * 5. * 0.5; let e = ss(0., 120., s - s0); let f = road(t, s); list.push((f.at(-31. * (1. - e), 1.4 + (roof(t, s) + z * 0.1 - 1.4) * e), z, f.u)); s += z * 1.24 * (0.98 + 0.08 * rng.next()); }
    (0..list.len()).map(|i| { let (p, z, u) = list[i]; let zz = (list[(i + 1).min(list.len() - 1)].0 - list[i.saturating_sub(1)].0).norm(); let x = -u.cross(zz).norm(); let mut y = zz.cross(x); if y.dot(u) < 0. { y = -y; } let x = y.cross(zz); let y = y.mad(x, (rng.next() - 0.5) * 0.16).norm(); let x = y.cross(zz).norm(); M4::basis(x * z, y * z, zz * z).pos(p) }).collect()
}
/// what the mirrors shine at
fn tower(k: &mut Kit, t: V3) {
    const H: f64 = 172.; let dark = col(r::DARK); k.lathe(t.mad(UP, -4.), &[[12., 0.], [10.4, 12.], [8.2, 50.], [6.8, 110.], [6.4, H - 4.], [9.5, H], [9.5, H + 2.]], shade(r::CONC, 0., 0.95), 28, None); k.lathe(t, &[[8.2, H], [8.6, H + 1.], [8.6, H + 23.], [8.2, H + 24.]], super::kit::col(r::GLOW, 0., 1., 1.), 28, None); k.lathe(t, &[[9.6, H + 24.], [9.6, H + 27.], [4., H + 30.], [0., H + 30.]], dark, 28, None);
    k.beam(y(t, t.y + H + 30.), y(t, t.y + H + 47.), 0.7, 0.7, dark, s1(0.3)); k.bit(y(t, t.y + H + 47.), v3(1.4, 0., 0.), v3(0., 1.4, 0.), v3(0., 0., 1.4), lamp(RED, 0.5));
}
/// seventeen rings of mirrors, all throwing the same sun at the top of one tower, and the light that hangs in the dust round it. Returns where it all meets
fn mirrors(g: &mut Gfx, works: Node, h: &J, add: &impl Fn(&mut Gfx, Node, &str, bool)) -> V3 {
    let group = g.node(works); g.style(group).name = "mirrors".into(); let tw: V3 = h["tower"].n::<3>().into(); let hot = y(tw, tw.y + 184.); let sun = V3::from(g.u.uSunDir.map(|x| x as f64)); let at = h["at"].nums(); let m = g.mat("lamp_post USE_INSTANCING"); let (steel, glass) = (0, 1);
    let mut k = Kit::new(); k.block(v3(0., 0., -0.12), v3(11., 0., 0.), v3(0., 8., 0.), v3(0., 0., 0.22), col(steel), 0.02); k.quad([v3(-5.4, -3.9, 0.02), v3(5.4, -3.9, 0.02), v3(5.4, 3.9, 0.02), v3(-5.4, 3.9, 0.02)], col(glass), UV, Some(v3(0., 0., 1.))); let mut post = Kit::new(); post.beam(v3(0., -1.5, 0.), v3(0., 5.2, 0.), 0.55, 0.55, shade(steel, 0., 0.8), PLAIN);
    let (mut face, mut foot) = (vec![], vec![]); for p in at.chunks_exact(3) { let p = v3(p[0], p[1], p[2]); foot.push(M4::shift(p)); let p = p + UP * 5.4; let z = ((hot - p).norm() + sun).norm(); let x = UP.cross(z).norm(); face.push(M4::basis(x, z.cross(x), z).pos(p)); }
    for (k, l, name) in [(k, face, "mirrors"), (post, foot, "posts")] { let n = many(g, group, k.shape(), &l, Shape::new(), m); add(g, n, name, true); }
    // light on its way to the tower shows in the dust: a pale inverted cone, brightest where it all meets
    const SEG: u32 = 64; const ROWS: u32 = 24; let (mut p, mut ix) = (vec![], vec![]); for y in 0..=ROWS { let v = y as f64 / ROWS as f64; for x in 0..=SEG { let (s, c) = (x as f64 / SEG as f64 * PI * 2.).sin_cos(); p.extend([v * 300. * s, v * 176. - 176., -v * 300. * c].map(|x| x as f32)); } } for x in 0..SEG { for y in 0..ROWS { let a = y * (SEG + 1) + x; let (b, c, d) = (a + SEG + 1, a + SEG + 2, a + 1); if y > 0 { ix.extend([a, b, d]); } ix.extend([b, c, d]); } }
    let geo = g.geo(Shape::new().f("position", 3, &p).index(ix)); let m = g.mat("hot_cone"); g.put3(m, "uHot", hot); let n = g.mesh(group, geo, m); g.n(n).pos = hot; let d = g.style(n); d.order = 40; d.layers = layer::MAIN | layer::STATIC;
    let geo = g.geo(Shape::new().f("position", 3, &[-1., 1., 0., 1., 1., 0., -1., -1., 0., 1., -1., 0.]).index(vec![0, 2, 1, 2, 3, 1])); let m = g.mat("hot_flash"); g.put3(m, "uHot", hot); g.put1(m, "uSee", 1.); let n = g.mesh(group, geo, m); let d = g.style(n); d.cull = false; d.order = 45; d.name = "heliograph".into(); d.layers = layer::MAIN | layer::STATIC; hot
}

/// a heap of stones of one kind along one stretch of the lap
struct Heap { node: Node, geo: [Geo; 3], b: Sphere, big: bool, at: usize }
/// stones by the thousand: six shapes, three levels each, sorted along the lap so that only those near the eye are drawn
pub struct Stones { pub group: Node, all: Vec<Heap> }
impl Stones {
    /// buf: the pack of the six shapes. paint: with the land's uTop in it already
    pub async fn load(g: &mut Gfx, p: &Pipeline, t: &Track, pr: &J, buf: &[u8], paint: Set) -> Result<Stones, String> {
        let s = g.scene; let group = g.node(s); g.style(group).name = "stones".into(); let mat = g.mat("stone"); g.uses(mat, paint); let depth = g.mat("stone_depth"); let mut form: Vec<[Geo; 3]> = vec![]; for l in pr["rocks"].arr() { let mut o = vec![]; for m in l.arr() { let d = mesh(m, buf).await?; o.push(g.geo(cast(m, &d))); } form.push(o.try_into().map_err(|_| "a stone without its three meshes")?); }
        const NC: usize = 26; let q = pr["stones"].nums(); let mut bins: Vec<Vec<&[f64]>> = vec![vec![]; NC * 12]; for o in q.chunks_exact(10) { bins[((o[9] / t.length * NC as f64) as usize).min(NC - 1) * 12 + o[4] as usize * 2 + (o[3] >= 1.1) as usize].push(o); } let mut all = vec![];
        for (k, l) in bins.iter().enumerate().filter(|b| !b.1.is_empty()) {
            let (big, ty) = (k & 1 == 1, (k >> 1) % 6); let (mut ia, mut ib, mut inn, mut ie) = (vec![], vec![], vec![], vec![]); let (mut a, mut z) = (V3::all(f64::MAX), V3::all(f64::MIN));
            for o in l { let p = v3(o[0], o[1], o[2]); a = a.min(p); z = z.max(p); ia.extend([o[0], o[1], o[2], o[3]].map(|x| x as f32)); ib.extend([0., (o[5] / 256.) as f32, 0., 0.]); inn.extend([(o[6] / 100.) as f32, 0., (o[7] / 100.) as f32]); let e = o[8] as u32; ie.extend([e >> 16 & 255, e >> 8 & 255, e & 255, (o[5] as u32 * 97) & 255].map(|x| x as f32 / 255.)); }
            let b = Sphere { c: (a + z) * 0.5, r: (z - a).len() * 0.5 + 9. }; let places = g.geo(Shape::new().inst("iA", 4, &ia).inst("iB", 4, &ib).inst("iN", 3, &inn).inst("iE", 4, &ie).sphere(b.c, b.r)); let geo = form[ty].map(|x| g.geo_join(x, places));
            let node = g.mesh(group, geo[1], mat); g.style(node).name = "stones".into(); if big { g.style(node).layers = layer::MAIN | layer::STATIC; p.caster(g, node, Some(depth), false); } all.push(Heap { node, geo, b, big, at: 1 });
        }
        Ok(Stones { group, all })
    }
    /// k stretches the distances
    pub fn update(&mut self, g: &mut Gfx, eye: V3, k: f64) { for h in &mut self.all { let d = (h.b.c.dist(eye) - h.b.r) / k; g.show(h.node, d < if h.big { 2600. } else { 420. }); let i = if h.big { if d < 90. { 0 } else if d < 700. { 1 } else { 2 } } else if d < 60. { 1 } else { 2 }; if i != h.at { h.at = i; g.style(h.node).geo = Some(h.geo[i]); } } }
}

/// one crystal: six faces and a tip off its axis
fn prism(k: &mut Kit, r: &mut Mulberry, o: V3, ax: V3, h: f64, w: f64, c: Col, i: f64, root: f64) {
    let x = ax.cross(v3(0.3, 0.1, 0.9)).norm(); let y = ax.cross(x); let sk = 0.7 + r.next() * 0.6; let hex = |h: f64, s: f64| -> Vec<V3> { (0..6).map(|j| { let an = j as f64 / 6. * 6.283 + i; let q = s * (1. + 0.16 * (j as f64 * 2.4 + i * 3.1).sin()); o.mad(ax, h).mad(x, an.cos() * w * q * sk).mad(y, an.sin() * w * q) }).collect() };
    let tip = o.mad(ax, h); let tip = tip.mad(x, w * (r.next() - 0.5) * 0.9); let tip = tip.mad(y, w * (r.next() - 0.5) * 0.7); let a = hex(-root, 1.04); let b = hex(h - w * (1.1 + 0.5 * r.next()), 0.94);
    for j in 0..6 { let n = (j + 1) % 6; k.quad([a[j], a[n], b[n], b[j]], c, [0., 0., 1., 0., 1., h, 0., h], None); let m = (b[j] + b[n]) * 0.5; let mut nn = (b[n] - b[j]).cross(tip - b[j]).norm(); if nn.dot(m - o) < 0. { nn = -nn; } let v = [(b[j], 0., h), (b[n], 1., h), (tip, 0.5, h + w)].map(|(p, u, v)| k.vert(p, nn, u, v, c)); k.tri(v[0], v[1], v[2]); }
}
/// a colony: a few that got the room to grow, and a crust of small ones round them
fn colony(r: &mut Mulberry, seed: usize) -> Kit {
    let (mut k, big, n) = (Kit::new(), 3 + seed % 3, 30); for i in 0..n {
        let (lead, f) = (i < big, i as f64); let a = f * 2.39996 + r.next() * 0.5; let q = if lead { 0.05 + 0.10 * f } else { 0.10 + 0.46 * ((i - big) as f64 / (n - big) as f64).sqrt() }; let t = q * if lead { 1.5 } else { 1.35 } + r.next() * 0.22; let ax = v3(t.sin() * a.cos(), t.cos(), t.sin() * a.sin());
        let h = if lead { 1. - 0.23 * f - 0.1 * r.next() } else { (0.13 + 0.27 * r.next()) * (1.15 - q) }; let w = if lead { 0.105 - 0.018 * f + 0.02 * r.next() } else { 0.028 + r.next() * 0.034 }; let c = [0.35 + 0.65 * r.next(), r.next(), 1., 0.]; prism(&mut k, r, v3(a.cos() * q, 0., a.sin() * q), ax, h, w, c, f * 1.7, if lead { 0.14 } else { 0.10 });
    } k
}
/// crystals in the cave. They grow in colonies, and here and there a beam goes from wall to wall. Clear at the edge, full of light at the root.
/// What is seen in a face is the cave itself, bent: every face shows another piece of it
pub fn crystals(g: &mut Gfx, pr: &J) -> Node {
    let mut r = Mulberry::new(23); let s = g.scene; let group = g.node(s); g.style(group).name = "crystals".into(); let mat = g.mat("crystal USE_INSTANCING"); let form: Vec<Kit> = (0..6).map(|i| colony(&mut r, i)).collect();
    let axes = |y: V3, c: f64, w: f64, s: f64| { let x = y.cross(v3((c * 9.).sin(), 0.2, (c * 9.).cos())).norm(); let z = x.cross(y); M4::basis(x * w, y * s, z * w) }; let put = |g: &mut Gfx, k: Kit, l: Vec<(M4, [f64; 4])>| { let (m, a): (Vec<M4>, Vec<[f64; 4]>) = l.into_iter().unzip(); let a: Vec<f32> = a.concat().iter().map(|x| *x as f32).collect(); let n = many(g, group, k.shape(), &m, Shape::new().inst("iC", 4, &a), mat); g.style(n).name = "crystals".into(); };
    let all: Vec<Vec<f64>> = pr["crystals"].arr().iter().map(J::nums).filter(|c| (c[0] - super::rift::WELL[0]).hypot(c[2] - super::rift::WELL[1]) > 240.).collect(); // none in the daylight of the Well
    for (ty, k) in form.into_iter().enumerate() { put(g, k, all.iter().skip(ty).step_by(6).map(|c| { let s = c[6] * 1.15; (axes(v3(c[3], c[4], c[5]), c[8], s * (0.8 + 0.5 * c[8]), s).pos(v3(c[0] - c[3] * 0.3, c[1] - c[4] * 0.3, c[2] - c[5] * 0.3)), [c[7], s, c[8], 0.]) }).collect()); }
    let mut k = Kit::new(); prism(&mut k, &mut r, ZERO, UP, 1.0, 0.045, [0.8, 0.4, 1., 0.], 0.4, 0.); put(g, k, pr["beams"].arr().iter().map(|b| { let b = b.nums(); let (a, d) = (v3(b[0], b[1], b[2]), v3(b[3] - b[0], b[4] - b[1], b[5] - b[2])); let (l, w, h, q) = (d.len(), b[6], b[7], b[8]); (axes(d.norm(), q, w / 0.045, l).pos(a), [h, 26., q, 1.]) }).collect()); group
}
