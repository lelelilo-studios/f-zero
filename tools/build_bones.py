"""The skull and one vertebra of the animal whose ribs stand over the road (Leviathan), as volumes, meshed. Local frame: x to the right of the road, y up from it, z the way the race goes.
Nothing comes nearer to the road than 21 m from its middle or 16 m above it.
usage: build_bones.py            writes assets/ochra/mesh/bones.bin and the entry 'bones' in props.json
       build_bones.py view x.png  three views"""
import sys, os, json, numpy as np
from build_ochra import simplify
import meshpack
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'assets', 'ochra')
su = lambda a, b, k: (lambda h: b*(1-h)+a*h-k*h*(1-h))(np.clip(.5+.5*(b-a)/k, 0, 1))
sb = lambda a, b, k: -su(-a, b, k)                                        # a without b
def ell(P, c, r): q = (P-c)/r; k0 = np.sqrt((q*q).sum(-1)); k1 = np.sqrt((q*q/np.square(r)).sum(-1)); return k0*(k0-1)/np.maximum(k1, 1e-4)
def bone(P, a, b, ra, rb, flat=1., ax=1):
    """tapering rod from a to b, pressed flat along one axis"""
    a, b = np.array(a, 'f4'), np.array(b, 'f4'); d = b-a; t = np.clip(((P-a)@d)/(d@d), 0, 1); q = P-(a+t[..., None]*d); q = q*np.where(np.arange(3) == ax, 1., flat); return np.sqrt((q*q).sum(-1))-(ra+(rb-ra)*t)
def rod(P, pts, r, k=2., flat=1., ax=1):
    o = None
    for i in range(len(pts)-1): q = bone(P, pts[i], pts[i+1], r[i], r[i+1], flat, ax); o = q if o is None else su(o, q, k)
    return o
def nz(P, f, s): x, y, z = P[..., 0]*f+s, P[..., 1]*f+s*1.7, P[..., 2]*f+s*.6; return np.sin(x+1.7*np.sin(y*.9+z*.4))*np.sin(y*1.1+1.3*np.sin(z*.8))*np.sin(z*.93+1.1*np.sin(x*.7))
def skull(P):
    S = P.copy(); S[..., 0] = np.abs(S[..., 0]); z = S[..., 2]
    d = ell(S, (0, 34, 12), (27, 10.5, 17)); d = su(d, ell(S, (0, 40, 2), (11, 8, 13)), 5)                                  # braincase, crest at the back
    t = np.clip((z-16)/66, 0, 1); c = S-np.stack([0*z, 34-6*t**1.2, z], -1); e_ = np.sqrt(np.clip(1-np.clip((z-70)/14, 0, 1)**2, .02, 1)); w = (21-12.5*t**.8)*e_; h = (8.5-4*t)*(.35+.65*e_); q = np.stack([c[..., 0]/w, c[..., 1]/h], -1); r = np.sqrt((q*q).sum(-1)); sn = (r-1)*np.minimum(w, h); sn = np.maximum(sn, np.maximum(10-z, z-83.6)); d = su(d, sn, 4)      # the long upper jaw
    d = su(d, rod(S, [(0, 43, 4), (0, 41, 34), (0, 34, 74)], [3., 2.6, 1.2], 2), 3.5)                                     # ridge along it
    d = su(d, rod(S, [(22, 36, 2), (27.5, 28, 0), (29.8, 16, 1), (29.6, 7, 3), (28.5, 1, 5)], [6, 4.6, 3.5, 3.7, 4.6], 4, .72, 0), 4)                         # what the lower jaw hung from
    d = su(d, rod(S, [(29, 21, 3), (28.5, 21, 18), (23, 27, 33), (17, 29, 44)], [3., 2.3, 2.5, 3.], 2, 1.3, 0), 2.6)              # cheek arch
    d = sb(d, ell(S, (24.5, 33.5, 22), (9.5, 6.8, 9.5)), 1.6); d = sb(d, ell(S, (15, 43.5, 5), (5.8, 7, 9)), 1.8); d = su(d, rod(S, [(17, 42.0, 14), (24, 41.0, 20), (25, 37.5, 31)], [2.6, 2.2, 2.4], 2), 1.6)      # eye, window behind it, brow
    d = sb(d, ell(S, (5.4, 38.5, 63), (2.6, 4, 7)), 1.2); d = sb(d, ell(S, (0, 22.5, 24), (15, 7.5, 40)), 3)                  # nostrils, hollow roof of the mouth
    for i, zt in enumerate(np.arange(34, 80, 5.2)):                                                                      # teeth, some missing
        if i in (3, 6): continue
        tt = (zt-16)/66; x = (21-12.5*tt**.8)*.90; y = 34-6*tt**1.2-3.2; d = su(d, bone(S, (x, y, zt), (x+1.2, y-7.4, zt+1.6), 1.7, .22), .5)
    # lower jaws, fallen open on either side of the road
    j = rod(S, [(28.5, 4, 3), (28.6, 6.5, 14), (27.6, 3.4, 36), (26.4, 2.6, 58), (25.2, 4.4, 80)], [4.4, 4.2, 3.2, 2.7, 1.9], 2.5, 1.25, 1); j = su(j, rod(S, [(29, 6, 9), (29.8, 14, 13)], [3.2, 1.4], 2, .8), 2.5); d = su(d, j, 1.6)
    for i, zt in enumerate(np.arange(30, 80, 5.6)):
        if i in (2, 7): continue
        x = 27.9-(zt-30)*.05; d = su(d, bone(S, (x, 5, zt), (x+.9, 12.2-(i % 3)*.8, zt-1.4), 1.5, .2), .45)
    e = nz(P, .33, 1.)*.42+nz(P, .9, 4.)*.17+nz(P, 2.1, 2.)*.07; cr = np.abs(nz(P, .17, 9.)); d = d+e+np.clip(.045-cr, 0, 1)*9*(S[..., 1] > 14)      # weather, and a few long cracks
    d = sb(d, ell(P, (-13, 45, 27), (7, 5, 6))+nz(P, .5, 3)*1.6, 1.)                                                                          # and a hole where the roof fell in
    return np.maximum(d, np.maximum(-(np.maximum(np.abs(P[..., 0])-20.8, np.abs(P[..., 1]-6)-10.4)), -99)*.999)                                        # the road's own air
def vertebra(P):
    """unit: the centrum is 1 across"""
    x, y, z = P[..., 0], P[..., 1], P[..., 2]; r = np.sqrt(x*x+y*y*1.15); d = np.maximum(r-(.46+.13*np.abs(z/.62)**2.2), np.abs(z)-.62); S = P.copy(); S[..., 0] = np.abs(x); d = d+.02
    d = su(d, bone(S, (0, .42, -.1), (0, 2.15, -.62), .20, .12, 1., 1)*1., .16); d = su(d, np.maximum(np.maximum(np.abs(x)-.07-.05*np.clip(y-1.9, 0, 1), np.abs(z+.12+(y-.4)*.27)-(.44-.10*(y-.4))), np.maximum(y-2.2, .2-y)), .12)
    d = su(d, rod(S, [(.38, .22, -.1), (.95, .42, -.2), (1.5, .30, -.42)], [.24, .17, .11], .1, .8, 1), .14); d = su(d, rod(S, [(.2, .7, .3), (.42, .92, .72)], [.17, .11], .1), .10); d = su(d, bone(S, (.25, .40, -.05), (.10, 1.02, -.16), .15, .13, .6, 2), .12); d = sb(d, np.sqrt(x*x+(y-.62)**2)-.13, .05)
    return d+nz(P, 9, 1.)*.018+nz(P, 21, 2.)*.007
def mesh(f, lo, hi, s, tris, k):
    from skimage.measure import marching_cubes
    ax = [np.arange(a, b+s, s, 'f4') for a, b in zip(lo, hi)]; D = np.concatenate([f(np.stack(np.meshgrid(ax[0][i:i+24], ax[1], ax[2], indexing='ij'), -1)) for i in range(0, len(ax[0]), 24)]); v, fc, _, _ = marching_cubes(D, 0); v = v*s+np.array(lo)
    from scipy.sparse import coo_matrix; from scipy.sparse.csgraph import connected_components
    lab = connected_components(coo_matrix((np.ones(len(fc)*2), (np.r_[fc[:, 0], fc[:, 1]], np.r_[fc[:, 1], fc[:, 2]])), shape=(len(v),)*2), False)[1]; c = np.bincount(lab[fc[:, 0]]); fc = fc[c[lab[fc[:, 0]]] > 400]; out = []
    for n, er in tris:
        a, b = simplify(v, fc, er*k, False, n/len(fc)); e = s*.8; g = np.stack([f(a+np.eye(3)[i]*e)-f(a-np.eye(3)[i]*e) for i in range(3)], -1); g /= np.linalg.norm(g, axis=1, keepdims=True)+1e-9; ao = np.mean([np.clip(f(a+g*h)/h, 0, 1) for h in (1.*k, 2.4*k, 5.5*k)], 0); q = np.cross(a[b[:, 1]]-a[b[:, 0]], a[b[:, 2]]-a[b[:, 0]]); b = b if (q*g[b[:, 0]]).sum() > 0 else b[:, ::-1]; out.append((a.astype('f4'), g.astype('f4'), b, ao))
    return out
def main():
    A = mesh(skull, (-37, -4, -14), (37, 52, 86), .55, ((26000, .085), (5200, .3)), 1.); B = mesh(vertebra, (-1.75, -.8, -1.3), (1.75, 2.4, 1.05), .045, ((2600, .06), (420, .4)), .1); print([len(m[2]) for m in A+B])
    if len(sys.argv) > 2: return A, B
    blob, metas, off = [], [], 0
    for a, g, b, ao in A+B: m, q = meshpack.encode(a, g, b, np.c_[ao, ao, ao, ao, ao]); m['len'] = len(q); del m['raw']; m['off'] = off; off += len(q); blob.append(q); metas.append(m)
    open(OUT+'/mesh/bones.bin', 'wb').write(b''.join(blob)); p = json.load(open(OUT+'/props.json')); p['bones'] = metas; json.dump(p, open(OUT+'/props.json', 'w'), separators=(',', ':')); print('bones.bin', off//1000, 'kB')
def view(png):
    import cv2; A, B = main(); L = np.array([-.5, .6, -.62]); out = []
    for a, g, b, ao in (A[0], A[1], B[0]):
        for yaw, pit in ((200, 12), (100, 8), (25, 10), (180, -20)):
            y, p = np.radians(yaw), np.radians(pit); R = np.array([[np.cos(y), 0, np.sin(y)], [0, 1, 0], [-np.sin(y), 0, np.cos(y)]]); Rx = np.array([[1, 0, 0], [0, np.cos(p), -np.sin(p)], [0, np.sin(p), np.cos(p)]]); v = (a-a.mean(0))@R.T@Rx.T; s = 440/np.ptp(a, 0).max()*1.0; xy = np.c_[v[:, 0]*s+240, 200-v[:, 1]*s]; Z = v[b].mean(1)[:, 2]; o = np.argsort(-Z); im = np.full((400, 480, 3), 60, 'u1'); sh = (np.clip(g[b].mean(1)@L, 0, 1)*.8+.2)*ao[b].mean(1)
            for i in o: cv2.fillConvexPoly(im, np.round(xy[b[i]]*8).astype('i4'), tuple(float(c) for c in np.array([170, 205, 235])*sh[i]), shift=3)
            out.append(im)
    cv2.imwrite(png, np.vstack([np.hstack(out[i:i+4]) for i in (0, 4, 8)]))
if __name__ == '__main__': view(sys.argv[2]) if len(sys.argv) > 2 else main()
