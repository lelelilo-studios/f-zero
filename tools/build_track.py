"""Saltglass Strait circuit builder.

The centreline is authored as a curvature profile (straights + arcs joined by
clothoids), so lateral g never steps. Three free lengths are solved so the lap
closes exactly. Output: assets/track.json, sampled every ~2 m.
"""
import json, sys, os
import numpy as np
from scipy.optimize import least_squares
from scipy.ndimage import gaussian_filter1d
OUT = os.path.join(os.path.dirname(__file__), '..', 'assets')
D2R = np.pi / 180

# kind, name, length | radius, angle(+left/-right), bank deg (toward the inside)
LAYOUT = [
    ('S', 'Lantern Quay',      640),
    ('A', 'Gannet Sweep',      340, -105, 30),
    ('S', 'Gannet Sweep',      130),
    ('A', 'The Needles',       240,  60, 24),
    ('S', 'The Needles',       50),
    ('A', 'The Needles',       235, -80, 24),
    ('S', 'The Needles',       50),
    ('A', 'The Needles',       270,  52, 20),
    ('S', 'Blowhole Drop',     260),
    ('A', 'The Blowhole',      310, -95, 34),
    ('S', 'The Leap',          640),
    ('A', 'Kingfisher Tower', 240, -150, 36),
    ('A', 'Kingfisher Tower', 185, -115, 40),
    ('S', 'Overlook',          330),
    ('A', 'Cormorant',         128, 158, 14),
    ('S', 'Cormorant',         90),
    ('A', 'Cormorant',         190, -46, 14),
    ('S', 'Sunline',           1150),
    ('A', 'Homeward',          330, -100, 32),
]
TOTAL = -360.0
def params(): return np.array([s[2] if s[0] == 'S' else s[3] for s in LAYOUT], float)

def build(p, ds=1.0):
    k, bank, names, marks = [], [], [], []
    for s, v in zip(LAYOUT, p):
        if s[0] == 'S':
            n = max(2, int(round(v / ds))); k += [0.0]*n; bank += [0.0]*n
        else:
            th = v * D2R; L = abs(th) * s[2]; n = max(2, int(round(L / ds)))
            k += [th / (n*ds)]*n; bank += [np.sign(th)*s[4]*D2R]*n
        if not marks or marks[-1][0] != s[1]: marks.append([s[1], len(names)])
        names += [s[1]]*n
    k = np.array(k); bank = np.array(bank)
    def ease(x, w):   # box filter twice => clothoid-like easing
        for _ in range(2):
            c = np.concatenate([x[-w:], x, x[:w]]); x = np.convolve(c, np.ones(w)/w, 'same')[w:-w]
        return x
    return ease(k, 81), ease(bank, 121), names, marks

def integrate(k, ds=1.0, h0=0.0):
    h = h0 + np.cumsum(k)*ds
    x = np.cumsum(np.cos(h))*ds; z = -np.cumsum(np.sin(h))*ds   # +angle = left, y-up, x east, z south
    return x, z, h

def fast_end(p):   # exact arc maths, no rounding, for the solver
    x = z = h = 0.0
    for s, v in zip(LAYOUT, p):
        if s[0] == 'S': x += v*np.cos(h); z -= v*np.sin(h)
        else:
            th = v*D2R; R = s[2]*np.sign(th)
            x += R*(np.sin(h+th)-np.sin(h)); z += R*(np.cos(h+th)-np.cos(h)); h += th
    return x, z, h

def solve():
    p0 = params(); w = np.array([1/250. if s[0] == 'S' else 1/18. for s in LAYOUT])
    lo = np.array([max(30, s[2]*.35) if s[0] == 'S' else -400 for s in LAYOUT]); hi = np.array([s[2]*2.0 if s[0] == 'S' else 400 for s in LAYOUT])
    def f(p):
        x, z, h = fast_end(p); return np.concatenate([[x, z, (h/D2R-TOTAL)*10], (p-p0)*w])
    r = least_squares(f, p0, bounds=(lo, hi)); p = r.x
    for _ in range(6):   # polish against the eased, discretised curve
        k, *_ = build(p); x, z, h = integrate(k); ex, ez = x[-1], z[-1]
        J = np.zeros((2, len(p)))
        b0 = np.array(fast_end(p)[:2])
        for i in range(len(p)):
            q = p.copy(); q[i] += .1; J[:, i] = (np.array(fast_end(q)[:2])-b0)/.1
        S = np.array([i for i, s in enumerate(LAYOUT) if s[0] == 'S'])
        p[S] -= np.linalg.lstsq(J[:, S], np.array([ex, ez]), rcond=None)[0]
    return p

from scipy.interpolate import PchipInterpolator
def prof(pts, n, sm):
    """periodic smooth profile through (s, value) points"""
    s, v = np.array(pts, float).T
    S = np.concatenate([s-n, s, s+n]); V = np.concatenate([v, v, v])
    return gaussian_filter1d(PchipInterpolator(S, V)(np.arange(n)), sm, mode='wrap')

def make():
    p = solve(); k, bank, names, marks = build(p); x, z, h = integrate(k); n = len(k)
    M = {m: i for m, i in marks}
    x -= x[-1]*np.linspace(0, 1, n); z -= z[-1]*np.linspace(0, 1, n)      # absorb the last ~1 m
    cx, cz = 250., 1150.; x -= cx; z -= cz
    ND, BH, LP, KF, OV, CO, SU, HW = [M[q] for q in ('The Needles','Blowhole Drop','The Leap','Kingfisher Tower','Overlook','Cormorant','Sunline','Homeward')]
    CV = M['The Blowhole']
    lip, land = LP+230, LP+385                                              # the gap
    y = prof([(0,25),(300,25),(520,27),(ND,60),(ND+330,70),(ND+640,62),(BH-30,74),(BH+70,70),(CV+60,33),(CV+230,19),(LP-20,17),(LP+110,21),
              (lip,37),(land,25),(land+120,20),(KF,22),((KF+OV)//2,54),(OV,84),(OV+130,90),(CO+160,84),(CO+420,70),(SU,60),
              (SU+250,52),(SU+520,50),(SU+900,44),(HW,38),(HW+400,28)], n, 14)
    roll = np.zeros(n)                                                       # Sunline corkscrew
    c0, c1 = SU+500, SU+930
    t = np.clip((np.arange(n)-c0)/(c1-c0), 0, 1); roll = -2*np.pi*(t*t*t*(t*(6*t-15)+10))
    hw = prof([(0,19),(420,19),(560,16),(ND,15),(CV-60,15),(CV+40,17),(LP,17),(lip,16),(land,18),(land+150,16),(OV,15),(CO,15),(CO+430,15),(SU+80,17),(c0-40,16),(c1+40,16),(HW+60,17),(n-60,19)], n, 20)
    cup = prof([(0,0),(CV-40,0),(CV+80,1/34.),(LP-60,1/34.),(LP+60,0),(KF+80,0),(KF+260,1/70.),(OV-160,1/70.),(OV,0),(n-1,0)], n, 20)
    P = np.stack([x, y, z], 1)
    T = np.roll(P, -1, 0)-np.roll(P, 1, 0); T /= np.linalg.norm(T, axis=1, keepdims=True)
    U0 = np.array([0, 1., 0]); U = U0 - T*(T@U0)[:, None]; U /= np.linalg.norm(U, axis=1, keepdims=True)
    R = np.cross(T, U)                                                       # right-hand side of travel
    a = -(bank) + roll                                                       # +bank = left turn = raise the right side
    c, si = np.cos(a)[:, None], np.sin(a)[:, None]
    U2 = U*c + R*si; R2 = R*c - U*si
    ds = np.linalg.norm(np.roll(P, -1, 0)-P, axis=1); S = np.concatenate([[0], np.cumsum(ds)[:-1]]); L = ds.sum()
    # resample uniformly in true 3-D arc length, ~2 m
    N = int(round(L/2)); q = np.arange(N)*L/N
    f = lambda v: np.interp(q, np.append(S, L), np.append(v, v[0]))
    F = lambda A: np.stack([f(A[:, i]) for i in range(3)], 1)
    PP, TT, UU = F(P), F(T), F(U2)
    TT /= np.linalg.norm(TT, axis=1, keepdims=True); UU -= TT*(TT*UU).sum(1, keepdims=True); UU /= np.linalg.norm(UU, axis=1, keepdims=True)
    sm = lambda i: float(np.interp(i, np.arange(n), S))
    gap = [sm(lip), sm(land)]
    pads = [(sm(140),-9.5),(sm(M['Gannet Sweep']+470),8),(sm(ND+300),-7),(sm(BH+70),0),(sm(LP+120),-6),(sm(LP+120),6),(sm(KF+430),9),(sm(OV+60),-7),(sm(SU+70),-10),(sm(SU+330),-10),(sm(c1+90),0),(sm(HW+330),9)]
    charge = [[sm(SU+130), sm(SU+430), 5.5, 15.0], [sm(land+110), sm(land+230), -14.0, -7.0]]
    d = dict(name='Saltglass Strait', length=L, n=N, start=sm(330), gap=gap, tunnel=[sm(CV+30), sm(LP+30)], corkscrew=[sm(c0), sm(c1)],
             sections=[[m, sm(i)] for m, i in marks], pads=[[a, b] for a, b in pads], charge=charge,
             pos=PP.round(3).ravel().tolist(), tan=TT.round(5).ravel().tolist(), up=UU.round(5).ravel().tolist(), hw=f(hw).round(3).tolist(), cup=f(cup).round(5).tolist(), k=f(k).round(6).tolist())
    return d

if __name__ == '__main__':
    d = make(); os.makedirs(OUT, exist_ok=True); json.dump(d, open(os.path.join(OUT, 'track.json'), 'w'), separators=(',', ':'))
    P = np.array(d['pos']).reshape(-1, 3); N = d['n']
    seg = np.linalg.norm(np.roll(P,-1,0)-P,axis=1); print('L', d['length'], 'n', N, 'seg', seg.min(), seg.max(), 'gap', d['gap'], 'tunnel', d['tunnel'])
    T = np.array(d['tan']).reshape(-1,3); print('max slope %.3f min %.3f'%(T[:,1].max(), T[:,1].min()), 'min R', 1/np.abs(d['k']).max())
    ky = np.gradient(np.arcsin(T[:,1]), 2); print('vertical R min crest/sag', 1/ky.min(), 1/ky.max())
    # clearance between non-adjacent decks
    i, j = np.triu_indices(N//4, 30); A = P[::4]; dd = np.linalg.norm(A[i][:, [0,2]]-A[j][:, [0,2]], axis=1); w = (j-i) < N//4-30
    m = dd[w].argmin(); print('closest decks (plan)', dd[w][m], 's', i[w][m]*8, j[w][m]*8, 'dy', A[i[w][m]][1]-A[j[w][m]][1]); print(d['sections'])
    if len(sys.argv) > 1:
        import matplotlib; matplotlib.use('Agg'); import matplotlib.pyplot as plt
        f, ax = plt.subplots(1, 2, figsize=(16, 6)); ax[0].scatter(P[:,0], P[:,2], c=P[:,1], s=2, cmap='turbo'); ax[0].invert_yaxis(); ax[0].axis('equal'); ax[0].grid()
        ax[1].plot(np.arange(N)*2, P[:,1]); [ax[1].axvline(s, c='.8') or ax[1].text(s, 95, m, rotation=90, va='top', fontsize=7) for m, s in d['sections']]; plt.savefig(sys.argv[1], dpi=70)
