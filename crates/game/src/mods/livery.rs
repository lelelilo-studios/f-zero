//! Liveries, painted at load time in craft-space metres and projected from above and from the sides.
//! Channels: R region A, G region B, B decal tone (128 none, 0 black, 255 white), A shut-lines and fasteners.
use crate::gfx::*;
use crate::gpu::*;
use crate::js::*;
use crate::load::canvas;
use m3::hex;
use wasm_bindgen::prelude::*;

pub const LV: f64 = 2048.;
/// texels per metre, and where the origin lies
pub const LS: f64 = LV / 9.;
pub const LZ: f64 = 4.9;
pub const LX: f64 = 2.7;
const AA: &str = "rgb(255,0,128)";
const BB: &str = "rgb(0,255,128)";
const NO: &str = "rgb(0,0,128)";
const F: &str = "\"Saira X\"";
const F2: &str = "\"Saira S\"";
type P2 = [f64; 2];

/// a canvas and its 2D context
struct Pen { c: JsValue, g: JsValue }
impl Pen {
    fn new(w: f64, h: f64, read: bool) -> Pen { let c = canvas(w as u32, h as u32); let g = if read { call2(&c, "getContext", &"2d".into(), &jo! { "willReadFrequently": true }) } else { call1(&c, "getContext", &"2d".into()) }; Pen { c, g } }
    fn go(&self, f: &str, a: &[f64]) -> JsValue { let v = js_sys::Array::new(); for x in a { v.push(&(*x).into()); } js_sys::Reflect::apply(get(&self.g, f).unchecked_ref::<js_sys::Function>(), &self.g, &v).unwrap_or_else(|e| panic!("{f}: {}", text(&e))) }
    fn put(&self, k: &str, v: impl Into<JsValue>) { set(&self.g, k, &v.into()); }
    fn dash(&self, v: &[f64]) { call1(&self.g, "setLineDash", &v.iter().map(|x| JsValue::from(*x)).collect::<js_sys::Array>()); }
    fn path(&self, p: &[P2]) { self.go("beginPath", &[]); for (i, q) in p.iter().enumerate() { self.go(if i > 0 { "lineTo" } else { "moveTo" }, q); } }
    /// rows a to a+n, four bytes to a pixel
    fn rows(&self, w: f64, a: f64, n: f64) -> Vec<u8> { get(&self.go("getImageData", &[0., a, w, n]), "data").unchecked_into::<js_sys::Uint8ClampedArray>().to_vec() }
}

#[derive(Clone, Copy)]
struct Ink { white: bool, font: &'static str, w: u32, track: f64 }
const INK: Ink = Ink { white: false, font: F, w: 700, track: 0. };
const FINE: Ink = Ink { font: F2, w: 600, track: 6., ..INK };
/// what the shut-lines follow: cuts across the hull (z, from x, to x), seams along it, hatches (x, z, size), the pods' middle, half width and ends, their cuts, how high the flank seam runs, hatches on the flank
struct Panels { cuts: &'static [[f64; 3]], long: &'static [[P2; 2]], hatch: &'static [[f64; 4]], px: f64, pw: f64, pz: P2, pcuts: &'static [f64], sy: f64, shatch: &'static [[f64; 4]] }

struct Painter { m: Pen, l: Pen }
impl Painter {
    fn new() -> Painter { let p = Painter { m: Pen::new(LV, LV, true), l: Pen::new(LV, LV, true) }; p.m.put("fillStyle", NO); p.m.go("fillRect", &[0., 0., LV, LV]); p.l.put("fillStyle", "#000"); p.l.go("fillRect", &[0., 0., LV, LV]); p }
    /// the panel seen from above, x to the right and z down; both halves unless told otherwise
    fn top(&self, g: &Pen, both: bool, f: impl Fn(&Pen)) { for s in if both { &[1., -1.][..] } else { &[1.] } { g.go("save", &[]); g.go("beginPath", &[]); g.go("rect", &[0., 0., LX * 2. * LS, LV]); g.go("clip", &[]); g.go("setTransform", &[LS * s, 0., 0., LS, LX * LS, LZ * LS]); f(g); g.go("restore", &[]); } }
    /// the flanks, one after the other: x along the hull in reading direction, y down. f gets what turns z into that x
    fn side(&self, g: &Pen, f: impl Fn(&Pen, &dyn Fn(f64) -> f64)) { for s in [1., -1.] {
        g.go("save", &[]); g.go("beginPath", &[]); let x0 = LX * 2. * LS + if s < 0. { 1.8 * LS } else { 0. }; g.go("rect", &[x0, 0., 1.8 * LS, LV]); g.go("clip", &[]);
        g.go("setTransform", &if s > 0. { [0., -LS, -LS, 0., x0, LZ * LS] } else { [0., LS, -LS, 0., x0, LZ * LS] }); f(g, &|z| if s > 0. { -z } else { z }); g.go("restore", &[]);
    } }
    fn poly(g: &Pen, col: &str, p: &[P2]) { g.put("fillStyle", col); g.path(p); g.go("closePath", &[]); g.go("fill", &[]); }
    /// a region of the deck; and one of the flanks, whose corners are z, y
    fn t(&self, col: &str, p: &[P2]) { self.top(&self.m, true, |g| Painter::poly(g, col, p)); }
    fn s(&self, col: &str, p: &[P2]) { self.side(&self.m, |g, z| Painter::poly(g, col, &p.iter().map(|q| [z(q[0]), -q[1]]).collect::<Vec<_>>())); }
    fn ink(g: &Pen, white: bool) { g.put("globalCompositeOperation", if white { "lighten" } else { "darken" }); let c = if white { "#00f" } else { "#ff0" }; g.put("fillStyle", c); g.put("strokeStyle", c); }
    fn text(g: &Pen, s: &str, x: f64, y: f64, h: f64, o: Ink) {
        g.go("save", &[]); Painter::ink(g, o.white); g.go("translate", &[x, y]); g.go("scale", &[h / 100., h / 100.]); g.put("font", format!("{} 138px {}", o.w, o.font)); g.put("textAlign", "center"); g.put("textBaseline", "alphabetic");
        g.put("letterSpacing", format!("{}px", o.track)); call3(&g.g, "fillText", &s.into(), &0.into(), &50.into()); g.go("restore", &[]);
    }
    /// a shut-line with fasteners either side
    fn line(g: &Pen, p: &[P2], a: f64) {
        g.put("lineJoin", "round"); g.put("strokeStyle", format!("rgba(255,255,255,{a})")); g.put("lineWidth", 0.011); g.dash(&[]); g.path(p); g.go("stroke", &[]); let (a, b) = (p[0], p[p.len() - 1]); let l = m3::hypot3(b[0] - a[0], b[1] - a[1], 0.); let l = if l == 0. { 1. } else { l };
        for o in [0.034, -0.034] { g.go("save", &[]); g.put("lineWidth", 0.012); g.put("lineCap", "round"); g.dash(&[0.0005, 0.074]); g.put("strokeStyle", "rgba(255,255,255,.5)"); g.go("translate", &[-(b[1] - a[1]) / l * o, (b[0] - a[0]) / l * o]); g.path(p); g.go("stroke", &[]); g.go("restore", &[]); }
    }
    fn hatch(g: &Pen, x: f64, y: f64, w: f64, h: f64) {
        g.dash(&[]); g.put("strokeStyle", "rgba(255,255,255,.95)"); g.put("lineWidth", 0.010); g.go("beginPath", &[]); g.go("roundRect", &[x - w / 2., y - h / 2., w, h, 0.03]); g.go("stroke", &[]);
        g.put("fillStyle", "rgba(255,255,255,.75)"); for a in [-1., 1.] { for b in [-1., 1.] { g.go("beginPath", &[]); g.go("arc", &[x + a * (w / 2. - 0.035), y + b * (h / 2. - 0.035), 0.011, 0., 7.]); g.go("fill", &[]); } }
    }
    /// the triangle with the exclamation mark
    fn warn(g: &Pen, x: f64, y: f64, s: f64) {
        Painter::ink(g, false); g.put("lineWidth", s * 0.13); g.put("lineJoin", "round"); g.path(&[[x, y - s * 0.5], [x + s * 0.56, y + s * 0.45], [x - s * 0.56, y + s * 0.45]]); g.go("closePath", &[]); g.go("stroke", &[]);
        g.go("fillRect", &[x - s * 0.06, y - s * 0.15, s * 0.12, s * 0.28]); g.go("fillRect", &[x - s * 0.06, y + s * 0.21, s * 0.12, s * 0.11]);
    }
    fn seams(&self, d: &Panels) {
        self.top(&self.l, true, |g| { for c in d.cuts { Painter::line(g, &[[c[1], c[0]], [c[2], c[0]]], 1.); } for l in d.long { Painter::line(g, l, 1.); } }); self.top(&self.l, true, |g| for h in d.hatch { Painter::hatch(g, h[0], h[1], h[2], h[3]); });
        self.top(&self.l, true, |g| { for z in d.pcuts { Painter::line(g, &[[d.px - d.pw, *z], [d.px + d.pw, *z]], 1.); } Painter::line(g, &[[d.px + 0.02, d.pz[0] + 0.5], [d.px + 0.02, d.pz[1] - 0.15]], 0.8); });
        self.side(&self.l, |g, z| { for c in d.pcuts { Painter::line(g, &[[z(*c), -0.15], [z(*c), -1.02]], 1.); } Painter::line(g, &[[z(d.pz[0] + 0.35), -d.sy], [z(d.pz[1] - 0.1), -d.sy]], 0.85); for h in d.shatch { Painter::hatch(g, z(h[0]), -h[1], h[2], h[3]); } });
    }
    /// small print, once on either side
    fn small(&self, d: &[(&str, f64, f64, f64, Ink)]) { self.top(&self.m, false, |g| for (t, x, z, h, o) in d { Painter::text(g, t, *x, *z, *h, *o); Painter::text(g, t, -*x, *z, *h, *o); }); }
    fn bake(&self, g: &mut Gfx) -> Tex {
        let mut o = self.m.rows(LV, 0., LV); let n = 128; let w = LV as usize * 4; for a in (0..LV as usize).step_by(n) { let b = self.l.rows(LV, a as f64, n as f64); for (q, l) in o[a * w..].chunks_exact_mut(4).zip(b.chunks_exact(4)) { q[3] = l[0]; } }
        g.gpu.texture(TexDesc::new(LV as u32, LV as u32, Fmt::Rgba8, Samp::EDGE.aniso(8)).mips(), Some(&o))
    }
}

fn paint(id: &str, p: &Painter) {
    let text = Painter::text; let w = Ink { white: true, ..INK }; let tr = |track: f64| Ink { track, ..INK }; let wt = |track: f64| Ink { white: true, track, ..INK };
    match id {
        "kestrel" => {
            // red shoulders swept back from the intakes, ink spine, pin-stripes
            p.t(BB, &[[0., -4.5], [0.40, -4.5], [0.40, -4.02], [0., -3.70]]); p.t(AA, &[[0., -3.62], [0.42, -3.96], [0.42, -3.70], [0., -3.36]]);
            p.t(BB, &[[0., 0.35], [0.21, 0.35], [0.26, 1.2], [0.17, 3.4], [0., 3.4]]); p.t(AA, &[[0.27, 0.1], [0.33, 0.1], [0.38, 1.25], [0.27, 3.4], [0.22, 3.4], [0.32, 1.2]]);
            p.t(AA, &[[1.20, -2.72], [2.3, -2.72], [2.3, 0.95], [1.72, -0.35], [1.52, -1.25], [1.20, -1.75]]); p.t(BB, &[[2.3, 1.20], [2.3, 1.48], [1.70, 0.12], [1.45, -0.62], [1.45, -0.98], [1.75, -0.12]]);
            p.t(BB, &[[1.78, 2.65], [2.4, 2.65], [2.4, 4.], [1.78, 4.]]); p.t(AA, &[[0.58, 1.50], [1.42, 1.62], [1.42, 1.86], [0.58, 1.78]]);
            p.s(AA, &[[-2.75, 1.2], [0.95, 1.2], [0.55, 0.60], [0.30, 0.], [-2.75, 0.]]); p.s(BB, &[[1.20, 1.2], [1.48, 1.2], [1.05, 0.60], [0.82, 0.], [0.55, 0.], [0.80, 0.60]]); p.s(BB, &[[2.1, 1.8], [3.9, 1.8], [3.9, 1.02], [2.6, 1.02]]);
            p.seams(&Panels { cuts: &[[-3.3, 0., 0.45], [-2.35, 0., 0.62], [-1.62, 0.30, 0.72], [0.86, 0.22, 0.85], [1.95, 0.18, 0.8], [2.7, 0., 0.7]], long: &[[[0.13, -3.3], [0.30, -2.0]], [[0.46, 0.86], [0.43, 2.7]], [[0.95, 0.3], [0.92, 2.2]]], hatch: &[[0.52, -0.55, 0.22, 0.46], [0.62, 1.40, 0.18, 0.32], [1.12, 1.28, 0.3, 0.5]], px: 1.68, pw: 0.42, pz: [-2.6, 3.36], pcuts: &[-1.55, -0.35, 0.42, 1.95, 2.75], sy: 0.56, shatch: &[[-0.95, 0.72, 0.5, 0.2], [2.35, 0.40, 0.36, 0.2]] });
            p.side(&p.m, |g, z| { text(g, "HALDEN AERO", z(-0.72), -0.41, 0.155, wt(4.)); text(g, "KESTREL", z(1.64), -0.66, 0.20, tr(8.)); text(g, "RESCUE ▸", z(-1.95), -0.70, 0.055, Ink { font: F2, ..w }); text(g, "HA-07 / SERIES 4", z(2.32), -0.27, 0.05, Ink { font: F2, w: 600, ..INK }); Painter::warn(g, z(-2.05), -0.40, 0.15); });
            p.small(&[("SEVENTH TIDE", 1.68, 1.80, 0.105, Ink { track: 2., ..FINE }), ("NO STEP", 0.98, 1.86, 0.042, FINE), ("LIFT HERE", 1.68, 2.62, 0.04, FINE), ("TURBINE", 0.52, -0.85, 0.04, FINE)]); p.top(&p.m, true, |g| Painter::warn(g, 1.68, -2.02, 0.15)); p.top(&p.m, false, |g| text(g, "HALDEN", 0., -2.86, 0.135, tr(4.)));
        }
        "mantis" => {
            // the whole craft in one loud colour, dark fangs, hazard blade-ends
            p.t(BB, &[[1.0, -4.5], [2.2, -4.5], [2.2, -1.6], [1.62, -2.2], [1.45, -3.1], [1.0, -3.1]]); p.t(AA, &[[2.2, -1.35], [2.2, -1.0], [1.58, -1.72], [1.40, -2.5], [1.40, -2.85], [1.62, -1.98]]);
            p.t(BB, &[[0., -3.2], [0.4, -3.2], [0.30, -2.35], [0., -2.1]]); p.t(AA, &[[0., -2.0], [0.30, -2.25], [0.33, -2.05], [0., -1.78]]); p.t(BB, &[[0., 0.4], [0.30, 0.4], [0.36, 1.1], [0.20, 3.], [0., 3.]]);
            p.t(BB, &[[1.9, 0.85], [2.7, 0.3], [2.7, 1.1], [1.9, 2.1]]); for i in 0..4 { let i = i as f64 * 0.17; p.t(AA, &[[2.02 + i, -0.9], [2.10 + i, -0.9], [2.02 + i, 2.2], [1.94 + i, 2.2]]); }
            p.t(BB, &[[1.1, 1.75], [2.2, 1.95], [2.2, 2.3], [1.1, 2.1]]); p.s(BB, &[[-4.5, 1.2], [-1.6, 1.2], [-1.95, 0.55], [-2.1, 0.], [-4.5, 0.]]); p.s(AA, &[[-1.35, 1.2], [-1.0, 1.2], [-1.35, 0.55], [-1.5, 0.], [-1.85, 0.], [-1.70, 0.55]]); p.s(BB, &[[1.6, 1.8], [3.4, 1.8], [3.4, 1.25], [2.2, 1.25]]);
            p.seams(&Panels { cuts: &[[-2.4, 0., 0.4], [-1.5, 0.30, 0.7], [0.70, 0.22, 0.85], [1.55, 0., 0.75], [2.1, 0., 0.7]], long: &[[[0.12, -2.8], [0.30, -1.9]], [[0.45, 0.70], [0.42, 2.1]]], hatch: &[[0.54, -0.6, 0.2, 0.42], [1.0, 0.95, 0.28, 0.4]], px: 1.55, pw: 0.42, pz: [-4.2, 2.8], pcuts: &[-3.0, -1.85, -0.55, 0.35, 1.75, 2.35], sy: 0.57, shatch: &[[0.0, 0.74, 0.4, 0.18], [1.25, 0.38, 0.4, 0.2]] });
            p.side(&p.m, |g, z| { text(g, "ORRERY WORKS", z(0.10), -0.36, 0.13, tr(3.)); text(g, "MANTIS", z(0.88), -0.70, 0.16, tr(8.)); text(g, "DANGER  INTAKE", z(-3.2), -0.46, 0.055, Ink { font: F2, ..w }); text(g, "OW-23", z(1.2), -0.24, 0.05, Ink { font: F2, ..INK }); });
            p.small(&[("KITTIWAKE", 1.57, -0.10, 0.12, Ink { track: 2., ..FINE }), ("NO STEP", 0.92, 0.42, 0.04, FINE), ("ORRERY", 1.55, 1.60, 0.10, FINE)]); p.top(&p.m, true, |g| Painter::warn(g, 1.50, -1.55, 0.14));
        }
        "ironwood" => {
            // works-truck honesty: broad band, big numbers, hazard bow
            p.t(AA, &[[0., -3.9], [1.6, -3.9], [1.6, -3.15], [0., -3.0]]); p.t(AA, &[[0., -1.05], [1.15, -1.25], [1.15, -0.62], [0., -0.62]]); for i in 0..6 { let i = i as f64 * 0.3; p.t(BB, &[[i, -3.9], [i + 0.15, -3.9], [i - 0.08, -3.0], [i - 0.23, -3.0]]); }
            p.t(AA, &[[1.2, -2.3], [2.6, -2.3], [2.6, -1.35], [1.2, -1.35]]); p.t(BB, &[[1.2, -1.24], [2.6, -1.24], [2.6, -1.10], [1.2, -1.10]]); p.t(AA, &[[1.2, 2.35], [2.6, 2.35], [2.6, 4.], [1.2, 4.]]); p.t(AA, &[[0.42, 1.0], [0.72, 1.0], [0.72, 3.3], [0.42, 3.3]]);
            p.s(AA, &[[-2.4, 1.3], [-1.35, 1.3], [-1.35, 0.], [-2.4, 0.]]); p.s(BB, &[[-1.24, 1.3], [-1.10, 1.3], [-1.10, 0.], [-1.24, 0.]]); p.s(AA, &[[2.35, 1.8], [4., 1.8], [4., 0.], [2.35, 0.]]); p.s(BB, &[[2.1, 1.3], [2.24, 1.3], [2.24, 0.], [2.1, 0.]]);
            p.seams(&Panels { cuts: &[[-2.9, 0., 0.95], [-1.55, 0., 1.0], [-0.5, 0.5, 1.05], [0.90, 0.3, 1.0], [2.3, 0.2, 0.95], [2.9, 0., 0.9]], long: &[[[0.62, -3.3], [0.70, -0.5]], [[0.76, 0.9], [0.70, 2.9]]], hatch: &[[0.80, -2.25, 0.24, 0.5], [0.80, 0.25, 0.26, 0.5], [1.32, 0.8, 0.34, 0.6], [0.92, 1.7, 0.22, 0.4]], px: 1.88, pw: 0.54, pz: [-2.2, 3.5], pcuts: &[-1.62, -0.85, 0.22, 2.0, 2.95], sy: 0.60, shatch: &[[-0.3, 0.82, 0.5, 0.22], [1.5, 0.40, 0.5, 0.26], [2.7, 0.40, 0.3, 0.2]] });
            p.side(&p.m, |g, z| { text(g, "BRANDT & SONS", z(0.55), -0.86, 0.20, tr(3.)); text(g, "HEAVY LIFT · SINCE 1931", z(0.55), -0.42, 0.065, Ink { track: 5., ..FINE }); Painter::warn(g, z(-1.55), -0.80, 0.16); });
            p.small(&[("IRONWOOD", 1.88, 2.18, 0.13, Ink { track: 3., ..FINE }), ("NO STEP", 1.32, 0.28, 0.045, FINE), ("MERROW DEEPWATER", 1.88, -0.98, 0.072, FINE)]); p.top(&p.m, false, |g| text(g, "BRANDT", 0., -1.32, 0.19, wt(4.)));
        }
        _ => {
            // night-coloured, knife-edge pinstripes and one metallic sweep
            p.t(AA, &[[0., -5.], [0.10, -5.], [0.30, -2.9], [0.52, -1.6], [0.44, -1.6], [0.20, -2.9], [0., -4.2]]); p.t(AA, &[[0.62, -1.2], [0.68, -1.2], [1.34, 0.4], [2.6, 2.2], [2.6, 2.45], [1.28, 0.75]]); p.t(BB, &[[0.76, -1.2], [0.80, -1.2], [1.40, 0.1], [2.6, 1.85], [2.6, 1.95], [1.36, 0.20]]);
            p.t(AA, &[[0.60, 2.55], [1.34, 2.55], [1.34, 3.6], [0.60, 3.6]]); p.t(BB, &[[0., 1.1], [0.04, 1.1], [0.04, 3.], [0., 3.]]); p.t(AA, &[[1.45, 2.38], [2.45, 2.66], [2.45, 2.80], [1.45, 2.52]]);
            p.s(AA, &[[-1.2, 1.3], [-1.05, 1.3], [0.9, 0.46], [0.6, 0.46]]); p.s(BB, &[[-0.95, 1.3], [-0.90, 1.3], [1.1, 0.46], [1.02, 0.46]]); p.s(AA, &[[1.9, 1.8], [3.6, 1.8], [3.6, 1.30], [2.3, 1.30]]); p.s(AA, &[[-5., 0.33], [-1.6, 0.45], [-1.6, 0.40], [-5., 0.30]]);
            p.seams(&Panels { cuts: &[[-3.4, 0., 0.4], [-2.3, 0., 0.6], [-1.5, 0.28, 0.7], [0.95, 0.10, 0.6], [2.0, 0.08, 0.6]], long: &[[[0.10, -3.9], [0.27, -2.1]], [[0.36, 0.95], [0.30, 2.6]], [[1.40, -0.2], [1.46, 2.6]], [[1.9, 0.7], [1.95, 2.7]]], hatch: &[[0.46, -0.5, 0.16, 0.4], [1.62, 0.75, 0.22, 0.42]], px: 0.98, pw: 0.35, pz: [-1.0, 3.3], pcuts: &[-0.55, 0.75, 1.75, 2.6], sy: 0.74, shatch: &[[0.35, 0.86, 0.42, 0.16]] });
            p.side(&p.m, |g, z| { text(g, "NOCTURNE", z(1.06), -0.80, 0.17, wt(14.)); text(g, "SABLE", z(-2.2), -0.40, 0.10, wt(12.)); text(g, "N-88", z(2.5), -0.55, 0.05, Ink { font: F2, ..w }); });
            p.small(&[("NOCTURNE", 1.92, 1.98, 0.085, Ink { white: true, track: 12., ..FINE }), ("NO STEP", 1.66, 0.42, 0.04, Ink { white: true, ..FINE }), ("PALLAS ICE", 0.98, 1.30, 0.07, Ink { white: true, track: 5., ..FINE })]);
        }
    }
}
/// the typefaces have to be there before anything is lettered
pub async fn lettering() { let f = get(&get(&web_sys::window().unwrap(), "document"), "fonts"); for s in [format!("700 40px {F}"), format!("600 40px {F2}")] { if let Err(e) = wait(call1(&f, "load", &s.into())).await { warn(&text(&e)); } } }
pub fn make_livery(g: &mut Gfx, id: &str) -> Tex { let p = Painter::new(); paint(id, &p); p.bake(g) }
/// ten cells of 128 x 256, each numeral fitted to 104 x 214 inside its cell so that small mips never touch a neighbour
pub fn digit_atlas(g: &mut Gfx) -> Tex {
    let p = Pen::new(1280., 256., false); p.put("fillStyle", "#000"); p.go("fillRect", &[0., 0., 1280., 256.]); p.put("fillStyle", "#fff"); p.put("font", format!("700 200px {F}")); p.put("textAlign", "left"); p.put("textBaseline", "alphabetic");
    let m: Vec<[f64; 4]> = (0..10).map(|d| { let m = call1(&p.g, "measureText", &d.to_string().into()); ["Right", "Left", "Ascent", "Descent"].map(|k| num(&m, &format!("actualBoundingBox{k}"))) }).collect(); let most = |f: &dyn Fn(&[f64; 4]) -> f64| m.iter().map(f).fold(f64::MIN, f64::max);
    let (w, h, lo) = (most(&|m| m[0] + m[1]), most(&|m| m[2] + m[3]), most(&|m| m[3])); for (i, m) in m.iter().enumerate() { p.go("save", &[]); p.go("translate", &[i as f64 * 128. + 64., 235.]); p.go("scale", &[104. / w, 214. / h]); call3(&p.g, "fillText", &i.to_string().into(), &(m[1] - (m[0] + m[1]) / 2.).into(), &(-lo).into()); p.go("restore", &[]); }
    let t = g.gpu.later(TexDesc::new(1280, 256, Fmt::Rgba8, Samp::EDGE.aniso(8)).mips()); g.gpu.picture(t, &p.c, 0); t
}

/// base, A, B (linear), how metallic the base coat is, the numeral's tone, a rival's number, the colour of the exhaust
#[derive(Clone, Copy, Debug)]
pub struct Pal { pub base: [f64; 3], pub a: [f64; 3], pub b: [f64; 3], pub metal: f64, pub num: [f64; 3], pub n: u32, pub flame: Option<[f64; 3]> }
fn pal(base: &str, a: &str, b: &str, metal: f64, num: &str, n: u32, flame: Option<[f64; 3]>) -> Pal { Pal { base: hex(base), a: hex(a), b: hex(b), metal, num: hex(num), n, flame } }
/// the works colours of a craft
pub fn palette(id: &str) -> Pal { match id {
    "kestrel" => pal("#e9e4d8", "#d9341a", "#152233", 0., "#152233", 0, None),
    "mantis" => pal("#c9d41c", "#f2f0e4", "#15181a", 0., "#15181a", 0, None),
    "ironwood" => pal("#0f4a4a", "#e8dcc0", "#c8371c", 0., "#e8dcc0", 0, Some([1., 0.45, 0.15])),
    _ => pal("#1b1d24", "#c9793f", "#49d6e0", 0.55, "#e6ddd0", 0, Some([0.62, 0.30, 1.])),
} }
pub const RIVALS: usize = 11;
pub fn rival_palette(i: usize) -> Pal { match i % RIVALS {
    0 => pal("#1d3f8f", "#f1efe6", "#e8a81c", 0., "#f1efe6", 14, None),
    1 => pal("#e07a12", "#1a1d22", "#f1ede0", 0., "#1a1d22", 31, Some([1., 0.42, 0.14])),
    2 => pal("#9aa3a8", "#b01c2e", "#1b2026", 0.7, "#1b2026", 5, None),
    3 => pal("#7a1230", "#e5c9a0", "#1b1216", 0.35, "#e5c9a0", 62, Some([1., 0.30, 0.34])),
    4 => pal("#f0efe9", "#1c6b52", "#c6a13a", 0., "#1c6b52", 18, Some([0.25, 1., 0.62])),
    5 => pal("#25282d", "#d81f45", "#e9e6de", 0.4, "#e9e6de", 90, Some([1., 0.42, 0.14])),
    6 => pal("#4fb2c4", "#f4f0e2", "#d8472a", 0., "#17303a", 44, None),
    7 => pal("#e3b713", "#1b2a55", "#f4f0e2", 0., "#1b2a55", 9, None),
    8 => pal("#583a78", "#e8e0d0", "#ef8a2a", 0.3, "#e8e0d0", 73, Some([0.75, 0.32, 1.])),
    9 => pal("#d9d4c6", "#2c3f63", "#d23d28", 0., "#2c3f63", 26, None),
    _ => pal("#3d4a34", "#d8cfae", "#d97a1e", 0.1, "#d8cfae", 52, Some([1., 0.48, 0.16])),
} }
