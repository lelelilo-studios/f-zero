"""Redwake Rift circuit builder (Ochra).

The centreline is flown, not drawn: every piece of road says how far it goes, how far it turns and
which way it points at the end, and the position is what comes out of following that. A few lengths
and angles are left free and solved so that the lap closes in all three directions.
Output: assets/ochra/track.json, sampled every ~2 m, in the same form as the first circuit.
"""
import json, sys, os
import numpy as np
from scipy.optimize import least_squares
from scipy.ndimage import gaussian_filter1d
from scipy.interpolate import PchipInterpolator
OUT = os.path.join(os.path.dirname(__file__), '..', 'assets', 'ochra')
D2R = np.pi/180
PIPE_R = 16.0                                                     # Old Main: one rides on the outside of it
Y0 = 566.                                                         # height of the start line

# name of the section, length or (radius, angle +left -right), then: bank (deg, into the bend), half-width, cup (1/radius the road is dished to), pitch points [(share of the piece, deg)], how freely the solver may stretch it
def S(sec, L, **k): return dict(sec=sec, L=float(L), a=0., R=0, **k)
def A(sec, R, a, bank, **k): return dict(sec=sec, L=abs(a)*D2R*R, a=float(a), R=float(R), bank=bank, **k)
LAYOUT = [
    S('Highwake', 560, hw=19, p=[(0, 0), (.8, 0)], free=1.5, tag='start'),
    A('Highwake', 380, -98, 24, hw=17, p=[(.75, -1.5)]),
    S('The Brink', 190, hw=16, p=[(.40, -3), (1, -24)], tag='brink'),
    S('The Throat', 220, hw=15, p=[(.55, -24)], cup=1/60., tag='throat'),
    A('The Throat', 235, 70, 46, hw=14.5, cup=1/52., p=[(0, -19), (1, -8)]),
    A('The Throat', 200, -106, 54, hw=14.5, cup=1/48., p=[(.5, -5)]),
    S('The Throat', 60, hw=14.5, cup=1/48., p=[(.5, -5)], free=.6),
    A('The Throat', 185, 98, 56, hw=14.5, cup=1/46., p=[(.5, -7)]),
    A('The Throat', 210, -84, 50, hw=14.5, cup=1/46., p=[(.5, -6)]),
    S('The Lantern', 260, hw=15, cup=1/52., p=[(.3, -3), (1, -2)], free=1., tag='lantern'),
    A('The Lantern', 300, 34, 26, hw=15.5, cup=1/80., p=[(.5, -1.5)]),
    S('The Window', 230, hw=16, p=[(.4, 0)], tag='window', free=.8),
    A('The Swell', 460, -58, 20, hw=17, p=[(.12, 3.), (.45, -3.6), (.8, 4.2)], tag='swell'),
    S('The Swell', 330, hw=17, p=[(.12, 5.2), (.30, 5.2), (.52, -4.5), (.9, -1.)], tag='hop1'),
    A('The Swell', 400, 40, 24, hw=17, p=[(.2, 3.5), (.55, -3.8), (.85, 3.)]),
    S('Leviathan', 560, hw=17, p=[(.1, 0), (.5, .8), (.9, 0)], free=1.4, tag='ribs'),
    A('The Swell', 380, -92, 28, hw=17, p=[(.2, -3.2), (.6, 4.2), (1, 5.4)]),
    S('The Swell', 300, hw=17, p=[(.22, 5.6), (.50, -5.), (.95, 0)], tag='hop2'),
    A('Redwall', 560, 34, 20, hw=18, p=[(.3, 0)], tag='storm'),
    A('Redwall', 400, -84, 28, hw=18, p=[(.5, 1.2)]),
    S('Redwall', 160, hw=18, p=[(.5, 0)], free=1.),
    A('Redwall', 420, 30, 24, hw=17, p=[(.5, -1.)]),
    S('Old Main', 260, hw=16, p=[(.5, 0)], tag='pipe0'),
    A('Old Main', 1500, 16, 0, hw=16, p=[(.3, 1.6), (.75, -1.6)], tag='pipe'),
    A('Old Main', 1300, -20, 0, hw=16, p=[(.3, 1.4), (.75, -1.5)]),
    S('Old Main', 230, hw=16, p=[(.5, 0)], tag='pipe1', free=1.),
    S('The Well', 150, hw=16, p=[(1, -3)], tag='well0'),
    A('The Well', 182, -420, 52, hw=15.5, cup=1/70., p=[(.05, -8.4), (.94, -8.4)], tag='well'),
    S('The Geode', 200, hw=16, p=[(.4, -3), (1, 0)], tag='geode'),
    A('The Geode', 330, 46, 18, hw=17, cup=1/34., p=[(.5, 0)]),
    A('The Geode', 300, -52, 18, hw=17, cup=1/34., p=[(.6, 1)]),
    S('The Geode', 180, hw=17, cup=1/40., p=[(1, 1.)], free=.8, tag='geode1'),
    A('Grand Terrace', 640, 40, 16, hw=18, p=[(.4, 2.2), (.9, 0)], tag='terrace'),
    S('Grand Terrace', 420, hw=19, p=[(.5, -1.)], free=2.2),
    A('Grand Terrace', 560, -34, 20, hw=19, p=[(.5, 0)]),
    S('Grand Terrace', 200, hw=18, p=[(.5, 0)], free=2.),
    A('Grand Terrace', 330, -80, 34, hw=18, p=[(.5, .5)]),
    S('The Leap', 420, hw=16.5, p=[(.15, 0), (.40, 6.2), (.52, 6.2), (.86, -5), (1, 0)], tag='leap'),
    S('The Leap', 150, hw=16.5, p=[(.5, 0)], free=1.2),
    S('The Chimney', 330, hw=15, cup=1/60., p=[(.10, 2), (1, 87)], tag='chim'),
    S('The Chimney', 200, hw=15, cup=1/60., p=[(0, 87), (1, 87)], free=2., tag='shaft'),
    S('Skyline', 270, hw=16, p=[(.02, 87), (1, -1)], tag='top'),
    S('Skyline', 120, hw=17, p=[(.5, 0)], free=1.),
    A('Skyline', 420, 46, 20, hw=18, p=[(.5, 0)]),
    A('Skyline', 420, -46, 20, hw=19, p=[(.5, 0)]),
    S('Highwake', 260, hw=19, p=[(.5, 0)], free=1.5),
]
NET = -720.
free = np.array([s.get('free', .25 if not s['R'] else .12) for s in LAYOUT])

def box(x, w, mode='wrap'):
    for _ in range(2):
        c = np.concatenate([x[-w:], x, x[:w]]) if mode == 'wrap' else np.pad(x, w, mode='edge'); x = np.convolve(c, np.ones(w)/w, 'same')[w:-w]
    return x
def fly(q, ds=1.0):
    """q: stretch of every piece (length for straights, angle for bends)"""
    L = np.array([s['L'] for s in LAYOUT])*q; ang = np.array([s['a'] for s in LAYOUT])*q; e = np.concatenate([[0], np.cumsum(L)]); n = int(e[-1]/ds); s = (np.arange(n)+.5)*e[-1]/n; h = e[-1]/n
    i = np.clip(np.searchsorted(e, s, side='right')-1, 0, len(L)-1); k = np.diff(np.interp(np.arange(n+1)*h, e, np.concatenate([[0], np.cumsum(ang*D2R)])))/h; k = box(k, max(3, int(round(35.5/h))*2+1) if h > 1.5 else 71); k += (NET*D2R-k.sum()*h)/(n*h)
    pp = [(e[j]+f*L[j], v) for j, seg in enumerate(LAYOUT) for f, v in seg['p']]; ps, pv = np.array(pp).T; T = e[-1]; pit = np.interp(s, np.concatenate([ps-T, ps, ps+T]), np.concatenate([pv]*3))*D2R; pit = box(pit, 45 if h < 1.5 else 11)
    hd = np.pi+np.cumsum(k)*h-k*h/2; t = np.stack([np.cos(pit)*np.cos(hd), np.sin(pit), -np.cos(pit)*np.sin(hd)], 1)
    return dict(e=e, s=s, h=h, k=k, pit=pit, hd=hd, t=t, P=np.cumsum(t, 0)*h-t*h/2, end=t.sum(0)*h, i=i, n=n)
def solve():
    N = len(LAYOUT); w = np.array([(1/(.22*f)) for f in free])
    def res(q): f = fly(q, 4.); a = sum(s['a']*x for s, x in zip(LAYOUT, q)); return np.concatenate([f['end']*.2, [(a-NET)*2.], (q-1)*w])
    r = least_squares(res, np.ones(N), bounds=(np.full(N, .45), np.full(N, 2.2)), max_nfev=60); q = r.x
    for _ in range(8):                                             # polish the last centimetres on the free straights
        f = fly(q); J = []; ix = [j for j, s in enumerate(LAYOUT) if not s['R'] and s.get('free', 0) >= .6]
        for j in ix: d = q.copy(); d[j] += .01; J.append((fly(d)['end']-f['end'])/.01)
        J = np.array(J).T; q[ix] -= np.linalg.lstsq(J, f['end'], rcond=None)[0]
        if np.abs(f['end']).max() < .02: break
    print('closing error', fly(q)['end'].round(3), 'stretch', {LAYOUT[j]['sec']+str(j): round(float(q[j]), 2) for j in range(N) if abs(q[j]-1) > .08}); return q
def ramp(x, a, b): x = np.clip((np.asarray(x, float)-a)/(b-a), 0, 1); return x*x*x*(x*(6*x-15)+10)

def make():
    q = solve(); f = fly(q); n, h, e, i = f['n'], f['h'], f['e'], f['i']; s = f['s']; P = f['P']-np.outer((np.arange(n)+.5)/n, f['end']); tag = {seg['tag']: j for j, seg in enumerate(LAYOUT) if 'tag' in seg}; at = lambda t, x=0.: float(e[tag[t]]+x*(e[tag[t]+1]-e[tag[t]]))
    P -= P[int(at('start', .5)/h)]; P[:, 1] += Y0
    get = lambda k, d=0.: np.array([seg.get(k, d) for seg in LAYOUT])[i]
    sg = np.sign(np.array([seg['a'] for seg in LAYOUT]))[i]; bank = box(get('bank')*sg*D2R, 111); hw = gaussian_filter1d(get('hw', 16.), 26, mode='wrap'); cup = gaussian_filter1d(get('cup'), 26, mode='wrap')
    # Old Main: the flat road folds down round the pipe until its edges meet underneath, and unfolds again
    w = [at('pipe0', .35), at('pipe'), at('pipe1', .30), at('pipe1', 1.)]; up, dn = ramp(s, w[0], w[1]), 1-ramp(s, w[2], w[3]); z = np.minimum(up, dn); zone = (s > w[0]) & (s < w[3]); half = np.pi*z; W = 16+(np.pi*PIPE_R-16)*z; hw = np.where(zone, W, hw); cup = np.where(zone, -half/W, cup)
    T = np.roll(P, -1, 0)-np.roll(P, 1, 0); T /= np.linalg.norm(T, axis=1, keepdims=True); pit, hd = f['pit'], f['hd']
    U = np.stack([-np.sin(pit)*np.cos(hd), np.cos(pit), np.sin(pit)*np.sin(hd)], 1); U -= T*(T*U).sum(1, keepdims=True); U /= np.linalg.norm(U, axis=1, keepdims=True); R = np.cross(T, U)
    U2 = U*np.cos(-bank)[:, None]+R*np.sin(-bank)[:, None]
    ds = np.linalg.norm(np.roll(P, -1, 0)-P, axis=1); SS = np.concatenate([[0], np.cumsum(ds)[:-1]]); L = ds.sum(); N = int(round(L/2)); g = np.arange(N)*L/N; I = lambda v: np.interp(g, np.append(SS, L), np.append(v, v[0])); F = lambda A: np.stack([I(A[:, c]) for c in range(3)], 1)
    PP, TT, UU = F(P), F(T), F(U2); TT /= np.linalg.norm(TT, axis=1, keepdims=True); UU -= TT*(TT*UU).sum(1, keepdims=True); UU /= np.linalg.norm(UU, axis=1, keepdims=True); k = I(f['k']*np.cos(0*pit))
    m = lambda t, x=0., o=0.: float(np.interp(at(t, x)+o, s, SS) % L); W = np.pi*PIPE_R
    gaps = [[m('hop1', .30, 0), m('hop1', .30, 62), 120], [m('hop2', .22, 0), m('hop2', .22, 78), 130], [m('leap', .52, 0), m('leap', .52, 150), 186]]
    # which of its three jumps a gap is, how fast one has to be going to make it
    pads = [(m('start', .45), -8), (m('brink', 0, 20), 0), (m('lantern', .15), 0), (m('window', .1), -7), (m('window', .1), 7), (m('hop1', .02), 0), (m('ribs', .22), 9), (m('ribs', .55), -9), (m('hop2', 0, -20), 0), (m('storm', .35), 8), (m('storm', 0, 1250), -8)]
    a, b = m('pipe', .06), m('pipe1', .1); pads += [(a+(b-a)*x, (W*y+W) % (2*W)-W) for x, y in ((0, 0), (.13, .32), (.26, .66), (.39, 1.), (.52, 1.34), (.65, 1.66), (.78, 1.93))]        # a trail of seven that winds once round the pipe
    pads += [(m('well', .12), 6), (m('well', .42), -7), (m('well', .74), 6), (m('geode', .5), 0), (m('geode1', .5), 0), (m('terrace', .4), 9), (m('terrace', 0, 900), -8), (m('leap', .06), -6), (m('leap', .06), 6), (m('chim', .02), 0), (m('shaft', .3), 0), (m('top', .98), -7)]
    charge = [[m('start', .10), m('start', .36), 5.5, 15.], [m('ribs', .62), m('ribs', .98), -5, 5], [m('pipe', .45), m('pipe', 1.0, 60), W-6, W+6], [m('geode', .8), m('geode', 1., 200), -11.5, -2.5], [m('leap', 1., 20), m('leap', 1., 140), 5, 13]]
    secs = []; [secs.append([seg['sec'], round(float(np.interp(e[j], s, SS)) if j else 0., 1)]) for j, seg in enumerate(LAYOUT) if j == 0 or seg['sec'] != LAYOUT[j-1]['sec']]
    d = dict(name='Redwake Rift', world='ochra', length=L, n=N, start=m('start', .62), gaps=gaps, gap=gaps[2][:2], pipe=[float(np.interp(x, s, SS)) for x in w], floor=8., marks={t: round(m(t), 1) for t in tag}, sections=secs, pads=[[round(a, 1), round(b, 2)] for a, b in pads], charge=[[round(x, 1) for x in c] for c in charge],
             pos=PP.round(3).ravel().tolist(), tan=TT.round(5).ravel().tolist(), up=UU.round(5).ravel().tolist(), hw=I(hw).round(3).tolist(), cup=I(cup).round(6).tolist(), k=k.round(6).tolist())
    return d
if __name__ == '__main__':
    d = make(); os.makedirs(OUT, exist_ok=True); json.dump(d, open(OUT+'/track.json', 'w'), separators=(',', ':')); P = np.array(d['pos']).reshape(-1, 3); T = np.array(d['tan']).reshape(-1, 3); N = d['n']
    seg = np.linalg.norm(np.roll(P, -1, 0)-P, axis=1); print('L %.0f n %d seg %.3f..%.3f' % (d['length'], N, seg.min(), seg.max()), 'min R %.0f' % (1/np.abs(d['k']).max())); print(d['marks']); print('gaps', np.round(d['gaps'], 0).tolist(), 'pipe', np.round(d['pipe']).tolist())
    dT = np.gradient(T, axis=0)/2; U = np.array(d['up']).reshape(-1, 3); kv = (dT*U).sum(1); print('vertical curvature radius: crest %.0f sag %.0f' % (1/kv.min(), 1/kv.max())); st = 2
    i, j = np.triu_indices(N//4, 40); Q = P[::4]; dd = np.linalg.norm(Q[i]-Q[j], axis=1); w = (j-i) < N//4-40; o = np.argsort(dd[w])[:4000]; seen = []
    for x in o:
        a, b = i[w][x]*8, j[w][x]*8
        if all(abs(a-c)+abs(b-e) > 500 for c, e in seen): seen.append((a, b)); print('close: %.0f m between %d and %d (dy %.0f)' % (dd[w][x], a, b, Q[i[w][x]][1]-Q[j[w][x]][1]))
        if len(seen) > 6: break
    if len(sys.argv) > 1:
        import matplotlib; matplotlib.use('Agg'); import matplotlib.pyplot as plt
        f, ax = plt.subplots(1, 2, figsize=(20, 9)); ax[0].scatter(P[:, 0], P[:, 2], c=P[:, 1], s=3, cmap='turbo'); ax[0].invert_yaxis(); ax[0].axis('equal'); ax[0].grid(); ax[1].plot(np.arange(N)*2, P[:, 1])
        for t, s0 in d['marks'].items(): p = P[int(s0/2) % N]; ax[0].text(p[0], p[2], t, fontsize=9); ax[1].axvline(s0, c='.85'); ax[1].text(s0, 20, t, rotation=90, fontsize=8)
        plt.tight_layout(); plt.savefig(sys.argv[1], dpi=60)
