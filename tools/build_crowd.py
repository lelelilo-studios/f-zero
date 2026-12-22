"""Sculpts spectators as distance fields and renders them to an impostor atlas (no outside assets).
usage: build_crowd.py <outdir> render <k> <n>   renders every n-th cell starting at k
       build_crowd.py <outdir> pack              writes assets/tex/crowd_n.webp (normal xy, occlusion, cover) and crowd_m.webp (shirt, skin, legs, cover)
Columns: 12 poses x 2 builds. Rows: 5 headings from facing the viewer to facing away."""
import sys, os, numpy as np
from PIL import Image
out, mode = sys.argv[1:3]; W, H, SS = 96, 160, 3; HX, Y0, Y1 = .66, -.03, 2.17                        # cell covers x +-0.66 m, y -0.03..2.17 m
rng = np.random.default_rng(3); G = rng.normal(0, 1, (24, 24, 24))
def noise(p, s):
    q = p*s+100; i = np.floor(q).astype(int); f = q-i; f = f*f*(3-2*f); r = 0
    for a in (0, 1):
        for b in (0, 1):
            for c in (0, 1): r = r+G[(i[:, 0]+a) % 24, (i[:, 1]+b) % 24, (i[:, 2]+c) % 24]*(f[:, 0] if a else 1-f[:, 0])*(f[:, 1] if b else 1-f[:, 1])*(f[:, 2] if c else 1-f[:, 2])
    return r
def cap(p, a, b, ra, rb, sq=(1, 1, 1)):
    a, b, sq = np.array(a), np.array(b), np.array(sq); q, d = (p-a)*sq, (b-a)*sq; t = np.clip(q@d/max(d@d, 1e-9), 0, 1); return np.linalg.norm(q-t[:, None]*d, axis=1)-(ra+(rb-ra)*t)
def ell(p, c, r): r = np.array(r); q = (p-np.array(c))/r; k = np.linalg.norm(q, axis=1); return k*(k-1)/np.maximum(np.linalg.norm(q/r, axis=1), 1e-6)
def smin(a, b, k): h = np.clip(.5+.5*(b-a)/k, 0, 1); return b*(1-h)+a*h-k*h*(1-h)
# pose: left and right (elbow, wrist) relative to the shoulder, lean, seated, head turn
D = lambda *a: np.array(a, float)
POSES = [
    dict(L=(D(.05, -.29, -.02), D(.04, -.54, .05)), R=(D(-.06, -.29, .0), D(-.02, -.53, .08))),
    dict(L=(D(.03, -.27, .05), D(-.22, -.22, .19)), R=(D(-.03, -.27, .05), D(.20, -.25, .21))),
    dict(L=(D(.09, -.22, .12), D(.0, -.06, .34)), R=(D(-.09, -.22, .12), D(.02, -.06, .34))),
    dict(L=(D(.06, -.23, .12), D(-.15, -.07, .33)), R=(D(-.06, -.23, .12), D(.15, -.07, .33))),
    dict(L=(D(.24, -.05, .08), D(.30, .20, .10)), R=(D(-.24, -.03, .08), D(-.29, .22, .08))),
    dict(L=(D(.22, .12, .05), D(.27, .38, .06)), R=(D(-.21, .14, .05), D(-.24, .40, .04))),
    dict(L=(D(.15, .22, .03), D(.21, .48, .02)), R=(D(-.14, .23, .03), D(-.17, .50, .02))),
    dict(L=(D(.18, .19, .03), D(.13, .45, .05)), R=(D(-.05, -.29, .02), D(-.03, -.52, .10))),
    dict(L=(D(.05, -.28, .0), D(.02, -.52, .09)), R=(D(-.20, .16, .04), D(-.31, .40, .04))),
    dict(L=(D(.10, -.16, .20), D(-.09, .10, .32)), R=(D(-.10, -.16, .20), D(.09, .10, .32))),
    dict(L=(D(.05, -.26, .10), D(-.05, -.36, .33)), R=(D(-.05, -.26, .10), D(.06, -.36, .33)), sit=1),
    dict(L=(D(.06, -.22, .17), D(-.10, -.20, .38)), R=(D(-.06, -.22, .17), D(.10, -.20, .38)), sit=1, lean=.16)]
for i in (0, 2, 4, 7, 9): POSES[i]['skirt'] = 1
def person(p, P, f):
    """signed distances to shirt, skin, legs, hair for points p; f = 1 for the second build"""
    sit, ln = P.get('sit', 0), P.get('lean', .02); hy = .93-.0*f; sw = .185-.022*f; T = lambda y: np.array([0, y, ln*(y-hy)/.5])
    sh = [np.array([s*sw, 1.41, 0])+T(1.41)*[0, 0, 1] for s in (1, -1)]; w = .008*noise(p, 9)+.005*noise(p, 21); sq = (1, 1, 1.45)
    shirt = smin(cap(p, T(1.02), T(1.36), .150-.012*f, .168-.016*f, sq), cap(p, sh[0]-[.02, .012, 0], sh[1]+[.02, -.012, 0], .056, .056), .09); shirt = smin(shirt, cap(p, T(.86), T(1.04), .172-.004*f, .150-.010*f, (1, 1, 1.35)), .06); shirt = np.maximum(shirt, (.93 if P.get('skirt') and f else .865)+.05*sit-p[:, 1])
    if f: shirt = smin(shirt, np.minimum(ell(p, T(1.27)+[.075, 0, .085], (.07, .07, .06)), ell(p, T(1.27)+[-.075, 0, .085], (.07, .07, .06))), .05)
    skin = cap(p, T(1.42), T(1.56), .052-.005*f, .048-.004*f); hc = T(1.64)+[0, 0, .015]; head = smin(ell(p, hc+[0, .01, -.005], (.077, .100, .094)), ell(p, hc+[0, -.055, .02], (.055, .062, .066)), .04); head = np.minimum(head, ell(p, hc+[0, -.012, .098], (.013, .022, .018))); head = np.minimum(head, np.minimum(ell(p, hc+[.077, -.01, -.005], (.012, .028, .018)), ell(p, hc+[-.077, -.01, -.005], (.012, .028, .018)))); skin = smin(skin, head, .025)
    for k, s in enumerate('LR'):
        e, h = sh[k]+P[s][0], sh[k]+P[s][1]; m = sh[k]+P[s][0]*.62; d = (h-e)/np.linalg.norm(h-e)
        shirt = smin(shirt, cap(p, sh[k]-[0, .01, 0], m, .053, .055-.004*f), .05); skin = np.minimum(skin, cap(p, m, e, .043-.005*f, .039-.004*f)); skin = smin(skin, cap(p, e, h, .039-.004*f, .027), .015); skin = smin(skin, cap(p, h, h+d*.075, .031, .024, (1, 1, 1)), .02)
    legs = 9*np.ones(len(p)); shoe = legs.copy()
    for s in (1, -1):
        a = np.array([s*.085, .90, 0]); kn = np.array([s*.105, .50, .02]) if not sit else np.array([s*.12, .92, .44]); an = np.array([s*.11, .09, -.02]) if not sit else np.array([s*.12, .50, .46])
        legs = smin(legs, cap(p, a, kn, .088, .060), .03); legs = smin(legs, cap(p, kn, an, .060, .047), .02); skin = np.minimum(skin, cap(p, an-[0, .01, 0], an-[0, .05, 0], .035, .035)); shoe = np.minimum(shoe, ell(p, an+[0, -.05, .06], (.048, .044, .125)))
    if f and P.get('skirt'): sk = np.maximum(cap(p, T(.98), np.array([0, .52, 0]), .140, .215, (1, 1, 1.2)), .56-p[:, 1]); legs2 = np.minimum(sk, 9); skin = np.minimum(skin, legs+.022); legs = legs2                   # a skirt instead of trousers
    legs = np.minimum(legs, shoe)
    hair = ell(p, hc+[0, .030, -.018], (.088, .098, .100)); cut = np.maximum(-(p[:, 2]-hc[2]-.045-(p[:, 1]-hc[1])*.55), 0)*0+(p[:, 2]-hc[2]-.028-(p[:, 1]-hc[1]-.02)*.75); hair = np.maximum(hair, cut)
    if f: hair = smin(hair, np.maximum(cap(p, hc+[0, .01, -.05], hc+[0, -.24, -.075], .082, .055, (.86, 1, 1.25)), p[:, 2]-hc[2]-.012), .03)
    else: hair = np.maximum(hair, -(p[:, 1]-hc[1]+.045))
    return np.stack([shirt+w, skin, legs+w*.7, hair+.006*noise(p, 34)], 1)
def render(col, row):
    P, f = POSES[col % 12], col//12; w, h = W*SS, H*SS; x = ((np.arange(w)+.5)/w*2-1)*HX; y = Y1-(np.arange(h)+.5)/h*(Y1-Y0); X, Y = [q.ravel() for q in np.meshgrid(x, y)]; a = row*np.pi/4; R = np.array([np.cos(a), 0, -np.sin(a)]); V = np.array([np.sin(a), 0, np.cos(a)]); U = np.array([0, 1, 0]); sc = 1-.05*f
    O = (X[:, None]*R+Y[:, None]*U)/sc+[0, .0, .14*P.get('sit', 0)]; t = np.full(len(X), .95); live = np.ones(len(X), bool)
    for _ in range(70):
        i = np.flatnonzero(live)
        if not len(i): break
        d = person(O[i]+V*t[i][:, None], P, f).min(1); t[i] -= np.maximum(d, .0012)*.86; live[i] = (d > .0012) & (t[i] > -.95)
    hit = t > -.95; i = np.flatnonzero(hit); p = O[i]+V*t[i][:, None]; S = person(p, P, f); m = S.argmin(1); e = .004; F = lambda q: person(q, P, f).min(1); b = S.min(1); N = np.stack([F(p+[e, 0, 0])-b, F(p+[0, e, 0])-b, F(p+[0, 0, e])-b], 1); N /= np.linalg.norm(N, axis=1, keepdims=True)+1e-9
    ao = np.ones(len(i))
    for r, k in ((.03, .8), (.08, .7), (.18, .6)): ao -= k*np.clip(r-F(p+N*r), 0, r)/r*.55
    n = np.zeros((len(X), 4)); c = np.zeros((len(X), 4)); n[i, 0] = (N@R)*.5+.5; n[i, 1] = N[:, 1]*.5+.5; n[i, 2] = np.clip(ao, 0, 1); n[i, 3] = 1
    for j in range(3): c[i, j] = m == j
    c[i, 3] = 1; box = lambda q: q.reshape(H, SS, W, SS, 4).mean((1, 3)); return box(n), box(c)
if mode == 'render':
    k, n = int(sys.argv[3]), int(sys.argv[4]); os.makedirs(out, exist_ok=True)
    for i in [i for i in range(k, 24*5, n) if not os.path.exists(f'{out}/c{i}.npz')]: a, b = render(i % 24, i//24); np.savez_compressed(f'{out}/c{i}.npz', a=a, b=b)
else:
    A, B = np.zeros((H*5, W*24, 4)), np.zeros((H*5, W*24, 4))
    for i in range(24*5): z = np.load(f'{out}/c{i}.npz'); y, x = i//24*H, i % 24*W; A[y:y+H, x:x+W] = z['a']; B[y:y+H, x:x+W] = z['b']
    from scipy.ndimage import distance_transform_edt
    cov = A[..., 3:]; full = cov[..., 0] > .02; idx = distance_transform_edt(~full, return_distances=False, return_indices=True)
    for q, nm in ((A, 'crowd_n'), (B, 'crowd_m')):
        c = q[..., :3]/np.maximum(cov, .02); c = c[idx[0], idx[1]]                                  # bleed colours outward so mip levels don't pick up black
        Image.fromarray((np.concatenate([c, cov], -1).clip(0, 1)*255).round().astype('u1')).save(os.path.join(os.path.dirname(__file__), '..', 'assets', 'tex', nm+'.webp'), quality=88, method=6, exact=True)
