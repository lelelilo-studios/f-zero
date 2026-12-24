//! The sky: a node that covers the picture.
use crate::gfx::*;
use crate::gpu::Tex;
/// the photographed sky near the sea of Saltglass; from a few hundred metres up it gives way to air worked out for the height the eye is at
pub fn make(g: &mut Gfx, program: &str) -> Node { let m = g.mat(program); g.put1(m, "uDisc", 1.); let geo = g.cover(); let s = g.scene; let n = g.mesh(s, geo, m); let d = g.style(n); d.cull = false; d.order = 10; d.layers = layer::MAIN | layer::LOW; n }
/// the sky of Ochra: a photograph's cloud on worked-out air, and in front of the stars what a picture could not hold: the planet's ring, seen from its southern half, and two moons. `cirrus`: how much cloud there is where
pub fn ring(g: &mut Gfx, cirrus: Tex) -> Node { let n = make(g, "ringsky"); let d = g.style(n); d.layers = layer::MAIN; d.name = "sky".into(); let m = d.mat.unwrap(); g.pic(m, "tCirrus", cirrus); n }
