//! Everything the game fetches goes through here, so that the loading screen counts what has really arrived.
use crate::gfx::*;
use crate::gpu::*;
use crate::js::*;
use sim::mesh::{Mesh, Normals};
use sim::J;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use wasm_bindgen::prelude::*;

/// what is being waited for. Shared by all that load
#[derive(Clone, Default)]
pub struct Loader(Rc<State>);
#[derive(Default)]
struct State { /** bytes the title needs, and how many of them are here */ all: Cell<f64>, got: Cell<f64>, /** pictures on their way that the title needs */ open: Cell<u32>, /** a phone: big pictures come in at half their size */ small: Cell<bool>, failed: RefCell<Option<String>> }
const A: &str = "assets/";

async fn fetch(url: &str, late: bool, mut hear: impl FnMut(f64)) -> Result<Vec<u8>, String> {
    let w: JsValue = web_sys::window().unwrap().into(); let e = |e: JsValue| format!("{url}: {}", text(&e)); let r = wait(call2(&w, "fetch", &url.into(), &jo! { "priority": if late { "low" } else { "auto" } })).await.map_err(e)?; if !get(&r, "ok").is_truthy() { return Err(format!("{url} {}", num(&r, "status"))); }
    let q = call0(&get(&r, "body"), "getReader"); let mut o: Vec<u8> = vec![]; loop { let c = wait(call0(&q, "read")).await.map_err(e)?; if get(&c, "done").is_truthy() { return Ok(o); } let v: js_sys::Uint8Array = get(&c, "value").unchecked_into(); let n = o.len(); o.resize(n + v.length() as usize, 0); v.copy_to(&mut o[n..]); hear(v.length() as f64); }
}
/// how a picture is to be read as a texture
#[derive(Clone, Copy)]
pub struct Pic { pub srgb: bool, pub samp: Samp, pub mips: bool, pub late: bool }
impl Pic { pub fn new(samp: Samp) -> Pic { Pic { srgb: false, samp, mips: true, late: false } } pub fn srgb(self) -> Pic { Pic { srgb: true, ..self } } pub fn plain(self) -> Pic { Pic { mips: false, ..self } } pub fn late(self) -> Pic { Pic { late: true, ..self } } }

/// a big picture at half its size; a small one, or one the browser will not shrink, as it is
async fn half(i: JsValue) -> JsValue {
    let (w, h) = (num(&i, "width"), num(&i, "height")); if w.max(h) < 1500. { return i; }
    let r = wait(call2(&web_sys::window().unwrap(), "createImageBitmap", &i, &jo! { "resizeWidth": (w / 2.).round(), "resizeHeight": (h / 2.).round(), "resizeQuality": "medium", "premultiplyAlpha": "none", "colorSpaceConversion": "none" })).await;
    match r { Ok(s) if num(&s, "width") < w => { if get(&i, "close").is_function() { call0(&i, "close"); } s } _ => i }
}

impl Loader {
    /// on a phone the pictures at full size would take half a gigabyte, and the browser closes pages that take that much
    pub fn small(&self, on: bool) { self.0.small.set(on); }
    pub fn expect(&self, bytes: f64) { self.0.all.set(bytes); }
    /// 0..1: how much of it is here
    pub fn progress(&self) -> f64 { if self.0.all.get() == 0. { 0. } else { (self.0.got.get() / self.0.all.get()).min(1.) } }
    /// one file as bytes, under assets/. late: it is not needed for the title, so it gives way to everything else and is not counted
    pub async fn bytes(&self, url: &str, late: bool) -> Result<Vec<u8>, String> {
        let url = format!("{A}{url}"); let s = self.0.clone(); let hear = move |n: f64| if !late { s.got.set(s.got.get() + n) };
        match fetch(&url, late, hear.clone()).await { Ok(b) => Ok(b), Err(_) => { sleep(700).await; fetch(&url, late, hear).await } }      // one dropped connection among sixty files should not end the evening
    }
    pub async fn json(&self, url: &str) -> Result<J, String> { let b = self.bytes(url, false).await?; J::read(&b).map_err(|e| format!("{url}: {e}")) }
    /// a decoded picture; its first row is the first row in the file
    pub async fn picture(&self, url: &str, late: bool) -> Result<JsValue, String> {
        let b = self.bytes(url, late).await?; let kind = url.rsplit('.').next().unwrap().replace("jpg", "jpeg"); let blob = js_sys::Reflect::construct(&get(&web_sys::window().unwrap(), "Blob").unchecked_into::<js_sys::Function>(), &ja![ja![js_sys::Uint8Array::from(&b[..])], jo! { "type": format!("image/{kind}") }]).map_err(|e| text(&e))?;
        wait(call2(&web_sys::window().unwrap(), "createImageBitmap", &blob, &jo! { "premultiplyAlpha": "none", "colorSpaceConversion": "none" })).await.map_err(|e| format!("{url}: {}", text(&e)))
    }
    /// a picture's bytes, four to a pixel
    pub async fn pixels(&self, url: &str) -> Result<(u32, u32, Vec<u8>), String> {
        let i = self.picture(url, false).await?; let (w, h) = (num(&i, "width") as u32, num(&i, "height") as u32); let c = canvas(w, h); let g = call2(&c, "getContext", &"2d".into(), &jo! { "willReadFrequently": true, "colorSpace": "srgb" }); call3(&g, "drawImage", &i, &0.into(), &0.into());
        let d = js_sys::Reflect::apply(&get(&g, "getImageData").unchecked_into::<js_sys::Function>(), &g, &ja![0, 0, w, h]).map_err(|e| text(&e))?; let a: js_sys::Uint8ClampedArray = get(&d, "data").unchecked_into(); Ok((w, h, a.to_vec()))
    }
    /// a texture at once, its picture when it comes
    pub fn tex(&self, g: &mut Gfx, url: &str, p: Pic) -> Tex { self.layers(g, &[url], p, false) }
    /// several pictures of one size as one stack
    pub fn stack(&self, g: &mut Gfx, urls: &[&str], p: Pic) -> Tex { self.layers(g, urls, p, true) }
    fn layers(&self, g: &mut Gfx, urls: &[&str], p: Pic, array: bool) -> Tex {
        let fmt = if p.srgb { Fmt::Srgb8 } else { Fmt::Rgba8 }; let mut d = TexDesc::new(1, 1, fmt, p.samp); if p.mips { d = d.mips(); } if array { d = d.array(urls.len() as u32); } let t = g.gpu.later(d); let (s, inbox) = (self.clone(), g.inbox()); if !p.late { s.0.open.set(s.0.open.get() + 1); } let urls: Vec<String> = urls.iter().map(|u| u.to_string()).collect();
        wasm_bindgen_futures::spawn_local(async move {
            let mut l = vec![]; for u in &urls { match s.picture(u, p.late).await { Ok(i) => l.push(if s.0.small.get() && p.mips { half(i).await } else { i }), Err(e) => { warn(&e); *s.0.failed.borrow_mut() = Some(e); return; } } }
            inbox.put(move |g| { for (i, b) in l.iter().enumerate() { g.gpu.picture(t, b, i as u32); if get(b, "close").is_function() { call0(b, "close"); } } if !p.late { s.0.open.set(s.0.open.get() - 1); } });
        }); t
    }
    /// have all pictures arrived that are not late?
    pub fn done(&self) -> bool { self.0.open.get() == 0 }
    pub fn failed(&self) -> Option<String> { self.0.failed.borrow().clone() }
}
pub fn canvas(w: u32, h: u32) -> JsValue { let c = call1(&get(&web_sys::window().unwrap(), "document"), "createElement", &"canvas".into()); set(&c, "width", &w.into()); set(&c, "height", &h.into()); c }
pub async fn sleep(ms: i32) { let p = js_sys::Promise::new(&mut |ok, _| { call2(&web_sys::window().unwrap(), "setTimeout", &ok, &ms.into()); }); let _ = wait(p.into()).await; }
/// a moment for the page to draw itself; does not stop when the tab is in the background
pub async fn breath() { let w: JsValue = web_sys::window().unwrap().into(); let p = js_sys::Promise::new(&mut |ok, _| { call1(&w, "requestAnimationFrame", &ok); call2(&w, "setTimeout", &ok, &120.into()); }); let _ = wait(p.into()).await; }
/// zlib, with the unpacked size in front
pub fn inflate(b: &[u8]) -> Vec<u8> { sim::inflate::inflate(&b[4..], u32::from_le_bytes(b[..4].try_into().unwrap()) as usize).expect("a pack that does not unpack") }
/// zlib, by the browser, away from the main thread where it can
pub async fn inflate_raw(b: &[u8]) -> Result<Vec<u8>, String> {
    let w: JsValue = web_sys::window().unwrap().into(); let c = |n: &str, a: &JsValue| js_sys::Reflect::construct(&get(&w, n).unchecked_into::<js_sys::Function>(), a.unchecked_ref::<js_sys::Array>()).map_err(|e| text(&e)); let blob = c("Blob", &ja![ja![js_sys::Uint8Array::from(b)]])?; let s = call1(&call0(&blob, "stream"), "pipeThrough", &c("DecompressionStream", &ja!["deflate"])?);
    let r = c("Response", &ja![s])?; let a = wait(call0(&r, "arrayBuffer")).await.map_err(|e| text(&e))?; Ok(js_sys::Uint8Array::new(&a).to_vec())
}
/// mesh m out of the pack it lies in
pub async fn mesh(m: &J, pack: &[u8]) -> Result<Mesh, String> { let b = inflate_raw(pack.get(m["off"].u()..m["off"].u() + m["len"].u()).ok_or("a pack that is too short")?).await?; sim::mesh::decode(m["nv"].u(), m["ni"].u(), m["n16"].b(), m["w"].b(), &b).ok_or_else(|| "a mesh that is too short".into()) }
/// it fills the unit box: the node it is drawn with carries its real size
pub fn shape(m: Mesh) -> Shape { shape_as(m, "normal") }
/// …with its normals, and the weight that is their fourth number, under these names
pub fn shape_as(m: Mesh, nor: &str) -> Shape {
    let s = Shape::new().raw("position", 4, Kind::U16N, &m.pos.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>()); let s = match &m.nor { Normals::I8(n) => s.raw(nor, 4, Kind::I8N, &n.iter().map(|x| *x as u8).collect::<Vec<u8>>()), Normals::I16(n) => s.raw(nor, 4, Kind::I16N, &n.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>()) };
    s.raw("color", 4, Kind::U8N, &m.col).index(m.idx).sphere(m3::V3::all(0.5), 3f64.sqrt() / 2.)
}
pub fn packed(g: &mut Gfx, m: Mesh) -> Geo { g.geo(shape(m)) }
/// a log-encoded picture as half floats in linear light, so that filtering happens there
pub fn to_half(px: &[u8], a: f64, m: f64) -> Vec<u8> {
    let k = (1. + a * m).log2(); let lut: Vec<u16> = (0..256).map(|i| m3::half((2f64.powf(i as f64 / 255. * k) - 1.) / a)).collect(); let mut o = Vec::with_capacity(px.len() * 2);
    for q in px.chunks_exact(4) { for c in [lut[q[0] as usize], lut[q[1] as usize], lut[q[2] as usize], 15360] { o.extend_from_slice(&c.to_le_bytes()); } } o
}
/// a texture of numbers
pub fn half_bytes(v: impl Iterator<Item = f64>) -> Vec<u8> { v.flat_map(|x| m3::half(x).to_le_bytes()).collect() }
pub fn f32_bytes(v: &[f32]) -> Vec<u8> { v.iter().flat_map(|x| x.to_le_bytes()).collect() }
