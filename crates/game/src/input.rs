//! Keyboard, gamepad and touch, folded into one analogue state.
use crate::js::*;
use crate::ui::{doc, listen};
use m3::clamp;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use web_sys::Element;

/// what a key or a button stands for: one bit each
pub mod a {
    pub const LEFT: u32 = 1; pub const RIGHT: u32 = 2; pub const THRUST: u32 = 4; pub const BRAKE: u32 = 8; pub const AB_L: u32 = 16; pub const AB_R: u32 = 32; pub const SURGE: u32 = 64; pub const RAM_L: u32 = 128; pub const RAM_R: u32 = 256; pub const ATTACK: u32 = 512; pub const SPIN: u32 = 1024; pub const VIEW: u32 = 2048; pub const BACK: u32 = 4096; pub const PAUSE: u32 = 8192;
    // in menus
    pub const UP: u32 = 1 << 16; pub const DN: u32 = 1 << 17; pub const LF: u32 = 1 << 18; pub const RT: u32 = 1 << 19; pub const OK: u32 = 1 << 20; pub const ESC: u32 = 1 << 21;
    pub const ANY: u32 = 1 << 31;
}
use a::*;
const KEYS: [(&str, u32); 26] = [("ArrowLeft", LEFT | LF), ("KeyA", LEFT | LF), ("ArrowRight", RIGHT | RT), ("KeyD", RIGHT | RT), ("ArrowUp", THRUST | UP), ("KeyW", THRUST | UP), ("ArrowDown", BRAKE | DN), ("KeyS", BRAKE | DN), ("KeyQ", AB_L), ("KeyE", AB_R), ("Space", SURGE | OK), ("ShiftLeft", SURGE), ("ShiftRight", SURGE), ("KeyZ", RAM_L), ("KeyC", RAM_R), ("KeyF", ATTACK), ("Enter", ATTACK | OK), ("NumpadEnter", OK), ("KeyX", SPIN), ("KeyV", VIEW), ("KeyB", BACK), ("Escape", PAUSE | ESC), ("KeyP", PAUSE), ("Backspace", ESC), ("KeyR", 0), ("Tab", 0)];
/// on a standard pad, and only when pressed anew: view, menu, the four ways of the cross, and what the face buttons do
const PAD: [(usize, u32); 12] = [(0, OK), (1, ATTACK | ESC), (2, SURGE), (3, SPIN), (8, VIEW), (9, PAUSE), (10, RAM_L), (11, RAM_R), (12, UP), (13, DN), (14, LF), (15, RT)];

/// how the craft is to be flown right now
#[derive(Clone, Copy, Default, Debug)]
pub struct Ctl { pub steer: f64, pub thrust: f64, pub brake: f64, pub ab_l: f64, pub ab_r: f64, pub pitch: f64, /** the throttle as the keys have it, before touch opens it by itself */ pub key_thrust: f64, /** look behind */ pub back: bool, /** a direction tapped twice: rams, if someone is there to be rammed (quick corrections look just the same) */ pub tap: f64, /** pressed since the last picture */ pub hit: u32 }
impl Ctl { pub fn has(&self, m: u32) -> bool { self.hit & m != 0 } }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Last { Keys, Pad }
/// what was pressed on the glass
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tap { Left, Right, Surge, Attack, Pause, Any }
#[derive(Default)]
pub struct Touch { /** this is a machine one plays with one's fingers */ pub on: bool, pub steer: f64, pub brake: f64, pub ab_l: f64, pub ab_r: f64, /** holding the throttle open on the grid */ pub rev: bool, pub taps: Vec<Tap> }
struct State { held: u32, hit: u32, last: Last, /** what the page last heard of that */ told: Last, /** the race wants the keys: the page must not scroll */ capture: bool, touch: Touch, pad_seen: bool, resized: bool, hidden: bool }
pub struct Input { s: Rc<RefCell<State>>, was: [f64; 17], tap: Option<(f64, f64)>, tap2: Option<(Tap, f64)>, dev: JsValue, wait: u32 }

fn put(e: &Element, k: &str, v: &str) { let _ = e.unchecked_ref::<web_sys::HtmlElement>().style().set_property(k, v); }
impl Input {
    pub fn new() -> Input {
        let s = Rc::new(RefCell::new(State { held: 0, hit: 0, last: Last::Keys, told: Last::Keys, capture: false, touch: Touch::default(), pad_seen: false, resized: true, hidden: false })); let win: JsValue = web_sys::window().unwrap().into(); let code = |e: &web_sys::Event| { let c = get(e, "code").as_string()?; KEYS.iter().position(|k| k.0 == c) };
        let q = s.clone(); listen(&win, "keydown", move |e| { let mut q = q.borrow_mut(); let i = code(&e); let ours = i.is_some_and(|i| KEYS[i].1 != 0); if q.capture && ours && !get(&e, "ctrlKey").is_truthy() && !get(&e, "metaKey").is_truthy() || i.is_some_and(|i| KEYS[i].0 == "Tab" || KEYS[i].0 == "Space") { e.prevent_default(); } if get(&e, "repeat").is_truthy() { return; } q.last = Last::Keys; q.hit |= ANY; if let Some(i) = i { q.held |= 1 << i; q.hit |= KEYS[i].1; } });
        let q = s.clone(); listen(&win, "keyup", move |e| if let Some(i) = code(&e) { q.borrow_mut().held &= !(1 << i); });
        let q = s.clone(); listen(&win, "blur", move |_| q.borrow_mut().held = 0); let q = s.clone(); listen(&win, "resize", move |_| q.borrow_mut().resized = true); let q = s.clone(); listen(&win, "gamepadconnected", move |_| q.borrow_mut().pad_seen = true);
        let q = s.clone(); listen(&doc(), "visibilitychange", move |_| if get(&doc(), "hidden").is_truthy() { q.borrow_mut().hidden = true; });
        let i = Input { s, was: [0.; 17], tap: None, tap2: None, dev: JsValue::UNDEFINED, wait: 0 }; i.fingers(&win); i
    }
    /// the pad for steering and the buttons on the glass; they appear with the first touch
    fn fingers(&self, win: &JsValue) {
        let t = doc().get_element_by_id("touch").unwrap(); let find = |q: &str| t.query_selector(q).unwrap().unwrap(); let class = |n: &str, on: bool| { let _ = doc().body().unwrap().class_list().toggle_with_force(n, on); };
        if web_sys::window().unwrap().match_media("(pointer:coarse)").ok().flatten().is_some_and(|m| m.matches()) { class("touch", true); }
        let q = self.s.clone(); listen(win, "pointerdown", move |e| { let mut q = q.borrow_mut(); q.touch.taps.push(Tap::Any); if get(&e, "pointerType").as_string().as_deref() == Some("touch") && !q.touch.on { q.touch.on = true; class("touch", true); } });
        let st = find(".st"); let knob = find(".st i"); let grab = |e: &web_sys::Event| { if let Some(t) = e.current_target() { call1(&t, "setPointerCapture", &get(e, "pointerId")); } };
        let mv = { let (q, st, k) = (self.s.clone(), st.clone(), knob.clone()); move |e: &web_sys::Event| { let b = st.get_bounding_client_rect(); let x = clamp(((num(e, "clientX") - b.left()) / b.width() - 0.5) * 2.5, -1., 1.); let y = clamp(((num(e, "clientY") - b.top()) / b.height() - 0.72) * 4., 0., 1.); { let mut q = q.borrow_mut(); q.touch.steer = x.signum() * x.abs().powf(1.3); q.touch.brake = y; } let _ = st.class_list().toggle_with_force("dn", y > 0.2); put(&k, "left", &format!("{:.1}%", 37. + x * 35.)); put(&k, "top", &format!("{:.1}%", 8. + y * 22.)); } };
        let m = mv.clone(); listen(&st, "pointerdown", move |e| { grab(&e); m(&e); }); let s2 = st.clone(); listen(&st, "pointermove", move |e| if call1(&s2, "hasPointerCapture", &get(&e, "pointerId")).is_truthy() { mv(&e); });
        for n in ["pointerup", "pointercancel"] { let (q, st2, k) = (self.s.clone(), st.clone(), knob.clone()); listen(&st, n, move |_| { let mut q = q.borrow_mut(); q.touch.steer = 0.; q.touch.brake = 0.; let _ = st2.class_list().remove_1("dn"); put(&k, "left", "37%"); put(&k, "top", "8%"); }); }
        for (sel, t, f) in [(".al", Tap::Left, (|t, on| t.ab_l = on as u8 as f64) as fn(&mut Touch, bool)), (".ar", Tap::Right, |t, on| t.ab_r = on as u8 as f64), (".su", Tap::Surge, |t, on| t.rev = on), (".at", Tap::Attack, |_, _| {}), (".pa", Tap::Pause, |_, _| {})] {
            let e = find(sel); let (q, e1) = (self.s.clone(), e.clone()); listen(&e, "pointerdown", move |x| { grab(&x); let _ = e1.class_list().add_1("dn"); let mut q = q.borrow_mut(); q.touch.taps.push(t); f(&mut q.touch, true); }); for n in ["pointerup", "pointercancel"] { let (q, e1) = (self.s.clone(), e.clone()); listen(&e, n, move |_| { let _ = e1.class_list().remove_1("dn"); f(&mut q.borrow_mut().touch, false); }); }
        }
    }
    pub fn capture(&self, on: bool) { self.s.borrow_mut().capture = on; }
    pub fn touching(&self) -> bool { self.s.borrow().touch.on }
    pub fn revving(&self) -> bool { self.s.borrow().touch.rev }
    pub fn last(&self) -> Last { self.s.borrow().last }
    /// let go of everything: what was held before the pause is no longer meant
    pub fn drop_keys(&self) { self.s.borrow_mut().held = 0; }
    /// has the window changed its size since last asked?
    pub fn resized(&self) -> bool { std::mem::take(&mut self.s.borrow_mut().resized) }
    /// has the page been out of sight since last asked?
    pub fn hidden(&self) -> bool { std::mem::take(&mut self.s.borrow_mut().hidden) }
    pub fn taps(&self) -> Vec<Tap> { std::mem::take(&mut self.s.borrow_mut().touch.taps) }
    /// tapped twice in quick succession?
    pub fn twice(&mut self, t: Tap) -> bool { let n = now(); if self.tap2.is_some_and(|q| q.0 == t && n - q.1 < 280.) { self.tap2 = None; true } else { self.tap2 = Some((t, n)); false } }
    pub fn poll(&mut self) -> Ctl {
        let mut q = self.s.borrow_mut(); let held = (0..KEYS.len()).filter(|i| q.held >> i & 1 > 0).fold(0, |a, i| a | KEYS[i].1); let d = |m: u32| if held & m != 0 { 1. } else { 0. }; let mut o = Ctl { steer: d(RIGHT) - d(LEFT), thrust: d(THRUST), brake: d(BRAKE), ab_l: d(AB_L), ab_r: d(AB_R), pitch: d(BRAKE), back: held & BACK != 0, hit: std::mem::take(&mut q.hit), ..Default::default() };
        // a pad only shows itself once a button on it is pressed; until then, look now and then
        self.wait += 1; if q.pad_seen || self.wait % 40 == 0 { let nav = web_sys::window().unwrap().navigator(); let l = if get(&nav, "getGamepads").is_function() { call0(&nav, "getGamepads") } else { JsValue::UNDEFINED }; let g = if l.is_object() { js_sys::Array::from(&l).iter().find(|g| g.is_object() && get(g, "connected").is_truthy() && num(&get(g, "buttons"), "length") > 7.) } else { None }; q.pad_seen = g.is_some();
            if let Some(g) = g {
                let l = js_sys::Array::from(&get(&g, "buttons")); let b: [f64; 17] = std::array::from_fn(|i| num(&l.get(i as u32), "value")); let ax = js_sys::Array::from(&get(&g, "axes")); let dz = |i: u32| { let x = ax.get(i).as_f64().unwrap_or(0.); let a = x.abs(); if a < 0.12 { 0. } else { x.signum() * ((a - 0.12) / 0.88).powf(1.35) } }; let (mut x, y) = (dz(0), dz(1)); if x == 0. { x = b[15] - b[14]; }
                if x.abs() > 0.1 || b.iter().any(|v| *v > 0.5) { q.last = Last::Pad; } if x != 0. { o.steer = x; } o.thrust = o.thrust.max(b[0]).max(b[7]); o.brake = o.brake.max(b[6]); o.ab_l = o.ab_l.max(b[4]); o.ab_r = o.ab_r.max(b[5]); if y != 0. { o.pitch = y; }
                for (i, m) in PAD { if b[i] > 0.5 && self.was[i] <= 0.5 { o.hit |= m; } } self.was = b; self.dev = g;
            }
        }
        if q.told != q.last { q.told = q.last; let _ = doc().body().unwrap().class_list().toggle_with_force("pad", q.last == Last::Pad); }
        let t = &q.touch; o.key_thrust = o.thrust; if t.on { if o.steer == 0. { o.steer = t.steer; } o.thrust = if t.brake > 0.3 { 0. } else { 1. }; if o.pitch == 0. { o.pitch = t.brake; } o.ab_l = o.ab_l.max(t.ab_l); o.ab_r = o.ab_r.max(t.ab_r); o.brake = o.brake.max(t.brake); }
        let n = now(); for (m, d) in [(LEFT, -1.), (RIGHT, 1.)] { if o.hit & m != 0 { if self.tap.is_some_and(|q| q.0 == d && n - q.1 < 210.) { o.tap = d; self.tap = None; } else { self.tap = Some((d, n)); } } } o
    }
    /// strong and weak motor 0..1, for so many milliseconds; on a phone the glass hums instead
    pub fn rumble(&self, s: f64, w: f64, ms: f64) {
        let q = self.s.borrow(); if q.last == Last::Pad && !q.touch.on { let v = get(&self.dev, "vibrationActuator"); if v.is_object() && get(&v, "playEffect").is_function() { let p = js_sys::Reflect::apply(get(&v, "playEffect").unchecked_ref::<js_sys::Function>(), &v, &ja!["dual-rumble", jo! { "duration": ms, "strongMagnitude": s, "weakMagnitude": w }]); if let Ok(p) = p { if get(&p, "catch").is_function() { let f = Closure::<dyn FnMut()>::new(|| {}); call1(&p, "catch", f.as_ref()); f.forget(); } } } }
        else if q.touch.on && s > 0.45 { let n = web_sys::window().unwrap().navigator(); if get(&n, "vibrate").is_function() { let _ = js_sys::Reflect::apply(get(&n, "vibrate").unchecked_ref::<js_sys::Function>(), &n, &ja![(ms * 0.12 * s).max(8.)]); } }
    }
}
