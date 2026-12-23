"""What the twelve pilots are made of. Runs inside Blender (needs mathutils); bl_pilots.py renders and exports what this builds.
Axes: x to the right as seen from the front, -y the front, z up. A pillow is about 1.2 wide, 1.3 tall, .68 thick, its middle at the origin."""
import numpy as np, math
from mathutils.bvhtree import BVHTree
from mathutils import Vector
M = {k: i for i, k in enumerate('body suit trim thread eye white leather metal glass mitt belt plastic mouth tongue hat lamp scarf patch smile openm opent wobble squint lid plastic2 blushy'.split())}
def hexc(s): s = s.lstrip('#'); return [((int(s[i:i+2], 16)/255+.055)/1.055)**2.4 if int(s[i:i+2], 16) > 10 else int(s[i:i+2], 16)/255/12.92 for i in (0, 2, 4)]
F = dict(felt=0, knit=1, flannel=2, burlap=3, velvet=4, cord=5, sail=6, leather=7, quilt=8, web=9, rib=10, fleece=11, none=-1)
# who they are: the colleagues of Lelelilo HQ in racing kit, and Marlow, who was sewn on the circuit from an old sail
P = dict(
 lumina=dict(face=dict(), ears='pinched', seed=1, body=('felt', '#f2a22a'), thread='#7a4a12', cheeks='stars', mitt='#ffd98a', suit=None, scarf=('sail', '#fff1d2'), trim=('felt', '#ffe08a'), leather='#5b3420', metal='#d9a441', belt='#3a2a1c', gear=['goggles_up', 'scarf_tail'], emblem='sun', glow=1, lens='#3fb7d8'),
 nori=dict(face=dict(eye=.92, gap=.93, mouth=(.040, .016, .30)), ears='pinched', seed=2, body=('felt', '#c3cfde'), thread='#33415a', mitt='#e8e4da', suit=('quilt', '#22335a'), scarf=None, trim=('felt', '#4f7f99'), leather='#22262c', metal='#b9bec6', belt='#2c3e66', plastic='#1c2229', plastic2='#ff7a2f', gear=['headset', 'collar'], emblem='gear'),
 pip=dict(face=dict(eye=1.10, mouth=(.082, .040, 0.), tooth=1), ears='round', seed=3, body=('knit', '#f0c987'), thread='#a8742c', mitt='#f3e3c4', suit=('flannel', '#3f6f92'), scarf=None, trim=('felt', '#f2a93b'), leather='#6b4326', metal='#d9a441', belt='#2f4f68', plastic='#f0801f', plastic2='#2a2d31', gear=['hardhat', 'bib'], emblem='bolt'),
 tansy=dict(face=dict(gap=1.05, mouth=(.050, .006, -.25), frown=1), ears='tassel', seed=4, body=('knit', '#d99f2e'), thread='#6b4a12', mitt='#efe0bd', suit=('sail', '#d6f03a'), scarf=None, trim=('felt', '#4f7f99'), leather='#2b2f33', metal='#c9ced4', belt='#c9ced4', plastic='#eef1f2', plastic2='#2b2f33', gear=['safety', 'vest', 'tassels'], emblem='tick', lens='#bfe9f2'),
 mochi=dict(face=dict(mouth=(.030, .018, 0.)), ears='tassel', seed=5, body=('velvet', '#eeaebd'), thread='#b04a52', mitt='#fbe6e4', suit=None, scarf=('sail', '#fbefe6'), trim=('velvet', '#d8605a'), leather='#8a3f3a', metal='#e0b9a0', belt='#b04a52', gear=['beret', 'tassels', 'scarf_bow'], emblem='moon', lids=.5, hat=('felt', '#e07a5f')),
 wren=dict(face=dict(eye=.88, gap=1.16, mouth=(.026, .010, 0.), lash=1), ears='cat', seed=6, body=('flannel', '#e9cfa6'), plaid=('#8f4a35', '#d9765a'), thread='#7a3b28', mitt='#efe3cc', suit=None, scarf=('flannel', '#2f7f86'), trim=('felt', '#d9765a'), leather='#54301f', metal='#c9a24a', belt='#5a6e8c', plastic='#2f8f5a', plastic2='#23282d', gear=['eyeshade', 'pencil', 'bandana'], emblem='nib', shy=1),
 biscuit=dict(face=dict(gap=1.02, mouth=(.060, .030, .35), button=1), ears='pinched', seed=7, body=('burlap', '#cfa677'), thread='#5d4322', mitt='#ead9bb', suit=None, scarf=('flannel', '#c2412d'), trim=('felt', '#8a6a2a'), leather='#6b4a2a', metal='#b8863b', belt='#8a6a2a', gear=['cap', 'bandana', 'patch'], emblem='cookie', hat=('sail', '#f08a24'), hat2='#f6efe0'),
 juno=dict(face=dict(mouth=(.052, .018, .55)), ears='round', seed=8, body=('felt', '#eec27e'), thread='#8a5a20', mitt='#f7e6c8', suit=('leather', '#1f6f63'), scarf=None, trim=('felt', '#5fae94'), leather='#4a2c1c', metal='#e0b04a', belt='#173f3a', gear=['aviators', 'shearling'], emblem='wing', lens='#3a2f1c'),
 quill=dict(face=dict(gap=.98, mouth=(.034, .012, 0.)), ears='cat', seed=9, body=('felt', '#aecbe2'), thread='#3f5f80', mitt='#f1efe8', suit=('sail', '#f4f1ea'), scarf=None, trim=('felt', '#d8605a'), leather='#2c2420', metal='#c9ced4', belt='#d8605a', plastic='#f3f1ec', plastic2='#d8383a', gear=['skullcap', 'glasses', 'collar'], emblem='bars'),
 sorrel=dict(face=dict(eye=.95, gap=1.12, mouth=(.070, .036, 0.), dimple=1), ears='round', seed=10, body=('burlap', '#9dbb93'), thread='#48663f', mitt='#e9e4cf', suit=None, scarf=('sail', '#f0d9a0'), trim=('felt', '#5d8a4e'), leather='#7a5a3a', metal='#c9a24a', belt='#6f5b8c', gear=['straw', 'flower', 'bandana'], emblem='leaf', hat=('web', '#e2c27c'), hat2='#6f5b8c', freckles=1),
 moss=dict(face=dict(mouth=(.040, .016, 0.), tache=1), ears='pinched', seed=11, body=('cord', '#7f9d74'), thread='#3d4f36', mitt='#e6dcc0', suit=None, scarf=('rib', '#a33b35'), trim=('felt', '#c98f4a'), leather='#6a4022', metal='#b98d4a', belt='#4a3a2a', gear=['flycap', 'readers', 'scarf_tail', 'brows'], emblem='pine', lids=.38, hat=('fleece', '#efe2c4')),
 marlow=dict(face=dict(eye=1.03, gap=1.04, mouth=(.062, .024, -.45), darn=1), ears='pinched', seed=12, body=('sail', '#efe8d8'), panels=('#e8622a', '#1f3557'), thread='#c08a3e', mitt='#f0e6d0', suit=None, scarf=('sail', '#e8622a'), trim=('felt', '#1f3557'), leather='#3a2a1e', metal='#c9973f', belt='#e8622a', gear=['beanie', 'grommets', 'rope', 'bandana'], emblem='wave', hat=('rib', '#1f3a5f')),
)
class Kit:
    def __init__(s, body, spec):
        s.sp = spec; s.V, s.F, s.A = [], [], []; s.L = []; s.lod = 7; s.n = 0; s.b = body; v, f = body['v'].astype(float), body['f']; s.bv = v; s.bvh = BVHTree.FromPolygons([Vector(p) for p in v], [tuple(int(i) for i in q) for q in f]); s.uv = []; s.top = max(s.front(x, 0)[0][2] if 0 else 0 for x in (0,)); s.rim = s.rimloop()
        c = v[(abs(v[:, 0]) < .05)]; s.ztop = c[:, 2].max(); s.zbot = c[:, 2].min()
    def add(s, v, f, mat, wind=0., aux=0., uv=None):
        v = np.asarray(v, float); s.V.append(v); s.F += [([int(i)+s.n for i in q], M[mat]) for q in f]; s.L += [s.lod]*len(f); s.A.append(np.stack([np.broadcast_to(wind, len(v)), np.broadcast_to(aux, len(v))], 1).astype(float)); s.uv.append(np.asarray(uv, float) if uv is not None else np.full((len(v), 2), np.nan)); s.n += len(v)
    # ---- where the cloth is
    def ray(s, o, d):
        h = s.bvh.ray_cast(Vector(o), Vector(d).normalized()); return (np.array(h[0]), np.array(h[1])) if h[0] is not None else (None, None)
    def front(s, x, z, side=1):
        p, n = s.ray((x, -2*side, z), (0, side, 0))
        if p is None: q = s.bvh.find_nearest(Vector((x, -.02*side, z))); p, n = np.array(q[0]), np.array(q[1])
        n = n/np.linalg.norm(n); return p, (n if n[1]*side < 0 or abs(n[1]) < 1e-3 else -n)
    def around(s, z, k=72, tilt=0., lift=.0, a0=0.):
        """points round the pillow at a height, just off the cloth"""
        P, N = [], []
        for i in range(k):
            a = 2*math.pi*i/k+a0; d = np.array([math.sin(a), -math.cos(a), 0]); p, n = s.ray(d*3+np.array([0, 0, z+tilt*-d[1]]), -d)
            if p is None: q = s.bvh.find_nearest(Vector(d*.4+np.array([0, 0, z]))); p, n = np.array(q[0]), np.array(q[1])
            n = n if n @ d > 0 else -n; P.append(p+n*lift); N.append(n)
        P = np.array(P); 
        for _ in range(3): P = (np.roll(P, 1, 0)+2*P+np.roll(P, -1, 0))/4
        return P, np.array(N)
    def seat(s, i0, off=.012, deep=.16, mats=None):
        """whatever was added since part i0 is worn, not driven into the head: what lies inside the pillow is brought out onto the cloth, and what is too deep to come out (an ear) goes through it"""
        for a in s.V[i0:]:
            for i, p in enumerate(a):
                f, _ = s.ray((p[0], -2, p[2]), (0, 1, 0)); b, _ = s.ray((p[0], 2, p[2]), (0, -1, 0)); q, n, _, d = s.bvh.find_nearest(Vector(p)); q = np.array(q)
                if d > off+.03: 
                    if f is None or not f[1] < p[1] < b[1] or d > deep: continue
                inside = f is not None and f[1] < p[1] < b[1]; o = (q-p) if inside else (p-q); l = np.linalg.norm(o); o = o/l if l > 1e-5 else np.array(n)
                sd = -1 if p[1] < 0 else 1; h, m = (f, s.ray((p[0], -2, p[2]), (0, 1, 0))[1]) if sd < 0 else (b, s.ray((p[0], 2, p[2]), (0, -1, 0))[1])
                if inside and abs(m[1]) > .45: a[i] = h+np.array([0, sd*off*1.15, 0]); continue               # straight out to the side it came from, so that neighbours stay neighbours
                want = off if inside else max(d, off); a[i] = q+o*want
    def rimloop(s):
        nx, ny = int(s.b['nx']), int(s.b['ny']); g = np.arange(nx*ny).reshape(ny, nx); i = np.concatenate([g[-1, :-1], g[::-1][:-1, -1], g[0, ::-1][:-1], g[:-1, 0]]); return s.bv[i]
    # ---- shapes
    def tube(s, P, r, mat, k=8, close=False, cap=True, up=None, flat=1., wind=0., aux=0., up_n=None):
        P = np.asarray(P, float); n = len(P); r = np.broadcast_to(r, n); T = np.roll(P, -1, 0)-np.roll(P, 1, 0)
        if not close: T[0] = P[1]-P[0]; T[-1] = P[-1]-P[-2]
        T /= np.linalg.norm(T, axis=1, keepdims=True)+1e-12; V = []; u = np.array(up if up is not None else (0, 0, 1.)); 
        for i in range(n):
            if up_n is not None: u = np.asarray(up_n[i], float)
            b = np.cross(T[i], u); l = np.linalg.norm(b); b = b/l if l > 1e-6 else np.cross(T[i], (1, 0, 0)); a = np.cross(b, T[i]); a /= np.linalg.norm(a)+1e-12
            if up_n is None: u = a
            for j in range(k): t = 2*math.pi*j/k; V.append(P[i]+b*math.cos(t)*r[i]+a*math.sin(t)*r[i]*flat)
        f = [(i*k+j, i*k+(j+1) % k, ((i+1) % n)*k+(j+1) % k, ((i+1) % n)*k+j) for i in range(n if close else n-1) for j in range(k)]
        if cap and not close: f += [tuple(range(k))[::-1], tuple((n-1)*k+j for j in range(k))]
        w = np.repeat(np.broadcast_to(wind, n), k); x = np.repeat(np.broadcast_to(aux, n), k); s.add(V, f, mat, w, x)
    def ribbon(s, P, N, w, th, mat, wind=0., bulge=0., close=False, aux=0.):
        """a strap lying on a surface: P its middle, N out of the surface"""
        P, N = np.asarray(P, float), np.asarray(N, float); n = len(P); w = np.broadcast_to(w, n); T = np.gradient(P, axis=0) if not close else np.roll(P, -1, 0)-np.roll(P, 1, 0); V = []; pr = [(-1, 0), (-1, .75), (-.86, 1), (-.4, 1+bulge), (.4, 1+bulge), (.86, 1), (1, .75), (1, 0)]; k = len(pr)
        for i in range(n):
            t = T[i]/(np.linalg.norm(T[i])+1e-9); m = N[i]-t*(N[i] @ t); m /= np.linalg.norm(m)+1e-9; b = np.cross(t, m)
            for a, h in pr: V.append(P[i]+b*a*w[i]+m*h*th)
        f = [(i*k+j, i*k+(j+1) % k, ((i+1) % n)*k+(j+1) % k, ((i+1) % n)*k+j) for i in range(n if close else n-1) for j in range(k)]
        if not close: f += [tuple(range(k))[::-1], tuple((n-1)*k+j for j in range(k))]
        s.add(V, f, mat, np.repeat(np.broadcast_to(wind, n), k), aux)
    def strap(s, pts, w, th, mat, side=1, n=24, lift=.004, **k):
        """over the cloth from one point to the next (x, z on the front or back)"""
        q = np.array(pts, float); d = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(q, axis=0), axis=1))]); t = np.linspace(0, d[-1], n); X = np.interp(t, d, q[:, 0]); Z = np.interp(t, d, q[:, 1]); PN = [s.front(a, b, side) for a, b in zip(X, Z)]; P = np.array([p for p, _ in PN]); N = np.array([m for _, m in PN])
        for _ in range(2): P[1:-1] = (P[:-2]+2*P[1:-1]+P[2:])/4; N[1:-1] = (N[:-2]+2*N[1:-1]+N[2:])/4
        s.ribbon(P+N*lift, N, w, th, mat, **k)
    def ell(s, c, r, mat, nu=20, nv=12, R=None, v0=0., v1=1., wind=0., aux=0., bump=None):
        """part of a ball: v 0 the top, 1 the bottom"""
        V = []; R = np.eye(3) if R is None else R
        for j in range(nv+1):
            t = math.pi*(v0+(v1-v0)*j/nv)
            for i in range(nu): a = 2*math.pi*i/nu; q = np.array([math.sin(t)*math.sin(a)*r[0], -math.sin(t)*math.cos(a)*r[1], math.cos(t)*r[2]]); q = q*(bump(a, t) if bump else 1); V.append(R @ q+np.array(c))
        s.add(V, [(j*nu+i, (j+1)*nu+i, (j+1)*nu+(i+1) % nu, j*nu+(i+1) % nu) for j in range(nv) for i in range(nu)], mat, wind, aux)
    def lathe(s, c, pr, mat, n=28, R=None, sx=1., sy=1., close=False, aux=0.):
        """profile (radius, height) turned round z"""
        R = np.eye(3) if R is None else R; V = [R @ np.array([math.sin(2*math.pi*i/n)*q*sx, -math.cos(2*math.pi*i/n)*q*sy, h])+np.array(c) for q, h in pr for i in range(n)]; m = len(pr); s.add(V, [(j*n+i, ((j+1) % m)*n+i, ((j+1) % m)*n+(i+1) % n, j*n+(i+1) % n) for j in range(m if close else m-1) for i in range(n)], mat, 0, aux)
    def frame(s, x, z, side=1, spin=0.):
        """a place on the cloth: origin, and a matrix whose x runs sideways, y up along the cloth, z out"""
        p, n = s.front(x, z, side); u = np.array([0, 0, 1.]); r = np.cross(u, n); r /= np.linalg.norm(r); u = np.cross(n, r); c, d = math.cos(spin), math.sin(spin); return p, np.stack([r*c+u*d, u*c-r*d, n], 1)
    def felt(s, poly, x, z, mat, side=1, th=.014, lift=.003, spin=0., scale=1., wrap=True, aux=0., wind=0.):
        """a shape cut from felt and laid on the cloth, following it. poly: outline round (0, 0)"""
        q = np.array(poly, float)*scale; c, d = math.cos(spin), math.sin(spin); q = np.stack([q[:, 0]*c-q[:, 1]*d, q[:, 0]*d+q[:, 1]*c], 1); n = len(q); rings = [(0., 1.), (.34, 1.), (.68, 1.), (.90, .97), (1., .55), (1.02, 0.)]; V = []; sg = side
        for k, h in rings:
            for i in range(n): p, m = s.front(x+sg*q[i, 0]*k, z+q[i, 1]*k, side); V.append(p+m*(lift+th*h))
        f = [(j*n+i, (j+1)*n+i, (j+1)*n+(i+1) % n, j*n+(i+1) % n) for j in range(len(rings)-1) for i in range(n)]; s.add(V, f if side > 0 else [t[::-1] for t in f], mat, wind, aux)
    def stitch(s, a, b, na, r=.0065, mat='thread', h=1.0):
        """one stitch: thread that comes up at a, arches and goes down at b"""
        a, b = np.asarray(a, float), np.asarray(b, float); L = np.linalg.norm(b-a); t = np.linspace(0, 1, 5); s.lod = 1; s.tube([a+(b-a)*k+na*(math.sin(k*math.pi)**.6*r*1.5*h-r*.3) for k in t], r*np.array([.8, 1, 1, 1, .8]), mat, 5, cap=False); s.lod = 7
    def outline(s, poly, x, z, side=1, step=.036, inset=.90, r=.0052, spin=0., scale=1., lift=.016, mat='thread'):
        """running stitches just inside the edge of a felt shape"""
        q = np.array(poly, float)*scale*inset; c, d = math.cos(spin), math.sin(spin); q = np.stack([q[:, 0]*c-q[:, 1]*d, q[:, 0]*d+q[:, 1]*c], 1); q = np.concatenate([q, q[:1]]); d = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(q, axis=0), axis=1))]); n = max(4, int(d[-1]/step)); 
        for i in range(n):
            a, b = [np.array([np.interp(t*d[-1], d, q[:, 0]), np.interp(t*d[-1], d, q[:, 1])]) for t in ((i+.18)/n, (i+.76)/n)]; (pa, na), (pb, nb) = [s.front(x+side*w[0], z+w[1], side) for w in (a, b)]; s.stitch(pa+na*lift, pb+nb*lift, (na+nb)/2, r, mat)
circle = lambda r, n=20: [(r*math.sin(2*math.pi*i/n), r*math.cos(2*math.pi*i/n)) for i in range(n)]
star = lambda R, r, k=5, sub=2: [p for i in range(2*k) for a, b in [((R if i % 2 == 0 else r), (r if i % 2 == 0 else R))] for j in range(sub) for t in [j/sub] for w0, w1 in [(math.pi*i/k, math.pi*(i+1)/k)] for p in [((a*math.sin(w0)*(1-t)+b*math.sin(w1)*t), (a*math.cos(w0)*(1-t)+b*math.cos(w1)*t))]]
def dense(p, step=.02):
    p = np.array(p, float); o = []
    for a, b in zip(p, np.roll(p, -1, 0)): n = max(1, int(np.linalg.norm(b-a)/step)); o += [tuple(a+(b-a)*i/n) for i in range(n)]
    return o
EMB = dict(sun=lambda: star(.17, .105, 10, 3), gear=lambda: [(r*math.sin(a), r*math.cos(a)) for i in range(48) for a in [2*math.pi*i/48] for r in [.16 if (i//3) % 2 else .125]], bolt=lambda: dense([(.03, .18), (-.10, -.02), (-.01, -.02), (-.04, -.18), (.10, .05), (.01, .05), (.07, .18)]), tick=lambda: dense([(-.16, .0), (-.10, .06), (-.04, -.01), (.10, .15), (.16, .09), (-.04, -.13)]),
  moon=lambda: [(.15*math.sin(a), .15*math.cos(a)) for a in np.linspace(.6, 5.7, 26)]+[(.055+.118*math.sin(a), .052+.118*math.cos(a)) for a in np.linspace(5.4, .9, 18)], nib=lambda: dense([(0, .18), (.045, .08), (.085, -.03), (.06, -.16), (-.06, -.16), (-.085, -.03), (-.045, .08)]), cookie=lambda: [(r*math.sin(a), r*math.cos(a)) for i in range(40) for a in [2*math.pi*i/40] for r in [.15*(1-.30*max(0, math.cos((a-.9)*1.0))**14*(.8+.2*math.cos(a*22)))]],
  wing=lambda: dense([(-.19, .07), (-.05, .04), (0, .10), (.05, .04), (.19, .07), (.13, -.01), (.06, -.05), (0, -.10), (-.06, -.05), (-.13, -.01)]), bars=lambda: dense([(-.13, -.13), (-.13, -.02), (-.05, -.02), (-.05, .05), (.035, .05), (.035, .14), (.13, .14), (.13, -.13)]), leaf=lambda: [(.095*math.sin(math.pi*t)**.8*(1 if k else -1), .17*(1-2*t) if k else -.17*(1-2*t)) for k in (1, 0) for t in np.linspace(0, .96, 15)],
  pine=lambda: dense([(0, .18), (.06, .08), (.035, .08), (.10, -.01), (.06, -.01), (.13, -.11), (.022, -.11), (.022, -.17), (-.022, -.17), (-.022, -.11), (-.13, -.11), (-.06, -.01), (-.10, -.01), (-.035, .08), (-.06, .08)]), wave=lambda: [(x, .055+.045*math.sin(x*22)) for x in np.linspace(-.17, .17, 24)]+[(x, -.055+.045*math.sin(x*22)) for x in np.linspace(.17, -.17, 24)])
def rotx(a): c, s = math.cos(a), math.sin(a); return np.array([[1, 0, 0], [0, c, -s], [0, s, c]])
def roty(a): c, s = math.cos(a), math.sin(a); return np.array([[c, 0, s], [0, 1, 0], [-s, 0, c]])
def rotz(a): c, s = math.cos(a), math.sin(a); return np.array([[c, -s, 0], [s, c, 0], [0, 0, 1]])
EX, EZ, MZ, CZ = .158, .045, -.085, -.050                                          # half the distance between the eyes; eyes, mouth, cheeks above the middle
def build(name, body, info):
    sp = P[name]; k = Kit(body, sp); v = k.bv; gear = sp['gear']; add = k.add
    # ---- the cloth itself. aux: how rosy
    side = body['side']; ch = np.zeros(len(v))
    if sp.get('cheeks') != 'stars':
        for sx in (-1, 1): ch = np.maximum(ch, np.exp(-(((v[:, 0]-sx*.275)/.078)**2+((v[:, 2]-CZ)/.052)**2)**1.2)*(side > 0))
    add(v, body['f'], 'body', 0, ch, body['uv'])
    # ---- its seam: a flat welt and blanket stitches, or a sailmaker's rope
    R = k.rim; d = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(np.concatenate([R, R[:1]]), axis=0), axis=1))]); L = d[-1]; at = lambda t: np.array([np.interp(t % L, d, np.append(R[:, a], R[0, a])) for a in range(3)])
    if 'rope' in gear:
        n = 260; C = np.array([at(L*i/n) for i in range(n)]); cen = np.array([0, 0, 0]); O = C-cen; O[:, 1] = 0; O /= np.linalg.norm(O, axis=1, keepdims=True); C = C+O*.012
        for ph in range(3): k.tube([C[i]+(O[i]*math.cos(a)+np.array([0, 1, 0])*math.sin(a))*.0135 for i in range(n) for a in [2*math.pi*(ph/3+i*46/n)]], .0135, 'thread', 6, close=True)
    else:
        kn = sp['body'][0] == 'knit'; n = int(L/(.060 if kn else .052)); r = .0092 if kn else .0074
        for i in range(n):
            p = at(L*(i+.5)/n); t = at(L*(i+.5)/n+.01)-at(L*(i+.5)/n-.01); t /= np.linalg.norm(t); o = np.cross(t, (0, 1, 0)); o = o if o @ p > 0 else -o; q = p-o*(.042+.005*math.sin(i*7.)); a, na = k.front(q[0], q[2], 1); b, nb = k.front(q[0], q[2], -1); s1 = t*.003*math.sin(i*3.1)
            p2 = at(L*(i+1.5)/n); k.lod = 1; k.tube([a-na*.006+s1, a+na*r*.7, a+(p-a)*.5+na*r*.8, p+o*r*.6, b+(p-b)*.5+nb*r*.8, b+nb*r*.7, b-nb*.006-s1], r, 'thread', 5, cap=False); k.tube([p+o*r*.8, p2+o*r*.8], r*.85, 'thread', 4, cap=False)
            if i % 2 == 0: k.lod = 2; k.tube([a+na*r*.5+s1, a+(p-a)*.6+na*r*1.1, p+o*r*.8, b+(p-b)*.6+nb*r*1.1, b+nb*r*.5-s1], r*1.7, 'thread', 3, cap=False)
            k.lod = 7
    # ---- the face
    lens = 'aviators' in gear; ey = []; fc = sp['face']; es = fc.get('eye', 1.); EX = globals()['EX']*fc.get('gap', 1.)
    for sx in (-1, 1):
        o, B = k.frame(sx*EX, EZ); ey.append(o); K = lambda q: o+B @ (np.array(q)*es); btn = fc.get('button') and sx < 0
        V = [K((math.sin(t)*math.sin(a)*.060, math.sin(t)*math.cos(a)*.076, math.cos(t)*.040-.004)) for t in np.linspace(0, math.pi*.58, 9) for a in np.linspace(0, 2*math.pi, 20, endpoint=False)]; add(V, [(j*20+i, (j+1)*20+i, (j+1)*20+(i+1) % 20, j*20+(i+1) % 20) for j in range(8) for i in range(20)], 'eye') if not btn else None
        if btn:                                                              # an eye that was lost once, and a coat button in its place
            k.lathe(K((0, .002, .004)), [(.026, .020), (.050, .021), (.060, .026), (.068, .024), (.071, .014), (.068, .0), (.05, -.004)], 'plastic2', 34, B); k.lathe(K((0, .002, .004)), [(0, .0205), (.030, .0205)], 'plastic2', 34, B); Q = [(-.014, -.014), (.014, .014), (-.014, .014), (.014, -.014)]
            for a, b in ((0, 1), (2, 3)): k.tube([K((*(np.array(Q[a])*(1-t)+np.array(Q[b])*t), .026+.010*math.sin(t*math.pi)+.002)) for t in np.linspace(0, 1, 6)], .0052, 'thread', 6)
            for h in Q: k.ell(K((h[0], h[1]+.002, .0245)), (.0060, .0060, .002), 'mouth', 8, 5, B)
        for hx, hy, r in ((-.018, .028, .0195), (.018, -.026, .0110)) if not btn else (): z = math.sqrt(max(0, 1-(hx/.060)**2-(hy/.076)**2))*.040-.004; nn = np.array([hx/.060**2, hy/.076**2, z/.040**2]); nn /= np.linalg.norm(nn); a = np.cross(nn, (0, 1, 0)); a /= np.linalg.norm(a); b = np.cross(nn, a); add([K(np.array([hx, hy, z])+nn*(.0024*(1-q*q)+.0004)+(a*math.sin(w)+b*math.cos(w))*r*q) for q in (0, .55, .85, 1.) for w in np.linspace(0, 2*math.pi, 14, endpoint=False)], [(j*14+i, (j+1)*14+i, (j+1)*14+(i+1) % 14, j*14+(i+1) % 14) for j in range(3) for i in range(14)], 'white')
        # shut tight when it is hit; heavy lids on those who never quite wake up
        k.tube([K((sx*-(.055-.11*abs(t)), .034*(-1 if t < 0 else 1)*abs(t)*1.6, .012)) for t in np.linspace(-1, 1, 9)], .0105, 'squint', 7)
        if sp.get('lids'):
            h = sp['lids']; V = [K((math.sin(t)*math.sin(a)*.065, math.sin(t)*math.cos(a)*.082, math.cos(t)*.0455-.004)) for t in np.linspace(0, math.pi*.58, 9) for a in np.linspace(-math.pi*h, math.pi*h, 15)]; add(V, [(j*15+i, (j+1)*15+i, (j+1)*15+i+1, j*15+i+1) for j in range(8) for i in range(14)], 'lid'); k.tube([V[8*15-15*q] for q in range(0)]+[K((.066*math.sin(a)*.98, .083*math.cos(a)*.98, .010)) for a in np.linspace(-math.pi*h, math.pi*h, 9)] if False else [V[j*15] for j in range(8, -1, -1)]+[V[j*15+14] for j in range(1, 9)], .0062, 'thread', 6)
    info['eyes'] = [list(map(float, e)) for e in ey]; o, B = k.frame(0, MZ); info['mouth'] = list(map(float, o)); K = lambda q: o+B @ np.array(q); on = lambda x, y: K((x, y, (k.front(o[0]+x, o[2]+y)[0]-o) @ B[:, 2]))
    mw, md, ms = fc.get('mouth', (.052, .026, 0.)); k.tube([on(mw*t, -md*(1-t*t)+.006+ms*.030*t*(1 if t*ms > 0 else .3))+B[:, 2]*(.0055-.009*abs(t)**8) for t in np.linspace(-1, 1, 17)], .0088, 'smile', 7)
    if fc.get('dimple'): [k.tube([on(sx*(mw+.004)+.006*math.sin(t), .006+.014*math.cos(t))+B[:, 2]*.004 for t in np.linspace(-1.2, 1.2, 6)], .0055, 'smile', 5) for sx in (-1, 1)]
    if fc.get('tooth'): k.felt([(-.013, .012), (.013, .012), (.014, -.014), (.008, -.021), (-.008, -.021), (-.014, -.014)], .012, MZ-md-.006, 'mitt', th=.009, lift=.004)
    if fc.get('tache'):                                                     # combed sheepskin, parted in the middle
        for sx in (-1, 1):
            for i in range(11): t = i/10; a, m = k.front(sx*(.008+.050*t), MZ+.034-.006*t); c, m2 = k.front(sx*(.026+.105*t), MZ+.004-.012*t+.030*t*t); k.tube([a+m*.010, (a+c)/2+m*(.036-.010*t)+np.array([0, 0, .010]), c+m2*.012], [.012, .013, .004], 'mitt', 6)
    if fc.get('frown'):
        for sx in (-1, 1): k.tube([k.front(sx*(EX+x), EZ+.100+.020*x/.05*1.)[0]+B[:, 2]*.006 for x in np.linspace(-.050, .050, 9)], [.006, .010, .012, .012, .012, .011, .010, .008, .005], 'thread', 7)
    if fc.get('lash'):
        for sx in (-1, 1):
            for a in (.62, .95, 1.28): e, m = k.front(sx*(EX+math.sin(a)*.052*es), EZ+math.cos(a)*.070*es); e2, _ = k.front(sx*(EX+math.sin(a)*.090*es), EZ+math.cos(a)*.108*es); k.tube([e+m*.010, (e+e2)/2+m*.014, e2+m*.010], [.0058, .0050, .0028], 'mouth', 5)
    if fc.get('darn'):                                                      # an old tear over one eye, mended at sea
        pa = np.array([.235, .185]); pb = np.array([.130, .120]); u = (pb-pa)/np.linalg.norm(pb-pa); w2 = np.array([-u[1], u[0]]); k.tube([k.front(*(pa+(pb-pa)*t))[0]+k.front(*(pa+(pb-pa)*t))[1]*.004 for t in np.linspace(-.1, 1.1, 12)], .0045, 'mouth', 5)
        for t in (.08, .30, .52, .74, .94): c = pa+(pb-pa)*t; a, na = k.front(*(c+w2*.024)); b, nb = k.front(*(c-w2*.024+u*.006)); k.stitch(a, b, (na+nb)/2, r=.0068)
    mo = lambda a: (.056*math.sin(a), .012+(.012 if math.cos(a) > 0 else .062)*math.cos(a)); ring = np.linspace(0, 2*math.pi, 24, endpoint=False)
    add([on(q*mo(a)[0], .0+(mo(a)[1]+.012)*q-.012)+B[:, 2]*(.0025+.0035*(1-q)) for q in (0, .5, .85, 1.) for a in ring], [(j*24+i, (j+1)*24+i, (j+1)*24+(i+1) % 24, j*24+(i+1) % 24) for j in range(3) for i in range(24)], 'openm'); k.tube([on(mo(a)[0], mo(a)[1])+B[:, 2]*.004 for a in ring], .0062, 'openm', 6, close=True)
    add([on(.034*q*math.sin(a), -.036+.020*q*math.cos(a))+B[:, 2]*(.0062+.006*(1-q*q)) for q in (0, .5, .85, 1.) for a in ring], [(j*24+i, (j+1)*24+i, (j+1)*24+(i+1) % 24, j*24+(i+1) % 24) for j in range(3) for i in range(24)], 'opent')
    k.tube([on(.058*t, .011*math.sin(t*8.6)-.012)+B[:, 2]*.0055 for t in np.linspace(-1, 1, 21)], .0088, 'wobble', 7)
    if sp.get('cheeks') == 'stars':
        for sx in (-1, 1): k.felt(star(.062, .030, 5, 3), sx*.285, CZ, 'trim', th=.009, spin=sx*.12)
    if sp.get('freckles'):
        for sx in (-1, 1):
            for a, b in ((.0, .012), (.032, -.004), (-.028, -.010), (.008, -.026)): p, n = k.front(sx*.275+a, CZ+b); k.ell(p, (.0062,)*3, 'thread', 8, 5)
    # ---- harness: from the seam over each side to a round buckle, a lap strap, and the label every pillow has
    bz = -.375; 
    for sx in (-1, 1): k.strap([(sx*.530, -.110), (sx*.33, -.215), (sx*.035, bz)], .034, .0085, 'belt'); None if 'bib' in gear else k.strap([(sx*.52, -.110), (sx*.36, -.24), (0, -.36)], .034, .0085, 'belt', side=-1)
    k.strap([(0, bz), (0, -.60)], .034, .0085, 'belt'); p, B = k.frame(0, bz); k.lathe(p+B[:, 2]*.010, [(.0, .030), (.030, .030), (.036, .027), (.038, .020), (.052, .020), (.060, .016), (.062, .006), (.060, 0)], 'metal', 28, B); k.lathe(p+B[:, 2]*.010, [(0, .0335), (.016, .0335), (.018, .030)], 'plastic2' if 'plastic2' in sp else 'trim', 16, B)
    p = at(L*.30); q = np.array([1 if p[0] > 0 else -1, 0, 0]); z0 = -.02; p, _ = k.ray((3, 0, z0), (-1, 0, 0)); lb = [(0, 0), (.05, .004), (.095, -.004)]; k.ribbon([p+np.array([a, b, -a*.10]) for a, b in lb], [(0, -1, 0)]*3, .042, .004, 'white', wind=[0, .5, 1])
    # ---- hands on the yoke
    for sx in (-1, 1):
        c = np.array([sx*.262, -.560, -.300]); Rm = roty(sx*.42) @ rotx(-.5); k.ell(c, (.088, .074, .112), 'mitt', 20, 14, Rm); th = c+Rm @ np.array([-sx*.050, -.066, .040]); k.ell(th, (.060, .030, .034), 'mitt', 14, 8, Rm @ roty(sx*.35)); arm, n = k.front(sx*.47, -.235); a = np.linspace(0, 1, 9)[:, None]; mid = (arm+c)/2+np.array([sx*.13, .02, -.02]); k.tube((1-a)**2*arm+2*a*(1-a)*mid+a*a*(c+np.array([sx*.03, .04, -.02])), .040, 'body' if not sp['suit'] else 'suit', 12, wind=0); w = c+np.array([sx*.022, .036, -.018])+Rm @ np.array([0, .02, -.055]); 
        k.tube([np.array([sx*.262, -.578, -.305])+np.array([0, .010*t, (.112 if t < 0 else .118)*t]) for t in np.linspace(-1, 1, 7)], [.024, .029, .030, .030, .030, .031, .026], 'leather', 12, aux=1.); k.ell((sx*.262, -.566, -.186), (.018, .018, .012), 'lamp' if sx > 0 else 'trim', 12, 7, aux=1.)
    k.tube([(x, -.607-.045*math.cos(x/.262*1.5), -.415+.03*(abs(x)/.262)**2) for x in np.linspace(-.262, .262, 13)], .0165, 'metal', 10, aux=1.); k.tube([(0, -.64, -.415), (0, -.70, -.56), (0, -.74, -.70)], .024, 'metal', 10, aux=1.)
    for sx in (-1, 1): p = np.array([sx*.25, -.05, k.zbot-.035]); k.ell(p, (.135, .165, .070), 'plastic2' if 0 else 'mouth', 20, 10)     # felt feet, seen only out of the cockpit
    k.strapped = True
    # ---- clothes
    def panel(cut, mat, off=.017, hem=True):
        """cloth over the cloth: the part of the pillow where cut(x, z, side) > 0, a little further out"""
        f = body['f']; Pn = np.zeros_like(v); 
        for a, b, c in ((0, 1, 2), (0, 2, 3)): m = np.cross(v[f[:, b]]-v[f[:, a]], v[f[:, c]]-v[f[:, a]]); [np.add.at(Pn, f[:, j], m) for j in (a, b, c)]
        Pn /= np.linalg.norm(Pn, axis=1, keepdims=True)+1e-9; sd = side.copy(); c = np.array([cut(x, z, q) for (x, _, z), q in zip(v, np.where(sd == 0, 1, sd))]); cb = np.array([cut(x, z, -1) for x, _, z in v]); V, FF, key = [], [], {}
        def vert(i, j=None, t=0, w=0):
            kk = (i, j, w)
            if kk not in key: p = v[i] if j is None else v[i]*(1-t)+v[j]*t; n = Pn[i] if j is None else Pn[i]*(1-t)+Pn[j]*t; key[kk] = len(V); V.append(p+n*(off if w == 0 else -.004))
            return key[kk]
        for q in f:
            back = any(side[i] < 0 for i in q) or all(side[i] == 0 for i in q); val = [cb[i] if back and side[i] <= 0 else c[i] for i in q]; out = []; ed = []
            for a in range(4):
                i, j = int(q[a]), int(q[(a+1) % 4]); x, y = val[a], val[(a+1) % 4]
                if x > 0: out.append(vert(i))
                if (x > 0) != (y > 0): t = x/(x-y); g = (i, j, t) if i < j else (j, i, 1-t); out.append(vert(*g)); ed.append((g, x > 0))
            if len(out) > 2: FF.append(out)
            if len(ed) == 2 and hem: a, b = [vert(*g, w=0) for g, _ in ed]; c2, d2 = [vert(*g, w=1) for g, _ in ed]; FF.append((a, b, d2, c2) if ed[0][1] else (b, a, c2, d2))
        add(V, FF, mat)
    if sp['suit']:
        vn = lambda x, z, q: (-.185+.42*abs(x)-(.0 if q > 0 else -.05))-z if 'bib' not in gear else 0
        if 'bib' in gear: panel(lambda x, z, q: (-.175-z if abs(x) < .30 else -.42-z-.0*abs(x)) if q > 0 else -.20-z-abs(x)*.5, 'suit')
        elif 'vest' in gear: panel(lambda x, z, q: min(abs(x)-(.085+max(0, z+.42)*.55) if q > 0 else 1, .02-z*1.0-(.10 if q > 0 else 0)), 'suit')
        elif 'shearling' in gear: panel(lambda x, z, q: min(-.185-z+.10*abs(x), 1), 'suit')
        else: panel(lambda x, z, q: min(-.205-z+.16*abs(x), 1), 'suit')
    if 'bib' in gear:
        for sx in (-1, 1): k.strap([(sx*.245, -.20), (sx*.33, -.10), (sx*.50, .02)], .036, .010, 'suit', lift=.010); p, B = k.frame(sx*.245, -.215); k.lathe(p+B[:, 2]*.022, [(0, .010), (.022, .010), (.028, .006), (.030, 0)], 'metal', 18, B)
    if 'vest' in gear:
        for q in (1, -1):
            for z in ((-.27, -.17) if q < 0 else (-.27,)):
                for sx in (-1, 1): k.strap([(sx*(.20 if q > 0 else 0), z), (sx*.535, z)], .024, .004, 'belt', side=q, lift=.0125)
        for sx in (-1, 1): k.strap([(sx*.36, .0), (sx*.33, -.17), (sx*.25, -.27)], .022, .004, 'belt', side=-1, lift=.0135)
    if 'collar' in gear or 'shearling' in gear:
        sh = 'shearling' in gear; z = -.185; C, N = k.around(z, 80, tilt=-.045, lift=.022 if sh else .012); fr = .60+.40*np.abs(N[:, 1]); k.tube(C-N*(.016 if sh else .010), (.066 if sh else .036)*fr*(1+.06*np.sin(np.arange(80)*.9)*np.sin(np.arange(80)*.37)), 'hat' if sh else 'suit', 14 if sh else 10, close=True, up_n=N, flat=.8)
    # ---- scarves
    if sp['scarf'] and ('scarf_tail' in gear or 'scarf_bow' in gear or 'bandana' in gear):
        z = -.190; C, N = k.around(z, 84, tilt=-.05, lift=.018)
        if 'bandana' in gear:
            wr = lambda j: 1+.16*np.sin(np.arange(84)*.71+j)*np.sin(np.arange(84)*.23+j); fr = .55+.45*np.abs(N[:, 1])
            k.tube(C-N*.012, .040*fr*wr(0), 'scarf', 12, close=True, up_n=N, flat=.62); k.tube(C-N*.010+np.array([0, 0, -.034]), .030*fr*wr(2), 'scarf', 10, close=True, up_n=N, flat=.7)
            V = []; n = 13; rows = 9
            for j in range(rows):
                for i in range(n): x = (i/(n-1)*2-1)*(.46*(1-j/(rows-1)*.96)); q, m = k.front(x, z-.02-.235*j/(rows-1)-.03*(1-(x/.5)**2)*(j == 0)); V.append(q+m*(.020+.010*math.sin(x*21+j*.7)*(1-j/rows)+.004*math.sin(i*2.1)))
            add(V, [(j*n+i, (j+1)*n+i, (j+1)*n+i+1, j*n+i+1) for j in range(rows-1) for i in range(n-1)], 'scarf'); q, m = k.front(0, z, -1); 
            k.ell(q+m*.035, (.042, .036, .036), 'scarf', 14, 9)
            for sx in (-1, 1): k.ribbon([q+m*.03+np.array([sx*.045*t*(1+t), .10*t+.02*math.sin(t*5), -.055*t*t]) for t in np.linspace(.2, 1.9, 9)], [(0, .35, 1)]*9, np.linspace(.024, .055, 9), .006, 'scarf', wind=np.linspace(0, 1, 9)**1.3)
        else:
            for j, (dz, r) in enumerate(((.0, .040), (-.055, .036))): C, N = k.around(z+dz, 84, tilt=-.05+.05*j, lift=.012); fr = .55+.45*np.abs(N[:, 1]); i84 = np.arange(84); [k.tube(C+N*o+np.stack([0*C[:, 0], 0*C[:, 0], h+.007*np.sin(i84*.30+j*2+o*90)], 1), r*q*fr*(1+.16*np.sin(i84*.71+j+h*50)*np.sin(i84*.23+j)), 'scarf', 12, close=True, up_n=N, flat=.60) for o, h, q in ((.004, .012, 1.0), (.0, -.020, .8))]
            if 'scarf_bow' in gear:
                q, m = k.front(0, z-.02); k.ell(q+m*.045, (.036, .032, .036), 'scarf', 14, 10)
                for sx in (-1, 1):
                    t = np.linspace(0, 2*math.pi, 19); k.ribbon([q+m*(.05+.02*math.sin(a))+np.array([sx*(.012+.15*math.sin(a/2)**1.3), 0, .060*math.sin(a)*.9]) for a in t], [np.array([0, 0, 1])*math.copysign(1, math.cos(a/2+.01))+m*.4 for a in t], .036, .006, 'scarf'); k.ribbon([q+m*(.045+.012*t)+np.array([sx*(.02+.055*t), 0, -.02-.115*t]) for t in np.linspace(0, 1, 6)], [m]*6, np.linspace(.020, .040, 6), .006, 'scarf')
            else:
                q, m = k.front(-.16, z-.02, -1); k.ell(q+m*.036, (.050, .040, .046), 'scarf', 14, 10)
                for j, (dx, Lt, w) in enumerate(((-.10, 1.02, .078), (.09, .82, .072))): t = np.linspace(0, 1, 26); k.ribbon([q+m*.03+np.array([dx*a*2.2+.05*math.sin(a*7+j)*a, Lt*a*.90, .44*a**1.25+.045*math.sin(a*9+j*2)*a]) for a in t], [(0, -.2*math.cos(a*9+j*2)*a, 1) for a in t], w*(.55+.45*np.minimum(1, t*3)), .0075, 'scarf', wind=t**1.2)
    # ---- head gear
    zt = k.ztop
    if 'goggles_up' in gear or 'safety' in gear:
        sf = 'safety' in gear; z = .285 if not sf else .275; C, N = k.around(z, 90, tilt=.06, lift=.004); k.ribbon(np.concatenate([C, C[:1]]), np.concatenate([N, N[:1]]), .032 if sf else .027, .010, 'belt' if sf else 'leather', close=False)
        if sf:
            V = []; n = 36
            wide = lambda a: np.array([math.copysign(abs(math.sin(a))**.62, math.sin(a))*.335, math.copysign(abs(math.cos(a))**.72, math.cos(a))*(.098 if math.cos(a) > 0 else .104)-(.045*max(0, 1-abs(math.sin(a))*3.) if math.cos(a) < 0 else 0)*-1])
            S = lambda x, y, h: (lambda pn: pn[0]+pn[1]*h)(k.front(x, z-.02+y)); a = np.linspace(0, 2*math.pi, n, endpoint=False)
            for h0, h1, q0, q1, m in ((.0, .062, 1.10, 1.02, 'plastic'),): V = [S(*(wide(b)*q0), h0-.004) for b in a]+[S(*(wide(b)*q0), h1*.7) for b in a]+[S(*(wide(b)*q1), h1) for b in a]+[S(*(wide(b)*.90), h1*.98) for b in a]+[S(*(wide(b)*.88), h1*.60) for b in a]; add(V, [(j*n+i, (j+1)*n+i, (j+1)*n+(i+1) % n, j*n+(i+1) % n) for j in range(4) for i in range(n)], m)
            add([S(*(wide(b)*q), .040+.022*(1-q*q)) for q in (0, .4, .7, .9) for b in a], [(j*n+i, (j+1)*n+i, (j+1)*n+(i+1) % n, j*n+(i+1) % n) for j in range(3) for i in range(n)], 'glass')
            for sx in (-1, 1): p = S(sx*.36, 0, .03); k.lathe(p, [(0, .02), (.024, .02), (.030, .012), (.030, -.02)], 'plastic2', 16, k.frame(sx*.36, z-.02)[1])
        else:
            for sx in (-1, 1):
                p, B = k.frame(sx*.150, z-.012); B = B @ roty(sx*.14); o = p+B[:, 2]*.004; k.lathe(o, [(.118, -.004), (.128, .010), (.126, .030), (.112, .040)], 'leather', 32, B); k.lathe(o, [(.112, .030), (.114, .062), (.108, .070), (.097, .070), (.092, .064), (.090, .044)], 'metal', 36, B); k.lathe(o, [(0, .064), (.04, .062), (.070, .057), (.091, .050)], 'glass', 32, B)
                for a in range(6): t = a*math.pi/3+.3; k.ell(o+B @ np.array([math.sin(t)*.120, math.cos(t)*.120, .032]), (.0055,)*3, 'metal', 8, 5)
            p, B = k.frame(0, z-.012); k.tube([p+B @ np.array([x, .012-.012*(x/.05)**2, .052]) for x in np.linspace(-.05, .05, 7)], .012, 'metal', 8)
    dome = lambda c, r, mat, v1=.5, nu=40, nv=14, R=None, bump=None: k.ell(c, r, mat, nu, nv, R, 0, v1, bump=bump)
    if 'hardhat' in gear:
        c = np.array([0, .0, zt-.155]); r = (.400, .345, .300); Rm = rotx(.06); rid = lambda a, t: 1+.040*math.exp(-((math.sin(a)*math.sin(t))/.16)**2)*(math.sin(t) > .0)+.010*math.exp(-((math.sin(a)*math.sin(t)-.42)/.10)**2)+.010*math.exp(-((math.sin(a)*math.sin(t)+.42)/.10)**2)
        dome(c, r, 'plastic', .5, 48, 18, Rm, rid); k.lathe(c, [(1., 0), (1.075, -.012), (1.085, -.026), (1.07, -.030), (.97, -.022), (.95, .02)], 'plastic', 48, Rm, r[0], r[1]); k.lathe(c, [(.985, .012), (.99, .045), (.975, .05)], 'plastic2', 48, Rm, r[0]*1.02, r[1]*1.03)
        V = [c+Rm @ np.array([math.sin(a)*(r[0]*1.03), -math.cos(a)*r[1]*1.03-.145*math.cos(a)**1.6*q, -.012-.045*q*math.cos(a)-.004*0]) for q in (0, .5, .9, 1.0) for a in np.linspace(-1.35, 1.35, 25)]; add(V+[p-np.array([0, 0, .012]) for p in V], [(j*25+i, (j+1)*25+i, (j+1)*25+i+1, j*25+i+1) for j in range(3) for i in range(24)]+[(100+j*25+i, 100+j*25+i+1, 100+(j+1)*25+i+1, 100+(j+1)*25+i) for j in range(3) for i in range(24)]+[(75+i, 175+i, 176+i, 76+i) for i in range(24)], 'plastic')
        p = c+Rm @ np.array([0, -r[1]*1.02, .105]); B = Rm @ rotx(math.pi/2-.25); k.lathe(p, [(.062, -.03), (.062, .035), (.056, .046), (.050, .046), (.047, .030)], 'plastic2', 26, B); k.lathe(p, [(0, .038), (.03, .037), (.049, .030)], 'lamp', 22, B)
        for sx in (-1, 1): k.strap([(sx*.40, zt-.17), (sx*.43, .14), (sx*.42, .0)], .014, .006, 'leather', lift=.006)
    if 'skullcap' in gear:
        c = np.array([0, 0, zt-.170]); r = (.405, .345, .300); i0 = len(k.V); dome(c, r, 'plastic', .52, 72, 24); k.seat(i0, .016, .11); i0 = len(k.V); k.lathe(c, [(.98, .010), (1.035, .004), (1.05, -.018), (1.035, -.042), (.98, -.046)], 'leather', 72, None, r[0], r[1]); k.seat(i0, .024, .11)
        for sx in (-1, 0, 1): t = np.linspace(-.98, .98, 40)*math.pi/2; q = [np.array([sx*.085, -math.sin(a)*r[1]*1.004*math.sqrt(1-(sx*.085/r[0])**2), math.cos(a)*r[2]*1.004*math.sqrt(1-(sx*.085/r[0])**2)]) for a in t]; k.ribbon([c+p for p in q], [p/np.array(r)**2 for p in q], .026 if sx == 0 else .010, .0022, 'plastic2')
    if 'beanie' in gear:
        c = np.array([0, 0, zt-.170]); r = (.415, .345, .325); i0 = len(k.V); dome(c, r, 'hat', .5, 80, 24, None, lambda a, t: 1+.012*math.sin(t*9)*math.sin(t)); k.seat(i0, .014, .12); i0 = len(k.V); k.lathe(c, [(1.0, .085), (1.06, .080), (1.10, .050), (1.112, .005), (1.105, -.045), (1.075, -.075), (1.02, -.080), (.97, -.05)], 'hat', 80, None, r[0], r[1]); k.seat(i0, .034, .12); k.lathe(c+(0, 0, r[2]), [(0, .012), (.02, .01), (.032, 0)], 'hat', 14)
        k.felt([(-.052, -.030), (.052, -.030), (.052, .030), (-.052, .030)], 0, 0, 'leather', th=.0) if False else k.lathe(c+np.array([0, -r[1]*1.105, .0]), [(0, .012), (.036, .012), (.040, .006), (.040, -.01)], 'metal', 20, rotx(math.pi/2))
    if 'beret' in gear:
        Rm = roty(.30) @ rotx(.10); c = np.array([.13, .0, zt+.015]); pr = [(0, .100), (.10, .104), (.24, .092), (.36, .055), (.415, .005), (.405, -.038), (.33, -.060), (.26, -.062), (.255, -.085), (.262, -.095), (.250, -.098)]; pr = [(np.interp(t, range(11), [q[0] for q in pr]), np.interp(t, range(11), [q[1] for q in pr])) for t in np.linspace(0, 10, 25)]; i0 = len(k.V); k.lathe(c, pr, 'hat', 72, Rm, 1., .86); k.seat(i0, .020, .30); k.tube([c+Rm @ np.array([0, 0, h]) for h in (.095, .125, .150)], [.014, .011, .010], 'hat', 8)
    if 'cap' in gear:
        c = np.array([0, .0, zt-.150]); r = (.375, .325, .315); Rm = rotx(.10); i0 = len(k.V); dome(c, r, 'hat', .5, 72, 24, Rm, lambda a, t: 1-.013*abs(math.cos(a*3))**14*math.sin(t)); k.seat(i0, .014, .11); i0 = len(k.V); k.lathe(c+(0, 0, 0), [(1.012, .05), (1.025, .0), (1.01, -.03), (.96, -.02)], 'hat', 72, Rm, r[0], r[1]); k.seat(i0, .020, .11); k.ell(c+Rm @ np.array([0, 0, r[2]]), (.022, .022, .012), 'patch', 12, 6)
        n = 25; V = [c+Rm @ np.array([math.sin(a)*(r[0]*.99+.0*q), -math.cos(a)*r[1]*.99-.300*q*max(0, math.cos(a*.98))**.62, .012-.040*q*q+.075*(math.sin(a)**2)*-q]) for q in (0, .35, .7, .93, 1.) for a in np.linspace(-1.22, 1.22, n)]; m = len(V); add(V+[p-np.array([0, 0, .013]) for p in V], [(j*n+i, (j+1)*n+i, (j+1)*n+i+1, j*n+i+1) for j in range(4) for i in range(n-1)]+[(m+j*n+i, m+j*n+i+1, m+(j+1)*n+i+1, m+(j+1)*n+i) for j in range(4) for i in range(n-1)]+[(4*n+i, m+4*n+i, m+4*n+i+1, 4*n+i+1) for i in range(n-1)], 'hat')
        for q0 in (.30, .52, .74): k.lod = 3; k.tube([(V[int(math.floor(q0/.35))*n+i]*(1-(q0/.35 % 1))+V[min(4, int(math.floor(q0/.35))+1)*n+i]*(q0/.35 % 1) if q0 < .70 else V[2*n+i]*(1-(q0-.7)/.23)+V[3*n+i]*(q0-.7)/.23)+Rm @ np.array([0, 0, .003]) for i in range(1, n-1)], .0042, 'thread', 5, cap=False); k.lod = 7   # rows of stitching on the peak
        a = np.linspace(-.62, .62, 15); V = [c+Rm @ (np.array([math.sin(b)*math.sin(t), -math.cos(b)*math.sin(t), math.cos(t)])*np.array(r)*1.012) for t in np.linspace(.80, 1.42, 9) for b in a]; add(V, [(j*15+i, (j+1)*15+i, (j+1)*15+i+1, j*15+i+1) for j in range(8) for i in range(14)], 'patch')
        q = [(math.sin(b)*math.sin(t), -math.cos(b)*math.sin(t), math.cos(t)) for b, t in [(.27*math.sin(w), 1.13+.20*math.cos(w)) for w in np.linspace(0, 2*math.pi, 24, endpoint=False)]]; V = [c+Rm @ (np.array(z)*np.array(r)*1.030) for z in q]; o = np.mean(V, 0)*1.0+Rm @ np.array([0, -.006, 0]); add([o]+V, [(0, 1+i, 1+(i+1) % 24) for i in range(24)], 'trim')
    if 'eyeshade' in gear:
        z = .315; C, N = k.around(z, 90, tilt=.05, lift=.004); k.ribbon(np.concatenate([C, C[:1]]), np.concatenate([N, N[:1]]), .030, .014, 'plastic2'); n = 31; V = []
        for q in (0, .3, .6, .9, 1.0):
            for a in np.linspace(-1.22, 1.22, n): p, m = k.front(.385*math.sin(a), z-.006); V.append(p+m*.012+np.array([math.sin(a)*.05*q, -.250*q*max(0, math.cos(a))**.75, -.070*q-.02*q*abs(math.sin(a))]))
        add(V, [(j*n+i, (j+1)*n+i, (j+1)*n+i+1, j*n+i+1) for j in range(4) for i in range(n-1)], 'glass'); k.tube(V[4*n:], .0085, 'plastic2', 7)
    if 'straw' in gear:
        Rm = roty(-.10) @ rotx(.07); c = np.array([-.02, 0, zt-.045]); pr = [(0, .185), (.18, .185), (.255, .172), (.275, .150), (.290, .02), (.300, .004), (.40, -.002), (.50, -.014), (.505, -.022), (.50, -.030), (.40, -.018), (.28, -.012)]; d2 = np.concatenate([[0], np.cumsum([math.dist(a, b) for a, b in zip(pr, pr[1:])])]); t = np.linspace(0, d2[-1], 40); pr2 = [(np.interp(q, d2, [a[0] for a in pr])+.0045*abs(math.sin(q*95)), np.interp(q, d2, [a[1] for a in pr])+.0045*abs(math.sin(q*95))) for q in t]; i0 = len(k.V); k.lathe(c, pr2, 'hat', 72, Rm, 1., .90); k.seat(i0, .012, .20); k.lathe(c, [(.284, .085), (.294, .082), (.302, .022), (.294, .012)], 'patch', 56, Rm, 1., .90)
        for sx in (-1, 1): k.strap([(sx*.36, zt-.08), (sx*.44, .15), (sx*.43, -.02), (sx*.40, -.16)], .012, .005, 'patch', lift=.004)
    if 'flycap' in gear:
        c = np.array([0, 0, zt-.150]); r = (.385, .335, .305); i0 = len(k.V); dome(c, r, 'leather', .5, 72, 24, None, lambda a, t: 1-.016*abs(math.cos(a*2))**30*math.sin(t)); k.seat(i0, .014, .12); i0 = len(k.V); k.lathe(c, [(1.0, .055), (1.08, .050), (1.13, .015), (1.135, -.025), (1.09, -.060), (.99, -.06)], 'hat', 76, None, r[0], r[1]); k.seat(i0, .034, .12)
        for sx in (-1, 1):
            V = []; n = 9; rows = 11
            for j in range(rows):
                for i in range(n): z = zt-.145-.40*j/(rows-1); w = .150*(1-.52*(j/(rows-1))**1.4); y = (i/(n-1)*2-1)*w; p, m = k.ray((sx*3, y*1.2, z), (-sx, 0, 0)); p = p if p is not None else np.array([sx*.5, y, z]); m = m if m is not None else np.array([sx, 0, 0]); V.append(p+np.array([sx, 0, 0])*(.020+.05*j/(rows-1)))
            idx = [(j*n+i, (j+1)*n+i, (j+1)*n+i+1, j*n+i+1) for j in range(rows-1) for i in range(n-1)]; w = np.repeat(np.linspace(0, .45, rows), n); add(V, idx if sx < 0 else [q[::-1] for q in idx], 'leather', w); add([p-np.array([sx*.016, 0, 0]) for p in V], [q[::-1] for q in idx] if sx < 0 else idx, 'hat', w); rim = [V[i] for i in range(n)][::-1]+[V[j*n] for j in range(1, rows)]+[V[(rows-1)*n+i] for i in range(1, n)]+[V[j*n+n-1] for j in range(rows-2, 0, -1)]; k.tube(np.array(rim)-np.array([sx*.008, 0, 0]), .020, 'hat', 8, close=True, wind=.2)
        z = zt-.075
        for sx in (-1, 1): p = c+np.array([sx*.135, -math.sqrt(1-(.135/r[0])**2-(.13/r[2])**2)*r[1], .13]); B = np.stack([np.array([1, 0, 0]), np.array([0, .45, .89]), np.array([0, -.89, .45])], 1) @ roty(sx*.25); k.lathe(p-B[:, 2]*.01, [(.092, 0), (.100, .012), (.098, .042), (.088, .050), (.080, .046), (.078, .030)], 'metal', 30, B); k.lathe(p-B[:, 2]*.01, [(0, .046), (.04, .044), (.079, .034)], 'glass', 26, B)
    if 'headset' in gear:
        t = np.linspace(-1.42, 1.42, 40); C = [np.array([math.sin(a)*.655, .03, zt-.33+math.cos(a)*.455]) for a in t]; k.ribbon(C, [np.array([math.sin(a), 0, math.cos(a)]) for a in t], .036, .016, 'plastic'); k.ribbon([p-np.array([math.sin(a), 0, math.cos(a)])*.020 for p, a in zip(C, t)][8:-8], [-np.array([math.sin(a), 0, math.cos(a)]) for a in t][8:-8], .030, .016, 'leather')
        for sx in (-1, 1):
            c = np.array([sx*.600, .02, .10]); B = np.stack([np.array([0, 1, 0])*sx, np.array([0, 0, 1.]), np.array([sx, 0, 0])], 1); k.lathe(c, [(.10, -.055), (.150, -.050), (.164, -.025), (.158, .0), (.13, .008)], 'leather', 34, B, 1, 1.12); k.lathe(c, [(.142, .0), (.146, .045), (.130, .075), (.085, .088), (.0, .090)], 'plastic', 34, B, 1, 1.12); k.lathe(c, [(.074, .0885), (.080, .094), (.088, .0885)], 'lamp', 30, B, 1, 1.12); k.tube([c+(sx*.04, .0, .15), c+(sx*.06, 0, .24), np.array([sx*.645, .03, zt-.33+.455*math.cos(1.42)+.04])], .018, 'metal', 8)
        s0 = np.array([-.66, -.03, .02]); q = [s0, s0+(-.01, -.16, -.06), np.array([-.52, -.43, -.13]), np.array([-.30, -.455, -.150]), np.array([-.165, -.462, -.130])]; t = np.linspace(0, 4, 30); q = np.array([[np.interp(a, range(5), [p[i] for p in q]) for i in range(3)] for a in t]); 
        for _ in range(8): q[1:-1] = (q[:-2]+2*q[1:-1]+q[2:])/4
        k.tube(q, .0085, 'metal', 8); k.ell(q[-1], (.036, .026, .026), 'hat2' if 0 else 'mouth', 16, 10)
    if 'glasses' in gear or 'readers' in gear:
        rd = 'readers' in gear; r = .098 if not rd else .080; dz = 0 if not rd else -.045; rim = 'leather' if not rd else 'metal'; cs = []
        for sx in (-1, 1): p, B = k.frame(sx*(EX+(.004 if rd else .006)), EZ+dz); B = np.stack([np.cross((0, 0, 1.), B[:, 2])/np.linalg.norm(np.cross((0, 0, 1.), B[:, 2])), np.array([0, 0, 1.]), B[:, 2]], 1); o = p+B[:, 2]*.056; cs.append((o, B)); t = np.linspace(0, 2*math.pi, 36, endpoint=False); k.tube([o+B @ np.array([math.sin(a)*r, math.cos(a)*r*(1 if not rd else .72), 0]) for a in t], .0098 if not rd else .0068, rim, 8, close=True); e, m = k.front(sx*.50, EZ+.05); k.tube([o+B @ np.array([sx*r, .012, 0]), o+B @ np.array([sx*(r+.05), .016, -.01]), e+m*.012, k.ray((sx*3, .02, EZ+.07), (-sx, 0, 0))[0]+(sx*.008, 0, 0)], .0070, rim, 7)
        a, b = cs[0][0]+cs[0][1] @ np.array([r, .012, 0]), cs[1][0]+cs[1][1] @ np.array([-r, .012, 0]); k.tube([a*(1-t)+b*t+np.array([0, -.012, .016])*math.sin(t*math.pi) for t in np.linspace(0, 1, 8)], .0085 if not rd else .0060, rim, 7)
    if lens:
        cs = []
        for sx in (-1, 1):
            p, B = k.frame(sx*(EX+.018), EZ-.002); B = np.stack([np.cross((0, 0, 1.), B[:, 2])/np.linalg.norm(np.cross((0, 0, 1.), B[:, 2])), np.array([0, 0, 1.]), B[:, 2]], 1); o = p+B[:, 2]*.058; t = np.linspace(0, 2*math.pi, 40, endpoint=False); sh = [np.array([(.122+.016*math.sin(a)*sx*-math.cos(a))*math.sin(a)-sx*.020*max(0, math.cos(a)), (.082 if math.cos(a) > 0 else .112)*math.cos(a), 0]) for a in t]; k.tube([o+B @ q for q in sh], .0075, 'metal', 8, close=True); add([o+B @ (q*w+np.array([0, 0, .020*(1-w*w)])) for w in (0, .4, .75, .98) for q in sh], [(j*40+i, (j+1)*40+i, (j+1)*40+(i+1) % 40, j*40+(i+1) % 40) for j in range(3) for i in range(40)], 'glass'); cs.append((o, B)); e, m = k.front(sx*.50, EZ+.06); k.tube([o+B @ np.array([sx*.118, .040, 0]), e+m*.016, k.ray((sx*3, .02, EZ+.08), (-sx, 0, 0))[0]+(sx*.008, 0, 0)], .0062, 'metal', 7)
        for h in (.030, .078): a, b = cs[0][0]+cs[0][1] @ np.array([.10, h, 0]), cs[1][0]+cs[1][1] @ np.array([-.10, h, 0]); k.tube([a*(1-t)+b*t+np.array([0, -.010, .008])*math.sin(t*math.pi) for t in np.linspace(0, 1, 8)], .0058, 'metal', 7)
    if 'pencil' in gear:
        a, m = k.front(.43, .22); u = np.array([-.62, .05, .78]); u /= np.linalg.norm(u); a = a+m*.030; B = np.stack([np.cross(u, m)/np.linalg.norm(np.cross(u, m)), np.cross(u, np.cross(u, m))/np.linalg.norm(np.cross(u, m)), u], 1); k.lathe(a-u*.17, [(0, 0), (.021, 0), (.021, .30)], 'lamp' if 0 else 'patch', 6, B); k.lathe(a-u*.17, [(.021, .30), (.007, .365)], 'mitt', 6, B); k.lathe(a-u*.17, [(.007, .365), (0, .385)], 'mouth', 6, B); k.lathe(a-u*.17, [(.022, -.002), (.0225, -.03), (.0225, .0)], 'metal', 12, B); k.lathe(a-u*.20, [(0, -.035), (.016, -.030), (.021, -.012), (.021, .0)], 'trim', 12, B)
    if 'flower' in gear:
        q, B = k.frame(.33, .305); 
        for i in range(6): t = i*math.pi/3; k.ell(q+B @ np.array([math.sin(t)*.048, math.cos(t)*.048, .020]), (.030, .044, .012), 'white', 12, 7, B @ rotz(-t))
        k.ell(q+B[:, 2]*.028, (.026, .026, .016), 'plastic' if 0 else 'patch2' if 0 else 'trim', 14, 8, B)
    if 'patch' in gear: sq = dense([(-.085, -.070), (.085, -.078), (.080, .075), (-.078, .080)], .03); k.felt(sq, -.36, .225, 'scarf', th=.007, spin=.12); k.outline(sq, -.36, .225, spin=.12, lift=.009, r=.0062, mat='white')
    if 'brows' in gear:
        for sx in (-1, 1):
            for i in range(9): t = i/8*2-1; p, m = k.front(sx*(EX+.006+t*.062), EZ+.108+.018*(1-t*t)); k.tube([p, p+m*.024+np.array([sx*(t*.020+.010), 0, .004]), p+m*.030+np.array([sx*(t*.05+.022), 0, -.020])], [.014, .013, .004], 'white', 6)
    if 'tassels' in gear:
        for sx in (-1, 1):
            i = np.argmax(v[:, 2]*.9+v[:, 0]*sx); p = v[i]; k.ell(p+np.array([sx*.018, 0, .012]), (.026,)*3, 'trim', 12, 8); k.lathe(p+np.array([sx*.050, 0, -.030]), [(.0, .045), (.022, .040), (.030, .020), (.022, .004), (.027, -.004)], 'trim', 12)
            for j in range(16): a = j*2.4; w = .023*math.sqrt((j+.5)/16); c = p+np.array([sx*.050+math.sin(a)*w, math.cos(a)*w, -.032]); k.tube([c, c+np.array([math.sin(a)*.012, math.cos(a)*.012, -.075]), c+np.array([math.sin(a)*.020, math.cos(a)*.020, -.150])], [.0058, .0055, .0045], 'trim', 5, wind=[0, .5, 1])
    if 'grommets' in gear:
        nx, ny = int(body['nx']), int(body['ny']); g = np.arange(nx*ny).reshape(ny, nx)
        for a, b in ((0, 0), (0, -1), (-1, 0), (-1, -1)): c = v[g[a, b]]; t = np.array([-np.sign(c[0])*.075, 0, -np.sign(c[2])*.075]); q = c+t; f1, n1 = k.front(q[0], q[2], 1); f2, n2 = k.front(q[0], q[2], -1); [k.lathe(f, [(.018, -.010), (.020, .008), (.030, .012), (.040, .008), (.043, -.002)], 'metal', 22, B) for f, n in ((f1, n1), (f2, n2)) for r in [np.cross((0, 0, 1.), n)] for r in [r/np.linalg.norm(r)] for B in [np.stack([r, np.cross(n, r), n], 1)]]
    # ---- the emblem on the back of the head, where the one behind can see it: a felt disc, and a shape on it
    ez = .205 if not set(gear) & {'hardhat', 'skullcap', 'beanie', 'cap', 'flycap'} else .100; k.felt(circle(.205, 30), 0, ez, 'patch', side=-1, th=.013); k.outline(circle(.205, 30), 0, ez, side=-1, inset=.93, lift=.0145, r=.0060); e = EMB[sp['emblem']](); k.felt(e, 0, ez, 'trim', side=-1, th=.011, lift=.0155); info['ez'] = ez; info['ztop'] = float(zt); return k
