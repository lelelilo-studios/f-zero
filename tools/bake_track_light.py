"""blender -b --factory-startup -P tools/bake_track_light.py -- <cliff npz dir>
Sun and sky visibility along the circuit (one station every 9 m), raycast against towers and the deck itself -> assets/light.json"""
import sys, os, json, math, numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree
src = sys.argv[sys.argv.index('--')+1]; ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
T = json.load(open(ROOT+'/assets/track.json')); sky = json.load(open(ROOT+'/assets/sky.json')); C = json.load(open(ROOT+'/assets/cliffs.json')); P, U, Tn = [np.array(T[k]).reshape(-1, 3) for k in ('pos', 'up', 'tan')]; HW = np.array(T['hw']); R = np.cross(Tn, U); n = T['n']; L = sky['sunDir']
V, F, b = [], [], 0
for nm in open(src+'/names').read().split():
    f = f'{src}/{nm}.npz'
    if not os.path.exists(f) or nm.startswith('isle'): continue
    d = np.load(f); V.append(d['v1']); F.append(d['f1']+b); b += len(d['v1'])
for i in C['inst']:
    if i[6] > 1: continue
    d = np.load(f'{src}/isle{i[0]}.npz'); q = d['v1']; c, s = math.cos(i[5]), math.sin(i[5]); V.append(np.stack([(q[:, 0]*c+q[:, 2]*s)*i[3]+i[1], q[:, 1]*i[4], (-q[:, 0]*s+q[:, 2]*c)*i[3]+i[2]], 1)); F.append(d['f1']+b); b += len(q)
k = np.arange(0, n, 4); s = k*T['length']/n; ok = ~((s > T['gap'][0]) & (s < T['gap'][1])); HW = np.minimum(HW, 17.); A = P[k]-R[k]*HW[k, None]; B = P[k]+R[k]*HW[k, None]; m = len(k); V.append(np.concatenate([A, B])); f = [(i, i+1, m+i+1) for i in range(m-1) if ok[i] and ok[i+1]]+[(i, m+i+1, m+i) for i in range(m-1) if ok[i] and ok[i+1]]; F.append(np.array(f)+b)
tree = BVHTree.FromPolygons(np.concatenate(V).tolist(), np.concatenate(F).tolist()); rng = np.random.default_rng(3); H = rng.normal(size=(56, 3)); H /= np.linalg.norm(H, axis=1, keepdims=True); N = round(T["length"]/9); sun, skyv = [], []
for j in range(N):
    i = int(j/N*n); u = U[i]; hs = 0; w = 0; hk = 0
    for lat in (-.6, 0, .6):
        o = Vector(P[i]+u*2.2+R[i]*HW[i]*lat)
        for e in (-.01, .01): hs += tree.ray_cast(o, Vector((L[0], L[1]+e, L[2])), 6000)[0] is None
    o = Vector(P[i]+u*2.2)
    for h in H:
        c = float(h@u); d = h if c > 0 else h-2*c*u; c = abs(c); w += c; q = tree.ray_cast(o, Vector(d), 700); hk += c*(1 if q[0] is None else min(1, q[3]/700)**.5*.6)
    sun.append(round(hs/6, 2)); skyv.append(round(hk/w, 3))
json.dump(dict(sun=sun, sky=skyv), open(ROOT+'/assets/light.json', 'w'), separators=(',', ':')); print('LIGHT sun', np.mean(sun), 'sky', np.min(skyv), np.mean(skyv))
