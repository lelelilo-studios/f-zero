//! The game around the race: states, loop, cameras, records, coaching.
use crate::audio::{Audio, Now, Scene, State as Heard};
use crate::gfx::*;
use crate::input::{Ctl, Input, Last, Tap, a};
use crate::orbit;
use crate::pipeline::*;
use crate::stage::{Ghost, Mood, Note, Stage};
use crate::ui::{Act, Cmd, Item, Key, Knob, Row, Ui, World as Card, fmt, item, knob, window_size};
use m3::*;
use sim::pilots::pilot_for;
use sim::{CIRCUITS, ChaseCam, CineCam, Circuit, DT, Ev, J, Line, Opts, PILOTS, Race, SHIPS, Track, Vis};
use std::sync::Arc;
use wasm_bindgen::JsCast;

const GSTEP: f64 = 0.1;
const LEVELS: [&str; 3] = ["Club", "Pro", "Ace"];
const TIERS: [&str; 4] = ["low", "medium", "high", "ultra"];
const LAPS: [usize; 4] = [2, 3, 5, 8];
fn smooth(x: f64) -> f64 { let x = sat(x); x * x * (3. - 2. * x) }
/// on a phone the address bar takes a tenth of the picture: where the browser lets a page have all of it, the race does
fn full_screen() {
    use crate::js::*; use wasm_bindgen::JsValue;
    let d: JsValue = crate::ui::doc().into(); let e = get(&d, "documentElement"); if !get(&e, "requestFullscreen").is_function() || get(&d, "fullscreenElement").is_truthy() { return; }
    let p = call1(&e, "requestFullscreen", &jo! { "navigationUI": "hide" }); if !p.is_undefined() { wasm_bindgen_futures::spawn_local(async move { let _ = wait(p).await; }); }      // a browser may say no: then it goes on as it was
}
fn dice(n: f64) -> i64 { (js_sys::Math::random() * n) as i64 }
fn cap(s: &str) -> String { let mut c = s.chars(); c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str()) }

/// what the browser keeps for us between visits
pub mod store {
    use super::*;
    fn at() -> Option<web_sys::Storage> { web_sys::window()?.local_storage().ok()? }
    pub fn get(k: &str) -> J { at().and_then(|s| s.get_item(&format!("overtide.{k}")).ok()?).and_then(|t| J::parse(&t).ok()).unwrap_or(J::Null) }
    pub fn set(k: &str, v: &J) { if let Some(s) = at() { let _ = s.set_item(&format!("overtide.{k}"), &v.to_string()); } }
}
/// what the player has set, and what they have been shown already
#[derive(Clone, Debug)]
pub struct Settings { pub ship: usize, pub pilot: Option<usize>, pub level: usize, pub laps: usize, pub quality: String, pub music: i32, pub sfx: i32, pub voice: i32, pub assist: usize, pub shake: usize, pub blur: usize, seen: Vec<String> }
impl Settings {
    pub fn load() -> Settings {
        let j = store::get("settings"); let n = |k: &str, d: usize, m: usize| j.get(k).num().map_or(d, |v| v.max(0.) as usize).min(m); let q = j.get("quality").str();
        Settings { ship: n("ship", 0, SHIPS.len() - 1), pilot: j.get("pilot").num().map(|v| v as usize).filter(|v| *v < PILOTS.len()), level: n("level", 0, 2), laps: Some(n("laps", 3, 8)).filter(|l| LAPS.contains(l)).unwrap_or(3), quality: if TIERS.contains(&q) { q.into() } else { "auto".into() }, music: n("music", 7, 10) as i32, sfx: n("sfx", 8, 10) as i32, voice: n("voice", 7, 10) as i32, assist: n("assist", 1, 2), shake: n("shake", 2, 2), blur: n("blur", 2, 2), seen: j.get("seen").fields().iter().filter(|f| f.1.b()).map(|f| f.0.clone()).collect() }
    }
    fn save(&self) { let mut j = J::obj([("ship", J::from(self.ship)), ("pilot", self.pilot.map_or(J::Null, J::from)), ("level", self.level.into()), ("laps", self.laps.into()), ("quality", self.quality.as_str().into()), ("music", self.music.into()), ("sfx", self.sfx.into()), ("voice", self.voice.into()), ("assist", self.assist.into()), ("shake", self.shake.into()), ("blur", self.blur.into())]); j.set("seen", J::Obj(self.seen.iter().map(|k| (k.clone(), J::from(1))).collect())); store::set("settings", &j); }
    fn seen(&self, k: &str) -> bool { self.seen.iter().any(|s| s == k) }
    /// who flies: whoever was picked, or else the one the craft belongs to
    pub fn who(&self) -> usize { self.pilot.unwrap_or_else(|| pilot_for(SHIPS[self.ship].id)) }
    pub fn tier(&self, auto: &str) -> &'static str { let q = if self.quality == "auto" { auto } else { &self.quality }; TIERS.iter().find(|t| **t == q).unwrap_or(&"medium") }
}
/// the best lap, when each sixty-fourth of it was reached, and the best races, by kind and length
#[derive(Clone, Debug, Default)]
struct Records { lap: Option<f64>, cum: Vec<Option<f64>>, ship: String, race: Vec<(String, f64)> }
impl Records {
    fn load(k: &str) -> Records { let j = store::get(k); Records { lap: j.get("lap").num(), cum: j.get("cum").arr().iter().map(J::num).collect(), ship: j.get("ship").str().into(), race: j.get("race").fields().iter().filter_map(|f| Some((f.0.clone(), f.1.num()?))).collect() } }
    fn save(&self, k: &str) { store::set(k, &J::obj([("lap", self.lap.map_or(J::Null, J::from)), ("cum", J::Arr(self.cum.iter().map(|c| c.map_or(J::Null, J::from)).collect())), ("ship", self.ship.as_str().into()), ("race", J::Obj(self.race.iter().map(|(k, v)| (k.clone(), J::from(*v))).collect()))])); }
    fn best(&self, k: &str) -> Option<f64> { self.race.iter().find(|r| r.0 == k).map(|r| r.1) }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum St { Boot, Title, Garage, Circuits, Help, Settings, Intro, Race, Pause, Results }
impl St { fn sheet(self) -> bool { matches!(self, St::Help | St::Settings | St::Circuits) } }
/// what happens in the dark between two scenes
#[derive(Clone, Copy, PartialEq, Debug)]
enum Swap { Title, Garage, Start, Leave(usize) }
#[derive(Clone, Copy, Default)]
struct Edges { surge: bool, shunt: f64, attack: bool, spin: bool }

/// what the coaching teaches
const HINTS: [&str; 6] = ["launch", "land", "slide", "surge", "repair", "hit"];

pub struct Game {
    pub g: Gfx, pub p: Pipeline, pub w: Box<dyn World>, pub stage: Stage, pub ui: Ui, pub audio: Audio, pub input: Input, pub race: Race,
    pub here: &'static Circuit, track: Arc<Track>, line: Arc<Line>, pub set: Settings, rec: Records, chase: ChaseCam,
    /// how long each hint has been shown in this race, and when that was last counted
    said: [f64; 6], said_at: f64,
    pub st: St, from: St, trial: bool, t: f64, edges: Edges, ctl: Ctl, slow: f64, slow0: f64, slow_k: f64, shot: usize, shot_t: f64, ishot: i32, veil: f64, veil_to: f64, pend: Option<Swap>, skip: bool, gone: bool,
    /// where on the road the picture is taken from, if not beside the player's craft
    at: Option<f64>,
    /// where the first race still has to have been looked at, in the dark, and how many of those are done
    pub first: Option<(Vec<f64>, usize)>, pub rested: bool, /** play on without drawing: the test tools */ pub blind: bool,
    pub auto: &'static str, ft: Vec<f64>, hold: i32, raised: bool, cum: Vec<Option<f64>>, last_sec: usize, lit: i32, done_t: f64, fin_place: usize, new_rec: bool, old_rec: Option<f64>, foe: Option<usize>, ghost: Option<(Ghost, Vec<f64>)>, ghost_rec: Vec<f64>, next_ghost: bool, held: bool, unseen: bool,
}
impl Game {
    #[allow(clippy::too_many_arguments)]
    pub fn new(g: Gfx, p: Pipeline, w: Box<dyn World>, stage: Stage, ui: Ui, audio: Audio, here: &'static Circuit, track: Arc<Track>, line: Arc<Line>, set: Settings, auto: &'static str) -> Game {
        let race = Race::new(&track, &line, Opts { ship: set.ship, pilot: Some(set.who()), laps: 99, solo: true, ..Default::default() });
        let mut q = Game { g, p, w, stage, ui, audio, input: Input::new(), race, here, track, line, rec: Records::load(here.records), set, chase: ChaseCam::new(), st: St::Boot, from: St::Title, trial: false, said: [0.; 6], said_at: 0., t: 0., edges: Edges::default(), ctl: Ctl::default(), slow: 0., slow0: 1., slow_k: 1., shot: 0, shot_t: 0., ishot: -1, veil: 1., veil_to: 0., pend: None, skip: false, gone: false, at: None, first: None, rested: false, blind: false,
            auto, ft: vec![], hold: 0, raised: false, cum: vec![], last_sec: usize::MAX, lit: -1, done_t: 0., fin_place: 1, new_rec: false, old_rec: None, foe: None, ghost: None, ghost_rec: vec![], next_ghost: false, held: false, unseen: false };
        let t = q.track.clone(); q.ui.set_map(&t); q.audio.cast(q.set.who()); q.apply(); q
    }
    fn save(&self) { self.set.save(); }
    fn see(&mut self, k: &str) { if !self.set.seen(k) { self.set.seen.push(k.into()); self.save(); } }
    /// a phone has three dots to every point of its page: use as many of them as make a picture of about 1080 lines
    pub fn resize(&mut self) { let (w, h) = window_size(); let k = (1080. / w.min(h).max(1.)).min(web_sys::window().unwrap().device_pixel_ratio()).max(1.); let (w, h) = (round(w * k).max(1.) as u32, round(h * k).max(1.) as u32); let c: web_sys::HtmlCanvasElement = crate::ui::doc().get_element_by_id("c").unwrap().unchecked_into(); if (c.width(), c.height()) != (w, h) { c.set_width(w); c.set_height(h); } self.p.size(&mut self.g, w, h); }
    fn assist(&self) -> f64 { [0., 0.55, 0.92][self.set.assist] }
    fn apply(&mut self) {
        let q = self.set.tier(self.auto); if self.p.q.name != q { self.p.set_quality(&mut self.g, quality(q)); } self.p.blur = [0., 0.55, 1.][self.set.blur]; self.chase.shake_scale = [0., 0.5, 1.][self.set.shake]; self.stage.rush_on = [0.45, 0.75, 1.][self.set.blur];
        self.audio.volume(self.set.music as f64 / 10., self.set.sfx as f64 / 10., self.set.voice as f64 / 10.); self.race.assist = self.assist();
    }
    // ---- states
    fn put_race(&mut self, r: Race) { self.race = r; self.w.heal(); self.stage.set_race(&mut self.g, &mut self.p, &self.race); }
    /// whoever the player last flew leads the picture, into the low sun, with the field behind
    fn attract(&mut self) {
        let mut r = Race::new(&self.track, &self.line, Opts { level: 2, seed: 3 + dice(1e4), ship: self.set.ship, pilot: Some(self.set.who()), laps: 99, ..Default::default() }); r.autopilot(1.); let (t, s0) = (self.track.clone(), self.track.start); let c = r.me_mut(); c.reset(&t, t.wrap(s0 + 46.), 1.5); c.prog = 46.;
        self.put_race(r); while self.race.time < 5.6 { self.race.step(); } self.settle(); self.shot = 0; self.shot_t = 0.;
    }
    pub fn settle(&mut self) { self.stage.settle(&mut self.g, &mut self.race); self.chase.reset = true; self.p.first = true; }
    pub fn title(&mut self, sel: usize) {
        if !self.st.sheet() || self.race.auto.is_none() { self.attract(); } self.st = St::Title; self.audio.scene(Scene::Title); let new = if self.set.seen("circuits") { "" } else { "New" };
        self.ui.title(self.here.name, vec![item("Race", Act::Race), item("Time trial", Act::Trial), Item { note: new, ..item("Circuits", Act::Circuits) }, item("How to fly", Act::Help), item("Settings", Act::Settings)], sel);
    }
    fn park(&mut self, keep: bool) {
        let t = self.t; let mut r = Race::new(&self.track, &self.line, Opts { ship: self.set.ship, pilot: Some(self.set.who()), solo: true, ..Default::default() }); let tr = self.track.clone(); r.me_mut().reset(&tr, tr.wrap(tr.start - 34.), -2.); self.put_race(r); self.settle(); self.t = if keep { t } else { 0. }; self.stage.feel(0, Mood::Open, 1.4);
    }
    fn garage_ui(&mut self, sel: usize) {
        let s = &self.set; let mut o = vec![knob("Craft", SHIPS[s.ship].name, Knob::Ship), knob("Pilot", PILOTS[s.who()].name, Knob::Pilot)]; if !self.trial { o.push(knob("Rivals", LEVELS[s.level], Knob::Level)); } o.push(knob("Laps", s.laps.to_string(), Knob::Laps)); for i in &mut o { i.act = Some(Act::Start); }
        o.push(Item { val: "Start".into(), go: true, ..item(if self.trial { "Time trial" } else { "Race" }, Act::Start) }); let (ship, who) = (s.ship, s.who()); self.ui.garage(ship, who, o, sel);
    }
    fn start(&mut self) {
        if self.input.touching() { full_screen(); }
        let s = self.set.clone(); let r = Race::new(&self.track, &self.line, Opts { ship: s.ship, pilot: Some(s.who()), laps: s.laps, level: s.level, solo: self.trial, seed: 1 + dice(1e5), assist: self.assist(), ..Default::default() }); let n = r.craft.len(); self.put_race(r); self.settle(); self.st = St::Intro; self.t = 0.; self.race.time = -3.6; self.cum.clear(); self.last_sec = usize::MAX; self.ishot = -1;
        let bits = if self.trial { vec!["Time trial".into(), "You against the clock".into()] } else { vec![format!("{} lap{}", s.laps, if s.laps > 1 { "s" } else { "" }), format!("{n} craft"), format!("{} field", LEVELS[s.level])] }; self.ui.card(self.here.name, &bits);
        self.ui.delta(None); self.ui.tip(""); self.ui.say("", "", ""); self.ui.fresh(); self.audio.scene(Scene::Race); self.lit = -1; self.done_t = 0.; self.ghost_rec.clear(); self.foe = None; self.slow = 0.; self.setup_ghost();
    }
    fn begin_grid(&mut self) { self.st = St::Race; self.t = 0.; self.said = [0.; 6]; self.race.time = -3.6; self.chase.reset = true; self.edges = Edges::default(); self.ui.show("hud"); self.ui.id("touch").cls("on", self.input.touching()); self.audio.music("race"); }
    pub fn pause(&mut self) {
        if self.st != St::Race { return; } self.st = St::Pause; self.audio.duck(true); let me = self.race.me(); let place = format!("{}{}", self.track.section_at(me.s), if self.trial { String::new() } else { format!(", lap {} of {}", me.lap.min(self.race.laps).max(1), self.race.laps) });
        self.ui.pause(vec![item("Resume", Act::Resume), item("Restart", Act::Restart), item("Settings", Act::Settings), item("How to fly", Act::Help), item("Quit to title", Act::Quit)], &place);
    }
    fn resume(&mut self) { self.st = St::Race; self.audio.duck(false); self.ui.show("hud"); self.input.drop_keys(); }
    fn settings(&mut self, sel: usize) {
        self.st = St::Settings; let s = &self.set; let three = |i: usize| ["Off", "Light", "Full"][i]; let out = |v: i32| format!("{v} / 10"); let q = if s.quality == "auto" { format!("Auto ({})", self.auto) } else { cap(&s.quality) };
        let l = vec![Item { note: "Resolution adapts to hold the frame rate", ..knob("Picture quality", q, Knob::Quality) }, knob("Motion blur", three(s.blur), Knob::Blur), knob("Camera shake", three(s.shake), Knob::Shake), Item { note: "Follows the bend for you; you still have to race it", ..knob("Steering assist", ["Off", "Light", "Strong"][s.assist], Knob::Assist) }, knob("Music", out(s.music), Knob::Music), knob("Effects", out(s.sfx), Knob::Sfx), knob("Pilot voices", out(s.voice), Knob::Voice)]; self.ui.settings(l, sel);
    }
    fn back(&mut self) {
        match self.st { St::Help | St::Settings | St::Circuits => { self.audio.ui("back"); let i = match self.st { St::Circuits => 2, St::Help => 3, _ => 4 }; if self.from == St::Pause { self.st = St::Race; self.pause(); } else { self.title(i); } } St::Garage => { self.audio.ui("back"); self.cut(Swap::Title); } St::Pause => self.resume(), _ => {} }
    }
    /// dip to black, swap, come back
    fn cut(&mut self, s: Swap) { if self.pend.is_none() { self.pend = Some(s); self.veil_to = 1.; } }
    /// the first race waits for one thing more, behind its own black: a few very different views of the lap, wrecks and all, so that the driver has met everything before the race does. True while it is at it
    fn dark(&mut self) -> bool {
        let Some((l, n)) = &self.first else { return false }; let (len, n) = (l.len(), *n); let built = self.g.gpu.built(); if !self.rested { self.ui.wait(built * 0.5); return true; } if built < 1. { self.ui.wait(0.5); return true; }
        if n < len { let s = l[n]; if n == 0 { let mut i = 0; while self.stage.rehearse(&mut self.g, &mut self.p, &self.race, i) { i += 1; } let s = self.g.scene; for rare in [false, true] { self.p.warm(&mut self.g, s, rare); } } self.go(s); let p = self.pend.take(); self.unseen = true; self.frame(1. / 60.); self.unseen = false; self.pend = p; if n == 0 { self.stage.clear_wrecks(&mut self.g, &mut self.p); } self.ui.wait(0.5 + (n + 1) as f64 / len as f64 / 2.); if let Some(f) = &mut self.first { f.1 += 1; } return true; }
        self.first = None; self.ui.wait(-1.); self.ft.clear(); false
    }
    /// stand the player there, as if racing
    pub fn go(&mut self, s: f64) { let t = self.track.clone(); self.race.me_mut().reset(&t, s, 0.); self.settle(); self.st = St::Race; }
    fn swap(&mut self, s: Swap) {
        match s { Swap::Title => self.title(0), Swap::Garage => { self.st = St::Garage; self.park(false); self.garage_ui(0); } Swap::Start => self.start(), Swap::Leave(i) => { self.gone = true; self.veil = 1.; self.veil_to = 1.; self.ui.fade(1.); fly_to(&CIRCUITS[i]); return; } } self.veil_to = 0.;
    }
    // ---- what the menus ask for
    fn cmd(&mut self, c: Cmd) {
        if self.pend.is_some() { return; } match c {
            Cmd::Moved => self.audio.ui("move"), Cmd::Turn(k, d) => self.turn(k, d),
            Cmd::Do(Act::Back) => self.back(),
            Cmd::Do(x) => { self.audio.ui("ok"); match x {
                Act::Race | Act::Trial => { self.trial = x == Act::Trial; self.cut(Swap::Garage); } Act::Garage => self.cut(Swap::Garage), Act::Start => { self.audio.cast(self.set.who()); self.cut(Swap::Start); } Act::Restart => { self.audio.duck(false); self.cut(Swap::Start); }
                Act::Circuits => { self.from = self.st; self.st = St::Circuits; self.see("circuits"); let l: Vec<Card> = CIRCUITS.iter().map(|c| Card { c, here: c.id == self.here.id, best: store::get(c.records).get("lap").num() }).collect(); self.ui.circuits(&l); }
                Act::Fly(i) => if CIRCUITS[i].id == self.here.id { self.back() } else { self.audio.hush(0.25); self.cut(Swap::Leave(i)) },
                Act::Help => { self.from = self.st; self.st = St::Help; self.ui.help(); } Act::Settings => { self.from = self.st; self.settings(0); } Act::Resume => self.resume(), Act::Quit => { self.audio.duck(false); self.cut(Swap::Title); } Act::Title => self.cut(Swap::Title), Act::Harder => { self.set.level = (self.set.level + 1).min(2); self.save(); self.cut(Swap::Start); } Act::Back => {}
            } }
        }
    }
    fn turn(&mut self, k: Knob, d: i32) {
        let go = |v: usize, n: usize| (v as i32 + d).rem_euclid(n as i32) as usize; let lin = |v: i32| (v + d).clamp(0, 10); let sel = self.ui.sel; if k != Knob::Pilot { self.audio.ui("turn"); } let s = &mut self.set;
        match k {
            Knob::Ship => s.ship = go(s.ship, SHIPS.len()), Knob::Pilot => s.pilot = Some(go(s.who(), PILOTS.len())), Knob::Level => s.level = go(s.level, 3), Knob::Laps => s.laps = LAPS[go(LAPS.iter().position(|l| *l == s.laps).unwrap_or(1), 4)],
            Knob::Quality => { let i = TIERS.iter().position(|t| *t == s.quality).map_or(0, |i| i + 1); s.quality = match go(i, 5) { 0 => "auto", i => TIERS[i - 1] }.into(); self.p.dynamic = 1.; }
            Knob::Blur => s.blur = go(s.blur, 3), Knob::Shake => s.shake = go(s.shake, 3), Knob::Assist => s.assist = go(s.assist, 3), Knob::Music => s.music = lin(s.music), Knob::Sfx => s.sfx = lin(s.sfx), Knob::Voice => s.voice = lin(s.voice),
        }
        self.save(); if self.st == St::Garage { if matches!(k, Knob::Ship | Knob::Pilot) { self.park(true); } self.garage_ui(sel); if k == Knob::Pilot { self.audio.ui("move"); self.audio.greet(self.set.who()); } } else { self.apply(); self.settings(sel); if k == Knob::Voice { self.audio.greet(self.set.who()); } }
    }
    // ---- race events: messages, coaching, sound
    fn heard(&mut self, n: Note) {
        let live = self.st == St::Race; let me = self.race.player; let eye = self.p.cam.pos; match n {
            Note::Ev(i, e) => self.event(i, e),
            Note::Clank(d, k) => if self.st != St::Title { self.audio.clank(k / (1. + (d / 22.).powi(2)), k.min(1.)) },
            Note::Blow { d, craft, me: mine, wet, high } => {
                if d < 220. && self.st != St::Title { self.audio.blast(1.2 / (1. + (d / 45.).powi(2)), (d / 700.).min(0.12), mine, wet, high); } if !live || self.race.auto.is_some() { return; }
                if mine { self.slow = 0.; self.slowmo(1.25, 0.20); self.input.rumble(1., 1., 700.); } else if self.foe == Some(craft) && craft != me && d < 70. { self.foe = None; self.slowmo(0.40, 0.34); self.input.rumble(0.8, 1., 300.); }
            }
            Note::Bail { p, space, me: mine } => if live || self.st == St::Results { let d = eye.dist(p); self.audio.eject(1. / (1. + (d / 34.).powi(2)), 0., if space { Some(true) } else if mine { Some(false) } else { None }); },
        }
    }
    fn event(&mut self, i: usize, e: Ev) {
        let (me, auto) = (self.race.player, self.race.auto.is_some()); let c = &self.race.craft[i]; let mine = i == me && (!auto || c.finished); let live = self.st == St::Race; self.audio.event(&self.race, i, &e, mine); if let Ev::Tell(s) = e { if live && !auto { self.ui.danger(s); } } if !mine || !live { return; } if e == Ev::Finish { return self.finish(); } if c.finished { return; }
        let ui = &mut self.ui; let name = |i: usize| self.race.craft[i].name; let soon = "Back in a moment"; const RED: &str = "#ff7a66"; let speed = c.speed;
        match &e {
            Ev::Launch(1) => ui.say("Perfect launch", "", ""), Ev::Launch(-1) => ui.say("Flooded", "Open the throttle later", ""), Ev::Slipkick(v) => ui.say(if *v >= 1. { "Full slide kick" } else { "Slide kick" }, "", ""), Ev::Surge(true) => ui.say("Chained surge", "", ""), Ev::Clean => ui.say("Clean landing", "", ""),
            Ev::Slam { who, spin, counter, dmg, .. } => { ui.dealt(*who, *dmg); if self.race.craft[*who].dead <= 0. { ui.say("", &format!("{} {}", if *counter { "Turned it back on" } else if *spin { "Spun into" } else { "Rammed" }, name(*who)), ""); } }
            Ev::Slammed { who, spin, .. } => ui.say("", &format!("{} {}", name(*who), if *spin { "spun into you" } else { "rammed you" }), ""), Ev::Kod(w) => ui.say(&format!("{} is out", name(*w)), "A third of your hull back", "#ffb45e"), Ev::Ko(w) => ui.say("Knocked out", &w.map_or(soon.into(), |w| format!("by {}. {soon}", name(w))), RED),
            Ev::Full => ui.say("", "Hull full", "#6df0b0"), Ev::Wreck => ui.say("Wrecked", soon, RED), Ev::Fall => ui.say("Overboard", soon, RED), Ev::Deny => ui.say("", "Not enough hull to surge", ""), _ => {}
        }
        // the blow lands, time catches its breath; the long slow look comes when it goes up (Note::Blow)
        let r = |a: f64, b: f64, ms: f64| self.input.rumble(a, b, ms); match &e { Ev::Splash(false, _) if speed > 110. => r(1., 1., 420.), Ev::Wall(v) => r((v / 30.).min(1.), 0.4, 160.), Ev::Surge(_) => r(0.5, 0.8, 260.), Ev::Pad(_) => r(0.7, 0.9, 240.), Ev::Slam { .. } | Ev::Slammed { .. } => r(0.9, 0.7, 200.), Ev::Kod(_) | Ev::Ko(_) => r(1., 1., 480.), Ev::Strip(true) => r(0.12, 0.35, 320.), Ev::Land(v) => r(*v, 0.3, 180.), Ev::Bump(_) => r(0.3, 0.3, 90.), _ => {} }
        match e {
            Ev::Slam { .. } => { self.see("hit"); self.slowmo(0.05, 0.12); } Ev::Kod(w) => { self.slowmo(0.09, 0.10); self.foe = Some(w); } Ev::Ko(_) | Ev::Wreck => self.slowmo(0.13, 0.07),
            Ev::Lap(n) => { let l = *self.race.me().laps.last().unwrap_or(&0.); if n < 2 || l <= 0. { return; } let pb = self.lap_done(l); let t = fmt(l) + if pb { "  best lap" } else { "" }; self.ui.say(&if n == self.race.laps { "Final lap".into() } else { format!("Lap {n}") }, &t, ""); self.cum.clear(); self.ghost_rec.clear(); }
            _ => {}
        }
    }
    /// a lap of that long: is it the best so far? Then it is kept
    fn lap_done(&mut self, l: f64) -> bool { let pb = self.rec.lap.is_none_or(|b| l < b); if pb { self.rec.lap = Some(l); self.rec.cum = self.cum.clone(); self.rec.ship = self.race.me().spec.id.into(); self.rec.save(self.here.records); self.keep_ghost(); } pb }
    /// time drops to k and climbs back over d seconds
    fn slowmo(&mut self, d: f64, k: f64) { if d >= self.slow { self.slow = d; self.slow0 = d; self.slow_k = k; } }
    fn finish(&mut self) {
        let l = *self.race.me().laps.last().unwrap_or(&f64::INFINITY); self.lap_done(l); let t = self.race.me().finish_time; let k = format!("{}{}", if self.trial { "t".into() } else { format!("r{}", self.set.level) }, self.race.laps); self.old_rec = self.rec.best(&k); self.new_rec = self.old_rec.is_none_or(|o| t < o);
        if self.new_rec { self.rec.race.retain(|r| r.0 != k); self.rec.race.push((k, t)); self.rec.save(self.here.records); } self.done_t = 0.001; self.ui.show(""); self.fin_place = self.race.me().place; self.audio.event(&self.race, self.race.player, &Ev::FinishLine(self.fin_place), true);
    }
    fn results(&mut self) {
        self.st = St::Results; let (r, me) = (&self.race, self.race.me()); let next = (CIRCUITS.iter().position(|c| c.id == self.here.id).unwrap() + 1) % CIRCUITS.len(); let mut items = vec![item("Race again", Act::Start), item("Change craft", Act::Garage), item(CIRCUITS[next].name, Act::Fly(next)), item("Title", Act::Title)]; let best = me.laps.iter().copied().fold(f64::INFINITY, f64::min); let record = |s: String| if self.new_rec { format!(". {s}") } else { String::new() };
        if self.trial {
            let rows: Vec<Row> = me.laps.iter().enumerate().map(|(i, x)| Row { me: *x == best, c: vec![String::new(), format!("Lap {}", i + 1), String::new(), fmt(*x), if *x == best { String::new() } else { format!("+{:.3}", x - best) }] }).collect();
            let sub = format!("{} laps. Best lap {}{}", r.laps, fmt(best), if self.new_rec { record(format!("Your fastest {}-lap trial", r.laps)) } else { format!(". Your record {}", fmt(self.old_rec.unwrap_or(f64::INFINITY))) }); self.ui.results("", &fmt(me.finish_time), &sub, true, &rows, items);
        } else {
            let len = r.laps as f64 * self.track.length; let t = |c: &sim::Craft| if c.out { 1e6 - c.prog } else if c.finished { c.finish_time } else { r.time + (len - c.prog).max(0.05) / 150. }; let mut all: Vec<&sim::Craft> = r.craft.iter().collect(); all.sort_by(|a, b| t(a).total_cmp(&t(b))); let t0 = t(all[0]); let mut c = self.fin_place - 1; if let Some(i) = all.iter().position(|c| c.is_player) { c = i; } let place = c + 1;
            if self.fin_place == 1 && self.set.level < 2 && all.len() > 1 && t(all[1]) - t0 > 1.2 { items.insert(1, item(&format!("Race the {} field", LEVELS[self.set.level + 1]), Act::Harder)); }
            let nth = ["", "First", "Second", "Third", "Fourth", "Fifth", "Sixth", "Seventh", "Eighth", "Ninth", "Tenth", "Eleventh", "Twelfth"]; let kos = match me.kos { 0 => String::new(), 1 => ". 1 knock-out".into(), k => format!(". {k} knock-outs") };
            let sub = format!("{}. Best lap {}{kos}{}", fmt(me.finish_time), fmt(best), record(format!("Your fastest {}-lap race against the {} field", r.laps, LEVELS[self.set.level])));
            let rows: Vec<Row> = all.iter().enumerate().map(|(i, c)| Row { me: c.is_player, c: vec![(i + 1).to_string(), if c.is_player { format!("You, {}", PILOTS[c.pilot].name) } else { c.name.into() }, c.spec.name.into(), if c.laps.is_empty() { "–".into() } else { fmt(c.laps.iter().copied().fold(f64::INFINITY, f64::min)) }, if c.out { "Out".into() } else if i > 0 { format!("+{:.2}", t(c) - t0) } else { fmt(t0) }] }).collect(); self.ui.results(&place.to_string(), nth.get(place).copied().unwrap_or("Finished"), &sub, false, &rows, items);
        }
    }
    // ---- ghost of the best lap, time trial only
    fn setup_ghost(&mut self) {
        if let Some((o, _)) = self.ghost.take() { o.remove(&mut self.g); } self.next_ghost = false; if !self.trial { return; } let j = store::get(self.here.ghost); let d = j.get("d").nums(); let ship = SHIPS.iter().position(|s| s.id == j.get("ship").str()); if let Some(ship) = ship { if d.len() > 60 { self.ghost = Some((Ghost::new(&mut self.g, &self.p, &self.stage, ship), d)); } }
    }
    fn show_ghost(&mut self) {
        let (lap, fin, t) = { let q = self.race.me(); (q.lap, q.finished, self.race.time - q.lap_start) }; if self.next_ghost && lap > 0 && t < 1. { self.setup_ghost(); } if let Some((o, d)) = &mut self.ghost { o.update(&mut self.g, d, GSTEP, if lap > 0 && !fin { t } else { -1. }, &self.track, &self.p.cam, self.stage.time); }
    }
    fn keep_ghost(&mut self) { if self.trial && self.ghost_rec.len() > 20 { let d = self.ghost_rec.iter().map(|x| J::from((x * 100.).round() / 100.)).collect(); store::set(self.here.ghost, &J::obj([("ship", J::from(self.race.me().spec.id)), ("d", J::Arr(d))])); self.next_ghost = true; } }
    // ---- input
    fn controls(&mut self) {
        if self.input.hidden() && self.st == St::Race && self.race.auto.is_none() { self.pause(); } let mut c = self.input.poll(); let racing = self.st == St::Race && self.race.auto.is_none(); let taps = self.input.taps(); let grid = self.race.time < 0.;
        if self.input.touching() && grid { c.thrust = if self.input.revving() { 1. } else { c.key_thrust }; } self.input.capture(racing);
        for t in taps { match t {
            Tap::Any => if self.st == St::Intro { self.skip = true; if self.input.touching() { self.ui.id("touch").cls("on", true); } } else if racing { self.ui.id("touch").cls("on", self.input.touching()); },
            Tap::Pause => self.pause(), _ if !racing => {} Tap::Surge => if !grid { self.edges.surge = true; }, Tap::Attack => self.edges.attack = true, Tap::Left | Tap::Right => { let d = if t == Tap::Left { -1. } else { 1. }; if self.input.twice(t) && self.beside(d) { self.edges.shunt = d; } }
        } }
        if racing {
            if c.has(a::SURGE) { self.edges.surge = true; } let ram = if c.has(a::RAM_R) { 1. } else { 0. } - if c.has(a::RAM_L) { 1. } else { 0. }; if ram != 0. { self.edges.shunt = ram; } else if c.tap != 0. && self.beside(c.tap) { self.edges.shunt = c.tap; } if c.has(a::ATTACK) { self.edges.attack = true; } if c.has(a::SPIN) { self.edges.spin = true; }
            if c.has(a::VIEW) { self.chase.mode = (self.chase.mode + 1) % 3; } if c.has(a::PAUSE) { self.pause(); }
        } else if self.st == St::Intro || self.st == St::Race { if c.hit != 0 { self.skip = true; } self.ui.poll(); }
        else {
            for m in self.ui.poll() { self.cmd(m); }
            if self.pend.is_none() { for (m, k) in [(a::UP, Key::Up), (a::DN, Key::Dn), (a::LF, Key::Lf), (a::RT, Key::Rt), (a::OK, Key::Ok)] { if c.has(m) { if let Some(m) = self.ui.key(k) { self.cmd(m); } } } if c.has(a::ESC) || c.has(a::PAUSE) && self.st == St::Pause { self.back(); } }
        }
        self.ctl = c;
    }
    /// is there a rival within reach on that side?
    fn beside(&self, d: f64) -> bool { let (p, t) = (self.race.me(), &self.track); self.race.craft.iter().any(|c| { if c.id == p.id || c.dead > 0. { return false; } let u = t.across(c.u, p.u, p.s) * d; u > 0. && u < 13. && t.delta(p.s, c.s).abs() < 9. }) }
    // ---- coaching: each hint appears until the player has done the thing, but for no more than ten seconds of a race
    fn coach(&mut self) {
        let [th, ab, su, dn, at] = if self.input.last() == Last::Pad { ["A", "LB / RB", "X", "stick back", "B"] } else if self.input.touching() { ["Surge", "◄ or ►", "Surge", "Pad down", "Attack"] } else { ["↑", "Q / E", "Space", "↓", "F"] }; let (r, k) = (&self.race, &self.set); let (p, tr, cd) = (r.me(), &self.track, r.time); let bend = |d: f64| tr.frame(tr.wrap(p.s + d)).k.abs(); let mut h = String::new(); let mut hn = ""; let past = |n: &str| k.seen(n) || HINTS.iter().position(|x| *x == n).is_some_and(|i| self.said[i] > 10.);
        if cd < -0.2 && !past("launch") { hn = "launch"; h = format!("Hold <b>{th}</b> when light 4 comes on"); } else if cd > 0. {
            if p.air_time > 0.3 && !past("land") { hn = "land"; h = format!("<b>{dn}</b> lifts the nose. Let it fall before you touch down"); } else if !past("slide") && tr.section(p.s) != 0 && bend(60.) > 0.004 { hn = "slide"; h = format!("Hold <b>{ab}</b> on the inside of the bend, then let go"); }
            else if !past("surge") && p.lap >= 1 && p.speed > 120. && bend(80.) < 0.002 && p.prog > 1200. { hn = "surge"; h = format!("<b>{su}</b> gives a burst of speed. It costs hull"); } else if !past("repair") && p.dead <= 0. && p.hull < p.spec.hull * 0.5 { hn = "repair"; h = "Green strips repair the hull".into(); }
            else if !past("hit") && cd > 6. && p.dead <= 0. && p.shunt_cool <= 0. && !self.trial && r.craft.iter().any(|o| o.id != p.id && o.dead <= 0. && tr.delta(o.s, p.s).abs() < 7. && tr.across(o.u, p.u, p.s).abs() < 8.) { hn = "hit"; h = format!("<b>{at}</b> rams whoever is beside you"); }
        }
        let done = [(p.kick > 0.9 && p.kick_pow > 0., "slide"), (p.surge_t > 1., "surge"), (p.charging > 0.5, "repair"), (cd > 0.1 && cd < 0.3 && p.kick > 0.5, "launch"), (p.land_q > 0.5 && p.kick > 0.5, "land")]; let show = self.st == St::Race && !p.finished; if show { if let Some(i) = HINTS.iter().position(|x| *x == hn) { self.said[i] += (cd - self.said_at).clamp(0., 0.1); } } self.said_at = cd; for (d, n) in done { if d { self.see(n); } } self.ui.tip(if show { &h } else { "" });
    }
    // ---- cameras for menus
    fn shots(&mut self, dt: f64) {
        self.shot_t += dt; loop {
            let t = self.shot_t; let lead = self.stage.fleet[self.race.order[0]].vis; let me = self.stage.fleet[self.race.player].vis; let (w, h) = window_size(); let wide = w > h; let cam = &mut self.p.cam;
            let long = if self.shot == 0 {
                self.at = Some(me.s); let (q, f) = (me.up, me.fwd); let r = f.cross(q); let at = |x: f64, y: f64, z: f64| me.pos + r * x + q * y + f * z; let (s, d) = ((t * 0.23).sin(), 1. + 0.10 * (t * 0.31).cos()); cam.pos = at((3.3 + 0.5 * s) * d, 1.0 + 0.14 * (t * 0.37).sin(), (6.5 - 0.35 * s) * d * if wide { 1. } else { 1.25 }); cam.up = q;
                cam.look_at(at(if wide { 2.0 } else { 0.1 }, if wide { 0.86 } else { 3.55 }, if wide { 0.1 } else { 0. })); cam.fov = if wide { 41. } else { 58. }; Some(11.)
            } else { self.w.sight(self.shot - 1, t, cam, &lead).map(|(l, s)| { self.at = Some(s.unwrap_or(lead.s)); l }) };
            match long { Some(l) if t <= l => return, Some(_) => self.shot += 1, None => self.shot = 0 } self.shot_t = 0.; self.p.first = true;
        }
    }
    /// two looks at the grid before the lights
    fn intro_cam(&mut self) -> bool {
        let tr = &self.track; let mut a = 0.; for (i, l) in [3.0, 2.6].into_iter().enumerate() { if self.t < a + l {
            if self.ishot != i as i32 { self.ishot = i as i32; self.p.first = true; } let u = (self.t - a) / l; let cam = &mut self.p.cam; let at = |s: f64, u: f64| tr.surface(tr.wrap(s), u).p; cam.up = UP;
            if i == 0 { let f = at(tr.start - 128. + u * 34., -5.); cam.pos = f + v3(0., 21. - u * 6., 0.); cam.look_at(at(tr.start + 90., 2.) + v3(0., 9., 0.)); cam.fov = 46.; } else { let f = at(tr.start - 6. - u * 46., 11. - u * 2.); cam.pos = f + v3(5., 1.5 + u * 0.7, 0.); cam.look_at(at(tr.start - 52. - u * 46., 0.) + v3(0., 1.4, 0.)); cam.fov = 40.; } return true;
        } a += l; } false
    }
    /// shift the picture inside its frame: x, y as shares of its width and height
    fn offset(&mut self, x: f64, y: f64) { let (w, h) = window_size(); let a = h / w; self.p.cam.view = Some([1000., 1000. * a, x * 1000., y * 1000. * a, 1000., 1000. * a]); }

    pub fn frame(&mut self, dt: f64) {
        if self.g.gpu.bad.get() && !self.gone && !matches!(self.st, St::Race | St::Pause | St::Results) { self.gone = true; older(); return; }
        if self.gone { return; } if self.input.resized() { self.resize(); } self.at = None; self.stage.riding = matches!(self.st, St::Race | St::Pause) || (self.st != St::Title && self.from == St::Pause); if !self.unseen { self.controls(); }
        if let Some(s) = self.pend { if self.veil >= 0.999 { if s == Swap::Start && self.dark() { return; } self.pend = None; self.swap(s); if self.gone { return; } } } self.veil += (self.veil_to - self.veil).clamp(-dt * 4.2, dt * 4.2); if !self.unseen { self.ui.fade(smooth(self.veil)); }
        let real = dt; let mut dt = dt; let st = self.st; let paused = self.from == St::Pause && matches!(st, St::Help | St::Settings); let frozen = st == St::Pause || paused; self.p.ss = if matches!(st, St::Garage | St::Intro | St::Results | St::Title) { 1.25 } else { 1. }; /* these stand still enough to be looked at closely, and leave time for it */
        self.t += dt; if self.slow > 0. && !frozen { self.slow -= dt; let w = (self.slow / self.slow0).max(0.); dt *= self.slow_k + (1. - self.slow_k) * (1. - (w * 1.8).min(1.)); } let sdt = if frozen { 0. } else { dt }; let parked = matches!(st, St::Garage | St::Intro);
        if !frozen && !parked { let (c, e) = (self.ctl, &mut self.edges); let mut drive = |r: &mut Race, _first: bool| { if r.auto.is_some() { return; } let q = r.me_mut(); let air = q.air_time > 0.1; let e = std::mem::take(e); q.inp = sim::Input { steer: c.steer, thrust: c.thrust, brake: if air { 0. } else { c.brake }, ab_l: c.ab_l, ab_r: c.ab_r, surge: e.surge, shunt: e.shunt, spin: e.spin, attack: e.attack, pitch: c.pitch }; }; self.stage.tick(&mut self.race, dt, &mut drive); }
        if st == St::Garage { self.race.time = -9.; self.race.step_by(DT); self.race.me_mut().thrust_vis = 0.12; }
        let me = self.race.player; self.stage.see(&mut self.g, &self.race, &self.p.cam); let vis: Vis = self.stage.fleet[me].vis;
        if st == St::Garage { // the craft stands in the middle of whatever room the figures and the pilot leave
            let s = 0.55 + (self.t * 0.22).sin() * 0.55; let [l, r, hi, lo] = self.ui.room(); let (w, h) = window_size(); let (up, asp) = (h > w, h / w); let room = (r - l).max(0.2); self.offset(0.5 - (l + r) / 2. - if up { 0. } else { 0.010 }, 0.5 - if up { (hi + lo) * 0.5 } else { hi * 0.40 + lo * 0.60 }); CineCam::orbit(&mut self.p.cam, &vis, 0.42 + s * 0.62, if up { 11.4 * asp.min(2.) } else { 7.9 / room }, 1.9 + 0.5 * (self.t * 0.17).sin(), 36., 0., 0.55);
        } else { self.p.cam.view = None; }
        if st == St::Intro && (!self.intro_cam() || self.skip && self.t > 0.3) && self.t > 0.1 { self.skip = false; self.ishot = -1; self.begin_grid(); }
        if self.st == St::Race || frozen {
            if !frozen || !self.held {
                self.chase.jolt = self.chase.jolt.max(self.stage.quake); self.stage.quake = 0.; let grave = self.stage.grave; let time = self.race.time; let q = self.race.me(); self.chase.update(&mut self.p.cam, &self.track, q, &vis, if sdt > 0. { sdt } else { 1e-4 }, self.ctl.back, grave.as_ref());
                if time < -1.0 && !q.finished { let k = smooth((time + 3.6) / 2.5); let c = &mut self.p.cam; let (p, r, f) = (c.pos, c.q, c.fov); CineCam::orbit(c, &vis, 2.35 + k * 0.7, 7.2, 1.3 + k * 1.4, 46., 1.5, 0.6); c.pos = c.pos.lerp(p, k); c.q = c.q.slerp(r, k); c.fov += (f - c.fov) * k; }
            } self.held = frozen;
        } else if matches!(st, St::Title | St::Circuits) || matches!(st, St::Help | St::Settings) && self.from == St::Title { self.shots(dt); }
        if self.done_t > 0. { self.done_t += dt; let w = self.done_t; self.offset(-0.245 * smooth((w - 1.6) / 1.8), 0.); CineCam::orbit(&mut self.p.cam, &vis, 0.75 + w * 0.16, 9.4 + (w * 0.4).min(2.2), 2.5, 48., 0., 0.6); { /* inside the rails: from beyond them one would look over a white wall */ let f = self.track.frame(self.track.wrap(self.race.me().s)); let c = &mut self.p.cam; let u = (c.pos - f.p).dot(f.r); let far = u.abs() - (f.hw - 1.8); if far > 0. { c.pos = c.pos.mad(f.r, -far * u.signum()).mad(f.u, far * 0.12); c.look_at(vis.pos + vis.up * 0.5); } } if w > 2.6 && self.st == St::Race { self.results(); } }
        { let on = self.done_t > 0. && self.ui.showing("results"); let left = if self.here.dry { 3.7 } else { 3.0 }; let t = match st { St::Title | St::Circuits => [left, 0.74, 0., 1.], St::Help | St::Settings if !paused => [left, 0.74, 0., 1.], St::Garage => [3.3, 0.60, 2.4, 0.40], St::Intro => [1.2, 0.62, 2.1, 0.50], _ if on => [4.4, 0.90, 0., 1.], _ => [0., 1., 0., 1.] }; let (q, k) = (&mut self.p.scrim, damp(6., real)); for i in [0, 2] { if t[i] > 0. { q[i + 1] = t[i + 1]; } q[i] += (t[i] - q[i]) * k; if q[i] < 0.01 { q[i] = 0.; } } }
        let auto = self.race.auto.is_some(); self.stage.near_fade = if self.st == St::Race && !auto && self.done_t == 0. { if self.chase.mode == 1 { 0.32 } else { 1. } } else { 0. }; self.p.cam.project(); self.p.cam.place(); self.stage.update(&mut self.g, &mut self.p, &mut *self.w, &mut self.race, sdt); for n in std::mem::take(&mut self.stage.notes) { if !self.unseen { self.heard(n); } }
        let q = self.race.me(); let (fin, y, wet, speed) = (q.finished, q.pos.y, q.wet, q.speed); self.p.lens[0] = if st == St::Race { 1. + (speed / 168. - 1.).max(0.) * 2.2 + q.hit * 4. } else { 0.6 }; let low = q.hull < q.spec.hull * 0.22 && q.dead <= 0.;
        let hurt = if st == St::Race { (q.hit * 0.8).max(if low { 0.28 + 0.16 * (self.t * 9.).sin() } else { 0. }).max(if q.dead > 0. { 0.5 } else { 0. }) } else { 0. }; if self.st == St::Race && !fin && !auto && !self.unseen { self.race_hud(real); } else if !self.unseen { self.ui.calm(); } if !self.unseen { self.ui.hurt(hurt); }
        let time = self.race.time; let lamps = if time > 6. { [0., 0.] } else { [if time < 0. { ((time + 3.0) / 0.6).floor().max(-1.) + 1. } else { 5. }, if (0. ..4.).contains(&time) { 1. } else { 0. }] }; self.g.put(SH, "uLights", &lamps); if auto { if let Some((o, _)) = &self.ghost { o.hide(&mut self.g); } }
        for d in self.w.strikes() { if matches!(self.st, St::Race | St::Title) && !self.unseen { let race = self.st == St::Race; self.audio.thunder(d * if race { 1. } else { 3. }); if race && d < 260. { self.input.rumble(0.25, 0.1, 260.); } } }
        let at = self.at.unwrap_or(vis.s); self.g.stats = Stats::default(); self.g.pump(); let focus = self.stage.fleet[me].pos; if !self.blind { self.p.render(&mut self.g, &mut *self.w, dt.max(1e-3), self.stage.time, focus, at); } if self.unseen { return; }
        let up = matches!(self.st, St::Race | St::Pause); let space = if up && !self.here.dry { 1. - (-(orbit::altitude(&self.g.u, y) / 1000. - 2.).max(0.) / 13.).exp() } else { 0. }; let vis: Vec<Vis> = self.stage.fleet.iter().map(|f| f.vis).collect(); let inside = self.w.here(self.race.me().s).inside;
        self.audio.update(dt, &Now { state: match self.st { St::Title => Heard::Title, St::Garage => Heard::Garage, St::Intro => Heard::Intro, St::Race => Heard::Race, St::Results => Heard::Results, _ => Heard::Other }, hoops: self.w.hoops(), glass: self.stage.fleet[self.race.player].glass.as_ref().map(|q| q.k), race: &self.race, cam: &self.p.cam, vis: &vis, track: &self.track, cloud: self.w.fog(y), dry: self.here.dry, inside, frozen, under: if wet { 1. } else { 0. }, space });
    }
    fn race_hud(&mut self, dt: f64) {
        if self.trial { self.show_ghost(); } self.ui.hud(&self.race, &self.p.cam, self.rec.lap, dt, self.trial); let p = self.race.me(); let (s, y, lap, prog, start, uh) = (p.s, p.pos.y, p.lap, p.prog, p.lap_start, [p.s, p.u, p.h]); let time = self.race.time; if !self.here.dry { self.ui.height(orbit::altitude(&self.g.u, y)); }
        if let Some(n) = self.ui.lights(time) { let k = if time >= 0. { 9 } else { n }; if k != self.lit { if k > 0 { self.audio.event(&self.race, self.race.player, &if k == 9 { Ev::Green } else { Ev::Light(k) }, true); } self.lit = k; } }
        let sec = self.track.section(s); if time > 1. && sec != self.last_sec { if self.last_sec != usize::MAX { self.ui.section(&self.track.sections[sec].0); self.splits(); } self.last_sec = sec; } if time < 0. { return self.coach(); }
        let len = self.track.length; let b = ((prog - (lap as f64 - 1.) * len) / len * 64.).floor(); if lap > 0 && (0. ..64.).contains(&b) { let b = b as usize; if self.cum.len() <= b { self.cum.resize(b + 1, None); } if self.cum[b].is_none() { self.cum[b] = Some(time - start); } } if self.trial && lap > 0 { while (self.ghost_rec.len() / 3) as f64 * GSTEP <= time - start && self.ghost_rec.len() < 9000 { self.ghost_rec.extend(uh); } } self.coach();
    }
    fn splits(&mut self) { let b = self.cum.len(); if b > 4 { if let (Some(Some(o)), Some(n)) = (self.rec.cum.get(b - 1), self.cum[b - 1]) { self.ui.delta(Some(n - o)); } } }
    /// hold the frame rate by trading resolution, slowly and without hunting
    pub fn pace(&mut self, ms: f64) {
        if !matches!(self.st, St::Race | St::Title) { return; } let f = &mut self.ft; f.push(ms); if f.len() < 75 { return; } f.sort_by(f64::total_cmp); let m = f[2..70].iter().sum::<f64>() / 68.; f.clear();     // the mean, not the median: one late frame in three is a stutter a median never sees
        let p = &mut self.p; let goal = 17.6; self.hold = (self.hold - 1).max(0); if m > goal * 1.12 && p.dynamic > 0.5 { p.dynamic = (p.dynamic * (goal / m).sqrt().mul_add(0.98, 0.).max(0.78)).max(0.5); self.hold = if self.raised { 40 } else { 6 }; self.raised = false; } else if m < goal && p.dynamic < 1. && self.hold == 0 { p.dynamic = (p.dynamic * 1.08).min(1.); self.raised = true; self.hold = 5; }
        else if p.dynamic <= 0.52 && m > goal * 1.5 && self.set.quality == "auto" && self.auto != "low" { self.auto = TIERS[TIERS.iter().position(|t| *t == self.auto).unwrap_or(1).max(1) - 1]; p.dynamic = 0.8; self.apply(); }
    }
    pub fn ready(&self) -> bool { self.st != St::Boot }
}
pub fn tier_of(n: &str) -> &'static str { TIERS.iter().find(|t| **t == n).unwrap_or(&"medium") }
/// the circuit this page flies: the address wins, then whichever the player last chose
pub fn here() -> &'static Circuit {
    let l = web_sys::window().unwrap().location(); let q = l.search().unwrap_or_default(); let id = q.trim_start_matches('?').split('&').find_map(|p| p.strip_prefix("track=")).map(String::from).unwrap_or_else(|| store::get("circuit").str().into()); CIRCUITS.iter().find(|c| c.id == id).unwrap_or(&CIRCUITS[0])
}
/// this browser cannot draw all of the game: hand over to the older version, on WebGL 2
fn older() { let l = web_sys::window().unwrap().location(); let _ = l.replace(&format!("classic/{}", l.search().unwrap_or_default())); }
/// remember c and load the page anew with it: each world has its own rock, sky and light, and only one is ever loaded
fn fly_to(c: &Circuit) {
    store::set("circuit", &J::from(c.id)); let l = web_sys::window().unwrap().location(); let kept = store::get("circuit").str() == c.id; let href = l.href().unwrap_or_default(); let (path, q) = href.split('#').next().unwrap().split_once('?').unwrap_or((href.split('#').next().unwrap(), "")); let mut l2: Vec<String> = q.split('&').filter(|p| !p.is_empty() && !p.starts_with("track=")).map(String::from).collect(); if !kept { l2.push(format!("track={}", c.id)); }
    let to = if l2.is_empty() { path.to_string() } else { format!("{path}?{}", l2.join("&")) }; let _ = if to == href { l.reload() } else { l.assign(&to) };
}
