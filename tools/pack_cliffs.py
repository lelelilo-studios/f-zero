"""Packs the baked towers into build/cliffs.mesh.json + cliffs.json (node tools/split.mjs then cuts them for the game), scatters vegetation, and
renders the shore-distance map.  usage: pack_cliffs.py <dir written by build_cliffs.py>"""
import sys, os, json, numpy as np
from scipy.spatial import cKDTree
from scipy.ndimage import distance_transform_edt, binary_closing, binary_fill_holes
from PIL import Image
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import meshpack, fast_simplification as fs, zlib
ROOT = os.path.join(os.path.dirname(__file__), '..'); src = sys.argv[1]; names = [n for n in open(src+'/names').read().split() if os.path.exists(f'{src}/{n}.npz')]
T = json.load(open(ROOT+'/assets/track.json')); P = np.array(T['pos']).reshape(-1, 3); tree = cKDTree(P[::3]); rng = np.random.default_rng(5)
blob = []; off = 0; meshes = []; veg = []
def put(a):
    global off
    b = a.tobytes(); b += b'\0'*(-len(b) % 4); blob.append(b); o = off; off += len(b); return o
def mesh(d, lod, key, keep=1.):
    v, n, f, c = [d[k+str(lod)] for k in 'vnfc']
    if keep < 1:
        vv, ff = fs.simplify(v.astype('f4'), f.astype('i4'), target_reduction=1-keep, agg=4); _, i = cKDTree(v).query(vv, k=3); n = n[i].mean(1); n /= np.linalg.norm(n, axis=1, keepdims=True)+1e-9; c = c[i].mean(1); v, f = vv, ff
    m, z = meshpack.encode(v, n, f, c); m.update(name=key, off=put(np.frombuffer(z, 'u1')), len=len(z)); meshes.append(m); return m
def scatter(d, dens, shrubs=False):                                                # x y z scale type yaw sky-ao
    g = np.random.default_rng(len(d['v1'])) if shrubs else rng           # own stream: extra shrubs must not move the islands
    v, n, f, c = [d[k+'1'] for k in 'vnfc']; a, b, e = v[f[:, 0]], v[f[:, 1]], v[f[:, 2]]; ar = .5*np.linalg.norm(np.cross(b-a, e-a), axis=1); m = c[f].mean(1); w = ar*np.clip(m[:, 1]*1.35-.25, 0, 1)
    N = int(w.sum()*dens)
    if N < 1: return np.zeros((0, 7))
    t = g.choice(len(f), N, p=w/w.sum()); r = g.uniform(0, 1, (N, 2)); s = r.sum(1) > 1; r[s] = 1-r[s]; p = a[t]+(b-a)[t]*r[:, :1]+(e-a)[t]*r[:, 1:]; nn = n[f[t]].mean(1); ao = m[t, 0]
    big = (nn[:, 1] > .45) & (g.uniform(size=N) < .42); big &= not shrubs; sc = np.where(big, g.uniform(.62, 1.45, N), g.uniform(.62 if shrubs else .60, 1.30 if shrubs else 1.20, N)); ty = np.where(big, g.integers(0, 4, N), g.integers(4, 8, N))
    p = p-nn*np.where(big, .3, .5*sc)[:, None]; return np.concatenate([p, sc[:, None], ty[:, None], g.uniform(0, 6.283, (N, 1)), ao[:, None]], 1)
from scipy.sparse import coo_matrix; from scipy.sparse.csgraph import connected_components
def load(nm):                                                        # drop crumbs that marching cubes left hanging in the air
    z = np.load(f'{src}/{nm}.npz'); d = {k: z[k] for k in z.files}
    for l in '012':
        if 'v'+l not in d: continue
        v, f = d['v'+l], d['f'+l]; _, w = np.unique(np.round(v, 3), axis=0, return_inverse=True); w = w.ravel(); g = w[f]; e = np.concatenate([g[:, :2], g[:, 1:]]); m = w.max()+1; k, lab = connected_components(coo_matrix((np.ones(len(e)), (e[:, 0], e[:, 1])), (m, m)), False); lab = lab[w]
        fl = lab[f[:, 0]]; cnt = np.bincount(fl, minlength=k); lo = np.full(k, 1e9); np.minimum.at(lo, lab, v[:, 1]); keep = (cnt > .02*cnt.max()) & (lo < 3) | (cnt == cnt.max()); q = keep[fl]
        if l == '0': print(nm, 'pieces', k, 'kept', int(keep.sum()), 'faces dropped', int((~q).sum()), 'of', len(f))
        f = f[q]; u, i = np.unique(f, return_inverse=True); d['f'+l] = i.reshape(-1, 3)
        for c in 'vnc': d[c+l] = d[c+l][u]
        v, f = d['v'+l]-d['v'+l].mean(0), d['f'+l]; vol = np.einsum('ij,ij->', v[f[:, 0]], np.cross(v[f[:, 1]], v[f[:, 2]]))/6
        if vol < 0: d['f'+l] = f[:, ::-1]                             # faces must wind outwards, or the game shows the inside of the rock
    if not nm.startswith('isle'):                                    # a summit stub a few vertices wide reads as a chimney pot against the sky: press it into the crown
        v = d['v0'] = d['v0'].copy(); t = cKDTree(v[:, [0, 2]]); hi = np.nonzero(v[:, 1] > v[:, 1].max()-12)[0]; lim = {}
        for i in hi:
            q = np.array(t.query_ball_point(v[i, [0, 2]], 8.)); r = q[np.hypot(*(v[q][:, [0, 2]]-v[i, [0, 2]]).T) > 4.]
            if len(r) and v[i, 1] > v[r, 1].max()+.8: lim[i] = v[r, 1].max()+.2
        for i, y in lim.items(): v[i, 1] = y
        if lim: print(nm, 'stub vertices pressed down', len(lim), 'top now', v[:, 1].max().round(1))
    return d
near = []; isles = []; shore_v = []
tn = P[int(T['tunnel'][0]/T['length']*len(P))-4:int(T['tunnel'][1]/T['length']*len(P))+4] if 'tunnel' in T else P[:0]; dark = cKDTree(tn)
def cave(p, r=30): d, i = dark.query(p); return (d < r) & (np.minimum(i, len(tn)-1-i)*T['length']/len(P) > 34)          # nothing grows deep inside the tunnel
def treeline(d):                                                     # far islands carry no plants: their canopy is pushed out of the rock itself, clump by clump, so the skyline stays ragged
    g = np.random.default_rng(len(d['v1'])); v, n, c = d['v1'], d['n1'], d['c1']; _, w = np.unique(np.round(v, 2), axis=0, return_inverse=True); w = w.ravel(); k = np.clip((c[:, 1]-.25)*2.4, 0, 1)*np.clip(n[:, 1]*1.4+.75, 0, 1)
    h = g.beta(.8, 1.1, w.max()+1)[w]; d['v1'] = v+(n*.55+[0, .75, 0])*(k*(h*6.4-1.2))[:, None]; c = c.copy(); c[:, 0] *= 1-k*.55*(1-h); d['c1'] = c; return d
for nm in names:
    d = load(nm)
    if nm.startswith('isle'): q = scatter(d, .046); isles.append([mesh(d, 0, nm), mesh(treeline(d), 1, nm+'_far'), q]); continue
    for l in '012': d['c'+l] = d['c'+l].copy(); d['c'+l][cave(d['v'+l]), 1] = 0
    near.append([mesh(d, 0, nm), mesh(d, 1, nm+'_1'), mesh(d, 2, nm+'_2')]); s = np.concatenate([a := scatter(d, .080), scatter(d, .17, True)]); s = s[(tree.query(s[:, :3])[0] < np.where(np.arange(len(s)) < len(a), 1e9, 62))]; s = s[~cave(s[:, :3])]; dist, _ = tree.query(s[:, :3]); veg.append(np.concatenate([s, dist[:, None]], 1)); shore_v.append(d['v1'][(d['v1'][:, 1] > -3.) & (d['v1'][:, 1] < 6)])
inst = []; pt = cKDTree(P[::20][:, [0, 2]]); placed = []; sun = np.arctan2(-.878, -.4615)
def ok(x, z, r): return pt.query([x, z])[0] > r+95 and all(np.hypot(x-a, z-b) > (r+c)*.86 for a, b, c in placed)
CZ = 590.                                                            # middle of the circuit
for band, (r0, r1, cnt, s0, s1) in [(0, (-350, 420, 5, .45, .8)), (0, (700, 1500, 17, .8, 1.35)), (1, (1500, 2700, 38, .8, 1.9)), (2, (2700, 5200, 64, 1.1, 2.9)), (3, (5200, 9500, 64, 2.0, 4.6))]:
    k = tries = 0
    while k < cnt and tries < 6000:
        tries += 1; a = rng.uniform(-np.pi, np.pi); r = rng.uniform(r0, r1)+350; x, z = np.cos(a)*r, np.sin(a)*r*1.18+CZ
        da = abs((a-sun+np.pi) % (2*np.pi)-np.pi)
        if da < .30 and rng.uniform() < .82: continue                 # keep the glitter path mostly open
        if z < -1250 and abs(x) < 1500 and z > -3700: continue        # reserved for the city shore
        s = rng.uniform(s0, s1)
        if not ok(x, z, 85*s): continue
        placed.append((x, z, 85*s)); inst.append([{1: 8}.get(j := int(rng.integers(0, len(isles))), j), x, z, s, s*rng.uniform(.75, 1.25), rng.uniform(0, 6.283), band]); k += 1
def place(q, i): c, s = np.cos(i[5]), np.sin(i[5]); return np.stack([(q[:, 0]*c+q[:, 2]*s)*i[3]+i[1], q[:, 1]*i[4], (-q[:, 0]*s+q[:, 2]*c)*i[3]+i[2]], 1)
for i in inst:
    if i[6] > 1: continue
    s = isles[i[0]][2]; q = s[rng.uniform(size=len(s)) < (1. if i[6] == 0 else .55)].copy(); q[:, :3] = place(q[:, :3], i); q[:, 3] *= 1.0 if i[6] == 0 else 1.35; dist, _ = tree.query(q[:, :3]); veg.append(np.concatenate([q, dist[:, None]], 1))
V = np.concatenate(veg).astype('f4'); V = V[V[:, 7] > 15]; V = V[np.argsort(np.round(V[:, 0]/160)*1000+np.round(V[:, 2]/160))]
q = V.copy(); lo, hi = V[:, :4].min(0), V[:, :4].max(0); U16 = np.round((V[:, :4]-lo)/(hi-lo)*65535).astype('u2'); B8 = np.stack([V[:, 4], V[:, 5]/6.2832*255, V[:, 6]*255], 1).round().astype('u1')
z = zlib.compress(meshpack.planes(meshpack.delta16(U16))+meshpack.planes(B8), 9); vg = dict(n=len(V), lo=lo.round(3).tolist(), hi=hi.round(3).tolist(), off=put(np.frombuffer(z, 'u1')), len=len(z))
SHORE = (-2048, -1486, 4096)                                         # x, z of the corner and width of the shore map
json.dump(dict(shore=SHORE, near=near, isles=[i[:2] for i in isles], inst=[[int(i[0])]+[round(float(x), 3) for x in i[1:]] for i in inst], veg=vg, size=off), open(ROOT+'/build/cliffs.json', 'w'), separators=(',', ':'))
meshpack.save(ROOT+'/build/cliffs.mesh.json', b''.join(blob))
N = 2048; x0, z0, W = SHORE; M = np.zeros((N, N), bool)          # shore distance, 2 m/texel over the circuit
def mark(v): j = ((v[:, [0, 2]]-[x0, z0])/W*N).astype(int); g = ((j >= 0) & (j < N)).all(1); M[j[g, 1], j[g, 0]] = 1
for v in shore_v: mark(v)
for i in inst:
    if i[6] == 0: v = np.load(f'{src}/isle{i[0]}.npz')['v1']; mark(place(v[(v[:, 1] > -3) & (v[:, 1] < 5)], i))
M = binary_fill_holes(binary_closing(M, iterations=3)); D = distance_transform_edt(~M)*W/N
Image.fromarray(np.stack([np.clip(D/64, 0, 1)*255, np.clip(1.15-D/46, 0, 1)*255, M*255.], -1).astype('u1')).save(ROOT+'/assets/shore.webp', lossless=True, quality=100, method=6)
print('meshes', len(meshes), 'MB', off/1e6, 'veg', len(V), 'near(<90m)', int((V[:, 7] < 90).sum()), 'isles', len(inst))
