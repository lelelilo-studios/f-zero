//! A small JSON reader and writer: for the track, the props and the meshes' tables on the way in, for settings and records both ways.
use std::fmt;
#[derive(Clone, Debug, PartialEq, Default)]
pub enum J { #[default] Null, Bool(bool), Num(f64), Str(String), Arr(Vec<J>), Obj(Vec<(String, J)>) }
static NULL: J = J::Null;

/// Looking something up never fails: what is not there is Null, and Null is 0, "", an empty list or None, whichever is asked for.
impl J {
    pub fn parse(s: &str) -> Result<J, String> { let mut p = P { b: s.as_bytes(), s, i: 0, deep: 0 }; let v = p.value()?; p.gap(); if p.i < p.b.len() { return p.bad("something after the end"); } Ok(v) }
    pub fn read(b: &[u8]) -> Result<J, String> { J::parse(std::str::from_utf8(b).map_err(|e| e.to_string())?) }
    pub fn obj<K: Into<String>, const N: usize>(f: [(K, J); N]) -> J { J::Obj(f.into_iter().map(|(k, v)| (k.into(), v)).collect()) }
    pub fn get(&self, k: &str) -> &J { match self { J::Obj(o) => o.iter().find(|e| e.0 == k).map_or(&NULL, |e| &e.1), _ => &NULL } }
    pub fn idx(&self, i: usize) -> &J { self.arr().get(i).unwrap_or(&NULL) }
    /// None if Null or missing
    pub fn opt(&self, k: &str) -> Option<&J> { Some(self.get(k)).filter(|v| !v.is_null()) }
    pub fn is_null(&self) -> bool { matches!(self, J::Null) }
    pub fn num(&self) -> Option<f64> { if let J::Num(x) = self { Some(*x) } else { None } }
    pub fn f(&self) -> f64 { self.num().unwrap_or(0.) }
    pub fn u(&self) -> usize { self.f() as usize }
    pub fn b(&self) -> bool { match self { J::Bool(b) => *b, J::Num(x) => *x != 0., _ => false } }
    pub fn str(&self) -> &str { if let J::Str(s) = self { s } else { "" } }
    pub fn arr(&self) -> &[J] { if let J::Arr(a) = self { a } else { &[] } }
    pub fn fields(&self) -> &[(String, J)] { if let J::Obj(o) = self { o } else { &[] } }
    /// a list of numbers
    pub fn nums(&self) -> Vec<f64> { self.arr().iter().map(J::f).collect() }
    /// the first N numbers of a list, 0 where it is shorter
    pub fn n<const N: usize>(&self) -> [f64; N] { std::array::from_fn(|i| self.idx(i).f()) }
    /// put v under k, whatever was there; anything that is not an object becomes one
    pub fn set(&mut self, k: &str, v: impl Into<J>) { if !matches!(self, J::Obj(_)) { *self = J::Obj(vec![]); } if let J::Obj(o) = self { let v = v.into(); match o.iter_mut().find(|e| e.0 == k) { Some(e) => e.1 = v, None => o.push((k.into(), v)) } } }
}
impl std::ops::Index<&str> for J { type Output = J; fn index(&self, k: &str) -> &J { self.get(k) } }
impl std::ops::Index<usize> for J { type Output = J; fn index(&self, i: usize) -> &J { self.idx(i) } }
impl From<f64> for J { fn from(x: f64) -> J { J::Num(x) } }
impl From<i32> for J { fn from(x: i32) -> J { J::Num(x as f64) } }
impl From<usize> for J { fn from(x: usize) -> J { J::Num(x as f64) } }
impl From<bool> for J { fn from(x: bool) -> J { J::Bool(x) } }
impl From<&str> for J { fn from(x: &str) -> J { J::Str(x.into()) } }
impl From<String> for J { fn from(x: String) -> J { J::Str(x) } }
impl<T: Into<J>> From<Vec<T>> for J { fn from(x: Vec<T>) -> J { J::Arr(x.into_iter().map(Into::into).collect()) } }
impl<T: Into<J>> From<Option<T>> for J { fn from(x: Option<T>) -> J { x.map_or(J::Null, Into::into) } }

/// compact, as JSON.stringify() writes it; to_string() comes with it
impl fmt::Display for J {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        use fmt::Write;
        fn text(s: &str, f: &mut fmt::Formatter) -> fmt::Result { f.write_char('"')?; for c in s.chars() { match c { '"' => f.write_str("\\\"")?, '\\' => f.write_str("\\\\")?, '\n' => f.write_str("\\n")?, '\r' => f.write_str("\\r")?, '\t' => f.write_str("\\t")?, c if c < ' ' => write!(f, "\\u{:04x}", c as u32)?, c => f.write_char(c)? } } f.write_char('"') }
        match self {
            J::Null => f.write_str("null"), J::Bool(b) => write!(f, "{b}"), J::Str(s) => text(s, f),
            J::Num(x) if !x.is_finite() => f.write_str("null"), J::Num(x) if *x == 0. => f.write_char('0'), J::Num(x) if !(1e-6..1e21).contains(&x.abs()) => write!(f, "{x:e}"), J::Num(x) => write!(f, "{x}"),
            J::Arr(a) => { f.write_char('[')?; for (i, v) in a.iter().enumerate() { if i > 0 { f.write_char(',')?; } v.fmt(f)?; } f.write_char(']') }
            J::Obj(o) => { f.write_char('{')?; for (i, (k, v)) in o.iter().enumerate() { if i > 0 { f.write_char(',')?; } text(k, f)?; f.write_char(':')?; v.fmt(f)?; } f.write_char('}') }
        }
    }
}

struct P<'a> { b: &'a [u8], s: &'a str, i: usize, deep: u32 }
const TEN: [f64; 23] = [1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15, 1e16, 1e17, 1e18, 1e19, 1e20, 1e21, 1e22];
impl P<'_> {
    fn bad<T>(&self, why: &str) -> Result<T, String> { Err(format!("{why} at byte {}", self.i)) }
    fn at(&self) -> u8 { *self.b.get(self.i).unwrap_or(&0) }
    fn gap(&mut self) { while matches!(self.at(), b' ' | b'\n' | b'\r' | b'\t') { self.i += 1; } }
    fn word(&mut self, w: &str, v: J) -> Result<J, String> { if self.b[self.i..].starts_with(w.as_bytes()) { self.i += w.len(); Ok(v) } else { self.bad("not a value") } }
    fn value(&mut self) -> Result<J, String> {
        self.gap(); match self.at() {
            b'-' | b'0'..=b'9' => self.number(), b'"' => Ok(J::Str(self.text()?)), b't' => self.word("true", J::Bool(true)), b'f' => self.word("false", J::Bool(false)), b'n' => self.word("null", J::Null),
            c @ (b'[' | b'{') => {
                if self.deep > 200 { return self.bad("too deep"); } self.deep += 1; self.i += 1; self.gap(); let v = if c == b'[' {
                    let mut a = vec![]; if self.at() == b']' { self.i += 1; } else { loop { a.push(self.value()?); self.gap(); self.i += 1; match self.b.get(self.i - 1) { Some(b',') => (), Some(b']') => break, _ => return self.bad("list not closed") } } } J::Arr(a)
                } else {
                    let mut o = vec![]; if self.at() == b'}' { self.i += 1; } else { loop { self.gap(); if self.at() != b'"' { return self.bad("no name"); } let k = self.text()?; self.gap(); if self.at() != b':' { return self.bad("no colon"); } self.i += 1; o.push((k, self.value()?)); self.gap(); self.i += 1; match self.b.get(self.i - 1) { Some(b',') => (), Some(b'}') => break, _ => return self.bad("object not closed") } } } J::Obj(o)
                }; self.deep -= 1; Ok(v)
            }
            _ => self.bad("not a value"),
        }
    }
    /// Up to 53 bits of digits and a power of ten that f64 holds exactly make one correctly rounded division; that is nearly every number there is in the game's files. The rest goes the slow way
    fn number(&mut self) -> Result<J, String> {
        let from = self.i; let neg = self.at() == b'-'; self.i += neg as usize; let (mut m, mut e, mut n) = (0u64, 0i32, 0u32);
        let mut digits = |p: &mut Self, k: i32| { let i = p.i; while let c @ b'0'..=b'9' = p.at() { if n < 19 { m = m * 10 + (c - b'0') as u64; n += (m > 0) as u32; e -= k; } else { n = 99; } p.i += 1; } p.i > i };
        if !digits(self, 0) { return self.bad("no digits"); } if self.at() == b'.' { self.i += 1; if !digits(self, 1) { return self.bad("no digits"); } }
        let mut far = n > 19; if self.at() | 32 == b'e' { self.i += 1; let s = self.at(); if s == b'-' || s == b'+' { self.i += 1; } let (mut x, i) = (0i32, self.i); while let c @ b'0'..=b'9' = self.at() { x = (x * 10 + (c - b'0') as i32).min(9999); self.i += 1; } if i == self.i { return self.bad("no digits"); } e += if s == b'-' { -x } else { x }; }
        far |= m >= 1 << 53 || e.abs() > 22; let x = if far { self.s[from..self.i].parse::<f64>().map_err(|e| e.to_string())? } else { let x = m as f64; let x = if e < 0 { x / TEN[-e as usize] } else { x * TEN[e as usize] }; if neg { -x } else { x } }; Ok(J::Num(x))
    }
    fn hex(&mut self) -> Result<u32, String> { let r = self.b.get(self.i..self.i + 4).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u32::from_str_radix(h, 16).ok()); self.i += 4; r.ok_or_else(|| "bad \\u".into()) }
    fn text(&mut self) -> Result<String, String> {
        self.i += 1; let mut o = String::new(); loop {
            let from = self.i; while !matches!(self.at(), b'"' | b'\\' | 0) { self.i += 1; } o.push_str(&self.s[from..self.i]);
            match self.b.get(self.i) { Some(b'"') => { self.i += 1; return Ok(o); } Some(b'\\') => { let c = *self.b.get(self.i + 1).unwrap_or(&0); self.i += 2; o.push(match c { b'n' => '\n', b't' => '\t', b'r' => '\r', b'b' => '\u{8}', b'f' => '\u{c}', b'"' | b'\\' | b'/' => c as char,
                b'u' => { let mut h = self.hex()?; if (0xD800..0xDC00).contains(&h) && self.b[self.i.min(self.b.len())..].starts_with(b"\\u") { self.i += 2; let l = self.hex()?; h = 0x10000 + ((h - 0xD800) << 10) + (l.wrapping_sub(0xDC00) & 0x3FF); } char::from_u32(h).unwrap_or('\u{FFFD}') } _ => return self.bad("bad escape") }); } _ => return self.bad("text not closed") }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn there_and_back() { let t = r#"{"a":[1,-2.5,0.1,1e-9,123456789012345680000,true,null],"b":{"c":"x\"\\\n\u0001é😀"},"d":[],"e":{}}"#; let j = J::parse(t).unwrap(); assert_eq!(j.to_string(), t); assert_eq!(j["a"][1].f(), -2.5); assert_eq!(j["b"]["c"].str(), "x\"\\\n\u{1}é😀"); assert!(j["no"][3]["thing"].is_null()); assert_eq!(J::parse(r#""\ud83d\ude00\/""#).unwrap().str(), "😀/"); }
    #[test]
    fn numbers_are_the_nearest() { let mut m = m3::Mulberry::new(5); for i in 0..200000 { let x = (m.next() - 0.5) * 10f64.powi(i % 40 - 20); let t = if i % 3 == 0 { format!("{x:e}") } else if i % 3 == 1 { format!("{x}") } else { format!("{x:.5}") }; assert_eq!(J::parse(&t).unwrap().f().to_bits(), t.parse::<f64>().unwrap().to_bits(), "{t}"); } for t in ["9007199254740993", "0.30000000000000004", "1e22", "1e23", "4.35", "00000.1", "1.7976931348623157e308", "5e-324"] { assert_eq!(J::parse(t).unwrap().f(), t.parse::<f64>().unwrap(), "{t}"); } }
    #[test]
    fn broken_files_are_refused() { for t in ["", "[", "[1,", "[1 2]", "{\"a\"}", "{\"a\":}", "{a:1}", "tru", "\"x", "\"\\u12", "\"\\ud800\\u", "1 1", "-", "1.", "1e", "[1,]", "\"\\", "{\"a\":1"] { assert!(J::parse(t).is_err(), "{t}"); } assert!(J::parse(&"[".repeat(100000)).is_err()); }
    #[test]
    fn set_replaces() { let mut j = J::Null; j.set("a", 1); j.set("b", vec![1., 2.]); j.set("a", "x"); assert_eq!(j.to_string(), r#"{"a":"x","b":[1,2]}"#); }
}
