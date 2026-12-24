//! zlib streams (RFC 1950, 1951) unpacked in one go. The meshes come this way, and the browser's own decompressor answers only later.
const FAST: u32 = 10;
/// Codes of up to FAST bits are found with one look: symbol << 4 | length. Longer ones are counted down to, bit by bit, as few symbols are that rare
struct Tree { fast: [u16; 1 << FAST], count: [u16; 16], sym: [u16; 288] }
impl Tree {
    fn new() -> Tree { Tree { fast: [0; 1 << FAST], count: [0; 16], sym: [0; 288] } }
    fn build(&mut self, len: &[u8]) -> Result<(), &'static str> {
        self.fast.fill(0); self.count.fill(0); for &l in len { self.count[l as usize] += 1; } self.count[0] = 0;
        let (mut at, mut next, mut code, mut room) = ([0u16; 16], [0u16; 16], 0u16, 1i32); for l in 1..16 { room = room * 2 - self.count[l] as i32; if room < 0 { return Err("too many codes"); } at[l] = at[l - 1] + self.count[l - 1]; code = (code + self.count[l - 1]) << 1; next[l] = code; }
        for (s, &l) in len.iter().enumerate() { if l > 0 { let l = l as usize; self.sym[at[l] as usize] = s as u16; at[l] += 1; let c = next[l]; next[l] += 1; if l as u32 <= FAST { let mut i = (c.reverse_bits() >> (16 - l)) as usize; while i < 1 << FAST { self.fast[i] = (s as u16) << 4 | l as u16; i += 1 << l; } } } } Ok(())
    }
}
/// bits come out of a 64-bit store that is topped up to at least 56 at a time
struct Bits<'a> { b: &'a [u8], i: usize, hold: u64, n: u32 }
impl Bits<'_> {
    #[inline(always)]
    fn fill(&mut self) {
        if let Some(w) = self.b.get(self.i..self.i + 8) { self.hold |= u64::from_le_bytes(w.try_into().unwrap()) << self.n; let k = (63 - self.n) >> 3; self.i += k as usize; self.n += k * 8; }
        else { while self.n < 56 { if self.i < self.b.len() { self.hold |= (self.b[self.i] as u64) << self.n; } self.i += 1; self.n += 8; } }          // past the end come zeros; dry() tells
    }
    /// have more bits been used than there were?
    fn dry(&self) -> bool { self.i as i64 - (self.n >> 3) as i64 > self.b.len() as i64 }
    #[inline(always)]
    fn take(&mut self, k: u32) -> u32 { let v = self.hold & ((1u64 << k) - 1); self.hold >>= k; self.n -= k; v as u32 }
    /// the next symbol; 15 bits at most, which the caller has seen to
    #[inline(always)]
    fn sym(&mut self, t: &Tree) -> Result<u32, &'static str> { let e = t.fast[self.hold as usize & ((1 << FAST) - 1)] as u32; if e != 0 { self.take(e & 15); Ok(e >> 4) } else { self.slow(t) } }
    #[cold]
    fn slow(&mut self, t: &Tree) -> Result<u32, &'static str> { let (mut code, mut first, mut at) = (0i32, 0i32, 0i32); for l in 1..16 { code |= (self.hold >> (l - 1) & 1) as i32; let n = t.count[l] as i32; if code - n < first { self.take(l as u32); return Ok(t.sym[(at + code - first) as usize] as u32); } at += n; first = (first + n) << 1; code <<= 1; } Err("no such code") }
}
const LEN: [(u16, u8); 29] = [(3, 0), (4, 0), (5, 0), (6, 0), (7, 0), (8, 0), (9, 0), (10, 0), (11, 1), (13, 1), (15, 1), (17, 1), (19, 2), (23, 2), (27, 2), (31, 2), (35, 3), (43, 3), (51, 3), (59, 3), (67, 4), (83, 4), (99, 4), (115, 4), (131, 5), (163, 5), (195, 5), (227, 5), (258, 0)];
const DIST: [(u16, u8); 30] = [(1, 0), (2, 0), (3, 0), (4, 0), (5, 1), (7, 1), (9, 2), (13, 2), (17, 3), (25, 3), (33, 4), (49, 4), (65, 5), (97, 5), (129, 6), (193, 6), (257, 7), (385, 7), (513, 8), (769, 8), (1025, 9), (1537, 9), (2049, 10), (3073, 10), (4097, 11), (6145, 11), (8193, 12), (12289, 12), (16385, 13), (24577, 13)];

/// size: how long the result is, if known. A wrong guess costs time, nothing else
pub fn inflate(z: &[u8], size: usize) -> Result<Vec<u8>, &'static str> {
    if z.len() < 6 || z[0] & 15 != 8 || !(z[0] as u32 * 256 + z[1] as u32).is_multiple_of(31) || z[1] & 32 != 0 { return Err("not a zlib stream"); }
    let mut b = Bits { b: &z[2..], i: 0, hold: 0, n: 0 }; let mut o: Vec<u8> = Vec::with_capacity(size.min(1 << 28)); let (mut lit, mut dis) = (Box::new(Tree::new()), Box::new(Tree::new()));
    loop {
        b.fill(); let last = b.take(1) == 1; match b.take(2) {
            0 => { let k = b.n & 7; b.take(k); b.fill(); let (n, c) = (b.take(16) as usize, b.take(16) as usize); if n ^ c != 0xFFFF { return Err("bad stored block"); } let i = b.i - (b.n >> 3) as usize; o.extend_from_slice(b.b.get(i..i + n).ok_or("cut short")?); (b.i, b.hold, b.n) = (i + n, 0, 0); }
            1 => { let mut l = [8u8; 288]; l[144..256].fill(9); l[256..280].fill(7); lit.build(&l)?; dis.build(&[5; 30])?; block(&mut b, &mut o, &lit, &dis)?; }
            2 => {
                let (nl, nd, nc) = (b.take(5) as usize + 257, b.take(5) as usize + 1, b.take(4) as usize + 4); let mut l = [0u8; 320]; if nl > 286 || nd > 30 { return Err("too many symbols"); }
                let mut c = [0u8; 19]; for &k in &[16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15][..nc] { b.fill(); c[k] = b.take(3) as u8; } lit.build(&c)?;
                let mut i = 0; while i < nl + nd { b.fill(); let s = b.sym(&lit)? as u8; let (v, n) = match s { 16 => (if i > 0 { l[i - 1] } else { return Err("nothing to repeat") }, 3 + b.take(2)), 17 => (0, 3 + b.take(3)), 18 => (0, 11 + b.take(7)), _ => (s, 1) }; let n = n as usize; if i + n > nl + nd { return Err("too many lengths"); } l[i..i + n].fill(v); i += n; }
                lit.build(&l[..nl])?; dis.build(&l[nl..nl + nd])?; block(&mut b, &mut o, &lit, &dis)?;
            }
            _ => return Err("no such block"),
        }
        if b.dry() { return Err("cut short"); } if last { break; }
    }
    let i = b.i - (b.n >> 3) as usize; let want = b.b.get(i..i + 4).ok_or("cut short")?; if adler(&o).to_be_bytes() != want { return Err("damaged"); } Ok(o)
}
fn block(b: &mut Bits, o: &mut Vec<u8>, lit: &Tree, dis: &Tree) -> Result<(), &'static str> {
    loop {
        // 56 bits are enough for a length and a distance (48), or for three plain bytes and what follows them
        b.fill(); let mut s = b.sym(lit)?; if s < 256 { o.push(s as u8); s = b.sym(lit)?; if s < 256 { o.push(s as u8); s = b.sym(lit)?; if s < 256 { o.push(s as u8); continue; } } b.fill(); }
        if s == 256 { return Ok(()); } let &(n, x) = LEN.get(s as usize - 257).ok_or("no such length")?; let n = n as usize + b.take(x as u32) as usize;
        let &(d, x) = DIST.get(b.sym(dis)? as usize).ok_or("no such distance")?; let d = d as usize + b.take(x as u32) as usize; let from = o.len().checked_sub(d).ok_or("reaches back too far")?;
        if d >= n { o.extend_from_within(from..from + n); } else if d == 1 { let v = o[from]; o.resize(from + 1 + n, v); } else { for i in from..from + n { o.push(o[i]); } }
        if b.dry() { return Err("cut short"); }
    }
}
fn adler(b: &[u8]) -> u32 { let (mut p, mut q) = (1u32, 0u32); for c in b.chunks(5552) { for &x in c { p += x as u32; q += p; } p %= 65521; q %= 65521; } q << 16 | p }

#[cfg(test)]
mod tests {
    use super::inflate;
    fn bytes(h: &str) -> Vec<u8> { (0..h.len()).step_by(2).map(|i| u8::from_str_radix(&h[i..i + 2], 16).unwrap()).collect() }
    #[test]
    fn known_streams() {
        assert_eq!(inflate(&bytes("78da4b4c4a4e04a31408e50b003a940670"), 0).unwrap(), b"abcabcabcdabcabcM"); assert_eq!(inflate(&bytes("78da2bc9485528ca4f4c51482c51c8cb4ccf28d15128810925552aa424562209c01800f06a125d"), 0).unwrap(), b"the road at night, the road by day, the road the road");
        assert_eq!(inflate(&bytes("7801010500faff68656c6c6f062c0215"), 5).unwrap(), b"hello"); // stored
        assert_eq!(inflate(&bytes("789c030000000001"), 0).unwrap(), b"");
    }
    #[test]
    fn broken_streams_are_refused() { let z = bytes("7801010500faff68656c6c6f062c0215"); for i in 0..z.len() { assert!(inflate(&z[..i], 5).is_err()); } let mut y = z.clone(); y[9] ^= 1; assert_eq!(inflate(&y, 5), Err("damaged")); assert!(inflate(&[0x78, 0x9c, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff], 0).is_err()); }
}
