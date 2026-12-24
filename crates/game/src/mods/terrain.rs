//! Karst towers: triplanar scanned limestone over sculpted meshes, with water streaks, iron staining, scrub ground cover and a wet tidal band.
use super::Paint;
use crate::gfx::*;
use crate::load::*;
use crate::pipeline::Pipeline;
use m3::*;
use sim::J;
use std::cell::RefCell;
use std::rc::Rc;

/// one mesh of one of the islands, drawn as often as it is in view
struct Many { node: Node, geo: Geo, all: Vec<[f32; 16]>, n: Vec<f32> }
struct Pack { lods: Vec<Many>, balls: Vec<(V3, f64, usize)> }
/// a rock near the road in three degrees of detail
struct Tower { c: V3, lods: [Node; 3], at: usize }
pub struct Terrain { pub near: Node, pub far: Node, towers: Vec<Tower>, packs: Vec<Pack>, wait: Rc<RefCell<Vec<(J, Node, V3)>>>, pub mats: Vec<Mat> }

fn size(m: &J) -> V3 { V3::from(m["hi"].n::<3>()) - V3::from(m["lo"].n::<3>()) }
fn lo(m: &J) -> V3 { m["lo"].n::<3>().into() }
fn put(g: &mut Gfx, n: Node, m: &J, c: V3) { let (p, s) = (lo(m) - c, size(m)); let d = g.n(n); d.pos = p; d.scale = s; }

impl Terrain {
    pub async fn load(g: &mut Gfx, p: &Pipeline, meta: &J, buf: &[u8], t: &Paint) -> Result<Terrain, String> {
        let scene = g.scene; let (near, far) = (g.node(scene), g.node(scene)); let l = if p.q.lite { " LITE" } else { "" }; let mut mats = vec![]; let mut mat = |g: &mut Gfx, n: String| { let m = g.mat(&n); g.uses(m, t.rock); mats.push(m); m }; let one = mat(g, format!("rock{l}")); let many = mat(g, format!("rock{l} USE_INSTANCING")); let away = mat(g, "rock FAR USE_INSTANCING".into());
        let (mut towers, mut wait) = (vec![], vec![]);
        for lods in meta["near"].arr() {
            let c = lo(&lods[0]) + size(&lods[0]) * 0.5; let top = g.node(near); { let d = g.n(top); d.pos = c; d.name = lods[0]["name"].str().into(); } let mut geo = [None; 3]; for i in 0..3 { if lods[i]["f"].str() == "cliffs" { geo[i] = Some(packed(g, mesh(&lods[i], buf).await?)); } }
            // where the full mesh is still to come the second one stands in for it
            let mid = geo[1].expect("the middle mesh of a rock comes first"); let q = [0, 1, 2].map(|i| { let n = g.mesh(top, geo[i].unwrap_or(mid), one); put(g, n, if geo[i].is_some() { &lods[i] } else { &lods[1] }, c); g.show(n, i == 0); if geo[i].is_none() { wait.push((lods[i].clone(), n, c)); } p.caster(g, n, None, false); let d = g.style(n); d.layers = layer::MAIN | layer::STATIC | layer::REFLECT | layer::LOW; d.name = lods[i]["name"].str().into(); n }); towers.push(Tower { c, lods: q, at: 0 });
        }
        // every island gets both meshes; each frame the ones in view go to the detailed or the light list by distance
        let mut lists: Vec<((usize, bool), Vec<[f64; 7]>)> = vec![]; for i in meta["inst"].arr() { let i = i.n::<7>(); let k = (i[0] as usize, i[6] > 1.); match lists.iter_mut().find(|l| l.0 == k) { Some(l) => l.1.push(i), None => lists.push((k, vec![i])) } }
        let mut packs = vec![];
        for ((a, light), list) in lists {
            let mut lods = vec![]; let mut balls = vec![];
            for q in if light { 1..2 } else { 0..2 } {
                let m = &meta["isles"][a][q]; let (s, l) = (size(m), lo(m)); let base = M4::shift(l) * M4::size(s); let all: Vec<[f32; 16]> = list.iter().map(|i| (M4::shift(v3(i[1], 0., i[2])) * M4::rot_y(i[5]) * M4::size(v3(i[3], i[4], i[3])) * base).f32()).collect();
                if balls.is_empty() { let h: V3 = m["hi"].n::<3>().into(); let (hx, hz) = ((l.x + h.x) / 2., (l.z + h.z) / 2.); balls = list.iter().map(|i| { let (n, c) = i[5].sin_cos(); (v3(i[1] + (hx * c + hz * n) * i[3], h.y * i[4] / 2., i[2] + (-hx * n + hz * c) * i[3]), hypot3(s.x * i[3], s.z * i[3], s.y * i[4]) / 2., 0) }).collect(); }
                let sh = shape(mesh(m, buf).await?).live_inst("instanceMatrix", 16, &all.concat()); let geo = g.geo(sh); let node = g.mesh(far, geo, if light { away } else { many }); p.caster(g, node, None, true); let d = g.style(node); d.cull = false; d.name = format!("isle{a}_{q}"); d.layers = layer::MAIN | layer::STATIC | layer::REFLECT | layer::LOW; lods.push(Many { node, geo, all, n: vec![] });
            }
            packs.push(Pack { lods, balls });
        }
        Ok(Terrain { near, far, towers, packs, wait: Rc::new(RefCell::new(wait)), mats })
    }
    /// keep only the islands the camera, or its mirror image in the sea, can see. None draws every one, for the baked sun shadow
    pub fn cull(&mut self, g: &mut Gfx, cam: Option<&Cam>) {
        // the sun map is drawn from the finest meshes: a coarse rock in it lays patches of shade on the fine one that is seen
        // near and far: the step back to the finer mesh comes a little later than the step away from it, so nothing flips to and fro
        for t in &mut self.towers { let d = cam.map_or(0., |c| c.pos.dist(t.c)); let mut k = 0; for (i, at) in [300., 800.].into_iter().enumerate() { if d >= if t.at > i { at * 0.94 } else { at } { k = i + 1; } } if k != t.at { t.at = k; for (i, n) in t.lods.iter().enumerate() { g.show(*n, i == k); } } }
        for p in &mut self.packs {
            for l in &mut p.lods { l.n.clear(); } let last = p.lods.len() - 1;
            match cam {
                None => for i in 0..p.balls.len() { let l = &mut p.lods[0]; l.n.extend(l.all[i]); },
                Some(c) => {
                    let half = ((c.fov.to_radians() / 2.).tan() * c.aspect.hypot(1.)).atan() + if c.view.is_some() { 0.16 } else { 0.04 }; let back = c.world.col(2);
                    let sees = |q: V3, r: f64| { let d = q.len(); d < r * 1.02 || clamp(-q.dot(back) / d, -1., 1.).acos() < half + (r / d).min(1.).asin() };
                    for (i, b) in p.balls.iter_mut().enumerate() { let q = b.0 - c.pos; if !sees(q, b.1) && !sees(v3(q.x, -b.0.y - c.pos.y, q.z), b.1) { continue; } let d = q.x.hypot(q.z) - b.1; b.2 = (d > if b.2 > 0 { 330. } else { 380. } * (b.1 / 110.).max(1.)) as usize; let l = &mut p.lods[b.2.min(last)]; l.n.extend(l.all[i]); }
                }
            }
            for l in &p.lods { let n = l.n.len() / 16; g.show(l.node, n > 0); if n > 0 { g.rewrite(l.geo, "instanceMatrix", 0, &l.n); g.g(l.geo).instances = n as u32; } }
        }
    }
    /// unpack the meshes that came after the title and put each in its place, one between two frames
    pub fn late(&self, l: &Loader, inbox: Inbox) -> impl Future<Output = Result<(), String>> + use<> {
        let (l, wait) = (l.clone(), self.wait.clone()); async move { let buf = l.bytes("mesh/cliffs-near.bin", true).await?; let list = std::mem::take(&mut *wait.borrow_mut()); for (m, n, c) in list { let d = mesh(&m, &buf).await?; inbox.put(move |g| { let geo = packed(g, d); put(g, n, &m, c); g.style(n).geo = Some(geo); }); breath().await; } Ok(()) }
    }
}
