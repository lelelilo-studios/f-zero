"""Packs the Blender craft into build/ships.mesh.json + ships.json (node tools/split.mjs then cuts them for the game) with three detail levels. usage: pack_ships.py <dir with npz>
vertex colour: material index, part, ambient occlusion, edge convexity"""
import sys, os, json, numpy as np, fast_simplification as fs
from scipy.spatial import cKDTree
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import meshpack
ROOT = os.path.join(os.path.dirname(__file__), '..'); src = sys.argv[1]; blob = []; off = 0; out = {}
def convex(v, n, f):
    u, w = np.unique(np.round(v, 4), axis=0, return_inverse=True); w = w.ravel(); a = np.zeros(len(u)); c = np.zeros(len(u)); N = np.zeros((len(u), 3)); np.add.at(N, w, n); N /= np.linalg.norm(N, axis=1, keepdims=True)+1e-9
    for i, j in ((0, 1), (1, 2), (2, 0)):
        p, q = w[f[:, i]], w[f[:, j]]; d = u[q]-u[p]; l = np.linalg.norm(d, axis=1)+1e-9; np.add.at(a, p, -(d*N[p]).sum(1)/l); np.add.at(c, p, 1); np.add.at(a, q, (d*N[q]).sum(1)/l); np.add.at(c, q, 1)
    return np.clip(a/np.maximum(c, 1)*1.6, 0, 1)[w]
def lod(v, n, f, m, p, ao, cv, target):
    V, N, F, C = [], [], [], []; base = 0; k0 = target/len(f); fm = m[f[:, 0]]*4+p[f[:, 0]]
    for key in np.unique(fm):
        g = f[fm == key]; ids, r = np.unique(g.ravel(), return_inverse=True); vv = v[ids]; u, w = np.unique(np.round(vv, 4), axis=0, return_inverse=True); w = w.ravel(); ff = w[r.reshape(-1, 3)]; ff = ff[(ff[:, 0] != ff[:, 1]) & (ff[:, 1] != ff[:, 2]) & (ff[:, 0] != ff[:, 2])]; keep = min(1, k0*(1.6 if key//4 in (0, 3) else .8))
        sv, sf = fs.simplify(u.astype('f4'), ff.astype('i4'), target_reduction=1-keep, agg=3) if len(ff) > 60 and keep < .98 else (u, ff)
        if not len(sf): continue
        fn = np.cross(sv[sf[:, 1]]-sv[sf[:, 0]], sv[sf[:, 2]]-sv[sf[:, 0]]); fn /= np.linalg.norm(fn, axis=1, keepdims=True)+1e-12; T = cKDTree(np.concatenate([v[ids], n[ids]*.12], 1)); _, i = T.query(np.concatenate([sv[sf].reshape(-1, 3), np.repeat(fn, 3, 0)*.12], 1)); i = ids[i]
        pair, x = np.unique(np.stack([sf.ravel(), i], 1), axis=0, return_inverse=True); V.append(sv[pair[:, 0]]); N.append(n[pair[:, 1]]); C.append(np.stack([m[pair[:, 1]]/255., p[pair[:, 1]]/255., ao[pair[:, 1]], cv[pair[:, 1]]], 1)); F.append(x.ravel().reshape(-1, 3)+base); base += len(pair)
    return [np.concatenate(q) for q in (V, N, F, C)]
for s in ('kestrel', 'mantis', 'ironwood', 'sable'):
    d = np.load(f'{src}/{s}.npz'); v, n, f, m, p, ao = [d[k] for k in ('v', 'n', 'f', 'm', 'p', 'ao')]; cv = convex(v, n, f); L = []
    for t in (None, 9000, 1800):
        if t is None: V, N, F, C = v, n, f, np.stack([m/255., p/255., ao, cv], 1)
        else: V, N, F, C = lod(v, n, f, m, p, ao, cv, t)
        M, z = meshpack.encode(V.astype('f4'), N, F, C, fine=True); M.update(off=off, len=len(z)); z += b'\0'*(-len(z) % 4); blob.append(z); off += len(z); L.append(M); print(s, 'tris', len(F), 'kB', len(z)//1000)
    fl = p > 0; hz = v[fl]; i = hz[:, 2].min(); out[s] = dict(ws=[[[round(float(q[0]), 3), round(float(q[2]), 3), round(float(-q[1]), 3)] for q in r] for r in d['ws']], lods=L, hinge=[round(float(hz[hz[:, 2] < i+.05][:, 1].mean()), 3), round(float(i+.02), 3)])
json.dump(out, open(ROOT+'/build/ships.json', 'w'), separators=(',', ':')); meshpack.save(ROOT+'/build/ships.mesh.json', b''.join(blob)); print('total', off/1e6, 'MB')
