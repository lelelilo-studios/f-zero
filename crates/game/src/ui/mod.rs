//! Everything drawn over the scene: menus, HUD, results. DOM only; writes happen when a value actually changes.
use crate::js::*;
use m3::*;
use sim::{Circuit, Craft, KMH, PILOTS, Race, SHIPS, Track};
use std::cell::{Cell, RefCell};
use std::fmt::Write;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use web_sys::{CanvasRenderingContext2d, Element, HtmlCanvasElement, HtmlElement};

pub fn doc() -> web_sys::Document { web_sys::window().unwrap().document().unwrap() }
/// size of the window
pub fn window_size() -> (f64, f64) { let w = web_sys::window().unwrap(); (w.inner_width().unwrap().as_f64().unwrap_or(1.), w.inner_height().unwrap().as_f64().unwrap_or(1.)) }
/// have f called for every such event anywhere on the page
pub fn listen(at: &JsValue, name: &str, f: impl FnMut(web_sys::Event) + 'static) { let c = Closure::<dyn FnMut(web_sys::Event)>::new(f); call2(at, "addEventListener", &name.into(), c.as_ref()); c.forget(); }
pub fn fmt(t: f64) -> String { if !t.is_finite() { return "–".into(); } let n = round(t.max(0.) * 1000.) as u64; format!("{}:{:02}.{:03}", n / 60000, n / 1000 % 60, n % 1000) }
fn esc(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;") }

/// a piece of the page that remembers what it shows
pub struct E { pub el: HtmlElement, t: RefCell<String>, y: RefCell<Vec<(&'static str, String)>>, c: RefCell<Vec<(&'static str, bool)>> }
impl E {
    fn of(el: Element) -> E { E { el: el.unchecked_into(), t: RefCell::default(), y: RefCell::default(), c: RefCell::default() } }
    fn find(root: &Element, q: &str) -> E { E::of(root.query_selector(q).unwrap().unwrap_or_else(|| panic!("no {q}"))) }
    fn all(root: &Element, q: &str) -> Vec<E> { let l = root.query_selector_all(q).unwrap(); (0..l.length()).map(|i| E::of(l.get(i).unwrap().unchecked_into())).collect() }
    pub fn txt(&self, s: &str) { if *self.t.borrow() != s { *self.t.borrow_mut() = s.into(); self.el.set_text_content(Some(s)); } }
    pub fn sty(&self, k: &'static str, v: &str) { let mut y = self.y.borrow_mut(); let q = match y.iter_mut().find(|q| q.0 == k) { Some(q) => { if q.1 == v { return; } q.1.clear(); q.1.push_str(v); q } None => { y.push((k, v.into())); y.last_mut().unwrap() } }; let _ = self.el.style().set_property(k, &q.1); }
    pub fn cls(&self, k: &'static str, on: bool) { let mut c = self.c.borrow_mut(); match c.iter_mut().find(|q| q.0 == k) { Some(q) if q.1 == on => return, Some(q) => q.1 = on, None => c.push((k, on)) } let _ = self.el.class_list().toggle_with_force(k, on); }
    fn html(&self, s: &str) { self.t.borrow_mut().clear(); self.el.set_inner_html(s); }
    fn on(&self) -> bool { self.c.borrow().iter().any(|q| q.0 == "on" && q.1) }
}
/// figures that keep their places: each has a box of its own width
struct Digits { e: E, s: String, d: Vec<Element> }
impl Digits {
    fn set(&mut self, s: &str) {
        if self.s == s { return; } let n = s.chars().count(); if self.d.len() != n { self.e.el.set_inner_html(&s.chars().map(|c| format!("<span class=\"dg{}\">{c}</span>", if c == ':' || c == '.' { " p" } else { "" })).collect::<String>()); let l = self.e.el.children(); self.d = (0..l.length()).map(|i| l.item(i).unwrap()).collect(); }
        else { for ((a, b), d) in self.s.chars().zip(s.chars()).zip(&self.d) { if a != b { d.set_text_content(Some(b.encode_utf8(&mut [0; 4]))); } } } self.s = s.into();
    }
}

/// what an entry in a menu does
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act { Race, Trial, Circuits, Help, Settings, Start, Resume, Restart, Quit, Garage, Title, Fly(usize), Harder, Back }
/// what an entry in a menu turns
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Knob { Ship, Pilot, Level, Laps, Quality, Blur, Shake, Assist, Music, Sfx, Voice }
/// what the player has asked for
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cmd { Do(Act), Turn(Knob, i32), /** another entry is lit now */ Moved }
#[derive(Clone, Default)]
pub struct Item { pub label: String, pub val: String, pub note: &'static str, pub act: Option<Act>, pub knob: Option<Knob>, pub go: bool }
pub fn item(label: &str, act: Act) -> Item { Item { label: label.into(), act: Some(act), ..Default::default() } }
pub fn knob(label: &str, val: impl Into<String>, k: Knob) -> Item { Item { label: label.into(), val: val.into(), knob: Some(k), ..Default::default() } }
#[derive(Clone, Copy, PartialEq)]
pub enum Key { Up, Dn, Lf, Rt, Ok }
enum Ptr { Over(i32), Click(i32, i32), Back }
/// a line of the table of results: place, name, craft, best lap, time; in a time trial: lap, time, how far off the best
pub struct Row { pub me: bool, pub c: Vec<String> }
pub struct World { pub c: &'static Circuit, pub here: bool, pub best: Option<f64> }
struct Tag { e: E, dmg: E, no: E, name: E, bar: E, fill: E }

pub struct Ui {
    root: Element, scr: Vec<(String, E)>, ptr: Rc<RefCell<Vec<Ptr>>>, pub items: Vec<Item>, els: Vec<Element>, pub sel: usize, horiz: bool,
    pos: E, of: E, lap: E, near: E, nr: Vec<E>, t: Digits, best: E, last: E, alt: E, alt_n: E, alt_l: E, d: E, slip: E, slip_f: E, slip_t: E, n: Digits, hull: E, bk: E, fl: E, hl: E, sg: E, gain: E, spd: E, bo: E, kos: E, atk: E, atk_f: E, m: E, s: E, sec: E, li: E, lis: Vec<E>, tip: E, warn: E, chk: E, chk_n: E, chk_d: E, side: Vec<E>, tags: Vec<Tag>,
    tip_h: String, tip_r: Option<(f64, [f64; 6])>, /** what no name may cover, measured once for each width of the window */ keep: (f64, f64, Vec<[f64; 4]>), until: [f64; 2], hull_of: f64, trail: f64, trail_f: f64, trail_t: f64, gain0: f64, gain_t: f64, was_chg: bool, glow: f64, side_t: f64, chk_x: f64, map_t: f64, map_k: [f64; 3], map: CanvasRenderingContext2d, map_bg: HtmlCanvasElement, /** when a craft was last hit by the player, and how hard */ dmg: Vec<(f64, f64)>, wait_at: f64, pub no_tags: bool,
}
impl Ui {
    pub fn new() -> Ui {
        let root = doc().get_element_by_id("ui").expect("the page has no #ui"); root.insert_adjacent_html("afterbegin", include_str!("page.html")).unwrap(); let l = root.children(); let scr: Vec<(String, E)> = (0..l.length()).map(|i| { let e = l.item(i).unwrap(); (e.id(), E::of(e)) }).collect();
        let h = scr.iter().find(|s| s.0 == "hud").unwrap().1.el.clone(); let q = |s: &str| E::find(&h, s); let dig = |s: &str| Digits { e: E::find(&h, s), s: String::new(), d: vec![] };
        let tags = (0..6).map(|_| { let e = doc().create_element("div").unwrap(); e.set_class_name("tag"); e.set_inner_html("<em></em><i><b></b><span></span></i><s><u></u></s>"); let _ = h.append_child(&e); let f = |q: &str| E::find(&e, q); Tag { dmg: f("em"), no: f("b"), name: f("span"), bar: f("s"), fill: f("u"), e: E::of(e) } }).collect();
        // where the pointer is and what it presses: taken down here, dealt with at the start of the next picture
        let ptr = Rc::new(RefCell::new(vec![])); let win: JsValue = web_sys::window().unwrap().into(); let hit = |e: &web_sys::Event, q: &str| e.target().and_then(|t| t.dyn_into::<Element>().ok()).and_then(|t| t.closest(q).ok().flatten()).filter(|t| t.closest("#ui>.on").ok().flatten().is_some());
        let p = ptr.clone(); let last = Cell::new(-1); listen(&win, "pointermove", move |e| if let Some(i) = hit(&e, "[data-i]").and_then(|t| t.get_attribute("data-i")).and_then(|i| i.parse().ok()) { if last.replace(i) != i { p.borrow_mut().push(Ptr::Over(i)); } } else { last.set(-1); });
        let p = ptr.clone(); listen(&root, "click", move |e| { if hit(&e, ".foot .esc").is_some() { return p.borrow_mut().push(Ptr::Back); } let Some(t) = hit(&e, "[data-i]") else { return }; let r = t.get_bounding_client_rect(); let x = num(&e, "clientX") - r.left(); p.borrow_mut().push(Ptr::Click(t.get_attribute("data-i").and_then(|i| i.parse().ok()).unwrap_or(0), if x < r.width() * 0.35 { -1 } else { 1 })); });
        let map: HtmlCanvasElement = h.query_selector(".map").unwrap().unwrap().unchecked_into(); let ctx = |c: &HtmlCanvasElement| c.get_context("2d").unwrap().unwrap().unchecked_into::<CanvasRenderingContext2d>();
        let ui = Ui { ptr, items: vec![], els: vec![], sel: 0, horiz: false, pos: q(".pos .x"), of: q(".pos sup"), lap: q(".lap"), near: q(".near"), nr: E::all(&h, ".near>*"), t: dig(".tim .t"), best: q(".tim p b"), last: q(".lst b"), alt: q(".alt"), alt_n: q(".alt b"), alt_l: q(".alt span"), d: q(".tim .d"), slip: q(".slip"), slip_f: q(".slip .f"), slip_t: q(".slip span"), n: dig(".spd .n span"), hull: q(".hull"), bk: q(".bk"), fl: q(".fl"), hl: q(".hl b"), sg: q(".hl span"), gain: q(".hl i"), spd: q(".spd"), bo: q(".bo"), kos: q(".kos"), atk: q(".atk"), atk_f: q(".atk i b"), m: q(".msg .m"), s: q(".msg .s"), sec: q(".sec"), li: q(".lights"), lis: E::all(&h, ".lights i"), tip: q(".tip"), warn: q(".warn"), chk: q(".chk"), chk_n: q(".chk b"), chk_d: q(".chk span"), side: E::all(&root, "#side i"), tags,
            tip_h: String::new(), tip_r: None, keep: (0., 10., vec![]), until: [0.; 2], hull_of: 0., trail: 1., trail_f: 1., trail_t: 0., gain0: 0., gain_t: 0., was_chg: false, glow: 0., side_t: 0., chk_x: 0., map_t: 0., map_k: [1., 0., 0.], map: ctx(&map), map_bg: doc().create_element("canvas").unwrap().unchecked_into(), dmg: vec![], wait_at: 0., no_tags: false, root, scr };
        ui.glow_off(); ui
    }
    pub fn id(&self, id: &str) -> &E { &self.scr.iter().find(|s| s.0 == id).unwrap_or_else(|| panic!("no screen {id}")).1 }
    fn q(&self, id: &str, q: &str) -> E { E::find(&self.id(id).el, q) }
    pub fn showing(&self, id: &str) -> bool { self.id(id).on() }
    pub fn show(&self, id: &str) { for (k, e) in &self.scr { if !["fade", "hurt", "glow", "side", "touch", "boot"].contains(&k.as_str()) { e.cls("on", k == id); } } self.id("touch").cls("off", id != "hud"); }
    pub fn boot(&self, p: f64) { let b = self.id("boot"); let _ = E::find(&b.el, "i b").el.style().set_property("width", &format!("{:.1}%", p * 100.)); E::find(&b.el, "p span+span").el.set_text_content(Some(&format!("{}%", round(p * 100.)))); }
    pub fn boot_done(&self) { let b = self.id("boot"); let _ = b.el.class_list().remove_1("on"); }
    pub fn fade(&self, a: f64) { self.id("fade").sty("opacity", &format!("{a:.3}")); }
    /// black that lasts longer than a blink says what for. k: how far, or -1 when it is over
    pub fn wait(&mut self, k: f64) { let n = now(); if k < 0. { self.wait_at = 0.; self.id("fade").cls("say", false); return; } if self.wait_at == 0. { self.wait_at = n; } if n - self.wait_at > 450. { self.id("fade").cls("say", true); self.q("fade", "b").el.set_text_content(Some(&format!("{}%", (k * 100.) as i32))); } }
    pub fn hurt(&self, a: f64) { self.id("hurt").sty("opacity", &format!("{a:.2}")); }

    // ---- menus
    fn list(&mut self, id: &str, q: &str, items: Vec<Item>, sel: usize, horiz: bool, row: impl Fn(&Item, usize) -> String) { let b = self.q(id, q); b.el.set_inner_html(&items.iter().enumerate().map(|(i, it)| row(it, i)).collect::<String>()); self.els = E::all(&b.el, "[data-i]").into_iter().map(|e| e.el.into()).collect(); self.horiz = horiz; let n = items.len(); self.items = items; self.focus(sel.min(n.max(1) - 1) as i32); }
    fn menu(&mut self, id: &str, items: Vec<Item>, sel: usize, horiz: bool) { self.list(id, ".menu", items, sel, horiz, |it, i| format!("<button data-i=\"{i}\">{}{}</button>", esc(&it.label), if it.note.is_empty() { String::new() } else { format!("<sup>{}</sup>", it.note) })); }
    fn focus(&mut self, i: i32) { let n = self.items.len() as i32; if n == 0 { return; } self.sel = i.rem_euclid(n) as usize; for (k, e) in self.els.iter().enumerate() { let _ = e.class_list().toggle_with_force("sel", k == self.sel); } }
    fn fire(&self, dir: i32) -> Option<Cmd> { let it = self.items.get(self.sel)?; match (dir, it.act, it.knob) { (0, Some(a), _) => Some(Cmd::Do(a)), (d, _, Some(k)) => Some(Cmd::Turn(k, if d == 0 { 1 } else { d })), _ => None } }
    pub fn key(&mut self, k: Key) -> Option<Cmd> {
        if self.items.is_empty() { return None; } let (go, turn) = match (k, self.horiz) { (Key::Up, false) | (Key::Lf, true) => (-1, 0), (Key::Dn, false) | (Key::Rt, true) => (1, 0), (Key::Lf, false) | (Key::Dn, true) => (0, -1), (Key::Rt, false) | (Key::Up, true) => (0, 1), (Key::Ok, _) => return self.fire(0) };
        if go != 0 { self.focus(self.sel as i32 + go); return Some(Cmd::Moved); } self.items[self.sel].knob.and_then(|_| self.fire(turn))
    }
    /// what the pointer has asked for since the last picture
    pub fn poll(&mut self) -> Vec<Cmd> {
        let l = std::mem::take(&mut *self.ptr.borrow_mut()); let mut o = vec![]; for p in l { match p { Ptr::Over(i) if i as usize != self.sel => self.focus(i), Ptr::Over(_) => {} Ptr::Back => o.push(Cmd::Do(Act::Back)), Ptr::Click(i, d) => { self.focus(i); let turns = self.items.get(self.sel).is_some_and(|i| i.knob.is_some()); o.extend(self.fire(if turns { d } else { 0 })); } } } o
    }
    pub fn title(&mut self, name: &str, items: Vec<Item>, sel: usize) { self.show("title"); self.q("title", "h2 b").txt(name); self.menu("title", items, sel, false); }
    pub fn pause(&mut self, items: Vec<Item>, place: &str) { self.show("pause"); self.q("pause", ".where").txt(place); self.menu("pause", items, 0, false); }
    pub fn card(&mut self, name: &str, bits: &[String]) { self.show("card"); self.items.clear(); self.q("card", ".x").txt(&name.to_uppercase()); self.q("card", "p").html(&bits.iter().map(|b| format!("<span>{}</span>", esc(b))).collect::<String>()); }
    pub fn help(&mut self) { self.show("help"); self.items.clear(); }
    pub fn settings(&mut self, rows: Vec<Item>, sel: usize) { self.show("settings"); self.list("settings", ".set", rows, sel, false, |r, i| format!("<div class=\"row\" data-i=\"{i}\"><span>{}</span><b>{}</b><small>{}</small></div>", esc(&r.label), esc(&r.val), esc(r.note))); }
    pub fn circuits(&mut self, all: &[World]) {
        self.show("circuits"); let sel = all.iter().position(|w| w.here).unwrap_or(0); let it = (0..all.len()).map(|i| item(all[i].c.name, Act::Fly(i))).collect();
        self.list("circuits", ".worlds", it, sel, true, |_, i| { let w = &all[i]; let c = w.c; format!("<div class=\"world\" data-i=\"{i}\" role=\"button\"><img alt=\"\" src=\"assets/circuits/{}.webp\"><small>{}</small><h4 class=\"x\">{}</h4><p>{}</p><dl><dt>A lap takes</dt><dd>{}</dd><dt>Your best</dt><dd>{}</dd></dl><b>{}</b></div>", c.id, esc(c.planet), esc(&c.name.to_uppercase()), esc(c.line), c.lap, fmt(w.best.unwrap_or(f64::INFINITY)), if w.here { "You are here" } else { "Fly there" }) });
    }
    pub fn garage(&mut self, ship: usize, pilot: usize, opts: Vec<Item>, sel: usize) {
        self.show("garage"); let s = &SHIPS[ship]; self.q("garage", ".mk").txt(s.maker); self.q("garage", ".nm").txt(&s.name.to_uppercase()); self.q("garage", ".bl").txt(s.blurb);
        // against the four that exist: the best at a thing has a full bar
        let rows = [("Top speed", (|s| s.top) as fn(&sim::Ship) -> f64), ("Thrust", |s| s.accel), ("Grip", |s| s.grip), ("Surge", |s| s.surge), ("Hull", |s| s.hull), ("Weight", |s| s.mass)]; let st = self.q("garage", ".stats"); if st.el.children().length() == 0 { st.html(&rows.iter().map(|r| format!("<span>{}</span><i><b></b></i><em></em>", r.0)).collect::<String>()); }
        let (b, e) = (E::all(&st.el, "b"), E::all(&st.el, "em")); for (i, (_, f)) in rows.iter().enumerate() { let (lo, hi) = SHIPS.iter().fold((1e9f64, -1e9f64), |a, s| (a.0.min(f(s)), a.1.max(f(s)))); let v = round(20. + 80. * (f(s) - lo) / (hi - lo)); b[i].sty("width", &format!("{v}%")); e[i].txt(&v.to_string()); }
        let p = &PILOTS[pilot]; let src = format!("assets/pilots/{}.webp", p.id); let im = self.q("garage", ".pil img"); if im.el.get_attribute("src").as_deref() != Some(&src) { let _ = im.el.set_attribute("src", &src); } self.q("garage", ".pil h3").txt(&p.name.to_uppercase()); self.q("garage", ".pil p").txt(p.line);
        self.list("garage", ".opts", opts, sel, true, |o, i| format!("<div class=\"opt {}\" data-i=\"{i}\"><small>{}</small><b>{}</b></div>", if o.go { "go" } else { "arrows" }, esc(&o.label), esc(&o.val)));
    }
    pub fn results(&mut self, big: &str, head: &str, sub: &str, solo: bool, rows: &[Row], items: Vec<Item>) {
        self.show("results"); self.q("results", ".big .x").txt(big); self.q("results", ".big h3").txt(head); self.q("results", ".big p").txt(sub); let td = |t: &str, r: &Row| format!("<tr class=\"{}\">{}</tr>", if r.me { "me" } else { "" }, r.c.iter().map(|c| format!("<{t}>{}</{t}>", esc(c))).collect::<String>());
        let head = Row { me: false, c: (if solo { &["", "Lap", "", "Time", "To best"] } else { &["", "Pilot", "Craft", "Best lap", "Time"] }).iter().map(|s| s.to_string()).collect() }; self.q("results", "table").html(&(td("th", &head) + &rows.iter().map(|r| td("td", r)).collect::<String>())); self.menu("results", items, 0, true);
    }

    // ---- HUD
    fn at_map(&self, p: V3) -> (f64, f64) { let [k, x, y] = self.map_k; (p.x * k + x, p.z * k + y) }
    /// the lap from above, drawn from the lowest road up, so that whatever passes over passes over
    pub fn set_map(&mut self, t: &Track) {
        const W: f64 = 380.; const N: usize = 900; self.map_bg.set_width(W as u32); self.map_bg.set_height(W as u32); let g: CanvasRenderingContext2d = self.map_bg.get_context("2d").unwrap().unwrap().unchecked_into(); let p: Vec<V3> = (0..N).map(|i| t.frame(i as f64 / N as f64 * t.length).p).collect();
        let (a, b) = p.iter().fold((V3::all(1e9), V3::all(-1e9)), |a, p| (a.0.min(*p), a.1.max(*p))); let k = (W - 44.) / (b.x - a.x).max(b.z - a.z); self.map_k = [k, W / 2. - (a.x + b.x) / 2. * k, W - 22. - b.z * k]; let q: Vec<(f64, f64)> = p.iter().map(|p| self.at_map(*p)).collect();
        g.set_line_join("round"); let line = |from: i32, to: i32, w: f64, col: &str, cap: &str| { g.set_line_cap(cap); g.set_line_width(w); g.set_stroke_style_str(col); g.begin_path(); for j in from..=to { let q = q[j.rem_euclid(N as i32) as usize]; g.line_to(q.0, q.1); } g.stroke(); };
        line(0, N as i32, 13., "rgba(4,9,12,.55)", "round"); let mut runs: Vec<i32> = (0..N as i32).step_by(3).collect(); runs.sort_by(|a, b| p[*a as usize].y.total_cmp(&p[*b as usize].y));
        for i in runs { let s = (i as f64 + 1.5) / N as f64 * t.length; if t.in_gap(s) { continue; } line(i - 1, i + 4, 9.5, "rgba(4,9,12,.85)", "butt"); line(i, i + 3, 5., if t.charge.iter().any(|c| s >= c[0] && s <= c[1]) { "#6df0b0" } else { "rgba(244,241,232,.95)" }, "round"); }
        let f = t.frame(t.start); let (a, b) = (self.at_map(f.p - f.r * 1.), self.at_map(f.p + f.r * 1.)); let l = (b.0 - a.0).hypot(b.1 - a.1); let (dx, dy, o) = ((b.0 - a.0) / l * 12., (b.1 - a.1) / l * 12., self.at_map(f.p)); g.set_line_cap("butt"); g.set_line_width(6.); g.set_stroke_style_str("#ff9b3f"); g.begin_path(); g.move_to(o.0 - dx, o.1 - dy); g.line_to(o.0 + dx, o.1 + dy); g.stroke();
    }
    fn draw_map(&mut self, race: &Race) {
        let n = now(); if n - self.map_t < 32. { return; } self.map_t = n; let g = &self.map; g.clear_rect(0., 0., 380., 380.); let _ = g.draw_image_with_html_canvas_element(&self.map_bg, 0., 0.); let me = race.me();
        for i in race.order.iter().rev() { let c = &race.craft[*i]; if *i == race.player { continue; } let q = self.at_map(c.pos); for (r, col) in [(9.5, "#081016"), (7., if c.place < me.place { "#ff9b3f" } else { "#8fd6ef" })] { g.set_fill_style_str(col); g.begin_path(); let _ = g.arc(q.0, q.1, r, 0., 7.); g.fill(); } }
        let q = self.at_map(me.pos); g.save(); let _ = g.translate(q.0, q.1); let _ = g.rotate(me.fwd.z.atan2(me.fwd.x)); g.set_fill_style_str("#fff"); g.set_stroke_style_str("#081016"); g.set_line_width(4.); g.begin_path(); for (x, y) in [(15., 0.), (-10., 9.), (-5., 0.), (-10., -9.)] { g.line_to(x, y); } g.close_path(); g.stroke(); g.fill(); g.restore();
    }
    pub fn say(&self, big: &str, small: &str, col: &str) { for (e, t, c) in [(&self.m, big, col), (&self.s, small, if big.is_empty() { col } else { "" })] { let l = e.el.class_list(); let _ = l.remove_1("go"); e.el.set_text_content(Some(t)); let _ = e.el.style().set_property("color", c); if !t.is_empty() { let _ = e.el.offset_width(); let _ = l.add_1("go"); } } }
    pub fn section(&mut self, n: &str) { self.sec.txt(n); self.sec.cls("on", true); self.until[0] = now() + 1900.; }
    pub fn tip(&mut self, html: &str) { if self.tip_h == html { return; } self.tip_r = None; self.tip_h = html.into(); if !html.is_empty() { self.tip.el.set_inner_html(html); } self.tip.cls("on", !html.is_empty()); }
    pub fn delta(&mut self, d: Option<f64>) { let Some(d) = d else { return self.d.cls("on", false) }; self.d.txt(&format!("{}{:.2}", if d > 0. { "+" } else { "−" }, d.abs())); self.d.cls("dn", d > 0.); self.d.cls("up", d <= 0.); self.d.cls("on", true); self.until[1] = now() + 2600.; }
    /// how high (metres), once there is something to tell: above the bridges, or under water
    pub fn height(&self, y: f64) { let on = y > 260. || y < -4.; self.alt.cls("on", on); if !on { return; } self.alt_l.txt(if y < 0. { "Depth" } else { "Altitude" }); self.alt_n.txt(&if y < 0. { format!("{} m", round(-y)) } else if y < 9950. { format!("{:.2} km", round(y / 10.) / 100.) } else { format!("{:.1} km", y / 1000.) }); }
    pub fn hud(&mut self, race: &Race, cam: &Cam, best: Option<f64>, dt: f64, solo: bool) {
        let p = race.me(); let n = now(); let mut b = String::new(); macro_rules! f { ($($a:tt)*) => {{ b.clear(); let _ = write!(b, $($a)*); b.as_str() }} } if n > self.until[0] { self.sec.cls("on", false); } if n > self.until[1] { self.d.cls("on", false); }
        self.id("hud").cls("solo", solo); self.pos.txt(if solo { "" } else { f!("{}", p.place) }); self.of.txt(if solo { "" } else { f!("/{}", race.craft.len()) }); self.lap.txt(f!("Lap {} of {}", p.lap.min(race.laps).max(1), race.laps));
        // the two craft nearest in the order: one on either side, or for the first and the last both from the same
        self.near.cls("on", !solo && race.time > 1.); if !solo { let i = p.place as i32 - 1; let l = race.order.len() as i32; let gap = |a: &Craft, b: &Craft| { let g = (a.prog - b.prog) / b.speed.max(60.); if g > 60. { None } else { Some(g) } };
            for (k, j) in (if i == 0 { [1, 2] } else if i == l - 1 { [i - 2, i - 1] } else { [i - 1, i + 1] }).into_iter().enumerate() { let o = (j >= 0 && j < l).then(|| &race.craft[race.order[j as usize]]); self.nr[k * 2].txt(o.map_or("", |o| o.name)); let g = o.filter(|_| race.time >= 1.).and_then(|o| if j > i { gap(p, o) } else { gap(o, p) }); self.nr[k * 2 + 1].txt(match g { /* behind the clock is plus, as in the results: a craft ahead has less on it than you */ Some(g) => f!("{}{:.2}", if g.abs() < 0.005 { "" } else if (j > i) == (g > 0.) { "+" } else { "−" }, g.abs()), None => "" }); } }
        let t = if p.finished { *p.laps.last().unwrap_or(&0.) } else { race.time - p.lap_start }; self.t.set(&if race.time < 0. { "0:00.000".into() } else { fmt(if p.lap > 0 || p.finished { t } else { race.time }) }); self.best.txt(&fmt(best.unwrap_or(f64::INFINITY))); self.last.txt(&fmt(p.laps.last().copied().unwrap_or(f64::INFINITY)));
        self.n.set(f!("{}", if p.dead > 0. { 0. } else { round(p.speed * KMH) }));
        // what a blow has just taken stays red for a moment, then drains
        let k = (p.hull / p.spec.hull).max(0.); if k < self.trail_f - 0.004 { self.trail_t = 0.22; } self.trail_f = k; self.trail_t = (self.trail_t - dt).max(0.); if k < self.trail { if self.trail_t <= 0. { self.trail -= (self.trail - k).min(dt * (0.25 + 5. * (self.trail - k))); } } else { self.trail = k; }
        self.fl.sty("transform", f!("scaleX({k:.3})")); self.bk.sty("transform", f!("scaleX({:.3})", self.trail)); self.hull.cls("mid", k < 0.5 && k >= 0.25); self.hull.cls("low", k < 0.25); self.hull.cls("chg", p.charging > 0.4 || p.draft > 0.5 && k < 0.995); self.hl.txt(f!("Hull {}", p.hull.ceil())); let s = ((p.hull - 2.) / 11.).floor().max(0.); self.sg.txt(match s as i32 { 0 => "No surge", 1 => "1 surge left", s => f!("{s} surges left") });
        if self.hull_of != p.spec.hull { self.hull_of = p.spec.hull; for u in E::all(&self.hull.el, "u") { u.el.remove(); } let mut x = 13.; while x < p.spec.hull { let q = x / p.spec.hull * 100.; let _ = self.hull.el.insert_adjacent_html("beforeend", f!("{}{q}%\"></u>", if x == 13. { "<u class=\"r\" style=\"--r:" } else { "<u style=\"left:" })); x += 11.; } }
        self.boost(p, dt); let link = (p.pad_t > 0.55 || p.kick > 0.5) && p.surge_t <= 0. && p.hull > 9.; let ch = p.charge; self.slip.cls("on", ch > 0.02 || link); self.slip_f.sty("transform", f!("scaleX({:.3})", if ch > 0.02 { ch } else if link { ((p.pad_t - 0.55) / 0.45).max((p.kick - 0.5) / 0.5) } else { 0. })); self.slip.cls("t1", ch >= 0.5 || link && ch < 0.02); self.slip.cls("t2", ch >= 1.); self.slip_t.txt(if ch > 0.02 { if ch >= 1. { "Release" } else { "" } } else if link { "Surge now" } else { "" });
        self.warn.cls("on", p.wrong > 0.8); self.draw_map(race); self.tag(race, cam, solo, n); self.behind(race, solo);
    }
    /// speed, energy and attack read-outs that answer to what the craft just drove over
    fn boost(&mut self, p: &Craft, dt: f64) {
        let (pad, su, chg) = (p.pad_t > 0.2, p.surge_t > 0., p.charging > 0.4 && p.dead <= 0.); self.spd.cls("pad", pad); self.spd.cls("sur", su && !pad); self.bo.txt(if pad { "Boost" } else { "Surge" });
        if chg && !self.was_chg { self.gain0 = p.hull; self.gain.txt(""); } if !chg && p.hull < p.spec.hull - 1. && *self.gain.t.borrow() == "Full" { self.gain_t = 0.; } self.was_chg = chg; if chg { let g = round(p.hull - self.gain0); if p.hull >= p.spec.hull { self.gain.txt("Full"); } else if g > 0. { self.gain.txt(&format!("+{g}")); } self.gain_t = 0.9; } else { self.gain_t -= dt; } let any = !self.gain.t.borrow().is_empty(); self.gain.cls("on", self.gain_t > 0. && any); if !chg && self.gain_t <= 0. { self.gain.txt(""); }
        let col = if chg { "#23f08c" } else if pad { "#ff2380" } else if su { "#7fc4ff" } else { "" }; let g = self.id("glow"); if !col.is_empty() { g.sty("color", col); } let w = if p.dead > 0. { 0. } else if chg { 0.62 + 0.2 * (now() * 0.012).sin() } else if pad { (p.pad_t * 1.1).min(1.) } else if su { 0.4 } else { 0. };
        let v = self.glow + (w - self.glow) * damp(if w > self.glow { 22. } else { 5. }, dt); g.sty("opacity", &format!("{v:.2}")); g.sty("display", if v < 0.01 { "none" } else { "block" }); self.glow = v; let cd = if p.cool0 > 0. { p.shunt_cool.max(0.) / p.cool0 } else { 0. }; self.atk_f.sty("transform", &format!("scaleX({:.2})", 1. - cd)); self.atk.cls("rdy", cd <= 0.);
        self.kos.txt(&match p.kos { 0 => String::new(), 1 => "1 knock-out".into(), k => format!("{k} knock-outs") }); self.side_t = (self.side_t - dt).max(0.); self.id("side").sty("opacity", &format!("{:.2}", (self.side_t * 4.).min(1.)));
    }
    fn glow_off(&self) { self.id("glow").sty("display", "none"); self.id("side").sty("opacity", "0.00"); }
    /// nothing to shout about: menus, results
    pub fn calm(&mut self) { self.glow = 0.; self.glow_off(); }
    /// someone on that side is about to ram
    pub fn danger(&mut self, side: f64) { self.side_t = 0.55; self.side[0].sty("opacity", if side < 0. { "1" } else { "0" }); self.side[1].sty("opacity", if side > 0. { "1" } else { "0" }); }
    /// hull taken off a rival: shown on its label
    pub fn dealt(&mut self, craft: usize, n: f64) { if self.dmg.len() <= craft { self.dmg.resize(craft + 1, (-1e4, 0.)); } self.dmg[craft] = (now(), n); }
    pub fn fresh(&mut self) { self.dmg.clear(); self.trail = 1.; self.trail_f = 1.; self.chk_x = 0.; self.gain_t = 0.; self.gain.txt(""); }
    /// how many are lit
    pub fn lights(&self, t: f64) -> Option<i32> { let on = t < 1.1; self.li.cls("on", on); if !on { return None; } let n = if t >= 0. { 5 } else { (((t + 3.0) / 0.6).floor() as i32 + 1).clamp(0, 5) }; self.li.cls("g", t >= 0.); for (i, e) in self.lis.iter().enumerate() { e.cls("r", t < 0. && (i as i32) < n); } Some(n) }
    /// who is about to come past, and on which side: a marker on the bottom edge that slides across with them and reddens as they close
    fn behind(&mut self, race: &Race, solo: bool) {
        let p = race.me(); let mut d = 60.; let mut c = None; if !solo && race.time > 2.5 && p.dead <= 0. && !p.finished { for o in &race.craft { if o.id == p.id || o.dead > 0. { continue; } let q = -race.track.delta(o.s, p.s); if q > 6. && q < d && (q < 26. || o.speed > p.speed - 1.) { d = q; c = Some(o); } } }
        if let Some(c) = c { let u = race.track.across(c.u, p.u, p.s); self.chk_x += (clamp(u / (5. + d * 0.30), -1., 1.) - self.chk_x) * 0.22; self.chk_n.txt(c.name); self.chk_d.txt(&format!("{} m", round(d))); self.chk.sty("transform", &format!("translateX(-50%) translateX({:.2}vw)", self.chk_x * 26.)); self.chk.cls("hot", d < 20.); } self.chk.cls("on", c.is_some());
    }
    /// names over the craft ahead, and how much hull they have left
    fn tag(&mut self, race: &Race, cam: &Cam, solo: bool, n: f64) {
        let p = race.me(); let (w, h) = window_size(); let dmg = &self.dmg; let hot = |c: &Craft, ms: f64| dmg.get(c.id).is_some_and(|d| n - d.0 < ms); let mut l: Vec<(&Craft, f64)> = vec![];
        if !(solo || self.no_tags || race.time < 2.5 || p.dead > 0.) { l.extend(race.craft.iter().filter(|c| c.id != p.id && c.dead <= 0.).map(|c| (c, race.track.delta(c.s, p.s))).filter(|(c, d)| *d > -5. && *d < 170. || hot(c, 1500.) && d.abs() < 170.)); l.sort_by(|a, b| a.1.total_cmp(&b.1)); let mut k = 0; l.retain(|q| q.1 <= 9. || { k += 1; k <= 2 }); l.truncate(6); }
        if self.tip_h.is_empty() { self.tip_r = None; } else if self.tip_r.is_none_or(|r| r.0 != w) { let r = self.tip.el.get_bounding_client_rect(); self.tip_r = Some((w, [r.left(), r.right(), r.top(), r.bottom(), r.width(), r.height()])); }
        if self.keep.0 != w { let r = |e: &E| { let r = e.el.get_bounding_client_rect(); [r.left(), r.top(), r.right(), r.bottom()] }; let l = [r(&self.near), r(&self.q("hud", "canvas")), r(&self.spd)]; if l[2][2] > l[2][0] { let rem = web_sys::window().unwrap().get_computed_style(&doc().document_element().unwrap()).ok().flatten().and_then(|s| s.get_property_value("font-size").ok()).and_then(|s| s.trim_end_matches("px").parse().ok()).unwrap_or(10.); self.keep = (w, rem, l.into_iter().filter(|q| q[2] > q[0]).collect()); } }
        let rem = self.keep.1; let (tw, th) = (5.2 * rem, 3.7 * rem); let keep = &self.keep.2;
        let vp = cam.vp(); let mut used: Vec<(f64, f64)> = vec![]; for (i, t) in self.tags.iter().enumerate() {
            let at = l.get(i).and_then(|(c, d)| { let v = (c.pos + c.up * 1.5).at(&vp); let (x, y) = ((v.x * 0.5 + 0.5) * w, (0.5 - v.y * 0.5) * h); let under = self.tip_r.is_some_and(|(_, [l, r, t, b, tw, th])| y > t - 6. && y - th * 1.25 < b && (x - (l + r) * 0.5).abs() < tw * 0.5 + th * 2.); if v.z > 1. || y < h * 0.12 || under || used.iter().any(|q| (q.0 - x).abs() < tw * 1.6 && (q.1 - y).abs() < th) || keep.iter().any(|q| x + tw * 0.8 > q[0] && x - tw * 0.8 < q[2] && y > q[1] && y - th < q[3]) { None } else { Some((*c, *d, x, y)) } });
            let Some((c, d, x, y)) = at else { t.e.sty("opacity", "0"); continue }; used.push((x, y)); let k = (c.hull / c.spec.hull).max(0.); let lit = hot(c, 1500.); t.bar.cls("on", !c.out && (d < 45. || lit)); t.fill.sty("transform", &format!("scaleX({k:.2})")); t.bar.cls("mid", k < 0.55 && k >= 0.28); t.bar.cls("low", k < 0.28); if lit { t.dmg.txt(&format!("−{}", round(dmg[c.id].1))); } t.dmg.cls("go", lit); t.e.cls("hit", hot(c, 260.));
            t.no.txt(&c.place.to_string()); t.name.txt(c.name); t.e.sty("opacity", &format!("{:.2}", if lit { 1. } else { (1. - (d - 90.).max(0.) / 80.) * 0.92 })); t.e.sty("transform", &format!("translate({x:.1}px,{y:.1}px) translate(-50%,-100%)"));
        }
    }
    /// how much of the window the garage's text leaves for the craft, as shares: left, right, top, bottom
    pub fn room(&self) -> [f64; 4] { let (w, h) = window_size(); let r = |q: &str| self.q("garage", q).el.get_bounding_client_rect(); let (a, p, o) = (r(".stats em:last-child"), r(".pil"), r(".opts")); if h > w { [0., 1., a.bottom() / h, (if p.top() > a.bottom() { p.top() } else { o.top() }) / h] } else { [a.right() / w, p.left() / w, 0.02, o.top() / h] } }
    pub fn root(&self) -> &Element { &self.root }
}
