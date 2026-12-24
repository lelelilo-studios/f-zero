"""The land of Redwake Rift as one volume.

field(x, y, z) says how far a point is from rock (negative inside). Everything the circuit runs through is cut from it:
a mesa, a dry sea bed with dunes, a rift with an inner gorge, a slot canyon, a sinkhole, a cave and a fissure. All of it
is cut from the same stack of beds (LAYERS), so a ledge on one side of the rift meets the same ledge on the other.
tools/build_ochra.py turns it into meshes; run this file on its own for a quick traced picture.
"""
import json, os
import numpy as np
from numba import njit, prange
from scipy.ndimage import gaussian_filter, distance_transform_edt
from skimage.draw import polygon2mask
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
T = json.load(open(ROOT+'/assets/ochra/track.json')); P = np.array(T['pos']).reshape(-1, 3); UP = np.array(T['up']).reshape(-1, 3); TAN = np.array(T['tan']).reshape(-1, 3); HW = np.array(T['hw']); CUP = np.array(T['cup']); N, L = T['n'], T['length']; STEP = L/N; M = T['marks']; R_ = np.cross(TAN, UP)
at = lambda s: int(round(s/STEP)) % N
WELL = (2580.3, -2711.7, 180.)
# ---------------------------------------------------------------- noise
_r = np.random.default_rng(5); TB = _r.integers(-32767, 32768, (64, 64, 64)).astype('i2'); QB = 1/32767.
@njit(fastmath=True, inline='always', cache=True)
def vn(x, y, z):
    fx, fy, fz = np.floor(x), np.floor(y), np.floor(z); i, j, k = int(fx), int(fy), int(fz); a, b, c = x-fx, y-fy, z-fz; a = a*a*a*(a*(a*6-15)+10); b = b*b*b*(b*(b*6-15)+10); c = c*c*c*(c*(c*6-15)+10)
    i0, i1, j0, j1, k0, k1 = i & 63, (i+1) & 63, j & 63, (j+1) & 63, k & 63, (k+1) & 63
    p = TB[i0, j0, k0]*(1-a)+TB[i1, j0, k0]*a; q = TB[i0, j1, k0]*(1-a)+TB[i1, j1, k0]*a; r = TB[i0, j0, k1]*(1-a)+TB[i1, j0, k1]*a; s = TB[i0, j1, k1]*(1-a)+TB[i1, j1, k1]*a
    return ((p*(1-b)+q*b)*(1-c)+(r*(1-b)+s*b)*c)*QB
@njit(fastmath=True, inline='always', cache=True)
def ns(x, y, z): return vn(x, y, z)+.5*vn(1.9*x+.6*z+7.1, 2.05*y+3.3, 1.9*z-.6*x+1.7)          # two octaves, about -1..1
@njit(fastmath=True, cache=True)
def fbm(x, y, z, o):
    a, s = 1., 0.
    for _ in range(o): s += a*vn(x, y, z); x, y, z, a = 1.62*x+1.18*z+5.3, 2.03*y+9.1, 1.62*z-1.18*x+2.7, a*.5
    return s
@njit(fastmath=True, cache=True)
def scoop(x, y, z):
    """hollows with sharp ridges between them, as running water leaves them: squared distance to the nearest of scattered points, 0 in the middle of a hollow"""
    fx, fy, fz = np.floor(x), np.floor(y), np.floor(z); m = 9.; m2 = 9.
    for i in range(-1, 2):
        for j in range(-1, 2):
            for k in range(-1, 2):
                a, b, c = int(fx)+i, int(fy)+j, int(fz)+k; px = a+.5+.42*QB*TB[a & 63, b & 63, c & 63]-x; py = b+.5+.42*QB*TB[(a+17) & 63, (b+31) & 63, c & 63]-y; pz = c+.5+.42*QB*TB[a & 63, (b+13) & 63, (c+29) & 63]-z; d = px*px+py*py+pz*pz
                if d < m: m2 = m; m = d
                elif d < m2: m2 = d
    k = .22; h = max(k-abs(m-m2), 0.)/k; return min(m, m2)-h*h*k*.25
@njit(fastmath=True, cache=True)
def crack(x, z):
    """distance to the nearest joint: upright cracks that split a cliff into columns, in cells of one"""
    fx, fz = np.floor(x), np.floor(z); m = 9.; m2 = 9.; id_ = 0
    for i in range(-1, 2):
        for k in range(-1, 2):
            a, c = int(fx)+i, int(fz)+k; px = a+.5+.4*QB*TB[a & 63, 3, c & 63]-x; pz = c+.5+.4*QB*TB[a & 63, 9, c & 63]-z; d = px*px+pz*pz
            if d < m: m2 = m; m = d; id_ = (a*7+c*13) & 63
            elif d < m2: m2 = d
    return np.sqrt(m2)-np.sqrt(m), TB[id_, 21, 5]*QB
# ---------------------------------------------------------------- the stack of beds, top and bottom, how steeply each weathers back (degrees), how massive it is
LAYERS = [(640, 566, 60, .3), (566, 522, 80, .8), (522, 502, 37, 0), (502, 432, 85, 1.), (432, 404, 34, 0), (404, 388, 80, .6), (388, 372, 40, 0), (372, 362, 78, .5), (362, 340, 39, 0), (340, 296, 84, 1.), (296, 272, 33, 0), (272, 244, 82, .7), (244, 236, 40, 0), (236, 206, 80, .8), (206, 176, 36, 0), (176, 112, 86, 1.), (112, 88, 30, 0), (88, 56, 82, .8), (56, 46, 45, 0), (46, -60, 76, .6)]
# the colour each bed has where it is fresh, as a picture would show it
HUES = [(226, 196, 170), (232, 205, 178), (150, 62, 44), (214, 122, 76), (152, 118, 140), (236, 214, 184), (172, 78, 54), (226, 170, 132), (176, 92, 68), (218, 134, 92), (166, 78, 58), (196, 100, 66), (222, 188, 138), (184, 84, 56), (214, 168, 108), (178, 74, 50), (150, 152, 140), (136, 88, 84), (186, 176, 158), (112, 80, 80)]
DS = .5; Y1 = 640.
def bands():
    """colour by height through the stack, linear light, half a metre a step: thick beds, thin beds within them, and thin dark or pale partings"""
    n = int((Y1+60)/DS)+1; y = np.arange(n)*DS-60; c = np.zeros((n, 3)); r = np.random.default_rng(11); lin = lambda q: (np.array(q)/255.)**2.2
    for (a, b, _, _), h in zip(LAYERS, HUES): c[(y >= b) & (y < a)] = lin(h)
    c = gaussian_filter(c, (1.6, 0)); t = -60.
    while t < Y1:
        h = r.gamma(2., 1.6)+.5; i = (y >= t) & (y < t+h); k = r.normal(0, .15); w = r.normal(0, .07); c[i] *= np.exp([k+w, k, k-w*1.4]); t += h
        if r.random() < .24: i = np.abs(y-t) < .5; c[i] = c[i]*(.55 if r.random() < .6 else 1.35)
    return gaussian_filter(c, (.7, 0)).clip(.02, .74)
def _table():
    n = int((Y1+60)/DS)+1; y = np.arange(n)*DS-60; k = np.zeros(n); m = np.zeros(n); r = np.random.default_rng(3)
    for a, b, s, h in LAYERS: i = (y >= b) & (y < a); k[i] = 1/np.tan(np.radians(s)); m[i] = h
    e = np.cumsum((k*DS)[::-1])[::-1]                                            # retreat from the top downwards
    t = -60.; f = np.zeros(n)
    while t < Y1:                                                                # thin beds: each stands a little proud of or behind the one above
        h = r.gamma(2.2, 2.3)+1.4; i = (y >= t) & (y < t+h); z = (y[i]-t)/h; f[i] = r.uniform(-1.3, 1.3)*(1-(2*z-1)**8)+.6*(1-z); t += h
    e += f*(1.45+1.5*(1-m))
    for (a, b, s, h), (a1, b1, s1, h1) in zip(LAYERS[1:], LAYERS[:-1]):            # and a soft bed is eaten out from under a hard one: the cap hangs over, and there is a line of shadow beneath it
        if h < .3 and h1 > .3: i = (y < a) & (y > a-14); e[i] -= 5.2*np.exp(-(a-y[i])/4.)
    e = gaussian_filter(e, 1.0); return e.astype('f8'), gaussian_filter(m, 5).astype('f8')
ER, MS = _table()
@njit(fastmath=True, inline='always', cache=True)
def tab(t, y): u = min(max((y+60.)/DS, 0.), len(t)-1.001); i = int(u); f = u-i; return t[i]*(1-f)+t[i+1]*f
@njit(fastmath=True, inline='always', cache=True)
def dip(x, z):                                                                    # the beds are not quite level, and every few hundred metres a fault has let them down or up; src/gfx/rift.js has the same lines
    q = (x*.42+z*.91)/390.+.13*np.sin(x*.0041+z*.0017); i = np.floor(q); t = np.minimum((q-i)*110., 1.); return 6*np.sin(x*.0021+1.3)+5*np.sin(z*.0027+.4)+4*np.sin((x+z)*.0013+2.)+.004*x-4.+6.5*(np.sin((i-1)*2.4)*(1-t)+np.sin(i*2.4)*t)
# ---------------------------------------------------------------- the plan, on grids
def grid(x0, z0, n, s): return dict(x0=x0, z0=z0, n=n, s=s, X=(x0+(np.arange(n)+.5)*s)[None, :].repeat(n, 0), Z=(z0+(np.arange(n)+.5)*s)[:, None].repeat(n, 1))
NEAR, FAR = grid(-3072, -6144, 1024, 8.), grid(-11264, -13312, 704, 32.)
# where the inner gorge runs: x, z, half width at its lip, how wide the platform beside it is to the west and to the east
GORGE = np.array([[2300, -13000, 80, 200, 200], [2050, -7000, 80, 220, 200], [2090, -4700, 75, 210, 220], [1990, -4000, 80, 190, 210], [2030, -3230, 78, 165, 190], [2050, -2750, 72, 120, 40], [2200, -2300, 70, 150, 60], [2430, -1900, 72, 200, 130], [2562, -1500, 72, 230, 125], [2690, -1180, 72, 260, 125], [2752, -820, 74, 300, 125], [2690, -620, 74, 300, 140], [2430, -480, 72, 240, 350], [2262, -385, 72, 190, 480], [2208, -236, 72, 172, 560], [2196, -20, 74, 190, 520], [2290, 520, 80, 260, 300], [2520, 1500, 85, 260, 260], [2400, 4000, 85, 220, 220], [2600, 12000, 85, 220, 220]], float)
MESA = [(1985, -60), (1960, -150), (1955, -205), (1948, -300), (1905, -395), (1730, -455), (1480, -500), (1240, -470), (1060, -360), (930, -250), (760, -150), (610, -92), (470, -58), (330, -46), (255, 8), (160, 12), (90, -40), (-60, -62), (-190, -40), (-262, 14), (-330, 10), (-392, -60), (-430, -180), (-470, -420), (-520, -640), (-470, -900), (-560, -1180), (-640, -1420), (-600, -1700), (-690, -1960), (-640, -2150), (-720, -2292), (-900, -2316), (-1080, -2300), (-1290, -2180), (-1420, -1950), (-1560, -1560), (-1760, -1200), (-2300, -980), (-3000, -1080), (-4200, -700), (-4600, 300), (-3800, 1500), (-2500, 1250), (-1700, 1650), (-600, 1150), (200, 1420), (900, 1000), (1500, 1250), (1900, 760), (1870, 330)]
# lone rocks: x, z, radius, height of the top, how far drawn out, which way
BUTTES = [(-90, -1080, 74, 502, 1.5, .4), (330, -1330, 46, 460, 1.0, 0), (520, -1240, 17, 420, 1., 0), (1120, -1050, 120, 522, 1.7, 1.2), (1480, -1700, 60, 404, 1.3, .2), (60, -2050, 88, 430, 1.4, 2.4), (-130, -1870, 20, 404, 1., 0), (900, -2550, 105, 502, 1.3, .7), (1060, -2330, 24, 455, 1., 0), (-1750, -2850, 150, 502, 1.6, 1.9), (-1580, -3500, 90, 432, 1.2, .3), (-1330, -3640, 26, 420, 1., 0), (-1700, -4400, 190, 566, 1.4, .9), (-700, -4900, 130, 502, 1.8, .1), (-420, -4760, 30, 452, 1., 0), (500, -5050, 170, 522, 1.5, .2), (1250, -5000, 90, 432, 1.2, 1.), (3300, -3500, 170, 502, 1.4, .5), (3420, -2300, 120, 432, 1.8, 1.5), (3560, -1400, 210, 566, 1.6, 1.3), (3420, -420, 140, 502, 1.3, .3), (3180, 180, 34, 455, 1., 0), (3700, 700, 240, 566, 1.3, 1.1), (2950, -3950, 60, 404, 1.4, 2.2), (560, -3420, 52, 404, 1.6, 1.2), (330, -2900, 26, 392, 1., 0), (1330, -3080, 34, 404, 1.2, .6), (-1390, -2560, 60, 404, 1.5, 1.7)]
# and on top of the mesa: x, z, radius, height
KNOBS = np.array([(-620, 420, 70, 618), (-505, 330, 26, 604), (60, 560, 120, 628), (420, 300, 34, 600), (520, 380, 58, 616), (980, 470, 90, 626), (1330, 210, 62, 618), (1430, 110, 22, 600), (-1240, -120, 95, 622), (-1120, -420, 48, 612), (-1040, 240, 60, 612), (-1700, -300, 120, 628), (1160, -330, 30, 604), (-1330, -720, 46, 606)], float)
def smin(a, b, k): h = np.clip(.5+.5*(b-a)/k, 0, 1); return b*(1-h)+a*h-k*h*(1-h)
def ss(a, b, x): x = np.clip((x-a)/(b-a), 0, 1); return x*x*(3-2*x)
def plan(g, far):
    X, Z, s, n = g['X'], g['Z'], g['s'], g['n']; o = {}; f2 = lambda q, a, k=3: _fb2(X/q+a, Z/q-a*1.7, k)
    # the gorge
    best = np.full(X.shape, 1e9); W = np.zeros(X.shape); B1 = np.zeros(X.shape)
    G = GORGE.copy(); t = np.linspace(0, len(G)-1, len(G)*12); Q = np.stack([gaussian_filter(np.interp(t, np.arange(len(G)), G[:, c]), 5, mode='nearest') for c in range(5)], 1)
    for a, b in zip(Q[:-1], Q[1:]):
        dx, dz = b[0]-a[0], b[1]-a[1]; l2 = dx*dx+dz*dz+1e-6; h = np.clip(((X-a[0])*dx+(Z-a[1])*dz)/l2, 0, 1); ex, ez = X-a[0]-dx*h, Z-a[1]-dz*h; d = np.hypot(ex, ez); side = np.where(ex*dz-ez*dx > 0, 1, 0); i = d < best; best[i] = d[i]; W[i] = (a[2]+(b[2]-a[2])*h)[i]; e = side == (1 if dz > 0 else 0); B1[i] = (np.where(e, a[4]+(b[4]-a[4])*h, a[3]+(b[3]-a[3])*h))[i]
    B1 = gaussian_filter(B1, 60/s); o['c1'] = best-W; o['c2'] = best-W-B1
    # the mesa and the lone rocks: how far inside the rim, and how high the rim is
    m = polygon2mask((n, n), [((z-g['z0'])/s-.5, (x-g['x0'])/s-.5) for x, z in MESA]); d = (distance_transform_edt(m)-distance_transform_edt(~m))*s; d = gaussian_filter(d, 26/s)
    top = np.full(X.shape, 562.); w = ss(-300, -640, Z)*ss(-250, -420, X); down = np.interp(-Z, [560, 900, 1500, 1950, 2330, 2600], [562, 546, 452, 392, 330, 322]); top = top*(1-w)+down*w; hi = ss(-1500, -2100, X)*ss(-2100, -1500, Z); top = top*(1-hi)+hi*np.maximum(top, 512)
    M_, T_ = d, top
    def add(q, h): nonlocal M_, T_; T_ = np.where(q > M_, h, T_); M_ = np.maximum(M_, q)
    for x, z, r, h, k, a in BUTTES: ex, ez = X-x, Z-z; ca, sa = np.cos(a), np.sin(a); u, v = (ex*ca+ez*sa)/np.sqrt(k), (-ex*sa+ez*ca)*np.sqrt(k); add((r-np.hypot(u, v))*(1 if r < 40 else .9), h)
    # the fin the road leaves the slot through
    ux, uz = X+930, Z+2374; add(np.minimum(20+4*np.sin(X/70), 330-np.abs(ux+30))-np.abs(uz-14*np.sin(ux/160)), 338+9*np.sin(X/64+.6))
    # beyond the circuit: more of the same, out to the horizon
    r = np.hypot(X-900, Z+1900); q = (_fb2(X/2700+3.1, Z/2700+8.2, 4)-.02-.18*ss(2600, 4200, r)+.35*(1-ss(2700, 3500, r)))*-1500; hh = np.choose(np.clip(((_fb2(X/5200+1, Z/5200+5, 2)+.9)*2.4).astype(int), 0, 3), [432, 502, 566, 566]).astype(float); q = np.minimum(q, (r-3300)*.8); add(q, hh)
    o['mm'], o['mt'] = M_, gaussian_filter(T_, 12/s) if not far else T_
    # the floor of the old sea
    dune = ss(-2380, -2620, Z)*ss(1250, 700, X)*ss(-1500, -1050, X)*ss(-5000, -4300, Z); dune = np.maximum(dune, .55*ss(-600, -1500, Z)*ss(1700, 1100, X)*ss(-300, 100, X)*ss(-2900, -2300, Z)); o['dn'] = np.maximum(dune, .35*ss(3200, 4500, r)*(_fb2(X/2100, Z/2100, 2) > .1))
    base = 276+9*f2(900, 4.4)+5*f2(260, 1.1); base = base*(1-dune)+dune*(238+6*f2(700, 2.)); base = np.where(X > 2000, base+8, base); o['hb'] = gaussian_filter(base, 40/s)
    o['st'] = 1-.68*np.exp(-(np.maximum(np.hypot((X-2060)/360, (Z+240)/230)-.62, 0)*1.6)**2)                       # the great wall at the end of the rift hardly steps back at all
    return np.stack([o[k] for k in ('c1', 'c2', 'mm', 'mt', 'dn', 'hb', 'st')], -1)
def _fb2(x, z, k): return _fbg(np.ascontiguousarray(x).ravel(), np.ascontiguousarray(z).ravel(), k).reshape(x.shape)
@njit(parallel=True, fastmath=True, cache=True)
def _fbg(x, z, k):
    o = np.empty(len(x))
    for i in prange(len(x)): o[i] = fbm(x[i], .37, z[i], k)
    return o
# how the ground meets the road: distance to it in plan, height of its lowest edge, where along the lap
PLAIN = np.ones(N, bool)
for a, b in ((M['throat']-40, M['window']+110), (T['pipe'][0]-10, M['geode1']+80), (M['chim']-10, M['top']+230)): PLAIN[at(a):at(b)] = False
def road(g):
    from scipy.spatial import cKDTree
    X, Z = g['X'], g['Z']; i = np.flatnonzero(PLAIN); lo = P[:, 1]-np.abs(R_[:, 1])*HW-2.2; t = cKDTree(P[i][:, [0, 2]]); d, j = t.query(np.stack([X.ravel(), Z.ravel()], 1), k=1, workers=4); j = i[j]; return np.stack([d.reshape(X.shape), lo[j].reshape(X.shape), (j*STEP).reshape(X.shape)], -1)
def _kept():
    import hashlib, tempfile
    k = hashlib.md5(open(os.path.abspath(__file__), 'rb').read()+open(ROOT+'/assets/ochra/track.json', 'rb').read()).hexdigest()[:12]; f = os.path.join(tempfile.gettempdir(), 'ochra-plan-'+k+'.npz')
    if os.path.exists(f): z = np.load(f); return z['a'], z['b'], z['c']
    r = plan(NEAR, False), plan(FAR, True), road(NEAR); np.savez(f, a=r[0], b=r[1], c=r[2]); return r
A1, A2, RD = _kept()
# road samples every 4 m, listed by 32 m square
CS, CN, CX, CZ = 32., 200, -1800., -4900.
RS = np.arange(0, N, 2); RF = np.concatenate([P[RS], TAN[RS], UP[RS], R_[RS], HW[RS, None], CUP[RS, None], (RS*STEP)[:, None]], 1)
def _cells():
    from scipy.spatial import cKDTree
    c = np.stack(np.meshgrid(CX+(np.arange(CN)+.5)*CS, CZ+(np.arange(CN)+.5)*CS, indexing='ij'), -1).reshape(-1, 2); l = cKDTree(P[RS][:, [0, 2]]).query_ball_point(c, 118.); st = np.concatenate([[0], np.cumsum([len(x) for x in l])]); return st.astype('i4'), np.array([y for x in l for y in sorted(x)], 'i4')
CST, CLS = _cells()
K = np.array([M['throat']-70, M['lantern'], M['window']-40, M['window']+110, T['pipe'][0], T['pipe'][3], M['well0'], M['geode']-30, M['geode1']+90, M['chim'], M['top']+40, T['pipe'][1], T['pipe'][2]])
GP = np.array([[g[0], g[1]] for g in T['gaps']])
_g = np.arange(at(M['shaft']+120), at(M['top']+420)); _g = _g[np.argsort(P[_g, 0])]; GX, GY = P[_g, 0].copy(), P[_g, 1].copy()                       # the road as it comes out of the Chimney
@njit(fastmath=True, inline='always', cache=True)
def bil(A, x0, z0, s, n, x, z, c):
    u, v = min(max((x-x0)/s-.5, 0.), n-1.001), min(max((z-z0)/s-.5, 0.), n-1.001); i, j = int(u), int(v); a, b = u-i, v-j; return (A[j, i, c]*(1-a)+A[j, i+1, c]*a)*(1-b)+(A[j+1, i, c]*(1-a)+A[j+1, i+1, c]*a)*b
@njit(fastmath=True, inline='always', cache=True)
def pl(A1, A2, x, z, c):
    if -3060 < x < 5108 and -6130 < z < 2036: return bil(A1, -3072., -6144., 8., 1024, x, z, c)
    return bil(A2, -11264., -13312., 32., 704, x, z, c)
@njit(fastmath=True, inline='always', cache=True)
def sm(a, b, x): x = min(max((x-a)/(b-a), 0.), 1.); return x*x*(3-2*x)
@njit(fastmath=True, cache=True)
def along(RF, k, x, y, z, flat):
    """the place on the road square across from a point, between samples too, so that nothing cut along it shows steps -> sample before, fraction, all 15 values there"""
    n = len(RF); o = np.empty(15); a = k; f = lambda i: (x-RF[i, 0])*RF[i, 3]+(z-RF[i, 2])*RF[i, 5]+(0. if flat else (y-RF[i, 1])*RF[i, 4])
    d0 = f(a)
    if d0 < 0: a = (k-1) % n; d1 = d0; d0 = f(a); b = k
    else: b = (k+1) % n; d1 = f(b)
    t = min(max(d0/(d0-d1+1e-9), 0.), 1.)
    for i in range(15): o[i] = RF[a, i]*(1-t)+RF[b, i]*t
    if b == 0: o[14] = RF[a, 14]
    return o
@njit(fastmath=True, cache=True)
def dunes(x, z):
    """long asymmetric waves of sand, the steep side downwind, crests that wander and die out"""
    w = 34*vn(x/310, 1.5, z/310)+12*vn(x/95, 4.5, z/95); q = (x*.80-z*.60+w)/168; f = q-np.floor(q); c = .74; h = (f/c)**1.6 if f < c else max(0., 1-(f-c)/(1-c))**1.15; a = .45+.75*sm(-.7, .6, vn(x/260+3, 2.2, z/260)); s = h*21*a
    q = (x*.55-z*.83+.6*w)/47; f = q-np.floor(q); h = (f/.72)**1.5 if f < .72 else (1-(f-.72)/.28); return s+h*3.6*(.4+.6*sm(-.5, .7, vn(x/120, 7.7, z/120)))
@njit(fastmath=True, cache=True)
def field(x, y, z, A1, A2, RD, CST, CLS, RF, K, GP, ER, MS, det):
    """-> distance (negative in rock), how sandy, how much of a slot this is. det 0..1: how much fine detail to bother with"""
    near = -1790 < x < 4590 and -4890 < z < 1490; rd = 1e3; rl = 0.; rs = 0.
    if near: rd = bil(RD, -3072., -6144., 8., 1024, x, z, 0); jx = int((x+3072.)/8.); jz = int((z+6144.)/8.); rl = bil(RD, -3072., -6144., 8., 1024, x, z, 1); rs = bil(RD, -3072., -6144., 8., 1024, x, z, 2) if abs(RD[jz, jx, 2]-RD[min(jz+1, 1023), min(jx+1, 1023), 2]) < 60 else RD[jz, jx, 2]
    calm = sm(30., 170., rd); sg = y+dip(x, z); wx = 30*fbm(x/250, y/420, z/250, 3)*(.25+.75*calm); wz = 30*fbm(x/250+31.7, y/420, z/250+11.3, 3)*(.25+.75*calm); X, Z = x+wx, z+wz
    er = tab(ER, sg); ms = tab(MS, sg); st = pl(A1, A2, x, z, 6)
    # upright joints and gullies
    ck, tone = crack(x/17.+.2*vn(x/9, y/30, z/9), z/17.); ck2, t2 = crack(x/6.1+4.4, z/6.1); jt = ms*(2.6*tone-3.4*np.exp(-ck*7.)+.9*t2-1.*np.exp(-ck2*6.)); gu = 1-abs(vn(x/21, y/160, z/21))*2.; jt -= (1-ms)*4.8*max(gu, 0.)**2; jt += 1.1*ns(x/7.3, y/5.1, z/7.3)*det
    wb = 14*vn(x/61, y/240, z/61); ck3, t3 = crack((x+wb)/57.+9.3, (z-wb)/57.+2.7); wild = sm(-.42, .30, vn(x/230, 4.4, z/230)); jt += (.30+.70*ms)*wild*(9.*t3*sm(.02, .34, ck3)-5.5*np.exp(-ck3*7.)+3.5*vn(x/33, y/90, z/33)); jt += (1-ms)*(3.*vn(x/29, y/44, z/29)+1.5*vn(x/8.5, y/8.5, z/8.5)*det)   # great blocks between clefts, some stretches sound and others falling apart; on the soft beds, humps and rills
    if st < .98: jt += (1-st)*1.4*(17*vn(x/92+5., y/280, z/92)+7*vn(x/37, y/170, z/37+8.))                                                  # the great wall: bays and noses
    # basement: the plain, the rift's upper walls, the platform and the inner gorge
    c1 = pl(A1, A2, X, Z, 0); c2 = pl(A1, A2, X, Z, 1); dn = pl(A1, A2, x, z, 4); hb = pl(A1, A2, x, z, 5)
    if dn > .01: hb += dn*dunes(x, z)
    if dn < .99: hb += (1-dn)*(2.2*fbm(x/60, 2., z/60, 3)+.8*max(0., 1-abs(vn(x/19+2, 6.6, z/11))*3.))
    pf = 82.+5*vn(x/140, 3., z/140)+2.0*ns(x/31, 5., z/31)
    if rd < 260 and rl > 10:
        q = sm(150., 24., rd); lo = rl-1.6-2.2*sm(10., 60., rd)*(1.+vn(x/27, 8., z/27))
        for g in range(3):
            if GP[g, 0]-50 < rs < GP[g, 1]+60: lo -= (30. if g < 2 else 0.)*sm(GP[g, 0]-14, GP[g, 0]+18, rs)*sm(GP[g, 1]+44, GP[g, 1]-6, rs)
        if rl > 150: hb = hb*(1-q)+q*(lo if hb > lo or dn < .5 else hb*.25+lo*.75)
        else: pf = pf*(1-q)+q*lo
    base = tab(ER, 100.); g1 = (c1+(er-tab(ER, 90.))*.62+jt)*.86; D1 = max(-g1, (y-pf)*.93); cone = sm(-.30, .80, vn(x/88, 3.3, z/88)+.35*vn(x/41, 5.3, z/41))*sm(26., 60., rd); g2 = (c2+er-base+jt)*.80; D2 = max(-g2, (y-hb)*.92); D = min(D1, D2); sand = 1. if (y-hb) > -3. and D2 < D1 else .7*sm(70., 100., y) if y-pf > -2.5 and D1 <= D2 else 0.
    bed = 14.+3*ns(x/50, 1., z/50); d = y-bed
    if d < D+4: h = min(max(.5+.5*(D-d)/6., 0.), 1.); D = D*(1-h)+d*h-6.*h*(1-h); sand = max(sand, h)
    # what stands on it
    mm = pl(A1, A2, X, Z, 2); tp = pl(A1, A2, x, z, 3); q = 1.; wa = 1e3
    if mm > -420:
        b = 5.5*fbm(x/95, 1.3, z/95, 3); 
        if near and tp > 540 and rd < 300 and rl > 500: w = sm(170., 34., rd); b = b*(1-w)+w*(rl-1.8-2.4*sm(12., 70., rd)*(1+vn(x/33, 3.2, z/33))-tp)
        elif tp > 540: b += 16*max(0., fbm(x/62, 9.9, z/62, 2)-.25)                  # beehive domes, away from the road
        k = st if tp > 520 else 1.; g = (mm+(er-tab(ER, tp))*k+jt)*(.80+.14*(1-st)); a, c = -g, (y-tp-b)*.95; wa = a; r = 9.; h = max(r-abs(a-c), 0.)/r; Dm = max(a, c)+h*h*r*.25
        if tp > 540 and y > 540:
            for g in range(len(KNOBS)):
                a = KNOBS[g, 2]-np.hypot(X-KNOBS[g, 0], Z-KNOBS[g, 1]) 
                if a > -160:                                                     # wind-worn domes, their old dunes still to be read in them bed by bed
                    hk = min(max((y-556.)/(KNOBS[g, 3]-556.), 0.), 1.); a = (KNOBS[g, 2]-a)*(1.+.10*vn(x/70, 5.5, z/70)); sl = sg+3.*vn(x/60, 7.7, z/60)+.12*x
                    a = (a-KNOBS[g, 2]*1.18*np.sqrt(max(0., 1.-hk**2.3))-15.*np.exp(-max(y-560., 0.)/7.)-5.5*vn(x/43, y/33, z/43)-2.6*vn(x/18, y/12, z/18)-1.7*vn(x/170, sl/4.6, z/170)-.8*vn(x/170+5., sl/1.9, z/170)+4.5*np.exp(-ck3*8.)*hk-.5*ns(x/6, y/4, z/6)*det)*.70; a = max(a, (y-KNOBS[g, 3]-3.)*.8); h = min(max(.5+.5*(Dm-a)/10., 0.), 1.); Dm = Dm*(1-h)+a*h-10.*h*(1-h)
        if Dm < D+14: h = min(max(.5+.5*(D-Dm)/14., 0.), 1.); sand *= 1-h; D = D*(1-h)+Dm*h-14.*h*(1-h)*(1. if y < 330 else .3)
        if tp > 540 and y-tp-b > -3. and Dm <= D+.5: sand = .55*sm(.05, .5, vn(x/48, 6.1, z/48)+.2*vn(x/11, 1., z/11))
    if cone > .02:                                                                   # what has come down lies in cones at the foot of the walls: on the platform of the rift, and on the plain
        for fl, o_, ok in ((pf, min(-g2, wa), -g1), (hb, wa, -g2)):
            t = (30.*cone-.74*o_)*sm(-9., 0., o_)                                     # (only outside the wall it fell from)
            if ok < 8. and t > -4. and y < fl+48. and not (near and rl > 480. and rd < 280. and fl > 300.):
                d = max((y-fl-t-1.0*ns(x/6., y/6., z/6.)*det)*.80, ok); h = min(max(.5+.5*(D-d)/3., 0.), 1.); D = D*(1-h)+d*h-3.*h*(1-h); sand = sand*(1-h)-h
    slot = 0.
    if near:
        i = int((x-CX)/CS); j = int((z-CZ)/CS)
        if 0 <= i < CN and 0 <= j < CN:
            c = i*CN+j; bd = 1e9; b3 = 1e9; bi = -1; b3i = -1; ci = 1e9; cb = -1
            for q_ in range(CST[c], CST[c+1]):
                k_ = CLS[q_]; ax, ay, az = x-RF[k_, 0], y-RF[k_, 1], z-RF[k_, 2]; s = RF[k_, 14]; pd = ax*ax+az*az; d3 = pd+ay*ay
                if d3 < b3: b3 = d3; b3i = k_
                if K[0] < s < K[3] and pd < bd: bd = pd; bi = k_
                if K[7]-20 < s < K[8] and d3 < ci: ci = d3; cb = k_
            air = -1e9
            if bi >= 0 and bd < 105*105:
                F = along(RF, bi, x, y, z, True); s = F[14]; a = -(x-F[0])*F[5]+(z-F[2])*F[3]; a /= np.hypot(F[3], F[5]); b = y-F[1]; e0 = min(s-K[0], 90.)
                if s < K[2]:
                    lan = np.exp(-((s-K[1]-150)/120)**2); u = s/29.; sc = scoop(u+b*.018, b/21.+s*.004+3., np.sign(a)*3.3+a*.006); s2 = scoop(s/11.5+b*.03+7., b/8.2+.3*np.sin(s/17), a*.02+9.*np.sign(a)); w = 25.5-7.5*sm(28., 62., b)+13*sm(82., 128., b)+24*lan*(1-sm(56., 84., b))-20*lan*sm(48., 86., b)+15*(.42-sc)+3.4*(.42-s2)*(1-.5*lan)+4.*vn(s/90, b/60, 2.)
                    sh = 15*sm(26., 66., b)*np.sin(s/68.+b/41.); air = min((w-abs(a-sh))*.80, b+15.5+2.4*ns(s/19, a/13, 4.)); air = min(air, e0*1.2+6.) if b < 40 else air
                    if air > -30: slot = sm(-30., -4., air)*sm(0., 80., s-K[0])
                else: q1 = a/37.; q2 = (b+5.)/(53. if b > -5. else 22.); air = (1-(abs(q1)**2.3+abs(q2)**2.3)**(1/2.3))*36.+2.5*ns(s/14, y/12, a/14)
            dx, dz = x-2580.3, z+2711.7; rw = np.hypot(dx, dz)
            if rw < 330 and y > 30:
                th = np.arctan2(dz, dx); fg = 1-abs(vn(np.cos(th)*9.+3, y/210, np.sin(th)*9.))*1.7; w = 209.+(base-er)*.24*(1. if y < 300 else 1.)+5.*max(0., fg)+4.*ns(x/24, y/17, z/24)-jt*.8; ck4, t4 = crack(x/33.+1.7, z/33.+8.1); blk = sm(.30, .42, t4)*sm(.03, .15, ck4)*(6.+9.*sm(.4, 1., t4)+4.*vn(x/26, 1.5, z/26))*sm(48., 80., rw) if rw < 236 else 0.     # the roof that fell in lies on the floor in blocks
                fl = 49.5+3.4*ns(x/46, 2., z/46)+17*sm(100., 214., rw); air = max(air, min((w-rw)*.92, (y-fl-blk-.5*ns(x/7, y/7, z/7)*det)*(.72 if blk > .2 else .95)))
                if rw < 226 and y < 92: sand = .85*(1-sm(.1, 1.2, blk))*sm(150., 60., rw)-.9*sm(150., 196., rw)*(1-sm(.1, 1.2, blk))
            if cb >= 0 and ci < 130*130:
                F = along(RF, cb, x, y, z, False); s = F[14]; a = (x-F[0])*F[9]+(z-F[2])*F[11]; b = y-F[1]; big = sm(K[7]+110, K[7]+260, s)*sm(K[8]-110, K[8]-260, s); r = 34.+30*big; e = np.hypot(a, (b-14-10*big)*(1.12-.10*big)); e = np.hypot(e, max(0., K[7]-s, s-K[8]+4)); sc = scoop(x/26., y/20., z/26.); q = min(r+9*(.42-sc)*(.5+big)+3*ns(x/15, y/12, z/15)-e, b+13.5+3.5*big+3*ns(x/22, 1., z/22)); air = max(air, q)
                if q > -14: slot = max(slot, sm(-14., 0., q))
            if 1500 < x < 2190 and -420 < z < -60 and y > 84:             # the fissure the road climbs
                b = y-109.; zc = -245.+9*np.sin(x/47.+1.)*sm(10., 90., b)*sm(1690., 1760., x)+10*sm(60., 200., b)*np.sin(b/57.)*sm(1700., 1790., x); sc = scoop(x/27., y/33., np.sign(z-zc)*4.+.01*z); w = 27.+7*(.42-sc)-5*sm(70., 150., b)*sm(1700., 1760., x)+8*sm(330., 440., b)+2.2*ns(x/9, y/12, z/9)+26*sm(1930., 2080., x); e = w-abs(z-zc); e = min(e, x-1667.-6*(.4-scoop(y/25., z/19., 2.2))-2*ns(y/12, z/9, 3.)); air = max(air, min(e*.86, b+12.+2*ns(x/17, 3., z/17)))
                if e > -20: slot = max(slot, .9*sm(-20., -3., e))
                if x < 1676.:
                    b = y-np.interp(x, GX, GY); a = z+247.5+5*vn(x/31., y/40., 6.)*sm(14., 40., b); wd = 27.+.30*max(b, 0.)+7*(.42-scoop(x/19., y/17., np.sign(a)*3.7))+5*sm(1640., 1560., x); q = min((wd-abs(a))*.86, b+3.2)
                    br = min(min(b-(34.-14.*(a/25.)**2), 56.+.006*a*a-b)-3.*ns(x/11, y/9, z/11), 8.+.010*a*a+3.*ns(x/13, y/11, z/13)-abs(x-1645.-.20*a)); q = min(q, -br*.8); air = max(air, q)
                    if q > -10: slot = max(slot, .8*sm(-10., 0., q))
            # nothing may stand in the road's own space
            if b3i >= 0 and b3 < 90*90:
                F = along(RF, b3i, x, y, z, False); ax, ay, az = x-F[0], y-F[1], z-F[2]; s = F[14]; u = ax*F[9]+ay*F[10]+az*F[11]; h = ax*F[6]+ay*F[7]+az*F[8]; hw = F[12]
                if F[13] < -.004: r = 1/F[13]; q = 31.-np.hypot(u, h-r) if F[13] < -.05 else min(min(hw, 26.)+7.-abs(u), min(30.-h, h+24.))
                else: q = min((hw+6.)*(1.-min(max(h-6., 0.)/23., 1.)**2.6)**(1/2.6)+1.5*vn(x/9, y/9, z/9)+2.*vn(x/15, y/12, z/15)*sm(8., 16., h)-abs(u), min(29.-h, h+3.4))   # round overhead, as weather leaves it
                air = max(air, q)
            if air > -40:
                k = 3.; h = max(k-abs(D-air), 0.)/k; D2 = max(D, air)+h*h*k*.25
                if air > D+1.5 and slot > .05: sand = 0.
                D = D2
    return D, sand, slot
ARGS = (A1, A2, RD, CST, CLS, RF, K, GP, ER, MS)
