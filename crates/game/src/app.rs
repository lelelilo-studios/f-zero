//! Boot: the loading screen, the world, the first picture; then the loop, and what the title could do without.
use crate::audio::Audio;
use crate::game::{self, Game, Settings};
use crate::gfx::*;
use crate::js::*;
use crate::load::*;
use crate::pipeline::*;
use crate::stage::Stage;
use crate::ui::Ui;
use crate::world;
use sim::{Line, Track};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use wasm_bindgen::prelude::*;

thread_local!(static GAME: RefCell<Option<Game>> = const { RefCell::new(None) });
/// the game, for whoever asks from outside: the loop, the test tools
pub fn with<T>(f: impl FnOnce(&mut Game) -> T) -> Option<T> { GAME.with(|g| g.try_borrow_mut().ok().and_then(|mut g| g.as_mut().map(f))) }

/// Load everything and show the title. Fails with a sentence for the player. q: what the address asks for (`q=low`, `manual`: the pictures are asked for one by one, by the test tools). build: which build this is, so that the shaders are of the same one
#[wasm_bindgen]
pub async fn play(q: String, build: Option<String>) -> Result<(), JsValue> {
    std::panic::set_hook(Box::new(|i| { web_sys::console::error_1(&i.to_string().into()); if let Some(b) = web_sys::window().and_then(|w| w.document()).and_then(|d| d.body()) { let _ = b.dataset().set("err", &i.to_string()); } })); let ask = |k: &str| q.split('&').find_map(|p| if p == k { Some("") } else { p.strip_prefix(k)?.strip_prefix('=') });
    let t0 = now(); let ui = Ui::new(); ui.boot(0.); let here = game::here(); let set = Settings::load(); let canvas: web_sys::HtmlCanvasElement = crate::ui::doc().get_element_by_id("c").unwrap().unchecked_into(); let (w, h) = crate::ui::window_size(); canvas.set_width(w.max(1.) as u32); canvas.set_height(h.max(1.) as u32);
    let gpu = crate::gpu::open(&canvas, std::mem::size_of::<crate::frame::U>() as u32, ask("plain").is_some()).await?; let mut g = Gfx::new(gpu); let auto = game::tier_of(ask("q").unwrap_or_else(|| guess(&g.gpu.card))); let tier = set.tier(auto); let l = Loader::default(); g.gpu.small = ask("small").is_some() || fingers(); l.small(g.gpu.small); l.expect(if here.dry { 9.6e6 } else { 14.2e6 }); let audio = Audio::new(); audio.circuit(here.dry);
    let r = wait(call1(&web_sys::window().unwrap(), "fetch", &format!("pkg/{}.shaders{}", here.id, build.map_or(String::new(), |b| format!("?v={b}"))).into())).await?; let b = js_sys::Uint8Array::new(&wait(call0(&r, "arrayBuffer")).await?).to_vec(); g.gpu.pack(&inflate(&b)); world::defaults(&mut g); world::noise(&mut g); let mut p = Pipeline::new(&mut g, quality(tier)); p.size(&mut g, canvas.width(), canvas.height());
    let bar = { let (l, on) = (l.clone(), Rc::new(std::cell::Cell::new(true))); let o = on.clone(); wasm_bindgen_futures::spawn_local(async move { while o.get() { boot(l.progress() * 0.84); breath().await; } }); on };
    let track = Arc::new(Track::parse(std::str::from_utf8(&l.bytes(if here.dry { "ochra/track.json" } else { "track.json" }, false).await?).unwrap())?); let line = Arc::new(Line::new(&track)); let who = set.who();
    let w: Box<dyn World> = if ask("bare").is_some() { Box::new(Nowhere) } else { world::load(&mut g, &mut p, &l, here, &track, &line).await? }; let stage = Stage::load(&mut g, &mut p, &l, &track, here.dry, who).await?; let s = g.scene; p.warm(&mut g, s, false);
    while !(g.settled() && l.done()) { g.pump(); if let Some(e) = l.failed() { bar.set(false); return Err(e.into()); } bar.set(false); ui.boot(0.84 * l.progress() + 0.14 * g.gpu.built()); breath().await; } bar.set(false); g.pump(); g.run_bakes(); log(&format!("ready after {:.0} ms on {}", now() - t0, g.gpu.card));
    let mut m = Game::new(g, p, w, stage, ui, audio, here, track, line, set, auto); m.title(0); m.frame(1. / 60.); m.ui.boot(0.99); breath().await; let s = m.g.scene; m.p.warm(&mut m.g, s, false); while !m.g.settled() { breath().await; } m.title(0); m.frame(1. / 60.); m.ui.boot(1.); m.ui.boot_done();
    if ask("quick").is_none() { m.first = Some((if here.dry { vec![200., 1300., 1900., 3300., 4400., 5250., 6100., 6800., 8300., 9500., 10800., 13400., 14100.] } else { vec![200., 1500., 2800., 4300., 6380., 7500., 8350., 10250., 12100., 18000., 21200., 24720.] }, 0)); } m.audio.load("title"); GAME.with(|x| *x.borrow_mut() = Some(m));
    if ask("manual").is_none() { run(ask("nopace").is_none()); }
    // the title is up. Now what it could do without: the shaders of the rest of the lap, the sounds, the last detail of the far rocks; then the voices and the music of the race
    sleep(300).await; with(|m| { let s = m.g.scene; m.p.warm(&mut m.g, s, true); m.w.rest(&mut m.g, &mut m.p); m.stage.pilots.late(&m.g, &l); let f = m.w.late(&m.g, &l); wasm_bindgen_futures::spawn_local(async move { match f.await { Ok(()) => { sleep(400).await; with(|m| m.p.static_dirty = true); } Err(e) => warn(&e) } }); m.rested = true; m.audio.warm(); }); while with(|m| m.g.gpu.built()).unwrap_or(0.) < 1. { sleep(100).await; } with(|m| { m.audio.load("race-beat"); m.audio.load("race-tune"); }); Ok(())
}
fn boot(k: f64) { if let Ok(Some(b)) = crate::ui::doc().query_selector("#boot i b") { let _ = b.unchecked_ref::<web_sys::HtmlElement>().style().set_property("width", &format!("{:.1}%", k * 100.)); } if let Ok(Some(b)) = crate::ui::doc().query_selector("#boot p span+span") { b.set_text_content(Some(&format!("{:.0}%", k * 100.))); } }
/// a phone or a tablet?
fn fingers() -> bool { web_sys::window().and_then(|w| w.match_media("(pointer:coarse)").ok().flatten()).is_some_and(|m| m.matches()) }
/// which tier the card is likely to manage; the pace of the first seconds corrects it downwards
fn guess(card: &str) -> &'static str {
    let c = card.to_lowercase(); let has = |l: &[&str]| l.iter().any(|x| c.contains(x)); let fingers = fingers();
    if has(&["swiftshader", "llvmpipe", "software", "basic render"]) || fingers || has(&["mali", "adreno", "powervr", "qualcomm", "arm", "imagination"]) { "low" } else if has(&["rtx", "nvidia", "geforce", "amd", "radeon", "apple", "arc"]) { "high" } else if has(&["intel"]) { "low" } else { "medium" }
}
/// one picture for each time the screen is ready for one
fn run(pace: bool) {
    let f: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::default(); let f2 = f.clone(); let mut last = now(); let mut even = Even::default(); let next = |f: &Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>| { let _ = web_sys::window().unwrap().request_animation_frame(f.borrow().as_ref().unwrap().as_ref().unchecked_ref()); };
    *f.borrow_mut() = Some(Closure::new(move |n: f64| { next(&f2); let d = n - last; last = n; with(|m| { m.frame((even.step(d) / 1000.).clamp(0.001, 0.05)); if pace && d < 200. { m.pace(d); } }); })); next(&f);
}
/// a screen refreshes evenly but the clock that times it jitters: step the game by whole refreshes, and bleed off the difference slowly
#[derive(Default)]
struct Even { h: Vec<f64>, err: f64 }
impl Even { fn step(&mut self, ms: f64) -> f64 { self.h.push(ms); if self.h.len() > 41 { self.h.remove(0); } let mut s = self.h.clone(); s.sort_by(f64::total_cmp); let p = s[s.len() >> 2]; if self.h.len() < 20 || p < 3. { return ms; } let n = m3::round(ms / p).max(1.); if (ms - n * p).abs() > 0.18 * p { return ms; } self.err += ms - n * p; let c = self.err * 0.08; self.err -= c; n * p + c } }

// ---- for the test tools
/// no world at all, for looking at the interface
struct Nowhere;
impl World for Nowhere {}
/// n pictures, dt seconds apart; blind: worked out but not drawn
#[wasm_bindgen]
pub fn frames(n: u32, dt: f64, blind: bool) { with(|m| { m.blind = blind; for _ in 0..n { m.frame(dt); } m.blind = false; }); }
/// where things are: state, place, speed, lap, metres, seconds, hull, and what the last picture took
#[wasm_bindgen]
pub fn status() -> String { with(|m| { let p = m.race.me(); format!("{:?} place {} speed {:.1} lap {} s {:.1} u {:.2} t {:.2} hull {:.0} dead {:.1} {:?} built {:.2} rested {}", m.st, p.place, p.speed, p.lap, p.s, p.u, m.race.time, p.hull, p.dead, m.g.stats, m.g.gpu.built(), m.rested) }).unwrap_or("none".into()) }
/// the player's craft at s metres, v metres a second, racing
#[wasm_bindgen]
pub fn jump(s: f64, v: f64) { with(|m| { m.go(s); m.race.me_mut().speed = v; let f = m.race.me().fwd; m.race.me_mut().vel = f * v; }); }
/// let the race run on for so many seconds with the player's craft flown for them, unseen
#[wasm_bindgen]
pub fn skip(t: f64, skill: f64) { with(|m| { m.race.autopilot(skill); let end = m.race.time + t; while m.race.time < end { m.race.step(); } m.race.auto = None; m.settle(); }); }
/// see Gfx::hidden
#[cfg(feature = "tools")]
#[wasm_bindgen]
pub fn hidden() -> String { with(|m| m.g.hidden()).unwrap_or_default() }
/// how much hull the player has left
#[wasm_bindgen]
pub fn hull(h: f64) { with(|m| m.race.me_mut().hull = h); }
/// run on, unseen, until so many metres before the finish line
#[wasm_bindgen]
pub fn to_finish(before: f64, skill: f64) { with(|m| { m.race.autopilot(skill); let end = m.race.laps as f64 * m.race.track.length - before; while m.race.me().prog < end && m.race.time < 1500. { m.race.step(); } m.race.auto = None; m.settle(); }); }
/// what it all takes on the card, in megabytes: pictures (and the largest of them), shapes; and the game's own memory
#[wasm_bindgen]
pub fn usage() -> String { with(|m| { let mut l: Vec<_> = m.g.gpu.texs.iter().filter(|t| t.tex.is_some()).map(|t| t.d).collect(); l.sort_by_key(|d| std::cmp::Reverse(d.total())); let mb = |n: usize| n as f64 / 1048576.; let sum = |target: bool| mb(l.iter().filter(|d| d.target == target).map(|d| d.total()).sum());
    let mut s = m.g.buffers(); s.sort_by(|a, b| b.0.total_cmp(&a.0)); let all = s.iter().map(|b| b.0).sum::<f64>() / 1048576.; let shapes = s.iter().take(20).map(|b| format!("{:.1} {}", b.0 / 1048576., b.1)).collect::<Vec<_>>().join("\n");
    let big = l.iter().take(24).map(|d| format!("{}x{}x{} {:?} s{} m{} {:.1}{}", d.w, d.h, d.layers, d.fmt, d.samples, d.levels(), mb(d.total()), if d.target { " t" } else { "" })).collect::<Vec<_>>().join("\n"); format!("{} pictures {:.0} MB, {} drawn into {:.0} MB, shapes {:.0} MB, wasm {:.0} MB\n{big}\n{shapes}", l.len(), sum(false), l.iter().filter(|d| d.target).count(), sum(true), all, mb(core::arch::wasm32::memory_size(0) * 65536)) }).unwrap_or_default() }
