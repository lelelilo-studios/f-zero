"""Packs the pilots into build/pilots.mesh.json + pilots.json (node tools/split.mjs then cuts them for the game). usage: pack_pilots.py <dir with *.mesh.npz>
vertex colour: material, wind or rosiness (the body), ambient occlusion, 1 on what the hands hold. Normals and places in game axes: x right, y up, z back."""
import sys, os, json, numpy as np, fast_simplification as fs
from scipy.spatial import cKDTree
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE); import meshpack, types
m = types.ModuleType('mathutils'); m.Vector = None; b = types.ModuleType('mathutils.bvhtree'); b.BVHTree = None; sys.modules['mathutils'] = m; sys.modules['mathutils.bvhtree'] = b; import pilot_kit as pk
ROOT = os.path.join(HERE, '..'); src = sys.argv[1]; blob = []; off = 0; out = {'mats': list(pk.M), 'cloth': pk.F, 'pilots': {}}; T = (20000, 5000, 800); W = {pk.M[k]: w for k, w in dict(metal=3.2, glass=3., plastic=2.4, plastic2=2.4, hat=2.2, leather=1.6, lamp=2.5, scarf=1.5, body=.62, suit=.7, mitt=.8).items()}; FINE = {pk.M[k] for k in ('eye', 'white', 'smile', 'openm', 'opent', 'wobble', 'squint', 'mouth', 'thread')}
def lod(v, n, f, m, c, target, keepfine):
    V, N, F, C = [], [], [], []; base = 0; cnt = {q: (m == q).sum() for q in np.unique(m)}; fine = sum(c0 for q, c0 in cnt.items() if q in FINE); keep = lambda q: q in FINE and (keepfine or q == pk.M['thread'] and target > 1000); share = {q: (c0 if keep(q) else min(c0, c0*(1.25 if q in FINE else W.get(q, 1.)*(.55 if target > 9000 else 1)))) for q, c0 in cnt.items()}; tot = sum(s for q, s in share.items() if not keep(q)); room = target-sum(s for q, s in share.items() if keep(q))
    for q in np.unique(m):
        g = f[m == q]; ids, r = np.unique(g.ravel(), return_inverse=True); vv = v[ids]; u, w = np.unique(np.round(vv, 4), axis=0, return_inverse=True); w = w.ravel(); ff = w[r.reshape(-1, 3)]; ff = ff[(ff[:, 0] != ff[:, 1]) & (ff[:, 1] != ff[:, 2]) & (ff[:, 0] != ff[:, 2])]
        want = len(ff) if keep(q) else min(len(ff), room*share[q]/tot)
        sv, sf = fs.simplify(u.astype('f4'), ff.astype('i4'), target_reduction=float(np.clip(1-want/len(ff), 0, .995)), agg=4) if len(ff) > 40 and want < len(ff)*.98 else (u, ff)
        if not len(sf): continue
        fn = np.cross(sv[sf[:, 1]]-sv[sf[:, 0]], sv[sf[:, 2]]-sv[sf[:, 0]]); fn /= np.linalg.norm(fn, axis=1, keepdims=True)+1e-12; tr = cKDTree(np.concatenate([v[ids], n[ids]*.05], 1)); _, i = tr.query(np.concatenate([sv[sf].reshape(-1, 3), np.repeat(fn, 3, 0)*.05], 1)); i = ids[i]; pair, x = np.unique(np.stack([sf.ravel(), i], 1), axis=0, return_inverse=True)
        cc = c[pair[:, 1]].copy(); cc[:, 0] = q/255.; V.append(sv[pair[:, 0]]); N.append(n[pair[:, 1]]); C.append(cc); F.append(x.ravel().reshape(-1, 3)+base); base += len(pair)
    return [np.concatenate(q) for q in (V, N, F, C)]
for name, sp in pk.P.items():
    d = np.load(f'{src}/{name}.mesh.npz'); v, n, f, mm = d['v'].astype(float), d['n'].astype(float), d['f'], d['m']; keep = mm != 99; ax = np.where(np.isin(np.arange(len(v)), np.unique(f[mm == pk.M['body']])), d['aux'], d['wind']); rim = np.where(np.isin(np.arange(len(v)), np.unique(f[mm == pk.M['body']])), 0, d['aux']); sw = lambda a: np.stack([a[:, 0], a[:, 2], a[:, 1]], 1)*[-1, 1, 1]      # seen from behind: the pilot looks along -z
    v, n = sw(v), sw(n); c = np.stack([np.zeros(len(v)), np.clip(ax, 0, 1), np.clip(d['ao'], 0, 1), rim], 1); L = []
    for i, t in enumerate(T):
        V, N, F, C = lod(v, n, f[d['lod'] >> i & 1 > 0], mm[d['lod'] >> i & 1 > 0], c, t, i == 0); M, z = meshpack.encode(V.astype('f4'), N, F, C, fine=False); M.update(off=off, len=len(z)); z += b'\0'*(-len(z) % 4); blob.append(z); off += len(z); L.append(M); print(name, 'tris', len(F), 'verts', len(V), 'kB', len(z)//1000)
    j = lambda a: [round(float(q), 4) for q in a]; e = d['eyes']; look = {k: sp[k] for k in ('body', 'suit', 'scarf', 'trim', 'hat', 'hat2', 'thread', 'mitt', 'leather', 'metal', 'belt', 'plastic', 'plastic2', 'plaid', 'panels', 'lens', 'glow', 'lids') if sp.get(k)}; look['shade'] = 'eyeshade' in sp['gear']; look['clear'] = bool({'eyeshade', 'safety'} & set(sp['gear']))
    out['pilots'][name] = dict(lods=L, eyes=[j([-q[0], q[2], q[1]]) for q in e], mouth=j([-d['mouth'][0], d['mouth'][2], d['mouth'][1]]), look=look)
json.dump(out, open(ROOT+'/build/pilots.json', 'w'), separators=(',', ':')); meshpack.save(ROOT+'/build/pilots.mesh.json', b''.join(blob)); print('total', off/1e6, 'MB')
