//! The JavaScript engine's arithmetic, to the last bit. V8 (Node, Chrome) takes sin, cos, exp and the rest from Sun's fdlibm; what Rust calls instead depends on the platform and
//! now and then differs in the last place, which is enough to send two long races different ways. What must run the same here, in the browser and in the JS version uses these.
//!
//! fdlibm: Copyright (C) 1993-2004 by Sun Microsystems, Inc. All rights reserved. Permission to use, copy, modify, and distribute this software is freely granted, provided that this
//! notice is preserved.
const fn hi(x: f64) -> i32 { (x.to_bits() >> 32) as i32 }
/// x with the low half of its bits gone
const fn head(x: f64) -> f64 { f64::from_bits(x.to_bits() & 0xFFFF_FFFF_0000_0000) }
const fn words(h: i32, l: u32) -> f64 { f64::from_bits((h as u32 as u64) << 32 | l as u64) }
/// times 2^k by way of the exponent bits; only the smallest results need the long way
fn scale(y: f64, k: i32) -> f64 { if k >= -1021 && k < 1024 { y * words((0x3FF + k) << 20, 0) } else if k >= 1024 { y * 2. * words(0x7FE0_0000, 0) } else { y * words((0x3FF + k + 1000) << 20, 0) * 9.33263618503218878990e-302 } }

/// Math.round: halves go up
pub fn round(x: f64) -> f64 { let r = x.ceil(); if r - 0.5 > x { r - 1. } else { r } }
/// Math.hypot, which V8 works out relative to the largest and with a running correction
pub fn hypot(v: &[f64]) -> f64 {
    let m = v.iter().fold(0f64, |m, x| if x.abs() > m { x.abs() } else { m }); if m == 0. || m == f64::INFINITY { return m; }
    let (mut sum, mut c) = (0., 0.); for x in v { let n = x.abs() / m; let s = n * n - c; let p = sum + s; c = (p - sum) - s; sum = p; } f64::sqrt(sum) * m
}
pub fn hypot2(x: f64, y: f64) -> f64 { hypot(&[x, y]) }
pub fn hypot3(x: f64, y: f64, z: f64) -> f64 { hypot(&[x, y, z]) }

pub fn exp(x: f64) -> f64 {
    let (sgn, hx) = (hi(x) < 0, hi(x) & 0x7FFF_FFFF);
    if hx >= 0x4086_2E42 { if x.is_nan() { return x; } if x > 709.782712893383973096 { return f64::INFINITY; } if x < -745.133219101941108420 { return 0.; } }
    let (mut h, mut l, mut k, mut x) = (x, 0., 0, x);
    if hx > 0x3FD6_2E42 {
        if hx < 0x3FF0_A2B2 { if x == 1. { return std::f64::consts::E; } k = if sgn { -1 } else { 1 }; } else { k = (1.44269504088896338700e+00 * x + if sgn { -0.5 } else { 0.5 }) as i32; }
        h = x - k as f64 * 6.93147180369123816490e-01; l = k as f64 * 1.90821492927058770002e-10; x = h - l;
    } else if hx < 0x3E30_0000 { return 1. + x; }
    let t = x * x; let c = x - t * (1.66666666666666019037e-01 + t * (-2.77777777770155933842e-03 + t * (6.61375632143793436117e-05 + t * (-1.65339022054652515390e-06 + t * 4.13813679705723846039e-08))));
    if k == 0 { 1. - ((x * c) / (c - 2.) - x) } else { scale(1. - ((l - (x * c) / (2. - c)) - h), k) }
}

fn k_sin(x: f64, y: f64) -> f64 {
    const S: [f64; 6] = [-1.66666666666666324348e-01, 8.33333333332248946124e-03, -1.98412698298579493134e-04, 2.75573137070700676789e-06, -2.50507602534068634195e-08, 1.58969099521155010221e-10];
    if hi(x) & 0x7FFF_FFFF < 0x3E40_0000 { return x; }
    let z = x * x; let v = z * x; let r = S[1] + z * (S[2] + z * (S[3] + z * (S[4] + z * S[5]))); if y == 0. { x + v * (S[0] + z * r) } else { x - ((z * (0.5 * y - v * r) - y) - v * S[0]) }
}
fn k_cos(x: f64, y: f64) -> f64 {
    let ix = hi(x) & 0x7FFF_FFFF; if ix < 0x3E40_0000 { return 1.; } let z = x * x;
    let r = z * (4.16666666666666019037e-02 + z * (-1.38888888888741095749e-03 + z * (2.48015872894767294178e-05 + z * (-2.75573143513906633035e-07 + z * (2.08757232129817482790e-09 + z * -1.13596475577881948265e-11)))));
    if ix < 0x3FD3_3333 { return 1. - (0.5 * z - (z * r - x * y)); } let q = if ix > 0x3FE9_0000 { 0.28125 } else { words(ix - 0x0020_0000, 0) }; let (iz, a) = (0.5 * z - q, 1. - q); a - (iz - (z * r - x * y))
}
fn k_tan(mut x: f64, mut y: f64, odd: bool) -> f64 {
    const T: [f64; 13] = [3.33333333333334091986e-01, 1.33333333333201242699e-01, 5.39682539762260521377e-02, 2.18694882948595424599e-02, 8.86323982359930005737e-03, 3.59207910759131235356e-03, 1.45620945432529025516e-03, 5.88041240820264096874e-04, 2.46463134818469906812e-04, 7.81794442939557092300e-05, 7.14072491382608190305e-05, -1.85586374855275456654e-05, 2.59073051863633712884e-05];
    let (neg, big) = (hi(x) < 0, hi(x) & 0x7FFF_FFFF >= 0x3FE5_9428); if hi(x) & 0x7FFF_FFFF < 0x3E30_0000 { return if odd { -1. / x } else { x }; }
    if big { if neg { x = -x; y = -y; } x = (7.85398163397448278999e-01 - x) + (3.06161699786838301793e-17 - y); y = 0.; }
    let z = x * x; let w = z * z; let r = T[1] + w * (T[3] + w * (T[5] + w * (T[7] + w * (T[9] + w * T[11])))); let v = z * (T[2] + w * (T[4] + w * (T[6] + w * (T[8] + w * (T[10] + w * T[12])))));
    let s = z * x; let mut r = y + z * (s * (r + v) + y); r += T[0] * s; let w = x + r;
    if big { let v = if odd { -1. } else { 1. }; return if neg { -1. } else { 1. } * (v - 2. * (x - (w * w / (w + v) - r))); }
    if !odd { return w; } let z = head(w); let v = r - (z - x); let a = -1. / w; let t = head(a); let s = 1. + t * z; t + a * (s + t * v)
}
/// x less the nearest multiple of a quarter turn, in two parts. Good up to half a million turns, which is as far as anything here goes
fn quarter(x: f64) -> (i32, f64, f64) {
    const P1: f64 = 1.57079632673412561417e+00; const P1T: f64 = 6.07710050650619224932e-11; const P2: f64 = 6.07710050630396597660e-11; const P2T: f64 = 2.02226624879595063154e-21; const P3: f64 = 2.02226624871116645580e-21; const P3T: f64 = 8.47842766036889956997e-32;
    let (neg, ix) = (hi(x) < 0, hi(x) & 0x7FFF_FFFF);
    if ix < 0x4002_D97C { // one quarter
        let s = if neg { -1. } else { 1. }; let z = x - s * P1; let (z, t) = if ix != 0x3FF9_21FB { (z, s * P1T) } else { (z - s * P2, s * P2T) }; let a = z - t; return (s as i32, a, (z - a) - t);
    }
    let t = x.abs(); let n = (t * 6.36619772367581382433e-01 + 0.5) as i32; let f = n as f64; let (mut r, mut w) = (t - f * P1, f * P1T); let mut a = r - w;
    let gone = |a: f64| (ix >> 20) - (hi(a) >> 20 & 0x7FF);
    if gone(a) > 16 { let t = r; w = f * P2; r = t - w; w = f * P2T - ((t - r) - w); a = r - w; if gone(a) > 49 { let t = r; w = f * P3; r = t - w; w = f * P3T - ((t - r) - w); a = r - w; } }
    let b = (r - a) - w; if neg { (-n, -a, -b) } else { (n, a, b) }
}
pub fn sin(x: f64) -> f64 { if hi(x) & 0x7FFF_FFFF <= 0x3FE9_21FB { return k_sin(x, 0.); } if !(x.abs() < 1e6) { return x.sin(); } let (n, a, b) = quarter(x); match n & 3 { 0 => k_sin(a, b), 1 => k_cos(a, b), 2 => -k_sin(a, b), _ => -k_cos(a, b) } }
pub fn cos(x: f64) -> f64 { if hi(x) & 0x7FFF_FFFF <= 0x3FE9_21FB { return k_cos(x, 0.); } if !(x.abs() < 1e6) { return x.cos(); } let (n, a, b) = quarter(x); match n & 3 { 0 => k_cos(a, b), 1 => -k_sin(a, b), 2 => -k_cos(a, b), _ => k_sin(a, b) } }
pub fn tan(x: f64) -> f64 { if hi(x) & 0x7FFF_FFFF <= 0x3FE9_21FB { return k_tan(x, 0., false); } if !(x.abs() < 1e6) { return x.tan(); } let (n, a, b) = quarter(x); k_tan(a, b, n & 1 == 1) }

pub fn atan(x: f64) -> f64 {
    const HI: [f64; 4] = [4.63647609000806093515e-01, 7.85398163397448278999e-01, 9.82793723247329054082e-01, 1.57079632679489655800e+00]; const LO: [f64; 4] = [2.26987774529616870924e-17, 3.06161699786838301793e-17, 1.39033110312309984516e-17, 6.12323399573676603587e-17];
    const A: [f64; 11] = [3.33333333333329318027e-01, -1.99999999998764832476e-01, 1.42857142725034663711e-01, -1.11111104054623557880e-01, 9.09088713343650656196e-02, -7.69187620504482999495e-02, 6.66107313738753120669e-02, -5.83357013379057348645e-02, 4.97687799461593236017e-02, -3.65315727442169155270e-02, 1.62858201153657823623e-02];
    let (neg, ix) = (hi(x) < 0, hi(x) & 0x7FFF_FFFF); if x.is_nan() { return x; } if ix >= 0x4410_0000 { return if neg { -HI[3] - LO[3] } else { HI[3] + LO[3] }; }
    let (id, x) = if ix < 0x3FDC_0000 { if ix < 0x3E40_0000 { return x; } (4, x) } else { let x = x.abs(); if ix < 0x3FE6_0000 { (0, (2. * x - 1.) / (2. + x)) } else if ix < 0x3FF3_0000 { (1, (x - 1.) / (x + 1.)) } else if ix < 0x4003_8000 { (2, (x - 1.5) / (1. + 1.5 * x)) } else { (3, -1. / x) } };
    let z = x * x; let w = z * z; let s1 = z * (A[0] + w * (A[2] + w * (A[4] + w * (A[6] + w * (A[8] + w * A[10]))))); let s2 = w * (A[1] + w * (A[3] + w * (A[5] + w * (A[7] + w * A[9]))));
    if id == 4 { return x - x * (s1 + s2); } let z = HI[id] - ((x * (s1 + s2) - LO[id]) - x); if neg { -z } else { z }
}
pub fn atan2(y: f64, x: f64) -> f64 {
    use std::f64::consts::{FRAC_PI_2, PI}; const TINY: f64 = 1.0e-300; const PI_LO: f64 = 1.2246467991473531772e-16;
    if !x.is_finite() || !y.is_finite() { return y.atan2(x); } if x == 1. { return atan(y); } let (ny, nx) = (y.is_sign_negative(), x.is_sign_negative());
    if y == 0. { return if !nx { y } else if ny { -PI - TINY } else { PI + TINY }; } if x == 0. { return if ny { -FRAC_PI_2 } else { FRAC_PI_2 }; }
    let (ix, iy) = (hi(x) & 0x7FFF_FFFF, hi(y) & 0x7FFF_FFFF); let k = (iy - ix) >> 20; let (z, nx) = if k > 60 { (FRAC_PI_2 + 0.5 * PI_LO, false) } else if nx && k < -60 { (0., nx) } else { (atan((y / x).abs()), nx) };
    match (nx, ny) { (false, false) => z, (false, true) => -z, (true, false) => PI - (z - PI_LO), _ => (z - PI_LO) - PI }
}
/// the part asin and acos share
fn arc(t: f64) -> f64 {
    let p = t * (1.66666666666666657415e-01 + t * (-3.25565818622400915405e-01 + t * (2.01212532134862925881e-01 + t * (-4.00555345006794114027e-02 + t * (7.91534994289814532176e-04 + t * 3.47933107596021167570e-05)))));
    p / (1. + t * (-2.40339491173441421878e+00 + t * (2.02094576023350569471e+00 + t * (-6.88283971605453293030e-01 + t * 7.70381505559019352791e-02))))
}
const Q_HI: f64 = 1.57079632679489655800e+00; const Q_LO: f64 = 6.12323399573676603587e-17;
pub fn asin(x: f64) -> f64 {
    let ix = hi(x) & 0x7FFF_FFFF; if !(x.abs() <= 1.) { return f64::NAN; } if x.abs() == 1. { return x * Q_HI + x * Q_LO; }
    if ix < 0x3FE0_0000 { return if ix < 0x3E40_0000 { x } else { x + x * arc(x * x) }; } let t = (1. - x.abs()) * 0.5; let (r, s) = (arc(t), t.sqrt());
    let v = if ix >= 0x3FEF_3333 { Q_HI - (2. * (s + s * r) - Q_LO) } else { let w = head(s); let c = (t - w * w) / (s + w); let h = Q_HI * 0.5; h - ((2. * s * r - (Q_LO - 2. * c)) - (h - 2. * w)) }; if x > 0. { v } else { -v }
}
pub fn acos(x: f64) -> f64 {
    let ix = hi(x) & 0x7FFF_FFFF; if !(x.abs() <= 1.) { return f64::NAN; } if x == 1. { return 0.; } if x == -1. { return std::f64::consts::PI + 2. * Q_LO; }
    if ix < 0x3FE0_0000 { return if ix <= 0x3C60_0000 { Q_HI + Q_LO } else { Q_HI - (x - (Q_LO - x * arc(x * x))) }; }
    if x < 0. { let z = (1. + x) * 0.5; let s = z.sqrt(); let w = arc(z) * s - Q_LO; std::f64::consts::PI - 2. * (s + w) } else { let z = (1. - x) * 0.5; let s = z.sqrt(); let d = head(s); let c = (z - d * d) / (s + d); let w = arc(z) * s + c; 2. * (d + w) }
}
/// Math.pow for x > 0 and results of ordinary size, which is all that is asked of it; the rest goes the usual way
pub fn pow(x: f64, y: f64) -> f64 {
    const L: [f64; 6] = [5.99999999999994648725e-01, 4.28571428578550184252e-01, 3.33333329818377432918e-01, 2.72728123808534006489e-01, 2.30660745775561754067e-01, 2.06975017800338417784e-01];
    const CP: f64 = 9.61796693925975554329e-01; const CP_H: f64 = 9.61796700954437255859e-01; const CP_L: f64 = -7.02846165095275826516e-09; const DP_H: f64 = 5.84962487220764160156e-01; const DP_L: f64 = 1.35003920212974897128e-08;
    if !(x > 1e-300 && x < 1e300 && y.abs() < 1e6) || x == 1. || y == 0. { return x.powf(y); } if y == 1. { return x; } if y == -1. { return 1. / x; } if y == 2. { return x * x; } if y == 0.5 { return x.sqrt(); }
    // log2 x in two parts: x = 2^n * a, a next to 1 or 1.5
    let ix = hi(x); let mut n = (ix >> 20) - 0x3FF; let j = ix & 0xF_FFFF; let mut h = j | 0x3FF0_0000; let k = if j <= 0x3988E { false } else if j < 0xBB67A { true } else { n += 1; h -= 0x10_0000; false };
    let a = words(h, x.to_bits() as u32); let (bp, dh, dl) = if k { (1.5, DP_H, DP_L) } else { (1., 0., 0.) };
    let u = a - bp; let v = 1. / (a + bp); let ss = u * v; let sh = head(ss); let th = words(((h >> 1) | 0x2000_0000) + 0x8_0000 + ((k as i32) << 18), 0); let tl = a - (th - bp); let sl = v * ((u - sh * th) - sh * tl);
    let s2 = ss * ss; let mut r = s2 * s2 * (L[0] + s2 * (L[1] + s2 * (L[2] + s2 * (L[3] + s2 * (L[4] + s2 * L[5]))))); r += sl * (sh + ss); let s2 = sh * sh; let th = head(3. + s2 + r); let tl = r - ((th - 3.) - s2);
    let u = sh * th; let v = sl * th + tl * ss; let ph = head(u + v); let pl = v - (ph - u); let zh = CP_H * ph; let zl = CP_L * ph + pl * CP + dl; let t = n as f64; let t1 = head(((zh + zl) + dh) + t); let t2 = zl - (((t1 - t) - dh) - zh);
    // 2^(y log2 x)
    let y1 = head(y); let pl = (y - y1) * t1 + y * t2; let mut ph = y1 * t1; let z = pl + ph; if z.abs() >= 1020. { return x.powf(y); }
    let j = hi(z); let i = j & 0x7FFF_FFFF; let mut n = 0; if i > 0x3FE0_0000 { let k = (i >> 20) - 0x3FF; n = j + (0x10_0000 >> (k + 1)); let k = ((n & 0x7FFF_FFFF) >> 20) - 0x3FF; let t = words(n & !(0xF_FFFF >> k), 0); n = ((n & 0xF_FFFF) | 0x10_0000) >> (20 - k); if j < 0 { n = -n; } ph -= t; }
    let t = head(pl + ph); let u = t * 6.93147182464599609375e-01; let v = (pl - (t - ph)) * 6.93147180559945286227e-01 + t * -1.90465429995776804525e-09; let z = u + v; let w = v - (z - u);
    let t = z * z; let t1 = z - t * (1.66666666666666019037e-01 + t * (-2.77777777770155933842e-03 + t * (6.61375632143793436117e-05 + t * (-1.65339022054652515390e-06 + t * 4.13813679705723846039e-08))));
    let r = (z * t1) / ((t1 - 2.) - (w + z * w)); scale(1. - (r - z), n)          // V8 has the bracket here and not where fdlibm has it
}
