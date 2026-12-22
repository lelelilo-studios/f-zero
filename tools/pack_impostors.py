"""EXR passes from bl_impostor.py -> assets/tex/veg_c.webp (albedo+coverage), veg_n.webp (view normal xy + AO), assets/veg.json"""
import sys, os, json, math, numpy as np, OpenEXR
from PIL import Image
from scipy.ndimage import distance_transform_edt
src = sys.argv[1]; OUT = os.path.join(os.path.dirname(__file__), '..', 'assets'); C = 256; A = np.zeros((C*8, C*16, 4), 'f4'); B = np.zeros((C*8, C*16, 3), 'f4'); B[..., 2] = 1; meta = []
for t in range(8):
    S, H, rad = map(float, open(f'{src}/t{t}.txt').read().split()); meta.append([S, H])
    for e, el in enumerate((4, 34)):
        for a in range(8):
            g = {}
            for p in OpenEXR.File(f'{src}/t{t}_{e}{a}.exr').parts: g.update({k.replace('ViewLayer.', ''): v.pixels for k, v in p.channels.items()})   # one part per pass
            P = lambda n, comps: g[n] if n in g else np.stack([g[f'{n}.{c}'] for c in comps], -1)
            col, nor = P('Diffuse Color', 'RGB')[..., :3], P('Normal', 'XYZ')[..., :3]; ao = P('Ambient Occlusion', 'RGB')[..., 0]; comb = P('Combined', 'RGBA'); al = comb[..., 3]
            m = al > .02; az = a*math.pi/4; E = math.radians(el); F = np.array([math.cos(az)*math.cos(E), math.sin(az)*math.cos(E), math.sin(E)]); R = np.array([-math.sin(az), math.cos(az), 0]); U = np.cross(F, R)
            with np.errstate(all='ignore'): c = np.where(m[..., None], col/np.maximum(al, .02)[..., None], 0); n = nor/np.maximum(np.linalg.norm(nor, axis=-1, keepdims=True), 1e-4); o = np.where(m, ao/np.maximum(al, .02), 1)
            i = distance_transform_edt(~(al > .35), return_distances=False, return_indices=True) if (al > .35).any() else np.indices(al.shape); c = c[i[0], i[1]]; n = n[i[0], i[1]]; o = o[i[0], i[1]]   # bleed colour outward so edges never fringe
            ys, xs = slice(t*C, t*C+C), slice((e*8+a)*C, (e*8+a+1)*C); A[ys, xs, :3] = np.clip(c, 0, 1); A[ys, xs, 3] = np.clip(al, 0, 1); B[ys, xs] = np.stack([n@R, n@U, np.clip(o, 0, 1)], -1)
srgb = lambda x: np.where(x < .0031308, x*12.92, 1.055*np.power(np.maximum(x, 1e-8), 1/2.4)-.055)
im = np.concatenate([srgb(A[..., :3]), A[..., 3:]], -1); Image.fromarray((np.clip(im, 0, 1)*255+.5).astype('u1'), 'RGBA').save(OUT+'/tex/veg_c.webp', quality=90, method=4, exact=True)
B[..., :2] = B[..., :2]*.5+.5; Image.fromarray((np.clip(B, 0, 1)*255+.5).astype('u1')).save(OUT+'/tex/veg_n.webp', quality=88, method=4)
json.dump(meta, open(OUT+'/veg.json', 'w')); print([os.path.getsize(OUT+'/tex/'+f) for f in ('veg_c.webp', 'veg_n.webp')], 'mean albedo', [A[t*C:(t+1)*C][A[t*C:(t+1)*C, :, 3] > .5][:, :3].mean(0).round(3).tolist() for t in range(8)])
