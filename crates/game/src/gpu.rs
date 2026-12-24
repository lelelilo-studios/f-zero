//! The graphics device and everything that lives on it: textures, samplers, programs out of the shader pack, pipelines.
//!
//! Pictures drawn off screen are kept bottom row first, as in WebGL: the vertex shaders' epilogue turns y over (`override flip`), so texture coordinates,
//! gl_FragCoord and derivatives in the shaders mean what they always meant. Only what goes to the screen is drawn the right way up.
use crate::js::*;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use web_sys::*;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Fmt { R8, Rg8, Rgba8, Srgb8, R16F, Rg16F, Rgba16F, R32F, Rgba32F, Depth, Bgra8 }
impl Fmt {
    pub fn name(self) -> &'static str {
        match self { Fmt::R8 => "r8unorm", Fmt::Rg8 => "rg8unorm", Fmt::Rgba8 => "rgba8unorm", Fmt::Srgb8 => "rgba8unorm-srgb", Fmt::R16F => "r16float", Fmt::Rg16F => "rg16float", Fmt::Rgba16F => "rgba16float", Fmt::R32F => "r32float", Fmt::Rgba32F => "rgba32float", Fmt::Depth => "depth24plus", Fmt::Bgra8 => "bgra8unorm" }
    }
    pub fn bytes(self) -> u32 {
        match self { Fmt::R8 => 1, Fmt::Rg8 | Fmt::R16F => 2, Fmt::Rgba16F => 8, Fmt::Rgba32F => 16, _ => 4 }
    }
}
/// how a texture is read
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Samp { pub wrap_s: bool, pub wrap_t: bool, pub linear: bool, pub mip_linear: bool, pub aniso: u8, pub compare: bool }
impl Samp {
    /// linear, held at the edge
    pub const EDGE: Samp = Samp { wrap_s: false, wrap_t: false, linear: true, mip_linear: true, aniso: 1, compare: false };
    pub const REPEAT: Samp = Samp { wrap_s: true, wrap_t: true, ..Samp::EDGE };
    pub const NEAREST: Samp = Samp { linear: false, mip_linear: false, ..Samp::EDGE };
    /// a depth map that answers "is this lit?"
    pub const SHADOW: Samp = Samp { compare: true, ..Samp::EDGE };
    pub const fn aniso(self, a: u8) -> Samp { Samp { aniso: a, ..self } }
    pub const fn wrap_s_only(self) -> Samp { Samp { wrap_s: true, wrap_t: false, ..self } }
}
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Tex(pub u32);
impl Tex { pub const SCREEN: Tex = Tex(0); /** one white pixel: stands in for a picture that is still on its way */ pub const WHITE: Tex = Tex(1); }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dim { D2, Array, D3 }
#[derive(Clone, Copy, Debug)]
pub struct TexDesc { pub w: u32, pub h: u32, pub layers: u32, pub fmt: Fmt, pub mips: bool, pub samples: u32, pub dim: Dim, pub samp: Samp, pub target: bool }
impl TexDesc {
    pub fn new(w: u32, h: u32, fmt: Fmt, samp: Samp) -> TexDesc { TexDesc { w, h, layers: 1, fmt, mips: false, samples: 1, dim: Dim::D2, samp, target: false } }
    pub fn target(w: u32, h: u32, fmt: Fmt, samp: Samp) -> TexDesc { TexDesc { target: true, ..TexDesc::new(w, h, fmt, samp) } }
    pub fn mips(self) -> TexDesc { TexDesc { mips: true, ..self } }
    pub fn samples(self, n: u32) -> TexDesc { TexDesc { samples: n, ..self } }
    pub fn array(self, n: u32) -> TexDesc { TexDesc { layers: n, dim: Dim::Array, ..self } }
    pub fn deep(self, n: u32) -> TexDesc { TexDesc { layers: n, dim: Dim::D3, ..self } }
    /// what it takes on the card
    pub fn total(&self) -> usize { let (mut n, mut w, mut h, mut l) = (0, self.w as usize, self.h as usize, self.layers as usize); for _ in 0..self.levels() { n += w * h * l; w = (w / 2).max(1); h = (h / 2).max(1); if self.dim == Dim::D3 { l = (l / 2).max(1); } } n * self.fmt.bytes() as usize * self.samples as usize }
    pub fn levels(&self) -> u32 { if self.mips { 32 - self.w.max(self.h).max(if self.dim == Dim::D3 { self.layers } else { 1 }).leading_zeros() } else { 1 } }
}
pub struct TexD { pub d: TexDesc, pub tex: Option<GpuTexture>, pub view: Option<GpuTextureView>, pub samp: GpuSampler, /** goes up whenever the texture behind the number is another one */ pub ver: u32, pub real: bool }

/// how a program is drawn; from the shader file, and a module may change it
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct State { /** 0 both sides, 1 no backs, 2 no fronts */ pub cull: u8, pub blend: Option<[u8; 4]>, pub transparent: bool, pub depth_test: bool, pub depth_write: bool, pub less_equal: bool, pub a2c: bool, pub color_write: bool, pub offset: (i16, i16) }
impl Default for State { fn default() -> State { State { cull: 1, blend: None, transparent: false, depth_test: true, depth_write: true, less_equal: true, a2c: false, color_write: true, offset: (0, 0) } } }
pub const NIL: u8 = 0;
pub const ONE: u8 = 1;
pub const SRC_ALPHA: u8 = 4;
pub const ONE_MINUS_SRC_ALPHA: u8 = 5;
const FACTOR: [&str; 10] = ["zero", "one", "src", "one-minus-src", "src-alpha", "one-minus-src-alpha", "dst-alpha", "one-minus-dst-alpha", "dst", "one-minus-dst"];
impl State {
    fn parse(s: &str) -> State {
        let mut o = State::default();
        for w in s.split_whitespace() {
            let (k, v) = w.split_once('=').unwrap_or((w, ""));
            match k {
                "cull" => o.cull = match v { "none" => 0, "front" => 2, _ => 1 },
                "transparent" => o.transparent = true,
                "blend" => { let mut f = [0; 4]; for (i, n) in v.split(',').enumerate() { f[i] = FACTOR.iter().position(|q| *q == n.replace('_', "-")).expect(n) as u8; } o.blend = Some(f) }
                "depth_test" => o.depth_test = v != "0",
                "depth_write" => o.depth_write = v != "0",
                "a2c" => o.a2c = true,
                "color_write" => o.color_write = v != "0",
                "offset" => { let (a, b) = v.split_once(',').unwrap(); o.offset = (a.parse().unwrap(), b.parse().unwrap()) }
                k => panic!("state {k}"),
            }
        }
        o
    }
}

/// where a value goes in a program's block, in 32-bit words
#[derive(Clone, Debug)]
pub struct Field { pub name: String, pub int: bool, pub comps: u8, /** columns times elements */ pub n: u16, pub step: u8, pub off: u16 }
#[derive(Clone, Debug)]
pub struct Slot { pub name: String, pub kind: u8, pub bind: u32, pub samp: u32 }
#[derive(Clone, Debug)]
pub struct Attr { pub name: String, pub comps: u8, pub cols: u8, pub loc: u32 }
struct Source { state: State, size: u32, frame: bool, obj: bool, fields: Vec<Field>, slots: Vec<Slot>, attrs: Vec<Attr>, vs: Vec<u32>, fs: Vec<u32> }
pub struct Program { pub name: String, pub state: State, pub size: u32, pub obj: bool, pub fields: Vec<Field>, pub slots: Vec<Slot>, pub attrs: Vec<Attr>, vs: GpuShaderModule, fs: GpuShaderModule, pub group1: GpuBindGroupLayout, layout: GpuPipelineLayout }

/// what a pipeline draws into
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Into_ { pub color: [Option<Fmt>; 4], pub depth: bool, pub samples: u8, pub screen: bool }
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct PipeKey { pub prog: u32, pub shape: u32, pub state: State, pub into: Into_, /** the object is mirrored, so its faces wind the other way */ pub mirror: bool }
pub struct Pipe { pub ready: Rc<RefCell<Option<GpuRenderPipeline>>>, /** which of the shape's buffers go in which slot; 255: the buffer of zeros */ pub bufs: Vec<u8> }

/// one vertex buffer's worth of attributes, as pipelines see it
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct BufShape { pub stride: u32, pub instanced: bool, pub attrs: Vec<(String, &'static str, u32)> }

pub struct Gpu {
    pub dev: GpuDevice, pub queue: GpuQueue, ctx: GpuCanvasContext, pub card: String, pub screen_fmt: Fmt,
    pub align: u32, pub max_size: u32,
    pub texs: Vec<TexD>, free: Vec<u32>, samps: HashMap<Samp, GpuSampler>,
    chunks: Vec<String>, sources: HashMap<String, Source>,
    pub progs: Vec<Program>, by_name: HashMap<String, u32>,
    group0: GpuBindGroupLayout, group2: GpuBindGroupLayout, pub empty: GpuBindGroupLayout, pub empty_group: GpuBindGroup,
    pub shapes: Vec<Vec<BufShape>>, shape_ids: HashMap<Vec<BufShape>, u32>,
    pipes: HashMap<PipeKey, u32>, pub pipe: Vec<Pipe>, pub pending: Rc<RefCell<u32>>, pub asked: u32,
    mip_mod: GpuShaderModule, mip_pipes: HashMap<Fmt, GpuRenderPipeline>, mip_samp: GpuSampler,
    pub frame_size: u32, /** a phone: painted pictures at half their size */ pub small: bool,
    /// a shader this browser could not build: what is on the screen lacks something
    pub bad: Rc<Cell<bool>>,
}
const VERT: u32 = 1;
const FRAG: u32 = 2;

/// every four pixels as one
fn halved(b: &[u8], w: usize, h: usize) -> Vec<u8> {
    let mut o = Vec::with_capacity(w * h); for y in (0..h & !1).step_by(2) { let (p, q) = (&b[y * w * 4..][..w * 4], &b[(y + 1) * w * 4..][..w * 4]); for (p, q) in p.chunks_exact(8).zip(q.chunks_exact(8)) { for c in 0..4 { o.push(((p[c] as u32 + p[c + 4] as u32 + q[c] as u32 + q[c + 4] as u32 + 2) / 4) as u8); } } } o
}
/// ask the browser for a device; the error says why there is none, in words for the player
/// plain: nothing but what every device must have (the test tools: how a modest phone sees it)
pub async fn open(canvas: &HtmlCanvasElement, frame_size: u32, plain: bool) -> Result<Gpu, String> {
    let nav = get(&window().unwrap().into(), "navigator"); let gpu = get(&nav, "gpu");
    if gpu.is_undefined() || gpu.is_null() { return Err("no-webgpu".into()); }
    let gpu: web_sys::Gpu = gpu.unchecked_into();
    let ask = |o: js_sys::Object| wait(gpu.request_adapter_with_options(o.unchecked_ref()).into());
    let mut a = ask(jo! { "powerPreference": "high-performance" }).await.unwrap_or(JsValue::NULL);
    if a.is_null() || a.is_undefined() { a = ask(jo! {}).await.unwrap_or(JsValue::NULL); }
    if a.is_null() || a.is_undefined() { return Err("no-adapter".into()); }
    let ad: GpuAdapter = a.unchecked_into(); let has = |f: &str| -> bool { call1(&get(&ad, "features"), "has", &f.into()).as_bool().unwrap_or(false) };
    let feats = js_sys::Array::new(); for f in ["float32-filterable"] { if !plain && has(f) { feats.push(&f.into()); } }
    let lim = get(&ad, "limits"); let l = |k: &str| get(&lim, k).as_f64().unwrap_or(0.);
    let want = jo! { "maxTextureDimension2D": l("maxTextureDimension2D").min(8192.), "maxBufferSize": l("maxBufferSize").min(1024. * 1024. * 1024.) };
    let dev: GpuDevice = wait(ad.request_device_with_descriptor(jo! { "requiredFeatures": &feats, "requiredLimits": &want }.unchecked_ref()).into()).await.map_err(|e| format!("no-device: {}", text(&e)))?.unchecked_into();
    let info = get(&ad, "info"); let s = |k: &str| get(&info, k).as_string().unwrap_or_default(); let card = [s("vendor"), s("architecture"), s("device"), s("description")].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" ");
    let ctx: GpuCanvasContext = canvas.get_context("webgpu").ok().flatten().ok_or("no-context")?.unchecked_into();
    let screen_fmt = if gpu.get_preferred_canvas_format() == GpuTextureFormat::Bgra8unorm { Fmt::Bgra8 } else { Fmt::Rgba8 };
    call1(&ctx, "configure", &jo! { "device": &dev, "format": screen_fmt.name(), "alphaMode": "opaque" });
    let on = Closure::<dyn FnMut(JsValue)>::new(|e: JsValue| { let m = text(&get(&get(&e, "error"), "message")); set(&window().unwrap(), "__gpu_errors", &JsValue::from(get(&window().unwrap(), "__gpu_errors").as_f64().unwrap_or(0.) + 1.)); console::error_1(&format!("WebGPU: {m}").into()); });
    set(&dev, "onuncapturederror", on.as_ref()); on.forget();
    { let l = get(&dev, "lost"); wasm_bindgen_futures::spawn_local(async move { if let Ok(i) = wait(l).await { set(&window().unwrap(), "__gpu_lost", &JsValue::TRUE); if text(&get(&i, "reason")) != "destroyed" { if let Ok(e) = Event::new("gpulost") { let _ = window().unwrap().dispatch_event(&e); } } console::error_1(&format!("device lost: {} {}", text(&get(&i, "reason")), text(&get(&i, "message"))).into()); } }); }
    let layout = |e: js_sys::Array| -> GpuBindGroupLayout { call1(&dev, "createBindGroupLayout", &jo! { "entries": &e }).unchecked_into() };
    let dynamic = |vis: u32, size: u32| ja![jo! { "binding": 0, "visibility": vis, "buffer": jo! { "type": "uniform", "hasDynamicOffset": true, "minBindingSize": size } }];
    let (group0, group2, empty) = (layout(dynamic(VERT | FRAG, frame_size)), layout(dynamic(VERT | FRAG, 64)), layout(js_sys::Array::new()));
    let empty_group: GpuBindGroup = call1(&dev, "createBindGroup", &jo! { "layout": &empty, "entries": js_sys::Array::new() }).unchecked_into();
    let mip_mod: GpuShaderModule = call1(&dev, "createShaderModule", &jo! { "code": "@group(0) @binding(0) var t: texture_2d<f32>; @group(0) @binding(1) var s: sampler; struct O { @builtin(position) p: vec4f, @location(0) u: vec2f } @vertex fn vs(@builtin(vertex_index) i: u32) -> O { let q = vec2f(f32((i << 1u) & 2u), f32(i & 2u)); return O(vec4f(q * 2.0 - 1.0, 0.0, 1.0), vec2f(q.x, 1.0 - q.y)); } @fragment fn fs(o: O) -> @location(0) vec4f { return textureSampleLevel(t, s, o.u, 0.0); }" }).unchecked_into();
    let mip_samp: GpuSampler = call1(&dev, "createSampler", &jo! { "minFilter": "linear", "magFilter": "linear" }).unchecked_into();
    let dl = get(&dev, "limits"); let d = |k: &str| get(&dl, k).as_f64().unwrap_or(0.) as u32;
    let mut g = Gpu { queue: dev.queue(), ctx, card, screen_fmt, align: d("minUniformBufferOffsetAlignment").max(256), max_size: d("maxTextureDimension2D"), texs: vec![], free: vec![], samps: HashMap::new(), chunks: vec![], sources: HashMap::new(), progs: vec![], by_name: HashMap::new(), group0, group2, empty, empty_group, shapes: vec![], shape_ids: HashMap::new(), pipes: HashMap::new(), pipe: vec![], pending: Rc::new(RefCell::new(0)), asked: 0, mip_mod, mip_pipes: HashMap::new(), mip_samp, frame_size, small: false, bad: Rc::default(), dev };
    let samp = g.sampler(Samp::EDGE); g.texs.push(TexD { d: TexDesc::target(1, 1, screen_fmt, Samp::EDGE), tex: None, view: None, samp, ver: 1, real: true });
    g.texture(TexDesc::new(1, 1, Fmt::Rgba8, Samp::EDGE), Some(&[255; 4]));
    Ok(g)
}

impl Gpu {
    // ---- textures
    pub fn sampler(&mut self, s: Samp) -> GpuSampler {
        let dev = &self.dev;
        self.samps.entry(s).or_insert_with(|| {
            let (f, m, w) = (|b| if b { "linear" } else { "nearest" }, s.linear, |b| if b { "repeat" } else { "clamp-to-edge" });
            let o = jo! { "addressModeU": w(s.wrap_s), "addressModeV": w(s.wrap_t), "addressModeW": w(s.wrap_s), "magFilter": f(m), "minFilter": f(m), "mipmapFilter": f(s.mip_linear) };
            if s.aniso > 1 && m && s.mip_linear { set(&o, "maxAnisotropy", &s.aniso.into()); }
            if s.compare { set(&o, "compare", &"less-equal".into()); }
            call1(dev, "createSampler", &o).unchecked_into()
        }).clone()
    }
    fn make(&self, d: &TexDesc) -> (GpuTexture, GpuTextureView) {
        let usage = 4 /* binding */ | 2 /* copy dst */ | if d.target || d.mips || d.dim != Dim::D3 && matches!(d.fmt, Fmt::Rgba8 | Fmt::Srgb8 | Fmt::R8 | Fmt::Rgba16F) { 16 /* attachment */ } else { 0 } | if d.target && d.samples == 1 && d.fmt != Fmt::Depth { 1 /* copy src */ } else { 0 };
        let usage = if d.samples > 1 || d.fmt == Fmt::Depth { 4 | 16 } else { usage };
        let t: GpuTexture = call1(&self.dev, "createTexture", &jo! { "size": ja![d.w, d.h, d.layers], "format": d.fmt.name(), "mipLevelCount": d.levels(), "sampleCount": d.samples, "dimension": if d.dim == Dim::D3 { "3d" } else { "2d" }, "usage": usage }).unchecked_into();
        let v = call1(&t, "createView", &jo! { "dimension": match d.dim { Dim::D2 => "2d", Dim::Array => "2d-array", Dim::D3 => "3d" } }).unchecked_into();
        (t, v)
    }
    /// a new texture, with its first level (all layers one after another) if there is data
    pub fn texture(&mut self, d: TexDesc, data: Option<&[u8]>) -> Tex {
        let shrunk; let (d, data) = match data { Some(b) if self.small && d.mips && d.fmt == Fmt::Rgba8 && d.dim == Dim::D2 && d.w.min(d.h) >= 2048 => { shrunk = halved(b, d.w as usize, d.h as usize); (TexDesc { w: d.w / 2, h: d.h / 2, ..d }, Some(&shrunk[..])) } o => (d, o) };
        let (t, v) = self.make(&d); let samp = self.sampler(d.samp);
        let q = TexD { d, tex: Some(t), view: Some(v), samp, ver: 1, real: true };
        let id = if let Some(i) = self.free.pop() { let ver = self.texs[i as usize].ver + 1; self.texs[i as usize] = TexD { ver, ..q }; Tex(i) } else { self.texs.push(q); Tex(self.texs.len() as u32 - 1) };
        if let Some(b) = data { self.write(id, 0, b); if d.mips { self.mipmaps_now(id); } }
        id
    }
    /// a number for a texture that comes later; until then it is one white pixel
    pub fn later(&mut self, d: TexDesc) -> Tex {
        let id = self.texture(TexDesc { w: 1, h: 1, mips: false, ..d }, Some(&vec![255; (d.fmt.bytes() * d.layers) as usize])); self.texs[id.0 as usize].real = false; self.texs[id.0 as usize].d.mips = d.mips; id
    }
    /// another size, or the real thing in place of the stand-in; everything that uses the number goes on doing so
    pub fn remake(&mut self, id: Tex, d: TexDesc) {
        let (t, v) = self.make(&d); let samp = self.sampler(d.samp); let q = &mut self.texs[id.0 as usize]; if let Some(o) = q.tex.take() { o.destroy(); }
        *q = TexD { d, tex: Some(t), view: Some(v), samp, ver: q.ver + 1, real: true };
    }
    pub fn drop_tex(&mut self, id: Tex) { if id.0 < 2 { return; } let q = &mut self.texs[id.0 as usize]; if let Some(o) = q.tex.take() { o.destroy(); q.view = None; q.ver += 1; self.free.push(id.0); } }
    /// one mip level, all its layers
    pub fn write(&self, id: Tex, level: u32, data: &[u8]) {
        let q = &self.texs[id.0 as usize]; let d = &q.d; let (w, h) = ((d.w >> level).max(1), (d.h >> level).max(1)); let l = if d.dim == Dim::D3 { (d.layers >> level).max(1) } else { d.layers };
        assert_eq!(data.len() as u32, w * h * l * d.fmt.bytes(), "texture data for {w}x{h}x{l} {:?}", d.fmt);
        self.queue.write_texture_with_u8_slice_and_gpu_extent_3d_dict(jo! { "texture": q.tex.as_ref().unwrap(), "mipLevel": level }.unchecked_ref(), data, jo! { "bytesPerRow": w * d.fmt.bytes(), "rowsPerImage": h }.unchecked_ref(), jo! { "width": w, "height": h, "depthOrArrayLayers": l }.unchecked_ref()).unwrap();
    }
    /// a decoded picture (ImageBitmap or canvas) into a texture made for its size
    pub fn picture(&mut self, id: Tex, img: &JsValue, layer: u32) {
        let (w, h) = (get(img, "width").as_f64().unwrap() as u32, get(img, "height").as_f64().unwrap() as u32); let d = self.texs[id.0 as usize].d;
        if d.w != w || d.h != h || !self.texs[id.0 as usize].real { self.remake(id, TexDesc { w, h, ..d }); }
        let q = &self.texs[id.0 as usize];
        call3(&self.queue, "copyExternalImageToTexture", &jo! { "source": img }, &jo! { "texture": q.tex.as_ref().unwrap(), "origin": ja![0, 0, layer], "premultipliedAlpha": false }, &ja![w, h]);
        if d.mips && layer + 1 == d.layers { self.mipmaps_now(id); }
    }
    pub fn mipmaps_now(&mut self, id: Tex) { let e = self.dev.create_command_encoder(); self.mipmaps(id, &e); let b = call0(&e, "finish"); self.queue.submit(&[b.unchecked_into::<GpuCommandBuffer>()]); }
    pub fn mipmaps(&mut self, id: Tex, e: &GpuCommandEncoder) {
        let d = self.texs[id.0 as usize].d; if d.levels() < 2 { return; }
        if !self.mip_pipes.contains_key(&d.fmt) { let p = call1(&self.dev, "createRenderPipeline", &jo! { "layout": "auto", "vertex": jo! { "module": &self.mip_mod, "entryPoint": "vs" }, "fragment": jo! { "module": &self.mip_mod, "entryPoint": "fs", "targets": ja![jo! { "format": d.fmt.name() }] } }).unchecked_into(); self.mip_pipes.insert(d.fmt, p); }
        let p = &self.mip_pipes[&d.fmt]; let layout = call1(p, "getBindGroupLayout", &0.into()); let t = self.texs[id.0 as usize].tex.as_ref().unwrap();
        for l in 0..d.layers { let view = |m: u32| call1(t, "createView", &jo! { "dimension": "2d", "baseMipLevel": m, "mipLevelCount": 1, "baseArrayLayer": l, "arrayLayerCount": 1 }); let mut src = view(0);
            for m in 1..d.levels() { let dst = view(m); let b: GpuBindGroup = call1(&self.dev, "createBindGroup", &jo! { "layout": &layout, "entries": ja![jo! { "binding": 0, "resource": &src }, jo! { "binding": 1, "resource": &self.mip_samp }] }).unchecked_into();
                let r = e.begin_render_pass(jo! { "colorAttachments": ja![jo! { "view": &dst, "loadOp": "clear", "storeOp": "store" }] }.unchecked_ref()).unwrap(); r.set_pipeline(p); r.set_bind_group(0, Some(&b)); r.draw(3); r.end(); src = dst; } }
    }
    pub fn screen_size(&mut self, w: u32, h: u32) { self.texs[0].d.w = w; self.texs[0].d.h = h; }
    pub fn screen_view(&self) -> GpuTextureView { call0(&call0(&self.ctx, "getCurrentTexture"), "createView").unchecked_into() }
    /// one layer or slice of one level, to draw into
    pub fn view_of(&self, id: Tex, layer: u32, level: u32) -> GpuTextureView {
        let q = &self.texs[id.0 as usize]; if q.d.layers == 1 && q.d.levels() == 1 { return q.view.clone().unwrap(); }
        let o = jo! { "baseMipLevel": level, "mipLevelCount": 1 }; if q.d.dim == Dim::D3 { set(&o, "dimension", &"3d".into()); } else { set(&o, "dimension", &"2d".into()); set(&o, "baseArrayLayer", &layer.into()); set(&o, "arrayLayerCount", &1.into()); }
        call1(q.tex.as_ref().unwrap(), "createView", &o).unchecked_into()
    }

    pub fn group0(&self) -> &GpuBindGroupLayout { &self.group0 }
    pub fn group2(&self) -> &GpuBindGroupLayout { &self.group2 }

    /// what is in a picture that was drawn (level 0, first layer), as numbers. For the tests
    pub fn read(&self, id: Tex) -> impl Future<Output = Result<(u32, u32, Vec<f32>), String>> + use<> {
        let q = &self.texs[id.0 as usize]; let d = q.d; let n = d.fmt.bytes(); let row = (d.w * n).next_multiple_of(256); let b: GpuBuffer = call1(&self.dev, "createBuffer", &jo! { "size": row * d.h, "usage": 9 }).unchecked_into(); let e = self.dev.create_command_encoder();
        call3(&e, "copyTextureToBuffer", &jo! { "texture": q.tex.as_ref().unwrap() }, &jo! { "buffer": &b, "bytesPerRow": row }, &ja![d.w, d.h, 1]); self.queue.submit(&[call0(&e, "finish").unchecked_into::<GpuCommandBuffer>()]);
        async move {
            wait(call1(&b, "mapAsync", &1.into())).await.map_err(|e| text(&e))?; let a = js_sys::Uint8Array::new(&call0(&b, "getMappedRange")).to_vec(); let mut o = vec![];
            for y in 0..d.h { let r = &a[(y * row) as usize..][..(d.w * n) as usize]; match d.fmt { Fmt::Rgba16F | Fmt::R16F | Fmt::Rg16F => o.extend(r.chunks_exact(2).map(|c| m3::unhalf(u16::from_le_bytes([c[0], c[1]])) as f32)), Fmt::R32F | Fmt::Rgba32F => o.extend(r.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap()))), _ => o.extend(r.iter().map(|c| *c as f32 / 255.)) } }
            Ok((d.w, d.h, o))
        }
    }

    // ---- programs
    /// the unpacked shader pack: first the pieces, then what each program is made of
    pub fn pack(&mut self, b: &[u8]) {
        let line = |p: &mut usize| -> &str { let e = b[*p..].iter().position(|c| *c == b'\n').map_or(b.len(), |i| *p + i); let s = std::str::from_utf8(&b[*p..e]).unwrap(); *p = e + 1; s };
        let mut p = 0; let n: usize = line(&mut p).parse().unwrap();
        for _ in 0..n { let l: usize = line(&mut p).parse().unwrap(); self.chunks.push(std::str::from_utf8(&b[p..p + l]).unwrap().into()); p += l; }
        let mut name = String::new();
        while p < b.len() {
            let l = line(&mut p); let Some((k, v)) = l.split_once(' ') else { continue };
            if k == "P" { let q: Vec<&str> = v.split('|').collect(); name = q[0].into(); self.sources.insert(name.clone(), Source { state: State::parse(q[1]), size: q[2].parse().unwrap(), frame: q[3].starts_with('1'), obj: q[3].ends_with('1'), fields: vec![], slots: vec![], attrs: vec![], vs: vec![], fs: vec![] }); continue; }
            let s = self.sources.get_mut(&name).unwrap(); let w: Vec<&str> = v.split(' ').collect(); let ids = |w: &[&str]| w.iter().map(|x| x.parse().unwrap()).collect();
            match k {
                "F" => { let (n, arr, off): (u16, bool, u16) = (w[2].parse().unwrap(), w[3] == "1", w[4].parse().unwrap()); let (c, cols) = match &w[1][1..] { "" => (1, 1), "2" if w[1] == "m2" => (2, 2), "3" if w[1] == "m3" => (3, 3), "4" if w[1] == "m4" => (4, 4), d => (d.parse().unwrap(), 1) }; s.fields.push(Field { name: w[0].into(), int: !w[1].starts_with(['f', 'm']), comps: c, n: n * cols, step: if w[1] == "m2" && !arr { 2 } else { 4 }, off: off / 4 }) }
                "T" => s.slots.push(Slot { name: w[0].into(), kind: match w[1] { "2d" => 0, "array" => 1, "3d" => 2, "cube" => 3, "shadow" => 4, "depth" => 5, _ => 6 }, bind: w[2].parse().unwrap(), samp: w[3].parse().unwrap() }),
                "A" => { let m = w[1].starts_with('m'); s.attrs.push(Attr { name: w[0].into(), comps: w[1][1..].parse().unwrap_or(1), cols: if m { w[1][1..].parse().unwrap() } else { 1 }, loc: w[2].parse().unwrap() }) }
                "V" => s.vs = ids(&w), "W" => s.fs = ids(&w), _ => {}
            }
        }
    }
    /// a program of the pack by name and #defines in any order: "rock LITE". Built the first time it is asked for
    pub fn program(&mut self, name: &str) -> u32 {
        if let Some(i) = self.by_name.get(name) { return *i; }
        let key = { let mut w: Vec<&str> = name.split_whitespace().skip(1).collect(); w.sort(); w };
        let full = self.sources.keys().find(|k| { let mut w: Vec<&str> = k.split_whitespace().collect(); w.remove(0) == name.split_whitespace().next().unwrap() && { w.sort(); w == key } }).unwrap_or_else(|| panic!("no program {name:?} in this world's shader pack")).clone();
        let s = &self.sources[&full]; let code = |l: &[u32]| -> String { l.iter().map(|i| self.chunks[*i as usize].as_str()).collect() };
        let module = |c: String, k: &str| -> GpuShaderModule { call1(&self.dev, "createShaderModule", &jo! { "code": c, "label": format!("{full}.{k}") }).unchecked_into() };
        let (vs, fs) = (module(code(&s.vs), "vs"), module(code(&s.fs), "fs")); let e = js_sys::Array::new();
        if s.size > 0 { e.push(&jo! { "binding": 0, "visibility": VERT | FRAG, "buffer": jo! { "type": "uniform", "hasDynamicOffset": true, "minBindingSize": s.size } }); }
        for t in &s.slots {
            let (kind, dim) = match t.kind { 0 | 3 => ("float", if t.kind == 3 { "cube" } else { "2d" }), 1 => ("float", "2d-array"), 2 => ("float", "3d"), 4 | 5 | 6 => ("depth", "2d"), _ => unreachable!() };
            let kind = if t.kind == 0 && t.samp == 0 { "unfilterable-float" } else { kind };
            e.push(&jo! { "binding": t.bind, "visibility": VERT | FRAG, "texture": jo! { "sampleType": kind, "viewDimension": dim, "multisampled": t.kind == 6 } });
            if t.samp > 0 { e.push(&jo! { "binding": t.samp, "visibility": VERT | FRAG, "sampler": jo! { "type": match t.kind { 4 => "comparison", 5 => "non-filtering", _ => "filtering" } } }); }
        }
        let group1: GpuBindGroupLayout = call1(&self.dev, "createBindGroupLayout", &jo! { "entries": &e, "label": &full }).unchecked_into();
        let layout = call1(&self.dev, "createPipelineLayout", &jo! { "bindGroupLayouts": ja![if s.frame { &self.group0 } else { &self.empty }, &group1, &self.group2] }).unchecked_into();
        self.progs.push(Program { name: full.clone(), state: s.state, size: s.size, obj: s.obj, fields: s.fields.clone(), slots: s.slots.clone(), attrs: s.attrs.clone(), vs, fs, group1, layout });
        let i = self.progs.len() as u32 - 1;
        self.by_name.insert(name.into(), i); if name != full { self.by_name.insert(full, i); } i
    }
    pub fn has_program(&self, name: &str) -> bool { self.sources.contains_key(name) }
    pub fn uses_frame(&self, i: u32) -> bool { self.sources[&self.progs[i as usize].name].frame }

    // ---- pipelines
    pub fn shape(&mut self, s: Vec<BufShape>) -> u32 { if let Some(i) = self.shape_ids.get(&s) { return *i; } let i = self.shapes.len() as u32; self.shapes.push(s.clone()); self.shape_ids.insert(s, i); i }
    /// the pipeline for this combination; asked for in the background if it is new, so it may not be ready yet
    pub fn pipeline(&mut self, k: &PipeKey) -> u32 {
        if let Some(i) = self.pipes.get(k) { return *i; }
        let p = &self.progs[k.prog as usize]; let sh = &self.shapes[k.shape as usize]; let bufs = js_sys::Array::new(); let mut slots = vec![]; let mut lost = js_sys::Array::new();
        for (bi, b) in sh.iter().enumerate() {
            let at = js_sys::Array::new();
            for (n, f, off) in &b.attrs { if let Some(a) = p.attrs.iter().find(|a| a.name == *n) { for c in 0..a.cols { at.push(&jo! { "format": *f, "offset": off + c as u32 * 16, "shaderLocation": a.loc + c as u32 }); } } }
            if at.length() > 0 { bufs.push(&jo! { "arrayStride": b.stride, "stepMode": if b.instanced { "instance" } else { "vertex" }, "attributes": &at }); slots.push(bi as u8); }
        }
        for a in &p.attrs { if !sh.iter().any(|b| b.attrs.iter().any(|q| q.0 == a.name)) { for c in 0..a.cols { lost.push(&jo! { "format": "float32x4", "offset": 0, "shaderLocation": a.loc + c as u32 }); } } }
        if lost.length() > 0 { bufs.push(&jo! { "arrayStride": 0, "attributes": std::mem::take(&mut lost) }); slots.push(255); }
        let s = &k.state; let targets = js_sys::Array::new();
        for c in k.into.color.iter().flatten() {
            let t = jo! { "format": c.name(), "writeMask": if s.color_write { 15 } else { 0 } };
            if let (Some(b), true) = (s.blend, s.color_write) { let f = |a: u8, b: u8| jo! { "srcFactor": FACTOR[a as usize], "dstFactor": FACTOR[b as usize], "operation": "add" }; set(&t, "blend", &jo! { "color": f(b[0], b[1]), "alpha": f(b[2], b[3]) }); }
            targets.push(&t);
        }
        // turned over in y, a face that ran one way round runs the other
        let ccw = k.into.screen != k.mirror;
        let d = jo! { "label": &p.name, "layout": &p.layout, "vertex": jo! { "module": &p.vs, "entryPoint": "vs", "buffers": &bufs, "constants": jo! { "flip": if k.into.screen { 1.0 } else { -1.0 } } },
            "fragment": jo! { "module": &p.fs, "entryPoint": "fs", "targets": &targets },
            "primitive": jo! { "topology": "triangle-list", "cullMode": ["none", "back", "front"][s.cull as usize], "frontFace": if ccw { "ccw" } else { "cw" } },
            "multisample": jo! { "count": k.into.samples, "alphaToCoverageEnabled": s.a2c && k.into.samples > 1 } };
        if k.into.depth { let o = jo! { "format": Fmt::Depth.name(), "depthWriteEnabled": s.depth_write && s.depth_test, "depthCompare": if s.depth_test { if s.less_equal { "less-equal" } else { "less" } } else { "always" } }; if s.offset != (0, 0) { set(&o, "depthBias", &(s.offset.1 as i32).into()); set(&o, "depthBiasSlopeScale", &(s.offset.0 as i32).into()); } set(&d, "depthStencil", &o); }
        let ready = Rc::new(RefCell::new(None)); let (r, n, name) = (ready.clone(), self.pending.clone(), p.name.clone()); *n.borrow_mut() += 1; self.asked += 1;
        let bad = self.bad.clone(); let pr = self.dev.create_render_pipeline_async(d.unchecked_ref());
        wasm_bindgen_futures::spawn_local(async move { match wait(pr.into()).await { Ok(v) => *r.borrow_mut() = Some(v.unchecked_into()), Err(e) => { bad.set(true); set(&window().unwrap(), "__gpu_errors", &JsValue::from(get(&window().unwrap(), "__gpu_errors").as_f64().unwrap_or(0.) + 1.)); console::error_1(&format!("pipeline {name}: {}", text(&get(&e, "message"))).into()) } } *n.borrow_mut() -= 1; });
        self.pipe.push(Pipe { ready, bufs: slots }); let i = self.pipe.len() as u32 - 1; self.pipes.insert(k.clone(), i); i
    }
    /// how much of what was asked for is built, 0..1
    pub fn built(&self) -> f64 { if self.asked == 0 { 1. } else { 1. - *self.pending.borrow() as f64 / self.asked as f64 } }
}
