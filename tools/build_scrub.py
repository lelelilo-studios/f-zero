"""Cliff scrub, grown from the small-leaved tree crowns already in the impostor atlas (run after pack_impostors.py; safe to repeat).
 1. rows 4, 5, 7 of the atlas become mounds and hanging clumps made of many overlapping crowns, the same 3D arrangement seen from all 16 directions
 2. scrub_d / scrub_n become a tileable 16 m canopy: hundreds of crowns stacked by height, with their own normals and dark gaps"""
import os, json, math, numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter, affine_transform
T = os.path.join(os.path.dirname(__file__), '..', 'assets'); C = 256
lin = lambda x: np.where(x < .04045, x/12.92, ((x+.055)/1.055)**2.4); srgb = lambda x: np.where(x < .0031308, x*12.92, 1.055*np.power(np.maximum(x, 1e-8), 1/2.4)-.055)
c8 = np.asarray(Image.open(T+'/tex/veg_c.webp').convert('RGBA')).astype('f4')/255; n8 = np.asarray(Image.open(T+'/tex/veg_n.webp').convert('RGB')).astype('f4')/255
ALB = lin(c8[..., :3]).astype('f4'); AL = c8[..., 3].copy(); NO = n8[..., :2]*2-1; AO = n8[..., 2].copy(); meta = json.load(open(T+'/veg.json'))
rng = np.random.default_rng(11)
nz = gaussian_filter(rng.normal(size=(C, C)), 5, mode='wrap'); nz /= nz.std()
def crown(row, a, e):
    """one crown without its trunk: albedo, alpha, normal xy, ao and a bulge normal, cropped to its box"""
    ys, xs = slice(row*C, row*C+C), slice((e*8+a)*C, (e*8+a+1)*C); al = AL[ys, xs].copy(); alb = ALB[ys, xs].copy(); wy = np.nonzero(al.sum(1) > 2)[0]; y0, y1 = wy[0], wy[-1]
    leaf = al*(alb[..., 1] > alb[..., 0]*.80); prof = gaussian_filter(leaf.sum(1), 4); cut = y0+(y1-y0)*(.66 if row != 3 else .72); yy, xx = np.mgrid[:C, :C]
    al *= np.clip((cut-yy)/9+nz*.9+.5, 0, 1); br = alb[..., 0] > alb[..., 1]*1.08; alb[br] *= .45   # twigs sink into shade
    my = np.nonzero(al.sum(1) > 3)[0]; mx = np.nonzero(al.sum(0) > 3)[0]; b = (slice(my[0], my[-1]+1), slice(mx[0], mx[-1]+1)); h, w = my[-1]-my[0]+1, mx[-1]-mx[0]+1
    v, u = np.mgrid[:h, :w]; bu = np.stack([(u/w-.5)*2, -(v/h-.5)*2], -1); return alb[b], al[b], NO[ys, xs][b], AO[ys, xs][b], bu*.85
CR = {(r, a, e): crown(r, a, e) for r in (0, 1, 2, 3) for a in range(8) for e in (0, 1)}
def warp(im, size, scale, th, out):
    """rotate and scale a sprite about its middle into an out x out tile"""
    c, s = math.cos(th)/scale, math.sin(th)/scale; M = np.array([[c, -s], [s, c]]); o = np.array(im.shape[:2])/2-M@np.array([out/2, out/2])
    f = lambda q: affine_transform(gaussian_filter(q, max(0, .42/scale-.35)) if scale < 1 else q, M, o, (out, out), order=1, cval=0); return f(im) if im.ndim == 2 else np.stack([f(im[..., i]) for i in range(im.shape[2])], -1)
def put(D, spr, x, y, wpx, th, wrap, lift, shade, tint):
    alb, al, no, ao, bu = spr; sc = wpx/al.shape[1]; n = int(max(al.shape)*sc*1.42)+4; pa = al[..., None]
    a = np.clip(warp(al, 0, sc, th, n), 0, 1); q = [warp(k*(pa if k.ndim == 3 else al), 0, sc, th, n)/np.maximum(a[..., None] if k.ndim == 3 else a, .03) for k in (alb, no, ao, bu)]
    ct, st = math.cos(th), math.sin(th); R = np.array([[ct, st], [-st, ct]]); q[1] = q[1]@R.T; q[3] = q[3]@R.T
    a = np.clip((a-.30)/.45, 0, 1); yy = np.arange(n)+int(round(y-n/2)); xx = np.arange(n)+int(round(x-n/2)); H, W = D['a'].shape
    if wrap: yy %= H; xx %= W; k = slice(None), slice(None)
    else: ky, kx = (yy >= 0) & (yy < H), (xx >= 0) & (xx < W); k = np.ix_(ky, kx); yy = yy[ky]; xx = xx[kx]
    if not len(yy) or not len(xx): return
    I = np.ix_(yy, xx); sh = np.roll(gaussian_filter(a, wpx*.055), int(wpx*.05), 0)[k]; D['o'][I] *= 1-.62*np.clip(sh*1.25, 0, 1)*lift; a = a[k]; A = a[..., None]
    n2 = q[1]*.62+q[3]*.62; D['c'][I] = D['c'][I]*(1-A)+q[0][k]*tint*A; D['n'][I] = D['n'][I]*(1-A)+n2[k]*A; D['o'][I] = D['o'][I]*(1-a)+np.clip(q[2][k]*1.05, .2, 1)*shade*a; D['a'][I] = np.maximum(D['a'][I], a)
new = lambda h, w: dict(c=np.zeros((h, w, 3), 'f4'), n=np.zeros((h, w, 2), 'f4'), o=np.ones((h, w), 'f4'), a=np.zeros((h, w), 'f4'))
# ---- mounds. (row, cell metres, plant height, half width, blobs, crown width range, mix of source rows)
def mound(row, S, H, rx, n, lo, hi, src, hang=False):
    P = []
    for i in range(n):
        for _ in range(60):
            p = rng.uniform(-1, 1, 3); r = np.linalg.norm(p); 
            if .45 < r < 1: break
        z = (p[2]*.5+.5) if hang else max(0, p[2])**.8; k = 1 if not hang else .62+.38*math.sin(min(1, z*1.15)*math.pi*.62)
        w = rng.uniform(lo, hi); P.append((p[0]*(rx*k-w*.42), p[1]*(rx*k-w*.42), w*.30+z*(H-w*.62), w, rng.integers(8), rng.choice(src), rng.uniform(-.5, .5), rng.uniform(.78, 1.22), z))
    for e, el in enumerate((4, 34)):
        for a in range(8):
            az = a*math.pi/4; E = math.radians(el); F = np.array([math.cos(az)*math.cos(E), math.sin(az)*math.cos(E), math.sin(E)]); R = np.array([-math.sin(az), math.cos(az), 0]); U = np.cross(F, R); D = new(C, C); px = C/S; m = np.array([0, 0, H/2])
            for q in sorted(P, key=lambda q: np.dot(q[:3], F)):
                d = np.array(q[:3])-m; dep = np.dot(d, F)/rx; put(D, CR[(q[5], (a+q[4]) % 8, e)], C/2+np.dot(d, R)*px, C/2-np.dot(d, U)*px, q[3]*px, q[6], False, .8, np.clip(.62+.25*dep+.22*q[8], .35, 1), q[7]*np.array([1, 1, 1]))
            ys, xs = slice(row*C, row*C+C), slice((e*8+a)*C, (e*8+a+1)*C); al = D['a']; from scipy.ndimage import distance_transform_edt as edt; i = edt(~(al > .35), return_distances=False, return_indices=True)
            ALB[ys, xs] = D['c'][i[0], i[1]]; NO[ys, xs] = np.clip(D['n'][i[0], i[1]], -1, 1); AO[ys, xs] = D['o'][i[0], i[1]]; AL[ys, xs] = al
    meta[row] = [S, H]
mound(4, 6.4, 3.0, 2.7, 30, 1.5, 2.5, (3, 3, 0, 1)); mound(5, 4.6, 3.0, 1.75, 24, 1.1, 1.9, (3, 3, 3, 0)); mound(7, 4.4, 3.8, 1.35, 26, .95, 1.6, (0, 1, 3), True)
# ---- wall canopy
N, MET = 1024, 16.; px = N/MET; D = new(N, N); K = 700; hs = np.sort(rng.uniform(0, 1, K))
for h in hs:
    w = rng.uniform(1.3, 2.9)*(1.15-.35*h); r = rng.choice((3, 3, 3, 0, 1, 2)); put(D, CR[(int(r), int(rng.integers(8)), int(rng.integers(2)))], rng.uniform(0, N), rng.uniform(0, N), w*px, rng.uniform(-.8, .8), True, .85, .52+.48*h, rng.uniform(.70, 1.30)*np.array([rng.uniform(.86, 1.02), 1, 1])*(np.array([.80, .66, .46]) if r == 2 else 1))
col = D['c']*(np.clip(D['o'], .06, 1)**1.15)[..., None]; col *= .088/col.mean(); n = D['n']; z = np.sqrt(np.clip(1-(n**2).sum(-1), .12, 1)); nn = np.concatenate([n, z[..., None]], -1); nn /= np.linalg.norm(nn, axis=-1, keepdims=True)
print('canopy mean', col.reshape(-1, 3).mean(0).round(3), 'std', col.mean(-1).std().round(3), 'cover', (D['a'] > .5).mean().round(3))
u8 = lambda x: (np.clip(x, 0, 1)*255+.5).astype('u1'); Image.fromarray(u8(srgb(col))).save(T+'/tex/scrub_d.jpg', quality=88); Image.fromarray(u8(nn*.5+.5)).save(T+'/tex/scrub_n.jpg', quality=90)
Image.fromarray(u8(np.concatenate([srgb(ALB), AL[..., None]], -1)), 'RGBA').save(T+'/tex/veg_c.webp', quality=90, method=4, exact=True); Image.fromarray(u8(np.concatenate([NO*.5+.5, AO[..., None]], -1))).save(T+'/tex/veg_n.webp', quality=88, method=4); json.dump(meta, open(T+'/veg.json', 'w'))
print([os.path.getsize(T+'/tex/'+f) for f in ('veg_c.webp', 'veg_n.webp', 'scrub_d.jpg', 'scrub_n.jpg')])
