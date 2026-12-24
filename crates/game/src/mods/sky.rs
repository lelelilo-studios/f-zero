//! The sky: a node that covers the picture.
use crate::gfx::*;
/// Saltglass: the photographed sky near the sea; from a few hundred metres up it gives way to air worked out for the height the eye is at.
/// Redwake ("ring_sky"): a photograph's cloud on worked-out air, and in front of the stars the planet's ring and two moons
pub fn make(g: &mut Gfx, program: &str) -> Node { let m = g.mat(program); g.put1(m, "uDisc", 1.); let geo = g.cover(); let s = g.scene; let n = g.mesh(s, geo, m); let d = g.style(n); d.cull = false; d.order = 10; d.layers = layer::MAIN | layer::LOW; n }
