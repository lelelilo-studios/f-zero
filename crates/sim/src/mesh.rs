//! Counterpart of tools/meshpack.py: turns the bytes of a packed mesh back into attributes.
use m3::js::{hypot3, round};
/// normals in bytes, or in 16 bits for the meshes that ask for it (n16); four to a vertex, the fourth spare or a weight
#[derive(Clone, Debug, PartialEq)]
pub enum Normals { I8(Vec<i8>), I16(Vec<i16>) }
/// pos, nor and col have four numbers to a vertex. pos runs 0..65535 from the mesh's lo to its hi
#[derive(Clone, Debug, PartialEq)]
pub struct Mesh { pub pos: Vec<u16>, pub nor: Normals, pub col: Vec<u8>, pub idx: Vec<u32> }

/// b: the bytes, inflated; nv, ni, n16, w: as the mesh's table gives them (n16: fine normals, w: there is a weight in the normals' fourth number). None if b is too short for that
pub fn decode(nv: usize, ni: usize, n16: bool, w: bool, b: &[u8]) -> Option<Mesh> {
    if b.len() < nv * (6 + if n16 { 4 } else { 2 } + 4 + w as usize) + ni * 3 { return None; }
    let undo = |z: i32| (z >> 1) ^ -(z & 1); let mut at = b; let mut next = |n: usize| { let (a, r) = at.split_at(n); at = r; a };
    let mut pos = vec![0u16; nv * 4]; for a in 0..3 { let (lo, hi) = (next(nv), next(nv)); let mut p = 0; for ((v, &l), &h) in pos.chunks_exact_mut(4).zip(lo).zip(hi) { p += undo(l as i32 | (h as i32) << 8); v[a] = p as u16; } }
    let mut o = [vec![0u16; nv], vec![0u16; nv]]; for o in &mut o { let mut p = 0; if n16 { let (lo, hi) = (next(nv), next(nv)); for ((v, &l), &h) in o.iter_mut().zip(lo).zip(hi) { p += undo(l as i32 | (h as i32) << 8); *v = p as u16; } } else { for (v, &z) in o.iter_mut().zip(next(nv)) { p += undo(z as i32); *v = p as u8 as u16; } } }
    let (k, q) = if n16 { (32767., 32767.5) } else { (127., 127.5) }; let nor = o[0].iter().zip(&o[1]).map(|(&x, &z)| {
        let (mut x, mut z) = (x as f64 / q - 1., z as f64 / q - 1.); let y = 1. - x.abs() - z.abs(); if y < 0. { let t = x; x = (1. - z.abs()) * if t >= 0. { 1. } else { -1. }; z = (1. - t.abs()) * if z >= 0. { 1. } else { -1. }; } let l = k / hypot3(x, y, z); [round(x * l) as i16, round(y * l) as i16, round(z * l) as i16, 0]
    });
    let mut nor: Vec<i16> = nor.flatten().collect(); let mut col = vec![0u8; nv * 4]; for a in 0..4 { let mut p = 0; for (v, &z) in col.chunks_exact_mut(4).zip(next(nv)) { p += undo(z as i32); v[a] = p as u8; } }
    if w { let mut p = 0; for (v, &z) in nor.chunks_exact_mut(4).zip(next(nv)) { p += undo(z as i32); v[3] = (p as u8 >> 1) as i16; } }
    let (l, m, h) = (next(ni), next(ni), next(ni)); let mut hw = 0u32; let idx = (0..ni).map(|i| { let v = hw.wrapping_sub(l[i] as u32 | (m[i] as u32) << 8 | (h[i] as u32) << 16); if v == hw { hw += 1; } v }).collect();
    Some(Mesh { pos, nor: if n16 { Normals::I16(nor) } else { Normals::I8(nor.into_iter().map(|x| x as i8).collect()) }, col, idx })
}
