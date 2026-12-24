"""The sea floor round the circuit: beaches at the feet of the towers where they face the road, sand cays out in the lagoon, reef shelves with coral, and deep channels between.
Writes assets/bed.webp (lossless), 2 m to the texel on the same square as shore.webp: red = height of the floor (signed square root, -16 m .. +4 m), green = coral and seagrass.
usage: build_shoals.py [preview.png]"""
import sys, os, json, numpy as np
from scipy.ndimage import distance_transform_edt, binary_closing, binary_fill_holes, gaussian_filter, label, zoom
from scipy.spatial import cKDTree
from PIL import Image
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'); T = json.load(open(ROOT+'/assets/track.json')); P = np.array(T['pos']).reshape(-1, 3); TAN = np.array(T['tan']).reshape(-1, 3); UP = np.array(T['up']).reshape(-1, 3); L = T['length']; n = len(P)
x0, z0, W = -2048, -1486, 4096; N = 2048; K = W/N; rng = np.random.default_rng(12)
Z, X = np.mgrid[0:N, 0:N].astype('f4'); X = X*K+x0+K/2; Z = Z*K+z0+K/2
def noise(size, seed, oct=1):                                        # smooth noise, features about `size` metres across, roughly -1..1
    o = np.zeros((N, N), 'f4'); a = 1.
    for k in range(oct):
        m = int(np.ceil(W/size*2**k))+3; r = np.random.default_rng(seed*7+k).normal(0, 1, (m, m)); z = zoom(r, N/(m-3)*1., order=3)[:N, :N] if m < 400 else np.array(Image.fromarray(r.astype('f4')).resize((int(N*m/(m-3)),)*2, Image.BICUBIC))[:N, :N]; o += a*z; a *= .5
    return o/o.std()*.5
sm = lambda a, b, x: (lambda t: t*t*(3-2*t))(np.clip((x-a)/(b-a), 0, 1))
sh = np.array(Image.open(ROOT+'/assets/shore.webp').convert('RGB')); rock = binary_closing(sh[..., 2] > 0, iterations=4)
from scipy.ndimage import find_objects                              # the shore map only holds outlines: close each one by itself and fill it
def solid(a):
    l, m = label(a); o = np.zeros_like(a)
    for i, b in enumerate(find_objects(l), 1):
        q = np.pad(l[b] == i, 34); q = binary_fill_holes(binary_closing(q, iterations=30))[34:-34, 34:-34]; o[b] |= q
    return o
rock = solid(rock); D = distance_transform_edt(~rock)*K
flat = np.stack([P[:, 0], P[:, 2]], 1); tree = cKDTree(flat[P[:, 1] < 260]); lab, m = label(rock); at = lambda s: int(s/L*n) % n
wob = noise(60, 1, 2); big = noise(330, 2, 2); fine = noise(14, 3, 2); mid = noise(120, 4)
# ---- beaches
H = np.full((N, N), -40., 'f4'); sand = np.zeros((N, N), 'f4')
for i in range(1, m+1):
    q = lab == i; c = q.sum()
    if c < 180: continue
    cx, cz = X[q].mean(), Z[q].mean(); d, j = tree.query([cx, cz]); r = np.sqrt(c*K*K/np.pi); th = np.arctan2(tree.data[j, 1]-cz, tree.data[j, 0]-cx); A = np.arctan2(Z-cz, X-cx); near = np.hypot(X-cx, Z-cz) < r*2.2+90
    for a0, half, w0 in ((th+rng.uniform(-.5, .5), rng.uniform(.6, .95), rng.uniform(26, 40)), (th+rng.uniform(1.7, 4.5), rng.uniform(.4, .8), rng.uniform(16, 30))):
        e = np.abs((A-a0+np.pi) % (2*np.pi)-np.pi); w = w0*(1+.35*wob)*(1-sm(half*.55, half*1.15, e+.12*mid)); h = np.where(near & (w > 5), 2.9*(1-D/np.maximum(w, 5)), -40); H = np.maximum(H, h)
# ---- cays: s along the road, metres to the right of it, length, width, turn against the road, height
CAYS = [(1180, 170, 150, 42, -.3, 2.6), (1330, -190, 170, 40, .35, 2.4), (1010, 330, 190, 60, .8, 2.8), (2330, 330, 170, 50, .1, .35), (2330, -330, 190, 50, -.2, 2.5),
    (4640, 170, 130, 34, .1, .4), (4830, -170, 190, 50, .15, 2.7), (5170, -190, 160, 40, .5, .5), (5480, -150, 150, 36, .1, 2.4), (6470, 230, 210, 58, .3, 2.8), (6640, -170, 150, 34, .2, .45), (6900, -190, 190, 46, -.15, 2.6),
    (7130, 230, 190, 44, .12, 2.5), (7330, -235, 170, 44, .1, 2.6), (7480, 350, 230, 74, .5, 3.0), (7760, 245, 190, 48, -.12, 2.7), (7830, -250, 210, 56, .3, 2.7), (8000, 430, 170, 50, .9, .4), (8130, -230, 160, 40, .1, 2.4),
    (8560, 400, 240, 72, .2, 3.0), (8850, 235, 190, 48, .1, 2.7), (8950, -170, 170, 38, -.1, .5), (9120, 340, 210, 60, .7, 2.9), (9330, 225, 190, 46, -.2, 2.6), (9560, -200, 190, 48, .2, 2.7), (9720, 210, 180, 48, .4, 2.7), (9850, 420, 200, 64, .1, .45)]
SK = T['sky']                                                          # the stations above were set out before the Skyway was: what lies after it has moved on by its length
for q, (s, u, l, w, yaw, h) in enumerate(CAYS):
    i = at(s if s < SK['a'] else s+SK['b']-SK['a']); t = np.array([TAN[i, 0], TAN[i, 2]]); t /= np.hypot(*t); r = np.array([-t[1], t[0]]); c = flat[i]+r*u; ca, sa = np.cos(yaw), np.sin(yaw); ax = t*ca+r*sa; dx, dz = X-c[0], Z-c[1]; a = dx*ax[0]+dz*ax[1]; b = -dx*ax[1]+dz*ax[0]
    bend = b+(a/l)**2*l*(.35 if q % 2 else -.3)+12*wob; e = np.sqrt((a/(l*.5))**2+(bend/(w*.5*(1+.35*mid)))**2)          # a crescent, swept by the current
    H = np.maximum(H, np.where(e < 3.5, h*(1-e**1.25)-3.2*np.maximum(e-1.3+.35*wob, 0)**2+.25*fine*(e < 1.2), -40))
# ---- shelves: from every shore the floor falls away gently over sand and coral, then drops off the edge of the reef
land = (H > -.3) | rock; DL = distance_transform_edt(~land)*K; cay = H > .2; DC = distance_transform_edt(~cay)*K
span = np.clip(80+90*big+40*mid, 22, 260)*np.where(DC < 200, 1+.55*(1-sm(60, 200, DC)), 1.); q = np.clip((DL+22*wob)/span, 0, 9); shelf = -.5-3.6*np.minimum(q, 1)**.85-.35*noise(30, 9)*np.minimum(q*3, 1)
edge = sm(.92, 1.75, q); deep = -15.+1.2*big; F = shelf*(1-edge)+deep*edge
bar = np.clip(noise(52, 11, 2)-.62, 0, 1)*sm(.30, .8, q)*(1-edge)*3.4; F += bar                                       # bars that nearly break the surface
F = np.maximum(F, np.where(H > -8, H, -40)); F = np.where(H > -3, np.maximum(H, F-.4*(H > F)), F)
# nothing shallow over the undersea run, nor in the harbour
S = np.arange(n)/n*L; dn = cKDTree(flat[(S > 2450) & (S < 3560)]).query(np.stack([X.ravel(), Z.ravel()], 1), distance_upper_bound=300, workers=2)[0].reshape(N, N); k = 1-sm(150, 270, np.where(np.isfinite(dn), dn, 999)); F = F*(1-k)+np.minimum(F, -15)*k
S2 = T['sea2']; dn = cKDTree(flat[(S > S2[0]-60) & (S < S2[1]+20)]).query(np.stack([X.ravel(), Z.ravel()], 1), distance_upper_bound=260, workers=2)[0].reshape(N, N); k = 1-sm(70, 190, np.where(np.isfinite(dn), dn, 999)+34*wob); F = F*(1-k)+np.minimum(F, -15)*k      # and a deep hole where the road falls out of the sky
dq = cKDTree(flat[(S > 20) & (S < 590)]).query(np.stack([X.ravel(), Z.ravel()], 1), distance_upper_bound=260, workers=2)[0].reshape(N, N); k = 1-sm(92, 150, np.where(np.isfinite(dq), dq, 999)+18*wob); F = F*(1-k)+np.minimum(F, -9)*k
F = np.where(rock, np.maximum(gaussian_filter(F, 2), -3), F); F = gaussian_filter(F, .7)
# coral heads and seagrass: patches on the shelf, thicker towards the edge, never on the beach or the bars
cor = sm(.12, .55, noise(20, 21, 2)*.6+noise(64, 22, 2)*.75+.55*sm(.35, .95, q)-.30)*sm(-1.1, -2.2, F)*(1-.75*sm(-7, -13, F))*(1-np.minimum(bar*2, 1)); F += cor*.7*np.clip(fine+.4, 0, 1)*sm(-1.6, -3, F)
# plunge pools: x, z of the foot of each waterfall and the way it faces (src/gfx/falls.js), with a stream out to the sea
for px, pz, az in ((637.3, -211.3, 4.45), (77.5, 2122.1, .26), (470.7, 164.7, 4.71)):
    dx, dz = X-px, Z-pz; a = dx*np.cos(az)+dz*np.sin(az); b = -dx*np.sin(az)+dz*np.cos(az)+7*np.sin(a*.055)*sm(6, 40, a); w = 5.5+np.clip(a, 0, 120)*.05+1.5*fine; pool = -4.2+3.9*(np.hypot(a-5, b*.85)/(14+2.5*mid+1.5*fine))**2; ch = np.where((a > 0) & (a < 130), -1.5-.012*a+1.6*(np.abs(b)/w)**2, 40); F = np.where((np.abs(a) < 160) & (np.abs(b) < 60), np.minimum(F, np.minimum(pool, ch)), F)
F = np.clip(F, -16, 4); enc = np.where(F < 0, .75*(1-np.sqrt(np.maximum(-F, 0)/16)), .75+.25*np.sqrt(np.maximum(F, 0)/4))
Image.fromarray((np.stack([enc, np.round(cor*24)/24, enc*0], -1)*255).round().astype('u1')).save(ROOT+'/assets/bed.webp', lossless=True, quality=100, method=6)
print('sand above water', round(((F > .05) & ~rock).sum()*K*K), 'm2; under 5 m', round(((F > -5) & ~rock).sum()*K*K/1e6, 2), 'km2;', os.path.getsize(ROOT+'/assets/bed.webp')//1024, 'KB')
if len(sys.argv) > 1:
    d = np.maximum(-F, 0)[..., None]; al = np.array([.80, .74, .60])*(1-cor[..., None])+np.array([.10, .13, .07])*cor[..., None]; tr = np.exp(-d*np.array([.62, .13, .11])); c = al*tr+np.array([.01, .10, .17])*(1-tr); c = np.where((F > 0)[..., None], np.array([.93, .87, .74]), c); c = np.where(rock[..., None], np.array([.25, .32, .2]), c); o = Image.fromarray((np.clip(c, 0, 1)**.6*255).astype('u1'))
    from PIL import ImageDraw; g = ImageDraw.Draw(o); g.line([((p[0]-x0)/K, (p[1]-z0)/K) for p in flat], fill=(255, 90, 60), width=6); o.crop((300, 60, 1750, 2000)).resize((1088, 1455)).save(sys.argv[1])
