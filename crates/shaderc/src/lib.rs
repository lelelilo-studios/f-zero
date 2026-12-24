pub mod emit;
pub mod lex;
pub mod parse;
use emit::*;
use parse::*;
use std::collections::{BTreeMap, HashSet};
use std::fmt::Write;

#[derive(Debug, Clone)]
pub struct Field {
    pub name: String,
    pub ty: Ty,
    pub off: u32,
}
#[derive(Debug, Clone)]
pub struct Tex {
    pub name: String,
    pub dim: Dim,
    pub depth: bool,
    pub bind: u32,
    /// where its sampler sits, if it is ever filtered
    pub samp: Option<u32>,
}
#[derive(Debug, Clone, Default)]
pub struct Program {
    pub vs: String,
    pub fs: String,
    pub fields: Vec<Field>,
    pub size: u32,
    pub tex: Vec<Tex>,
    pub attrs: Vec<(String, Ty, u32)>,
    pub frame: bool,
    pub obj: bool,
}

/// size and alignment in a uniform block
pub fn lay(t: &Ty) -> (u32, u32) {
    match t {
        Ty::Vec(_, 2) => (8, 8),
        Ty::Vec(_, 3) => (12, 16),
        Ty::Vec(_, _) => (16, 16),
        Ty::Mat(2, _) => (16, 8),
        Ty::Mat(c, _) => (16 * *c as u32, 16),
        Ty::Array(e, n) => (*n as u32 * lay(e).0.next_multiple_of(16), 16),
        _ => (4, 4),
    }
}
pub fn fields(list: &[(String, Ty)]) -> (Vec<Field>, u32) {
    let (mut off, mut o) = (0u32, Vec::new());
    for (n, t) in list {
        let (s, a) = lay(t);
        off = off.next_multiple_of(a);
        o.push(Field { name: n.clone(), ty: t.clone(), off });
        off += s;
    }
    (o, off.next_multiple_of(16).max(16))
}
fn block(name: &str, l: &[(String, Ty)]) -> String {
    format!("struct {name} {{\n{}}}\n", l.iter().map(|(n, t)| format!("  {}: {},\n", safe(n), block_ty(t))).collect::<String>())
}
fn tex_decl(o: &mut String, group: u32, t: &Tex) {
    let n = safe(&t.name);
    let w = if t.depth { "texture_depth_2d".into() } else { wty(&Ty::Sampler(t.dim)) };
    writeln!(o, "@group({group}) @binding({}) var {n}: {w};", t.bind).unwrap();
    if let Some(s) = t.samp {
        writeln!(o, "@group({group}) @binding({s}) var {n}_s: {};", if t.dim == Dim::Shadow { "sampler_comparison" } else { "sampler" }).unwrap();
    }
}

/// the block every view shares, from its GLSL declarations
pub fn frame_of(src: &str) -> Result<Frame, String> {
    let u = Parser::new(lex::preprocess(src)?).unit()?;
    let mut f = Frame::default();
    for g in u.globals {
        match g.var.ty {
            Ty::Sampler(d) => f.tex.push((g.var.name, d)),
            t => f.uni.push((g.var.name, t)),
        }
    }
    Ok(f)
}
/// binding of the frame's textures: block at 0, then texture and sampler by turns
pub fn frame_tex(f: &Frame) -> Vec<Tex> {
    f.tex.iter().enumerate().map(|(i, (n, d))| Tex { name: n.clone(), dim: *d, depth: false, bind: 1 + 2 * i as u32, samp: Some(2 + 2 * i as u32) }).collect()
}

/// one program from finished GLSL. depth: names of plain samplers that will be given a depth texture
pub fn compile(frame: &Frame, vs: &str, fs: &str, depth: &[&str]) -> Result<Program, String> {
    let unit = |s: &str, k: &str| -> Result<Unit, String> { Parser::new(lex::preprocess(s).map_err(|e| format!("{k}: {e}"))?).unit().map_err(|e| format!("{k}: {e}")) };
    let (uv, uf) = (unit(vs, "vertex")?, unit(fs, "fragment")?);
    let depth: HashSet<String> = depth.iter().map(|s| s.to_string()).collect();
    let sf = Stage::new(&uf, Kind::Frag, frame, &depth).map_err(|e| format!("fragment {e}"))?;
    let sv = Stage::new(&uv, Kind::Vert, frame, &depth).map_err(|e| format!("vertex {e}"))?;
    let mut locs = BTreeMap::new();
    for (i, g) in sf.varyings(Store::In).iter().enumerate() {
        locs.insert(g.var.name.clone(), i as u32);
    }
    for n in locs.keys() {
        if !sv.varyings(Store::Out).iter().any(|g| g.var.name == *n) {
            return Err(format!("the vertex shader never writes {n}"));
        }
    }
    // one block for both stages, big things first so that nothing is lost to padding
    let mut list: Vec<(String, Ty)> = Vec::new();
    for u in [&uv, &uf] {
        for g in &u.globals {
            let n = &g.var.name;
            if g.store == Store::Uniform && (sv.mats.contains(n) || sf.mats.contains(n)) {
                match list.iter().find(|q| q.0 == *n) {
                    Some(q) if q.1 != g.var.ty => return Err(format!("{n} has two types")),
                    Some(_) => {}
                    None => list.push((n.clone(), g.var.ty.clone())),
                }
            }
        }
    }
    list.sort_by_key(|q| std::cmp::Reverse(lay(&q.1).1));
    let (fields, size) = fields(&list);
    let ft = frame_tex(frame);
    let (mut tex, mut bind) = (Vec::new(), 1);
    for u in [&uv, &uf] {
        for g in &u.globals {
            let (Ty::Sampler(dim), n) = (&g.var.ty, &g.var.name) else { continue };
            if !(sv.texs.contains(n) || sf.texs.contains(n)) || ft.iter().any(|t| t.name == *n) || tex.iter().any(|t: &Tex| t.name == *n) {
                continue;
            }
            let samp = (sv.sampled.contains(n) || sf.sampled.contains(n)).then_some(bind + 1);
            tex.push(Tex { name: n.clone(), dim: *dim, depth: depth.contains(n), bind, samp });
            bind += 1 + samp.is_some() as u32;
        }
    }
    let mut p = Program { frame: sv.frames || sf.frames || ft.iter().any(|t| sv.texs.contains(&t.name) || sf.texs.contains(&t.name)), obj: !sv.objs.is_empty() || !sf.objs.is_empty(), fields, size: if list.is_empty() { 0 } else { size }, tex, ..Default::default() };
    let head = |s: &Stage| {
        let mut o = String::from("diagnostic(off, derivative_uniformity);\n");
        if s.frames {
            o += &block("Frame", &frame.uni);
            o += "@group(0) @binding(0) var<uniform> frame: Frame;\n";
        }
        if !s.mats.is_empty() {
            o += &block("Mat", &list);
            o += "@group(1) @binding(0) var<uniform> mat: Mat;\n";
        }
        if !s.objs.is_empty() {
            o += &block("Obj", &OBJ.iter().map(|q| (q.0.to_string(), q.1.clone())).collect::<Vec<_>>());
            o += "@group(2) @binding(0) var<uniform> obj: Obj;\n";
        }
        for t in ft.iter().filter(|t| s.texs.contains(&t.name)) {
            tex_decl(&mut o, 0, t);
        }
        for t in p.tex.iter().filter(|t| s.texs.contains(&t.name)) {
            tex_decl(&mut o, 1, t);
        }
        o
    };
    let (hv, hf) = (head(&sv), head(&sf));
    p.fs = hf + &sf.finish(&locs, &mut vec![])?;
    p.vs = hv + &sv.finish(&locs, &mut p.attrs)?;
    Ok(p)
}

/// does the browser's own rule book accept it?
pub fn check(src: &str) -> Result<(), String> {
    let m = naga::front::wgsl::parse_str(src).map_err(|e| e.emit_to_string(src))?;
    naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::default()).validate(&m).map_err(|e| e.emit_to_string(src))?;
    Ok(())
}
