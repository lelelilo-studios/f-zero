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

def ramp(x, a, b): x = np.clip((np.asarray(x, float)-a)/(b-a), 0, 1); return x*x*x*(x*(6*x-15)+10)

# ---- set pieces, spliced into the two long straights of the plan above. They leave the road heading exactly the way it came, so everything between
# the two splices (the "north" block: Blowhole to the head of Sunline) moves as one rigid piece and the scenery around it moves with it.
PIPE_R = 17.0                                                     # the glass tube: full circle, drivable all the way round
UNDER = dict(len=1180., r=520.)                                   # metres of road added on the seabed, radius of its S-bend
LOOP = dict(r=70., ease=150., drift=50.)                          # radius over the top, metres of easing at each end, how far it steps aside

def sbend(ang):
    """straight, right, left, straight: returns k(s) at 1 m, net heading change zero"""
    n = int(UNDER['len']); m = max(4, int(round(abs(ang)*UNDER['r']))); k = np.zeros(n); c = 640; g = 30; q = np.sign(ang)/UNDER['r']
    k[c-g-m:c-g] = -abs(ang)*np.sign(ang)/m; k[c+g:c+g+m] = abs(ang)*np.sign(ang)/m
    for _ in range(2): k = np.convolve(k, np.ones(61)/61, 'same')
    return k
def path(k, h0): h = h0+np.cumsum(k); return np.cumsum(np.cos(h)), -np.cumsum(np.sin(h)), h
def loop():
    """vertical loop in its own plane at 1 m: forward, up, sideways, pitch"""
    R, E, D = LOOP['r'], LOOP['ease'], LOOP['drift']; n = int(round(2*np.pi*R+E)); s = np.arange(n)+.5; kv = np.minimum(ramp(s, 0, E), 1-ramp(s, n-E, n)); th = np.cumsum(kv); th *= 2*np.pi/th[-1]; th -= th[0]*.5
    return np.cumsum(np.cos(th)), np.cumsum(np.sin(th)), D*ramp(s, .10*n, .90*n), th

# ---- the Ladder: the road pulls up to the vertical, climbs through the cloud and out of the air, goes over the top and drops straight into the sea.
# It stands on the straight that used to run down to the water, in one vertical plane but for a lazy weave, so nothing else on the map has to move.
SKY = dict(r1=215., r2=285., r3=112., e1=90., e2=230., e3=70., up=1010., weave=22., fall=13.)
def ladder(F, y0, y1):
    """1 m samples of: metres forward, height, metres to the right, pitch. F: metres forward from one end to the other. The two free numbers, how far past
    the vertical the walls lean and how long the way down is, are solved so that both ends meet the road"""
    def arc(ang, r, e):                                                    # turn through ang, easing in and out over e metres
        n = int(round(abs(ang)*r+e)); s = np.arange(n)+.5; kv = np.minimum(ramp(s, 0, e), 1-ramp(s, n-e, n)); return kv*ang/kv.sum()
    def go(d, dn):
        a = np.pi/2+d; k = np.concatenate([arc(a, SKY['r1'], SKY['e1']), np.zeros(int(SKY['up'])), arc(-2*a, SKY['r2'], SKY['e2']), np.zeros(int(dn)), arc(a, SKY['r3'], SKY['e3'])]); th = np.cumsum(k)-k/2; g = dn/int(dn); w = np.ones(len(k)); m = len(arc(a, SKY['r3'], SKY['e3'])); w[len(k)-m-int(dn):len(k)-m] = g
        return np.cumsum(np.cos(th)*w), y0+np.cumsum(np.sin(th)*w), th, m
    def f(q): x, y, _, _ = go(q[0], q[1]*1000); return [(x[-1]-F)/100, (y[-1]-y1)/100]
    q = np.array([.25, 1.2])
    for _ in range(60):
        e = np.array(f(q)); J = np.stack([(np.array(f(q+[1e-2, 0]))-e)/1e-2, (np.array(f(q+[0, 2e-2]))-e)/2e-2], 1); q = q-.8*np.linalg.solve(J, e)
        if abs(e).max() < 2e-5: break
    x, y, th, m = go(q[0], q[1]*1000); n = len(x); i = np.arange(n); a, b = 420, 420+int(SKY['up'])+200; c, d = n-m-int(q[1]*1000), n-m
    l = SKY['weave']*np.sin(2*np.pi*np.clip((i-a)/(b-a), 0, 1))*ramp(i, a, a+300)*(1-ramp(i, b-300, b))-SKY['fall']*np.sin(2*np.pi*np.clip((i-c)/(d-c), 0, 1))*ramp(i, c, c+300)*(1-ramp(i, d-300, d))
    print('ladder: walls lean %.1f deg past vertical, %d m of road, top at %.0f m, ends off by %.3f %.3f' % (q[0]/D2R, n, y.max(), x[-1]-F, y[-1]-y1)); return x, y, l, th

def make():
    p = solve(); k, bank, names, marks = build(p); x, z, h = integrate(k); n0 = len(k)
    M = {m: i for m, i in marks}
    x -= x[-1]*np.linspace(0, 1, n0); z -= z[-1]*np.linspace(0, 1, n0)    # absorb the last ~1 m
    cx, cz = 250., 1150.; x -= cx; z -= cz
    j1 = M['Blowhole Drop']+100; j2 = M['Sunline']+640                     # the splices, both on dead straight road
    lf, lu, ls, lth = loop(); h1, h2 = h[j1], h[j2]; d2 = np.array([np.cos(h2), -np.sin(h2)]); r2 = np.array([np.sin(h2), np.cos(h2)])
    ang = -.3; run = 1000.
    for _ in range(30):                                                    # S-bend angle and straight length that bring the two halves back together
        def err(a, r): kx, kz, _ = path(sbend(a), h1); return np.array([kx[-1], kz[-1]])+d2*(r+lf[-1])+r2*ls[-1]
        e = err(ang, run); J = np.stack([(err(ang+.02, run)-e)/.02, d2], 1); q = np.linalg.solve(J, -e); ang += q[0]; run += q[1]
        if abs(q).max() < 1e-7: break
    k1 = sbend(ang); x1, z1, _ = path(k1, h1); V1 = np.array([x1[-1], z1[-1]]); n1 = len(k1)
    PRE = 760; nr = int(round(run)); g = run/nr; f2 = np.concatenate([np.arange(1, PRE+1)*g, PRE*g+lf, PRE*g+lf[-1]+np.arange(1, nr-PRE+1)*g]); l2 = np.concatenate([np.zeros(PRE), ls, np.full(nr-PRE, ls[-1])]); n2 = len(f2); nl = len(lf)
    x = np.concatenate([x[:j1], x[j1-1]+x1, x[j1:j2]+V1[0], x[j2-1]+V1[0]+f2*d2[0]+l2*r2[0], x[j2:]]); z = np.concatenate([z[:j1], z[j1-1]+z1, z[j1:j2]+V1[1], z[j2-1]+V1[1]+f2*d2[1]+l2*r2[1], z[j2:]])
    Z = lambda a, m1, m2: np.concatenate([a[:j1], m1, a[j1:j2], m2, a[j2:]]); k = Z(k, k1, np.zeros(n2)); bank = Z(bank, np.zeros(n1), np.zeros(n2)); n = len(k)
    I = lambda i: i if i < j1 else i+n1 if i < j2 else i+n1+n2             # plan index before the splices -> now
    M = {m: I(i) for m, i in M.items()}
    ND, BH, CV, LP, KF, OV, CO, SU, HW = [M[q] for q in ('The Needles','Blowhole Drop','The Blowhole','The Leap','Kingfisher Tower','Overlook','Cormorant','Sunline','Homeward')]
    lip, land = LP+230, LP+385                                              # the gap
    c0, c1 = SU+500, SU+1190                                                # corkscrew
    o0 = I(j2-1)+1+PRE; o1 = o0+nl                                          # loop
    w0, w1, w2, w3 = BH+520, BH+660, CV-190, CV+10                           # tube: starts to curl, closed, starts to open, open
    y = prof([(0,25),(300,25),(520,27),(ND,60),(ND+330,70),(ND+640,62),(BH-60,72),(BH-10,73),(BH+20,73),(BH+60,73),(BH+440,-47),(BH+500,-47),(BH+560,-48),(BH+620,-49),(w2-190,-49),(w2-140,-47),(w2+10,9),(CV-40,26),(CV+40,28),(CV+230,19),(LP-20,17),(LP+110,21),
              (lip,37),(land,25),(land+120,20),(KF,22),((KF+OV)//2,54),(OV,84),(OV+130,90),(CO+160,84),(CO+420,70),(SU,60),
              (SU+250,52),(c0,51),(c1,49),(o0-60,46),(o1+60,46),(HW-260,43),(HW,38),(HW+400,28)], n, 14)
    y[o0:o1] = y[o0]+lu; y[o1:o1+40] += 0
    roll = -2*np.pi*ramp(np.arange(n), c0, c1)
    hw = prof([(0,19),(420,19),(560,16),(ND,15),(BH,15),(CV+40,17),(LP,17),(lip,16),(land,18),(land+150,16),(OV,15),(CO,15),(CO+430,15),(SU+80,17),(c0-40,16),(c1+40,16),(o0-80,17),(o1+60,17),(o1+260,21),(HW-300,21),(HW+60,17),(n-60,19)], n, 20)
    cup = prof([(0,0),(w0-80,0),(w0,0),(w2,1/34.),(CV-40,1/34.),(CV+80,1/34.),(LP-60,1/34.),(LP+60,0),(KF+80,0),(KF+260,1/70.),(OV-160,1/70.),(OV,0),(n-1,0)], n, 20)
    # closing the road into a tube: the half-angle goes to 180 degrees while the half-width grows to half the circumference
    i = np.arange(n); up_, dn = ramp(i, w0, w1), 1-ramp(i, w2, w3); a0 = np.where(i < (w0+w3)/2, 0, hw[w3]*cup[w3]); q = np.minimum(up_, dn); zone = (i >= w0) & (i <= w3); base = np.where(i < (w1+w2)/2, 0., .5)
    A = base+(np.pi-base)*q; W = np.where(i < (w1+w2)/2, 15., 17.); W = W+(np.pi*PIPE_R-W)*q; hw = np.where(zone, W, hw); cup = np.where(zone, A/W, np.where((i > w0-80) & (i < w0), 0, cup))
    # splice the Ladder in: metre by metre over the plan between iA and iB, however often it goes back and forth
    iA, iB = BH+20, BH+500; lx, ly, ll, lp = ladder(float(iB-iA), y[iA], y[iB]); m = len(lx); g = iA+lx; pd = np.stack([np.gradient(x), np.gradient(z)], 1); pd /= np.linalg.norm(pd, axis=1, keepdims=True); at = lambda v: np.interp(g, np.arange(n), v)
    ld = np.stack([at(pd[:, 0]), at(pd[:, 1])], 1); mx, mz = at(x)-ld[:, 1]*ll, at(z)+ld[:, 0]*ll; put = lambda a, b: np.concatenate([a[:iA+1], b, a[iB+1:]]); bk = bank[iA+1:iB+1]; bk = np.concatenate([bk, np.zeros(m-len(bk))]) if m > len(bk) else bk[:m]
    x, y, z, k, bank, roll, hw, cup = put(x, mx), put(y, ly), put(z, mz), put(k, np.zeros(m)), put(bank, bk), put(roll, np.zeros(m)), put(hw, np.full(m, 15.)), put(cup, np.zeros(m)); sh = m-(iB-iA); J = lambda i: i if i <= iA else i+sh
    M = {q: J(i) for q, i in M.items()}; ND, BH, CV, LP, KF, OV, CO, SU, HW, lip, land, c0, c1, o0, o1, w0, w1, w2, w3 = [J(i) for i in (ND, BH, CV, LP, KF, OV, CO, SU, HW, lip, land, c0, c1, o0, o1, w0, w1, w2, w3)]; n = len(x); q0, q1 = iA+1, iA+1+m
    P = np.stack([x, y, z], 1)
    T = np.roll(P, -1, 0)-np.roll(P, 1, 0); T /= np.linalg.norm(T, axis=1, keepdims=True)
    U0 = np.tile([0, 1., 0], (n, 1)); U0[o0:o1] = np.cos(lth)[:, None]*[0, 1., 0]-np.sin(lth)[:, None]*[d2[0], 0, d2[1]]; U0[q0:q1] = np.cos(lp)[:, None]*[0, 1., 0]-np.sin(lp)[:, None]*np.stack([ld[:, 0], 0*lp, ld[:, 1]], 1)
    U = U0-T*(T*U0).sum(1, keepdims=True); U /= np.linalg.norm(U, axis=1, keepdims=True)
    R = np.cross(T, U)                                                       # right-hand side of travel
    dT = (np.roll(T, -1, 0)-np.roll(T, 1, 0))/np.linalg.norm(np.roll(P, -1, 0)-np.roll(P, 1, 0), axis=1, keepdims=True); k[o0-20:o1+20] = -(dT*R).sum(1)[o0-20:o1+20]; k[o0-40:o1+40] = gaussian_filter1d(k, 8)[o0-40:o1+40]; k[q0:q1] = gaussian_filter1d(-(dT*R).sum(1), 8)[q0:q1]
    a = -(bank) + roll                                                       # +bank = left turn = raise the right side
    c, si = np.cos(a)[:, None], np.sin(a)[:, None]
    U2 = U*c + R*si
    ds = np.linalg.norm(np.roll(P, -1, 0)-P, axis=1); S = np.concatenate([[0], np.cumsum(ds)[:-1]]); L = ds.sum()
    # resample uniformly in true 3-D arc length, ~2 m
    N = int(round(L/2)); q = np.arange(N)*L/N
    f = lambda v: np.interp(q, np.append(S, L), np.append(v, v[0]))
    F = lambda A: np.stack([f(A[:, i]) for i in range(3)], 1)
    PP, TT, UU = F(P), F(T), F(U2)
    TT /= np.linalg.norm(TT, axis=1, keepdims=True); UU -= TT*(TT*UU).sum(1, keepdims=True); UU /= np.linalg.norm(UU, axis=1, keepdims=True)
    sm = lambda i: float(np.interp(i, np.arange(n), S))
    gap = [sm(lip), sm(land)]; W = np.pi*PIPE_R; top = q0+int(np.argmax(ly))
    pads = [(sm(140),-9.5),(sm(M['Gannet Sweep']+470),8),(sm(ND+300),-7),(sm(BH-10),0),(sm(q0+250),-6),(sm(q0+250),6),(sm(q0+560),0),(sm(q0+900),-7),(sm(q0+1230),7),(sm(w1+170),0),(sm(w1+330),24),(sm(w1+330),-24),(sm(w1+520),W-1),(sm(LP+120),-6),(sm(LP+120),6),(sm(KF+430),9),(sm(OV+60),-7),(sm(SU+70),-10),(sm(SU+330),-10),(sm(c1+90),0),(sm(o0-90),-6),(sm(o0-90),6),(sm(o1+300),-13),(sm(o1+300),13),(sm(HW+330),9)]
    charge = [[sm(SU+130), sm(SU+430), 5.5, 15.0], [sm(land+110), sm(land+230), -14.0, -7.0], [sm(w1+400), sm(w1+640), 14.0, 23.0], [sm(o1+420), sm(o1+640), -5.0, 5.0]]
    sec = sorted([[ {'Blowhole Drop': 'The Plunge'}.get(m, m), sm(i)] for m, i in M.items() if m != 'Blowhole Drop']+[['The Undertow', sm(w1)], ['The Ladder', sm(iA)], ['Zenith', sm(top-420)], ['The Fall', sm(top+500)], ['The Halo', sm(o0-40)], ['Long Reach', sm(o1+60)]], key=lambda q: q[1])
    wet = np.flatnonzero(y < 0); d = dict(name='Saltglass Strait', length=L, n=N, start=sm(330), gap=gap, tunnel=[sm(CV+30), sm(LP+30)], sky=[sm(q0), sm(q0+290), sm(top), sm(q1-230), sm(q1)], corkscrew=[sm(c0), sm(c1)], loop=[sm(o0), sm(o1)], tube=[sm(w0), sm(w1), sm(w2), sm(w3)], sea=[sm(wet[0]), sm(wet[-1])], north=[round(float(V1[0]), 4), 0, round(float(V1[1]), 4)],
             sections=sec, pads=[[a, b] for a, b in pads], charge=charge,
             pos=PP.round(3).ravel().tolist(), tan=TT.round(5).ravel().tolist(), up=UU.round(5).ravel().tolist(), hw=f(hw).round(3).tolist(), cup=f(cup).round(6).tolist(), k=f(k).round(6).tolist())
    print('S-bend %.2f deg, run %.1f m, loop %.0f m of road, %.0f m tall, net forward %.1f; north block moved' % (ang/D2R, run, nl, lu.max(), lf[-1]), V1.round(1)); return d

if __name__ == '__main__':
    d = make(); os.makedirs(OUT, exist_ok=True); json.dump(d, open(os.path.join(OUT, 'track.json'), 'w'), separators=(',', ':'))
    P = np.array(d['pos']).reshape(-1, 3); N = d['n']
    seg = np.linalg.norm(np.roll(P,-1,0)-P,axis=1); print('L', d['length'], 'n', N, 'seg', seg.min(), seg.max(), 'gap', d['gap'], 'tunnel', d['tunnel'])
    print({k: d[k] for k in ('sky','tube','sea','loop','corkscrew','start','north')}); T = np.array(d['tan']).reshape(-1,3); print('max slope %.3f min %.3f'%(T[:,1].max(), T[:,1].min()), 'min R', 1/np.abs(d['k']).max())
    ky = np.gradient(np.arcsin(T[:,1]), 2); print('vertical R min crest/sag', 1/ky.min(), 1/ky.max())
    # clearance between non-adjacent decks
    i, j = np.triu_indices(N//4, 30); A = P[::4]; dd = np.linalg.norm(A[i][:, [0,2]]-A[j][:, [0,2]], axis=1); w = (j-i) < N//4-30
    m = dd[w].argmin(); print('closest decks (plan)', dd[w][m], 's', i[w][m]*8, j[w][m]*8, 'dy', A[i[w][m]][1]-A[j[w][m]][1]); print(d['sections'])
    if len(sys.argv) > 1:
        import matplotlib; matplotlib.use('Agg'); import matplotlib.pyplot as plt
        f, ax = plt.subplots(1, 2, figsize=(16, 6)); ax[0].scatter(P[:,0], P[:,2], c=P[:,1], s=2, cmap='turbo'); ax[0].invert_yaxis(); ax[0].axis('equal'); ax[0].grid()
        ax[1].plot(np.arange(N)*2, P[:,1]); [ax[1].axvline(s, c='.8') or ax[1].text(s, 95, m, rotation=90, va='top', fontsize=7) for m, s in d['sections']]; plt.savefig(sys.argv[1], dpi=70)
