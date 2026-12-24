//! Tokens and the preprocessor: comments, #define (objects and functions), #ifdef/#if defined()/#elif/#else.
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub enum Tok {
    Id(String),
    Int(String),
    Float(String),
    P(&'static str),
}

const PUNCT: &[&str] = &[
    "<<=", ">>=", "##", "++", "--", "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=", "==", "!=", "<=", ">=", "&&", "||", "^^", "<<", ">>", "+", "-", "*", "/", "%", "&", "|", "^", "~", "!", "<", ">", "=", "?", ":", ";", ",", ".", "(", ")", "[", "]", "{", "}", "#",
];

pub fn lex(s: &str) -> Result<Vec<Tok>, String> {
    let b = s.as_bytes();
    let (mut i, mut out) = (0, Vec::new());
    while i < b.len() {
        let c = b[i];
        if c.is_ascii_whitespace() {
            i += 1;
        } else if c.is_ascii_alphabetic() || c == b'_' {
            let a = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            out.push(Tok::Id(s[a..i].into()));
        } else if c.is_ascii_digit() || c == b'.' && i + 1 < b.len() && b[i + 1].is_ascii_digit() {
            let a = i;
            let mut fl = false;
            if c == b'0' && i + 1 < b.len() && (b[i + 1] | 32) == b'x' {
                i += 2;
                while i < b.len() && b[i].is_ascii_hexdigit() {
                    i += 1;
                }
            } else {
                while i < b.len() && b[i].is_ascii_digit() {
                    i += 1;
                }
                if i < b.len() && b[i] == b'.' {
                    fl = true;
                    i += 1;
                    while i < b.len() && b[i].is_ascii_digit() {
                        i += 1;
                    }
                }
                if i < b.len() && (b[i] | 32) == b'e' {
                    fl = true;
                    i += 1;
                    if b[i] == b'-' || b[i] == b'+' {
                        i += 1;
                    }
                    while i < b.len() && b[i].is_ascii_digit() {
                        i += 1;
                    }
                }
            }
            let mut t = s[a..i].to_string();
            if i < b.len() && (b[i] | 32) == b'f' {
                i += 1;
                fl = true;
            }
            if i < b.len() && (b[i] | 32) == b'u' {
                i += 1;
                t.push('u');
            }
            if fl {
                // WGSL wants digits on both sides of the point
                if t.starts_with('.') {
                    t.insert(0, '0');
                }
                if let Some(p) = t.find('.') {
                    if t.as_bytes().get(p + 1).is_none_or(|c| !c.is_ascii_digit()) {
                        t.insert(p + 1, '0');
                    }
                }
                out.push(Tok::Float(t));
            } else {
                out.push(Tok::Int(t));
            }
        } else {
            match PUNCT.iter().find(|p| s[i..].starts_with(**p)) {
                Some(p) => {
                    out.push(Tok::P(p));
                    i += p.len();
                }
                None => return Err(format!("strange character {:?}", s[i..].chars().next())),
            }
        }
    }
    Ok(out)
}

#[derive(Clone)]
struct Macro {
    args: Option<Vec<String>>,
    body: Vec<Tok>,
}

fn strip_comments(s: &str) -> String {
    let b = s.as_bytes();
    let (mut o, mut i) = (Vec::with_capacity(b.len()), 0);
    while i < b.len() {
        if b[i] == b'/' && b.get(i + 1) == Some(&b'/') {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
        } else if b[i] == b'/' && b.get(i + 1) == Some(&b'*') {
            i += 2;
            while i + 1 < b.len() && !(b[i] == b'*' && b[i + 1] == b'/') {
                if b[i] == b'\n' {
                    o.push(b'\n');
                }
                i += 1;
            }
            i += 2;
            o.push(b' ');
        } else {
            o.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(o).unwrap()
}

fn expand(t: &[Tok], m: &HashMap<String, Macro>, hide: &mut Vec<String>) -> Result<Vec<Tok>, String> {
    let (mut o, mut i) = (Vec::with_capacity(t.len()), 0);
    while i < t.len() {
        let Tok::Id(n) = &t[i] else {
            o.push(t[i].clone());
            i += 1;
            continue;
        };
        let Some(mc) = m.get(n).filter(|_| !hide.contains(n)) else {
            o.push(t[i].clone());
            i += 1;
            continue;
        };
        i += 1;
        let body = match &mc.args {
            None => mc.body.clone(),
            Some(names) => {
                if t.get(i) != Some(&Tok::P("(")) {
                    o.push(Tok::Id(n.clone()));
                    continue;
                }
                i += 1;
                let (mut depth, mut args) = (0, vec![Vec::new()]);
                loop {
                    let k = t.get(i).ok_or_else(|| format!("macro {n}: no closing bracket"))?;
                    i += 1;
                    match k {
                        Tok::P(")") if depth == 0 => break,
                        Tok::P(",") if depth == 0 => args.push(Vec::new()),
                        _ => {
                            if matches!(k, Tok::P("(") | Tok::P("[")) {
                                depth += 1
                            }
                            if matches!(k, Tok::P(")") | Tok::P("]")) {
                                depth -= 1
                            }
                            args.last_mut().unwrap().push(k.clone())
                        }
                    }
                }
                if args.len() != names.len() {
                    return Err(format!("macro {n}: {} arguments, wants {}", args.len(), names.len()));
                }
                let args = args.iter().map(|a| expand(a, m, hide)).collect::<Result<Vec<_>, _>>()?;
                let mut b = Vec::new();
                for k in &mc.body {
                    match k {
                        Tok::Id(x) if names.contains(x) => b.extend(args[names.iter().position(|q| q == x).unwrap()].clone()),
                        _ => b.push(k.clone()),
                    }
                }
                b
            }
        };
        hide.push(n.clone());
        o.extend(expand(&body, m, hide)?);
        hide.pop();
    }
    Ok(o)
}

/// #if: integers, defined(X), ! && || == != < > and brackets
fn cond(t: &[Tok], m: &HashMap<String, Macro>) -> Result<bool, String> {
    let mut q = Vec::new();
    let mut i = 0;
    while i < t.len() {
        if t[i] == Tok::Id("defined".into()) {
            let b = t.get(i + 1) == Some(&Tok::P("("));
            let Some(Tok::Id(n)) = t.get(i + 1 + b as usize) else { return Err("defined()".into()) };
            q.push(Tok::Int((m.contains_key(n) as i32).to_string()));
            i += if b { 4 } else { 2 };
        } else {
            q.push(t[i].clone());
            i += 1;
        }
    }
    let q = expand(&q, m, &mut vec![])?;
    fn prec(p: &str) -> u8 {
        match p {
            "||" => 1,
            "&&" => 2,
            "==" | "!=" => 3,
            "<" | ">" | "<=" | ">=" => 4,
            "+" | "-" => 5,
            _ => 0,
        }
    }
    fn go(t: &[Tok], i: &mut usize, min: u8) -> Result<i64, String> {
        let mut a = match t.get(*i) {
            Some(Tok::P("!")) => {
                *i += 1;
                (go(t, i, 9)? == 0) as i64
            }
            Some(Tok::P("(")) => {
                *i += 1;
                let v = go(t, i, 1)?;
                *i += 1;
                v
            }
            Some(Tok::Int(s)) => {
                *i += 1;
                s.parse().map_err(|_| "number in #if")?
            }
            Some(Tok::Id(_)) => {
                *i += 1;
                0
            }
            x => return Err(format!("#if: {x:?}")),
        };
        while let Some(Tok::P(p)) = t.get(*i) {
            let q = prec(p);
            if q < min || q == 0 {
                break;
            }
            *i += 1;
            let b = go(t, i, q + 1)?;
            a = match *p {
                "||" => (a != 0 || b != 0) as i64,
                "&&" => (a != 0 && b != 0) as i64,
                "==" => (a == b) as i64,
                "!=" => (a != b) as i64,
                "<" => (a < b) as i64,
                ">" => (a > b) as i64,
                "<=" => (a <= b) as i64,
                ">=" => (a >= b) as i64,
                "+" => a + b,
                _ => a - b,
            };
        }
        Ok(a)
    }
    Ok(go(&q, &mut 0, 1)? != 0)
}

pub fn preprocess(src: &str) -> Result<Vec<Tok>, String> {
    let src = strip_comments(src).replace("\\\n", " ");
    let mut m: HashMap<String, Macro> = HashMap::new();
    let (mut out, mut chunk) = (Vec::new(), String::new());
    let mut st: Vec<(bool, bool)> = Vec::new(); // (this branch is live, some branch was taken)
    macro_rules! flush {
        () => {
            if !chunk.trim().is_empty() {
                out.extend(expand(&lex(&chunk)?, &m, &mut vec![])?);
            }
            chunk.clear();
        };
    }
    for line in src.lines() {
        let l = line.trim();
        let live = st.iter().all(|s| s.0);
        if let Some(d) = l.strip_prefix('#') {
            let d = d.trim();
            let (w, rest) = d.split_once(|c: char| c.is_whitespace() || c == '(').map(|(a, _)| (a, d[a.len()..].trim())).unwrap_or((d, ""));
            let outer = st.iter().rev().skip(1).all(|s| s.0);
            match w {
                "define" if live => {
                    flush!();
                    let e = rest.find(|c: char| !(c.is_alphanumeric() || c == '_')).unwrap_or(rest.len());
                    let (name, tail) = rest.split_at(e);
                    let mac = if let Some(t) = tail.strip_prefix('(') {
                        let e = t.find(')').ok_or("define")?;
                        Macro { args: Some(t[..e].split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()), body: lex(&t[e + 1..])? }
                    } else {
                        Macro { args: None, body: lex(tail)? }
                    };
                    m.insert(name.into(), mac);
                }
                "undef" if live => {
                    flush!();
                    m.remove(rest);
                }
                "ifdef" | "ifndef" | "if" => {
                    flush!();
                    let v = live && if w == "if" { cond(&lex(rest)?, &m)? } else { m.contains_key(rest) == (w == "ifdef") };
                    st.push((v, v));
                }
                "elif" => {
                    flush!();
                    let v = { let t = st.last().ok_or("#elif")?.1; outer && !t && cond(&lex(rest)?, &m)? };
                    let s = st.last_mut().unwrap();
                    s.0 = v;
                    s.1 |= v;
                }
                "else" => {
                    flush!();
                    let s = st.last_mut().ok_or("#else")?;
                    s.0 = outer && !s.1;
                    s.1 = true;
                }
                "endif" => {
                    flush!();
                    st.pop().ok_or("#endif")?;
                }
                _ => {}
            }
        } else if live {
            chunk.push_str(line);
            chunk.push('\n');
        }
    }
    flush!();
    if !st.is_empty() {
        return Err("an #if is never closed".into());
    }
    Ok(out)
}
