"""Every sound effect in OVERTIDE, built from nothing: python3 tools/make_sfx.py out.wav index.json [name ...]
Nothing here is a sample. Struck metal is a set of damped resonators, water is a cloud of ringing bubbles, blasts are shaped noise sent
round a valley. House rule for the tuning: warm and round, no note above G4, brightness only as a short edge on top of something heavy."""
import sys, json, os, numpy as np, scipy.signal as ss
from numba import njit
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from make_music import svf, SR, saws, filt, peak, verb
R = np.random.default_rng(11); P2 = 2 * np.pi
T = lambda d: np.arange(int(d * SR)) / SR
note = lambda n: 440 * 2 ** (({'C': 0, 'D': 2, 'E': 4, 'F': 5, 'G': 7, 'A': 9, 'B': 11}[n[0]] + (n[1] == '#') + 12 * (int(n[-1]) + 1) - 69) / 12)
noise = lambda n: R.normal(size=n)
def pink(n):
    f = np.fft.rfftfreq(n, 1 / SR); X = np.fft.rfft(R.normal(size=n)) / np.sqrt(np.maximum(f, 20)) * 8; return np.fft.irfft(X, n)
def ad(t, a, d, p=1.): return np.minimum(1, t / max(a, 1e-4)) ** p * np.exp(-np.maximum(0, t - a) / d)
def sweep(x, f0, f1, q, mode, d=None, c=1.):                 # filter that travels from f0 to f1
    n = len(x); k = np.clip(np.arange(n) / ((d or n / SR) * SR), 0, 1) ** c; return svf(x, f0 * (f1 / f0) ** k, q, mode)
def end(n, k=.2): m = max(1, int(n * k)); w = np.ones(n); w[-m:] = np.cos(np.linspace(0, np.pi / 2, m)) ** 2; return w
def drop(f0, f1, tau, d, amp, shape=1.2):                    # falling thump: body of every hit
    t = T(d); f = f1 + (f0 - f1) * np.exp(-t / tau); return np.tanh(np.sin(P2 * np.cumsum(f) / SR) * shape) * np.minimum(1, t / .0015) * np.exp(-t / amp) * end(len(t))
def modal(fs, ds, gs, d, bend=0., soft=.0012):                # struck plate
    t = T(d); o = np.zeros(len(t))
    for f, dd, g in zip(fs, ds, gs): o += g * np.sin(P2 * f * (t + bend * (1 - np.exp(-t / .12)) * -.12) + R.random() * .4) * np.exp(-t / dd)
    return o * np.minimum(1, t / soft) * end(len(t))
def plate(f, d, n=9, damp=1., inh=.22):                      # partials of a dented panel: crowded, none in tune with another
    k = np.arange(1, n + 1); fs = f * (k ** (1 + inh)) * (1 + R.normal(size=n) * .06); ds = d / (1 + damp * (k - 1) * .55); gs = R.uniform(.45, 1, n) / k ** .75; return modal(fs, ds, gs, d * 6)
def crunch(d, tau, lo, hi, grains=0):                        # tearing: noise that comes in ragged little steps
    t = T(d); x = filt(noise(len(t)), [lo, hi], 'band'); e = np.exp(-t / tau)
    if grains: g = np.interp(t, np.linspace(0, d, grains), R.random(grains) ** 2.2); e = e * (.25 + 1.5 * g)
    return x * e * np.minimum(1, t / .0008)
def bubbles(d, n, f0, f1, tau, g=1., rise=.5, wide=.9):       # Minnaert: each bubble rings at a note set by its size and slides up as it nears the surface
    o = np.zeros((2, int(d * SR))); 
    for _ in range(n):
        at = R.exponential(tau) if tau > 0 else R.random() * d; f = np.exp(R.uniform(np.log(f0), np.log(f1))); dd = 12. / f + .012; m = int(dd * 6 * SR); i = int(at * SR)
        if i + m >= o.shape[1]: continue
        t = np.arange(m) / SR; x = np.sin(P2 * f * (t + rise * t * t / (2 * dd * 6))) * np.exp(-t / dd) * np.minimum(1, t / .002) * R.random() ** 1.5 * g * (f0 / f) ** .35; p = R.uniform(-wide, wide); o[0, i:i + m] += x * np.cos((p + 1) * np.pi / 4); o[1, i:i + m] += x * np.sin((p + 1) * np.pi / 4)
    return o
def st(x, p=0.): return np.stack([x * np.cos((p + 1) * np.pi / 4), x * np.sin((p + 1) * np.pi / 4)]) * 1.414
def wide(x, ms=11):                                           # a little width without losing the middle
    k = int(ms * SR / 1000); y = np.concatenate([np.zeros(k), x])[:len(x)]; return np.stack([x + .35 * y, x - .35 * y])
def mix(d, *L):
    o = np.zeros((2, int(d * SR)))
    for at, g, x in L:
        x = st(x) if x.ndim == 1 else x; i = int(at * SR); m = min(x.shape[1], o.shape[1] - i)
        if m > 0: o[:, i:i + m] += x[:, :m] * g
    return o
def valley(x, t60=2.4, lp=1500, wet=.5):                      # cliffs either side: three late slaps and a dark tail
    y = verb(x, t60, .05, 60, lp, 3) * wet; o = x + y
    for at, g, f in [(.31, .22, 1300), (.74, .15, 800), (1.25, .10, 500)]:
        i = int(at * SR); 
        if i < x.shape[1]: s = filt(x[::-1 if g == .15 else 1], f, 'low'); o[:, i:] += g * wet * 2 * s[:, :x.shape[1] - i]
    return o
def phone(x, k):                                              # small speakers have no bass: give the ear its overtones, and lean the sound a little towards the middle
    m = x.mean(0); lo = filt(m, 150, 'low'); p = np.abs(lo).max() + 1e-9; h = filt(filt(np.tanh(lo / p * 3.2) + .55 * np.abs(lo / p), 170, 'high'), 900, 'low', 1) * p; x = np.stack([filt(c, 105, 'high', 1) * k + c * (1 - k) for c in x]); return x + h * k * .95 + (peak(m, 420, 5, .5) - m) * k * .9
def out(x, rel=.05, k=.62):                                   # tidy ends, safe in mono
    n = x.shape[1]; rel = min(rel, n / SR); k_ = k; m = x.mean(0); x = phone(m + (x - m) * .62, k_); k = min(int(rel * SR), n); x[:, -k:] *= np.cos(np.linspace(0, np.pi / 2, k)) ** 2; return filt(x, 26, 'high')
sat = lambda x, k=1.5: np.tanh(x * k) / np.tanh(k)
def felt(n, d=.5, soft=.006, bright=1.):                      # a note struck with a felt hammer: a fundamental, two quiet partials and the thud of the key
    f = note(n) if isinstance(n, str) else n; t = T(d * 4); x = sum(g * np.sin(P2 * f * k * t * (1 + .0004 * k * k)) * np.exp(-t / (d / k ** .8)) for k, g in [(1, 1.), (2, .34 * bright), (3, .13 * bright), (4, .05 * bright)]); x += .16 * filt(noise(len(t)), [120, 700], 'band') * np.exp(-t / .02); return x * np.minimum(1, t / soft)
def horn(ns, d, cut=900, a=.03, r=.25, det=6):                # soft brass: detuned saws behind a filter that opens as it is blown
    t = T(d + r); o = np.zeros((2, len(t)))
    for n in ns: f = note(n); o += saws(np.full(len(t), f), 2 ** (np.array([-det, -1., det]) / 1200), np.array([-.4, 0., .4]), R.random(3))
    e = np.minimum(1, t / a) * np.where(t < d, 1 - .25 * t / d, .75 * np.exp(-(t - d) / r * 4)); fc = cut * (.30 + .9 * np.minimum(1, t / (a * 2.2)) * np.exp(-t / (d * 1.2))); return np.stack([svf(o[c], fc, .8, 0) for c in (0, 1)]) * e / len(ns) ** .6 * .5
def air(d, f, q, g=None, mode=1):                            # moving air: f and g are functions of 0..1
    n = int(d * SR); k = np.linspace(0, 1, n); fc = np.array([f(v) for v in np.linspace(0, 1, 200)]); fc = np.interp(k, np.linspace(0, 1, 200), fc); o = np.stack([svf(pink(n), fc, q, mode) for _ in (0, 1)]); m = o.mean(0); o = m + (o - m) * .7; e = np.interp(k, np.linspace(0, 1, 200), [g(v) for v in np.linspace(0, 1, 200)]); return o * e
hump = lambda p, a=1.6, b=2.4: (lambda v: (v / p) ** a if v < p else np.maximum(0, (1 - v) / (1 - p)) ** b)

S = {}
def snd(name, n=1, lufs=0):
    def w(f): S[name] = (f, n, lufs); return f
    return w
# ---- hits -------------------------------------------------------------------------------------------------------------
@snd('wall', 4)
def _(i):
    f = [148, 171, 132, 160][i]; return out(sat(mix(.75, (0, 1.0, drop(118, 47, .035, .5, .11)), (0, .70, plate(f, .11, 10)), (.004, .55, plate(f * 1.9, .05, 8)), (0, 1.7, crunch(.4, .05, 180, 2600, 26)), (.03, .60, crunch(.5, .12, 140, 1300, 40))), 1.3))
@snd('bump', 3)
def _(i):
    f = [205, 178, 232][i]; return out(sat(mix(.42, (0, .9, drop(150, 68, .02, .3, .06)), (0, .70, plate(f, .06, 7)), (0, 1.0, crunch(.2, .025, 200, 2200))), 1.1))
@snd('slam', 3)
def _(i):
    f = [96, 84, 107][i]; g = plate(f, .30, 12, .7, .30); t = T(1.2); gr = modal([f * 1.5, f * 2.31, f * 3.7], [.5, .38, .22], [.5, .4, .25], 1.2, 1.1) * (1 + .5 * np.sin(P2 * 31 * t))
    x = mix(1.9, (0, 1.25, drop(150, 36, .045, .9, .20)), (0, 2.1, crunch(.5, .045, 160, 3200, 30)), (0, .85, g), (.02, .42, gr), (.05, 1.0, crunch(.8, .18, 110, 900, 50))); return out(sat(x + verb(x, 1.3, .02, 80, 1400) * .32, 1.7), .3)
@snd('land', 3)
def _(i): return out(mix(.9, (0, 1.1, drop([104, 92, 116][i], 41, .05, .6, .13)), (0, .28, plate([170, 150, 190][i], .07, 6)), (.01, 1.1, air(.55, lambda v: 900 * (1 - v) + 160, .7, lambda v: (1 - v) ** 2.4, 0) * 3), (.12, .22, drop(66, 52, .05, .4, .10))), .2)
@snd('whip', 2)
def _(i): return out(mix(.62, (0, 2.4, air(.6, lambda v: 260 + 1150 * np.sin(np.pi * min(1, v * 1.25)) ** 2, 1.1, hump(.30))), (0, .55, drop(170, 62, .03, .3, .07)), (.0, .5, crunch(.12, .018, 200, 1900))), .1)
@snd('spin')
def _(i):
    d = .95; n = int(d * SR); t = T(d); w = 4; e = np.exp(-t / .55) * np.minimum(1, t / .02); x = svf(pink(n), 320 + 760 * (.5 - .5 * np.cos(P2 * w * t / .72)) * np.exp(-t / .6), 1.3, 1) * e * (.35 + .65 * (.5 - .5 * np.cos(P2 * w * t / .72))); p = np.sin(P2 * w * t / .72) * .75; y = np.stack([x * np.cos((p + 1) * np.pi / 4), x * np.sin((p + 1) * np.pi / 4)]) * 2.2; f = 82 * (1 + .9 * np.sin(np.pi * np.minimum(1, t / .8))); lo = np.sin(P2 * np.cumsum(f) / SR) * e * (.6 + .4 * np.cos(P2 * w * t / .72)); return out(y + st(sat(lo, 1.6)) * .34, .15)
# ---- speed ------------------------------------------------------------------------------------------------------------
def shove(d, g, ns, bright, swell):
    t = T(d); f = 1.0 - .5 * np.exp(-t / .10); o = sum(saws(note(n) * f, np.array([.994, 1., 1.0065]), np.array([-.7, 0., .7]), R.random(3)) for n in ns); fc = 170 + bright * hump(.16, 1.2, 2.2)(np.linspace(0, 1, 100))[0] if False else 170 + bright * np.interp(t / d, np.linspace(0, 1, 100), [hump(.16, 1.2, 2.2)(v) for v in np.linspace(0, 1, 100)]); o = np.stack([svf(o[c], fc, .9, 0) for c in (0, 1)]) * np.minimum(1, t / .012) * np.exp(-t / (d * .34)) / len(ns)
    jet = air(d, lambda v: 240 + 2100 * hump(.13, 1., 1.6)(v), .8, hump(.07, 1.1, 2.0)); low = air(d, lambda v: 210 - 90 * v, .7, hump(.10, 1., 1.5), 0); return mix(d, (0, 1.25, drop(158, 39, .055, 1.1, .26, 1.7)), (0, 1.15 * g, o), (0, 2.7 * g, jet), (.01, 1.9 * g, low), (0, .5, crunch(.16, .022, 240, 3400)), (.015, .40, plate(110, .10, 6)))
@snd('pad', 2)
def _(i): x = shove(1.7, 1., [['G2', 'D3', 'G3'], ['E2', 'B2', 'E3']][i], 1700, 0); return out(sat(x + verb(x, 1.2, .02, 90, 1800) * .20, 1.5), .5)
@snd('surge', 2)
def _(i): x = shove(2.4, 1.12, [['E2', 'B2', 'E3', 'G3'], ['G2', 'D3', 'G3', 'B3']][i], 2100, 0); return out(sat(x + verb(x, 1.8, .03, 80, 1600) * .28, 1.7), .8)
@snd('slip', 2)
def _(i): return out(mix(.85, (0, 2.3, air(.8, lambda v: 300 + 1500 * hump(.35)(v), 1.0, hump(.22))), (.02, .42, horn([['D3', 'A3'], ['E3', 'B3']][i], .28, 900, .05, .3)), (0, .5, drop(120, 58, .04, .4, .09))), .2)
@snd('go')
def _(i): x = shove(2.0, 1., ['E2', 'B2', 'E3'], 1500, 0); return out(sat(x, 1.5), .7)
@snd('cough')
def _(i): L = []; [L.append((at, g, sat(drop(f, 44, .03, .3, .07) , 1.8))) or L.append((at, g * .8, crunch(.2, .035, 120, 900, 12))) for at, g, f in [(0, 1., 130), (.13, .8, 118), (.24, .9, 124), (.41, .6, 105), (.62, .4, 98)]]; return out(mix(1.1, *L), .2)
@snd('pass', 3)
def _(i): p = [.8, -.8, .0][i]; x = air(.55, lambda v: 900 * np.exp(-((v - .42) / .24) ** 2) * (1.15 if v < .42 else .8) + 190, 1.2, lambda v: np.exp(-((v - .42) / .16) ** 2)); return out(mix(.6, (0, 1.9, x), (.16, .35, drop(92, 60, .06, .3, .07))), .1)
# ---- water ------------------------------------------------------------------------------------------------------------
def plunge(big):
    d = 5.2 if big else 2.4; n = int(d * SR); t = T(d); slap = crunch(.5, .06 if big else .035, 150, 3400); w = np.stack([svf(noise(n), 160 + (3400 if big else 2600) * np.exp(-t / (.55 if big else .28)), .6, 0) for _ in (0, 1)]) * (np.minimum(1, t / .01) * np.exp(-t / (1.0 if big else .42))); fall = np.stack([filt(pink(n), [260, 2100], 'band') for _ in (0, 1)]) * (np.minimum(1, t / .5) * np.exp(-np.maximum(0, t - .5) / .9) * (.5 + .5 * np.interp(t, np.linspace(0, d, 60), R.random(60))))
    x = mix(d, (0, 1.5 if big else 1.1, drop(120 if big else 135, 24 if big else 40, .12 if big else .06, 2.4 if big else .8, .75 if big else .20, 1.8)), (0, 1.1, slap), (0, 1.2, w), (.06, 1.0, bubbles(d - .2, 420 if big else 150, 150, 1100, .8 if big else .35, .5)), (0, 1.8 if big else .5, fall)); return x + verb(x, 2.4 if big else 1.2, .02, 60, 1300) * (.45 if big else .22)
@snd('dive')
def _(i):
    x = plunge(False); n = x.shape[1]; k = np.arange(n) / SR; return out(np.stack([svf(x[c], 380 + 3600 * np.exp(-k / .20), .6, 0) for c in (0, 1)]), .5)   # everything closes over
@snd('rise')
def _(i): x = plunge(False); n = x.shape[1]; t = T(n / SR); run = np.stack([filt(pink(n), [500, 3000], 'band') for _ in (0, 1)]) * np.minimum(1, t / .05) * np.exp(-t / .5) * 1.2; return out(x + run, .6)
@snd('sea')
def _(i): return out(sat(plunge(True), 1.4), 1.2)
# ---- fire -------------------------------------------------------------------------------------------------------------
@snd('charge')
def _(i):
    d = .50; t = T(d); k = t / d; f = 62 * (6.2 ** (k ** 1.5)); o = saws(f, np.array([.99, 1., 1.013]), np.array([-.6, 0, .6]), R.random(3)); o = np.stack([svf(o[c], 260 + 1500 * k ** 2, 1.4, 0) for c in (0, 1)]) * k ** 1.3 * .5; spit = np.zeros(len(t))
    for q in np.sort(R.random(26) ** .6) * d: j = int(q * SR); m = min(500, len(t) - j); spit[j:j + m] += filt(noise(500), [400, 2800], 'band')[:m] * np.exp(-np.arange(m) / 90) * (.4 + q / d)
    return out(mix(d, (0, 1., o), (0, .55, spit), (0, .8, air(d, lambda v: 200 + 900 * v, 1., lambda v: v ** 2))), .012)
def blast(seed, d=5.6, near=1.):
    n = int(d * SR); t = T(d); crack = sat(crunch(.16, .012, 220, 5200) * 3, 2.); body = np.stack([svf(noise(n), 95 + 3300 * np.exp(-t / .11) + 620 * np.exp(-t / .55), .55, 0) for _ in (0, 1)]) * (np.minimum(1, t / .004) * (np.exp(-t / .24) + .42 * np.exp(-t / .85))) * 1.5; roil = np.interp(t, np.linspace(0, d, 90), .35 + 1.1 * R.random(90)); L = [(0, 1.5, crack), (.004, 2.3, body * roil), (0, 1.9, drop(96, 23, .16, 2.6, .62, 2.2)), (.05, .9, drop(61, 30, .3, 2.2, .5))]
    for at, g in [(.17 + .05 * R.random(), .55), (.36 + .07 * R.random(), .42), (.66 + .1 * R.random(), .26)]: L += [(at, g, drop(88, 34, .06, .8, .16, 1.7)), (at, g * 1.1, st(crunch(.6, .09, 100, 1700, 18), R.uniform(-.6, .6)))]
    for _ in range(int(46 * near)): at = .28 + R.exponential(.62); f = np.exp(R.uniform(np.log(130), np.log(560))); L.append((at, .16 * R.random() ** 1.3 * np.exp(-at * .45), st(plate(f, .03 + 9 / f, 6), R.uniform(-.9, .9))))   # what comes down
    x = mix(d, *[l for l in L if l[0] < d - .1]); return out(sat(valley(x, 2.8, 1300, .5), 1.6), 1.6)
@snd('blast', 2)
def _(i): return blast(i)
@snd('clank', 6)
def _(i): f, d = [(168, .16), (205, .13), (142, .20), (290, .08), (345, .07), (255, .10)][i]; return out(sat(mix(d * 5 + .15, (0, .8, plate(f, d, 10, .8, .30)), (0, .5, drop(f * .8, f * .38, .012, .2, .035)), (0, .42, crunch(.14, .014, 220, 2800)), (.055 + .02 * i, .22, plate(f * 1.12, d * .5, 7))), 1.15), .08)
@snd('eject')
def _(i): return out(mix(.8, (0, 1.0, drop(108, 58, .03, .4, .09)), (0, 3.4, air(.7, lambda v: 700 * (1 - v) ** 1.5 + 190, .8, hump(.08, 1., 2.6))), (0, .7, filt(crunch(.2, .04, 120, 900), 700, 'low'))), .2)
@snd('chute')
def _(i):
    d = 1.5; t = T(d); fl = np.stack([svf(pink(len(t)), np.full(len(t), 520.), .9, 1) for _ in (0, 1)]) * (np.abs(np.sin(P2 * (9 + 5 * np.exp(-t / .3)) * t)) ** 3 * np.exp(-t / .45)) * 1.5; return out(mix(d, (0, 1.5, air(.22, lambda v: 260 + 700 * v, 1., lambda v: v ** 2.2)), (.17, 1.1, drop(150, 72, .025, .4, .07)), (.17, 1.7, crunch(.25, .035, 160, 1700)), (.2, 1.9, fl)), .4)
# ---- signals: always felt, brass or drum, always from the scale the score is in ---------------------------------------
def chord(d, L, rv=.25, lp=1700): x = mix(d, *L); return out(x + verb(x, 1.6, .02, 120, lp) * rv, .5)
@snd('light')
def _(i): return chord(.9, [(0, .9, felt('G2', .22)), (0, .75, felt('G3', .16)), (0, .7, drop(112, 78, .02, .4, .09)), (0, .25, horn(['G3'], .10, 700, .008, .1))], .12)
@snd('green')
def _(i): return chord(1.9, [(0, .8, horn(['G2', 'D3', 'G3', 'D4', 'G4'], .55, 1500, .012, .8)), (0, .7, felt('G4', .45)), (0, .6, felt('D4', .5)), (0, 1.1, drop(120, 41, .06, 1., .28)), (0, .4, felt('G3', .6))], .25)
@snd('strip')
def _(i): d = .9; t = T(d); h = np.sin(P2 * 98 * t) + .5 * np.sin(P2 * 196 * t) + .3 * np.sin(P2 * 293.7 * t); return out(mix(d, (0, .55, sat(h * (1 + .6 * np.sin(P2 * 24.5 * t)), 1.4) * ad(t, .10, .22)), (0, 1.3, air(d, lambda v: 260 + 900 * hump(.3)(v), 1.2, hump(.18)))), .3)
@snd('full')
def _(i): return chord(1.8, [(0, .6, felt('G3', .5)), (.07, .6, felt('B3', .5)), (.14, .65, felt('D4', .6)), (.02, .30, horn(['G2', 'D3'], .4, 700, .10, .5))], .32)
@snd('tier', 2)
def _(i): return chord(.7, [(0, .8, felt(['D3', 'G3'][i], .16)), (.055, .8, felt(['G3', 'D4'][i], .22)), (0, .4, drop(120, 82, .02, .2, .05))], .14)
@snd('clean')
def _(i): return chord(1.5, [(0, .55, felt('E3', .4)), (.055, .55, felt('G3', .4)), (.11, .55, felt('B3', .45)), (.165, .5, felt('E4', .5))], .30)
@snd('lap')
def _(i): return chord(2.2, [(0, .55, horn(['B2', 'B3'], .16, 1100, .02, .15)), (.20, .55, horn(['E3', 'E4'], .16, 1200, .02, .15)), (.40, .5, horn(['F#3', 'F#4'], .10, 1200, .02, .12)), (.54, .65, horn(['G3', 'G4', 'B3'], .50, 1300, .02, .7)), (.54, .8, drop(110, 49, .05, .7, .2)), (.54, .3, felt('G3', .5))], .35)
@snd('kod')
def _(i): return chord(2.0, [(0, 1.1, drop(118, 41, .06, .9, .24)), (0, .6, horn(['E2', 'B2', 'E3'], .22, 1200, .012, .2)), (.20, .7, horn(['G2', 'D3', 'G3', 'B3'], .55, 1400, .015, .8)), (.20, .7, drop(110, 49, .05, .7, .2))], .35)
@snd('win')
def _(i): return chord(4.6, [(0, .6, horn(['C3', 'G3', 'E4'], .34, 1300, .02, .25)), (.38, .6, horn(['D3', 'A3', 'F#4'], .34, 1400, .02, .25)), (.76, .75, horn(['G2', 'D3', 'G3', 'B3', 'D4', 'G4'], 1.9, 1700, .02, 1.6)), (0, .7, drop(104, 52, .05, .8, .22)), (.38, .7, drop(110, 58, .05, .8, .22)), (.76, 1.2, drop(110, 49, .07, 1.4, .45)), (.76, .4, felt('G3', 1.0)), (.90, .32, felt('B3', 1.0)), (1.04, .32, felt('D4', 1.0)), (1.18, .34, felt('G4', 1.1))], .45)
@snd('done')
def _(i): return chord(3.0, [(0, .5, horn(['C3', 'G3', 'E4'], .5, 900, .05, .4)), (.55, .55, horn(['G2', 'D3', 'G3', 'B3'], 1.2, 900, .06, 1.1)), (.55, .3, felt('G3', .9)), (.70, .28, felt('B3', .9))], .4)
@snd('deny')
def _(i): return out(mix(.5, (0, .9, filt(felt('D3', .06), 600, 'low')), (.10, .9, filt(felt('C#3', .09), 600, 'low')), (0, .6, drop(96, 70, .02, .3, .05))), .1)
@snd('tell')
def _(i): L = []; [L.append((k * .115, g, horn(['D4', 'A3'], .045, 1500, .008, .05, 9))) or L.append((k * .115, g * .7, drop(140, 98, .015, .15, .035))) for k, g in enumerate([.8, .9, 1., 1.1])]; return out(sat(mix(.6, *L), 1.6), .08)
@snd('back')
def _(i): return chord(1.6, [(0, 1.6, air(.55, lambda v: 220 + 900 * v ** 2, 1.1, lambda v: v ** 2.4 * (1 if v < .97 else (1 - v) / .03))), (.52, .7, felt('G3', .4)), (.52, .5, felt('D4', .45)), (.52, .8, drop(105, 62, .03, .4, .10))], .22)
@snd('seal')
def _(i): return out(mix(1.0, (0, 1.6, air(.55, lambda v: 1500 - 1100 * v, .9, hump(.12, 1., 1.8))), (.44, .8, drop(150, 92, .015, .2, .035)), (.44, .28, plate(210, .035, 6)), (.52, .4, drop(120, 88, .015, .2, .03))), .2)
# ---- the menus are sewn things: a tap on felt, a button pressed into a cushion, a page of cloth turned
@snd('move', 3)
def _(i): return out(mix(.22, (0, .8, filt(felt(note('D3') * [1, 1.06, .945][i], .035, .003), 900, 'low')), (0, .30, crunch(.08, .012, 260, 1500))), .05)
@snd('ok')
def _(i): return chord(.9, [(0, 1.0, drop(140, 84, .02, .3, .055)), (0, .5, felt('G3', .12)), (.065, .55, felt('D4', .20)), (0, .9, air(.22, lambda v: 700 - 380 * v, .8, hump(.1)))], .14)
@snd('no')
def _(i): return chord(.6, [(0, .6, felt('D4', .07)), (.06, .65, felt('A3', .12)), (0, .9, air(.24, lambda v: 380 + 300 * v, .8, hump(.4)))], .1)
@snd('stitch')
def _(i): return out(mix(.35, (0, 1.4, air(.3, lambda v: 500 + 700 * v, 1.4, hump(.55))), (.17, .5, filt(felt('G3', .03), 900, 'low'))), .06)
# ---- loops: written into the spectrum, so that they come round without a seam ----------------------------------------
def ring(d, f0, amp, width=0., rough=0., tilt=0.):            # partials on the grid of 1/d Hz, each split into a few that beat against each other
    n = int(round(d * SR)); o = []
    for c in (0, 1):
        X = np.zeros(n // 2 + 1, complex)
        for k in range(1, 400):
            f = f0 * k
            if f > 5200: break
            a = amp(f, k)
            if a < 1e-5: continue
            c0 = f * d
            for j, g in [(0, 1.), (1, .55), (-1, .5), (2, .3), (-2, .28), (3, .12)]:
                b = int(round(c0 + j * (1 + width * k))); 
                if 0 < b < len(X): X[b] += a * g * np.exp(1j * P2 * R.random())
            if rough:
                s = max(1, int(f0 * d * .30)); bs = np.arange(-s * 2, s * 2 + 1); ok = (int(c0) + bs > 0) & (int(c0) + bs < len(X)); X[int(c0) + bs[ok]] += a * rough * np.exp(-(bs[ok] / s) ** 2) * (R.normal(size=ok.sum()) + 1j * R.normal(size=ok.sum())) / np.sqrt(s)
        o.append(np.fft.irfft(X, n) * n / 60)
    o = np.stack(o); m = o.mean(0); return m + (o - m) * .8
def shape(d, f):                                              # noise of any colour, seamless
    n = int(round(d * SR)); fr = np.fft.rfftfreq(n, 1 / SR); a = f(np.maximum(fr, 1.)); return np.stack([np.fft.irfft(a * (R.normal(size=len(fr)) + 1j * R.normal(size=len(fr))), n) for _ in (0, 1)]) * np.sqrt(n) / 2
bell = lambda f, c, w: np.exp(-(np.log2(f / c) / w) ** 2)
LOOPS = {}
def lp(name, d):
    def w(f): LOOPS[name] = (f, d); return f
    return w
@lp('low', 4.0)     # the reactor: firing order of a big slow engine under a cowling
def _(d): return sat(ring(d, 41.25, lambda f, k: (1.0 if k % 3 == 0 else .55 if k % 2 == 0 else .8) * (bell(f, 80, 1.1) + .45 * bell(f, 260, .8) + .10 * bell(f, 900, .8)), .15, .25) * .8, 1.2)
@lp('mid', 4.0)     # the drive under load: two formants, like something with a throat
def _(d): return sat(ring(d, 82.5, lambda f, k: k ** -.5 * (.8 * bell(f, 165, .9) + .85 * bell(f, 520, .55) + .42 * bell(f, 1250, .5) + .08 * bell(f, 2600, .5)), .22, .5) * .8, 1.3)
@lp('fan', 4.0)     # the turbine: a hoarse, low whistle, more breath than note
def _(d): return ring(d, 330., lambda f, k: [0, 1., .42, .20, .06][k] if k < 5 else 0, .8, 1.6) * .6 + shape(d, lambda f: .010 * bell(f, 700, .7))
@lp('jet', 5.0)     # exhaust
def _(d): return shape(d, lambda f: .05 * (f / 200) ** -.75 * bell(f, 330, 1.7)) * 1.2
@lp('wind', 6.0)    # air over the hull, in gusts
def _(d): t = T(d)[:int(round(d * SR))]; g = 1 + .30 * np.sin(P2 * 3 * t / d) + .22 * np.sin(P2 * 7 * t / d + 1) + .15 * np.sin(P2 * 17 * t / d + 2); return shape(d, lambda f: .04 * bell(f, 620, 1.05) * (f / 500) ** -.2) * g * 1.1
@lp('under', 6.0)   # below the surface: the weight of it, and bubbles running past the hull
def _(d): n = int(round(d * SR)); b = bubbles(d * 2, 330, 140, 760, 0, .55); b = b[:, :n] + b[:, n:2 * n]; return shape(d, lambda f: .10 * bell(f, 75, 1.4) + .010 * bell(f, 420, .8)) + b * .8
@lp('mist', 5.0)    # cloud tearing past
def _(d): t = T(d)[:int(round(d * SR))]; g = .75 + .25 * np.sin(P2 * 4 * t / d) + .28 * np.sin(P2 * 9 * t / d + 2) + .22 * np.sin(P2 * 23 * t / d); return shape(d, lambda f: .035 * bell(f, 380, 1.2)) * np.maximum(.1, g) * 1.2
@lp('scrape', 3.0)  # hull along the wall: a plate that will not stop ringing
def _(d):
    n = int(round(d * SR)); t = np.arange(n) / SR; x = shape(d, lambda f: .012 * bell(f, 900, 1.1)); r = shape(d, lambda f: .11 * sum(g * bell(f, c, .045) for c, g in [(212, 1.), (347, .8), (503, .8), (744, .55), (1130, .4)])); gr = np.interp(t, np.linspace(0, d, 211), np.append(z := .3 + .9 * R.random(210) ** 1.5, z[0])); return (x * 1.4 + r) * gr
@lp('slide', 4.0)   # air brakes and thrusters sideways
def _(d): return shape(d, lambda f: .03 * bell(f, 520, .55) + .012 * bell(f, 1100, .5)) * 1.2
@lp('hum', 4.0)     # current climbing into the ship: G and D, and the arc's own rasp
def _(d): t = T(d)[:int(round(d * SR))]; return sat(ring(d, 98., lambda f, k: [0, 1., .7, .75, .3, .12, .16, .05, .05][k] if k < 9 else 0, .1, .12) * (1 + .45 * np.sin(P2 * 24.5 * t)) * .7, 1.2) + shape(d, lambda f: .012 * bell(f, 850, .6)) * (np.interp(t, np.linspace(0, d, 161), np.append(z := R.random(160) ** 4, z[0])) * 3.2)
@lp('surf', 7.0)    # the sea at a distance
def _(d): t = T(d)[:int(round(d * SR))]; return shape(d, lambda f: .05 * bell(f, 260, 1.5) * (f / 260) ** -.3) * (.55 + .30 * np.sin(P2 * t / d) + .18 * np.sin(P2 * 2 * t / d + 1.2))
@lp('shells', 5.0)  # ten thousand plates of shell stirring on the wave wall: a dry, wooden patter
def _(d):
    n = int(round(d * SR)); o = np.zeros((2, n * 2))
    for _ in range(900):
        f = np.exp(R.uniform(np.log(320), np.log(1300))); m = int(.05 * SR); i = R.integers(0, n); t = np.arange(m) / SR; x = np.sin(P2 * f * t) * np.exp(-t / .006) * R.random() ** 2 * (400 / f) ** .4; p = R.uniform(-1, 1); o[0, i:i + m] += x * (1 - p) / 2; o[1, i:i + m] += x * (1 + p) / 2
    return (o[:, :n] + o[:, n:]) * 1.2 + shape(d, lambda f: .006 * bell(f, 500, 1.0))

if __name__ == '__main__':
    from scipy.io import wavfile
    only = sys.argv[3:]; MARK, GAP, PRE = .10, .06, .12; parts, idx, at = [], dict(mark=MARK, one={}, loop={}), .4; parts.append(np.zeros((2, int(at * SR)))); parts[0][:, int(MARK * SR)] = .9
    def add(x):
        global at
        a = at; g = np.zeros((2, int(GAP * SR))); parts.extend([x, g]); at += (x.shape[1] + g.shape[1]) / SR; return a
    def loud(x):                                              # level of the loudest 120 ms, as the ear weighs it
        y = filt(peak(filt(x, 60, 'high', 1), 1800, 3, .6), 9000, 'low', 1); p = (y ** 2).mean(0); k = int(.12 * SR); p = np.convolve(p, np.ones(k) / k, 'same') if len(p) > k else np.full(1, p.mean()); return 10 * np.log10(p.max() + 1e-12)
    for nm, (f, n, _) in S.items():
        if only and nm not in only: continue
        idx['one'][nm] = []
        for i in range(n):
            x = f(i); q = np.abs(x).max(0); last = np.nonzero(q > q.max() * .0022)[0][-1]; x = x[:, :min(x.shape[1], last + 900)]; k = min(1800, x.shape[1] // 4); x[:, -k:] *= np.cos(np.linspace(0, np.pi / 2, k)) ** 2; g = min(10 ** ((-15 - loud(x)) / 20), .93 / np.abs(x).max()); x = x * g; idx['one'][nm].append([round(add(x), 5), round(x.shape[1] / SR, 5)])
    for nm, (f, d) in LOOPS.items():
        if only and nm not in only: continue
        x = f(d); x = x * min(10 ** ((-17 - loud(x)) / 20), .93 / np.abs(x).max()); k = int(PRE * SR); a = add(np.concatenate([x[:, -k:], x, x[:, :k]], 1)); idx['loop'][nm] = [round(a + PRE, 5), d]
    y = np.concatenate(parts, 1); wavfile.write(sys.argv[1], SR, (np.clip(y.T, -1, 1) * 32767).astype(np.int16)); json.dump(idx, open(sys.argv[2], 'w'), separators=(',', ':')); print('seconds', round(y.shape[1] / SR, 1), 'peak', round(float(np.abs(y).max()), 2))
