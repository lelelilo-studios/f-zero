//! A bare harness for the picture tests: the world, a camera one can put anywhere, one frame at a time.
use crate::gfx::*;
use crate::js::*;
use crate::load::*;
use crate::pipeline::*;
use crate::world::{self, saltglass::Saltglass};
use m3::*;
use sim::{Line, Track};
use std::cell::RefCell;
use std::sync::Arc;
use wasm_bindgen::prelude::*;

pub struct Dev { g: Gfx, p: Pipeline, w: Box<dyn World>, t: f64 }
thread_local!(static DEV: RefCell<Option<Dev>> = const { RefCell::new(None) });
#[wasm_bindgen]
pub async fn dev(q: String, w: u32, h: u32) -> Result<(), JsValue> {
    console_panic(); let t0 = now(); let doc = web_sys::window().unwrap().document().unwrap(); let c: web_sys::HtmlCanvasElement = doc.get_element_by_id("c").unwrap().unchecked_into(); c.set_width(w); c.set_height(h); let l = Loader::default();
    let gpu = crate::gpu::open(&c, std::mem::size_of::<crate::frame::U>() as u32).await?; let mut g = Gfx::new(gpu); log(&format!("card {} at {:.0} ms", g.gpu.card, now() - t0));
    let r = wait(call1(&web_sys::window().unwrap(), "fetch", &"pkg/saltglass.shaders".into())).await?; let b = js_sys::Uint8Array::new(&wait(call0(&r, "arrayBuffer")).await?).to_vec(); g.gpu.pack(&inflate(&b)); g.notes = Some(Default::default()); world::defaults(&mut g); world::noise(&mut g); // "high,aniso=1,msaa=1": a tier with something changed, to see what it costs
    let mut parts = q.split(','); let mut k = quality(parts.next().unwrap()); for x in parts { let (n, v) = x.split_once('=').unwrap_or((x, "1")); let v: f64 = v.parse().unwrap_or(1.); match n { "aniso" => k.aniso = v as u8, "msaa" => k.msaa = v as u32, "shadow" => k.shadow = (v as u32, v as u32 / 4), "near" => k.near = v as u32, "refl" => k.refl = v, "scale" => k.scale = v, "lite" => k.lite = v > 0., "foliage" => k.foliage = v, _ => warn(&format!("no {n}")) } } let mut p = Pipeline::new(&mut g, k); p.size(&mut g, w, h);
    let track = Arc::new(Track::parse(std::str::from_utf8(&l.bytes("track.json", false).await?).unwrap())?); let line = Arc::new(Line::new(&track)); let t1 = now(); let mut w = Saltglass::load(&mut g, &mut p, &l, &track, &line).await?; log(&format!("built in {:.0} ms", now() - t1)); let s = g.scene; p.warm(&mut g, s, false); p.warm(&mut g, s, true); w.rest(&mut g, &mut p); log(&format!("asked for {} pipelines at {:.0} ms", g.gpu.asked, now() - t0)); while !(g.settled() && l.done()) { g.pump(); if let Some(e) = l.failed() { return Err(e.into()); } breath().await; } g.pump(); log(&format!("ready at {:.0} ms", now() - t0)); g.run_bakes();
    DEV.with(|d| *d.borrow_mut() = Some(Dev { g, p, w: Box::new(w), t: 0. })); Ok(())
}
#[wasm_bindgen]
pub fn dev_view(p: &[f64], look: &[f64], fov: f64) { DEV.with(|d| { let mut d = d.borrow_mut(); let d = d.as_mut().unwrap(); d.p.cam.pos = p.into(); d.p.cam.up = UP; d.p.cam.fov = fov; d.p.cam.look_at(look.into()); d.p.first = true; }) }
#[wasm_bindgen]
pub fn dev_frame(dt: f64) { DEV.with(|d| { let mut d = d.borrow_mut(); let Dev { g, p, w, t } = d.as_mut().unwrap(); g.pump(); *t += dt; let f = p.cam.pos; g.stats = Stats::default(); p.render(g, &mut **w, dt, *t, f, 0.); log(&format!("{:?}", g.stats)); }) }
/// a still: the eye at p looking at l, `up` its up, near f, which lies s metres along the road; `n` frames from t on
#[wasm_bindgen]
pub fn dev_still(p: &[f64], l: &[f64], up: &[f64], fov: f64, f: &[f64], s: f64, t: f64, n: u32) { DEV.with(|d| { let mut d = d.borrow_mut(); let d = d.as_mut().unwrap(); let c = &mut d.p.cam; c.pos = p.into(); c.up = up.into(); c.fov = fov; c.look_at(l.into()); d.p.first = true; for i in 0..n { d.g.pump(); d.g.stats = Stats::default(); d.p.render(&mut d.g, &mut *d.w, 1. / 60., t + i as f64 / 60., f.into(), s); } log(&format!("{:?}", d.g.stats)); }) }
/// every mesh of the world in numbers: `Gfx::inventory`
#[wasm_bindgen]
pub fn dev_inventory() -> String { DEV.with(|d| d.borrow_mut().as_mut().unwrap().g.inventory()) }
fn console_panic() { std::panic::set_hook(Box::new(|i| { web_sys::console::error_1(&i.to_string().into()); })); }
/// the mean, least and greatest of each channel, and how many are not numbers: of a step, or of a texture the materials share
#[wasm_bindgen]
pub async fn dev_read(n: String) -> Result<String, JsValue> {
    let r = DEV.with(|d| { let d = d.borrow(); let d = d.as_ref().unwrap(); let t = if let Some(n) = n.strip_prefix('@') { d.g.pic_of(SH, n).expect("no such texture") } else { d.p.step(&n) }; d.g.gpu.read(t) }); let (w, h, v) = r.await?; let c = v.len() / (w * h) as usize; let mut o = format!("{n} {w}x{h}:");
    for k in 0..c { let (mut s, mut a, mut b, mut bad) = (0f64, f32::MAX, f32::MIN, 0); for x in v.iter().skip(k).step_by(c) { if x.is_finite() { s += *x as f64; a = a.min(*x); b = b.max(*x); } else { bad += 1; } } o += &format!(" [{:.4} {a:.4}..{b:.4} bad {bad}]", s / (w * h) as f64); } Ok(o)
}
