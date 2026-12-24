//! The packed meshes, as in game.test.mjs
mod common;
use common::file;
use sim::{J, inflate::inflate, mesh::decode};

fn json(f: &str) -> J { J::read(&file(f)).unwrap() }
#[test]
fn cliff_meshes_wind_outwards() { // they were once inside-out
    let (c, b) = (json("assets/cliffs.json"), file("assets/mesh/cliffs.bin")); let all: Vec<&J> = c["near"].arr().iter().map(|l| &l[2]).chain(c["isles"].arr().iter().map(|l| &l[1])).collect(); assert!(all.len() > 10);
    for m in all {
        let (lo, hi, off) = (m["lo"].n::<3>(), m["hi"].n::<3>(), m["off"].u()); let d = decode(m["nv"].u(), m["ni"].u(), m["n16"].b(), m["w"].b(), &inflate(&b[off..off + m["len"].u()], 0).unwrap()).unwrap();
        let p = |i: u32| { let [x, y, z] = std::array::from_fn(|k| (d.pos[i as usize * 4 + k] as f64 / 65535. - 0.5) * (hi[k] - lo[k])); m3::v3(x, y, z) }; let v: f64 = d.idx.chunks_exact(3).map(|t| p(t[0]).dot(p(t[1]).cross(p(t[2])))).sum(); assert!(v > 0., "{} {v}", m["name"]);
    }
}
#[test]
fn packed_meshes_fill_their_files_without_a_gap() {
    let (c, s, p) = (json("assets/cliffs.json"), json("assets/ships.json"), json("assets/pilots.json")); let lods = |j: &J| j.fields().iter().flat_map(|x| x.1["lods"].arr().to_vec()).collect::<Vec<J>>();
    let all: Vec<J> = c["near"].arr().iter().chain(c["isles"].arr()).flat_map(|l| l.arr().to_vec()).chain([c["veg"].clone()]).chain(lods(&s)).chain(lods(&p["pilots"])).collect(); let mut used = std::collections::BTreeMap::<&str, usize>::new();
    for m in &all { *used.entry(m["f"].str()).or_default() += m["len"].u(); } assert!(used.len() > 3); for (f, n) in used { assert_eq!(n, file(&format!("assets/mesh/{f}.bin")).len(), "{f}"); }
}
