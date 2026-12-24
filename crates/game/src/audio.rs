//! Sound. Effects come from a bank built by tools/make_sfx.py, the score is two loops that run together (tools/make_music.py), the pilots speak for themselves.
use crate::js::*;
use crate::load::Loader;
use m3::*;
use sim::{Craft, Ev, PILOTS, Race, Track, Vis};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{future_to_promise, spawn_local};

// how the parts stand to one another: the score and the drive carry the race, the blows stand well clear of both
const MUS: f64 = 0.74;
const SFX: f64 = 1.;
const BED: f64 = 0.40;
const HIT: f64 = 1.4;
const SIGNAL: f64 = 1.25;
const VOICE: f64 = 0.85;

/// a piece of music: the parts that run together, from where to where they repeat, how loud they are
struct Score { parts: &'static [&'static str], from: f64, to: f64, lift: f64, /** how fast it comes in */ rise: f64 }
static TITLE: Score = Score { parts: &["title"], from: 2.7586206896551726, to: 91.0344827586207, lift: 1., rise: 0.7 };
static RACE: Score = Score { parts: &["race-beat", "race-tune"], from: 13.793103448275863, to: 124.13793103448276, lift: 1.25, rise: 0.02 };
static RIFT: Score = Score { parts: &["rift-beat", "rift-tune"], from: 15., to: 135., lift: 1.25, rise: 0.02 };

#[wasm_bindgen]
extern "C" {
    /// a context, whether it plays or writes to memory
    #[wasm_bindgen(js_name = BaseAudioContext)]
    #[derive(Clone)]
    type Ctx;
    #[wasm_bindgen(method, getter, js_name = currentTime)]
    fn time(this: &Ctx) -> f64;
    #[wasm_bindgen(method, getter, js_name = sampleRate)]
    fn rate(this: &Ctx) -> f64;
    #[wasm_bindgen(js_name = AudioNode)]
    #[derive(Clone)]
    type Node;
    #[wasm_bindgen(method)]
    fn connect(this: &Node, to: &Node);
    #[wasm_bindgen(method, catch, js_name = start)]
    fn start(this: &Node, at: f64, from: f64) -> Result<(), JsValue>;
    #[wasm_bindgen(method, catch, js_name = start)]
    fn start_for(this: &Node, at: f64, from: f64, long: f64) -> Result<(), JsValue>;
    #[wasm_bindgen(method, catch, js_name = start)]
    fn start_at(this: &Node, at: f64) -> Result<(), JsValue>;
    #[wasm_bindgen(method, catch)]
    fn stop(this: &Node, at: f64) -> Result<(), JsValue>;
    #[wasm_bindgen(js_name = AudioParam)]
    #[derive(Clone)]
    type Param;
    #[wasm_bindgen(method, setter, js_name = value)]
    fn put_now(this: &Param, v: f64);
    #[wasm_bindgen(method, catch, js_name = setValueAtTime)]
    fn put(this: &Param, v: f64, at: f64) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(method, catch, js_name = setTargetAtTime)]
    fn aim(this: &Param, v: f64, at: f64, tau: f64) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(method, catch, js_name = cancelScheduledValues)]
    fn cancel(this: &Param, from: f64) -> Result<JsValue, JsValue>;
}
/// a node and the one number of it that is turned: how loud, how high, how far to the side
#[derive(Clone)]
struct Knob { n: Node, v: Param }
impl Param {
    /// a number that is none would throw, and take the whole game with it: silence instead
    fn set_value(&self, v: f64) { self.put_now(if v.is_finite() { v } else { 0. }) }
    fn to(&self, v: f64, at: f64, tau: f64) { let _ = self.aim(v, at, tau); }
}
impl Node { fn param(&self, k: &str) -> Param { get(self, k).unchecked_into() } }
impl Ctx {
    fn make(&self, k: &str) -> Node { call0(self, k).unchecked_into() }
    fn gain(&self, v: f64, to: Option<&Node>) -> Knob { let n = self.make("createGain"); let g = n.param("gain"); g.set_value(v); if let Some(d) = to { n.connect(d); } Knob { n, v: g } }
    fn filter(&self, kind: &str, f: f64, to: &Node, q: f64) -> Knob { let n = self.make("createBiquadFilter"); set(&n, "type", &kind.into()); let v = n.param("frequency"); v.set_value(f); n.param("Q").set_value(q); n.connect(to); Knob { n, v } }
    fn pan(&self, to: &Node) -> Knob { if get(self, "createStereoPanner").is_function() { let n = self.make("createStereoPanner"); n.connect(to); Knob { v: n.param("pan"), n } } else { Knob { n: self.gain(1., Some(to)).n, v: self.gain(0., None).v } } }
    fn source(&self, b: &JsValue) -> Node { let s = self.make("createBufferSource"); set(&s, "buffer", b); s }
}

/// a sound that runs all the time: how fast, how loud
struct Loop { r: Param, g: Param }
/// where in its file a sound begins, and how long it is
type Take = [f64; 2];
type Takes = HashMap<String, Vec<Take>>;
/// one file of many sounds. o: how much later they stand in it here than where it was made
struct Bank { b: JsValue, one: Takes, run: HashMap<String, Take>, o: f64 }
/// the way everything goes to the ear
struct Desk { c: Ctx, mus: Knob, mus_d: Knob, mus_f: Knob, beat: Knob, tune: Knob, sfx: Knob, sig: Knob, world: Knob, ui: Knob, live: Knob, shots: Knob, voc: Knob, helm: Node, wet: Knob }
/// the loops that run all the time, silent until something asks for them
struct Bed { form: Param, lp: Param, low: Loop, mid: Loop, fan: Loop, jet: Loop, roar: Loop, wind: Loop, slide: Loop, scr: Loop, hum: Loop, mist: Loop, under: Loop, sur: Loop, /** the three rivals next to one */ rv: [Rival; 3], sea: Loop, cr_p: Param, cr: Loop, cr2: Loop }
struct Rival { p: Param, f: Param, a: Loop, n: Loop }
/// what is playing: the sources, and how loud each is
struct Cur { k: &'static str, s: Option<Vec<(Node, Param)>> }
#[derive(Clone, Copy)]
enum To { Shots, Sig, Ui }
#[derive(Clone, Copy)]
struct Play { /** seconds from now */ at: f64, rate: f64, pan: f64, to: To, /** which take; None: any but the last one */ i: Option<usize>, /** dulled above this; 0: not */ lp: f64, /** how far the pitch may stray */ jit: f64 }
const P: Play = Play { at: 0., rate: 1., pan: 0., to: To::Shots, i: None, lp: 0., jit: 0.035 };
/// how something is said. at: seconds from now; far: how many metres away, 0 for one's own; force: even if something was said just now; gap: how long ago that has to be
#[derive(Clone, Copy, Debug)]
pub struct Say { pub at: f64, pub pan: f64, pub far: f64, pub force: bool, pub gap: f64 }
impl Default for Say { fn default() -> Say { Say { at: 0., pan: 0., far: 0., force: false, gap: 3.5 } } }
const S: Say = Say { at: 0., pan: 0., far: 0., force: false, gap: 3.5 };
/// a rival within earshot: how far, how far to the side -1..1, how fast it draws away
#[derive(Clone, Copy)]
struct Near { c: usize, d: f64, x: f64, vr: f64 }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scene { Title, Race }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State { Title, Garage, Intro, Race, Results, Other }
/// what there is to hear, picture by picture
pub struct Now<'a> {
    pub state: State, pub race: &'a Race, pub cam: &'a Cam, /** each craft as it is seen, in the order of race.craft */ pub vis: &'a [Vis], pub track: &'a Track,
    /// where along the road something stands over it that one hears go by, in order
    pub hoops: &'a [f64], /** 0..1, how far the player's canopy is closed, if it has one */ pub glass: Option<f64>,
    /// how thick the cloud is that one flies through; a circuit of dust and not of water; how far inside a tunnel
    pub cloud: f64, pub dry: bool, pub inside: f64, pub frozen: bool, /** 1: under water */ pub under: f64, /** 0 in the air, 1 with nothing outside to carry a sound: what is left is what comes through the hull */ pub space: f64,
}

struct Core {
    vm: f64, vs: f64, vv: f64, want: Option<&'static str>, /** files on their way or here, by name */ buf: HashMap<String, js_sys::Promise>, /** what they are decoded to: a phone has less room for sound held in memory */ rate: f64, files: Loader,
    desk: Option<Desk>, bed: Option<Bed>, bank: Option<Bank>, voices: HashMap<String, Bank>, lines: Option<js_sys::Promise>, ready: Option<js_sys::Promise>, cur: Option<Cur>, dry: bool, state: State, picked: usize,
    last: HashMap<&'static str, usize>, when: HashMap<&'static str, f64>, say0: f64, spk: Option<Param>, dip_t: f64, dip_g: f64, ck: f64, ducked: bool,
    near: Vec<Near>, /** how far ahead each was, a picture ago */ da: Vec<Option<f64>>, time: f64, rpm: Option<f64>, wk: f64, cheer: f64, ps: Option<f64>, hi: usize, gl: Option<f64>, pl: Option<usize>, up: f64, up_n: u8,
}
/// A handle: copies of it are the same sound
#[derive(Clone)]
pub struct Audio(Rc<RefCell<Core>>);

fn coin(p: f64) -> bool { rnd() < p }
fn pick(n: usize) -> usize { (rnd() * n as f64) as usize }
fn takes(j: &sim::J) -> Takes { j.fields().iter().map(|(k, v)| (k.clone(), v.arr().iter().map(|t| t.n::<2>()).collect())).collect() }
fn window() -> JsValue { js_sys::global().into() }
/// the first of these that the browser knows
fn class(names: [&str; 2]) -> Option<js_sys::Function> { names.iter().find_map(|n| get(&window(), n).dyn_into().ok()) }
fn new(names: [&str; 2], a: &js_sys::Array) -> Result<JsValue, JsValue> { js_sys::Reflect::construct(&class(names).ok_or("no sound here")?, a) }
/// decoders disagree about how much silence they leave at the front: a click a tenth of a second in tells how much
fn slip(b: &JsValue, at: f64) -> f64 {
    let sr = num(b, "sampleRate"); let d: js_sys::Float32Array = call1(b, "getChannelData", &0.into()).unchecked_into(); let d = d.subarray(0, (0.3 * sr) as u32).to_vec(); let (mut q, mut j) = (0., at * sr);
    for (i, x) in d.iter().enumerate() { let x = x.abs() as f64; if x > q { q = x; j = i as f64; } } if q > 0.1 { j / sr - at } else { 0. }
}

impl Audio {
    /// silent until somebody touches something: before that no browser lets a page make a sound
    pub fn new() -> Audio {
        let coarse = get(&window(), "matchMedia").is_function() && get(&call1(&window(), "matchMedia", &"(pointer: coarse)".into()), "matches").is_truthy();
        let a = Audio(Rc::new(RefCell::new(Core {
            vm: 0.7, vs: 0.8, vv: 0.7, want: None, buf: HashMap::new(), rate: if coarse { 32000. } else { 44100. }, files: Loader::default(), desk: None, bed: None, bank: None, voices: HashMap::new(), lines: None, ready: None, cur: None, dry: false, state: State::Other, picked: 0,
            last: HashMap::new(), when: HashMap::new(), say0: -9., spk: None, dip_t: 0., dip_g: 0., ck: 0., ducked: false, near: vec![], da: vec![], time: 0., rpm: None, wk: 0., cheer: 0., ps: None, hi: 0, gl: None, pl: None, up: 0., up_n: 0,
        })));
        let me = a.clone(); let go = Closure::<dyn FnMut()>::new(move || { let c = me.0.borrow().desk.as_ref().map(|d| d.c.clone()); match c { None => me.init(None), Some(c) => if get(&c, "state") == "suspended" { call0(&c, "resume"); } } });
        for e in ["pointerdown", "keydown", "touchend"] { call3(&window(), "addEventListener", &e.into(), go.as_ref(), &jo! { "passive": true }); } go.forget(); a
    }
    /// which score the race has: the circuit in the dust has its own
    pub fn circuit(&self, dry: bool) { self.0.borrow_mut().dry = dry; }
    /// is there anything to play on yet?
    pub fn on(&self) -> bool { self.0.borrow().desk.is_some() }

    // ---- files. They are decoded ahead of the first key press, so that the first press is already heard
    fn file(&self, k: &str) -> js_sys::Promise {
        if let Some(p) = self.0.borrow().buf.get(k) { return p.clone(); } let (me, name) = (self.clone(), k.to_string()); let (files, rate) = { let c = self.0.borrow(); (c.files.clone(), c.rate) };
        let p = future_to_promise(async move {
            let r = async { let b = files.bytes(&format!("audio/{name}.mp3"), false).await?; let c = new(["OfflineAudioContext", "webkitOfflineAudioContext"], &ja![2, 64, rate])?; wait(call1(&c, "decodeAudioData", &js_sys::Uint8Array::from(&b[..]).buffer())).await }.await;
            Ok(r.unwrap_or_else(|e| { warn(&format!("sound {name}: {}", text(&e))); me.0.borrow_mut().buf.remove(&name); JsValue::NULL }))
        }); self.0.borrow_mut().buf.insert(k.into(), p.clone()); p
    }
    async fn buffer(&self, k: &str) -> Option<JsValue> { let p = self.file(k); wait(p.into()).await.ok().filter(|b| b.is_object()) }
    pub fn load(&self, k: &str) { let _ = self.file(k); }
    /// the same, for those who want to know when it is here
    pub async fn loaded(&self, k: &str) -> bool { self.buffer(k).await.is_some() }
    async fn sprites(&self) {
        let files = self.0.borrow().files.clone(); let (p, x) = (self.file("sfx"), files.json("audio/sfx.json").await); let b = wait(p.into()).await.unwrap_or(JsValue::NULL); if !b.is_object() { return; } let x = match x { Ok(x) => x, Err(e) => return warn(&e) };
        let o = slip(&b, x["mark"].f()); let mut c = self.0.borrow_mut(); c.bank = Some(Bank { b, one: takes(&x["one"]), run: x["loop"].fields().iter().map(|(k, v)| (k.clone(), v.n())).collect(), o }); c.begin();
    }
    async fn voice(&self, id: &str) {
        // the list of who says what where in their file is read once, for all of them
        let l = self.0.borrow().lines.clone(); let l = l.unwrap_or_else(|| { let files = self.0.borrow().files.clone(); let p = future_to_promise(async move { Ok(files.bytes("audio/voices.json", false).await.ok().and_then(|b| String::from_utf8(b).ok()).map_or(JsValue::NULL, |s| s.into())) }); self.0.borrow_mut().lines = Some(p.clone()); p });
        let Some(x) = wait(l.into()).await.ok().and_then(|s| sim::J::parse(&s.as_string()?).ok()) else { return }; let Some(who) = x.opt(id) else { return }; let Some(b) = self.buffer(&format!("voice/{id}")).await else { return };
        let o = slip(&b, x["mark"].f()); self.0.borrow_mut().voices.insert(id.into(), Bank { b, one: takes(who), run: HashMap::new(), o });
    }
    /// that pilot will want to say something
    pub fn cast(&self, who: usize) { let (me, id) = (self.clone(), PILOTS[who].id); spawn_local(async move { me.voice(id).await }); }
    /// the pilot one has just picked says hello, unless one has picked another meanwhile
    pub fn greet(&self, who: usize) { self.0.borrow_mut().picked = who; let me = self.clone(); spawn_local(async move { me.voice(PILOTS[who].id).await; let c = &mut *me.0.borrow_mut(); if c.picked == who && c.state == State::Garage { c.say(who, "hi", 0.8, Say { force: true, at: 0.06, ..S }); } }); }
    /// all that a race needs besides its music
    pub fn warm(&self) { let _ = self.all(); }
    pub async fn warmed(&self) { let p = self.all(); let _ = wait(p.into()).await; }
    fn all(&self) -> js_sys::Promise {
        if let Some(p) = &self.0.borrow().ready { return p.clone(); } let (a, b) = (self.clone(), self.clone()); let one = future_to_promise(async move { a.sprites().await; Ok(JsValue::NULL) }); let two = future_to_promise(async move { b.voice("all").await; Ok(JsValue::NULL) });
        let p = js_sys::Promise::all(&ja![one, two]); self.0.borrow_mut().ready = Some(p.clone()); p
    }

    // ---- the desk
    /// ctx: something to play on; None: the loudspeaker
    pub fn init(&self, ctx: Option<JsValue>) {
        let c = match ctx.map_or_else(|| new(["AudioContext", "webkitAudioContext"], &ja![jo! { "latencyHint": "interactive" }]), Ok) { Ok(c) => c, Err(e) => return warn(&text(&e)) }; let d = { let q = self.0.borrow(); Desk::new(c.unchecked_into(), q.vm, q.vs, q.vv) };
        let (some, want) = { let mut q = self.0.borrow_mut(); q.desk = Some(d); q.begin(); (q.bank.is_some(), q.want) }; if !some { self.warm(); } if let Some(k) = want { self.music(k); }
    }
    /// 0..1 each
    pub fn volume(&self, music: f64, sfx: f64, voice: f64) {
        let c = &mut *self.0.borrow_mut(); c.vm = music; c.vs = sfx; c.vv = voice; let Some(d) = &c.desk else { return }; let t = d.c.time(); for (g, v) in [(&d.mus, music * MUS), (&d.sfx, sfx * SFX), (&d.ui, sfx * SFX), (&d.voc, voice * VOICE)] { g.v.to(v, t, 0.05); }
    }

    // ---- the score
    /// "title" or "race"
    pub fn music(&self, k: &str) {
        let (score, k) = { let c = self.0.borrow(); if k == "title" { (&TITLE, "title") } else { (if c.dry { &RIFT } else { &RACE }, "race") } };
        { let c = &mut *self.0.borrow_mut(); c.want = Some(k); if c.desk.is_none() || c.cur.as_ref().is_some_and(|q| q.k == k) { return; } c.hush(0.22); c.cur = Some(Cur { k, s: None }); }
        let me = self.clone(); spawn_local(async move {
            let p: Vec<_> = score.parts.iter().map(|x| me.file(x)).collect(); let mut b = vec![]; for p in p { b.push(wait(p.into()).await.unwrap_or(JsValue::NULL)); }
            { let c = &mut *me.0.borrow_mut(); let Some(d) = &c.desk else { return }; if c.want != Some(k) || !c.cur.as_ref().is_some_and(|q| q.k == k && q.s.is_none()) { return; } if b.iter().any(|x| !x.is_object()) { c.cur = None; return; }
                let at = d.c.time() + 0.03; let s = b.iter().enumerate().map(|(i, x)| {
                    let s = d.c.source(x); let w = d.c.gain(1., Some(if b.len() > 1 && i == 0 { &d.beat.n } else { &d.tune.n })); set(&s, "loop", &true.into()); set(&s, "loopStart", &score.from.into()); set(&s, "loopEnd", &score.to.into());
                    s.connect(&w.n); let _ = w.v.put(0., at); w.v.to(score.lift, at, score.rise); let _ = s.start_at(at); (s, w.v)
                }).collect(); c.cur = Some(Cur { k, s: Some(s) }); }
            if k == "title" { let dry = me.0.borrow().dry; for x in if dry { RIFT.parts } else { RACE.parts } { me.load(x); } } else { me.0.borrow_mut().buf.remove("title"); }
        });
    }
    /// the music goes, in about so many seconds
    pub fn hush(&self, tau: f64) { self.0.borrow_mut().hush(tau); }
    pub fn scene(&self, s: Scene) { match s { Scene::Title => self.music("title"), Scene::Race => { let c = &mut *self.0.borrow_mut(); c.want = None; if c.desk.is_some() { c.hush(0.4); } } } }
    /// the game is paused: the music goes on behind a door
    pub fn duck(&self, on: bool) { let c = &mut *self.0.borrow_mut(); c.ducked = on; if let Some(d) = &c.desk { d.mus_f.v.to(if on { 420. } else { 20000. }, d.c.time(), 0.12); } }

    // ---- what happens
    /// move, ok, turn, back
    pub fn ui(&self, k: &str) { let (n, g) = match k { "move" => ("move", 0.34), "ok" => ("ok", 0.50), "turn" => ("stitch", 0.34), _ => ("no", 0.42) }; self.0.borrow_mut().play(n, g, Play { to: To::Ui, ..P }); }
    /// a pilot says something: pillows do not have words, but they have opinions
    pub fn say(&self, who: usize, line: &str, g: f64, o: Say) { self.0.borrow_mut().say(who, line, g, o); }
    /// something befell race.craft[i]. mine: it is the one whose ears we have
    pub fn event(&self, race: &Race, i: usize, e: &Ev, mine: bool) { self.0.borrow_mut().event(race, i, e, mine); }
    /// a craft going up. g: how loud at this distance, at: how long the sound takes to arrive
    pub fn blast(&self, g: f64, at: f64, mine: bool, wet: bool, space: bool) {
        let c = &mut *self.0.borrow_mut(); let g = g.min(1.15); if space { c.play("blast", 0.55 * g, Play { at, lp: 260., rate: 0.7, ..P }); } else { c.play("blast", 1.1 * g, Play { at, lp: if wet { 480. } else if g < 0.35 { 1500. } else { 0. }, rate: if wet { 0.72 } else if mine { 0.94 } else { 1.04 }, ..P }); if wet { c.play("rise", 0.6 * g, Play { at: at + 0.05, rate: 0.7, ..P }); } } c.dip(0.3 + 0.5 * (1. - g.min(1.)), 0.7, 0.7);
    }
    /// lightning, d metres away: a crack if it is close, and a long roll after the time it takes to arrive
    pub fn thunder(&self, d: f64) {
        let c = &mut *self.0.borrow_mut(); let g = clamp(520. / (d + 160.), 0.10, 1.1); let at = (d / 340.).min(6.); if c.desk.is_none() || c.bank.is_none() { return; } if d < 420. { c.play("slam", 0.5 * g, Play { at, rate: 1.5, jit: 0.1, ..P }); }
        c.play("blast", 0.8 * g, Play { at: at + 0.03, rate: 0.46, lp: 380. + 90000. / (d + 60.), jit: 0.12, ..P }); if d < 900. { c.play("blast", 0.4 * g, Play { at: at + 0.55, rate: 0.34, lp: 260., jit: 0.1, ..P }); }
    }
    /// a pilot leaves. space: true where no parachute opens, false for one's own, None for the others
    pub fn eject(&self, g: f64, pan: f64, space: Option<bool>) { let c = &mut *self.0.borrow_mut(); c.play("eject", 0.6 * g, Play { pan, at: 0.02, ..P }); if space != Some(true) { c.play("chute", 0.7 * g, Play { pan, at: if space == Some(false) { 0.48 } else { 0.28 }, ..P }); } }
    /// a piece of hull meets the road. m: how much of a piece
    pub fn clank(&self, g: f64, m: f64) {
        let c = &mut *self.0.borrow_mut(); let Some(d) = &c.desk else { return }; if c.bank.is_none() || g < 0.02 { return; } let t = d.c.time(); if t < c.ck { return; } c.ck = t + 0.045;
        let i = Some(if m > 0.6 { pick(3) } else { 3 + pick(3) }); let rate = (1.25 - 0.4 * m) * (0.88 + 0.24 * rnd()); c.play("clank", (g * 1.3).min(0.75), Play { i, rate, pan: rnd() * 0.8 - 0.4, ..P });
    }
    /// once a picture
    pub fn update(&self, dt: f64, f: &Now) { self.0.borrow_mut().update(dt, f); }
}
impl Default for Audio { fn default() -> Audio { Audio::new() } }

impl Desk {
    fn new(c: Ctx, vm: f64, vs: f64, vv: f64) -> Desk {
        let lim = c.make("createDynamicsCompressor"); for (k, v) in [("threshold", -10.), ("knee", 8.), ("ratio", 8.), ("attack", 0.004), ("release", 0.16)] { lim.param(k).set_value(v); }
        // whatever gets past the limiter is rounded off, never clipped
        { let n = 2049; let curve: Vec<f32> = (0..n).map(|i| { let x = (i as f64 / (n as f64 - 1.) * 2. - 1.) * 3.; let a = x.abs(); (sign(x) * if a < 0.7 { a } else { 0.7 + 0.27 * ((a - 0.7) / 0.27).tanh() }) as f32 }).collect(); let ws = c.make("createWaveShaper"); set(&ws, "curve", &js_sys::Float32Array::from(&curve[..])); lim.connect(&c.gain(1. / 3., Some(&ws)).n); ws.connect(&get(&c, "destination").unchecked_into()); }
        let mus = c.gain(vm * MUS, Some(&lim)); let mus_d = c.gain(1., Some(&mus.n)); let mus_f = c.filter("lowpass", 20000., &mus_d.n, 0.5); let beat = c.gain(1., Some(&mus_f.n)); let tune = c.gain(1., Some(&mus_f.n));
        let sfx = c.gain(vs * SFX, Some(&lim)); let sig = c.gain(SIGNAL, Some(&sfx.n)); let world = c.filter("lowpass", 20000., &sfx.n, 0.5); let ui = c.gain(vs * SFX, Some(&lim)); let live = c.gain(0., Some(&world.n)); let shots = c.gain(HIT, Some(&world.n));
        let voc = c.gain(vv * VOICE, Some(&lim)); let low = c.filter("lowpass", 4200., &voc.n, 0.6); let helm = c.filter("peaking", 900., &low.n, 0.8).n; helm.param("gain").set_value(3.); // through a helmet
        // what a tunnel gives back
        let sr = c.rate(); let n = (sr * 1.7) as usize; let ir = call3(&c, "createBuffer", &2.into(), &(n as f64).into(), &sr.into()); for k in 0..2 { let mut l = 0f64; let d: Vec<f32> = (0..n).map(|i| { let t = i as f64 / sr; l += (0.34 * (-t * 2.4).exp() + 0.04) * (rnd() * 2. - 1. - l); (l * (-t * 3.6).exp()) as f32 }).collect(); call2(&ir, "copyToChannel", &js_sys::Float32Array::from(&d[..]), &k.into()); }
        let cv = c.make("createConvolver"); set(&cv, "buffer", &ir); let wet = c.gain(0., Some(&cv)); cv.connect(&world.n); live.n.connect(&wet.n); shots.n.connect(&wet.n);
        Desk { c, mus, mus_d, mus_f, beat, tune, sfx, sig, world, ui, live, shots, voc, helm, wet }
    }
}
impl Bank {
    fn run(&self, c: &Ctx, n: &str, to: &Node, rate: f64) -> Loop { let [a, d] = self.run.get(n).copied().unwrap_or([0., 1.]); let g = c.gain(0., Some(to)); let s = c.source(&self.b); set(&s, "loop", &true.into()); set(&s, "loopStart", &(a + self.o).into()); set(&s, "loopEnd", &(a + d + self.o).into()); let r = s.param("playbackRate"); r.set_value(rate); s.connect(&g.n); let _ = s.start(0., a + self.o + rnd() * d * 0.9); Loop { r, g: g.v } }
}

impl Core {
    fn begin(&mut self) {
        let (Some(k), Some(b), None) = (&self.desk, &self.bank, &self.bed) else { return }; let c = &k.c; let live = &k.live.n; let run = |n: &str, to: &Node, r: f64| b.run(c, n, to, r); let lp = c.filter("lowpass", 500., live, 0.9); let form = c.filter("peaking", 300., &lp.n, 0.9); form.n.param("gain").set_value(5.);
        let (low, mid, fan, jet) = (run("low", &form.n, 1.), run("mid", &form.n, 1.), run("fan", live, 1.), run("jet", live, 1.)); let (roar, wind, slide, scr) = (run("jet", live, 0.5), run("wind", live, 1.), run("slide", live, 1.), run("scrape", live, 1.)); let (hum, mist, under, sur) = (run("hum", live, 0.5), run("mist", live, 1.), run("under", &k.sfx.n, 1.), run("jet", live, 1.5));
        let rv = std::array::from_fn(|_| { let p = c.pan(live); let f = c.filter("lowpass", 1600., &p.n, 0.7); let a = run("mid", &f.n, 1.); let n = run("jet", &p.n, 1.2); Rival { p: p.v, f: f.v, a, n } }); let sea = run("surf", &k.shots.n, 1.); let p = c.pan(&k.shots.n); let (cr, cr2) = (run("shells", &p.n, 1.), run("shells", &p.n, 0.72));
        self.bed = Some(Bed { form: form.v, lp: lp.v, low, mid, fan, jet, roar, wind, slide, scr, hum, mist, under, sur, rv, sea, cr_p: p.v, cr, cr2 });
    }
    /// one sound from the bank. Never the same take twice running, never at quite the same pitch
    fn play(&mut self, n: &'static str, g: f64, o: Play) {
        let (Some(k), Some(b)) = (&self.desk, &self.bank) else { return }; if g < 0.004 { return; } let Some(v) = b.one.get(n).filter(|v| !v.is_empty()) else { return };
        let i = o.i.unwrap_or_else(|| { let mut i = pick(v.len()); if v.len() > 1 && self.last.get(n) == Some(&i) { i = (i + 1) % v.len(); } self.last.insert(n, i); i }); let [a, d] = v[i % v.len()]; let c = &k.c; let t = c.time() + o.at; let s = c.source(&b.b); s.param("playbackRate").set_value(o.rate * (1. + (rnd() * 2. - 1.) * o.jit));
        let to = match o.to { To::Shots => &k.shots.n, To::Sig => &k.sig.n, To::Ui => &k.ui.n }; let w = c.gain(g, None); if o.lp > 0. { w.n.connect(&c.filter("lowpass", o.lp, to, 0.7).n); } else if o.pan != 0. { let p = c.pan(to); p.v.set_value(clamp(o.pan, -0.85, 0.85)); w.n.connect(&p.n); } else { w.n.connect(to); } s.connect(&w.n); let _ = s.start_for(t, a + b.o, d);
    }
    /// the music steps back for a moment, so that a blow has room
    fn dip(&mut self, g: f64, hold: f64, back: f64) { let Some(k) = &self.desk else { return }; let t = k.c.time(); if t < self.dip_t && g > self.dip_g { return; } self.dip_t = t + hold; self.dip_g = g; let p = &k.mus_d.v; let _ = p.cancel(t); p.to(g, t, 0.018); p.to(1., t + hold, back); }
    fn say(&mut self, who: usize, line: &str, g: f64, o: Say) {
        let Some(k) = &self.desk else { return }; if self.vv <= 0. { return; } let id = PILOTS[who].id; let far = o.far > 0.; let (x, v) = if far { let x = self.voices.get("all"); (x, x.and_then(|x| x.one.get(&format!("{id}-{line}")))) } else { let x = self.voices.get(id); (x, x.and_then(|x| x.one.get(line))) }; let (Some(x), Some(v)) = (x, v) else { return }; if v.is_empty() { return; }
        let c = &k.c; let t = c.time(); if !far { if !o.force && t < self.say0 + o.gap { return; } self.say0 = t + o.at; if let Some(p) = self.spk.take() { p.to(0., t, 0.04); } }
        let [a, d] = v[pick(v.len())]; let s = c.source(&x.b); let w = c.gain(g, if far { None } else { Some(&k.helm) }); if far { let p = c.pan(&c.filter("lowpass", 2400. / (1. + o.far / 60.), &k.voc.n, 0.7).n); p.v.set_value(clamp(o.pan, -0.8, 0.8)); w.n.connect(&p.n); } s.connect(&w.n); let _ = s.start_for(t + o.at, a + x.o, d);
        if !far { self.spk = Some(w.v); if g > 0.6 { self.dip(0.72, o.at + d * 0.7, 0.3); } }
    }
    fn hush(&mut self, tau: f64) { let (Some(k), Some(Cur { s: Some(s), .. })) = (&self.desk, self.cur.take()) else { return }; let t = k.c.time(); for (s, w) in s { let _ = w.cancel(t); w.to(0., t, tau); let _ = s.stop(t + tau * 8.); } }
    /// where a craft is heard from: how loud, how far to the side, how far away
    fn spot(&self, c: usize) -> Option<(f64, f64, f64)> { self.near.iter().find(|l| l.c == c).map(|l| (1. / (1. + (l.d / 26.).powi(2)), l.x * 0.8, l.d)) }
    /// not more often than every s seconds
    fn lim(&mut self, k: &'static str, s: f64, now: f64) -> bool { if now - self.when.get(k).copied().unwrap_or(-9.) < s { return false; } self.when.insert(k, now); true }

    fn event(&mut self, race: &Race, i: usize, e: &Ev, mine: bool) {
        let Some(now) = self.desk.as_ref().filter(|_| self.bank.is_some()).map(|k| k.c.time()) else { return }; let Some(c) = race.craft.get(i) else { return };
        if !mine {
            let Some((g, pan, d)) = self.spot(i) else { return }; let o = Play { pan, lp: if d > 45. { 5200. / (1. + d / 60.) } else { 0. }, ..P };
            match *e {
                Ev::Wall(v) => if self.lim("rw", 0.12, now) { self.play("wall", 0.45 * g * clamp(v / 24., 0.2, 1.), o); }, Ev::Ko(_) | Ev::Wreck => self.play("charge", 0.5 * g, o), Ev::Shunt(_) => self.play("whip", 0.5 * g, o), Ev::Spin(_) => self.play("spin", 0.5 * g, o),
                Ev::Splash(out, _) => self.play(if out { "rise" } else { "dive" }, 0.5 * g, o), Ev::Pad(_) => self.play("pad", 0.34 * g, Play { lp: 1700., ..o }), Ev::Surge(_) => self.play("surge", 0.34 * g, Play { lp: 1700., ..o }),
                Ev::Tell(v) => { self.play("tell", 0.62, Play { pan: clamp(v * 0.6, -0.7, 0.7), to: To::Sig, jit: 0., ..P }); self.dip(0.6, 0.4, 0.35); } _ => {}
            } return;
        }
        let side = c.hit_side; let who = c.pilot; let sig = Play { to: To::Sig, jit: 0., ..P }; let say = |at: f64, force: bool| Say { at, force, ..S };
        match *e {
            Ev::Wall(v) => if self.lim("w", 0.09, now) { let g = clamp(v / 30., 0.14, 1.); self.play("wall", 0.85 * g.powf(0.7), Play { pan: side * 0.5, rate: 1.12 - 0.2 * g, ..P }); if g > 0.45 { self.dip(0.62, 0.10, 0.35); } if v > 17. && coin(0.6) { self.say(who, "oh", 0.7, say(0.10, false)); } },
            Ev::Bump(v) => if v > 2.5 && self.lim("b", 0.08, now) { self.play("bump", 0.55 * clamp(v / 24., 0.2, 1.).powf(0.7), Play { pan: side * 0.45, ..P }); },
            Ev::Land(v) => self.play("land", 0.25 + 0.65 * v, Play { rate: 1.1 - 0.18 * v, ..P }),
            Ev::Pad(_) => { self.play("pad", 0.95, P); self.dip(0.66, 0.12, 0.3); } Ev::Surge(v) => { self.play("surge", 0.95, Play { i: Some(v as usize), ..P }); self.dip(0.6, 0.16, 0.4); }
            Ev::Splash(_, true) => { self.play("sea", 1.15, Play { jit: 0., ..P }); self.dip(0.25, 0.8, 0.9); self.say(who, "yay", 0.85, say(1.5, true)); } Ev::Splash(out, _) => { self.play(if out { "rise" } else { "dive" }, 0.95, P); self.dip(0.55, 0.2, 0.4); }
            Ev::Strip(on) => if on { self.play("strip", 0.42, Play { to: To::Sig, ..P }); }, Ev::Full => self.play("full", 0.42, sig),
            Ev::Slipkick(v) => self.play("slip", 0.45 + 0.35 * v, Play { i: Some((v >= 1.) as usize), jit: 0.01, ..P }), Ev::Tier(v) => self.play("tier", 0.36, Play { i: Some((v == 2) as usize), ..sig }), Ev::Clean => self.play("clean", 0.42, sig),
            Ev::Lap(_) => { self.play("lap", 0.62, sig); self.dip(0.6, 0.5, 0.5); } Ev::Light(_) => self.play("light", 0.62, sig), Ev::Green => self.play("green", 0.72, sig),
            Ev::Launch(v) => if v > 0 { self.play("go", 0.95, P); self.say(who, "yay", 0.8, say(0.5, false)); } else if v < 0 { self.play("cough", 0.7, P); self.say(who, "huh", 0.6, say(0.5, false)); },
            Ev::Deny => self.play("deny", 0.5, sig), Ev::Shunt(v) => self.play("whip", 0.8, Play { pan: -v * 0.45, ..P }), Ev::Spin(_) => self.play("spin", 0.8, P),
            Ev::Slam { side, .. } => { self.play("slam", 1.05, Play { pan: side * 0.3, ..P }); self.dip(0.42, 0.16, 0.4); } Ev::Slammed { side, .. } => { self.play("slam", 1.05, Play { pan: side * -0.3, ..P }); self.dip(0.42, 0.16, 0.4); self.say(who, "oh", 0.75, say(0.14, false)); }
            Ev::Kod(v) => { self.play("kod", 0.58, Play { at: 0.10, ..sig }); let l = if coin(0.5) { "giggle" } else { "yay" }; self.say(who, l, 0.8, say(1.0, true)); let (_, pan, d) = self.spot(v).unwrap_or((1., 0., 20.)); if let Some(o) = race.craft.get(v) { self.say(o.pilot, "aww", 0.7, Say { at: 1.1, far: d.max(1.), pan, ..S }); } }
            Ev::Ko(_) | Ev::Wreck => { let ko = matches!(e, Ev::Ko(_)); self.play("slam", if ko { 1.05 } else { 0.7 }, P); self.play("charge", 0.75, Play { rate: if ko { 1.05 } else { 1.4 }, jit: 0., ..P }); self.dip(0.22, 1.9, 0.9); self.say(who, "aww", 0.85, say(1.55, true)); }
            Ev::Fall => { self.play("whip", 0.7, Play { rate: 0.7, ..P }); self.dip(0.4, 0.8, 0.6); self.say(who, "oh", 0.8, say(0.2, true)); } Ev::Respawn => self.play("back", 0.5, sig),
            Ev::FinishLine(place) => { self.play(if place <= 3 { "win" } else { "done" }, 0.80, sig); self.dip(0.38, 2.6, 1.2); self.cheer = 1.; self.say(who, if place <= 3 { "yay" } else { "aww" }, 0.9, say(1.6, true)); }
            Ev::Dive(_) | Ev::Breach(_) | Ev::Tell(_) | Ev::Finish => {}
        }
    }

    fn update(&mut self, dt: f64, f: &Now) {
        self.state = f.state; self.dry = f.dry; let (race, me, state, frozen, space, under, dry) = (f.race, f.race.me(), f.state, f.frozen, f.space, f.under, f.dry);
        if race.time < self.time { self.near.clear(); self.da.clear(); } self.time = race.time; // another race: these are not the same craft any more
        let in_race = state == State::Race && race.auto.is_none(); let fin = me.finished; let sp = clamp(me.speed / 168., 0., 1.6); let run = if me.dead > 0. { 0. } else { 1. };
        { let (Some(k), Some(e)) = (&self.desk, &self.bed) else { return }; let t = k.c.time(); let aim = |p: &Param, v: f64, tau: f64| p.to(v, t, tau); let racing = in_race || state == State::Race && fin;
            let on = BED * if frozen { 0. } else if racing { 1. } else { match state { State::Results => 0.4, State::Garage => 0.34, State::Intro => 0.55, _ => 0.2 } }; aim(&k.live.v, on, 0.12); aim(&k.shots.v, HIT * if frozen { 0.15 } else { 1. }, 0.1);
            let th = if me.dead > 0. { 0. } else { me.thrust_vis }; let load = clamp(th, 0., 1.); let bo = clamp(th - 1., 0., 0.8); let air = if me.air_time > 0.1 { 1. } else { 0. }; let voice = match me.spec.id { "ironwood" => 0.82, "mantis" => 1.18, "sable" => 1.08, _ => 1. }; let hush = 1. - space;
            // the drive: a low layer that carries the weight and a throat above it, both climbing with speed; the filter opens with the throttle
            let rpm = voice * (0.62 + 0.80 * sp + 0.20 * load + 0.18 * bo + if race.time < 0. { 0.75 * th } else { 0. }) * (1. + 0.008 * (t * 7.3).sin() + 0.006 * (t * 12.7 + 1.).sin()); let r = lerp(self.rpm.unwrap_or(rpm), rpm, damp(if rpm > self.rpm.unwrap_or(0.) { 9. } else { 5. }, dt)); self.rpm = Some(r);
            aim(&e.low.r, r, 0.03); aim(&e.mid.r, r, 0.03); aim(&e.fan.r, 0.55 + 0.42 * r, 0.05); aim(&e.form, 210. * voice + 240. * sp + 260. * bo, 0.08);
            aim(&e.lp, (380. + 1100. * load + 1500. * bo + 700. * sp) * (1. - 0.55 * space), 0.06); aim(&e.low.g, run * (0.44 + 0.22 * load) * (1. - 0.3 * sp), 0.06); aim(&e.mid.g, run * (0.10 + 0.30 * load + 0.16 * bo) * (0.45 + 0.55 * sp), 0.06); aim(&e.fan.g, run * (0.035 + 0.075 * sp) * (1. - 0.4 * space), 0.08);
            aim(&e.jet.g, run * (0.05 + 0.26 * load + 0.20 * bo) * (0.45 + 0.55 * sp) * (1. - 0.8 * space), 0.06); aim(&e.jet.r, 0.72 + 0.42 * sp + 0.4 * bo, 0.06); aim(&e.roar.g, run * (0.10 + 0.26 * load + 0.5 * bo) * (1. - 0.5 * space), 0.06); aim(&e.sur.g, if me.surge_t > 0. { 0.38 } else if me.pad_t > 0.1 { 0.22 } else { 0. }, 0.09);
            aim(&e.wind.g, (0.30 * sp * sp + 0.12 * air * sp) * hush * (1. - under), 0.06); aim(&e.wind.r, 0.72 + 0.42 * sp, 0.1); let ab = me.ab_l.max(me.ab_r); let sl = clamp(me.slip.abs() * 5., 0., 1.); aim(&e.slide.g, ab * sp * (0.14 + 0.34 * sl) * (0.3 + 0.7 * hush), 0.04); aim(&e.slide.r, 0.72 + 0.36 * sl + 0.1 * sp, 0.04);
            let sc = clamp(me.scrape, 0., 1.) * (sp * 1.3).min(1.); aim(&e.scr.g, sc * 0.75, 0.02); aim(&e.scr.r, 0.78 + 0.35 * sp, 0.05); aim(&e.mist.g, f.cloud * (0.25 + 0.55 * sp) + if dry { (0.05 + 0.04 * (t * 0.31).sin() + 0.03 * (t * 0.83).sin()) * (1. - f.inside) } else { 0. }, 0.12); aim(&e.mist.r, 0.75 + 0.4 * sp - if dry { 0.22 - 0.10 * (t * 0.23).sin() } else { 0. }, 0.1); aim(&e.under.g, under * 0.26 * if frozen { 0. } else { 1. }, if under > 0. { 0.08 } else { 0.15 });
            { let c = if me.dead > 0. { 0. } else { me.charging }; let k = if c > 0.3 { if me.hull >= me.spec.hull { 1. } else { 0.55 + 0.45 * clamp(me.hull / me.spec.hull, 0., 1.) } } else if me.charge > 0.02 { 0.5 + 0.5 * me.charge } else { 0.5 }; aim(&e.hum.g, if c > 0.3 { 0.42 } else if me.charge > 0.02 { 0.05 + 0.10 * me.charge } else { 0. }, 0.05); aim(&e.hum.r, k, 0.06); }
            // water and space close over the outside world; the score follows. Up there the drums fall away and come back on the way down
            self.wk = lerp(self.wk, under, damp(9., dt)); let w = self.wk; let hz = 20000. * 0.05f64.powf(w) * 0.05f64.powf(clamp(space * 1.15, 0., 1.)); aim(&k.world.v, hz.max(420.), 0.05); aim(&k.wet.v, 0.04 + 0.42 * f.inside.max(w * 0.6).max(space * 0.4), 0.1);
            let top = ss(0.10, 0.55, space); if !self.ducked { aim(&k.mus_f.v, if me.dead > 0. { 900. } else { 20000. * 0.11f64.powf(w) * 0.35f64.powf(top) }, 0.15); } let fin = fin || state == State::Results; aim(&k.beat.v, (1. - 0.96 * top) * (1. - 0.35 * w) * if fin { 0.45 } else { 1. }, if top > 0.02 { 0.5 } else { 0.25 }); aim(&k.tune.v, 1. + 0.12 * top, 0.4);
        }
        if in_race && !frozen { self.moments(dt, f, me); }
        // nearest rivals, with doppler
        let (cp, rx) = (f.cam.pos, f.cam.world.col(0)); let l = &mut self.near; l.clear(); for (i, c) in race.craft.iter().enumerate() { if i == race.player || c.dead > 0. { continue; } let q = c.pos - cp; let d = q.len(); if d < 130. { let k = if d == 0. { 1. } else { d }; l.push(Near { c: i, d, x: clamp(q.dot(rx) / k, -1., 1.), vr: (c.vel - me.vel).dot(q) / k }); } } l.sort_by(|a, b| a.d.total_cmp(&b.d));
        let (Some(k), Some(e)) = (&self.desk, &self.bed) else { return }; let t = k.c.time(); let aim = |p: &Param, v: f64, tau: f64| p.to(v, t, tau); let hush = 1. - space;
        for (k, q) in e.rv.iter().enumerate() {
            let Some(l) = self.near.get(k) else { aim(&q.a.g, 0., 0.1); aim(&q.n.g, 0., 0.1); continue }; let c = &race.craft[l.c]; let dop = clamp(343. / (343. + l.vr * 1.6), 0.6, 1.7); let g = 1. / (1. + (l.d / 14.).powi(2)); let vo = match c.spec.id { "ironwood" => 0.80, "mantis" => 1.2, _ => 1.02 } * (0.62 + 0.80 * c.speed / 168.) * dop;
            aim(&q.a.r, vo, 0.05); aim(&q.a.g, 0.42 * g, 0.08); aim(&q.n.r, 0.8 * dop, 0.06); aim(&q.n.g, 0.40 * g * if c.surge_t > 0. { 1.8 } else { 1. }, 0.08); aim(&q.f, 500. + 2300. * g, 0.08); aim(&q.p, l.x * 0.8, 0.05);
        }
        // ten thousand plates of shell stirring on the wave wall, the sea everywhere else
        let cd = clamp(1. - ((me.s - 308.).abs() - 190.).max(0.) / 90., 0., 1.); self.cheer *= (-dt * 0.25).exp(); let cg = if frozen || dry { 0. } else { cd * hush * (0.10 + 0.10 * (t * 0.9).sin().powi(2) + 0.45 * self.cheer + if race.time < 1. && race.time > -4. { 0.20 } else { 0. }) } * if state == State::Title { 0.3 } else { 1. };
        aim(&e.cr.g, cg * 0.5, 0.15); aim(&e.cr2.g, cg * 0.35, 0.2); aim(&e.cr_p, if state == State::Race { 0.45 } else { 0. }, 0.04); aim(&e.sea.g, if dry { 0. } else { (if frozen { 0.03 } else if state == State::Race { 0.05 } else { 0.16 }) * hush * (1. - under) }, 0.2);
    }
    /// small things that happen on the way round: hoops going by, rivals going by, the canopy closing, what the pilot thinks of it all
    fn moments(&mut self, dt: f64, f: &Now, me: &Craft) {
        let (s, h, space) = (me.s, f.hoops, f.space); let p0 = self.ps.replace(s).unwrap_or(s);
        if s > p0 && s - p0 < 40. && me.dead <= 0. { let mut i = self.hi; if i >= h.len() || h[i] > p0 || i > 0 && h[i - 1] > p0 { i = 0; } while i < h.len() && h[i] <= p0 { i += 1; } self.hi = i; if h.get(i).is_some_and(|h| *h <= s) && me.speed > 70. { self.play("pass", 0.42 * clamp(me.speed / 170., 0.3, 1.2) * (1. - 0.7 * space), Play { rate: 0.72 + 0.38 * me.speed / 170., i: Some(2), ..P }); } }
        self.da.resize(f.race.craft.len(), None); for j in 0..self.near.len() { let l = self.near[j]; let Some(c) = f.race.craft.get(l.c) else { continue }; let d = f.track.delta(c.s, me.s); let o = self.da[l.c].replace(d); let dv = (c.speed - me.speed).abs(); if o.is_some_and(|o| o * d < 0.) && d.abs() < 8. && l.d < 26. && l.vr.abs() + dv > 6. { self.play("pass", clamp(dv / 40., 0.25, 0.8), Play { pan: l.x, i: Some(if l.x > 0. { 0 } else { 1 }), ..P }); } }
        if let Some(g) = f.glass { let sig = Play { to: To::Sig, ..P }; match self.gl { Some(o) if g > 0.02 && o <= 0.02 => self.play("seal", 0.5, sig), Some(o) if g < 0.98 && o >= 0.98 => self.play("seal", 0.36, Play { rate: 1.12, ..sig }), _ => {} } self.gl = Some(g); }
        if f.race.time > 6. && me.place > 0 && me.dead <= 0. { let o = self.pl.unwrap_or(me.place); if me.place < o && coin(0.55) { self.say(me.pilot, "aha", 0.55, Say { gap: 11., at: 0.2, ..S }); } else if me.place > o && coin(0.4) { self.say(me.pilot, "huh", 0.5, Say { gap: 12., at: 0.2, ..S }); } self.pl = Some(me.place); } else { self.pl = None; }
        if space > 0.8 { self.up += dt; if self.up > 1.2 && self.up_n == 0 { self.up_n = 1; self.say(me.pilot, "ahh", 0.7, Say { force: true, ..S }); } else if self.up > 5. && self.up_n == 1 { self.up_n = 2; self.say(me.pilot, "hum", 0.55, Say { force: true, ..S }); } } else if space < 0.2 { self.up = 0.; self.up_n = 0; }
    }
}
