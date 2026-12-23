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

# ---- the Skyway. It is an insertion, not a replacement: it leaves the end of Long Reach upwards, climbs in one great banked turn round the whole map, goes over
# the top, falls straight down the sky into open water beside Long Reach and comes up underneath it, at the very spot and heading it left from. Nothing else moves.
SKY = dict(p1=58., r1=420., hold=560., p2=35., turn=240., bank=54., r3=900., p4=85., r4=620., r5=400., flat=230., rise=21.5, r7=250., r8=205., side=-130., y1=16.)
def skyway(h0, y0, g0):
    """1 m samples of position (metres north-ish x, up, z from where it leaves), up vector and marks. The radius of the great turn, the length of the float over the
    top and the length of the fall are solved so that it ends where it began"""
    A = SKY; arc = lambda ang, r, e: (lambda s, n: (lambda kv: kv*ang/kv.sum())(np.minimum(ramp(s, 0, e), 1-ramp(s, n-e, n))))(np.arange(int(round(abs(ang)*r+e)))+.5, int(round(abs(ang)*r+e)))
    vec = lambda h, p: np.stack([np.cos(p)*np.cos(h), np.sin(p), -np.cos(p)*np.sin(h)], -1); D = vec(h0, -A['p4']*D2R)
    def go(q, full=False):
        R, lv, ld = q; mk = {}
        # up the ramp, and round. The turn is not a compass circle: it tightens and opens three times on the way
        kp = np.concatenate([arc(A['p1']*D2R-g0, A['r1'], 130), np.zeros(int(A['hold'])), arc((A['p2']-A['p1'])*D2R, 700, 160)]); i0 = int(A['p1']*D2R*A['r1'])+int(A['hold'])
        n = int(2*A['turn']*D2R*R/np.cos(A['p2']*D2R)); kp = np.concatenate([kp, np.zeros(n)]); pt = g0+np.cumsum(kp)-kp/2; w = ramp(np.arange(len(kp)), i0, i0+420); rate = np.cos(pt)/R*w*(1+.42*np.sin((np.arange(len(kp))-i0)/690.*2*np.pi/2.2))
        c = np.cumsum(rate); T = A['turn']*D2R; j = int(np.searchsorted(c, T*.955)); tail = np.maximum(0, 1-np.arange(len(c)-j)/1.)*0
        m = int(2*(T-c[j-1])/rate[j-1])+1; out = 1-ramp(np.arange(m)+.5, 0, m); out *= (T-c[j-1])/out.sum(); hd = np.concatenate([c[:j], c[j-1]+np.cumsum(out)]); pt = np.concatenate([pt[:j], np.full(m, pt[j-1])]); mk['turn0'], mk['turn1'] = i0, len(hd)
        k2 = arc(-pt[-1], A['r3'], 280); p2 = pt[-1]+np.cumsum(k2)-k2/2; ov = 260; hd = np.concatenate([hd, np.full(len(k2)-0, hd[-1])]); pt = np.concatenate([pt, p2]); mk['crest0'] = len(hd)
        hh = h0-hd; Tn = [vec(hh, pt)]; T0 = vec(hh[-1], 0.); nl = max(1, int(round(lv))); Tn.append(np.repeat(T0[None], nl, 0)*(lv/nl))                       # the float
        ga = np.arccos(T0@D); B = D-T0*(T0@D); B /= np.linalg.norm(B); a = np.cumsum(arc(ga, A['r4'], 220)); Tn.append(np.cos(a)[:, None]*T0+np.sin(a)[:, None]*B); mk['over0'] = mk['crest0']+nl; mk['over1'] = mk['over0']+len(a)
        nd = max(1, int(round(ld))); Tn.append(np.repeat(D[None], nd, 0)*(ld/nd)); mk['pull'] = mk['over1']+nd
        kq = np.concatenate([arc(A['p4']*D2R, A['r5'], 170), np.zeros(int(A['flat'])), arc(A['rise']*D2R, A['r7'], 80), arc((1.5-A['rise'])*D2R, A['r8'], 90)]); Tn.append(vec(np.full(len(kq), h0), -A['p4']*D2R+np.cumsum(kq)-kq/2)); V = np.concatenate(Tn)
        P = np.cumsum(V, 0); r = np.array([np.sin(h0), 0, np.cos(h0)]); e = P[-1]+r*A['side']; e = np.array([e[0], P[-1][1]+y0-A['y1'], e[2]])
        return (V, P, mk, r, hh) if full else e
    q = np.array([1100., 520., 2800.])
    for _ in range(60):
        e = go(q); J = np.stack([(go(q+np.eye(3)[i]*6)-go(q-np.eye(3)[i]*6))/12 for i in range(3)], 1); d = np.linalg.solve(J, e); q = q-np.clip(d, -300, 300)*.8
        if abs(e).max() < .05: break
    V, P, mk, r, hh = go(q, True); n = len(P); i = np.arange(n); P -= np.outer(i/(n-1.), go(q)*0+P[-1]+r*A['side']-np.array([0, A['y1']-y0, 0])); P += np.array([0, y0, 0])
    P += np.outer(A['side']*ramp(i, mk['pull']-40, n-60), r)
    # a lazy weave down the fall, across the road
    a, b = mk['over1']-200, mk['pull']-250; wv = 15*np.sin(2*np.pi*2*np.clip((i-a)/(b-a), 0, 1))*ramp(i, a, a+420)*(1-ramp(i, b-420, b)); T = np.gradient(P, axis=0); T /= np.linalg.norm(T, axis=1, keepdims=True)
    # which way is up: in the vertical plane and then banked, on the way up; carried along over the top; and on the way down the road slowly rolls until its back is to the sea
    nat = lambda T: (lambda u: u/np.linalg.norm(u, axis=-1, keepdims=True))(np.array([0, 1., 0])-T*T[..., 1:2]); U = nat(T); bk = A['bank']*D2R*ramp(i, mk['turn0']-160, mk['turn0']+560)*(1-ramp(i, mk['turn1']-560, mk['turn1']+260)); Rr = np.cross(T, U); U = U*np.cos(bk)[:, None]+Rr*np.sin(bk)[:, None]
    c0, c1 = mk['crest0'], mk['pull']; u = U[c0]
    for j in range(c0+1, c1+1): u = u-T[j]*(u@T[j]); u /= np.linalg.norm(u); U[j] = u
    goal = nat(T[c1]); ro = np.arctan2(np.cross(U[c1], goal)@T[c1], U[c1]@goal); al = ro*ramp(i[c0:c1+1], mk['over0']+300, c1-160); Q = np.cross(T[c0:c1+1], U[c0:c1+1]); U[c0:c1+1] = U[c0:c1+1]*np.cos(al)[:, None]+Q*np.sin(al)[:, None]
    P += np.cross(T, U)*wv[:, None]; mk['top'] = int(P[:, 1].argmax()); print('skyway: turn radius %.0f m, float %.0f m, fall %.0f m, %d m of road, top %.0f m, rolls %.0f deg on the way down, ends off by' % (*q, n, P[:, 1].max(), ro/D2R), (P[-1]-[0, A['y1'], 0]).round(2), mk); return P, U, mk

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
    w0, w1, w2, w3 = BH+20, BH+212, CV-190, CV+10                           # tube: starts to curl, closed, starts to open, open
    y = prof([(0,25),(300,25),(520,27),(ND,60),(ND+330,70),(ND+640,62),(BH-40,74),(BH+45,69),(BH+345,-47),(BH+400,-49),(w2-190,-49),(w2-140,-47),(w2+10,9),(CV-40,26),(CV+40,28),(CV+230,19),(LP-20,17),(LP+110,21),
              (lip,37),(land,25),(land+120,20),(KF,22),((KF+OV)//2,54),(OV,84),(OV+130,90),(CO+160,84),(CO+420,70),(SU,60),
              (SU+250,52),(c0,51),(c1,49),(o0-60,46),(o1+60,46),(HW-260,43),(HW,38),(HW+400,28)], n, 14)
    y[o0:o1] = y[o0]+lu; y[o1:o1+40] += 0
    roll = -2*np.pi*ramp(np.arange(n), c0, c1)
    hw = prof([(0,19),(420,19),(560,16),(ND,15),(BH,15),(CV+40,17),(LP,17),(lip,16),(land,18),(land+150,16),(OV,15),(CO,15),(CO+430,15),(SU+80,17),(c0-40,16),(c1+40,16),(o0-80,17),(o1+60,17),(o1+260,21),(HW-300,21),(HW+60,17),(n-60,19)], n, 20)
    cup = prof([(0,0),(w0-80,0),(w0,0),(w2,1/34.),(CV-40,1/34.),(CV+80,1/34.),(LP-60,1/34.),(LP+60,0),(KF+80,0),(KF+260,1/70.),(OV-160,1/70.),(OV,0),(n-1,0)], n, 20)
    # closing the road into a tube: the half-angle goes to 180 degrees while the half-width grows to half the circumference
    i = np.arange(n); up_, dn = ramp(i, w0, w1), 1-ramp(i, w2, w3); a0 = np.where(i < (w0+w3)/2, 0, hw[w3]*cup[w3]); q = np.minimum(up_, dn); zone = (i >= w0) & (i <= w3); base = np.where(i < (w1+w2)/2, 0., .5)
    A = base+(np.pi-base)*q; W = np.where(i < (w1+w2)/2, 15., 17.); W = W+(np.pi*PIPE_R-W)*q; hw = np.where(zone, W, hw); cup = np.where(zone, A/W, np.where((i > w0-80) & (i < w0), 0, cup))
    # splice the Skyway in at the end of Long Reach. What follows starts lower than it used to: the road comes back in under itself
    iA = HW-130; sp, su, mk = skyway(h2, y[iA], (y[iA+1]-y[iA-1])/2); m = len(sp)-1; y1 = sp[-1, 1]; i = np.arange(n); y = np.where(i > iA, y+(y1-y[iA])*(1-ramp(i, iA-60, iA+420))/(1-ramp(0, -60, 420)), y); mk = {q: iA+1+v for q, v in mk.items()}; put = lambda a, b: np.concatenate([a[:iA+1], b, a[iA+1:]])
    x, y, z, k, bank, roll, cup = put(x, x[iA]+sp[:-1, 0]), put(y, sp[:-1, 1]), put(z, z[iA]+sp[:-1, 2]), put(k, np.zeros(m)), put(bank, np.zeros(m)), put(roll, np.full(m, roll[iA])), put(cup, np.zeros(m)); hw = put(hw, prof([(0, hw[iA]), (500, 17), (m-700, 17), (m-1, hw[iA+1])], m, 1)); q0, q1 = iA+1, iA+1+m; HW += m; M['Homeward'] = HW; n = len(x); JW = lambda i: i if i <= iA else i+m
    P = np.stack([x, y, z], 1)
    T = np.roll(P, -1, 0)-np.roll(P, 1, 0); T /= np.linalg.norm(T, axis=1, keepdims=True)
    U0 = np.tile([0, 1., 0], (n, 1)); U0[o0:o1] = np.cos(lth)[:, None]*[0, 1., 0]-np.sin(lth)[:, None]*[d2[0], 0, d2[1]]
    U = U0-T*(T*U0).sum(1, keepdims=True); U /= np.linalg.norm(U, axis=1, keepdims=True)
    R = np.cross(T, U)                                                       # right-hand side of travel
    dT = (np.roll(T, -1, 0)-np.roll(T, 1, 0))/np.linalg.norm(np.roll(P, -1, 0)-np.roll(P, 1, 0), axis=1, keepdims=True); k[o0-20:o1+20] = -(dT*R).sum(1)[o0-20:o1+20]; k[o0-40:o1+40] = gaussian_filter1d(k, 8)[o0-40:o1+40]
    a = -(bank) + roll                                                       # +bank = left turn = raise the right side
    c, si = np.cos(a)[:, None], np.sin(a)[:, None]
    U2 = U*c + R*si
    U2[q0:q1] = su[:-1]; e = np.arange(q0-30, q1+30); U2[e] = gaussian_filter1d(U2, 6, axis=0)[e]; U2 -= T*(T*U2).sum(1, keepdims=True); U2 /= np.linalg.norm(U2, axis=1, keepdims=True); k[q0-20:q1+20] = gaussian_filter1d(-(dT*np.cross(T, U2)).sum(1), 9)[q0-20:q1+20]
    ds = np.linalg.norm(np.roll(P, -1, 0)-P, axis=1); S = np.concatenate([[0], np.cumsum(ds)[:-1]]); L = ds.sum()
    # resample uniformly in true 3-D arc length, ~2 m
    N = int(round(L/2)); q = np.arange(N)*L/N
    f = lambda v: np.interp(q, np.append(S, L), np.append(v, v[0]))
    F = lambda A: np.stack([f(A[:, i]) for i in range(3)], 1)
    PP, TT, UU = F(P), F(T), F(U2)
    TT /= np.linalg.norm(TT, axis=1, keepdims=True); UU -= TT*(TT*UU).sum(1, keepdims=True); UU /= np.linalg.norm(UU, axis=1, keepdims=True)
    sm = lambda i: float(np.interp(i, np.arange(n), S))
    gap = [sm(lip), sm(land)]; W = np.pi*PIPE_R
    pads = [(sm(140),-9.5),(sm(M['Gannet Sweep']+470),8),(sm(ND+300),-7),(sm(BH-10),0),(sm(w1+170),0),(sm(w1+330),24),(sm(w1+330),-24),(sm(w1+520),W-1),(sm(LP+120),-6),(sm(LP+120),6),(sm(KF+430),9),(sm(OV+60),-7),(sm(SU+70),-10),(sm(SU+330),-10),(sm(c1+90),0),(sm(o0-90),-6),(sm(o0-90),6),(sm(o1+300),-13),(sm(o1+300),13),(sm(HW+330),9)]
    t0, t1, top = mk['turn0'], mk['turn1'], q0+int(np.argmax(P[q0:q1, 1])); TL = t1-t0; pads += [(sm(q0+130),-6),(sm(q0+130),6),(sm(q0+560),0)]+[(sm(t0+TL*f), u) for f, u in ((.06, 8), (.24, -8), (.42, 7), (.60, -7), (.78, 8), (.95, 0))]+[(sm(mk['over1']+500),-7),(sm(mk['over1']+1500),7),(sm(q1-90),0)]
    charge = [[sm(SU+130), sm(SU+430), 5.5, 15.0], [sm(land+110), sm(land+230), -14.0, -7.0], [sm(w1+400), sm(w1+640), 14.0, 23.0], [sm(o1+420), sm(o1+640), -5.0, 5.0], [sm(mk['crest0']+20), sm(mk['over0']+140), -6.0, 6.0]]
    sec = sorted([[ {'Blowhole Drop': 'The Plunge'}.get(m, m), sm(i)] for m, i in M.items()]+[['The Undertow', sm(w1)], ['The Halo', sm(o0-40)], ['Long Reach', sm(o1+60)], ['Skyway', sm(q0)], ['The Great Turn', sm(t0)], ['Zenith', sm(mk['crest0']-380)], ['The Fall', sm(mk['over0']+420)]], key=lambda q: q[1])
    wet = np.flatnonzero(y < 0); w1st, w2nd = wet[wet < q0], wet[wet >= q0]; d = dict(name='Saltglass Strait', length=L, n=N, start=sm(330), gap=gap, tunnel=[sm(CV+30), sm(LP+30)], corkscrew=[sm(c0), sm(c1)], loop=[sm(o0), sm(o1)], tube=[sm(w0), sm(w1), sm(w2), sm(w3)], sea=[sm(w1st[0]), sm(w1st[-1])], sea2=[sm(w2nd[0]), sm(w2nd[-1])], sky=dict(a=sm(q0), turn0=sm(t0), turn1=sm(t1), crest0=sm(mk['crest0']), top=sm(top), over0=sm(mk['over0']), over1=sm(mk['over1']), pull=sm(mk['pull']), b=sm(q1)), north=[round(float(V1[0]), 4), 0, round(float(V1[1]), 4)],
             sections=sec, pads=[[a, b] for a, b in pads], charge=charge,
             pos=PP.round(3).ravel().tolist(), tan=TT.round(5).ravel().tolist(), up=UU.round(5).ravel().tolist(), hw=f(hw).round(3).tolist(), cup=f(cup).round(6).tolist(), k=f(k).round(6).tolist())
    print('S-bend %.2f deg, run %.1f m, loop %.0f m of road, %.0f m tall, net forward %.1f; north block moved' % (ang/D2R, run, nl, lu.max(), lf[-1]), V1.round(1)); return d

if __name__ == '__main__':
    d = make(); os.makedirs(OUT, exist_ok=True); json.dump(d, open(os.path.join(OUT, 'track.json'), 'w'), separators=(',', ':'))
    P = np.array(d['pos']).reshape(-1, 3); N = d['n']
    seg = np.linalg.norm(np.roll(P,-1,0)-P,axis=1); print('L', d['length'], 'n', N, 'seg', seg.min(), seg.max(), 'gap', d['gap'], 'tunnel', d['tunnel'])
    print({k: d[k] for k in ('sky','sea2','tube','sea','loop','corkscrew','start','north')}); T = np.array(d['tan']).reshape(-1,3); print('max slope %.3f min %.3f'%(T[:,1].max(), T[:,1].min()), 'min R', 1/np.abs(d['k']).max())
    ky = np.gradient(np.arcsin(T[:,1]), 2); print('vertical R min crest/sag', 1/ky.min(), 1/ky.max())
    # clearance between non-adjacent decks
    i, j = np.triu_indices(N//4, 30); A = P[::4]; dd = np.linalg.norm(A[i]-A[j], axis=1); w = (j-i) < N//4-30
    m = dd[w].argmin(); print('closest decks', dd[w][m], 's', i[w][m]*8, j[w][m]*8, 'dy', A[i[w][m]][1]-A[j[w][m]][1]); print(d['sections'])
    if len(sys.argv) > 1:
        import matplotlib; matplotlib.use('Agg'); import matplotlib.pyplot as plt
        f, ax = plt.subplots(1, 2, figsize=(16, 6)); ax[0].scatter(P[:,0], P[:,2], c=P[:,1], s=2, cmap='turbo'); ax[0].invert_yaxis(); ax[0].axis('equal'); ax[0].grid()
        ax[1].plot(np.arange(N)*2, P[:,1]); [ax[1].axvline(s, c='.8') or ax[1].text(s, 95, m, rotation=90, va='top', fontsize=7) for m, s in d['sections']]; plt.savefig(sys.argv[1], dpi=70)
