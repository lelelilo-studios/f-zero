//! Stand-in: the race without craft to look at.
use crate::gfx::*;
use crate::load::*;
use crate::pipeline::*;
use m3::*;
use sim::{Craft, DT, Ev, Race, Snap, Track, Vis, camera::WreckView};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mood { Open, Hurt, Worry }
#[derive(Clone, Copy, Debug)]
pub enum Note { Ev(usize, Ev), Clank(f64, f64), Blow { d: f64, craft: usize, me: bool, wet: bool, high: bool }, Bail { p: V3, space: bool, me: bool } }
#[derive(Default)]
pub struct Seen { pub vis: Vis, pub pos: V3 }
pub struct Stage { pub fleet: Vec<Seen>, pub prev: Vec<Snap>, pub notes: Vec<Note>, pub time: f64, pub acc: f64, pub quake: f64, pub grave: Option<WreckView>, pub near_fade: f64, pub riding: bool, pub rush_on: f64, track: Arc<Track> }
impl Stage {
    pub async fn load(_g: &mut Gfx, _p: &mut Pipeline, _l: &Loader, track: &Arc<Track>, _dry: bool, _who: usize) -> Result<Stage, String> { Ok(Stage { fleet: vec![], prev: vec![], notes: vec![], time: 0., acc: 0., quake: 0., grave: None, near_fade: 0., riding: true, rush_on: 1., track: track.clone() }) }
    pub fn set_race(&mut self, _g: &mut Gfx, _p: &mut Pipeline, r: &Race) { self.fleet = r.craft.iter().map(|_| Seen::default()).collect(); self.prev = r.craft.iter().map(Snap::from).collect(); self.look(r); }
    fn one(&self, i: usize, c: &Craft) -> Seen { let vis = Vis::between(&self.track, &self.prev[i], c, self.alpha()); Seen { pos: vis.pos, vis } }
    fn look(&mut self, r: &Race) { for (i, c) in r.craft.iter().enumerate() { self.fleet[i] = self.one(i, c); } }
    pub fn settle(&mut self, _g: &mut Gfx, r: &mut Race) { self.acc = 0.; for (p, c) in self.prev.iter_mut().zip(&mut r.craft) { *p = Snap::from(&*c); c.ev.clear(); } self.look(r); }
    pub fn alpha(&self) -> f64 { sat(self.acc / DT) }
    pub fn tick(&mut self, r: &mut Race, dt: f64, input: &mut dyn FnMut(&mut Race, bool)) -> u32 { self.acc += dt; let mut n = 0; while self.acc >= DT - 1e-9 && n < 14 { for (p, c) in self.prev.iter_mut().zip(&r.craft) { *p = Snap::from(c); } input(r, n == 0); r.step(); self.acc -= DT; n += 1; } if n == 14 { self.acc = 0.; } n }
    pub fn see(&mut self, _g: &mut Gfx, r: &Race, _c: &Cam) { self.fleet[r.player] = self.one(r.player, r.me()); }
    pub fn update(&mut self, _g: &mut Gfx, _p: &mut Pipeline, _w: &mut dyn World, r: &mut Race, dt: f64) { self.time += dt; self.look(r); for (i, c) in r.craft.iter_mut().enumerate() { self.notes.extend(c.ev.drain(..).map(|e| Note::Ev(i, e))); } }
    pub fn rehearse(&mut self, _g: &mut Gfx, _p: &mut Pipeline, _r: &Race, _i: usize) -> bool { false }
    pub fn clear_wrecks(&mut self, _g: &mut Gfx, _p: &mut Pipeline) {}
    pub fn feel(&mut self, _i: usize, _m: Mood, _t: f64) {}
}
pub struct Ghost;
impl Ghost {
    pub fn new(_g: &mut Gfx, _p: &mut Pipeline, _s: &Stage, _ship: usize) -> Ghost { Ghost }
    pub fn update(&mut self, _g: &mut Gfx, _d: &[f64], _step: f64, _t: f64, _tr: &Track, _c: &Cam, _time: f64) {}
    pub fn show(&self, _g: &mut Gfx, _on: bool) {}
    pub fn remove(self, _g: &mut Gfx) {}
}
