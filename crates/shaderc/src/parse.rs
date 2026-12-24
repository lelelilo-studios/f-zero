//! GLSL ES 3.00, the part of it the game uses, into a tree.
use crate::lex::Tok;

#[derive(Clone, Debug, PartialEq)]
pub enum Ty {
    Void,
    Bool,
    Int,
    Uint,
    Float,
    /// element, how many
    Vec(Box<Ty>, u8),
    /// columns, rows
    Mat(u8, u8),
    Sampler(Dim),
    Struct(String),
    Array(Box<Ty>, usize),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Dim {
    D2,
    D2Array,
    D3,
    Cube,
    Shadow,
}

#[derive(Clone, Debug)]
pub enum Ex {
    Int(String),
    Float(String),
    Bool(bool),
    Id(String),
    Bin(&'static str, Box<Ex>, Box<Ex>),
    Un(&'static str, Box<Ex>),
    /// ++ and --
    Step(&'static str, Box<Ex>),
    Set(&'static str, Box<Ex>, Box<Ex>),
    Tern(Box<Ex>, Box<Ex>, Box<Ex>),
    Call(String, Vec<Ex>),
    Make(Ty, Vec<Ex>),
    Dot(Box<Ex>, String),
    At(Box<Ex>, Box<Ex>),
    Comma(Vec<Ex>),
}
#[derive(Clone, Debug)]
pub struct Var {
    pub ty: Ty,
    pub name: String,
    pub init: Option<Ex>,
}
#[derive(Clone, Debug)]
pub enum St {
    Block(Vec<St>),
    Decl(Vec<Var>),
    Ex(Ex),
    If(Ex, Box<St>, Option<Box<St>>),
    For(Option<Box<St>>, Option<Ex>, Option<Ex>, Box<St>),
    While(Ex, Box<St>),
    Return(Option<Ex>),
    Break,
    Continue,
    Discard,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Dir {
    In,
    Out,
    InOut,
}
#[derive(Clone, Debug)]
pub struct Param {
    pub dir: Dir,
    pub ty: Ty,
    pub name: String,
}
#[derive(Clone, Debug)]
pub struct Func {
    pub ret: Ty,
    pub name: String,
    pub params: Vec<Param>,
    pub body: Vec<St>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Store {
    Plain,
    Const,
    Uniform,
    In,
    Out,
}
#[derive(Clone, Debug)]
pub struct Global {
    pub store: Store,
    pub var: Var,
    pub flat: bool,
    pub centroid: bool,
    pub loc: Option<u32>,
}
#[derive(Default, Debug)]
pub struct Unit {
    pub structs: Vec<(String, Vec<Var>)>,
    pub globals: Vec<Global>,
    pub funcs: Vec<Func>,
}

pub struct Parser {
    t: Vec<Tok>,
    i: usize,
    pub unit: Unit,
}
type R<T> = Result<T, String>;

pub fn vecn(e: Ty, n: u8) -> Ty {
    Ty::Vec(Box::new(e), n)
}

impl Parser {
    pub fn new(t: Vec<Tok>) -> Self {
        Parser { t, i: 0, unit: Unit::default() }
    }
    fn err<T>(&self, m: &str) -> R<T> {
        let a = self.i.saturating_sub(14);
        let s: Vec<String> = self.t[a..(self.i + 8).min(self.t.len())].iter().enumerate().map(|(k, t)| { let s = match t { Tok::Id(s) | Tok::Int(s) | Tok::Float(s) => s.clone(), Tok::P(p) => p.to_string() }; if a + k == self.i { format!("«{s}»") } else { s } }).collect();
        Err(format!("{m} at: {}", s.join(" ")))
    }
    fn is(&self, p: &str) -> bool {
        matches!(self.t.get(self.i), Some(Tok::P(q)) if *q == p)
    }
    fn eat(&mut self, p: &str) -> bool {
        let y = self.is(p);
        self.i += y as usize;
        y
    }
    fn need(&mut self, p: &str) -> R<()> {
        if self.eat(p) { Ok(()) } else { self.err(&format!("wants {p}")) }
    }
    fn id(&self) -> Option<&str> {
        match self.t.get(self.i) {
            Some(Tok::Id(s)) => Some(s),
            _ => None,
        }
    }
    fn word(&mut self, w: &str) -> bool {
        let y = self.id() == Some(w);
        self.i += y as usize;
        y
    }
    fn name(&mut self) -> R<String> {
        match self.t.get(self.i) {
            Some(Tok::Id(s)) => {
                self.i += 1;
                Ok(s.clone())
            }
            _ => self.err("wants a name"),
        }
    }
    fn ty_of(&self, s: &str) -> Option<Ty> {
        let v = |e: Ty, n: &str| n.parse().ok().map(|n| vecn(e, n));
        Some(match s {
            "void" => Ty::Void,
            "bool" => Ty::Bool,
            "int" => Ty::Int,
            "uint" => Ty::Uint,
            "float" => Ty::Float,
            "sampler2D" => Ty::Sampler(Dim::D2),
            "sampler2DArray" => Ty::Sampler(Dim::D2Array),
            "sampler3D" => Ty::Sampler(Dim::D3),
            "samplerCube" => Ty::Sampler(Dim::Cube),
            "sampler2DShadow" => Ty::Sampler(Dim::Shadow),
            "mat2" => Ty::Mat(2, 2),
            "mat3" => Ty::Mat(3, 3),
            "mat4" => Ty::Mat(4, 4),
            _ if s.len() == 6 && s.starts_with("mat") && s.as_bytes()[4] == b'x' => Ty::Mat(s.as_bytes()[3] - 48, s.as_bytes()[5] - 48),
            _ if s.starts_with("vec") && s.len() == 4 => return v(Ty::Float, &s[3..]),
            _ if s.starts_with("ivec") => return v(Ty::Int, &s[4..]),
            _ if s.starts_with("uvec") => return v(Ty::Uint, &s[4..]),
            _ if s.starts_with("bvec") => return v(Ty::Bool, &s[4..]),
            _ if self.unit.structs.iter().any(|q| q.0 == s) => Ty::Struct(s.into()),
            _ => return None,
        })
    }
    fn at_type(&self) -> Option<Ty> {
        self.id().and_then(|s| self.ty_of(s))
    }
    fn dims(&mut self, mut ty: Ty) -> R<Ty> {
        while self.eat("[") {
            let n = match self.t.get(self.i) {
                Some(Tok::Int(s)) => s.parse().map_err(|_| "array size")?,
                Some(Tok::P("]")) => {
                    self.i += 1;
                    ty = Ty::Array(Box::new(ty), 0);
                    continue;
                }
                _ => return self.err("array size must be a number"),
            };
            self.i += 1;
            self.need("]")?;
            ty = Ty::Array(Box::new(ty), n);
        }
        Ok(ty)
    }
    fn vars(&mut self, ty: Ty) -> R<Vec<Var>> {
        let mut o = Vec::new();
        loop {
            let name = self.name()?;
            let mut ty = self.dims(ty.clone())?;
            let init = if self.eat("=") { Some(self.assign()?) } else { None };
            if let (Ty::Array(e, 0), Some(Ex::Make(Ty::Array(_, n), _))) = (&ty, &init) {
                ty = Ty::Array(e.clone(), *n);
            }
            o.push(Var { ty, name, init });
            if !self.eat(",") {
                break;
            }
        }
        self.need(";")?;
        Ok(o)
    }

    pub fn unit(mut self) -> R<Unit> {
        while self.i < self.t.len() {
            if self.eat(";") {
                continue;
            }
            if self.word("precision") {
                while !self.eat(";") {
                    self.i += 1;
                }
                continue;
            }
            if self.word("struct") {
                let n = self.name()?;
                self.need("{")?;
                let mut f = Vec::new();
                self.unit.structs.push((n.clone(), vec![]));
                while !self.eat("}") {
                    self.quals();
                    let Some(t) = self.at_type() else { return self.err("struct field") };
                    self.i += 1;
                    f.extend(self.vars(t)?);
                }
                self.unit.structs.last_mut().unwrap().1 = f;
                self.need(";")?;
                continue;
            }
            let (mut store, mut flat, mut centroid, mut loc) = (Store::Plain, false, false, None);
            loop {
                if self.word("layout") {
                    self.need("(")?;
                    while !self.eat(")") {
                        if self.word("location") {
                            self.need("=")?;
                            if let Some(Tok::Int(s)) = self.t.get(self.i) {
                                loc = s.parse().ok();
                            }
                        }
                        self.i += 1;
                    }
                } else if self.word("uniform") {
                    store = Store::Uniform
                } else if self.word("in") {
                    store = Store::In
                } else if self.word("out") {
                    store = Store::Out
                } else if self.word("const") {
                    store = Store::Const
                } else if self.word("flat") {
                    flat = true
                } else if self.word("centroid") {
                    centroid = true
                } else if !(self.word("highp") || self.word("mediump") || self.word("lowp") || self.word("smooth") || self.word("invariant")) {
                    break;
                }
            }
            let Some(ty) = self.at_type() else { return self.err("wants a type") };
            self.i += 1;
            let ty = self.dims(ty)?;
            if self.id().is_some() && matches!(self.t.get(self.i + 1), Some(Tok::P("("))) {
                let name = self.name()?;
                self.need("(")?;
                let mut params = Vec::new();
                while !self.eat(")") {
                    let mut dir = Dir::In;
                    loop {
                        if self.word("inout") {
                            dir = Dir::InOut
                        } else if self.word("out") {
                            dir = Dir::Out
                        } else if !(self.word("in") || self.word("const") || self.word("highp") || self.word("mediump") || self.word("lowp")) {
                            break;
                        }
                    }
                    let Some(t) = self.at_type() else { return self.err("parameter type") };
                    self.i += 1;
                    if t == Ty::Void {
                        continue;
                    }
                    let name = if self.id().is_some() { self.name()? } else { format!("unused{}", params.len()) };
                    let ty = self.dims(t)?;
                    params.push(Param { dir, ty, name });
                    self.eat(",");
                }
                if self.eat(";") {
                    continue;
                }
                self.need("{")?;
                let body = self.block()?;
                self.unit.funcs.push(Func { ret: ty, name, params, body });
            } else {
                for var in self.vars(ty)? {
                    self.unit.globals.push(Global { store, var, flat, centroid, loc });
                }
            }
        }
        Ok(self.unit)
    }
    fn quals(&mut self) -> bool {
        let mut c = false;
        loop {
            if self.word("const") {
                c = true
            } else if !(self.word("highp") || self.word("mediump") || self.word("lowp")) {
                return c;
            }
        }
    }
    fn block(&mut self) -> R<Vec<St>> {
        let mut o = Vec::new();
        while !self.eat("}") {
            if self.eat(";") {
                continue;
            }
            o.push(self.st()?);
        }
        Ok(o)
    }
    fn is_decl(&self) -> bool {
        self.at_type().is_some() && matches!(self.t.get(self.i + 1), Some(Tok::Id(_)))
    }
    fn st(&mut self) -> R<St> {
        if self.eat("{") {
            return Ok(St::Block(self.block()?));
        }
        if self.eat(";") {
            return Ok(St::Block(vec![]));
        }
        match self.id() {
            Some("if") => {
                self.i += 1;
                self.need("(")?;
                let c = self.expr()?;
                self.need(")")?;
                let a = self.st()?;
                let b = if self.word("else") { Some(Box::new(self.st()?)) } else { None };
                return Ok(St::If(c, Box::new(a), b));
            }
            Some("for") => {
                self.i += 1;
                self.need("(")?;
                let a = if self.eat(";") {
                    None
                } else {
                    self.quals();
                    if self.is_decl() {
                        let t = self.at_type().unwrap();
                        self.i += 1;
                        Some(Box::new(St::Decl(self.vars(t)?)))
                    } else {
                        let e = self.expr()?;
                        self.need(";")?;
                        Some(Box::new(St::Ex(e)))
                    }
                };
                let c = if self.is(";") { None } else { Some(self.expr()?) };
                self.need(";")?;
                let n = if self.is(")") { None } else { Some(self.expr()?) };
                self.need(")")?;
                return Ok(St::For(a, c, n, Box::new(self.st()?)));
            }
            Some("while") => {
                self.i += 1;
                self.need("(")?;
                let c = self.expr()?;
                self.need(")")?;
                return Ok(St::While(c, Box::new(self.st()?)));
            }
            Some("return") => {
                self.i += 1;
                let e = if self.is(";") { None } else { Some(self.expr()?) };
                self.need(";")?;
                return Ok(St::Return(e));
            }
            Some(w @ ("break" | "continue" | "discard")) => {
                let s = match w {
                    "break" => St::Break,
                    "continue" => St::Continue,
                    _ => St::Discard,
                };
                self.i += 1;
                self.need(";")?;
                return Ok(s);
            }
            _ => {}
        }
        self.quals();
        if self.is_decl() || self.at_type().is_some() && matches!(self.t.get(self.i + 1), Some(Tok::P("["))) && matches!(self.t.get(self.i + 4), Some(Tok::Id(_))) {
            let t = self.at_type().unwrap();
            self.i += 1;
            let t = self.dims(t)?;
            return Ok(St::Decl(self.vars(t)?));
        }
        let e = self.expr()?;
        self.need(";")?;
        Ok(St::Ex(e))
    }
    pub fn expr(&mut self) -> R<Ex> {
        let a = self.assign()?;
        if !self.is(",") {
            return Ok(a);
        }
        let mut v = vec![a];
        while self.eat(",") {
            v.push(self.assign()?);
        }
        Ok(Ex::Comma(v))
    }
    fn assign(&mut self) -> R<Ex> {
        let a = self.tern()?;
        for op in ["=", "+=", "-=", "*=", "/=", "%=", "<<=", ">>=", "&=", "|=", "^="] {
            if self.eat(op) {
                return Ok(Ex::Set(op, Box::new(a), Box::new(self.assign()?)));
            }
        }
        Ok(a)
    }
    fn tern(&mut self) -> R<Ex> {
        let c = self.bin(1)?;
        if !self.eat("?") {
            return Ok(c);
        }
        let a = self.assign()?;
        self.need(":")?;
        let b = self.assign()?;
        Ok(Ex::Tern(Box::new(c), Box::new(a), Box::new(b)))
    }
    fn bin(&mut self, min: u8) -> R<Ex> {
        let mut a = self.un()?;
        while let Some(Tok::P(p)) = self.t.get(self.i) {
            let q = prec(p);
            if q == 0 || q < min {
                break;
            }
            let p = *p;
            self.i += 1;
            let b = self.bin(q + 1)?;
            a = Ex::Bin(p, Box::new(a), Box::new(b));
        }
        Ok(a)
    }
    fn un(&mut self) -> R<Ex> {
        for p in ["-", "!", "~"] {
            if self.eat(p) {
                return Ok(Ex::Un(p, Box::new(self.un()?)));
            }
        }
        if self.eat("+") {
            return self.un();
        }
        for p in ["++", "--"] {
            if self.eat(p) {
                return Ok(Ex::Step(p, Box::new(self.un()?)));
            }
        }
        let mut a = self.prim()?;
        loop {
            if self.eat(".") {
                a = Ex::Dot(Box::new(a), self.name()?);
            } else if self.eat("[") {
                let i = self.expr()?;
                self.need("]")?;
                a = Ex::At(Box::new(a), Box::new(i));
            } else if self.eat("++") {
                a = Ex::Step("++", Box::new(a));
            } else if self.eat("--") {
                a = Ex::Step("--", Box::new(a));
            } else {
                return Ok(a);
            }
        }
    }
    fn args(&mut self) -> R<Vec<Ex>> {
        let mut v = Vec::new();
        while !self.eat(")") {
            v.push(self.assign()?);
            if !self.is(")") {
                self.need(",")?;
            }
        }
        Ok(v)
    }
    fn prim(&mut self) -> R<Ex> {
        if self.eat("(") {
            let e = self.expr()?;
            self.need(")")?;
            return Ok(e);
        }
        match self.t.get(self.i).cloned() {
            Some(Tok::Int(s)) => {
                self.i += 1;
                Ok(Ex::Int(s))
            }
            Some(Tok::Float(s)) => {
                self.i += 1;
                Ok(Ex::Float(s))
            }
            Some(Tok::Id(s)) if s == "true" || s == "false" => {
                self.i += 1;
                Ok(Ex::Bool(s == "true"))
            }
            Some(Tok::Id(s)) => {
                self.i += 1;
                if let Some(t) = self.ty_of(&s) {
                    if self.is("[") {
                        let t = self.dims(t)?;
                        self.need("(")?;
                        let a = self.args()?;
                        let Ty::Array(e, _) = t else { unreachable!() };
                        return Ok(Ex::Make(Ty::Array(e, a.len()), a));
                    }
                    self.need("(")?;
                    return Ok(Ex::Make(t, self.args()?));
                }
                if self.eat("(") {
                    return Ok(Ex::Call(s, self.args()?));
                }
                Ok(Ex::Id(s))
            }
            _ => self.err("wants a value"),
        }
    }
}
pub fn prec(p: &str) -> u8 {
    match p {
        "||" => 1,
        "^^" => 2,
        "&&" => 3,
        "|" => 4,
        "^" => 5,
        "&" => 6,
        "==" | "!=" => 7,
        "<" | ">" | "<=" | ">=" => 8,
        "<<" | ">>" => 9,
        "+" | "-" => 10,
        "*" | "/" | "%" => 11,
        _ => 0,
    }
}
