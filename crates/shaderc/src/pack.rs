//! The game's shader files, put together, translated, checked, and written as one pack for each world.
//!
//! A file holds programs: `//! program name kind`, then `//! world wet|dry`, `//! state …`, `//! define A` (always), `//! variant A B=2` lines (one set of #defines each, `-` for none),
//! then its sections, `//! vs`, `//! surf` … What they are put into is the pair inc/<kind>_vs.glsl, inc/<kind>_fs.glsl, where `#include "@surf"` stands for a section.
use crate::{emit::Frame, parse::*, *};
use std::collections::HashMap;
use std::path::Path;

#[derive(Default, Debug)]
pub struct Source {
    pub name: String,
    pub kind: String,
    pub world: Option<String>,
    pub state: String,
    pub define: String,
    pub variants: Vec<String>,
    pub sec: HashMap<String, String>,
}
pub fn read(src: &str) -> Vec<Source> {
    let (mut out, mut cur): (Vec<Source>, String) = (vec![], String::new());
    for l in src.lines() {
        if let Some(d) = l.strip_prefix("//! ") {
            let (k, v) = d.split_once(' ').unwrap_or((d, ""));
            match k {
                "program" => {
                    let (n, kind) = v.split_once(' ').unwrap();
                    out.push(Source { name: n.into(), kind: kind.trim().into(), ..Default::default() })
                }
                "world" => out.last_mut().unwrap().world = Some(v.into()),
                "state" => out.last_mut().unwrap().state = v.into(),
                "define" => out.last_mut().unwrap().define = v.into(),
                "variant" => out.last_mut().unwrap().variants.push(if v == "-" { "".into() } else { v.into() }),
                _ => {
                    cur = k.into();
                    out.last_mut().unwrap().sec.insert(cur.clone(), String::new());
                }
            }
        } else if let Some(p) = out.last_mut() {
            if let Some(s) = p.sec.get_mut(&cur) {
                s.push_str(l);
                s.push('\n');
            }
        }
    }
    out
}
fn include(t: &str, inc: &HashMap<String, String>, p: &Source, depth: u8) -> Result<String, String> {
    if depth > 12 {
        return Err("includes go round in a circle".into());
    }
    let mut o = String::with_capacity(t.len());
    for l in t.lines() {
        if let Some(n) = l.trim().strip_prefix("#include \"").and_then(|n| n.split('"').next()) {
            let s = if let Some(k) = n.strip_prefix('@') {
                match p.sec.get(k) {
                    Some(s) => s.clone(),
                    None if k == "outs" => "layout(location=0) out vec4 o;".into(),
                    None => continue,
                }
            } else {
                inc.get(n).ok_or(format!("no inc/{n}.glsl"))?.clone()
            };
            o += &include(&s, inc, p, depth + 1)?;
        } else {
            o += l;
        }
        o.push('\n');
    }
    Ok(o)
}
/// finished GLSL for one variant
pub fn assemble(p: &Source, defs: &str, inc: &HashMap<String, String>) -> Result<(String, String), String> {
    let head: String = defs.split_whitespace().map(|d| match d.split_once('=') { Some((a, b)) => format!("#define {a} {b}\n"), None => format!("#define {d}\n") }).collect();
    let part = |k: &str| include(inc.get(&format!("{}_{k}", p.kind)).ok_or(format!("no inc/{}_{k}.glsl", p.kind))?, inc, p, 0).map(|s| head.clone() + &s);
    Ok((part("vs")?, part("fs")?))
}

fn ty(t: &Ty) -> (&'static str, usize) {
    match t {
        Ty::Float => ("f", 1),
        Ty::Int => ("i", 1),
        Ty::Uint => ("u", 1),
        Ty::Bool => ("b", 1),
        Ty::Vec(e, n) if **e == Ty::Float => (["", "", "f2", "f3", "f4"][*n as usize], 1),
        Ty::Vec(e, n) if **e == Ty::Int => (["", "", "i2", "i3", "i4"][*n as usize], 1),
        Ty::Mat(3, 3) => ("m3", 1),
        Ty::Mat(4, 4) => ("m4", 1),
        Ty::Mat(2, 2) => ("m2", 1),
        Ty::Array(e, n) => (ty(e).0, *n),
        t => panic!("{t:?} in a block"),
    }
}
/// declarations at the outermost level, so that what modules have in common is stored once
fn chunks(src: &str) -> Vec<String> {
    let (mut o, mut cur, mut d) = (vec![], String::new(), 0i32);
    for l in src.lines() {
        let l = l.trim();
        if l.is_empty() {
            continue;
        }
        cur += l;
        cur.push('\n');
        d += l.matches(['{', '(']).count() as i32 - l.matches(['}', ')']).count() as i32;
        if d == 0 && (l.ends_with(';') || l.ends_with('}')) {
            o.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        o.push(cur);
    }
    o
}

pub struct Built {
    pub text: String,
    pub programs: usize,
    pub raw: usize,
    /// name, WGSL: for the tools
    pub modules: Vec<(String, String)>,
}
/// every program of one world. dry: with the DRY define
pub fn build(dir: &Path, frame: &Frame, dry: bool) -> Result<Built, String> {
    let files = |d: &Path| -> Vec<(String, String)> { let mut v: Vec<_> = std::fs::read_dir(d).unwrap().filter_map(|f| { let p = f.unwrap().path(); (p.extension()? == "glsl").then(|| (p.file_stem().unwrap().to_string_lossy().into_owned(), std::fs::read_to_string(&p).unwrap())) }).collect(); v.sort(); v };
    let inc: HashMap<_, _> = files(&dir.join("inc")).into_iter().collect();
    let mut b = Built { text: String::new(), programs: 0, raw: 0, modules: vec![] };
    let (mut table, mut ids): (Vec<String>, HashMap<String, usize>) = (vec![], HashMap::new());
    let (mut errs, mut body) = (vec![], String::new());
    for (file, src) in files(dir).into_iter().filter(|f| f.0 != "frame") {
        for mut p in read(&src) {
            if p.world.as_deref().is_some_and(|w| w != if dry { "dry" } else { "wet" }) {
                continue;
            }
            if p.variants.is_empty() {
                p.variants.push(String::new());
            }
            for v in &p.variants {
                let full = if v.is_empty() { p.name.clone() } else { format!("{} {v}", p.name) };
                let ms = v.split_whitespace().any(|d| d == "MS");
                let r = assemble(&p, &format!("{} {} {v}", if dry { "DRY" } else { "" }, p.define), &inc).and_then(|(vs, fs)| compile(frame, &vs, &fs, &["tD"]));
                let mut q = match r {
                    Ok(q) => q,
                    Err(e) => {
                        errs.push(format!("{file}: {full}: {}", e.chars().take(400).collect::<String>()));
                        continue;
                    }
                };
                if ms {
                    // the scene's depth with more than one sample a pixel cannot be filtered or resolved: read the first
                    q.fs = q.fs.replace("texture_depth_2d", "texture_depth_multisampled_2d").replace("textureSample(tD, tD_s, vUv)", "textureLoad(tD, vec2i(vUv * vec2f(textureDimensions(tD))), 0)").lines().filter(|l| !l.contains("var tD_s")).collect::<Vec<_>>().join("\n");
                    q.tex.iter_mut().filter(|t| t.name == "tD").for_each(|t| t.samp = None);
                }
                for (k, s) in [("vs", &q.vs), ("fs", &q.fs)] {
                    b.raw += s.len();
                    if let Err(e) = check(s) {
                        errs.push(format!("{file}: {full}.{k}: {}", e.lines().take(12).collect::<Vec<_>>().join("\n")));
                    }
                    b.modules.push((format!("{full}.{k}").replace(' ', "+"), s.clone()));
                }
                b.programs += 1;
                writeln!(body, "P {full}|{}|{}|{}{}", p.state, q.size, q.frame as u8, q.obj as u8).unwrap();
                for f in &q.fields {
                    let (t, n) = ty(&f.ty);
                    writeln!(body, "F {} {t} {n} {} {}", f.name, matches!(f.ty, Ty::Array(..)) as u8, f.off).unwrap();
                }
                for t in &q.tex {
                    let d = match t.dim { _ if t.depth && ms => "ms", _ if t.depth => "depth", Dim::D2 => "2d", Dim::D2Array => "array", Dim::D3 => "3d", Dim::Cube => "cube", Dim::Shadow => "shadow" };
                    writeln!(body, "T {} {d} {} {}", t.name, t.bind, t.samp.unwrap_or(0)).unwrap();
                }
                for a in &q.attrs {
                    writeln!(body, "A {} {} {}", a.0, ty(&a.1).0, a.2).unwrap();
                }
                for (k, s) in [("V", &q.vs), ("W", &q.fs)] {
                    let l: Vec<String> = chunks(s).into_iter().map(|c| { let n = table.len(); ids.entry(c.clone()).or_insert_with(|| { table.push(c); n }).to_string() }).collect();
                    writeln!(body, "{k} {}", l.join(" ")).unwrap();
                }
            }
        }
    }
    if !errs.is_empty() {
        return Err(errs.join("\n"));
    }
    b.text = format!("{}\n", table.len());
    for c in &table {
        write!(b.text, "{}\n{c}", c.len()).unwrap();
    }
    b.text += &body;
    Ok(b)
}

/// the shared block as a Rust struct with the same places for everything
pub fn frame_rs(f: &Frame) -> String {
    let (l, size) = fields(&f.uni);
    let mut o = String::from("//! Written by `shaderc pack` from shaders/frame.glsl. Do not edit.\n#![allow(non_snake_case)]\n/// what every surface shares; laid out as the shaders see it\n#[repr(C)]\n#[derive(Clone, Copy, Debug, PartialEq)]\npub struct U {\n");
    let (mut at, mut pads, mut init) = (0, 0, String::new());
    for q in &l {
        if q.off > at {
            writeln!(o, "    _p{pads}: [f32; {}],", (q.off - at) / 4).unwrap();
            write!(init, "_p{pads}: [0.; {}], ", (q.off - at) / 4).unwrap();
            pads += 1;
        }
        let one = |t: &Ty| -> (String, String) { match t { Ty::Float => ("f32".into(), "0.".into()), Ty::Int => ("i32".into(), "0".into()), Ty::Vec(_, n) => (format!("[f32; {n}]"), format!("[0.; {n}]")), Ty::Mat(3, _) => ("[f32; 12]".into(), "[0.; 12]".into()), Ty::Mat(..) => ("[f32; 16]".into(), "[0.; 16]".into()), t => panic!("{t:?}") } };
        let (t, z) = match &q.ty { Ty::Array(e, n) => { assert!(lay(e).0 > 8); (format!("[[f32; 4]; {n}]"), format!("[[0.; 4]; {n}]")) } t => one(t) };
        writeln!(o, "    pub {}: {t},", q.name).unwrap();
        write!(init, "{}: {z}, ", q.name).unwrap();
        at = q.off + lay(&q.ty).0;
    }
    if size > at {
        writeln!(o, "    _p{pads}: [f32; {}],", (size - at) / 4).unwrap();
        write!(init, "_p{pads}: [0.; {}], ", (size - at) / 4).unwrap();
    }
    writeln!(o, "}}\nimpl Default for U {{\n    fn default() -> Self {{\n        Self {{ {init}}}\n    }}\n}}\nconst _: () = assert!(std::mem::size_of::<U>() == {size});").unwrap();
    o
}
