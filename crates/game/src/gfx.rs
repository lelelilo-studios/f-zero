//! A small scene graph and what draws it: nodes, shapes, materials whose values are found by name, views, passes.
//!
//! Values: a material has a set of its own, may `uses` further sets, and what is in none of them is looked up in the shared set `SH`. A node may carry a set too, which
//! wins over all of them (one craft of many that share a material). Names are matched to a program's block once and remembered.
//! Everything drawn in a frame is recorded first and handed over in one go; blocks are gathered in memory (`Page`) and written just before.
use crate::gpu::*;
use crate::js::*;
use crate::frame::U;
use m3::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use web_sys::{GpuBindGroup, GpuBuffer, GpuCommandBuffer, GpuCommandEncoder, GpuDevice, GpuIndexFormat, GpuRenderPassEncoder};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct Node(pub u32);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct Geo(pub u32);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct Mat(pub u32);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct Set(pub u32);
/// the values every material can see
pub const SH: Set = Set(0);
/// a node's parent when it hangs from nothing
pub const NONE: Node = Node(u32::MAX);

/// what is drawn in which picture; a node is in one or more, a view shows one or more
pub mod layer {
    pub const MAIN: u32 = 1;
    /// throws its shadow into the big sun map, which is drawn once
    pub const STATIC: u32 = 2;
    pub const DYNAMIC: u32 = 4;
    /// seen in the sea
    pub const REFLECT: u32 = 8;
    pub const NEARCAST: u32 = 16;
    /// near sea level, drawn first when the eye is high up, and from the height the road stands for
    pub const LOW: u32 = 32;
}

#[derive(Clone, Debug)]
pub struct NodeD {
    pub name: String, pub parent: Node, pub kids: Vec<Node>, pub pos: V3, pub q: Q, pub scale: V3,
    /// instead of pos, q and scale
    pub local: Option<M4>, pub world: M4, pub visible: bool, pub order: i32, pub layers: u32, pub cull: bool,
    pub geo: Option<Geo>, pub mat: Option<Mat>, /** what it is drawn with into shadow maps: without one it throws none */ pub depth: Option<Mat>, pub set: Option<Set>,
    /// nothing the title shows: its shaders are built last
    pub rare: bool,
    slot: u32, dirty: bool, alive: bool, mirror: bool, sphere: Sphere,
}
impl NodeD {
    pub fn euler(&mut self, x: f64, y: f64, z: f64) { self.q = Q::euler(x, y, z); }
    pub fn at(&mut self, x: f64, y: f64, z: f64) { self.pos = v3(x, y, z); }
    pub fn size(&mut self, s: f64) { self.scale = v3(s, s, s); }
}

struct Buf { buf: GpuBuffer, shape: BufShape, dynamic: bool }
pub struct GeoD { bufs: Vec<Rc<Buf>>, index: Option<(GpuBuffer, bool, u32)>, pub verts: u32, /** first index or vertex, how many */ pub range: (u32, u32), pub instances: u32, pub sphere: Sphere, shape: u32, alive: bool, pub bytes: u32 }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { F32, F16, U8N, I8N, U16N, I16N }
struct Att { name: String, comps: u8, kind: Kind, data: Vec<u8>, inst: bool, dynamic: bool }
/// a shape being put together
#[derive(Default)]
pub struct Shape { atts: Vec<Att>, flat: bool, index: Option<Vec<u32>>, instances: Option<u32>, sphere: Option<Sphere>, range: Option<(u32, u32)> }
fn bytes<T: Copy>(v: &[T]) -> &[u8] { unsafe { std::slice::from_raw_parts(v.as_ptr() as *const u8, std::mem::size_of_val(v)) } }
impl Shape {
    pub fn new() -> Shape { Shape::default() }
    fn add(mut self, name: &str, comps: u8, kind: Kind, data: &[u8], inst: bool, dynamic: bool) -> Self {
        self.atts.retain(|a| a.name != name); let one = match kind { Kind::F32 => 4, Kind::U8N | Kind::I8N => 1, _ => 2 };
        // the card reads whole words only: three bytes become four, and the one that is added reads as 1
        let (c, data) = match (one, comps) { (1, 1..=3) | (2, 1 | 3) => { let n = if one == 2 && comps == 1 { 2 } else { 4 }; let full: &[u8] = match kind { Kind::U8N => &[255], Kind::I8N => &[127], Kind::U16N => &[255, 255], Kind::I16N => &[255, 127], _ => &[0, 0x3C] }; let k = one * comps as usize; let mut o = Vec::with_capacity(data.len() / k * one * n); for q in data.chunks_exact(k) { o.extend_from_slice(q); for _ in comps as usize..n { o.extend_from_slice(full); } } (n as u8, o) } _ => (comps, data.to_vec()) };
        self.atts.push(Att { name: name.into(), comps: c, kind, data, inst, dynamic }); self
    }
    pub fn f(self, name: &str, comps: u8, v: &[f32]) -> Self { self.add(name, comps, Kind::F32, bytes(v), false, false) }
    /// "a+b": the same numbers are read under both names, as when a normal's fourth number is a weight
    pub fn raw(self, name: &str, comps: u8, kind: Kind, v: &[u8]) -> Self { self.add(name, comps, kind, v, false, false) }
    /// one value for each instance; 16 components: a matrix
    pub fn inst(self, name: &str, comps: u8, v: &[f32]) -> Self { let n = v.len() as u32 / comps as u32; let mut s = self.add(name, comps, Kind::F32, bytes(v), true, false); s.instances = Some(s.instances.map_or(n, |i| i.min(n))); s }
    /// rewritten while the game runs, with `Gfx::rewrite`
    pub fn live(self, name: &str, comps: u8, v: &[f32]) -> Self { self.add(name, comps, Kind::F32, bytes(v), false, true) }
    pub fn live_inst(self, name: &str, comps: u8, v: &[f32]) -> Self { let n = v.len() as u32 / comps as u32; let mut s = self.add(name, comps, Kind::F32, bytes(v), true, true); s.instances = Some(s.instances.map_or(n, |i| i.min(n))); s }
    pub fn index(mut self, v: Vec<u32>) -> Self { self.index = Some(v); self }
    /// what its shader does not blend across a triangle (`flat`) counts as the last corner has it, as in WebGL; here the first corner's would
    pub fn flat(mut self) -> Self { self.flat = true; self }
    pub fn count(mut self, n: u32) -> Self { self.instances = Some(n); self }
    pub fn sphere(mut self, c: V3, r: f64) -> Self { self.sphere = Some(Sphere { c, r }); self }
    pub fn range(mut self, a: u32, n: u32) -> Self { self.range = Some((a, n)); self }
}
/// a shape in numbers, to hold against the JS version's: of every attribute how many, their sum, least, greatest, and a sum that depends on their order
fn note(s: &Shape) -> String {
    let mut o: Vec<String> = s.atts.iter().map(|a| { let d = &a.data; let v: Vec<f64> = match a.kind { Kind::F32 => d.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap()) as f64).collect(), Kind::F16 => d.chunks_exact(2).map(|c| unhalf(u16::from_le_bytes([c[0], c[1]]))).collect(), Kind::U8N => d.iter().map(|c| *c as f64 / 255.).collect(), Kind::I8N => d.iter().map(|c| (*c as i8 as f64 / 127.).max(-1.)).collect(), Kind::U16N => d.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]]) as f64 / 65535.).collect(), Kind::I16N => d.chunks_exact(2).map(|c| (i16::from_le_bytes([c[0], c[1]]) as f64 / 32767.).max(-1.)).collect() };
        let (mut sum, mut mix, mut lo, mut hi) = (0., 0., f64::MAX, f64::MIN); for (i, x) in v.iter().enumerate() { sum += x; mix += x * (i % 97 + 1) as f64; lo = lo.min(*x); hi = hi.max(*x); } format!("{}:{}:{sum:.6e}:{lo:.6e}:{hi:.6e}:{mix:.6e}", a.name, v.len()) }).collect(); o.sort();
    if let Some(i) = &s.index { let sum: f64 = i.iter().map(|x| *x as f64).sum(); let mix: f64 = i.iter().enumerate().map(|(k, x)| *x as f64 * (k % 97 + 1) as f64).sum(); o.push(format!("index:{}:{sum:.6e}:0:0:{mix:.6e}", i.len())); } if let Some(n) = s.instances { o.push(format!("instances:{n}")); } o.join(" ")
}
/// middle of the box round the points, and the farthest of them from there
pub fn sphere_of(p: &[f32]) -> Sphere {
    let (mut a, mut b) = ([f32::MAX; 3], [f32::MIN; 3]); for v in p.chunks_exact(3) { for k in 0..3 { a[k] = a[k].min(v[k]); b[k] = b[k].max(v[k]); } }
    if a[0] > b[0] { return Sphere { c: ZERO, r: 0. }; } let c = [0, 1, 2].map(|k| (a[k] as f64 + b[k] as f64) * 0.5); let r = p.chunks_exact(3).map(|v| (0..3).map(|k| (v[k] as f64 - c[k]).powi(2)).sum::<f64>()).fold(0., f64::max).sqrt(); Sphere { c: v3(c[0], c[1], c[2]), r }
}

#[derive(Clone, Copy, Debug)]
enum Ref { Val(u32, u32), Pic(u32) }
#[derive(Default)]
struct SetD { names: HashMap<u32, Ref>, gen_: u32 }
pub struct MatD { pub name: String, prog: Option<u32>, pub state: Option<State>, state_edit: Option<Rc<dyn Fn(&mut State)>>, pub set: Set, pub uses: Vec<Set>, plans: Vec<Plan> }
struct Copy_ { val: u32, comps: u8, n: u16, step: u8, off: u16, int: bool }
struct Plan { node_set: Option<Set>, prog: u32, names: u32, copies: Vec<Copy_>, pics: Vec<(u32, u8)>, frame: u32, stamp: u32, at: (u32, u32), groups: Vec<(u32, Vec<(u32, u32)>, GpuBindGroup)> }

const PAGE: usize = 1 << 20;
struct Page { buf: GpuBuffer, data: Vec<u8> }
const VIEWS: u32 = 128;

/// a camera's sight of the scene, for as many passes as it is wanted in
#[derive(Clone)]
pub struct View { off: u32, vp: M4, frustum: Frustum, pub layers: u32 }
/// where a pass draws
#[derive(Clone, Default)]
pub struct Target { pub color: Vec<(Tex, u32, u32)>, pub resolve: Option<Tex>, pub depth: Option<Tex>, /** None: what is there stays */ pub clear: Option<[f64; 4]>, pub clear_depth: bool, /** nobody reads the depth, or the many-sampled picture, afterwards */ pub drop_depth: bool, pub drop_color: bool }
impl Target {
    pub fn to(t: Tex) -> Target { Target { color: vec![(t, 0, 0)], clear: Some([0.; 4]), ..Default::default() } }
    pub fn layer(t: Tex, l: u32) -> Target { Target { color: vec![(t, l, 0)], clear: Some([0.; 4]), ..Default::default() } }
    pub fn keep(mut self) -> Target { self.clear = None; self }
}
pub struct Pass { enc: GpuRenderPassEncoder, into: Into_, pipe: u32, group1: Option<(u32, u32, u32)>, geo: u32, view: u32, slot: u32 }

struct Item { order: i32, mat: u32, z: f64, node: u32, geo: u32 }
#[derive(Default, Clone, Copy, Debug)]
pub struct Stats { pub draws: u32, pub tris: u32, pub skipped: u32, pub blocks: u32 }

type Job = Box<dyn FnOnce(&mut Gfx)>;
pub struct Gfx {
    pub gpu: Gpu, /** what goes into every view: sun, haze, shadows, time */ pub u: U,
    nodes: Vec<NodeD>, free_nodes: Vec<u32>, geos: Vec<GeoD>, free_geos: Vec<u32>, mats: Vec<MatD>, free_mats: Vec<u32>, sets: Vec<SetD>,
    names: HashMap<Box<str>, u32>, vals: Vec<f32>, pics: Vec<Tex>, names_gen: u32,
    pages: Vec<Page>, page: usize, objs: Vec<[f32; 16]>, obj_buf: GpuBuffer, obj_group: GpuBindGroup, obj_dirty: Vec<u32>, free_slots: Vec<u32>,
    view_buf: GpuBuffer, view_group: GpuBindGroup, views: Vec<u8>, zeros: GpuBuffer, tri: Geo, enc: Option<GpuCommandEncoder>,
    pub frame: u32, pub stats: Stats, jobs: Rc<RefCell<Vec<Job>>>, bakes: Vec<Job>, told: std::collections::HashSet<String>, /** for the tests: what each shape is made of, in numbers */ pub notes: Option<HashMap<u32, String>>, pub scene: Node, /** LITE for the rock: the phone's version */ pub defs: Vec<(String, String)>,
}
fn buffer(dev: &GpuDevice, size: usize, usage: u32) -> GpuBuffer { call1(dev, "createBuffer", &jo! { "size": size.next_multiple_of(4) as f64, "usage": usage | 8 }).unchecked_into() }
const UNIFORM: u32 = 64;
const VERTEX: u32 = 32;
const INDEX: u32 = 16;

impl Gfx {
    pub fn new(gpu: Gpu) -> Gfx {
        let dev = gpu.dev.clone(); let u: Vec<u8> = vec![];
        let obj_buf = buffer(&dev, 256, UNIFORM); let view_buf = buffer(&dev, (VIEWS * Self::view_size(&gpu)) as usize, UNIFORM);
        let view_group = call1(&dev, "createBindGroup", &jo! { "layout": gpu.group0(), "entries": ja![jo! { "binding": 0, "resource": jo! { "buffer": &view_buf, "size": gpu.frame_size } }] }).unchecked_into();
        let obj_group = call1(&dev, "createBindGroup", &jo! { "layout": gpu.group2(), "entries": ja![jo! { "binding": 0, "resource": jo! { "buffer": &obj_buf, "size": 64 } }] }).unchecked_into();
        let zeros = buffer(&dev, 64, VERTEX);
        let mut g = Gfx { gpu, u: U::default(), nodes: vec![], free_nodes: vec![], geos: vec![], free_geos: vec![], mats: vec![], free_mats: vec![], sets: vec![SetD::default()], names: HashMap::new(), vals: vec![], pics: vec![], names_gen: 1, pages: vec![], page: 0, objs: vec![], obj_buf, obj_group, obj_dirty: vec![], free_slots: vec![], view_buf, view_group, views: u, zeros, tri: Geo(0), enc: None, frame: 1, stats: Stats::default(), jobs: Rc::default(), bakes: vec![], told: Default::default(), notes: None, scene: Node(0), defs: vec![] };
        g.tri = g.geo(Shape::new().f("position", 3, &[-1., -1., 0., 3., -1., 0., -1., 3., 0.]));
        g.scene = g.node(NONE); g
    }
    fn view_size(gpu: &Gpu) -> u32 { gpu.frame_size.next_multiple_of(gpu.align) }

    // ---- nodes
    pub fn node(&mut self, parent: Node) -> Node {
        let d = NodeD { name: String::new(), parent, kids: vec![], pos: ZERO, q: Q::default(), scale: V3::all(1.), local: None, world: M4::ID, visible: true, order: 0, layers: layer::MAIN, cull: true, geo: None, mat: None, depth: None, set: None, rare: false, slot: u32::MAX, dirty: true, alive: true, mirror: false, sphere: Sphere { c: ZERO, r: 0. } };
        let id = if let Some(i) = self.free_nodes.pop() { self.nodes[i as usize] = d; Node(i) } else { self.nodes.push(d); Node(self.nodes.len() as u32 - 1) };
        if parent != NONE { self.nodes[parent.0 as usize].kids.push(id); } id
    }
    pub fn mesh(&mut self, parent: Node, geo: Geo, mat: Mat) -> Node { let n = self.node(parent); let d = &mut self.nodes[n.0 as usize]; d.geo = Some(geo); d.mat = Some(mat); n }
    /// to change it: its place, and that of all below it, is worked out anew
    pub fn n(&mut self, n: Node) -> &mut NodeD { let d = &mut self.nodes[n.0 as usize]; debug_assert!(d.alive); d.dirty = true; d }
    /// to look, or to change what has nothing to do with where it is
    pub fn at(&self, n: Node) -> &NodeD { &self.nodes[n.0 as usize] }
    pub fn show(&mut self, n: Node, on: bool) { self.nodes[n.0 as usize].visible = on; }
    pub fn style(&mut self, n: Node) -> &mut NodeD { &mut self.nodes[n.0 as usize] }
    pub fn attach(&mut self, n: Node, parent: Node) { self.detach(n); self.nodes[n.0 as usize].parent = parent; self.nodes[n.0 as usize].dirty = true; if parent != NONE { self.nodes[parent.0 as usize].kids.push(n); } }
    pub fn detach(&mut self, n: Node) { let p = self.nodes[n.0 as usize].parent; if p != NONE { self.nodes[p.0 as usize].kids.retain(|k| *k != n); self.nodes[n.0 as usize].parent = NONE; } }
    /// gone, with all below it. Shapes and materials stay: see drop_geo
    pub fn remove(&mut self, n: Node) { self.detach(n); let mut l = vec![n]; while let Some(n) = l.pop() { let d = &mut self.nodes[n.0 as usize]; if !d.alive { continue; } d.alive = false; l.append(&mut d.kids); if d.slot != u32::MAX { self.free_slots.push(d.slot); d.slot = u32::MAX; } self.free_nodes.push(n.0); } }
    /// the node and all below it
    pub fn family(&self, n: Node) -> Vec<Node> { let mut o = vec![n]; let mut i = 0; while i < o.len() { o.extend_from_slice(&self.nodes[o[i].0 as usize].kids); i += 1; } o }
    /// the first of its family with this name
    pub fn find(&self, root: Node, name: &str) -> Option<Node> { self.family(root).into_iter().find(|n| self.at(*n).name == name) }
    /// everything there is to draw, one line each: name | order | layers | culled | place and size | shape. Needs `notes`
    pub fn inventory(&mut self) -> String {
        let s = self.scene; self.update_world(s); let mut o = vec![]; let Some(l) = &self.notes else { return String::new() }; for n in self.family(s) { let d = self.at(n); let (Some(g), Some(m)) = (d.geo, d.mat) else { continue }; let w = &d.world; o.push(format!("{}|{}|{}|{}|{}|{}|{}", d.name, d.order, d.layers, d.cull as u8, w.0.iter().map(|x| format!("{x:.4}")).collect::<Vec<_>>().join(" "), l.get(&g.0).map_or("", |x| x), self.mat_name(m))); } o.sort(); o.join("\n")
    }
    /// everything's place in the world, as far as something changed
    pub fn update_world(&mut self, root: Node) { let p = self.nodes[root.0 as usize].parent; let (w, d) = if p == NONE { (M4::ID, false) } else { (self.nodes[p.0 as usize].world, false) }; self.up(root, &w, d); }
    fn up(&mut self, n: Node, parent: &M4, force: bool) {
        let d = &mut self.nodes[n.0 as usize]; let f = force || d.dirty;
        if f {
            d.dirty = false; let l = d.local.unwrap_or_else(|| M4::compose(d.pos, d.q, d.scale)); d.world = *parent * l; let w = d.world;
            if let Some(g) = d.geo { let s = self.geos[g.0 as usize].sphere; let d = &mut self.nodes[n.0 as usize]; d.sphere = s.at(&w); d.mirror = w.det3() < 0.; if d.slot != u32::MAX { let s = d.slot; self.objs[s as usize] = w.f32(); self.obj_dirty.push(s); } }
        }
        let w = self.nodes[n.0 as usize].world; for i in 0..self.nodes[n.0 as usize].kids.len() { let k = self.nodes[n.0 as usize].kids[i]; self.up(k, &w, f); }
    }
    /// where it is now, its parents' changes counted in
    pub fn world(&mut self, n: Node) -> M4 { let mut top = n; let mut q = n; while q != NONE { if self.nodes[q.0 as usize].dirty { top = q; } q = self.nodes[q.0 as usize].parent; } self.update_world(top); self.nodes[n.0 as usize].world }

    // ---- shapes
    pub fn geo(&mut self, s: Shape) -> Geo { let note = self.notes.is_some().then(|| note(&s)); let g = self.build(s); if let (Some(l), Some(n)) = (&mut self.notes, note) { l.insert(g.0, n); } g }
    fn build(&mut self, s: Shape) -> Geo {
        let verts = s.atts.iter().find(|a| !a.inst).map_or(0, |a| a.data.len() / (a.comps as usize * size(a.kind))); let mut bufs = vec![];
        let sphere = s.sphere.unwrap_or_else(|| s.atts.iter().find(|a| a.name == "position" && a.kind == Kind::F32).map_or(Sphere { c: ZERO, r: 1e9 }, |a| { let p: Vec<f32> = a.data.chunks_exact(4).map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect(); sphere_of(&p) }));
        // places on their own (all that shadow maps read), the rest of each vertex together, each instance's together, and whatever is rewritten by itself
        let (mut own, mut rest, mut inst) = (vec![], vec![], vec![]); for a in s.atts { if a.dynamic || a.name == "position" { own.push(vec![a]) } else if a.inst { inst.push(a) } else { rest.push(a) } }
        for l in own.into_iter().chain([rest, inst]).filter(|l| !l.is_empty()) { bufs.push(Rc::new(self.make_buf(l))); }
        let bytes = 0; let mut o = GeoD { bufs, index: None, verts: verts as u32, range: (0, verts as u32), instances: s.instances.unwrap_or(1), sphere, shape: 0, alive: true, bytes };
        if let Some(mut i) = s.index { if s.flat { for t in i.chunks_exact_mut(3) { t.rotate_right(1); } } o.range = (0, i.len() as u32); let small = verts <= 65535; let b = buffer(&self.gpu.dev, i.len() * if small { 2 } else { 4 }, INDEX); if small { let mut v: Vec<u16> = i.iter().map(|x| *x as u16).collect(); if v.len() % 2 == 1 { v.push(0); } self.put_buf(&b, 0, bytes_of(&v)); } else { self.put_buf(&b, 0, bytes_of(&i)); } o.index = Some((b, small, i.len() as u32)); }
        if let Some(r) = s.range { o.range = r; }
        self.keep_geo(o)
    }
    fn keep_geo(&mut self, mut o: GeoD) -> Geo { o.shape = self.gpu.shape(o.bufs.iter().map(|b| b.shape.clone()).collect()); if let Some(i) = self.free_geos.pop() { self.geos[i as usize] = o; Geo(i) } else { self.geos.push(o); Geo(self.geos.len() as u32 - 1) } }
    fn make_buf(&self, l: Vec<Att>) -> Buf {
        let mut stride = 0; let mut attrs = vec![]; let n = l.iter().map(|a| a.data.len() / (a.comps as usize * size(a.kind))).max().unwrap_or(0);
        for a in &l { let f = fmt(a.kind, a.comps); for n in a.name.split('+') { attrs.push((n.to_string(), f, stride)); } stride += (a.comps as usize * size(a.kind)).next_multiple_of(4) as u32; }
        let mut o = vec![0u8; n * stride as usize]; let mut at = 0; for a in &l { let k = a.comps as usize * size(a.kind); for (i, c) in a.data.chunks_exact(k).enumerate() { let p = i * stride as usize + at; o[p..p + k].copy_from_slice(c); } at += k.next_multiple_of(4); }
        let b = buffer(&self.gpu.dev, o.len().max(16), VERTEX); if !o.is_empty() { self.put_buf(&b, 0, &o); }
        Buf { buf: b, shape: BufShape { stride, instanced: l[0].inst, attrs }, dynamic: l[0].dynamic }
    }
    fn put_buf(&self, b: &GpuBuffer, at: u32, data: &[u8]) { self.gpu.queue.write_buffer_with_u32_and_u8_slice(b, at, data).unwrap(); }
    /// the same shape (its buffers are shared) with more to it: what each instance has of its own. What is given anew takes the place of what has that name
    pub fn geo_with(&mut self, base: Geo, s: Shape) -> Geo {
        let said = self.notes.as_ref().map(|l| format!("{} {}", l.get(&base.0).map_or("", |x| x), note(&s))); let q = &self.geos[base.0 as usize]; let mut o = GeoD { bufs: q.bufs.clone(), index: q.index.clone(), alive: true, ..*q }; o.bufs.retain(|b| b.shape.attrs.iter().any(|a| s.atts.iter().all(|n| n.name != a.0))); let n = s.instances; let (own, rest): (Vec<Att>, Vec<Att>) = s.atts.into_iter().partition(|a| a.dynamic);
        for l in own.into_iter().map(|a| vec![a]).chain([rest]).filter(|l| !l.is_empty()) { let b = self.make_buf(l); o.bufs.push(Rc::new(b)); }
        if let Some(n) = n { o.instances = n; } if let Some(p) = s.sphere { o.sphere = p; } if let Some(r) = s.range { o.range = r; } let g = self.keep_geo(o); if let (Some(l), Some(n)) = (&mut self.notes, said) { l.insert(g.0, n); } g
    }
    /// a shape drawn once for each instance of another, which has nothing but those. The buffers of both are shared, so a thing's three degrees of detail need its places only once
    pub fn geo_join(&mut self, form: Geo, many: Geo) -> Geo {
        let (f, m) = (&self.geos[form.0 as usize], &self.geos[many.0 as usize]); let o = GeoD { bufs: f.bufs.iter().chain(&m.bufs).cloned().collect(), index: f.index.clone(), instances: m.instances, sphere: m.sphere, alive: true, ..*f }; let said = self.notes.as_ref().map(|l| format!("{} {}", l.get(&form.0).map_or("", |x| x), l.get(&many.0).map_or("", |x| x)));
        let g = self.keep_geo(o); if let (Some(l), Some(n)) = (&mut self.notes, said) { l.insert(g.0, n); } g
    }
    pub fn g(&mut self, g: Geo) -> &mut GeoD { &mut self.geos[g.0 as usize] }
    /// every buffer that is in use, once: its bytes, and what it holds
    pub fn buffers(&self) -> Vec<(f64, String)> {
        let mut seen = std::collections::HashSet::new(); let mut l = vec![]; for g in self.geos.iter().filter(|g| g.alive) { for b in &g.bufs { if seen.insert(Rc::as_ptr(b)) { l.push((b.buf.size(), format!("{}v x{} {}", g.verts, g.instances, b.shape.attrs.iter().map(|a| a.0.as_str()).collect::<Vec<_>>().join(" ")))); } } if let Some(i) = &g.index { l.push((i.0.size(), format!("{}v index", g.verts))); } } l
    }
    pub fn geo_at(&self, g: Geo) -> &GeoD { &self.geos[g.0 as usize] }
    /// new values for an attribute made with live()/live_inst(), from element `at`
    pub fn rewrite(&mut self, g: Geo, name: &str, at: u32, v: &[f32]) { let b = self.geos[g.0 as usize].bufs.iter().find(|b| b.dynamic && b.shape.attrs[0].0 == name).unwrap_or_else(|| panic!("{name} is not live")); self.put_buf(&b.buf, at * b.shape.stride, bytes(v)); }
    /// another shape under the same number, for everything that is drawn with it
    pub fn swap_geo(&mut self, g: Geo, with: Geo) { let mut o = std::mem::replace(&mut self.geos[with.0 as usize], GeoD { bufs: vec![], index: None, verts: 0, range: (0, 0), instances: 0, sphere: Sphere { c: ZERO, r: 0. }, shape: 0, alive: false, bytes: 0 }); std::mem::swap(&mut o, &mut self.geos[g.0 as usize]); self.free_geos.push(with.0); free_bufs(o); if let Some(l) = &mut self.notes { if let Some(n) = l.remove(&with.0) { l.insert(g.0, n); } } for n in &mut self.nodes { if n.geo == Some(g) { n.dirty = true; } } }
    pub fn drop_geo(&mut self, g: Geo) { let o = std::mem::replace(&mut self.geos[g.0 as usize], GeoD { bufs: vec![], index: None, verts: 0, range: (0, 0), instances: 0, sphere: Sphere { c: ZERO, r: 0. }, shape: 0, alive: false, bytes: 0 }); if o.alive { free_bufs(o); self.free_geos.push(g.0); } }

    // ---- values and materials
    fn id(&mut self, n: &str) -> u32 { if let Some(i) = self.names.get(n) { return *i; } let i = self.names.len() as u32; self.names.insert(n.into(), i); i }
    /// a set of values to be shared by some materials, or carried by a node
    pub fn set(&mut self) -> Set { self.sets.push(SetD::default()); Set(self.sets.len() as u32 - 1) }
    /// numbers under a name, as many as the shader has room for: a vec3[9] is 27 of them
    pub fn put(&mut self, s: impl Into<Owner>, name: &str, v: &[f64]) {
        let s = self.owner(s.into()); let i = self.id(name); let d = &mut self.sets[s.0 as usize];
        if let Some(Ref::Val(o, n)) = d.names.get(&i) { if *n as usize >= v.len() { let o = *o as usize; let mut ch = false; for (k, x) in v.iter().enumerate() { let x = *x as f32; if self.vals[o + k] != x { self.vals[o + k] = x; ch = true; } } if ch { d.gen_ += 1; } return; } }
        let o = self.vals.len() as u32; self.vals.extend(v.iter().map(|x| *x as f32)); d.names.insert(i, Ref::Val(o, v.len() as u32)); d.gen_ += 1; self.names_gen += 1;
    }
    pub fn put1(&mut self, s: impl Into<Owner>, name: &str, v: f64) { self.put(s, name, &[v]); }
    pub fn put3(&mut self, s: impl Into<Owner>, name: &str, v: V3) { self.put(s, name, &[v.x, v.y, v.z]); }
    pub fn putm(&mut self, s: impl Into<Owner>, name: &str, m: &M4) { let f = m.f32().map(|x| x as f64); self.put(s, name, &f); }
    pub fn pic(&mut self, s: impl Into<Owner>, name: &str, t: Tex) {
        let s = self.owner(s.into()); let i = self.id(name); let d = &mut self.sets[s.0 as usize]; if let Some(Ref::Pic(o)) = d.names.get(&i) { if self.pics[*o as usize] != t { self.pics[*o as usize] = t; d.gen_ += 1; } return; }
        self.pics.push(t); d.names.insert(i, Ref::Pic(self.pics.len() as u32 - 1)); d.gen_ += 1; self.names_gen += 1;
    }
    /// what is there under this name
    pub fn val(&self, s: impl Into<Owner>, name: &str) -> &[f32] { let s = self.owner(s.into()); match self.names.get(name).and_then(|i| self.sets[s.0 as usize].names.get(i)) { Some(Ref::Val(o, n)) => &self.vals[*o as usize..(*o + *n) as usize], _ => &[] } }
    /// for the tests: what everybody shares and a material has a value of its own for, so that the shared one never reaches it
    #[cfg(feature = "tools")]
    pub fn hidden(&self) -> String {
        let all = &self.sets[SH.0 as usize].names; let mut o = String::new(); for m in &self.mats { for s in std::iter::once(&m.set).chain(&m.uses) { for (n, i) in &self.names { if let (true, Some(_)) = (all.contains_key(i), self.sets[s.0 as usize].names.get(i)) { o += &format!("{} {n} own {:?} shared {:?}\n", m.name, self.val(*s, n), self.val(SH, n)); } } } } o
    }
    pub fn pic_of(&self, s: impl Into<Owner>, name: &str) -> Option<Tex> { let s = self.owner(s.into()); match self.names.get(name).and_then(|i| self.sets[s.0 as usize].names.get(i)) { Some(Ref::Pic(o)) => Some(self.pics[*o as usize]), _ => None } }
    fn owner(&self, o: Owner) -> Set { match o { Owner::Set(s) => s, Owner::Mat(m) => self.mats[m.0 as usize].set, Owner::Node(n) => self.nodes[n.0 as usize].set.expect("this node has no values of its own: give it a set") } }
    /// a material on a program of the shader pack, with its #defines: "rock LITE"
    pub fn mat(&mut self, prog: &str) -> Mat {
        if let Some(i) = self.free_mats.iter().position(|i| self.mats[*i as usize].name == prog) { let i = self.free_mats.swap_remove(i); let q = &mut self.mats[i as usize]; if q.state_edit.take().is_some() { q.prog = None; q.state = None; } if !q.uses.is_empty() { q.uses.clear(); self.names_gen += 1; } return Mat(i); }
        let set = self.set(); self.mats.push(MatD { name: prog.into(), prog: None, state: None, state_edit: None, set, uses: vec![], plans: vec![] }); Mat(self.mats.len() as u32 - 1)
    }
    /// not needed any more: the next material on the same program takes it over, with the values it had until it is given others
    pub fn drop_mat(&mut self, m: Mat) { if !self.free_mats.contains(&m.0) { self.free_mats.push(m.0); } }
    /// …drawn differently from what the shader file says
    pub fn mat_with(&mut self, prog: &str, f: impl Fn(&mut State) + 'static) -> Mat { let m = self.mat(prog); let q = &mut self.mats[m.0 as usize]; q.state_edit = Some(Rc::new(f)); q.prog = None; q.state = None; m }
    /// the same program and look, its own values, starting from these
    pub fn mat_like(&mut self, m: Mat) -> Mat { let n = self.mat(&self.mats[m.0 as usize].name.clone()); let (a, b) = (self.mats[m.0 as usize].set, self.mats[n.0 as usize].set); let l: Vec<(u32, Ref)> = self.sets[a.0 as usize].names.iter().map(|(k, v)| (*k, *v)).collect(); for (k, r) in l { let r = match r { Ref::Val(o, c) => { let at = self.vals.len() as u32; self.vals.extend_from_within(o as usize..(o + c) as usize); Ref::Val(at, c) } Ref::Pic(o) => { self.pics.push(self.pics[o as usize]); Ref::Pic(self.pics.len() as u32 - 1) } }; self.sets[b.0 as usize].names.insert(k, r); } let (u, e) = (self.mats[m.0 as usize].uses.clone(), self.mats[m.0 as usize].state_edit.clone()); let q = &mut self.mats[n.0 as usize]; q.uses = u; q.state_edit = e; self.names_gen += 1; n }
    pub fn uses(&mut self, m: Mat, s: Set) { let q = &mut self.mats[m.0 as usize].uses; if !q.contains(&s) { q.push(s); self.names_gen += 1; } }
    /// another program for the same material: the quality changed
    pub fn reprogram(&mut self, m: Mat, prog: &str) { let q = &mut self.mats[m.0 as usize]; q.name = prog.into(); q.prog = None; q.state = None; q.plans.clear(); }
    /// a material's own values, for another material to share
    pub fn set_of(&self, m: Mat) -> Set { self.mats[m.0 as usize].set }
    pub fn mat_name(&self, m: Mat) -> &str { &self.mats[m.0 as usize].name }
    fn prog_of(&mut self, m: Mat) -> u32 { if let Some(p) = self.mats[m.0 as usize].prog { return p; } let n = self.mats[m.0 as usize].name.clone(); let p = self.gpu.program(&n); let q = &mut self.mats[m.0 as usize]; let mut s = self.gpu.progs[p as usize].state; if let Some(f) = &q.state_edit { f(&mut s); } q.prog = Some(p); q.state = Some(s); p }

    fn plan(&mut self, m: Mat, node_set: Option<Set>) -> usize {
        let prog = self.prog_of(m); if let Some(i) = self.mats[m.0 as usize].plans.iter().position(|p| p.node_set == node_set) { if self.mats[m.0 as usize].plans[i].names == self.names_gen { return i; } self.mats[m.0 as usize].plans.remove(i); }
        let q = &self.mats[m.0 as usize]; let order: Vec<Set> = node_set.into_iter().chain([q.set]).chain(q.uses.iter().copied()).chain([SH]).collect(); let p = &self.gpu.progs[prog as usize]; let mut lost = vec![];
        let find = |n: &str| -> Option<Ref> { let i = self.names.get(n)?; order.iter().find_map(|s| self.sets[s.0 as usize].names.get(i).copied()) };
        let copies = p.fields.iter().filter_map(|f| match find(&f.name) { Some(Ref::Val(o, n)) => Some(Copy_ { val: o, comps: f.comps, n: f.n.min((n / f.comps as u32) as u16), step: f.step, off: f.off, int: f.int }), _ => { lost.push(f.name.clone()); None } }).collect();
        let pics = p.slots.iter().map(|s| match find(&s.name) { Some(Ref::Pic(o)) => (o, s.kind), _ => { lost.push(s.name.clone()); (u32::MAX, s.kind) } }).collect();
        if !lost.is_empty() { let t = format!("{}: no value for {}", p.name, lost.join(", ")); if self.told.insert(t.clone()) { warn(&t); } }
        let l = &mut self.mats[m.0 as usize].plans; l.push(Plan { node_set, prog, names: self.names_gen, copies, pics, frame: 0, stamp: 0, at: (0, 0), groups: vec![] }); l.len() - 1
    }
    /// the material's block for this frame, and the bind group it goes with: page, offset. None while a picture is not there yet in the shape the shader wants
    fn bind(&mut self, m: Mat, pi: usize) -> Option<(u32, u32, usize)> {
        let q = &self.mats[m.0 as usize]; let p = &q.plans[pi]; let prog = &self.gpu.progs[p.prog as usize]; let stamp = p.node_set.map_or(0, |s| self.sets[s.0 as usize].gen_).wrapping_add(self.sets[q.set.0 as usize].gen_).wrapping_add(q.uses.iter().map(|s| self.sets[s.0 as usize].gen_).fold(0, u32::wrapping_add)).wrapping_add(self.sets[0].gen_);
        let at = if prog.size == 0 { (p.at.0, 0) } else if p.frame == self.frame && p.stamp == stamp { p.at } else {
            let sz = (prog.size as usize).next_multiple_of(self.gpu.align as usize); if self.pages.is_empty() || self.pages[self.page].data.len() + sz > PAGE { if !self.pages.is_empty() { self.page += 1; } if self.page == self.pages.len() { self.pages.push(Page { buf: buffer(&self.gpu.dev, PAGE, UNIFORM), data: Vec::with_capacity(PAGE) }); } }
            let pg = &mut self.pages[self.page]; let o = pg.data.len(); pg.data.resize(o + sz, 0); let w: &mut [f32] = unsafe { std::slice::from_raw_parts_mut(pg.data.as_mut_ptr().add(o) as *mut f32, sz / 4) };
            for c in &p.copies { let k = c.comps as usize; for i in 0..c.n as usize { let (s, d) = (c.val as usize + i * k, c.off as usize + i * c.step as usize); for j in 0..k { let x = self.vals[s + j]; w[d + j] = if c.int { f32::from_bits(x as i32 as u32) } else { x }; } } }
            self.stats.blocks += 1; (self.page as u32, o as u32)
        };
        let tex: Vec<(u32, u32)> = p.pics.iter().map(|(o, _)| { let t = if *o == u32::MAX { Tex::WHITE } else { self.pics[*o as usize] }; (t.0, self.gpu.texs[t.0 as usize].ver) }).collect();
        let gi = if let Some(i) = p.groups.iter().position(|g| (g.0 == at.0 || prog.size == 0) && g.1 == tex) { i } else {
            let e = js_sys::Array::new(); if prog.size > 0 { e.push(&jo! { "binding": 0, "resource": jo! { "buffer": &self.pages[at.0 as usize].buf, "size": prog.size } }); }
            for (s, (t, _)) in prog.slots.iter().zip(&tex) { let q = &self.gpu.texs[*t as usize]; let ok = match s.kind { 0 => q.d.dim == Dim::D2 && q.d.fmt != Fmt::Depth, 1 => q.d.dim == Dim::Array, 2 => q.d.dim == Dim::D3, 4 => q.d.fmt == Fmt::Depth && q.d.samp.compare, 5 => q.d.fmt == Fmt::Depth && q.d.samples == 1, 6 => q.d.fmt == Fmt::Depth && q.d.samples > 1, _ => false }; if !ok { let n = format!("{}: {} is not the right sort of picture yet", prog.name, s.name); if self.told.insert(n.clone()) { log(&n); } return None; }
                e.push(&jo! { "binding": s.bind, "resource": q.view.as_ref()? }); if s.samp > 0 { e.push(&jo! { "binding": s.samp, "resource": &q.samp }); } }
            let b: GpuBindGroup = call1(&self.gpu.dev, "createBindGroup", &jo! { "layout": &prog.group1, "entries": &e }).unchecked_into(); let p = &mut self.mats[m.0 as usize].plans[pi]; if p.groups.len() > 7 { p.groups.remove(0); } p.groups.push((at.0, tex, b)); p.groups.len() - 1
        };
        let p = &mut self.mats[m.0 as usize].plans[pi]; p.frame = self.frame; p.stamp = stamp; p.at = at; Some((at.0, at.1, gi))
    }

    // ---- drawing
    pub fn begin(&mut self) { if self.enc.is_none() { self.enc = Some(self.gpu.dev.create_command_encoder()); } }
    /// hand over everything recorded since begin()
    pub fn submit(&mut self) {
        let Some(e) = self.enc.take() else { return }; let q = &self.gpu.queue;
        for p in &mut self.pages { if !p.data.is_empty() { q.write_buffer_with_u32_and_u8_slice(&p.buf, 0, &p.data).unwrap(); p.data.clear(); } } self.page = 0;
        if !self.views.is_empty() { q.write_buffer_with_u32_and_u8_slice(&self.view_buf, 0, &self.views).unwrap(); self.views.clear(); }
        self.flush_objs(); let b: GpuCommandBuffer = call0(&e, "finish").unchecked_into(); self.gpu.queue.submit(&[b]); self.frame += 1;
    }
    fn flush_objs(&mut self) {
        if self.obj_dirty.is_empty() { return; } let mut l = std::mem::take(&mut self.obj_dirty); l.sort_unstable(); l.dedup(); let mut i = 0; let mut o: Vec<u8> = vec![];
        while i < l.len() { let a = l[i]; let mut b = a; while i < l.len() && l[i] <= b + 4 { b = l[i]; i += 1; } o.clear(); o.resize(((b - a) * 256 + 64) as usize, 0); for s in a..=b { let p = ((s - a) * 256) as usize; o[p..p + 64].copy_from_slice(bytes(&self.objs[s as usize])); } self.gpu.queue.write_buffer_with_u32_and_u8_slice(&self.obj_buf, a * 256, &o).unwrap(); }
    }
    fn slot(&mut self, n: u32) -> u32 {
        if self.nodes[n as usize].slot != u32::MAX { return self.nodes[n as usize].slot; } let w = self.nodes[n as usize].world.f32();
        let s = if let Some(s) = self.free_slots.pop() { self.objs[s as usize] = w; s } else { self.objs.push(w); self.objs.len() as u32 - 1 }; self.nodes[n as usize].slot = s; self.obj_dirty.push(s); s
    }
    /// room for every node's matrix; before a pass is begun, since the buffer may move
    fn room(&mut self) { let need = (self.nodes.len() + 64) * 256; let have = num(&self.obj_buf, "size") as usize; if have >= need { return; } let old = std::mem::replace(&mut self.obj_buf, buffer(&self.gpu.dev, need * 2, UNIFORM)); drop(old); self.obj_group = call1(&self.gpu.dev, "createBindGroup", &jo! { "layout": self.gpu.group2(), "entries": ja![jo! { "binding": 0, "resource": jo! { "buffer": &self.obj_buf, "size": 64 } }] }).unchecked_into(); self.obj_dirty = (0..self.objs.len() as u32).collect(); }
    /// a view with everything in `u` as it is now
    pub fn view(&mut self, view: &M4, proj: &M4, pos: V3, layers: u32) -> View {
        let mut u = self.u; u.viewMatrix = view.f32(); u.projectionMatrix = proj.f32(); u.cameraPosition = pos.f32(); let off = self.views.len() as u32; let sz = Self::view_size(&self.gpu); assert!(off / sz < VIEWS, "too many views in one frame");
        self.views.extend_from_slice(bytes(std::slice::from_ref(&u))); self.views.resize((off + sz) as usize, 0); let vp = *proj * *view; View { off, vp, frustum: Frustum::of(&vp), layers }
    }
    pub fn pass(&mut self, t: &Target) -> Pass {
        self.begin(); self.room(); let mut into = Into_ { color: [None; 4], depth: t.depth.is_some(), samples: 1, screen: false }; let cs = js_sys::Array::new();
        for (i, (c, l, m)) in t.color.iter().enumerate() {
            let q = &self.gpu.texs[c.0 as usize]; into.color[i] = Some(q.d.fmt); into.samples = q.d.samples as u8; into.screen |= *c == Tex::SCREEN;
            let v = if *c == Tex::SCREEN { self.gpu.screen_view() } else { self.gpu.view_of(*c, if q.d.dim == Dim::D3 { 0 } else { *l }, *m) };
            let o = jo! { "view": &v, "storeOp": if t.drop_color { "discard" } else { "store" }, "loadOp": if t.clear.is_some() { "clear" } else { "load" } }; if let Some(c) = t.clear { set(&o, "clearValue", &ja![c[0], c[1], c[2], c[3]]); } if q.d.dim == Dim::D3 { set(&o, "depthSlice", &(*l).into()); } if let (0, Some(r)) = (i, t.resolve) { set(&o, "resolveTarget", &self.gpu.view_of(r, 0, 0)); } cs.push(&o);
        }
        let d = jo! { "colorAttachments": &cs }; if let Some(z) = t.depth { let q = &self.gpu.texs[z.0 as usize]; into.samples = q.d.samples as u8; let o = jo! { "view": q.view.as_ref().unwrap(), "depthStoreOp": if t.drop_depth { "discard" } else { "store" }, "depthLoadOp": if t.clear_depth { "clear" } else { "load" }, "depthClearValue": 1. }; set(&d, "depthStencilAttachment", &o); }
        Pass { enc: self.enc.as_ref().unwrap().begin_render_pass(d.unchecked_ref()).unwrap(), into, pipe: u32::MAX, group1: None, geo: u32::MAX, view: u32::MAX, slot: u32::MAX }
    }
    pub fn end(&mut self, p: Pass) { p.enc.end(); }
    /// what a target means to a pipeline
    pub fn kind(&self, t: &Target) -> Into_ { let mut o = Into_ { color: [None; 4], depth: t.depth.is_some(), samples: 1, screen: false }; for (i, (c, ..)) in t.color.iter().enumerate() { let q = &self.gpu.texs[c.0 as usize]; o.color[i] = Some(q.d.fmt); o.samples = q.d.samples as u8; o.screen |= *c == Tex::SCREEN; } if let Some(z) = t.depth { o.samples = self.gpu.texs[z.0 as usize].d.samples as u8; } o }
    fn one(&mut self, p: &mut Pass, m: Mat, geo: u32, node: Option<u32>, view: Option<u32>) -> bool {
        let g = &self.geos[geo as usize]; if g.range.1 == 0 || g.instances == 0 || !g.alive { return true; } let shape = g.shape; let ns = node.and_then(|n| self.nodes[n as usize].set); let pi = self.plan(m, ns); let prog = self.mats[m.0 as usize].plans[pi].prog;
        let key = PipeKey { prog, shape, state: self.mats[m.0 as usize].state.unwrap(), into: p.into, mirror: node.is_some_and(|n| self.nodes[n as usize].mirror) }; let id = self.gpu.pipeline(&key);
        if p.pipe != id { let r = self.gpu.pipe[id as usize].ready.borrow(); let Some(q) = r.as_ref() else { self.stats.skipped += 1; return false }; p.enc.set_pipeline(q); drop(r); p.pipe = id; p.geo = u32::MAX; }
        let Some((pg, off, gi)) = self.bind(m, pi) else { self.stats.skipped += 1; return false };
        let v = view.unwrap_or(0); if p.view != v { p.enc.set_bind_group_with_u32_slice_and_f64_and_dynamic_offsets_data_length(0, Some(&self.view_group), &[v], 0., 1).unwrap(); p.view = v; }
        let want = (m.0, pi as u32 | (gi as u32) << 8 | pg << 16, off); if p.group1 != Some(want) { let b = &self.mats[m.0 as usize].plans[pi].groups[gi].2; if self.gpu.progs[prog as usize].size > 0 { p.enc.set_bind_group_with_u32_slice_and_f64_and_dynamic_offsets_data_length(1, Some(b), &[off], 0., 1).unwrap(); } else { p.enc.set_bind_group(1, Some(b)); } p.group1 = Some(want); }
        let s = node.map_or(0, |n| self.slot(n)); if p.slot != s { p.enc.set_bind_group_with_u32_slice_and_f64_and_dynamic_offsets_data_length(2, Some(&self.obj_group), &[s * 256], 0., 1).unwrap(); p.slot = s; }
        let g = &self.geos[geo as usize]; if p.geo != geo { for (k, b) in self.gpu.pipe[id as usize].bufs.iter().enumerate() { p.enc.set_vertex_buffer(k as u32, Some(if *b == 255 { &self.zeros } else { &g.bufs[*b as usize].buf })); } if let Some((b, small, _)) = &g.index { p.enc.set_index_buffer(b, if *small { GpuIndexFormat::Uint16 } else { GpuIndexFormat::Uint32 }); } p.geo = geo; }
        if g.index.is_some() { p.enc.draw_indexed_with_instance_count_and_first_index(g.range.1, g.instances, g.range.0); } else { p.enc.draw_with_instance_count_and_first_vertex(g.range.1, g.instances, g.range.0); } self.stats.draws += 1; self.stats.tris += g.range.1 / 3 * g.instances; true
    }
    /// everything below root that this view shows, opaque things first and front to back, then what one can see through from the back forwards. shadow: with each node's shadow material instead
    pub fn draw(&mut self, p: &mut Pass, root: Node, v: &View, shadow: bool) {
        let (mut solid, mut clear) = (vec![], vec![]); let mut l = vec![root];
        while let Some(n) = l.pop() {
            let d = &self.nodes[n.0 as usize]; if !d.visible { continue; } l.extend(d.kids.iter().rev()); let (Some(g), true) = (d.geo, d.layers & v.layers != 0) else { continue }; let Some(m) = (if shadow { d.depth } else { d.mat }) else { continue };
            if d.cull && !v.frustum.sees(&d.sphere) { continue; } let c = d.sphere.c; let e = &v.vp.0; let z = e[3] * c.x + e[7] * c.y + e[11] * c.z + e[15]; let q = Item { order: d.order, mat: m.0, z, node: n.0, geo: g.0 }; self.prog_of(m); if self.mats[m.0 as usize].state.unwrap().transparent { clear.push(q) } else { solid.push(q) }
        }
        solid.sort_by(|a: &Item, b: &Item| a.order.cmp(&b.order).then(a.mat.cmp(&b.mat)).then(a.z.total_cmp(&b.z)).then(a.node.cmp(&b.node))); clear.sort_by(|a: &Item, b: &Item| a.order.cmp(&b.order).then(b.z.total_cmp(&a.z)).then(a.node.cmp(&b.node)));
        for q in solid.iter().chain(&clear) { self.one(p, Mat(q.mat), q.geo, Some(q.node), Some(v.off)); }
    }
    /// one full-screen triangle
    pub fn fill(&mut self, p: &mut Pass, m: Mat) -> bool { let t = self.tri.0; let i = self.prog_of(m); let v = if self.gpu.uses_frame(i) { Some(self.view(&M4::ID, &M4::ID, ZERO, 0).off) } else { None }; self.one(p, m, t, None, v) }
    /// the triangle that covers a picture, for a node that is drawn like one: the sky
    pub fn cover(&self) -> Geo { self.tri }
    /// a pass of its own for one full-screen triangle; false if its shader is not ready, and then nothing was drawn
    pub fn full(&mut self, m: Mat, t: &Target) -> bool { let mut p = self.pass(t); let ok = self.fill(&mut p, m); self.end(p); ok }

    // ---- getting ready
    /// have the pipelines built that this node will need for these targets
    pub fn warm_one(&mut self, n: Node, into: &[Into_], shadow: bool) { let d = &self.nodes[n.0 as usize]; let (Some(g), Some(m)) = (d.geo, if shadow { d.depth } else { d.mat }) else { return }; let (shape, mirror) = (self.geos[g.0 as usize].shape, d.mirror); for i in into { self.ask(m, shape, i, mirror); } }
    /// the smaller sizes of a picture that was just drawn
    pub fn mips(&mut self, t: Tex) { self.begin(); let e = self.enc.take().unwrap(); self.gpu.mipmaps(t, &e); self.enc = Some(e); }
    fn ask(&mut self, m: Mat, shape: u32, into: &Into_, mirror: bool) -> u32 { let prog = self.prog_of(m); let state = self.mats[m.0 as usize].state.unwrap(); self.gpu.pipeline(&PipeKey { prog, shape, state, into: *into, mirror }) }
    pub fn warm_full(&mut self, m: Mat, t: &Target) { let s = self.geos[self.tri.0 as usize].shape; let i = self.kind(t); self.ask(m, s, &i, false); }
    /// draw this once, as soon as its shader is built, and never again: noise, tables of light. In the order they were noted
    pub fn bake(&mut self, m: Mat, t: Target) { self.warm_full(m, &t); self.bakes.push(Box::new(move |g| { g.full(m, &t); })); }
    /// …or something else that can only be done then
    pub fn bake_with(&mut self, f: impl FnOnce(&mut Gfx) + 'static) { self.bakes.push(Box::new(f)); }
    pub fn run_bakes(&mut self) { for f in std::mem::take(&mut self.bakes) { f(self); self.submit(); } }
    /// is everything that was asked for built?
    pub fn settled(&self) -> bool { *self.gpu.pending.borrow() == 0 }
    /// a place where work that was waited for leaves what is to be done with the result
    pub fn inbox(&self) -> Inbox { Inbox(self.jobs.clone()) }
    pub fn pump(&mut self) { loop { let l: Vec<Job> = std::mem::take(&mut *self.jobs.borrow_mut()); if l.is_empty() { return; } for f in l { f(self); } } }
}
#[derive(Clone)]
pub struct Inbox(Rc<RefCell<Vec<Job>>>);
impl Inbox { pub fn put(&self, f: impl FnOnce(&mut Gfx) + 'static) { self.0.borrow_mut().push(Box::new(f)); } }

/// whose values: a set's, a material's own, or a node's own
pub enum Owner { Set(Set), Mat(Mat), Node(Node) }
impl From<Set> for Owner { fn from(s: Set) -> Owner { Owner::Set(s) } }
impl From<Mat> for Owner { fn from(m: Mat) -> Owner { Owner::Mat(m) } }
impl From<Node> for Owner { fn from(n: Node) -> Owner { Owner::Node(n) } }

fn bytes_of<T: Copy>(v: &[T]) -> &[u8] { bytes(v) }
fn free_bufs(o: GeoD) { for b in o.bufs { if let Ok(b) = Rc::try_unwrap(b) { b.buf.destroy(); } } }
fn size(k: Kind) -> usize { match k { Kind::F32 => 4, Kind::U8N | Kind::I8N => 1, _ => 2 } }
fn fmt(k: Kind, c: u8) -> &'static str { match (k, c) { (Kind::F32, 1) => "float32", (Kind::F32, 2) => "float32x2", (Kind::F32, 3) => "float32x3", (Kind::F32, _) => "float32x4", (Kind::F16, 2) => "float16x2", (Kind::F16, _) => "float16x4", (Kind::U8N, _) => "unorm8x4", (Kind::I8N, _) => "snorm8x4", (Kind::U16N, 2) => "unorm16x2", (Kind::U16N, _) => "unorm16x4", (Kind::I16N, 2) => "snorm16x2", (Kind::I16N, _) => "snorm16x4" } }
