//! The tree, with types worked out, as WGSL. One Stage per entry point; only what main() reaches is written.
use crate::parse::*;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write;

type R<T> = Result<T, String>;

/// What every surface shares: one uniform block and a few textures, bound once per view.
#[derive(Default, Clone)]
pub struct Frame {
    pub uni: Vec<(String, Ty)>,
    pub tex: Vec<(String, Dim)>,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Vert,
    Frag,
}

/// Names WGSL keeps for itself, or that the generated code relies on.
const TAKEN: &str = " alias break case const const_assert continue continuing default diagnostic discard else enable false fn for if let loop override requires return struct switch true var while NULL Self abstract active alignas alignof as asm asm_fragment async attribute auto await become binding_array cast catch class co_await co_return co_yield coherent column_major common compile compile_fragment concept const_cast consteval constexpr constinit crate debugger decltype delete demote demote_to_helper do dynamic_cast enum explicit export extends extern external fallthrough filter final finally friend from fxgroup get goto groupshared highp impl implements import inline instanceof interface layout lowp macro macro_rules match mediump meta mod module move mut mutable namespace new nil noexcept noinline nointerpolation noperspective null nullptr of operator package packoffset partial pass patch pixelfragment precise precision premerge priv protected pub public readonly ref regardless register reinterpret_cast require resource restrict self set shared sizeof smooth snorm static static_assert static_cast std subroutine super target template this thread_local throw trait try type typedef typeid typename typeof union unless unorm unsafe unsized use using varying virtual volatile wgsl where with writeonly yield bool f16 f32 i32 u32 vec2 vec3 vec4 vec2f vec3f vec4f vec2i vec3i vec4i vec2u mat2x2f mat3x3f mat4x4f array ptr sampler texture_2d frame mat obj select fract mix min max clamp abs sign floor ceil round sin cos tan asin acos atan atan2 exp exp2 log log2 pow sqrt inverseSqrt dot cross length distance normalize reflect refract smoothstep step saturate dpdx dpdy fwidth any all textureSample textureLoad textureSampleLevel textureSampleGrad textureSampleCompareLevel textureDimensions fs vs ";

pub fn safe(n: &str) -> String {
    if TAKEN.contains(&format!(" {n} ")) || n == "_" || n.starts_with("__") { format!("{n}_") } else { n.into() }
}

pub fn wty(t: &Ty) -> String {
    match t {
        Ty::Void => "void".into(),
        Ty::Bool => "bool".into(),
        Ty::Int => "i32".into(),
        Ty::Uint => "u32".into(),
        Ty::Float => "f32".into(),
        Ty::Vec(e, n) => match **e {
            Ty::Float => format!("vec{n}f"),
            Ty::Int => format!("vec{n}i"),
            Ty::Uint => format!("vec{n}u"),
            _ => format!("vec{n}<bool>"),
        },
        Ty::Mat(c, r) => format!("mat{c}x{r}f"),
        Ty::Struct(s) => safe(s),
        Ty::Array(e, n) => format!("array<{}, {n}>", wty(e)),
        Ty::Sampler(d) => match d {
            Dim::D2 => "texture_2d<f32>",
            Dim::D2Array => "texture_2d_array<f32>",
            Dim::D3 => "texture_3d<f32>",
            Dim::Cube => "texture_cube<f32>",
            Dim::Shadow => "texture_depth_2d",
        }
        .into(),
    }
}
fn tag(t: &Ty) -> String {
    match t {
        Ty::Vec(e, n) => format!("{}{n}", tag(e)),
        Ty::Mat(c, _) => format!("m{c}"),
        Ty::Array(e, n) => format!("a{n}{}", tag(e)),
        Ty::Struct(s) => s.to_lowercase(),
        Ty::Float => "f".into(),
        Ty::Int => "i".into(),
        Ty::Uint => "u".into(),
        Ty::Bool => "b".into(),
        _ => "t".into(),
    }
}
fn n_of(t: &Ty) -> u8 {
    if let Ty::Vec(_, n) = t { *n } else { 1 }
}
fn scalar(t: &Ty) -> Ty {
    match t {
        Ty::Vec(e, _) => (**e).clone(),
        Ty::Mat(..) => Ty::Float,
        t => t.clone(),
    }
}
/// in a uniform block everything in an array takes sixteen bytes
fn padded(t: &Ty) -> Option<&'static str> {
    match t {
        Ty::Float | Ty::Int | Ty::Uint => Some(".x"),
        Ty::Vec(_, 2) => Some(".xy"),
        _ => None,
    }
}
/// a field of a uniform block, as WGSL declares it
pub fn block_ty(t: &Ty) -> String {
    match t {
        Ty::Bool => "u32".into(),
        Ty::Array(e, n) if padded(e).is_some() => format!("array<vec4<{}>, {n}>", wty(&scalar(e))),
        t => wty(t),
    }
}

#[derive(Clone)]
struct Local {
    ty: Ty,
    out: String,
}

pub struct Stage<'a> {
    u: &'a Unit,
    kind: Kind,
    frame: &'a Frame,
    depth: &'a HashSet<String>,
    scopes: Vec<HashMap<String, Local>>,
    pre: Vec<String>,
    lines: Vec<String>,
    ind: usize,
    tmp: u32,
    back: Vec<(String, String)>,
    ret: Ty,
    queue: Vec<usize>,
    done: BTreeMap<usize, Vec<String>>,
    names: HashMap<usize, String>,
    // what turned out to be used
    pub mats: BTreeSet<String>,
    pub objs: BTreeSet<String>,
    pub frames: bool,
    pub texs: BTreeSet<String>,
    pub sampled: BTreeSet<String>,
    globals: BTreeSet<usize>,
    structs: BTreeSet<String>,
    builtins: BTreeSet<&'static str>,
    helpers: BTreeSet<&'static str>,
}

pub const OBJ: &[(&str, Ty)] = &[("modelMatrix", Ty::Mat(4, 4))];

impl<'a> Stage<'a> {
    pub fn new(u: &'a Unit, kind: Kind, frame: &'a Frame, depth: &'a HashSet<String>) -> R<Self> {
        let mut names = HashMap::new();
        let mut count: HashMap<&str, usize> = HashMap::new();
        for f in &u.funcs {
            *count.entry(&f.name).or_default() += 1;
        }
        for (i, f) in u.funcs.iter().enumerate() {
            let mut n = safe(&f.name);
            if count[f.name.as_str()] > 1 {
                for p in &f.params {
                    n += "_";
                    n += &tag(&p.ty);
                }
            }
            if f.name == "main" {
                n = "main_".into();
            }
            names.insert(i, n);
        }
        let mut s = Stage { u, kind, frame, depth, scopes: vec![], pre: vec![], lines: vec![], ind: 0, tmp: 0, back: vec![], ret: Ty::Void, queue: vec![], done: BTreeMap::new(), names, mats: BTreeSet::new(), objs: BTreeSet::new(), frames: false, texs: BTreeSet::new(), sampled: BTreeSet::new(), globals: BTreeSet::new(), structs: BTreeSet::new(), builtins: BTreeSet::new(), helpers: BTreeSet::new() };
        let m = u.funcs.iter().position(|f| f.name == "main").ok_or("no main()")?;
        s.queue.push(m);
        while let Some(i) = s.queue.pop() {
            if s.done.contains_key(&i) {
                continue;
            }
            s.done.insert(i, vec![]);
            let l = s.func(i).map_err(|e| format!("{}(): {e}", u.funcs[i].name))?;
            s.done.insert(i, l);
        }
        // globals that start from a value pull in whatever that value uses
        Ok(s)
    }

    // ---- types
    fn field(&self, t: &Ty, f: &str) -> R<Ty> {
        match t {
            Ty::Struct(s) => self.u.structs.iter().find(|q| q.0 == *s).and_then(|q| q.1.iter().find(|v| v.name == f)).map(|v| v.ty.clone()).ok_or(format!("no field {f} in {s}")),
            Ty::Vec(e, _) => Ok(if f.len() == 1 { (**e).clone() } else { vecn((**e).clone(), f.len() as u8) }),
            Ty::Float => Ok(if f.len() == 1 { Ty::Float } else { vecn(Ty::Float, f.len() as u8) }),
            _ => Err(format!("no .{f} on {t:?}")),
        }
    }
    fn elem(&self, t: &Ty) -> R<Ty> {
        match t {
            Ty::Array(e, _) | Ty::Vec(e, _) => Ok((**e).clone()),
            Ty::Mat(_, r) => Ok(vecn(Ty::Float, *r)),
            _ => Err(format!("cannot index {t:?}")),
        }
    }

    // ---- names
    fn look(&mut self, n: &str) -> R<(String, Ty)> {
        for s in self.scopes.iter().rev() {
            if let Some(l) = s.get(n) {
                return Ok((l.out.clone(), l.ty.clone()));
            }
        }
        let b: Option<(&'static str, Ty)> = match n {
            "gl_FragCoord" => Some(("gl_FragCoord", vecn(Ty::Float, 4))),
            "gl_Position" => Some(("gl_Position", vecn(Ty::Float, 4))),
            "gl_FrontFacing" => Some(("gl_FrontFacing", Ty::Bool)),
            "gl_InstanceID" => Some(("gl_InstanceID", Ty::Int)),
            "gl_VertexID" => Some(("gl_VertexID", Ty::Int)),
            "gl_FragDepth" => Some(("gl_FragDepth", Ty::Float)),
            _ => None,
        };
        if let Some((n, t)) = b {
            self.builtins.insert(n);
            return Ok((n.into(), t));
        }
        let Some(i) = self.u.globals.iter().position(|g| g.var.name == n) else { return Err(format!("what is {n}?")) };
        let g = &self.u.globals[i];
        let ty = g.var.ty.clone();
        if g.store == Store::Uniform {
            if let Ty::Sampler(_) = ty {
                self.texs.insert(n.into());
                return Ok((safe(n), ty));
            }
            let b = if let Some(f) = self.frame.uni.iter().find(|q| q.0 == n) {
                let same = match (&f.1, &ty) { (Ty::Array(a, x), Ty::Array(b, y)) => a == b && x >= y, (a, b) => a == b };
                if !same {
                    return Err(format!("{n} is {:?} for the frame but {:?} here", f.1, ty));
                }
                self.frames = true;
                "frame"
            } else if OBJ.iter().any(|q| q.0 == n) {
                self.objs.insert(n.into());
                "obj"
            } else {
                self.mats.insert(n.into());
                "mat"
            };
            let e = format!("{b}.{}", safe(n));
            return Ok((if ty == Ty::Bool { format!("({e} != 0u)") } else { e }, ty));
        }
        if let Ty::Struct(s) = &ty {
            self.structs.insert(s.clone());
        }
        self.globals.insert(i);
        Ok((safe(n), ty))
    }
    fn fresh(&mut self) -> String {
        self.tmp += 1;
        format!("t{}_", self.tmp)
    }
    fn declare(&mut self, n: &str, ty: Ty) -> String {
        let out = safe(n);
        if let Ty::Struct(s) = &ty {
            self.structs.insert(s.clone());
        }
        self.scopes.last_mut().unwrap().insert(n.into(), Local { ty, out: out.clone() });
        out
    }

    // ---- expressions: text, type, how tightly the outermost operator binds
    fn e(&mut self, x: &Ex) -> R<(String, Ty)> {
        let (s, t, _) = self.ex(x)?;
        Ok((s, t))
    }
    /// as an operand: in brackets unless it is a single thing
    fn at(&mut self, x: &Ex) -> R<(String, Ty)> {
        let (s, t, p) = self.ex(x)?;
        Ok((if p < 20 { format!("({s})") } else { s }, t))
    }
    fn heavy(&self, x: &Ex) -> bool {
        match x {
            Ex::Call(n, a) => self.u.funcs.iter().any(|f| f.name == *n) || n.starts_with("tex") || a.iter().any(|a| self.heavy(a)),
            Ex::Make(_, a) | Ex::Comma(a) => a.iter().any(|a| self.heavy(a)),
            Ex::Bin(_, a, b) | Ex::At(a, b) => self.heavy(a) || self.heavy(b),
            Ex::Set(..) | Ex::Step(..) => true,
            Ex::Un(_, a) | Ex::Dot(a, _) => self.heavy(a),
            Ex::Tern(a, b, c) => self.heavy(a) || self.heavy(b) || self.heavy(c),
            _ => false,
        }
    }
    fn ex(&mut self, x: &Ex) -> R<(String, Ty, u8)> {
        Ok(match x {
            Ex::Int(s) => (s.clone(), if s.ends_with('u') { Ty::Uint } else { Ty::Int }, 20),
            Ex::Float(s) => (s.clone(), Ty::Float, 20),
            Ex::Bool(b) => (b.to_string(), Ty::Bool, 20),
            Ex::Id(n) => {
                let (s, t) = self.look(n)?;
                (s, t, 20)
            }
            Ex::Un(op, a) => {
                let (s, t) = self.at(a)?;
                (format!("{op}{s}"), t, 12)
            }
            Ex::Bin(op, a, b) => self.bin(op, a, b)?,
            Ex::Tern(c, a, b) => {
                let (cs, _) = self.e(c)?;
                if self.heavy(a) || self.heavy(b) {
                    let (t, keep) = (self.fresh(), std::mem::take(&mut self.pre));
                    let (sa, ty) = self.e(a)?;
                    let pa = std::mem::take(&mut self.pre);
                    let (sb, _) = self.e(b)?;
                    let pb = std::mem::replace(&mut self.pre, keep);
                    self.pre.push(format!("var {t}: {};", wty(&ty)));
                    self.pre.push(format!("if ({cs}) {{"));
                    self.pre.extend(pa.into_iter().map(|l| format!("  {l}")));
                    self.pre.push(format!("  {t} = {sa};"));
                    self.pre.push("} else {".into());
                    self.pre.extend(pb.into_iter().map(|l| format!("  {l}")));
                    self.pre.push(format!("  {t} = {sb};"));
                    self.pre.push("}".into());
                    (t, ty, 20)
                } else {
                    let (sa, ty) = self.e(a)?;
                    let (sb, _) = self.e(b)?;
                    if matches!(ty, Ty::Array(..) | Ty::Struct(_) | Ty::Mat(..)) {
                        return Err("?: on something that is not a number".into());
                    }
                    (format!("select({sb}, {sa}, {cs})"), ty, 20)
                }
            }
            Ex::Dot(a, f) => {
                let (s, t) = self.at(a)?;
                let ty = self.field(&t, f)?;
                if t == Ty::Float {
                    return Ok((if f.len() == 1 { s } else { format!("{}({s})", wty(&ty)) }, ty, 20));
                }
                let f = if matches!(t, Ty::Vec(..)) { swz(f) } else { safe(f) };
                (format!("{s}.{f}"), ty, 20)
            }
            Ex::At(a, i) => {
                let (s, t) = self.at(a)?;
                let (i, _) = self.e(i)?;
                let ty = self.elem(&t)?;
                let pad = if let (Ex::Id(n), Ty::Array(e, _)) = (&**a, &t) { if self.is_uniform(n) { padded(e) } else { None } } else { None };
                (format!("{s}[{i}]{}", pad.unwrap_or("")), ty, 20)
            }
            Ex::Make(t, a) => (self.make(t, a)?, t.clone(), 20),
            Ex::Call(n, a) => {
                let (s, t) = self.call(n, a)?;
                (s, t, 20)
            }
            Ex::Set(..) => {
                self.set(x, true)?;
                let Ex::Set(_, l, _) = x else { unreachable!() };
                let (s, t) = self.e(l)?;
                (s, t, 20)
            }
            Ex::Step(op, a) => {
                let (s, t) = self.e(a)?;
                let v = self.fresh();
                self.pre.push(format!("let {v} = {s};"));
                self.pre.push(format!("{s}{op};"));
                (v, t, 20)
            }
            Ex::Comma(v) => {
                for q in &v[..v.len() - 1] {
                    self.effect(q)?;
                }
                return self.ex(&v[v.len() - 1]);
            }
        })
    }
    fn is_uniform(&self, n: &str) -> bool {
        !self.scopes.iter().any(|s| s.contains_key(n)) && self.u.globals.iter().any(|g| g.var.name == n && g.store == Store::Uniform)
    }
    fn bin(&mut self, op: &'static str, a: &Ex, b: &Ex) -> R<(String, Ty, u8)> {
        let p = prec(op);
        let (sa, ta, pa) = self.ex(a)?;
        let (sb, tb, pb) = self.ex(b)?;
        // WGSL will not mix && with ||, nor bits with anything, without brackets
        let loose = matches!(op, "&&" | "||" | "^^" | "&" | "|" | "^" | "<<" | ">>");
        let cmp = matches!(op, "==" | "!=" | "<" | ">" | "<=" | ">=" | "^^");
        let same = |x: &Ex| matches!(x, Ex::Bin(q, ..) if *q == op);
        let l = if pa < p || cmp && pa <= 8 || loose && pa < 20 && !(same(a) && matches!(op, "&&" | "||")) && !(matches!(op, "&&" | "||") && pa >= 7) { format!("({sa})") } else { sa };
        let r = if pb <= p || cmp && pb <= 8 || loose && pb < 20 && !(matches!(op, "&&" | "||") && pb >= 7) { format!("({sb})") } else { sb.clone() };
        Ok(match op {
            "==" | "!=" if matches!(ta, Ty::Vec(..)) => (format!("{}({l} {op} {r})", if op == "==" { "all" } else { "any" }), Ty::Bool, 20),
            "==" | "!=" | "<" | ">" | "<=" | ">=" | "&&" | "||" => (format!("{l} {op} {r}"), Ty::Bool, p),
            "^^" => (format!("({l}) != ({r})"), Ty::Bool, 7),
            "<<" | ">>" => (match &ta { Ty::Vec(_, n) => format!("{l} {op} vec{n}u(u32({sb}))"), _ => format!("{l} {op} u32({sb})") }, ta, 9),
            "*" => {
                let t = match (&ta, &tb) {
                    (Ty::Mat(c, _), Ty::Mat(c2, r2)) if c == r2 => Ty::Mat(*c2, if let Ty::Mat(_, r) = ta { r } else { 0 }),
                    (Ty::Mat(_, r), Ty::Vec(..)) => vecn(Ty::Float, *r),
                    (Ty::Vec(..), Ty::Mat(c, _)) => vecn(Ty::Float, *c),
                    _ => wide(&ta, &tb),
                };
                (format!("{l} * {r}"), t, p)
            }
            // bits want both sides equally wide
            "&" | "|" | "^" if n_of(&ta) != n_of(&tb) => {
                let w = wide(&ta, &tb);
                let s = |x: String, q: &Ty| if n_of(q) == 1 { format!("{}({x})", wty(&w)) } else { x };
                (format!("{} {op} {}", s(l, &ta), s(r, &tb)), w.clone(), p)
            }
            _ => (format!("{l} {op} {r}"), wide(&ta, &tb), p),
        })
    }
    fn make(&mut self, t: &Ty, a: &[Ex]) -> R<String> {
        let v = a.iter().map(|x| self.e(x)).collect::<R<Vec<_>>>()?;
        let w = wty(t);
        Ok(match t {
            Ty::Array(..) => format!("{w}({})", join(&v)),
            Ty::Struct(_) => format!("{w}({})", join(&v)),
            Ty::Float | Ty::Int | Ty::Uint | Ty::Bool => {
                let (s, q) = &v[0];
                if matches!(q, Ty::Vec(..)) { format!("{w}({s}.x)") } else { format!("{w}({s})") }
            }
            Ty::Vec(_, n) => {
                if v.len() == 1 {
                    let m = n_of(&v[0].1);
                    if m > *n {
                        return Ok(format!("{w}({}.{})", br(&v[0].0), &"xyzw"[..*n as usize]));
                    }
                    return Ok(format!("{w}({})", v[0].0));
                }
                let mut left = *n;
                let mut p = Vec::new();
                for (s, q) in &v {
                    let m = n_of(q);
                    if m > left {
                        p.push(format!("{}.{}", br(s), &"xyzw"[..left as usize]));
                        left = 0;
                    } else {
                        // a vector of another kind cannot be a part, only the whole
                        p.push(if m > 1 && scalar(q) != scalar(t) { format!("{}({s})", wty(&vecn(scalar(t), m))) } else if m == 1 && *q != scalar(t) && !s.chars().all(|c| c.is_ascii_digit()) { format!("{}({s})", wty(&scalar(t))) } else { s.clone() });
                        left -= m;
                    }
                }
                if left > 0 {
                    return Err(format!("too few parts for {w}"));
                }
                format!("{w}({})", p.join(", "))
            }
            Ty::Mat(c, r) => {
                if v.len() == 1 {
                    if let Ty::Mat(c2, r2) = v[0].1 {
                        if c2 == *c && r2 == *r {
                            return Ok(v[0].0.clone());
                        }
                        if c2 < *c || r2 < *r {
                            return Err("a bigger matrix from a smaller one".into());
                        }
                        let m = br(&v[0].0);
                        return Ok(format!("{w}({})", (0..*c).map(|i| if r2 == *r { format!("{m}[{i}]") } else { format!("{m}[{i}].{}", &"xyzw"[..*r as usize]) }).collect::<Vec<_>>().join(", ")));
                    }
                    let s = &v[0].0;
                    return Ok(format!("{w}({})", (0..*c).flat_map(|i| (0..*r).map(move |j| (i, j))).map(|(i, j)| if i == j { s.clone() } else { "0.0".into() }).collect::<Vec<_>>().join(", ")));
                }
                format!("{w}({})", join(&v))
            }
            _ => return Err(format!("cannot make {t:?}")),
        })
    }
    fn tex_arg(&mut self, x: &Ex) -> R<(String, String, Dim, bool)> {
        let Ex::Id(n) = x else { return Err("a texture must be named".into()) };
        let (s, t) = self.look(n)?;
        let Ty::Sampler(d) = t else { return Err(format!("{n} is not a texture")) };
        let depth = self.depth.contains(n);
        // handed on as a parameter, a texture brings its sampler along
        Ok((s.clone(), format!("{s}_s"), d, depth))
    }
    fn call(&mut self, n: &str, a: &[Ex]) -> R<(String, Ty)> {
        if self.u.funcs.iter().any(|f| f.name == n) {
            return self.user(n, a);
        }
        if n.starts_with("tex") {
            return self.texture(n, a);
        }
        let v = a.iter().map(|x| self.e(x)).collect::<R<Vec<_>>>()?;
        let big = v.iter().map(|q| q.1.clone()).max_by_key(n_of).ok_or(format!("{n}()"))?;
        let f = |s: &str| (format!("{s}({})", join(&v)), v[0].1.clone());
        // WGSL wants every argument as wide as the widest
        let wide = |s: &str| (format!("{s}({})", v.iter().map(|q| if n_of(&q.1) < n_of(&big) { format!("{}({})", wty(&big), q.0) } else { q.0.clone() }).collect::<Vec<_>>().join(", ")), big.clone());
        Ok(match n {
            "sin" | "cos" | "tan" | "asin" | "acos" | "sinh" | "cosh" | "tanh" | "exp" | "log" | "exp2" | "log2" | "sqrt" | "abs" | "sign" | "floor" | "ceil" | "fract" | "round" | "trunc" | "normalize" | "pow" | "cross" | "reflect" | "refract" | "radians" => f(n),
            "inversesqrt" => f("inverseSqrt"),
            "atan" => f(if v.len() == 2 { "atan2" } else { "atan" }),
            "dFdx" => f("dpdx"),
            "dFdy" => f("dpdy"),
            "fwidth" => f("fwidth"),
            "min" | "max" | "clamp" | "step" | "smoothstep" => wide(n),
            "mix" => {
                if scalar(&v[2].1) == Ty::Bool { (format!("select({}, {}, {})", v[0].0, v[1].0, v[2].0), v[0].1.clone()) } else { (format!("mix({})", join(&v)), v[0].1.clone()) }
            }
            "mod" => {
                let h = match (n_of(&v[0].1), n_of(&v[1].1)) { (1, _) => "mod_f", (2, 1) => "mod_2f", (3, 1) => "mod_3f", (4, 1) => "mod_4f", (2, _) => "mod_2", (3, _) => "mod_3", _ => "mod_4" };
                self.helpers.insert(h);
                f(h)
            }
            "length" | "distance" => (f(n).0, Ty::Float),
            "dot" => if n_of(&v[0].1) == 1 { (format!("({} * {})", br(&v[0].0), br(&v[1].0)), Ty::Float) } else { (f(n).0, Ty::Float) },
            "any" | "all" => (f(n).0, Ty::Bool),
            "not" => (format!("!({})", v[0].0), v[0].1.clone()),
            "lessThan" | "lessThanEqual" | "greaterThan" | "greaterThanEqual" | "equal" | "notEqual" => {
                let o = match n { "lessThan" => "<", "lessThanEqual" => "<=", "greaterThan" => ">", "greaterThanEqual" => ">=", "equal" => "==", _ => "!=" };
                (format!("({} {o} {})", br(&v[0].0), br(&v[1].0)), vecn(Ty::Bool, n_of(&v[0].1)))
            }
            "matrixCompMult" | "transpose" | "determinant" => f(n),
            _ => return Err(format!("no function {n}({})", v.iter().map(|q| tag(&q.1)).collect::<Vec<_>>().join(","))),
        })
    }
    fn texture(&mut self, n: &str, a: &[Ex]) -> R<(String, Ty)> {
        let (t, s, d, depth) = self.tex_arg(&a[0])?;
        let v = a[1..].iter().map(|x| self.e(x)).collect::<R<Vec<_>>>()?;
        let root = if let Ex::Id(n) = &a[0] { n.clone() } else { String::new() };
        if n == "textureSize" {
            let w = if d == Dim::D3 { 3 } else { 2 };
            return Ok((format!("vec{w}i(textureDimensions({t}, {}))", v[0].0), vecn(Ty::Int, w)));
        }
        let four = vecn(Ty::Float, 4);
        let full = |s: String| if depth { format!("vec4f({s})") } else { s };
        if n == "texelFetch" {
            if d == Dim::D2Array {
                let q = br(&v[0].0);
                return Ok((format!("textureLoad({t}, {q}.xy, {q}.z, {})", v[1].0), four));
            }
            return Ok((full(format!("textureLoad({t}, {}, {})", v[0].0, v[1].0)), four));
        }
        self.sampled.insert(root);
        if d == Dim::Shadow {
            let q = br(&v[0].0);
            return Ok((format!("textureSampleCompareLevel({t}, {s}, {q}.xy, {q}.z)"), Ty::Float));
        }
        let uv = if d == Dim::D2Array {
            let q = self.fresh();
            self.pre.push(format!("let {q} = {};", v[0].0));
            format!("{q}.xy, i32({q}.z + 0.5)")
        } else {
            v[0].0.clone()
        };
        let lod = |l: &str| if depth { format!("i32({l})") } else { l.to_string() };
        Ok((
            full(match n {
                "texture" if self.kind == Kind::Vert => format!("textureSampleLevel({t}, {s}, {uv}, {})", lod("0.0")),
                "texture" if v.len() == 2 => format!("textureSampleBias({t}, {s}, {uv}, {})", v[1].0),
                "texture" => format!("textureSample({t}, {s}, {uv})"),
                "textureLod" => format!("textureSampleLevel({t}, {s}, {uv}, {})", lod(&v[1].0)),
                "textureGrad" => format!("textureSampleGrad({t}, {s}, {uv}, {}, {})", v[1].0, v[2].0),
                _ => return Err(format!("no {n}")),
            }),
            four,
        ))
    }
    fn user(&mut self, n: &str, a: &[Ex]) -> R<(String, Ty)> {
        let mut v = Vec::new();
        let mut tys = Vec::new();
        for x in a {
            if let Ex::Id(k) = x {
                let local = self.scopes.iter().any(|s| s.contains_key(k));
                if let (false, Some(Ty::Sampler(d))) = (local, self.u.globals.iter().find(|g| g.var.name == *k).map(|g| g.var.ty.clone())) {
                    self.texs.insert(k.clone());
                    self.sampled.insert(k.clone());
                    v.push(format!("{}, {}_s", safe(k), safe(k)));
                    tys.push(Ty::Sampler(d));
                    continue;
                }
                if let Some(Ty::Sampler(d)) = self.scopes.iter().rev().find_map(|s| s.get(k)).map(|l| l.ty.clone()) {
                    v.push(format!("{}, {}_s", safe(k), safe(k)));
                    tys.push(Ty::Sampler(d));
                    continue;
                }
            }
            let (s, t) = self.e(x)?;
            v.push(s);
            tys.push(t);
        }
        let Some(i) = self.u.funcs.iter().position(|f| f.name == n && f.params.len() == a.len() && f.params.iter().zip(&tys).all(|(p, t)| p.ty == *t)) else {
            return Err(format!("no {n}({})", tys.iter().map(tag).collect::<Vec<_>>().join(",")));
        };
        self.queue.push(i);
        let f = &self.u.funcs[i];
        let mut back = Vec::new();
        for (k, p) in f.params.iter().enumerate() {
            if p.dir == Dir::In {
                continue;
            }
            // only a plain local can be pointed at; anything else goes through a copy
            let plain = if let Ex::Id(q) = &a[k] { self.scopes.iter().any(|s| s.contains_key(q)) } else { false };
            if plain {
                v[k] = format!("&{}", v[k]);
            } else {
                let t = self.fresh();
                self.pre.push(format!("var {t}: {} = {};", wty(&p.ty), v[k]));
                back.push((v[k].clone(), t.clone(), a[k].clone()));
                v[k] = format!("&{t}");
            }
        }
        let name = self.names[&i].clone();
        let c = format!("{name}({})", v.join(", "));
        if back.is_empty() {
            return Ok((c, f.ret.clone()));
        }
        let r = self.fresh();
        self.pre.push(if f.ret == Ty::Void { format!("{c};") } else { format!("let {r} = {c};") });
        for (dst, t, x) in back {
            if let Ex::Dot(b, sw) = &x {
                if sw.len() > 1 && matches!(self.e(b)?.1, Ty::Vec(..)) {
                    let (bs, _) = self.e(b)?;
                    for (j, ch) in swz(sw).chars().enumerate() {
                        self.pre.push(format!("{bs}.{ch} = {t}.{};", &"xyzw"[j..j + 1]));
                    }
                    continue;
                }
            }
            self.pre.push(format!("{dst} = {t};"));
        }
        Ok((if f.ret == Ty::Void { String::new() } else { r }, f.ret.clone()))
    }

    // ---- things done for their effect
    /// an assignment, as lines in front of the statement being written
    fn set(&mut self, x: &Ex, _nested: bool) -> R<()> {
        let Ex::Set(op, l, r) = x else { return Err("not an assignment".into()) };
        let (rs, rt) = self.e(r)?;
        if let Ex::Dot(b, f) = &**l {
            let (bs, bt) = self.e(b)?;
            if f.len() > 1 && matches!(bt, Ty::Vec(..)) {
                let f = swz(f);
                let t = self.fresh();
                let n = f.len();
                if *op == "=" {
                    self.pre.push(format!("let {t} = {rs};"));
                } else {
                    self.pre.push(format!("let {t} = {bs}.{f} {} ({rs});", &op[..op.len() - 1]));
                }
                for (j, ch) in f.chars().enumerate() {
                    self.pre.push(format!("{bs}.{ch} = {t}.{};", &"xyzw"[j..j + 1]));
                }
                let _ = n;
                return Ok(());
            }
        }
        let (ls, lt) = self.e(l)?;
        // scalar into every part of a vector is only allowed with an operator
        let rs = if matches!(*op, "<<=" | ">>=") { format!("u32({rs})") } else if *op != "=" && matches!(lt, Ty::Vec(..)) && !matches!(rt, Ty::Vec(..) | Ty::Mat(..)) { rs } else { rs };
        if matches!((&lt, &rt), (Ty::Vec(..), Ty::Mat(..))) && *op == "*=" {
            self.pre.push(format!("{ls} = {ls} * {};", br(&rs)));
        } else {
            self.pre.push(format!("{ls} {op} {rs};"));
        }
        Ok(())
    }
    fn effect(&mut self, x: &Ex) -> R<()> {
        match x {
            Ex::Set(..) => self.set(x, false),
            Ex::Step(op, a) => {
                let (s, _) = self.e(a)?;
                self.pre.push(format!("{s}{op};"));
                Ok(())
            }
            Ex::Comma(v) => v.iter().try_for_each(|q| self.effect(q)),
            Ex::Call(..) => {
                let (s, t) = self.e(x)?;
                if !s.is_empty() && s.contains('(') {
                    self.pre.push(if t == Ty::Void { format!("{s};") } else { format!("_ = {s};") });
                }
                Ok(())
            }
            Ex::Tern(c, a, b) => {
                let (cs, _) = self.e(c)?;
                let keep = std::mem::take(&mut self.pre);
                self.effect(a)?;
                let pa = std::mem::take(&mut self.pre);
                self.effect(b)?;
                let pb = std::mem::replace(&mut self.pre, keep);
                self.pre.push(format!("if ({cs}) {{"));
                self.pre.extend(pa.into_iter().map(|l| format!("  {l}")));
                self.pre.push("} else {".into());
                self.pre.extend(pb.into_iter().map(|l| format!("  {l}")));
                self.pre.push("}".into());
                Ok(())
            }
            _ => Err(format!("this does nothing: {x:?}")),
        }
    }

    // ---- statements
    fn put(&mut self, s: impl AsRef<str>) {
        self.lines.push(format!("{:w$}{}", "", s.as_ref(), w = self.ind * 2));
    }
    fn flush(&mut self) {
        for l in std::mem::take(&mut self.pre) {
            self.put(l);
        }
    }
    fn body(&mut self, s: &St, set: &HashSet<String>) -> R<()> {
        self.ind += 1;
        self.scopes.push(HashMap::new());
        match s {
            St::Block(v) => v.iter().try_for_each(|q| self.st(q, set))?,
            q => self.st(q, set)?,
        }
        self.scopes.pop();
        self.ind -= 1;
        Ok(())
    }
    fn st(&mut self, s: &St, set: &HashSet<String>) -> R<()> {
        match s {
            St::Block(v) if v.is_empty() => {}
            St::Block(_) => {
                self.put("{");
                self.body(s, set)?;
                self.put("}");
            }
            St::Decl(v) => {
                for d in v {
                    let i = match &d.init {
                        Some(x) => Some(self.e(x)?),
                        None => None,
                    };
                    self.flush();
                    // the same name again in the same block is another variable hiding a parameter: WGSL has no such thing
                    let n = self.declare(&d.name, d.ty.clone());
                    let w = wty(&d.ty);
                    match i {
                        Some((s, _)) if set.contains(&d.name) || matches!(d.ty, Ty::Array(..)) => self.put(format!("var {n}: {w} = {s};")),
                        Some((s, _)) => self.put(format!("let {n}: {w} = {s};")),
                        None => self.put(format!("var {n}: {w};")),
                    }
                }
            }
            St::Ex(x) => {
                self.effect(x)?;
                self.flush();
            }
            St::If(c, a, b) => {
                let (cs, _) = self.e(c)?;
                self.flush();
                self.put(format!("if ({cs}) {{"));
                self.body(a, set)?;
                if let Some(b) = b {
                    let keep = std::mem::take(&mut self.lines);
                    let chain = matches!(**b, St::If(..));
                    if chain {
                        self.st(b, set)?;
                    }
                    let l = std::mem::replace(&mut self.lines, keep);
                    if chain && l[0].trim_start().starts_with("if (") {
                        self.put(format!("}} else {}", l[0].trim_start()));
                        self.lines.extend(l.into_iter().skip(1));
                        return Ok(());
                    }
                    self.put("} else {");
                    if chain {
                        self.lines.extend(l.into_iter().map(|q| format!("  {q}")));
                    } else {
                        self.body(b, set)?;
                    }
                }
                self.put("}");
            }
            St::While(c, b) => self.looped(None, Some(c), None, b, set)?,
            St::For(i, c, n, b) => self.looped(i.as_deref(), c.as_ref(), n.as_ref(), b, set)?,
            St::Return(x) => {
                let e = match x {
                    Some(x) => Some(self.e(x)?.0),
                    None => None,
                };
                self.flush();
                match e {
                    Some(e) if !self.back.is_empty() => {
                        let r = self.fresh();
                        self.put(format!("let {r} = {e};"));
                        self.give_back();
                        self.put(format!("return {r};"));
                    }
                    Some(e) => self.put(format!("return {e};")),
                    None => {
                        self.give_back();
                        self.put("return;");
                    }
                }
            }
            St::Break => self.put("break;"),
            St::Continue => self.put("continue;"),
            St::Discard => self.put("discard;"),
        }
        Ok(())
    }
    fn give_back(&mut self) {
        for (p, l) in self.back.clone() {
            self.put(format!("*{p} = {l};"));
        }
    }
    fn looped(&mut self, i: Option<&St>, c: Option<&Ex>, n: Option<&Ex>, b: &St, set: &HashSet<String>) -> R<()> {
        self.scopes.push(HashMap::new());
        let keep = std::mem::take(&mut self.lines);
        let ind = std::mem::replace(&mut self.ind, 0);
        if let Some(i) = i {
            self.st(i, set)?;
        }
        let head = std::mem::replace(&mut self.lines, keep);
        self.ind = ind;
        let cs = match c {
            Some(c) => self.e(c)?.0,
            None => "true".into(),
        };
        let cp = std::mem::take(&mut self.pre);
        if let Some(n) = n {
            self.effect(n)?;
        }
        let np = std::mem::take(&mut self.pre);
        if head.len() <= 1 && cp.is_empty() && np.len() <= 1 {
            let h = head.first().map(|s| s.trim_end_matches(';').to_string()).unwrap_or_default();
            let t = np.first().map(|s| s.trim_end_matches(';').to_string()).unwrap_or_default();
            self.put(format!("for ({h}; {cs}; {t}) {{"));
            self.body(b, set)?;
            self.put("}");
        } else {
            self.put("{");
            self.ind += 1;
            for h in head {
                self.put(h);
            }
            self.put("loop {");
            self.ind += 1;
            for l in cp {
                self.put(l);
            }
            self.put(format!("if (!({cs})) {{ break; }}"));
            self.ind -= 1;
            self.body(b, set)?;
            if !np.is_empty() {
                self.ind += 1;
                self.put("continuing {");
                self.ind += 1;
                for l in np {
                    self.put(l);
                }
                self.ind -= 1;
                self.put("}");
                self.ind -= 1;
            }
            self.put("}");
            self.ind -= 1;
            self.put("}");
        }
        self.scopes.pop();
        Ok(())
    }
    fn func(&mut self, i: usize) -> R<Vec<String>> {
        let f = &self.u.funcs[i];
        let mut set = HashSet::new();
        for s in &f.body {
            changed(s, self.u, &mut set);
        }
        self.scopes = vec![HashMap::new()];
        (self.lines, self.pre, self.ind, self.tmp, self.back) = (vec![], vec![], 1, 0, vec![]);
        self.ret = f.ret.clone();
        if let Ty::Struct(s) = &f.ret {
            self.structs.insert(s.clone());
        }
        let mut ps = Vec::new();
        for p in &f.params {
            let n = self.declare(&p.name, p.ty.clone());
            if let Ty::Sampler(d) = &p.ty {
                ps.push(format!("{n}: {}, {n}_s: {}", wty(&p.ty), if *d == Dim::Shadow { "sampler_comparison" } else { "sampler" }));
            } else if p.dir != Dir::In {
                ps.push(format!("{n}_p: ptr<function, {}>", wty(&p.ty)));
                self.put(if p.dir == Dir::Out { format!("var {n}: {};", wty(&p.ty)) } else { format!("var {n}: {} = *{n}_p;", wty(&p.ty)) });
                self.back.push((format!("{n}_p"), n));
            } else if set.contains(&p.name) || matches!(p.ty, Ty::Array(..)) {
                ps.push(format!("{n}_p: {}", wty(&p.ty)));
                self.put(format!("var {n}: {} = {n}_p;", wty(&p.ty)));
            } else {
                ps.push(format!("{n}: {}", wty(&p.ty)));
            }
        }
        // a local of the same name as a parameter needs a block of its own
        for s in &f.body {
            if let St::Decl(v) = s {
                if let Some(d) = v.iter().find(|d| f.params.iter().any(|p| p.name == d.name)) {
                    return Err(format!("{} is a parameter and a local", d.name));
                }
            }
        }
        for s in &f.body {
            self.st(s, &set)?;
        }
        if !matches!(f.body.last(), Some(St::Return(_))) {
            self.give_back();
        }
        let mut o = vec![format!("fn {}({}){} {{", self.names[&i], ps.join(", "), if f.ret == Ty::Void { String::new() } else { format!(" -> {}", wty(&f.ret)) })];
        o.append(&mut self.lines);
        o.push("}".into());
        Ok(o)
    }

    // ---- the whole module
    pub fn varyings(&self, dir: Store) -> Vec<&Global> {
        self.globals.iter().map(|i| &self.u.globals[*i]).filter(|g| g.store == dir).collect()
    }
    /// everything after the shared declarations. locs: varying name -> location; attrs is filled with name, type, location
    pub fn finish(mut self, locs: &BTreeMap<String, u32>, attrs: &mut Vec<(String, Ty, u32)>) -> R<String> {
        let mut o = String::new();
        // constants and private variables, in the order they were written, with what they start from
        self.scopes = vec![HashMap::new()];
        let mut ready: BTreeSet<usize> = BTreeSet::new();
        let mut decl: BTreeMap<usize, String> = BTreeMap::new();
        loop {
            let todo: Vec<usize> = self.globals.difference(&ready).copied().collect();
            if todo.is_empty() {
                break;
            }
            for i in todo {
                ready.insert(i);
                let g = &self.u.globals[i];
                let (n, w) = (safe(&g.var.name), wty(&g.var.ty));
                let s = match (&g.var.init, g.store) {
                    (Some(x), Store::Const) => format!("const {n}: {w} = {};", self.e(x)?.0),
                    (Some(x), _) => format!("var<private> {n}: {w} = {};", self.e(x)?.0),
                    _ => format!("var<private> {n}: {w};"),
                };
                decl.insert(i, s);
            }
        }
        for (n, f) in &self.u.structs {
            if self.structs.contains(n) {
                writeln!(o, "struct {} {{ {} }}", safe(n), f.iter().map(|v| format!("{}: {}", safe(&v.name), wty(&v.ty))).collect::<Vec<_>>().join(", ")).unwrap();
            }
        }
        for s in decl.values() {
            writeln!(o, "{s}").unwrap();
        }
        for b in &self.builtins {
            let t = match *b { "gl_FragCoord" | "gl_Position" => "vec4f", "gl_FrontFacing" => "bool", "gl_FragDepth" => "f32", _ => "i32" };
            writeln!(o, "var<private> {b}: {t};").unwrap();
        }
        for h in &self.helpers {
            let (a, b) = match *h { "mod_f" => ("f32", "f32"), "mod_2f" => ("vec2f", "f32"), "mod_3f" => ("vec3f", "f32"), "mod_4f" => ("vec4f", "f32"), "mod_2" => ("vec2f", "vec2f"), "mod_3" => ("vec3f", "vec3f"), _ => ("vec4f", "vec4f") };
            writeln!(o, "fn {h}(x: {a}, y: {b}) -> {a} {{ return x - y * floor(x / y); }}").unwrap();
        }
        for l in self.done.values() {
            for q in l {
                writeln!(o, "{q}").unwrap();
            }
        }
        let vary = |g: &Global, l: u32| {
            let i = g.flat || matches!(scalar(&g.var.ty), Ty::Int | Ty::Uint);
            format!("@location({l}) {}{}: {}", if i { "@interpolate(flat, either) " } else if g.centroid { "@interpolate(perspective, centroid) " } else { "" }, safe(&g.var.name), wty(&g.var.ty))
        };
        if self.kind == Kind::Frag {
            let ins = self.varyings(Store::In);
            let mut f: Vec<String> = Vec::new();
            if self.builtins.contains("gl_FragCoord") {
                f.push("@builtin(position) gl_FragCoord: vec4f".into());
            }
            if self.builtins.contains("gl_FrontFacing") {
                f.push("@builtin(front_facing) gl_FrontFacing: bool".into());
            }
            for g in &ins {
                f.push(vary(g, *locs.get(&g.var.name).ok_or(format!("nobody writes {}", g.var.name))?));
            }
            let mut outs: Vec<(u32, String, String)> = self.varyings(Store::Out).iter().map(|g| (g.loc.unwrap_or(0), safe(&g.var.name), wty(&g.var.ty))).collect();
            outs.sort();
            let mut of: Vec<String> = outs.iter().map(|q| format!("@location({}) {}: {}", q.0, q.1, q.2)).collect();
            let mut on: Vec<String> = outs.iter().map(|q| q.1.clone()).collect();
            if self.builtins.contains("gl_FragDepth") {
                of.push("@builtin(frag_depth) gl_FragDepth: f32".into());
                on.push("gl_FragDepth".into());
            }
            if !f.is_empty() {
                writeln!(o, "struct FsIn {{\n  {},\n}}", f.join(",\n  ")).unwrap();
            }
            if !of.is_empty() {
                writeln!(o, "struct FsOut {{ {} }}", of.join(", ")).unwrap();
            }
            writeln!(o, "@fragment\nfn fs({}){} {{", if f.is_empty() { "" } else { "i_: FsIn" }, if of.is_empty() { "" } else { " -> FsOut" }).unwrap();
            for b in ["gl_FragCoord", "gl_FrontFacing"] {
                if self.builtins.contains(b) {
                    writeln!(o, "  {b} = i_.{b};").unwrap();
                }
            }
            for g in &ins {
                let n = safe(&g.var.name);
                writeln!(o, "  {n} = i_.{n};").unwrap();
            }
            writeln!(o, "  main_();").unwrap();
            if !on.is_empty() {
                writeln!(o, "  return FsOut({});", on.join(", ")).unwrap();
            }
            writeln!(o, "}}").unwrap();
        } else {
            let ins = self.varyings(Store::In);
            let mut f: Vec<String> = Vec::new();
            let mut set = String::new();
            let mut l = 0;
            for g in &ins {
                let n = safe(&g.var.name);
                attrs.push((g.var.name.clone(), g.var.ty.clone(), l));
                if let Ty::Mat(c, r) = g.var.ty {
                    for k in 0..c {
                        f.push(format!("@location({l}) {n}_{k}: vec{r}f"));
                        l += 1;
                    }
                    writeln!(set, "  {n} = {}({});", wty(&g.var.ty), (0..c).map(|k| format!("i_.{n}_{k}")).collect::<Vec<_>>().join(", ")).unwrap();
                } else {
                    f.push(format!("@location({l}) {n}: {}", wty(&g.var.ty)));
                    writeln!(set, "  {n} = i_.{n};").unwrap();
                    l += 1;
                }
            }
            for (b, w) in [("gl_InstanceID", "instance_index"), ("gl_VertexID", "vertex_index")] {
                if self.builtins.contains(b) {
                    f.push(format!("@builtin({w}) {b}: u32"));
                    writeln!(set, "  {b} = i32(i_.{b});").unwrap();
                }
            }
            let mut outs: Vec<(u32, String, String)> = Vec::new();
            for g in self.varyings(Store::Out) {
                if let Some(l) = locs.get(&g.var.name) {
                    outs.push((*l, vary(g, *l), safe(&g.var.name)));
                }
            }
            outs.sort();
            if !f.is_empty() {
                writeln!(o, "struct VsIn {{\n  {},\n}}", f.join(",\n  ")).unwrap();
            }
            writeln!(o, "struct VsOut {{\n  @builtin(position) @invariant at_: vec4f,").unwrap();
            for q in &outs {
                writeln!(o, "  {},", q.1).unwrap();
            }
            // pictures are kept bottom row first, as the shaders expect; only what goes to the screen is the right way up
            writeln!(o, "}}\noverride flip: f32 = -1.0;\n@vertex\nfn vs({}) -> VsOut {{\n{set}  main_();\n  let c_ = gl_Position;\n  return VsOut(vec4f(c_.x, c_.y * flip, (c_.z + c_.w) * 0.5, c_.w){});\n}}", if f.is_empty() { "" } else { "i_: VsIn" }, outs.iter().map(|q| format!(", {}", q.2)).collect::<String>()).unwrap();
        }
        Ok(o)
    }
}

/// names something is written to
fn changed(s: &St, u: &Unit, o: &mut HashSet<String>) {
    fn root(x: &Ex, o: &mut HashSet<String>) {
        match x {
            Ex::Id(n) => {
                o.insert(n.clone());
            }
            Ex::Dot(a, _) | Ex::At(a, _) => root(a, o),
            _ => {}
        }
    }
    fn ex(x: &Ex, u: &Unit, o: &mut HashSet<String>) {
        match x {
            Ex::Set(_, a, b) => {
                root(a, o);
                ex(a, u, o);
                ex(b, u, o)
            }
            Ex::Step(_, a) => root(a, o),
            Ex::Bin(_, a, b) | Ex::At(a, b) => {
                ex(a, u, o);
                ex(b, u, o)
            }
            Ex::Un(_, a) | Ex::Dot(a, _) => ex(a, u, o),
            Ex::Tern(a, b, c) => {
                ex(a, u, o);
                ex(b, u, o);
                ex(c, u, o)
            }
            Ex::Make(_, v) | Ex::Comma(v) => v.iter().for_each(|q| ex(q, u, o)),
            Ex::Call(n, v) => {
                for (k, q) in v.iter().enumerate() {
                    if u.funcs.iter().any(|f| f.name == *n && f.params.len() == v.len() && f.params[k].dir != Dir::In) {
                        root(q, o);
                    }
                    ex(q, u, o);
                }
            }
            _ => {}
        }
    }
    match s {
        St::Block(v) => v.iter().for_each(|q| changed(q, u, o)),
        St::Decl(v) => v.iter().for_each(|d| {
            if let Some(i) = &d.init {
                ex(i, u, o)
            }
        }),
        St::Ex(x) | St::Return(Some(x)) => ex(x, u, o),
        St::If(c, a, b) => {
            ex(c, u, o);
            changed(a, u, o);
            if let Some(b) = b {
                changed(b, u, o)
            }
        }
        St::For(a, c, n, b) => {
            if let Some(a) = a {
                changed(a, u, o)
            }
            for q in [c, n].into_iter().flatten() {
                ex(q, u, o)
            }
            changed(b, u, o)
        }
        St::While(c, b) => {
            ex(c, u, o);
            changed(b, u, o)
        }
        _ => {}
    }
}
fn swz(s: &str) -> String {
    s.chars().map(|c| match c { 'r' | 's' => 'x', 'g' | 't' => 'y', 'b' | 'p' => 'z', 'a' | 'q' => 'w', c => c }).collect()
}
fn join(v: &[(String, Ty)]) -> String {
    v.iter().map(|q| q.0.as_str()).collect::<Vec<_>>().join(", ")
}
/// in brackets unless it is one word, call or path
fn br(s: &str) -> String {
    let mut d = 0;
    let simple = s.char_indices().all(|(i, c)| {
        match c {
            '(' | '[' => d += 1,
            ')' | ']' => d -= 1,
            _ => {}
        }
        d > 0 || c.is_alphanumeric() || matches!(c, '_' | '.' | ')' | ']') && !(i == 0 && c == '.')
    });
    if simple { s.into() } else { format!("({s})") }
}
fn wide(a: &Ty, b: &Ty) -> Ty {
    match (a, b) {
        (Ty::Mat(..), _) => a.clone(),
        (_, Ty::Mat(..)) => b.clone(),
        (Ty::Vec(..), _) => a.clone(),
        _ => b.clone(),
    }
}
