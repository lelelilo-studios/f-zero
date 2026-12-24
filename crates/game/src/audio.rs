//! Stand-in: silence.
use crate::game::St;
use m3::Cam;
use sim::{Ev, Race, Track, Vis};
#[derive(Clone, Copy, PartialEq)]
pub enum Scene { Title, Race }
pub struct Now<'a> { pub state: St, pub race: &'a Race, pub cam: &'a Cam, pub vis: &'a [Vis], pub track: &'a Track, pub cloud: f64, pub dry: bool, pub inside: f64, pub frozen: bool, pub under: f64, pub space: f64 }
#[derive(Clone)]
pub struct Audio;
impl Audio {
    pub fn new() -> Audio { Audio }
    pub fn volume(&self, _m: f64, _s: f64, _v: f64) {}
    pub fn load(&self, _k: &str) {}
    pub fn warm(&self) {}
    pub fn cast(&self, _w: usize) {}
    pub fn greet(&self, _w: usize) {}
    pub fn scene(&self, _s: Scene) {}
    pub fn music(&self, _k: &str) {}
    pub fn hush(&self, _t: f64) {}
    pub fn duck(&self, _on: bool) {}
    pub fn ui(&self, _k: &str) {}
    pub fn event(&self, _r: &Race, _i: usize, _e: &Ev, _mine: bool) {}
    pub fn blast(&self, _g: f64, _at: f64, _mine: bool, _wet: bool, _space: bool) {}
    pub fn thunder(&self, _d: f64) {}
    pub fn eject(&self, _g: f64, _pan: f64, _space: Option<bool>) {}
    pub fn clank(&self, _g: f64, _m: f64) {}
    pub fn update(&self, _dt: f64, _n: &Now) {}
}
