"""Original score for OVERTIDE, synthesised from nothing: python3 tools/make_music.py race|title out.wav
Everything is written below as (step, length, note) in sixteenths. No samples."""
import sys, json, numpy as np, scipy.signal as ss
from numba import njit
SR = 44100; rng = np.random.default_rng(5)
NAMES = dict(C=0, D=2, E=4, F=5, G=7, A=9, B=11)
def midi(n):
    p = NAMES[n[0]]; i = 1
    while n[i] in '#b': p += 1 if n[i] == '#' else -1; i += 1
    return p + 12 * (int(n[i:]) + 1)
hz = lambda m: 440 * 2 ** ((m - 69) / 12)

@njit(cache=True)
def saws(f, det, pan, ph):                                   # polyBLEP saw stack; f per-sample Hz
    n = len(f); o = np.zeros((2, n))
    for k in range(len(det)):
        p = ph[k]; l = np.cos((pan[k] + 1) * np.pi / 4); r = np.sin((pan[k] + 1) * np.pi / 4)
        for i in range(n):
            d = f[i] * det[k] / SR; p += d
            if p >= 1: p -= 1
            v = 2 * p - 1
            if p < d: t = p / d; v -= t + t - t * t - 1
            elif p > 1 - d: t = (p - 1) / d; v -= t * t + t + t + 1
            o[0, i] += v * l; o[1, i] += v * r
    return o
@njit(cache=True)
def svf(x, fc, q, mode):                                     # trapezoidal SVF: 0 low 1 band 2 high
    n = len(x); y = np.empty(n); a = 0.; b = 0.
    for i in range(n):
        g = np.tan(np.pi * min(fc[i], SR * .45) / SR); k = 1 / q; h = 1 / (1 + g * (g + k)); v3 = x[i] - b; v1 = h * a + g * h * v3; v2 = b + g * h * a + g * g * h * v3; a = 2 * v1 - a; b = 2 * v2 - b
        y[i] = v2 if mode == 0 else v1 if mode == 1 else x[i] - k * v1 - v2
    return y
@njit(cache=True)
def pluck(f, n, damp, seed, bright):                         # Karplus-Strong string with fractional delay
    np.random.seed(seed); L = int(SR / f - .5); fr = SR / f - .5 - L; buf = np.zeros(L + 2); lp = 0.
    for i in range(L + 2): lp += bright * ((np.random.random() * 2 - 1) - lp); buf[i] = lp
    y = np.empty(n); j = 0; ap = 0.; last = 0.
    for i in range(n):
        j2 = (j + 1) % (L + 1); v = buf[j]; w = .5 * (v + last) * damp; last = v; z = fr * (w - ap) ; o = w * (1 - fr) + ap * fr; ap = w; buf[j] = o; y[i] = v; j = j2
    return y
@njit(cache=True)
def pingpong(x, d, fb, damp):
    n = x.shape[1]; o = np.zeros((2, n + d * 10)); a = 0.; b = 0.
    for i in range(o.shape[1]):
        inp = (x[0, i] + x[1, i]) * .5 if i < n else 0.
        l = o[1, i - d] * fb if i >= d else 0.; r = o[0, i - d] * fb if i >= d else 0.
        a += damp * (l + inp - a); b += damp * (r - b); o[0, i] = a; o[1, i] = b
    return o[:, :n]
@njit(cache=True)
def limiter(x, ceil, look, rel):
    n = x.shape[1]; g = np.ones(n); e = 1.
    for i in range(n):
        p = max(abs(x[0, i]), abs(x[1, i])); g[i] = min(1., ceil / p) if p > 0 else 1.
    o = np.empty_like(x); m = 1.
    for i in range(n):
        t = 1.
        for j in range(i, min(n, i + look), 4):
            if g[j] < t: t = g[j]
        if t < e: e += (t - e) * .02
        else: e += (t - e) * rel
        k = min(e, g[i]); o[0, i] = x[0, i] * k; o[1, i] = x[1, i] * k
    return o
def env(n, a, d, s, r, hold):                                # samples; exponential segments, note length then release
    t = np.arange(n) / SR; e = np.minimum(1, t / max(a, 1e-4)); q = np.maximum(0, t - a); e *= s + (1 - s) * np.exp(-q / max(d, 1e-4)); return e * np.where(t < hold, 1, np.exp(-(t - hold) / max(r, 1e-4) * 3))
def verb(x, t60=2.2, pre=.018, hp=220, lp=7000, seed=1):
    r = np.random.default_rng(seed); n = int(t60 * SR); t = np.arange(n) / SR; ir = r.normal(size=(2, n)) * np.exp(-6.9 * t / t60); low = ss.sosfilt(ss.butter(1, 2400, 'low', fs=SR, output='sos'), ir); w = np.exp(-t * 3.2); ir = low * (1 - w) + ir * w; ir[:, :int(.004 * SR)] *= .3
    ir = ss.sosfilt(ss.butter(2, [hp, lp], 'band', fs=SR, output='sos'), ir); ir /= np.sqrt((ir ** 2).sum(1, keepdims=True)); ir = np.pad(ir, ((0, 0), (int(pre * SR), 0))); m = x.shape[1]; return np.stack([ss.fftconvolve(x[c], ir[c])[:m] for c in (0, 1)])
filt = lambda x, f, ty, o=2: ss.sosfilt(ss.butter(o, f, ty, fs=SR, output='sos'), x)
def peak(x, f, g, q=1.):
    A = 10 ** (g / 40); w = 2 * np.pi * f / SR; al = np.sin(w) / 2 / q; b = [1 + al * A, -2 * np.cos(w), 1 - al * A]; a = [1 + al / A, -2 * np.cos(w), 1 - al / A]; return ss.lfilter(b, a, x)

class Song:
    def __init__(s, bpm, bars, swing=0.): s.st = 60 / bpm / 4; s.bars = bars; s.n = int((bars * 16 * s.st + 3) * SR); s.bus = {}; s.swing = swing
    def b(s, k): return s.bus.setdefault(k, np.zeros((2, s.n)))
    def t(s, bar, step): return (bar * 16 + step + (s.swing if step % 2 == 1 else 0)) * s.st
    def put(s, k, t, x, g=1., pan=0.):
        x = np.stack([x * np.cos((pan + 1) * np.pi / 4) * 1.414, x * np.sin((pan + 1) * np.pi / 4) * 1.414]) if x.ndim == 1 else x; i = int(t * SR)
        if i < 0: x = x[:, -i:]; i = 0
        m = min(x.shape[1], s.n - i); s.b(k)[:, i:i + m] += x[:, :m] * g
# ---- instruments
def supersaw(ms, dur, cut, bright=1., spread=.9, a=.02, r=.35, q=.7, d=1.5, s=.8):
    n = int((dur + r * 1.6) * SR); o = np.zeros((2, n)); K = 6
    for m in ms: o += saws(np.full(n, hz(m)), 2 ** (np.linspace(-13, 13, K) * (1 + rng.random(K) * .2) / 1200), np.linspace(-spread, spread, K)[rng.permutation(K)], rng.random(K))
    e = env(n, a, d, s, r, dur); fc = cut * (.35 + .65 * env(n, max(a, .03), .5, .55, r, dur)) * bright; return np.stack([svf(o[c], fc, q, 0) for c in (0, 1)]) * e / (K * len(ms)) ** .62
def lead(m0, m1, dur, st, vel=1., oct2=False):
    n = int((dur + .22) * SR); t = np.arange(n) / SR; g = np.exp(-t / .028); vib = .22 * np.sin(2 * np.pi * 5.6 * t) * np.clip((t - .20) / .25, 0, 1); f = hz(m1 + (m0 - m1) * g + vib); o = saws(f, np.array([.9965, 1.0, 1.0037]), np.array([-.35, 0., .35]), rng.random(3))
    if oct2: o += .35 * saws(f * 2, np.array([.998, 1.002]), np.array([.5, -.5]), rng.random(2))
    o += .55 * saws(f * .5, np.array([1.0]), np.array([0.]), rng.random(1)); e = env(n, .012, .9, .74, .16, dur); fc = (900 + 5200 * env(n, .02, .55, .42, .2, dur)) * (.7 + .3 * vel); o = np.stack([svf(np.tanh(o[c] * .55), fc, 1.05, 0) for c in (0, 1)]); return np.tanh(o * 1.5) * e * .55 * vel
def arp(m, dur, cut, q=2.2):
    n = int((dur + .20) * SR); o = saws(np.full(n, hz(m)), np.array([.997, 1.003]), np.array([-.5, .5]), rng.random(2)); e = env(n, .002, .10, .12, .12, dur); fc = cut * (.18 + .82 * np.exp(-np.arange(n) / SR / .075)); return np.stack([svf(o[c], fc, q, 0) for c in (0, 1)]) * e * .5
def reese(m, dur, cut0, cut1, w=6.):
    n = int((dur + .05) * SR); t = np.arange(n) / SR; o = saws(np.full(n, hz(m)), np.array([.9925, 1.0, 1.0078]), np.array([-.55, 0., .55]), np.array([.1, .4, .7])); fc = cut0 + (cut1 - cut0) * (.5 - .5 * np.cos(2 * np.pi * w * t)); o = np.stack([svf(np.tanh(o[c] * 1.3), fc, 1.5, 0) for c in (0, 1)]); return filt(o, 95, 'high') * env(n, .004, .8, .8, .04, dur) * .5
def sub(m, dur):
    n = int((dur + .06) * SR); t = np.arange(n) / SR; p = 2 * np.pi * hz(m) * t; return np.tanh(1.25 * np.sin(p) + .22 * np.sin(2 * p)) * env(n, .004, 2., .85, .05, dur) * .8
def guitar(ms, dur, mute, seed):
    n = int((dur + (.05 if mute else .25)) * SR); o = np.zeros((2, n)); 
    for i, m in enumerate(ms):
        for c in (0, 1): o[c] += pluck(hz(m) * (1 + (c - .5) * .0016), n, .975 if mute else .9985, seed * 31 + i * 7 + c, .55)
    out = []
    for c in (0, 1): x = filt(o[c], 130, 'high'); x = peak(x, 780, 5, .8); x = np.tanh(x * 9.) ; x = np.tanh(filt(x, 90, 'high') * 2.2); x = filt(x, 4300, 'low', 4); x = peak(x, 2500, 4.5, 1.1); x = peak(x, 420, -4, .9); out.append(x)
    return np.stack(out) * env(n, .001, .16 if mute else 2.5, .0 if mute else .8, .05, dur) * .26
def bell(m, dur):
    n = int((dur + 1.6) * SR); t = np.arange(n) / SR; f = hz(m); return (np.sin(2 * np.pi * f * t + 1.7 * np.exp(-t * 5) * np.sin(2 * np.pi * f * 3.5 * t)) * np.exp(-t * 2.6) + .35 * np.sin(2 * np.pi * f * 2.003 * t) * np.exp(-t * 4)) * np.minimum(1, t / .003) * .4
def kick():
    n = int(.34 * SR); t = np.arange(n) / SR; f = 47 + 150 * np.exp(-t / .018) + 60 * np.exp(-t / .06); x = np.sin(2 * np.pi * np.cumsum(f) / SR) * np.exp(-t / .115); c = filt(rng.normal(size=n), [1800, 7000], 'band') * np.exp(-t / .004); return np.tanh((x + .30 * c) * 1.9) * .92
def snare(v=1.):
    n = int(.30 * SR); t = np.arange(n) / SR; b = np.sin(2 * np.pi * np.cumsum(188 + 90 * np.exp(-t / .012)) / SR) * np.exp(-t / .062) + .5 * np.sin(2 * np.pi * 334 * t) * np.exp(-t / .040); w = rng.normal(size=n); x = filt(w, [1500, 11000], 'band') * (np.exp(-t / .058) + .22 * np.exp(-t / .17)); cr = filt(w, [2600, 5200], 'band') * np.exp(-t / .012); return np.tanh((b * .75 + x * .85 + cr * .7) * (1.0 + .7 * v)) * .72 * v
def hat(d, v=1., f0=1.):
    n = int((d * 5 + .01) * SR); t = np.arange(n) / SR; x = sum(np.sign(np.sin(2 * np.pi * f * f0 * t + p)) for f, p in zip([3263, 4511, 5437, 6113, 7919, 8821], rng.random(6) * 6)); x = filt(x * .13 + rng.normal(size=n) * .55, 7600, 'high', 3); return x * np.exp(-t / d) * .34 * v
def crash(d=1.1):
    n = int(3.2 * SR); t = np.arange(n) / SR; x = np.stack([sum(np.sign(np.sin(2 * np.pi * f * t + p)) for f, p in zip([2417, 3019, 3821, 4523, 5651, 6883, 7993], rng.random(7) * 6)) * .10 + rng.normal(size=n) * .6 for _ in (0, 1)]); return filt(x, 3200, 'high') * (np.exp(-t / d) + .5 * np.exp(-t / .05)) * .22
def riser(d):
    n = int(d * SR); t = np.arange(n) / n; x = rng.normal(size=(2, n)); return np.stack([svf(x[c], 400 * (24 ** t), 2.4, 1) for c in (0, 1)]) * t ** 2.2 * .5
def tom(f):
    n = int(.4 * SR); t = np.arange(n) / SR; return np.tanh(np.sin(2 * np.pi * np.cumsum(f * (1 + .7 * np.exp(-t / .03))) / SR) * np.exp(-t / .12) * 1.6) * .6
# ---- the tune
CH = {'Em9': (['E3', 'G3', 'B3', 'D4', 'F#4'], 'E'), 'C': (['E3', 'G3', 'B3', 'C4', 'E4'], 'C'), 'G': (['D3', 'G3', 'B3', 'D4', 'A4'], 'G'), 'D/F#': (['D3', 'F#3', 'A3', 'D4', 'E4'], 'F#'), 'Am9': (['E3', 'G3', 'B3', 'C4', 'E4'], 'A'), 'Bsus': (['E3', 'F#3', 'B3', 'E4', 'F#4'], 'B'), 'B': (['D#3', 'F#3', 'B3', 'D#4', 'F#4'], 'B'), 'D': (['D3', 'F#3', 'A3', 'D4', 'F#4'], 'D'), 'Bm7': (['D3', 'F#3', 'A3', 'B3', 'D4'], 'B')}
A_CH = ['Em9', 'C', 'G', 'D/F#', 'Em9', 'C', 'Am9', 'Bsus']; B_CH = ['C', 'D', 'Bm7', 'Em9', 'C', 'D', 'Am9', 'B']
A_ME = [[(0, 3, 'B4'), (3, 3, 'E5'), (6, 2, 'F#5'), (8, 6, 'G5'), (14, 2, 'F#5')], [(0, 6, 'E5'), (6, 2, 'D5'), (8, 3, 'E5'), (11, 5, 'B4')], [(0, 3, 'D5'), (3, 3, 'G5'), (6, 2, 'A5'), (8, 6, 'B5'), (14, 2, 'A5')], [(0, 6, 'F#5'), (6, 2, 'E5'), (8, 7, 'D5')],
        [(0, 3, 'B4'), (3, 3, 'E5'), (6, 2, 'F#5'), (8, 4, 'G5'), (12, 4, 'B5')], [(0, 6, 'A5'), (6, 2, 'G5'), (8, 4, 'E5'), (12, 4, 'G5')], [(0, 6, 'E5'), (6, 2, 'G5'), (8, 6, 'A5'), (14, 2, 'B5')], [(0, 8, 'B5'), (8, 4, 'A5'), (12, 4, 'F#5')]]
B_ME = [[(0, 6, 'E5'), (6, 6, 'G5'), (12, 4, 'B5')], [(0, 6, 'A5'), (6, 2, 'F#5'), (8, 8, 'D5')], [(0, 6, 'D5'), (6, 6, 'F#5'), (12, 4, 'A5')], [(0, 10, 'G5'), (10, 2, 'F#5'), (12, 4, 'E5')], [(0, 6, 'E5'), (6, 6, 'G5'), (12, 4, 'C6')], [(0, 6, 'B5'), (6, 2, 'A5'), (8, 8, 'F#5')], [(0, 4, 'G5'), (4, 4, 'A5'), (8, 4, 'B5'), (12, 4, 'D6')], [(0, 11, 'B5'), (12, 4, 'D#5')]]
def bassroot(r): m = midi(r + '2'); return m if m <= midi('G#2') else m - 12
def race():
    S = Song(174, 90, .06); form = [('I', 8), ('A', 16), ('B', 16), ('K', 16), ('A2', 16), ('B2', 16), ('T', 2)]; bar = 0; prev = midi('B4'); kicks = []; K = kick(); SN = [snare(1.), snare(1.), snare(.95)]
    def kk(b, s, g=1.): S.put('drum', S.t(b, s), K, g); kicks.append(S.t(b, s))
    for sec, L in form:
        for i in range(L):
            b = bar + i; T = i % 8; chs = B_CH if sec[0] == 'B' else A_CH; ch, root = CH[chs[T]]; R = bassroot(root); st = S.st; notes = [midi(x) for x in ch]; full = sec in ('A', 'B', 'A2', 'B2') or sec == 'T'
            # pads
            cut = {'I': 700 + i * 260, 'A': 2300, 'B': 4200, 'K': 900 + 160 * i, 'A2': 2800, 'B2': 5200, 'T': 2300}[sec]; S.put('pad', S.t(b, 0), supersaw([m + (12 if sec[0] == 'B' else 0) for m in notes[1:]], 16 * st, cut, a=.06 if full else .4), .30 if sec[0] == 'B' else .24)
            if sec in ('B', 'B2'):
                for s_, l_ in [(0, 3), (3, 3), (6, 4), (10, 3), (13, 3)]: S.put('stab', S.t(b, s_), supersaw([notes[2] + 12, notes[3] + 12, notes[4] + 12], l_ * st * .55, 5200, a=.004, r=.12, d=.12, s=.35), .20)
            # arpeggio
            pat = [0, 2, 4, 3, 1, 4, 2, 3, 0, 3, 4, 2, 4, 1, 3, 4]
            if sec != 'K' or i >= 8:
                for s_ in range(16):
                    c = {'I': 900 + 420 * i + 60 * s_, 'K': 500 + (i - 8) * 700}.get(sec, 3200 + 1500 * np.sin((b * 16 + s_) * .098)); S.put('arp', S.t(b, s_), arp(notes[pat[s_]] + 12 + (12 if s_ % 8 == 6 else 0), st * .8, c), (.17 if full else .22) * (1 if s_ % 4 == 0 else .72), .45 * (-1) ** s_)
            # bass
            if full or (sec == 'I' and i >= 4):
                P = [(0, 5, 0), (6, 2, 0), (8, 2, 12), (10, 3, 0), (14, 2, 7)] if T % 2 == 0 else [(0, 3, 0), (3, 3, 0), (6, 4, 0), (11, 2, 12), (13, 3, -5 if R > 36 else 7)]
                for s_, l_, o_ in P: S.put('sub', S.t(b, s_), sub(R + (o_ if o_ in (0, -5) else 0), l_ * st * .92), .50); S.put('bass', S.t(b, s_), reese(R + 12 + o_, l_ * st * .9, 260, 1500 if sec[0] == 'A' else 2300, 1 / (st * 4)), .30)
            if sec == 'K' and i < 14: S.put('sub', S.t(b, 0), sub(R, 15 * st), .34)
            # drums
            if full or (sec == 'I' and i >= 4):
                fill = T == 7; k = [0, 10] if T % 4 != 3 else [0, 6, 10]
                for s_ in k: kk(b, s_)
                for s_ in ([4, 12] if not fill else [4, 10, 12, 14]): S.put('snare', S.t(b, s_), SN[b % 3], 1.0 if s_ in (4, 12) else .6)
                for s_, v in [(7, .20), (9, .28), (15, .22)]: S.put('snare', S.t(b, s_) , snare(.62), v)
                for s_ in range(0, 16, 1): S.put('hat', S.t(b, s_), hat(.018 if s_ % 4 != 2 else .055, .9 if s_ % 2 == 0 else .42), .55, .25)
                if sec[0] == 'B':
                    for s_ in range(0, 16, 4): S.put('hat', S.t(b, s_ + 2), hat(.20, .8, .82), .5, -.35)
                if fill and L > 8:
                    for q, f in enumerate([210, 170, 135, 105]): S.put('drum', S.t(b, 12 + q), tom(f), .5, .5 - q * .33)
            elif sec == 'I':
                for s_ in range(0, 16, 2): S.put('hat', S.t(b, s_), hat(.02, .7), .35 + .1 * i, .25)
            elif sec == 'K':
                if i < 8:
                    kk(b, 0, .7); S.put('snare', S.t(b, 8), SN[0], .62)
                    for s_ in (3, 6, 11, 14): S.put('hat', S.t(b, s_), hat(.05, .6), .4, .3)
                elif i < 14:
                    for s_ in (0, 4, 8, 12): kk(b, s_, .55 + .05 * (i - 8))
                    for s_ in range(0, 16, 2 if i < 12 else 1): S.put('snare', S.t(b, s_), snare(.55), .10 + .055 * (i - 8) + .01 * s_ / 16)
                elif i == 14:
                    for s_ in range(0, 16): S.put('snare', S.t(b, s_), snare(.7), .3 + .02 * s_)
            # guitars drive the second half
            if sec in ('A2', 'B2', 'B'):
                r3 = midi(root + '3') if root in 'CDEF#' else midi(root + '2'); r3 = r3 - 12 if r3 > 52 else r3
                hits = [(0, 2, 0), (2, 1, 1), (3, 3, 0), (6, 1, 1), (7, 1, 1), (8, 2, 0), (10, 1, 1), (11, 3, 0), (14, 1, 1), (15, 1, 1)] if sec == 'A2' else [(0, 6, 0), (6, 4, 0), (10, 6, 0)]
                for s_, l_, mu in hits: S.put('gtr', S.t(b, s_), guitar([r3, r3 + 7, r3 + 12] if not mu else [r3, r3 + 7], l_ * st * .95, mu, b * 16 + s_), .62 if sec != 'B' else .40)
            # melody
            M = None
            if sec in ('A', 'A2') or sec == 'T': M = A_ME[T]
            elif sec in ('B', 'B2'): M = B_ME[T]
            if M:
                for s_, l_, nn in M: m = midi(nn); S.put('lead', S.t(b, s_), lead(prev if s_ else m - 2, m, l_ * st * .96, st, 1., sec in ('A2', 'B2')), .50 if sec != 'A' or i >= 8 else .42); prev = m
            if sec == 'K' and i < 8:
                for s_, l_, nn in A_ME[T]: S.put('bell', S.t(b, s_), bell(midi(nn), l_ * st), .26, .2 * (-1) ** s_)
            if sec == 'A2' and i >= 8:
                for s_, m in [(2, notes[4] + 24), (5, notes[3] + 24), (10, notes[4] + 24), (13, notes[2] + 24)]: S.put('bell', S.t(b, s_), bell(m, st), .10, .4)
        if sec in ('A', 'B', 'A2', 'B2', 'T'): S.put('crash', S.t(bar, 0), crash(), .8)
        if sec in ('A', 'A2', 'B', 'B2'): S.put('crash', S.t(bar + 8, 0), crash(.8), .5)
        if sec in ('I', 'K'): S.put('fx', S.t(bar + L - 4, 0), riser(64 * S.st), .5)
        bar += L
    return S, np.array(kicks), dict(loopStart=S.t(8, 0), loopEnd=S.t(88, 0))
def title():
    S = Song(87, 34); prev = midi('B4')
    for b in range(34):
        i = b % 16; T = b % 8; ch, root = CH[(A_CH if i < 8 else B_CH)[T]]; notes = [midi(x) for x in ch]; st = S.st; R = bassroot(root)
        S.put('pad', S.t(b, 0), supersaw(notes, 16 * st, 1500 + 700 * np.sin(b * .39), a=.5, r=1.2), .40); S.put('pad', S.t(b, 0), supersaw([m + 12 for m in notes[2:]], 16 * st, 2600, a=.9, r=1.4), .16); S.put('sub', S.t(b, 0), sub(R, 14 * st), .36)
        for s_ in range(16): S.put('arp', S.t(b, s_), arp(notes[[0, 2, 4, 3, 1, 4, 2, 3, 0, 3, 4, 2, 4, 1, 3, 4][s_]] + 12, st * .7, 1500 + 900 * np.sin((b * 16 + s_) * .05), 1.6), .12, .55 * (-1) ** s_)
        for s_, l_, nn in (A_ME if i < 8 else B_ME)[T]:
            if (b // 8) % 2 == 0 or s_ % 4 == 0: S.put('bell', S.t(b, s_), bell(midi(nn), l_ * st), .22, .25 * (-1) ** s_)
        for s_ in (4, 12): S.put('hat', S.t(b, s_), hat(.09, .5), .3, .3)
        S.put('drum', S.t(b, 0), kick(), .32); S.put('snare', S.t(b, 8), snare(.55), .20)
    return S, np.array([]), dict(loopStart=S.t(1, 0), loopEnd=S.t(33, 0))
def mix(S, kicks, soft):
    n = S.n; duck = np.ones(n); t = np.arange(int(.26 * SR)) / SR; sh = 1 - .62 * np.exp(-t / .07)
    for k in kicks: i = int(k * SR); m = min(len(sh), n - i); duck[i:i + m] = np.minimum(duck[i:i + m], sh[:m])
    B = S.bus; g = lambda k: B.get(k, np.zeros((2, n))); d8 = int(S.st * 3 * SR); half = .5 + .5 * duck
    for k in ('pad', 'stab', 'arp'): B[k] = filt(g(k), 210 if k != 'arp' else 330, 'high')
    B['pad'] = peak(B['pad'], 2600, -3, .7); B['lead'] = peak(filt(g('lead'), 260, 'high'), 1500, 1.5, .8); B['hat'] = filt(g('hat'), 6000, 'high')
    send = .55 * g('pad') + .5 * g('stab') + .35 * g('arp') + .42 * g('lead') + .9 * g('bell') + .16 * g('snare') + .5 * g('crash') + .4 * g('fx') + .10 * g('gtr'); dl = pingpong(.55 * g('lead') + .55 * g('arp') + .8 * g('bell'), d8, .46, .42)
    wet = verb(send + dl * .3, 3.4 if soft else 2.0) * .50
    x = g('pad') * duck * 1.35 + g('stab') * half * 2.1 + g('arp') * half * (2.0 if not soft else 1.5) + g('lead') * (.8 + .2 * duck) * 1.05 + g('bell') * 1.5 + g('bass') * duck * 1.35 + g('sub') * (.25 + .75 * duck) * (.60 if not soft else .52) + g('gtr') * half * 1.05 + g('drum') * .68 + g('snare') * .80 + g('hat') * .58 + g('crash') * 1.05 + g('fx') * 1.2 + (wet + dl * .42) * half
    lo = filt(x, 110, 'low'); x = x - lo + lo.mean(0, keepdims=True); x = np.stack([peak(peak(peak(c, 330, -2.0, .8), 3200, 1.2, .7), 60, 1.0, .8) for c in x]); x = x - .48 * filt(x, 7500, 'high', 1); x /= np.abs(x).max(); dr = 1.75 if not soft else 1.15; x = np.tanh(x * dr) / np.tanh(dr); return limiter(x * (1.06 if not soft else .8), .93, 200, .0004)
if __name__ == '__main__':
    from scipy.io import wavfile
    which, out = sys.argv[1], sys.argv[2]; S, k, loop = (race if which == 'race' else title)(); x = mix(S, k, which == 'title'); end = int((loop['loopEnd'] + S.st * 16) * SR); x = x[:, :end]; x[:, -400:] *= np.linspace(1, 0, 400)
    wavfile.write(out, SR, (np.clip(x.T, -1, 1) * 32767).astype(np.int16)); print(json.dumps(dict(which=which, seconds=round(x.shape[1] / SR, 2), **loop)), 'rms', [round(float(20 * np.log10(np.sqrt((v ** 2).mean()) + 1e-9)), 1) for v in np.array_split(x.mean(0), 11)])
    m = x.mean(0)[int(20 * SR):int(60 * SR)] if which == 'race' else x.mean(0); f, P = ss.welch(m, SR, nperseg=16384); print('bands', {c: round(float(10 * np.log10(P[(f > c / 1.414) & (f < c * 1.414)].sum() * (f[1]))), 1) for c in (45, 90, 180, 360, 720, 1440, 2880, 5760, 11520)}, 'crest', round(float(20 * np.log10(np.abs(m).max() / np.sqrt((m ** 2).mean()))), 1))
    if '-s' in sys.argv:
        for q, v in S.bus.items(): print(q, round(float(20 * np.log10(np.sqrt((v ** 2).mean()) + 1e-9)), 1), 'peak', round(float(np.abs(v).max()), 2))
