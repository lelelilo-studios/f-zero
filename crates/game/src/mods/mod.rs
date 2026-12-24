//! Everything there is to see, one file each, named as in the JS version.
use crate::gfx::*;
use crate::gpu::*;
use crate::load::*;
use crate::pipeline::Quality;
pub mod balloons;
pub mod beacons;
pub mod billows;
pub mod blast;
pub mod city;
pub mod clouds;
pub mod craft;
pub mod cumulus;
pub mod damage;
pub mod falls;
pub mod foliage;
pub mod fx;
pub mod kit;
pub mod ladder;
pub mod lagoon;
pub mod livery;
pub mod noise3;
pub mod ocean;
pub mod pilot;
pub mod plunge;
pub mod rift;
pub mod riftworks;
pub mod shoals;
pub mod sky;
pub mod slip;
pub mod splash;
pub mod storm;
pub mod structs;
pub mod submerged;
pub mod terrain;
pub mod trackmesh;
pub mod undersea;
pub mod wavewall;
pub mod wreck;

/// the scanned surfaces that several things are made of
pub struct Paint { /** tR.. tGN: two kinds of rock and the scrub on them */ pub rock: Set, pub rock_d: Tex, pub rock_n: Tex, pub rock2_d: Tex, pub rock2_n: Tex, pub scrub_d: Tex, pub scrub_n: Tex, pub conc_d: Tex, pub conc_n: Tex, pub veg_c: Tex, pub veg_n: Tex }
impl Paint {
    pub fn new(g: &mut Gfx, l: &Loader, q: &Quality) -> Paint {
        let rep = Samp::REPEAT.aniso(q.aniso.min(4)); let edge = Samp::EDGE.aniso(2); let mut d = |n: &str| l.tex(g, &format!("tex/{n}_d.jpg"), Pic::new(rep).srgb()); let (rock_d, rock2_d, scrub_d, conc_d) = (d("rock"), d("rock2"), d("scrub"), d("conc")); let mut n = |n: &str| l.tex(g, &format!("tex/{n}_n.jpg"), Pic::new(rep)); let (rock_n, rock2_n, scrub_n, conc_n) = (n("rock"), n("rock2"), n("scrub"), n("conc"));
        let (veg_c, veg_n) = (l.tex(g, "tex/veg_c.webp", Pic::new(edge).srgb()), l.tex(g, "tex/veg_n.webp", Pic::new(edge))); let rock = g.set(); for (n, t) in [("tR", rock_d), ("tRN", rock_n), ("tR2", rock2_d), ("tR2N", rock2_n), ("tG", scrub_d), ("tGN", scrub_n)] { g.pic(rock, n, t); } Paint { rock, rock_d, rock_n, rock2_d, rock2_n, scrub_d, scrub_n, conc_d, conc_n, veg_c, veg_n }
    }
}
/// asphalt and the painted boards along the road
pub fn road_paint(g: &mut Gfx, l: &Loader, q: &Quality) { let r = Samp::REPEAT.aniso(q.aniso); for (n, u, s, p) in [("tAsph", "asphalt_d", true, r), ("tAsphN", "asphalt_n", false, r), ("tAsphR", "asphalt_r", false, r), ("tBanner", "banner", true, Samp::EDGE.aniso(q.aniso))] { let mut o = Pic::new(p); o.srgb = s; let t = l.tex(g, &format!("tex/{u}.jpg"), o); g.pic(SH, n, t); } }
