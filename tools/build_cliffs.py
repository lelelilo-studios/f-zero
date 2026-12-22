"""Sculpts the karst towers as density volumes, carves the racing corridor through
them, then meshes, simplifies and bakes AO / vegetation / stain masks per vertex.
usage: build_cliffs.py <outdir> [name ...]      (each tower is independent; run several in parallel)
"""
import sys, os, json, numpy as np
from scipy.ndimage import map_coordinates, gaussian_filter, zoom
from scipy.spatial import cKDTree
from skimage.measure import marching_cubes
import fast_simplification as fs
ROOT = os.path.join(os.path.dirname(__file__), '..')
T = json.load(open(ROOT+'/assets/track.json')); P = np.array(T['pos']).reshape(-1, 3); UP = np.array(T['up']).reshape(-1, 3); TAN = np.array(T['tan']).reshape(-1, 3); HW = np.array(T['hw']); STEP = T['length']/T['n']
at = lambda s: int(round(s/STEP)) % T['n']
R_ = np.cross(TAN, UP)
def side(s, u, y=0): i = at(s); p = P[i]+R_[i]*u; return [p[0], p[2]]
# --- tiling smooth noise volumes
def vol(seed, n=32, up=4): r = np.random.default_rng(seed).normal(0, 1, (n, n, n)); v = zoom(np.pad(r, 3, mode='wrap'), up, order=3)[3*up:-3*up, 3*up:-3*up, 3*up:-3*up]; return (v/v.std()).astype('f4')
NV = [vol(i) for i in range(4)]
def noise(p, scale, k=0):
    v = NV[k % 4]; n = v.shape[0]; q = [(p[i]/scale[i]*4+17.3*(k+1)*(i+1)) % n for i in range(3)]
    return map_coordinates(v, np.stack([c.ravel() for c in q]), order=1, mode='grid-wrap').reshape(p[0].shape)
def blocks(X, Y, Z, scale, seed):
    """Jointed rock: every Voronoi cell is one block with its own setback and tilt. Returns setback 0..1, tilt, distance to the joint."""
    r = np.random.default_rng(seed); sc = np.array(scale, 'f4'); q = np.stack([X, Y, Z], 1)/sc; lo = np.floor(q.min(0))-1; hi = np.ceil(q.max(0))+1
    g = np.stack(np.meshgrid(*[np.arange(a, b+1) for a, b in zip(lo, hi)], indexing='ij'), -1).reshape(-1, 3); pts = g+r.uniform(.06, .94, g.shape); d, i = cKDTree(pts).query(q, k=2, workers=1)
    k = i[:, 0]; off = r.uniform(0, 1, len(pts)); dr = r.normal(0, 1, (len(pts), 3))*[1, .55, 1]; dr /= np.linalg.norm(dr, axis=1, keepdims=True); return off[k], np.einsum('ij,ij->i', (q-pts[k])*sc, dr[k]), (d[:, 1]-d[:, 0])*sc.min()

def tower(cols, seed, clear=27., cave=None, holes=(), res=1.5, margin=22):
    """cols: [x, z, radius, height, p(domeness), lean] ; returns verts etc."""
    rr = np.random.default_rng(seed+500); more = []
    for c in cols[:4] if clear else cols[:3]:                                            # buttresses and side stacks around each main column
        for _ in range(6 if c[2] > 50 else 4): a = rr.uniform(0, 6.28); q = rr.uniform(.30, .52); more.append([c[0]+np.cos(a)*c[2]*rr.uniform(.72, 1.0), c[1]+np.sin(a)*c[2]*rr.uniform(.72, 1.0), c[2]*q, c[3]*rr.uniform(.35, 1.04), rr.uniform(2.6, 6)])
    cols = list(cols)+more
    C = np.array([c[:4] for c in cols], float); x0, x1 = (C[:, 0]-C[:, 2]).min()-margin, (C[:, 0]+C[:, 2]).max()+margin; z0, z1 = (C[:, 1]-C[:, 2]).min()-margin, (C[:, 1]+C[:, 2]).max()+margin; H = C[:, 3].max()+20
    gx, gy, gz = [np.arange(a, b, res, dtype='f4') for a, b in ((x0, x1), (-9, H), (z0, z1))]; X, Y, Z = np.meshgrid(gx, gy, gz, indexing='ij'); p = (X, Y, Z)
    w1 = noise(p, (62, 120, 62), seed); w2 = noise(p, (62, 120, 62), seed+1); wx, wz = X+w1*7, Z+w2*7
    D = np.full(X.shape, 1e3, 'f4'); crown = noise((X, Y*0, Z), (30, 30, 30), seed+3)*7+noise((X, Y*0, Z), (11, 11, 11), seed+2)*2.0
    for i, c in enumerate(cols):
        cx, cz, R, h0 = c[:4]; h = np.maximum(h0+crown*min(1, h0/90.), 8.); dome = c[4] if len(c) > 4 else 3.2; lx, lz = c[5] if len(c) > 5 else (0, 0); t = np.clip(Y/h, 0, 1.2)
        prof = np.power(np.clip(1-np.power(t, dome), 0, 1), 1/2.1)*(1+.10*np.sin(t*5+seed+i))
        ex, ez = wx-cx-lx*t*h, wz-cz-lz*t*h
        if len(c) > 6: ca, sa = np.cos(c[6][0]), np.sin(c[6][0]); q = c[6][1]; ex, ez = (ex*ca+ez*sa)/q**.62, (-ex*sa+ez*ca)*q**.38
        r = np.hypot(ex, ez); ang = np.arctan2(wz-cz, wx-cx); lob = 1+.10*np.sin(ang*3+seed*1.7+i)+.07*np.sin(ang*5+seed*.9+i*2)
        d = np.where(Y > h, np.hypot(np.maximum(r, 0), Y-h), (r-R*prof*lob)*.92)
        if len(c) > 7: d = np.maximum(d, (wx-cx)*np.cos(c[7][0])+(wz-cz)*np.sin(c[7][0])-c[7][1]*R+(Y-h*.4)*c[7][2])
        k = 9.; hh = np.clip(.5+.5*(D-d)/k, 0, 1); D = D*(1-hh)+d*hh-k*hh*(1-hh)
    n = lambda s, k: noise(p, s, seed*3+k)
    D += n((44, 74, 44), 2)*4.6; near = np.flatnonzero(np.abs(D.ravel()) < 17); nx, ny, nz = [q.ravel()[near] for q in p]; np_ = (nx, ny, nz); m = lambda s, k: noise(np_, s, seed*3+k)
    jx, jz = nx+m((23, 40, 23), 1)*3.2, nz+m((23, 40, 23), 2)*3.2                 # joints wander a little, so no block has ruled edges
    o1, t1, e1 = blocks(jx, ny, jz, (27, 46, 27), seed+11); o2, t2, e2 = blocks(jx, ny+o1*9, jz, (11.5, 19, 11.5), seed+12); o3, t3, e3 = blocks(nx, ny+o2*5, nz, (4.6, 6.4, 4.6), seed+13)
    bed = ny+m((70, 40, 70), 1)*3.5+o1*8.5; l1 = (bed/13.5) % 1; ledge = (np.power(l1, 4.)-.2)*2.9*np.clip(.55+.55*m((40, 60, 40), 2), 0, 1.2); l2 = ((bed+o2*3)/4.3) % 1
    rid = np.clip(1-np.abs(m((15, 80, 15), 3))*1.6, 0, 1)
    B = (o1-.5)*7.4+np.clip(t1, -14, 14)*.20+(o2-.5)*3.7+np.clip(t2, -7, 7)*.20+(o3-.5)*1.15+np.clip(t3, -3, 3)*.16; B += 2.1*np.exp(-e1/1.5)+1.0*np.exp(-e2/1.0); B += ledge+(l2 > .82)*.55-rid*1.1+m((3.6, 4.6, 3.6), 1)*.34
    fall = np.clip(1-ny/np.maximum(H, 1), .35, 1); D.ravel()[near] += B*fall**.3; BB = np.zeros(D.size, 'f4'); BB[near] = B
    D += 5.2*np.exp(-((Y-2.2)/2.6)**2)+3.0*np.clip((1.5-Y)/6, 0, 1)*-1                    # tidal notch, footing below
    # corridor
    q = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1); idx = np.flatnonzero((D.ravel() < 40) & (D.ravel() > -80)); tree = cKDTree(P[::2]+UP[::2]*5); dist, ii = tree.query(q[idx], distance_upper_bound=70, workers=1); Dv = D.ravel()
    inc = np.zeros(len(idx), bool); fin = np.isfinite(dist); S = np.zeros(len(idx)); S[fin] = ii[fin]*2*STEP
    if cave: inc = fin & (S > cave[0]-25) & (S < cave[1]+25)
    rough = (n((19, 19, 19), 2)*2.0+n((7, 7, 7), 0)*.7+.8).ravel()[idx]+np.clip(BB[idx], -3.2, 4)*.8
    d2, i2 = cKDTree(P[::2][:, [0, 2]]).query(q[idx][:, [0, 2]], distance_upper_bound=70, workers=1); f2 = np.isfinite(d2); up = np.zeros(len(idx)); up[f2] = q[idx][f2, 1]-P[::2][i2[f2], 1]-5   # open to the sky: a tube would leave rock hanging over the road
    sky = f2 & (up > 0) & ~inc; dist = np.where(sky, np.minimum(np.where(fin, dist, 99), d2+np.clip(up*.13, 0, 8)), dist); fin = fin | sky
    lim = np.where(inc, 26.5, clear)+rough; Dv[idx] = np.where(fin, np.maximum(Dv[idx], lim-np.where(fin, dist, 99)), Dv[idx])
    for hx, hy, hz, hr in holes: r = np.hypot(X-hx+w1*3, Z-hz+w2*3); D[:] = np.where(Y > hy, np.maximum(D, hr+rough_at(X, Y, Z, seed)-r), D)
    D[:, 0, :] = np.maximum(D[:, 0, :], .5)
    for ax in (0, 2): s = [slice(None)]*3; s[ax] = 0; D[tuple(s)] = 5; s[ax] = -1; D[tuple(s)] = 5
    D[:, -1, :] = 5
    # one surface per detail level, each from a field smoothed to what its triangles can carry: decimating crumpled rock folds it into shards
    ms = []; from scipy.sparse import coo_matrix; from scipy.sparse.csgraph import connected_components
    for sg in (.45, 1.1, 2.4):
        v, f, _, _ = marching_cubes(gaussian_filter(D, sg), 0)
        g = coo_matrix((np.ones(len(f)*2), (np.r_[f[:, 0], f[:, 1]], np.r_[f[:, 1], f[:, 2]])), shape=(len(v),)*2); _, lab = connected_components(g, False); cnt = np.bincount(lab); f = f[(cnt[lab] == cnt.max())[f[:, 0]]]
        used = np.unique(f); re = -np.ones(len(v), int); re[used] = np.arange(len(used)); ms.append((v[used], re[f]))
    G = [np.gradient(gaussian_filter(D, .8), axis=a) for a in range(3)]; occ = (D < 0).astype('f4'); O = [gaussian_filter(occ, s/res) for s in (3, 9, 24)]
    return dict(ms=ms, f=ms[0][1], G=G, O=O, D=D, org=np.array([x0, -9, z0]), res=res, seed=seed)
def rough_at(X, Y, Z, seed): return noise((X, Y, Z), (17, 23, 17), seed+5)*2.0

def decimate(v, f, tris):
    # meshoptimizer refuses collapses that fold the surface; the old decimator left flaps that stuck out as loose shards
    import meshoptimizer as mo
    v = np.ascontiguousarray(v, 'f4'); x = np.ascontiguousarray(f, 'u4').ravel(); out = np.zeros_like(x); k = mo.simplify(out, x, v, target_index_count=tris*3, target_error=.5); g = out[:k].reshape(-1, 3); u, i = np.unique(g, return_inverse=True); return v[u], i.reshape(-1, 3).astype('i4')
def bake(t, tris, lod):
    v, f = t['ms'][lod][0].astype('f4'), t['ms'][lod][1].astype('i4'); red = 1-min(1, tris/len(f)); vv, ff = decimate(v, f, int(tris)) if red > .01 else (v, f)
    s = lambda A, o=0: map_coordinates(A, (vv+o).T, order=1, mode='nearest'); N = np.stack([s(g) for g in t['G']], 1); N /= np.linalg.norm(N, axis=1, keepdims=True)+1e-9; res = t['res']
    ao = np.ones(len(vv)); 
    for O, r, k in zip(t['O'], (2.2, 8, 22), (.75, .85, .75)): ao *= 1-k*np.clip((s(O, N*r/res)-.10)*1.6, 0, 1)
    W = vv*res+t['org']; p = tuple(W.T.astype('f4')); y = W[:, 1]
    n1 = noise(p, (26, 26, 26), t['seed']+7); n2 = noise(p, (8, 8, 8), t['seed']+8)
    top = np.clip((y-20)/90, 0, 1); veg = np.clip((N[:, 1]-.02+.30*n1+.12*n2+.10*top)*2.5, 0, 1)*np.clip((y-7)/9, 0, 1); veg = np.maximum(veg, np.clip((n1-.35)*1.7, 0, 1)*np.clip(N[:, 1]*2.6+1.0, 0, 1)*np.clip((y-12)/16, 0, 1))
    over = np.clip(-N[:, 1]*1.7+.25*n1, 0, 1); rust = np.clip((noise(p, (38, 30, 38), t['seed']+9)-.45)*1.3, 0, 1)*np.clip(1-veg*2, 0, 1)
    C = np.stack([np.clip(ao, 0, 1), veg, np.clip(rust+.35*over, 0, 1), over], 1); return W, N, ff, C

def towers():
    SEC = dict(map(tuple, T['sections'])); cv0 = T['tunnel'][0]; KC = np.array(side(cv0+1572, 205)); d = {}
    cv = T['tunnel']; mid = [side(s, 0) for s in np.linspace(cv[0]+55, cv[1]-40, 5)]
    d['blowhole'] = dict(cols=[[m[0]+a, m[1]+b, r, h, 3.4] for m, a, b, r, h in zip(mid, (18, -10, 14, -12, 8), (0, 14, -10, 8, 10), (62, 66, 70, 64, 56), (128, 104, 146, 118, 96))]+[[side(cv[0]+190, 92)[0], side(cv[0]+190, 92)[1], 44, 168, 2.8], [side(cv[0]+330, -86)[0], side(cv[0]+330, -86)[1], 40, 92, 3]], cave=cv, holes=[(mid[2][0]+6, 34, mid[2][1]-4, 13), (mid[3][0]-10, 30, mid[3][1]+6, 9)], tris=230000, res=1.6)
    d['kingfisher'] = dict(cols=[[KC[0], KC[1], 98, 206, 3.0], [KC[0]+72, KC[1]-46, 52, 148, 3.4], [KC[0]-60, KC[1]+58, 56, 126, 3.2], [KC[0]+40, KC[1]+74, 40, 104, 2.6]], tris=170000, res=1.7)
    nd = [(1395, -58, 34, 152), (1520, 62, 40, 178), (1660, 58, 30, 128), (1700, -66, 42, 190), (1850, -60, 33, 140), (1930, 66, 46, 172), (2090, 62, 34, 150), (2140, -68, 44, 166), (2260, -60, 30, 132)]
    for i, (s, u, r, h) in enumerate(nd):
        c = side(s, u); r2 = np.random.default_rng(i+40); a = r2.uniform(0, 6.28); d['needle%d' % i] = dict(cols=[[c[0], c[1], r, h, [2.3, 5.5, 3.0][i % 3], (r2.uniform(-.09, .09), r2.uniform(-.09, .09)), (r2.uniform(0, 3.1), [1., 1.55, 1.25][i % 3])], [c[0]+np.sign(u)*R_[at(s)][0]*r*.95+8*np.cos(a), c[1]+np.sign(u)*R_[at(s)][2]*r*.95+8*np.sin(a), r*.8, h*r2.uniform(.45, .72), 3]], tris=62000, res=1.25)
    ex = [('leapA', cv0+732, -78, 40, 118), ('leapB', cv0+822, 82, 46, 146), ('corm', cv0+2502, 74, 40, 176), ('over', cv0+2182, 70, 38, 170), ('sunA', cv0+3112, 92, 44, 150), ('sunB', T['length']-905, -120, 52, 168), ('home', T['length']-365, -150, 50, 120), ('gan', 860, 150, 66, 176), ('gan2', 1090, -95, 42, 150)]
    for i, (nm, s, u, r, h) in enumerate(ex):
        c = side(s, u); r2 = np.random.default_rng(i+90); a = r2.uniform(0, 6.28, 2); d[nm] = dict(cols=[[c[0], c[1], r, h, r2.uniform(2.4, 4), (r2.uniform(-.08, .08), r2.uniform(-.08, .08))], [c[0]+np.sign(u)*R_[at(s)][0]*r*1.0, c[1]+np.sign(u)*R_[at(s)][2]*r*1.0, r*.85, h*r2.uniform(.5, .8), 3]], tris=56000, res=1.35)
    # ten island types, instanced to the horizon: [x, z, radius, height, domeness, lean, (axis, stretch), (cut direction, cut distance, slope)]
    q0 = (0, 0); q1 = (0, 1.); kinds = [
        ([[0, 0, 74, 96, 2.0], [66, 24, 48, 56, 2.0]]),                                                                               # wooded dome
        ([[0, 0, 60, 128, 7.5, q0, (.5, 2.7)], [84, 52, 34, 70, 2.4]]),                                                               # long flat-topped slab
        ([[0, 0, 70, 188, 2.3, (.20, .05), q1, (3.3, .42, .10)], [56, -10, 56, 92, 2.1]]),                                            # wedge: one sheer face, one wooded slope
        ([[-110, -20, 46, 74, 2.2], [-48, 0, 52, 122, 2.3], [22, 14, 50, 96, 2.1], [84, 22, 46, 138, 2.6], [140, 40, 36, 62, 2.0]]),  # ridge of domes
        ([[0, 0, 27, 112, 6.0, (.05, -.04)]]),                                                                                        # lone stack
        ([[-46, 0, 44, 176, 3.2, q0, (1.2, 1.5)], [48, 16, 42, 142, 2.8, (-.06, .03)], [0, 8, 50, 58, 2.6]]),                         # twin towers
        ([[0, 0, 84, 206, 2.9, q0, (.2, 1.35)], [-92, 36, 62, 150, 2.5], [88, -30, 66, 170, 3.6], [20, 86, 58, 118, 2.2]]),           # massif
        ([[0, 0, 62, 42, 2.0, q0, (2.2, 1.8)], [58, 28, 17, 60, 4.0], [82, 44, 11, 34, 4.0]]),                                        # low hump with stacks
        ([[0, 0, 66, 158, 5.0, (-.05, .10), (2.6, 2.0), (1.0, .30, -.06)], [30, 62, 40, 60, 2.1]]),                                   # leaning blade
        ([[0, 0, 30, 88, 3.4], [62, 20, 24, 124, 3.6], [30, -58, 20, 52, 3.0], [-44, -40, 26, 70, 2.3]]),                             # scattered stacks
    ]
    for i, k in enumerate(kinds): d['isle%d' % i] = dict(cols=k, tris=22000, res=2.0, clear=0)
    return d
if __name__ == '__main__':
    out = sys.argv[1]; os.makedirs(out, exist_ok=True); D = towers(); names = sys.argv[2:] or list(D)
    if names == ['list']: print(' '.join(D)); sys.exit()
    import time
    for nm in names:
        t0 = time.time(); c = D[nm]; import zlib; t = tower(c['cols'], zlib.crc32(nm.encode()) % 97, c.get('clear', 27.), c.get('cave'), c.get('holes', ()), c['res'])
        L = [bake(t, c['tris']*.72, 0), bake(t, c['tris']*.24, 1), bake(t, c['tris']*.055, 2)]; np.savez(f'{out}/{nm}.npz', **{f'{a}{i}': x for i, l in enumerate(L) for a, x in zip('vnfc', l)}); print(nm, t['D'].shape, 'raw', len(t['f']), [len(l[2]) for l in L], '%.1fs' % (time.time()-t0), flush=True)
