"""Meshes the land of Redwake Rift (tools/ochra_land.py) and works out the light that reaches every point of it by way of other rock.

usage, in this order:
  build_ochra.py mesh <work> <i> <n>    every n-th tile from i: surface, three levels of detail (run four side by side)
  build_ochra.py light <work>           the sun and the sky on a coarse copy of the land, then two bounces, then every vertex
  build_ochra.py suns <work>            whether the sun reaches each vertex
  build_ochra.py lamps <work>           lamps and glowing crystals, and their light
  build_ochra.py dress <work>           stones, legs, and the footing of everything that stands on the land
  build_ochra.py pack <work>            assets/ochra/land.json and mesh/land*.bin
Tiles are small near the road and large at the horizon; each reaches one cell past its edge, so neighbours of different size leave no crack.
"""
import sys, os, json, time
import numpy as np
from numba import njit, prange
import ochra_land as o
from ochra_land import field, ARGS, P, RS
SUN = np.array([-.80, .42, .43]); SUN /= np.linalg.norm(SUN)
CELLS = 80; WELL = (2580.3, -2711.7); T_ = o.T['pipe']
def tiles():
    """quadtree over the plan: (x0, z0, size)"""
    from scipy.spatial import cKDTree
    t = cKDTree(P[::4][:, [0, 2]]); out = []; near = lambda x, z, s: max(0., t.query([x+s/2, z+s/2])[0]-s*.70711)
    def go(x, z, s):
        d = near(x, z, s)
        if s > 128 and d < {2048: 1500, 1024: 620, 512: 250, 256: 78}[s]: [go(x+i*s/2, z+j*s/2, s/2) for i in (0, 1) for j in (0, 1)]
        else: out.append((x, z, s))
    [go(i*2048., j*2048., 2048.) for i in range(-5, 7) for j in range(-7, 5)]; return [q for q in out if np.hypot(q[0]+q[2]/2-900, q[1]+q[2]/2+1900) < 11200]
@njit(fastmath=True, cache=True)
def samp(x, y, z, A1, A2, RD, CST, CLS, RF, K, GP, ER, MS, det):
    D = np.empty((len(x), len(y), len(z)), np.float32)
    for i in range(len(x)):
        for j in range(len(y)):
            for k in range(len(z)): D[i, j, k] = field(x[i], y[j], z[k], A1, A2, RD, CST, CLS, RF, K, GP, ER, MS, det)[0]
    return D
@njit(fastmath=True, cache=True)
def fill(D, C, n, x, y, z, lim, A1, A2, RD, CST, CLS, RF, K, GP, ER, MS, det):
    """the fine grid, worked out only in blocks that the surface can pass through"""
    a, b, c = C.shape
    for i in range(a-1):
        for j in range(b-1):
            for k in range(c-1):
                m = 1e9; s = 0.
                for u in range(2):
                    for v in range(2):
                        for w in range(2): q = C[i+u, j+v, k+w]; m = min(m, abs(q)); s += q
                for u in range(i*n, min((i+1)*n, D.shape[0])):
                    for v in range(j*n, min((j+1)*n, D.shape[1])):
                        for w in range(k*n, min((k+1)*n, D.shape[2])): D[u, v, w] = field(x[u], y[v], z[w], A1, A2, RD, CST, CLS, RF, K, GP, ER, MS, det)[0] if m < lim else s*.125
@njit(fastmath=True, cache=True)
def finish(V, e, A1, A2, RD, CST, CLS, RF, K, GP, ER, MS, det):
    """normals straight from the volume, how sandy, and how closed in the nearest few metres are"""
    n = len(V); N = np.empty((n, 3), np.float32); C = np.empty((n, 2), np.float32)
    for i in range(n):
        x, y, z = V[i, 0], V[i, 1], V[i, 2]; f = lambda a, b, c: field(a, b, c, A1, A2, RD, CST, CLS, RF, K, GP, ER, MS, det)[0]
        gx = f(x+e, y, z)-f(x-e, y, z); gy = f(x, y+e, z)-f(x, y-e, z); gz = f(x, y, z+e)-f(x, y, z-e); l = np.sqrt(gx*gx+gy*gy+gz*gz)+1e-9; gx /= l; gy /= l; gz /= l; N[i, 0] = gx; N[i, 1] = gy; N[i, 2] = gz
        q, s, _ = field(x, y, z, A1, A2, RD, CST, CLS, RF, K, GP, ER, MS, det); ao = 0.; w = 0.
        for h in (1.2, 2.6, 5.5, 11.): t = max(h, e*1.5); a = min(max((f(x+gx*t, y+gy*t, z+gz*t)-q)/t, 0.), 1.); k = 1/(1+h*.12); ao += a*k; w += k
        C[i, 0] = s; C[i, 1] = min(1., ao/w*1.12)
    return N, C
def simplify(v, f, err, lock, share=.004):
    import meshoptimizer as mo
    v = np.ascontiguousarray(v, 'f4'); x = np.ascontiguousarray(f, 'u4').ravel(); out = np.zeros_like(x); k = mo.simplify(out, x, v, target_index_count=max(36, int(len(x)*share)//3*3), target_error=err, options=mo.SIMPLIFY_ERROR_ABSOLUTE | (mo.SIMPLIFY_LOCK_BORDER if lock else 0)); g = out[:k].reshape(-1, 3); u, i = np.unique(g, return_inverse=True); return v[u], i.reshape(-1, 3).astype('i4')
def one(x0, z0, size):
    from skimage.measure import marching_cubes
    from scipy.sparse import coo_matrix
    from scipy.sparse.csgraph import connected_components
    r = size/CELLS; n = 5; det = 1. if size < 600 else 0.; gx = x0+(np.arange(CELLS+3)-1)*r; gz = z0+(np.arange(CELLS+3)-1)*r; big = r*n
    ax, az = [np.arange(int(np.ceil((CELLS+2)/n))+1)*big+q for q in (gx[0], gz[0])]; ay = np.arange(-8., 676.+big, big); C = samp(ax, ay, az, *ARGS, det); lim = big*1.05+4.
    hit = np.flatnonzero((np.abs(C) < lim).any((0, 2))); j0, j1 = max(0, hit[0]-1), min(len(ay)-1, hit[-1]+1); C = C[:, j0:j1+1]; gy = ay[j0]+np.arange((j1-j0)*n+1)*r; D = np.full((len(gx), len(gy), len(gz)), 9., 'f4'); fill(D, C, n, gx, gy, gz, lim, *ARGS, det); D[:, 0] = np.minimum(D[:, 0], -.01); D[:, -1] = np.maximum(D[:, -1], .01) if gy[-1] > 640 else D[:, -1]
    v, f, _, _ = marching_cubes(D, 0); lab = connected_components(coo_matrix((np.ones(len(f)*2), (np.r_[f[:, 0], f[:, 1]], np.r_[f[:, 1], f[:, 2]])), shape=(len(v),)*2), False)[1]                                   # loose crumbs that the noise leaves in the air
    edge = (v[:, 0] < .01) | (v[:, 0] > CELLS+1.99) | (v[:, 2] < .01) | (v[:, 2] > CELLS+1.99); cnt = np.bincount(lab[f[:, 0]], minlength=lab.max()+1); keep = cnt > 420; keep[np.unique(lab[edge])] = True; keep &= cnt > 24; f = f[keep[lab[f[:, 0]]]]; u, i = np.unique(f, return_inverse=True); v, f = v[u], i.reshape(-1, 3)
    c = v[f].mean(1); f = f[(c[:, 0] < CELLS+1.6) & (c[:, 2] < CELLS+1.6) & (c[:, 0] > .4) & (c[:, 2] > .4)]                     # half a cell of overlap is enough
    W = v*r+[gx[0], gy[0], gz[0]]; L = [];
    for k, e in enumerate((.105 if size == 128 else .16, .42, 1.3)):
        vv, ff = simplify(W, f, e*r, k == 0); N, A = finish(vv.astype('f8'), r*(.5, .8, 1.5)[k], *ARGS, det); q = np.cross(vv[ff[:, 1]]-vv[ff[:, 0]], vv[ff[:, 2]]-vv[ff[:, 0]]); fl = (q*N[ff].mean(1)).sum(1) < 0
        if fl.mean() > .5: ff = ff[:, ::-1]
        L.append((vv, N, ff, A))
    return L, len(f)
def mesh(work, i, n):
    os.makedirs(work, exist_ok=True); T = tiles(); T = sorted(T, key=lambda q: q[2])[i::n]; t0 = time.time(); tot = np.zeros(3, int)
    for k, (x, z, s) in enumerate(T):
        fn = f'{work}/{int(x)}_{int(z)}_{int(s)}.npz'
        if os.path.exists(fn): continue
        L, raw = one(x, z, s); np.savez(fn, **{f'{a}{j}': q for j, l in enumerate(L) for a, q in zip('vnfa', l)}); tot += [len(l[2]) for l in L]
        if k % 12 == 0: print(k, '/', len(T), (int(x), int(z), int(s)), 'raw', raw, [len(l[2]) for l in L], 'sum', tot.tolist(), '%.0fs' % (time.time()-t0), flush=True)
    print('done', tot.tolist(), '%.0fs' % (time.time()-t0), flush=True)
# ---------------------------------------------------------------- light
VX = dict(x0=-1700., y0=-8., z0=-4900., s=7., n=(772, 97, 858))
@njit(parallel=True, fastmath=True, cache=True)
def voxels(n, x0, y0, z0, s, A1, A2, RD, CST, CLS, RF, K, GP, ER, MS):
    D = np.empty(n, np.int8)
    for i in prange(n[0]):
        for k in range(n[2]):
            j = 0
            while j < n[1]:
                q = field(x0+(i+.5)*s, y0+(j+.5)*s, z0+(k+.5)*s, A1, A2, RD, CST, CLS, RF, K, GP, ER, MS, 0.)[0]; D[i, j, k] = int(min(max(q*2, -127.), 127.)); j += 1
    return D
@njit(parallel=True, cache=True)
def skin(D, n):
    c = np.zeros(n[0]+1, np.int64)
    ok = lambda i, j, k: D[i, j, k] >= 0 and (D[i-1, j, k] < 0 or D[i+1, j, k] < 0 or D[i, j-1, k] < 0 or D[i, j+1, k] < 0 or D[i, j, k-1] < 0 or D[i, j, k+1] < 0)
    for i in prange(1, n[0]-1):
        m = 0
        for j in range(1, n[1]-1):
            for k in range(1, n[2]-1):
                if ok(i, j, k): m += 1
        c[i+1] = m
    c = np.cumsum(c); I = np.full(n, -1, np.int32); V = np.empty((c[-1], 3), np.int32); N = np.empty((c[-1], 3), np.float32)
    for i in prange(1, n[0]-1):
        m = c[i]
        for j in range(1, n[1]-1):
            for k in range(1, n[2]-1):
                if ok(i, j, k):
                    I[i, j, k] = m; V[m] = np.array([i, j, k], np.int32); a = float(D[i+1, j, k])-float(D[i-1, j, k]); b = float(D[i, j+1, k])-float(D[i, j-1, k]); d = float(D[i, j, k+1])-float(D[i, j, k-1]); l = np.sqrt(a*a+b*b+d*d)+1e-6; N[m, 0] = a/l; N[m, 1] = b/l; N[m, 2] = d/l; m += 1
    return I, V, N
@njit(fastmath=True, cache=True)
def shoot(D, I, n, px, py, pz, dx, dy, dz, far):
    """through the coarse land, in steps as long as the nearest rock allows -> -1 it leaves upwards, -2 it leaves sideways or downwards, else which bit of skin it meets"""
    t = .8; last = -1; m = 0
    for _ in range(90):
        i, j, k = int(px+dx*t), int(py+dy*t), int(pz+dz*t)
        if i < 0 or k < 0 or i >= n[0] or k >= n[2] or j < 0: return (-1 if dy > .02 else -2), t
        if j >= n[1]: return -1, t
        q = D[i, j, k]
        if q < -1: return (last if last >= 0 else -3), t
        if I[i, j, k] >= 0: last = I[i, j, k]
        t += max(.62, q*.5/7.*.86)
        if t > far: return (-1 if dy > .02 else -2), t
    return -2, t
@njit(parallel=True, fastmath=True, cache=True)
def sunlit(D, I, n, V, N, S):
    o = np.zeros(len(V), np.float32)
    for m in prange(len(V)):
        c = N[m, 0]*S[0]+N[m, 1]*S[1]+N[m, 2]*S[2]
        if c > .02: h, t = shoot(D, I, n, V[m, 0]+.5+N[m, 0]*.7, V[m, 1]+.5+N[m, 1]*.7, V[m, 2]+.5+N[m, 2]*.7, S[0], S[1], S[2], 900.); o[m] = c if h == -1 or h == -2 else 0.
    return o
@njit(parallel=True, fastmath=True, cache=True)
def gather(D, I, n, P, N, L, SKY, R, GR, off):
    """light from everywhere but the sun itself, divided by pi. L: what every bit of skin sends back"""
    out = np.zeros((len(P), 3), np.float32); sh, sw = SKY.shape[0], SKY.shape[1]
    for m in prange(len(P)):
        nx, ny, nz = N[m, 0], N[m, 1], N[m, 2]; a = 0. if abs(ny) < .9 else 1.; tx, ty, tz = ny*0-nz*(1-a), nz*a-nx*0, nx*(1-a)-ny*a; l = np.sqrt(tx*tx+ty*ty+tz*tz)+1e-9; tx /= l; ty /= l; tz /= l; bx, by, bz = ny*tz-nz*ty, nz*tx-nx*tz, nx*ty-ny*tx; w = ((m*2654435761) & 1023)/1024.*6.2832; cw, sw_ = np.cos(w), np.sin(w); s0 = s1 = s2 = 0.
        px, py, pz = P[m, 0]+nx*off, P[m, 1]+ny*off, P[m, 2]+nz*off
        for r in range(len(R)):
            u, v, q = R[r, 0]*cw-R[r, 2]*sw_, R[r, 0]*sw_+R[r, 2]*cw, R[r, 1]; dx = tx*u+bx*v+nx*q; dy = ty*u+by*v+ny*q; dz = tz*u+bz*v+nz*q; h, t = shoot(D, I, n, px, py, pz, dx, dy, dz, 130.)
            if h >= 0: s0 += L[h, 0]; s1 += L[h, 1]; s2 += L[h, 2]
            elif h == -1: i = min(int(np.arcsin(min(max(dy, 0.), 1.))/1.5708*sh), sh-1); j = int((np.arctan2(dz, dx)/6.28319+.5)*sw) % sw; s0 += SKY[i, j, 0]; s1 += SKY[i, j, 1]; s2 += SKY[i, j, 2]
            elif h == -2: s0 += GR[0]; s1 += GR[1]; s2 += GR[2]
        out[m, 0] = s0/len(R); out[m, 1] = s1/len(R); out[m, 2] = s2/len(R)
    return out
def rays(n): i = np.arange(n)+.5; r = np.sqrt(i/n); a = i*2.399963; return np.stack([r*np.cos(a), np.sqrt(1-i/n), r*np.sin(a)], 1).astype('f4')          # crowded towards the normal, so every ray counts the same
def light(work):
    import glob; from build_ochra_sky import air, SUNE
    t0 = time.time(); say = lambda *a: print('%.0fs' % (time.time()-t0), *a, flush=True); g = VX; n = g['n']; D = voxels(n, g['x0'], g['y0'], g['z0'], g['s'], *ARGS); say('voxels'); I, V, N = skin(D, n); say('skin', len(V))
    e = (np.arange(24)+.5)/24*np.pi/2; a = ((np.arange(96)+.5)/96-.5)*2*np.pi; SKY = air(np.stack([np.cos(e)[:, None]*np.cos(a), np.repeat(np.sin(e)[:, None], 96, 1), np.cos(e)[:, None]*np.sin(a)], -1)).astype('f4'); B = o.bands(); W = V*g['s']+[g['x0']+g['s']/2, g['y0']+g['s']/2, g['z0']+g['s']/2]; sg = W[:, 1]+o.dip(W[:, 0], W[:, 2]); al = B[np.clip(((sg+60)/o.DS).astype(int), 0, len(B)-1)]; flat = np.clip((N[:, 1]-.72)/.16, 0, 1)[:, None]; al = (al*(1-flat)+np.array([.60, .355, .215])*flat).astype('f4')
    s = sunlit(D, I, n, V, N, SUN.astype('f8')); say('sun', s.mean()); GR = np.array([.40, .235, .16], 'f4'); direct = s[:, None]*SUNE.astype('f4')/np.pi; L = al*direct; C = V+.5
    for b, k in enumerate((40, 40, 40)): E = gather(D, I, n, C.astype('f4'), N, L, SKY, rays(k), GR, .75); L = al*(direct+E); say('bounce', b, E.mean(0))
    # what nobody on the road can see needs no detail; then every vertex that is left looks round it
    RP = ((P[::9]+o.UP[::9]*7-[g['x0'], g['y0'], g['z0']])/g['s']).astype('f4'); cut = np.zeros(4, int)
    R = rays(110); F = sorted(glob.glob(work+'/*_*_*.npz')); far = 0
    for q, fn in enumerate(F):
        z = np.load(fn); d = dict(z)
        for l, far_ in ((0, 430.), (1, 1050.)):
            v, nn, f, a = d[f'v{l}'], d[f'n{l}'], d[f'f{l}'], d[f'a{l}']; s_ = seen_by(D, I, n, ((v-[g['x0'], g['y0'], g['z0']])/g['s']).astype('f4'), nn.astype('f4'), RP, far_/g['s']); cut[l*2] += len(f)
            if not s_.all(): k_ = coarser(v, f, s_, (1.3, 2.6)[l]*float(fn.split('_')[-1][:-4])/CELLS); u, i_ = np.unique(k_, return_inverse=True); d[f'v{l}'], d[f'n{l}'], d[f'a{l}'], d[f'f{l}'] = v[u], nn[u], a[u], i_.reshape(-1, 3).astype('i4')
            cut[l*2+1] += len(d[f'f{l}'])
        for l in range(3):
            v, nn = d[f'v{l}'], d[f'n{l}'].astype('f4'); pv = ((v-[g['x0'], g['y0'], g['z0']])/g['s']).astype('f4'); d[f'e{l}'] = gather(D, I, n, pv, nn, L, SKY, R, GR, .72); d[f's{l}'] = np.ones(len(v), 'f4')
        size = int(fn.split('_')[-1][:-4]); mx = d['v0'].max(0); mn = d['v0'].min(0)
        if size >= 512 or mn[0] < g['x0']+60 or mx[0] > g['x0']+n[0]*g['s']-60:                                   # beyond the coarse copy the sun is looked for in the land itself
            for l in range(3): d[f's{l}'] = farsun(d[f'v{l}'].astype('f8'), d[f'n{l}'].astype('f8'), SUN, *ARGS); far += 1
        np.savez(fn.replace('.npz', '.lit.npz').replace(work, work+'/lit'), **d)
        if q % 100 == 0: say(q, '/', len(F))
    # and what reaches the road and whoever is on it
    i = np.arange(0, o.N, 4); p = P[i]+o.UP[i]*2.2; pv = ((p-[g['x0'], g['y0'], g['z0']])/g['s']).astype('f4'); E = [gather(D, I, n, pv, (o.UP[i]*u+o.R_[i]*r).astype('f4'), L, SKY, rays(400), GR, .2) for u, r in ((1, 0), (.2, .98), (.2, -.98))]; sv = np.array([np.mean([shoot(D, I, n, *(((P[k]+o.UP[k]*3+o.R_[k]*u-[g['x0'], g['y0'], g['z0']])/g['s'])), *SUN, 900.)[0] < 0 for u in (-8, 0, 8)]) for k in i]); np.savez(work+'/lit/road.npz', up=E[0], r=E[1], l=E[2], sun=sv); say('done, far', far, 'triangles before and after', cut)
@njit(parallel=True, fastmath=True, cache=True)
def seen_by(D, I, n, P, N, R, far):
    """is there a place on the road, no further than far, that this vertex can be seen from?"""
    out = np.zeros(len(P), np.uint8)
    for m in prange(len(P)):
        px, py, pz = P[m, 0]+N[m, 0]*.9, P[m, 1]+N[m, 1]*.9, P[m, 2]+N[m, 2]*.9
        for k in range(len(R)):
            dx, dy, dz = R[k, 0]-px, R[k, 1]-py, R[k, 2]-pz; l = np.sqrt(dx*dx+dy*dy+dz*dz)
            if l > far or dx*N[m, 0]+dy*N[m, 1]+dz*N[m, 2] < -.25*l: continue
            if l < 3: out[m] = 1; break
            dx /= l; dy /= l; dz /= l; t = .6; ok = 1
            while t < l-1.2:
                i, j, q = int(px+dx*t), int(py+dy*t), int(pz+dz*t)
                if i < 0 or q < 0 or j < 0 or i >= n[0] or q >= n[2] or j >= n[1]: break
                e = D[i, j, q]
                if e < -3: ok = 0; break
                t += max(.7, e*.5/7.*.86)
            if ok: out[m] = 1; break
    return out
def coarser(v, f, keep, err):
    import meshoptimizer as mo, ctypes as c; from meshoptimizer._loader import lib
    q = lib.meshopt_simplifyWithAttributes; ui, fl, sz = c.POINTER(c.c_uint), c.POINTER(c.c_float), c.c_size_t; q.argtypes = [ui, ui, sz, fl, sz, sz, fl, sz, fl, sz, c.POINTER(c.c_ubyte), sz, c.c_float, c.c_uint, fl]; q.restype = sz                     # the binding forgets to say so
    x = np.ascontiguousarray(f, 'u4').ravel(); near = np.zeros(len(v), 'u1'); t = keep[f].any(1); near[f[t].ravel()] = 1; out = np.zeros_like(x); k = mo.simplify_with_attributes(out, x, np.ascontiguousarray(v, 'f4'), np.zeros((len(v), 1), 'f4'), np.zeros(1, 'f4'), vertex_lock=near, target_index_count=36, target_error=float(err), options=mo.SIMPLIFY_ERROR_ABSOLUTE | mo.SIMPLIFY_LOCK_BORDER); return out[:k].reshape(-1, 3)
@njit(parallel=True, fastmath=True, cache=True)
def farsun(V, N, S, A1, A2, RD, CST, CLS, RF, K, GP, ER, MS):
    o_ = np.zeros(len(V), np.float32)
    for m in prange(len(V)):
        c = N[m, 0]*S[0]+N[m, 1]*S[1]+N[m, 2]*S[2]; h = 1.
        if c <= 0: continue
        t = 9.
        for _ in range(70):
            y = V[m, 1]+N[m, 1]*4+S[1]*t
            if y > 640: break
            q = field(V[m, 0]+N[m, 0]*4+S[0]*t, y, V[m, 2]+N[m, 2]*4+S[2]*t, A1, A2, RD, CST, CLS, RF, K, GP, ER, MS, 0.)[0]; h = min(h, max(0., .5+14*q/t))
            if h < .02: break
            t += max(q*.8, 5+.02*t)
        o_[m] = h
    return o_
@njit(fastmath=True, cache=True)
def probe(p, d, far, A1, A2, RD, CST, CLS, RF, K, GP, ER, MS):
    """how far from p in direction d the rock begins"""
    t = 0.
    for _ in range(240):
        q = field(p[0]+d[0]*t, p[1]+d[1]*t, p[2]+d[2]*t, A1, A2, RD, CST, CLS, RF, K, GP, ER, MS, 1.)[0]
        if q < .12: return t
        t += max(q*.7, .15)
        if t > far: return far
    return t
@njit(parallel=True, fastmath=True, cache=True)
def lit_by(V, N, LP, LD, LC, D, n, x0, y0, z0, s):
    """what the lamps send straight to every vertex, over pi. LD: where a lamp looks (nothing: all round)"""
    out = np.zeros((len(V), 3), np.float32)
    for m in prange(len(V)):
        for k in range(len(LP)):
            dx, dy, dz = LP[k, 0]-V[m, 0], LP[k, 1]-V[m, 1], LP[k, 2]-V[m, 2]; r2 = dx*dx+dy*dy+dz*dz
            if r2 > 8100.: continue
            r = np.sqrt(r2)+1e-6; dx /= r; dy /= r; dz /= r; c = dx*N[m, 0]+dy*N[m, 1]+dz*N[m, 2]
            if c <= 0: continue
            w = LD[k, 0]*LD[k, 0]+LD[k, 1]*LD[k, 1]+LD[k, 2]*LD[k, 2]
            if w > .1: w = max(0., -(dx*LD[k, 0]+dy*LD[k, 1]+dz*LD[k, 2]))**2.2
            else: w = 1.
            if w < .004: continue
            t = 9.; ok = 1
            while t < r-9.:                                                                                      # is there rock between them?
                i, j, q = int((V[m, 0]+dx*t-x0)/s), int((V[m, 1]+dy*t-y0)/s), int((V[m, 2]+dz*t-z0)/s)
                if i < 0 or q < 0 or j < 0 or i >= n[0] or q >= n[2] or j >= n[1]: break
                e = D[i, j, q]
                if e < -4: ok = 0; break
                t += max(4., e*.45)
            if not ok: continue
            w *= c/(r2+6.)*max(0., 1-r2/8100.)**2; out[m, 0] += LC[k, 0]*w; out[m, 1] += LC[k, 1]*w; out[m, 2] += LC[k, 2]*w
    return out
def fittings():
    """uplights along the slot and the fissure, crystals in the cave. Written to assets/ochra/props.json, which the game builds them from"""
    R = np.random.default_rng(5); M = o.M; at = lambda s: int(round(s/o.STEP)) % o.N; lamps, cr = [], []
    def lamp(s, sd, k): i = at(s); q = o.P[i]+o.R_[i]*sd*(o.HW[i]+1.5)+o.UP[i]*1.25; d = o.UP[i]*.86+o.R_[i]*sd*.42+o.TAN[i]*.28; lamps.append([*q, *(d/np.linalg.norm(d)), k, sd, s])
    for k, s in enumerate(np.arange(M['throat']+70, M['window']+40, 46.)): lamp(s, 1 if k % 2 else -1, .62 if M['lantern']+20 < s < M['window']-40 else 1.)
    for s in np.arange(M['chim']+16, M['top']-20, 52.): lamp(s, 1, .9); lamp(s, -1, .9)
    s0, s1 = M['geode']+64, M['geode1']+36; C = []; deep = lambda q, k: field(*q, *ARGS, 1.)[0] < -k
    for tries in range(16000):
        if len(cr) >= 760: break
        s = R.uniform(s0, s1); i = at(s); a = R.uniform(-2.55, 2.55); c = o.P[i]+o.UP[i]*8; t = R.normal(0, .35); d = o.R_[i]*np.sin(a)+o.UP[i]*np.cos(a)+o.TAN[i]*t; d /= np.linalg.norm(d); h = probe(c, d, 160., *ARGS)
        if h > 150 or h < 9: continue
        w = c+d*h; g = np.array([field(*(w+e), *ARGS, 1.)[0]-field(*(w-e), *ARGS, 1.)[0] for e in np.eye(3)*1.5]); g /= np.linalg.norm(g); mid = M['geode']+130 < s < M['geode1']-40; big = len(cr) < 70 and mid; z = R.uniform(12, 23) if big else R.uniform(2.2, 4.2)*R.choice([1, 1, 1.9])*(1 if mid else .7)
        # they grow in colonies: small ones crowd round the feet of big ones
        near = min((np.linalg.norm(w-q)/zz for q, zz in C[:70]), default=9)
        if len(cr) >= 70 and near > 1.1 and R.random() < .72: continue
        if any(np.linalg.norm(w-q) < (z+zz)*.27 for q, zz in C) or not deep(w-g*4., 2.): continue
        # nothing may reach the road or the air above it that craft use
        ax = g+R.normal(0, .32, 3)*(1 if big else .5); ax /= np.linalg.norm(ax); e = w+ax*z*1.15; T_ = np.linspace(0, 1, 9)[:, None]; pts = w*(1-T_)+e*T_; j = np.arange(i-60, i+61) % o.N; v = pts[:, None]-o.P[j][None]; hgt = (v*o.UP[j]).sum(-1); lat = np.abs((v*o.R_[j]).sum(-1)); lon = np.abs((v*o.TAN[j]).sum(-1)); hit = (lon < 14) & (lat < o.HW[j]+5+z*.2) & (hgt < 26) & (hgt > -4)
        if hit.any(): continue
        C.append((w, z)); q = (s-s0)/(s1-s0); cr.append([*w, *ax, z, float(np.clip(q*1.05+R.normal(0, .12), 0, 1)), round(float(R.random()), 3)])
    # and a few have grown right across, from wall to wall, over the road
    beams = []
    for s in np.linspace(s0+75, s1-165, 13):
        for _ in range(60):
            i = at(s+R.uniform(-9, 9)); c = o.P[i]+o.UP[i]*R.uniform(22, 56); e = R.choice([-1, 1]); d = o.R_[i]*e+o.UP[i]*R.uniform(-.10, .75)+o.TAN[i]*R.normal(0, .45); d /= np.linalg.norm(d); a, b = probe(c, d, 160., *ARGS), probe(c, -d, 160., *ARGS)
            if a > 120 or b > 120 or not 34 < a+b < 138: continue
            A_, B_ = c+d*(a+2.5), c-d*(b+2.5)
            if not (deep(c+d*(a+11), 3.) and deep(c-d*(b+11), 3.)) or any(np.hypot(q[0]-WELL[0], q[2]-WELL[1]) < 290 or np.linalg.norm(q-o.P[at(M['geode1']+60)]) < 95 for q in (c+d*(a+7), c-d*(b+7))): continue                                            # both ends must be lost in rock, not come out on the far side of it
            T_ = np.linspace(0, 1, 33)[:, None]; pts = A_*(1-T_)+B_*T_; j = np.arange(i-60, i+61) % o.N; v = pts[:, None]-o.P[j][None]; hgt = (v*o.UP[j]).sum(-1); lat = np.abs((v*o.R_[j]).sum(-1)); lon = np.abs((v*o.TAN[j]).sum(-1))
            if ((lon < 14) & (lat < o.HW[j]+7) & (hgt < 17.5) & (hgt > -6)).any(): continue
            hu = float(np.clip((s-s0)/(s1-s0)+R.normal(0, .05), 0, 1)); wd = R.uniform(1.9, 4.0)
            for w_, dd in ((c+d*a, d), (c-d*b, -d)):                                                              # where one is rooted, others crowd round it
                x_ = np.cross(dd, [.3, .8, .5]); x_ /= np.linalg.norm(x_); y_ = np.cross(dd, x_)
                for n_ in range(5):
                    an = n_*1.257+R.uniform(0, .6); q_ = w_-dd*9+(x_*np.cos(an)+y_*np.sin(an))*wd*R.uniform(1.4, 3.2); k_ = probe(q_, dd, 40., *ARGS)
                    if k_ > 30 or k_ < 1 or not deep(q_+dd*(k_+4.), 2.): continue
                    ax = -dd+(x_*np.cos(an)+y_*np.sin(an))*R.uniform(.1, .6); ax /= np.linalg.norm(ax); cr.append([*(q_+dd*k_), *ax, wd*R.uniform(1.5, 3.4), float(np.clip(hu+R.normal(0, .08), 0, 1)), round(float(R.random()), 3)])
            beams.append([*(A_+d*7), *(B_-d*7), wd, hu, round(float(R.random()), 3)]); break
    # daylight in the Lantern: mirrors stand along the rim and throw the sun down through whatever is open above. Each bar: where it comes in, where it lands, half-width, strength
    rays, up, Q = [], np.array([0, 1., 0]), np.random.default_rng(77)
    for n_, s in enumerate(np.arange(M['lantern']-150, M['window']-60, 46.)):
        best = None
        for _ in range(420):
            i = at(s+Q.uniform(-8, 8)); u = Q.uniform(-11, 11) if n_ % 2 else Q.choice([-1, 1])*Q.uniform(17, 34); p = o.P[i]+o.R_[i]*u+up*6.
            if field(*p, *ARGS, 1.)[0] < 1.5: continue
            f = p+up*0.; h = probe(p, -up, 90., *ARGS); f = p-up*min(h, 6. if abs(u) < o.HW[i] else 90.); d = up+o.R_[i]*Q.normal(0, .20)+o.TAN[i]*Q.normal(0, .13); d /= np.linalg.norm(d)
            if probe(f+d*7, d, 420., *ARGS) < 400: continue
            x = np.cross(d, [1., 0, 0]); x /= np.linalg.norm(x); y = np.cross(d, x); w = 0
            for r in (1.3, 2.0, 2.7):
                if min(probe(f+d*9+(x*np.cos(a)+y*np.sin(a))*r, d, 260., *ARGS) for a in np.arange(6)*1.047) < 250: break
                w = r
            sc = w+abs(d[1]-1)*9+Q.uniform(0, .5)
            if w and (best is None or sc > best[0]): best = (sc, f, d, w)
        if best: _, f, d, w = best; rays.append([*(f+d*(150+Q.uniform(-10, 40))), *f, w, float(Q.uniform(.7, 1.15))])
    print('bars of light', len(rays))
    json.dump(dict(rays=[[round(float(x), 2) for x in q] for q in rays], beams=[[round(float(x), 2) for x in q] for q in beams], lamps=[[round(float(x), 3) for x in q] for q in lamps], crystals=[[round(float(x), 3) for x in q] for q in cr]), open(os.path.join(o.ROOT, 'assets/ochra/props.json'), 'w'), separators=(',', ':')); print('lamps', len(lamps), 'crystals', len(cr), 'beams', len(beams)); return lamps, rays, cr+[[*(np.array(q[:3])*(1-k)+np.array(q[3:6])*k), 0, 0, 0, 7., q[7], 0] for q in beams for k in (.2, .5, .8)]
def ground(x, z, top=645.): return top-probe(np.array([x, top, z], 'f8'), np.array([0., -1., 0.]), 700., *ARGS)
def rock(seed, n=44):
    """a block that broke along its beds and joints and has been lying in the wind since"""
    from skimage.measure import marching_cubes
    R = np.random.default_rng(seed); g = np.linspace(-1.25, 1.25, n); X = np.stack(np.meshgrid(g, g, g, indexing='ij'), -1); size = np.array([[1, .62, .8], [1, .45, .9], [.9, .85, .8], [1, .7, .6], [1, .35, .7], [.8, .9, .7]][seed % 6]); d = np.full(X.shape[:3], -9.); k = .10
    for i in range(13):
        v = R.normal(size=3)*(1, .7, 1) if i > 5 else np.eye(3)[i//2]*(1 if i % 2 else -1)+R.normal(0, .13, 3); v /= np.linalg.norm(v); h = np.linalg.norm(v*size)*(.80 if i > 5 else .84)*R.uniform(.88, 1.04); q = X@v-h; d = np.logaddexp(d/k, q/k)*k
    y = X[..., 1]*7+R.uniform(0, 9)+X[..., 0]*.7; d += .030*np.abs(np.sin(y))**.5-.015+.028*np.sin(X[..., 0]*5+seed)*np.sin(X[..., 2]*4.3+seed*2)*np.sin(X[..., 1]*4+1)+.012*np.sin(X[..., 0]*13+X[..., 1]*9)*np.sin(X[..., 2]*12+seed)
    v, f, nn, _ = marching_cubes(d, 0); v = v/(n-1)*2.5-1.25; nn = -nn if (nn*(v-v.mean(0))).sum(1).mean() < 0 else nn; q = np.cross(v[f[:, 1]]-v[f[:, 0]], v[f[:, 2]]-v[f[:, 0]]); f = f if (q*nn[f[:, 0]]).sum() > 0 else f[:, ::-1]; out = []
    for tri, er in ((620, .03), (170, .07), (44, .2)): a, b = simplify(v, f, er, False, tri/len(f)); from_ = np.array([np.argmin(((v-p_)**2).sum(1)) for p_ in a]); out.append((a, nn[from_], b))
    return out
def dress(work):
    """boulders, legs under the road, and the ground under everything else that stands: into props.json, rock shapes into mesh/rocks.bin"""
    import glob, meshpack; from scipy.spatial import cKDTree
    OUT = os.path.join(o.ROOT, 'assets/ochra'); pr = json.load(open(OUT+'/props.json')); R = np.random.default_rng(11); M = o.M; t0 = time.time(); at = lambda s: int(round(s/o.STEP)) % o.N; r1 = lambda q, n=1: np.round(np.asarray(q, 'f8'), n).tolist()
    # ---- stones, on real corners of the finest meshes, most of them at the foot of something steep
    tr = cKDTree(P); X, NN, E, S = [], [], [], []
    for fn in glob.glob(work+'/lit/*_*_*.npz'):
        if int(os.path.basename(fn).split('_')[2].split('.')[0]) > 256: continue
        z = np.load(fn); X.append(z['v0']); NN.append(z['n0']); E.append(np.clip((lift(z['e0'])+z['p0'])*(.3+.7*z['a0'][:, 1:2]), 0, 1.6)); S.append(np.c_[z['a0'][:, 0], z['s0']])
    X, NN, E, S = [np.concatenate(q) for q in (X, NN, E, S)]; d, i = tr.query(X); up = o.UP[i]; dl = X-P[i]; h = (dl*up).sum(1); lat = np.abs((dl*o.R_[i]).sum(1)); steep = cKDTree(X[(NN[:, 1] < .45)][::3]); b, j = steep.query(X, distance_upper_bound=40.); s_ = np.where(np.isfinite(b), steep.data[np.minimum(j, steep.n-1), 1]-X[:, 1], -99); foot = np.where(s_ > 1.5, np.exp(-b/11.), 0)
    ok = (NN[:, 1] > .64) & (d < 330) & ((lat > o.HW[i]+4.2) | (h < -12)); g = 1/(1+(d/90.)**2); w = np.where(ok, (.030+foot*1.6+.16*(np.sin(X[:, 0]*.043)*np.sin(X[:, 2]*.037+1) > .62))*g*(1-.75*S[:, 0]*(foot < .2)), 0); storm = (i*o.STEP > M['storm']-200) & (i*o.STEP < M['pipe0']+60); w = np.where(storm, w*.5, w); w = np.where((i*o.STEP > M['geode']+70) & (i*o.STEP < M['geode1']+10) & (d < 80), 0, w)     # none of the desert's red in the cave
    out = []; used = {}
    for want, lo, hi, a in ((3300, 1.1, 9.5, 2.2), (4200, .28, 1.1, 2.0)):
        ww = w*(np.exp(-d/45.) if hi < 2 else 1); k = R.choice(len(X), size=min(want*3, int((ww > 0).sum())), replace=False, p=ww/ww.sum()); m = 0
        for q in k:
            if m >= want: break
            u = R.random(); z = (lo**(1-a)+u*(hi**(1-a)-lo**(1-a)))**(1/(1-a)); z = min(z, max(.3, (lat[q]-o.HW[i[q]]-3.0)*.62) if h[q] > -8 else 99); c = (int(X[q, 0]//6), int(X[q, 2]//6))
            if any(((X[q]-p_)**2).sum() < ((z+zz)*.7)**2 for a_ in (-1, 0, 1) for b_ in (-1, 0, 1) for p_, zz in used.get((c[0]+a_, c[1]+b_), ())): continue
            used.setdefault(c, []).append((X[q], z)); e = (np.sqrt(E[q]/1.6)*255).astype(int); n = NN[q]; out.append([*r1(X[q]-n*z*R.uniform(.10, .38)), round(z, 2), int(R.integers(6)), int(R.integers(256)), *(int(v*100) for v in (n[0], n[2])), int(e[0])*65536+int(e[1])*256+int(e[2]), int(round(i[q]*o.STEP))]); m += 1
    out.sort(key=lambda q: q[-1]); pr['stones'] = [v for q in out for v in q]; print('stones', len(out), '%.0fs' % (time.time()-t0))
    # ---- what holds the road up: straight down from both sides of the girder, if there is air below it
    legs = []; skip = [(M['throat']-30, M['window']+60), (T_[0]-6, T_[3]+6), (M['geode']-40, M['geode1']+120), (M['chim']-10, M['top']+30)]
    for s in np.arange(20, o.L-10, 64.):
        if any(a < s < b for a, b in skip) or any(g_[0]-12 < s < g_[1]+12 for g_ in o.T['gaps']): continue
        i = at(s); f = []
        if o.UP[i][1] < .72: continue
        well = M['well0']-10 < s < M['geode']
        for sd in (-1, 1):
            q = o.P[i]+o.R_[i]*sd*o.HW[i]*.50-o.UP[i]*4.2; sp = np.array([o.R_[i][0], 0, o.R_[i][2]])*sd*.10; dn = np.array([0, -1., 0])+sp; dn /= np.linalg.norm(dn); h = probe(q-o.UP[i]*.1, dn, 260., *ARGS); f.append((q, q+dn*(h+1.2), h))
        if max(f[0][2], f[1][2]) > 3.5 and max(f[0][2], f[1][2]) < 150 and not well: legs.append([round(float(s), 1)]+[v for a in f for v in r1(np.r_[a[0], a[1]])])
    pr['legs'] = legs; br = []
    for s in np.arange(M['well0']+10, M['geode']+30, 30.):                                                                           # in the sinkhole the wall itself carries it
        i = at(s); sd = max((-1, 1), key=lambda e: np.hypot(*(o.P[i]+o.R_[i]*e*10-np.array([WELL[0], 0, WELL[1]]))[[0, 2]])); a = o.P[i]+o.R_[i]*sd*(o.HW[i]*.55)-o.UP[i]*3.9; out_ = np.array([o.P[i][0]-WELL[0], 0, o.P[i][2]-WELL[1]]); out_ /= np.linalg.norm(out_); d1 = out_*.8+np.array([0, -.6, 0]); h1 = probe(a, d1, 120., *ARGS); a2 = o.P[i]+o.R_[i]*sd*(o.HW[i]+.4)-o.UP[i]*2.4; h2 = probe(a2, out_, 120., *ARGS)
        if h1 < 100 and h2 < 100: br.append([round(float(s), 1), *r1(a), *r1(a+d1*(h1+1.5)), *r1(a2), *r1(a2+out_*(h2+1.5))])
    pr['brackets'] = br; tl = []
    for s in np.arange(T_[0]+40, T_[3]-30, 88.):                                                                                      # trestles under the pipe
        i = at(s); c = o.P[i]-o.UP[i]*16; f = []
        for a, b in ((-1, -1), (-1, 1), (1, -1), (1, 1)): x, z = (c+o.R_[i]*a*13+o.TAN[i]*b*9)[[0, 2]]; f.append([x, c[1]-20-probe(np.array([x, c[1]-20, z]), np.array([0, -1., 0]), 420., *ARGS)-1., z])
        tl.append([round(float(s), 1), *r1(np.array(f).ravel())])
    pr['trestles'] = tl; print('legs', len(legs), 'brackets', len(br), 'trestles', len(tl))
    # ---- mirrors and their tower, sails, stranded ships, the intake in the well, sand running over edges
    H0 = np.array([800., -1750.]); hel = []
    for ring in range(17):
        q = 62+ring*19.5+ring*ring*.42; n = int(q*2*np.pi/15.5)
        for k in range(n):
            a = (k+.5*(ring % 2))/n*2*np.pi; x, z = H0+q*np.array([np.cos(a), np.sin(a)]); y = ground(x, z, 420.)
            if R.random() < .965 and y < 345: hel.append(r1([x, y, z]))
    pr['helio'] = dict(tower=r1([H0[0], ground(*H0, 420.), H0[1]]), at=[v for q in hel for v in q]); sails = []
    for s, u, h in [(s, u, h) for k, s in enumerate(np.arange(120, 1420, 62.)) for u, h in ((-(34+9*(k % 3)), 44+7*((k*7) % 5)),)]+[(s, 26., 34+5*(k % 3)) for k, s in enumerate(np.arange(700, 1330, 126.))]+[(s, -(30+12*(k % 2)), 40+6*(k % 3)) for k, s in enumerate(np.arange(14600, 15640, 104.))]:
        i = at(s); x, z = (o.P[i]+o.R_[i]*u)[[0, 2]]
        for _ in range(12):                                                                                                          # the foot of the sail points down wind, which on some stretches is across the road: then it stands further out
            room = 99
            for ex, ez in ((-.86*.47, .5*.47), (0, 0), (.086-.5*.26, -.05-.86*.26), (.086+.5*.26, -.05+.86*.26)):                         # end of the boom, mast, and where its two stays are pegged
                e = np.array([x+ex*h, z+ez*h]); a_ = max(0, i-30); near = o.P[a_:i+30]; j = a_+int(np.argmin(np.hypot(near[:, 0]-e[0], near[:, 2]-e[1]))); room = min(room, np.sign(u)*(np.array([e[0]-o.P[j][0], 0, e[1]-o.P[j][2]])@o.R_[j])-o.HW[j])
            if room > 4: break
            x += np.sign(u)*o.R_[i][0]*(4.5-room); z += np.sign(u)*o.R_[i][2]*(4.5-room)
        y = ground(x, z)
        if abs(y-o.P[i][1]) < 26: sails.append([*r1([x, y, z]), h, *r1(o.TAN[i][[0, 2]], 3)])
    pr['sails'] = sails; pr['hulls'] = [[x, round(float(ground(x, z, 460.)), 1), z, yaw, L_, lean] for x, z, yaw, L_, lean in ((902., -4268., .33, 212., .20), (-585., -2790., .55, 188., .20), (-400., -4395., 1.75, 164., -.30), (150., -3900., 2.6, 120., .42), (-1230., -3330., .2, 150., -.16))]; pr['well'] = r1([WELL[0], ground(WELL[0], WELL[1]), WELL[1]]); falls = []
    def lip(x, z, dx, dz, far, w):
        """walk from (x,z) until the ground falls away"""
        y0 = ground(x, z)
        for k in np.arange(0, far, 1.):
            y = ground(x+dx*k, z+dz*k)
            if y0-y > 24: e = np.array([x+dx*(k+1.4), z+dz*(k+1.4)]); falls.append(r1([e[0], y0+.4, e[1], dx, dz, ground(e[0]+dx*3, e[1]+dz*3), w], 2)); return
            y0 = min(y0+2, y)
    for a, w in ((.35, 7), (1.15, 4), (2.2, 9), (2.75, 4), (3.75, 6), (4.6, 8), (5.6, 5)): lip(WELL[0]+np.cos(a)*300, WELL[1]+np.sin(a)*300, -np.cos(a), -np.sin(a), 130, w)
    for z, w in ((-330., 9), (-372., 5), (-150., 8), (-96., 4)): lip(1880., z, 1., 0., 220, w)
    pr['falls'] = falls; k = []
    for s, sd, h, w in ((1990, 1, 44, 2.6), (2520, -1, 52, 2.0), (2790, 1, 40, 2.4), (3080, -1, 55, 2.2), (3330, 1, 60, 3.4), (3470, -1, 62, 2.6), (3590, 1, 58, 2.0), (14040, 1, 70, 2.4)): i = at(s); q = o.P[i]+o.R_[i]*sd*(o.HW[i]+5.2); y = q[1]+h; k.append(r1([q[0], y, q[2], *(-o.R_[i][[0, 2]]*sd), ground(q[0], q[2], q[1]+6), w], 2))
    pr['threads'] = k; ribs = []
    for n_, s in enumerate(np.arange(M['ribs']+24, 5470, 25.)):
        i = at(s); f = []
        for sd in (-1, 1): x, z = (o.P[i]+o.R_[i]*sd*(o.HW[i]+15+5*np.sin(n_*.5)))[[0, 2]]; f += r1([x, ground(x, z, o.P[i][1]+40), z])
        ribs.append([round(float(s), 1), *f])
    pr['ribs'] = ribs; B, metas, off = [], [], 0
    for k_ in range(6):
        for a, n_, f in rock(k_): m, b_ = meshpack.encode(a.astype('f4'), n_.astype('f4'), f, np.zeros((len(a), 5), 'f4')); m['len'] = len(b_); del m['raw']; m['off'] = off; off += len(b_); B.append(b_); metas.append(m)
    pr['rocks'] = [metas[i*3:i*3+3] for i in range(6)]; open(OUT+'/mesh/rocks.bin', 'wb').write(b''.join(B)); json.dump(pr, open(OUT+'/props.json', 'w'), separators=(',', ':')); print('sails', len(sails), 'mirrors', len(hel), 'falls', [q[1]-q[5] for q in falls], 'ribs', len(ribs), 'rocks.bin', off//1000, 'kB', 'props', os.path.getsize(OUT+'/props.json')//1000, 'kB', '%.0fs' % (time.time()-t0))
def hue(q):
    """the cave goes from sea-ice blue through violet to rose as one drives through it"""
    K_ = np.array([[.10, .62, .95], [.22, .42, 1.], [.62, .30, 1.], [1., .42, .62]]); x = q*3; i = min(int(x), 2); return K_[i]*(1-x+i)+K_[i+1]*(x-i)
def lamps(work):
    """their light, and once round by way of the rock: arrays p0 p1 p2 beside the daylight"""
    import glob; from scipy.spatial import cKDTree; M_ = o.M
    t0 = time.time(); say = lambda *a: print('%.0fs' % (time.time()-t0), *a, flush=True); L, Y, C = fittings(); g = VX; n = g['n']; org = np.array([g['x0'], g['y0'], g['z0']]); D = voxels(n, g['x0'], g['y0'], g['z0'], g['s'], *ARGS); I, V, N = skin(D, n); say('land')
    LP = np.array([q[:3] for q in L]+[np.array(q[3:6])+(np.array(q[:3])-q[3:6])*.045 for q in Y]+[np.array(c[:3])+np.array(c[3:6])*c[6]*.45 for c in C]); LD = np.array([q[3:6] for q in L]+[[0, 0, 0]]*(len(C)+len(Y))); LC = np.array([np.array([1., .66, .36])*34*q[6] for q in L]+[np.array([1., .74, .48])*21*q[6]**1.3*q[7] for q in Y]+[(hue(c[7])*.72+.28*np.array([.55, .5, .62]))*1.5*c[6]**1.15 for c in C]).astype('f8')
    W = V*g['s']+org+g['s']/2; tr = cKDTree(LP); k = tr.query(W, distance_upper_bound=90.)[0] < 90; w = W[k]; sg = w[:, 1]+o.dip(w[:, 0], w[:, 2]); B = o.bands(); al = B[np.clip(((sg+60)/o.DS).astype(int), 0, len(B)-1)]; ci = np.arange(int((M_['geode']+80)/o.STEP), int((M_['geode1']+20)/o.STEP), 4); dc = cKDTree(o.P[ci]).query(w)[0]; dr = (np.clip((112-dc)/26, 0, 1)*.85)[:, None]; al = al*(1-dr)+np.array([.44, .41, .47])*dr; S_ = np.zeros((len(W), 3), 'f4'); a_ = (LP, LD, LC, D, n, *org, g['s']); S_[k] = al*lit_by(w+N[k]*3., N[k].astype('f8'), *a_); say('lamps on', int(k.sum()))
    Z = np.zeros((24, 96, 3), 'f4'); GR = np.zeros(3, 'f4'); near = 0; e2 = gather(D, I, n, (V[k]+.5).astype('f4'), N[k], S_, Z, rays(48), GR, .75); S2 = S_.copy(); S2[k] += al.astype('f4')*e2
    for fn in glob.glob(work+'/lit/*_*_*.npz'):
        d = dict(np.load(fn)); lo, hi = d['v0'].min(0), d['v0'].max(0); on = (np.linalg.norm(LP-np.clip(LP, lo, hi), axis=1) < 88).any(); near += on
        for l in range(3):
            v, nn = d[f'v{l}'], d[f'n{l}'].astype('f4'); d[f'p{l}'] = lit_by(v.astype('f8'), nn.astype('f8'), *a_)+gather(D, I, n, ((v-org)/g['s']).astype('f4'), nn, S2, Z, rays(64), GR, .72) if on else np.zeros((len(v), 3), 'f4')
        np.savez(fn, **d)
    i = np.arange(0, o.N, 4); p = P[i]+o.UP[i]*2.2; pv = ((p-org)/g['s']).astype('f4'); r = dict(np.load(work+'/lit/road.npz'))
    for q, u, v in (('up', 1, 0), ('r', .2, .98), ('l', .2, -.98)): m = o.UP[i]*u+o.R_[i]*v; r['p'+q] = lit_by(p, m, *a_)+gather(D, I, n, pv, m.astype('f4'), S2, Z, rays(300), GR, .2)
    np.savez(work+'/lit/road.npz', **r); say('done, tiles near lamps', near)
def lift(E):
    """an eye that has got used to the dark: what is dim is brought up, and a little of its colour goes"""
    l = E@np.array([.2126, .7152, .0722]); l = np.maximum(l, 1e-5)[:, None]; k = 1+3.4*np.exp(-l*17.); return (E*.80+l*.20*np.array([1.12, .97, 1.02]))*k
def suns(work):
    """does the sun reach a vertex? For every tile that was left to the sun map: past the edge of that map, the vertices have to know"""
    import glob; t0 = time.time(); k = 0
    for fn in glob.glob(work+'/lit/*_*_*.npz'):
        d = dict(np.load(fn))
        if not all((d[f's{l}'] == 1).all() for l in range(3)): continue
        for l in range(3): d[f's{l}'] = farsun(d[f'v{l}'].astype('f8'), d[f'n{l}'].astype('f8'), SUN, *ARGS)
        k += 1; np.savez(fn, **d)
        if k % 50 == 0: print('%.0fs' % (time.time()-t0), k, flush=True)
def pack(work):
    """land.json: one entry a tile, its three meshes; the light on the road. mesh/land.bin: what the title needs. mesh/land-near.bin: full detail for the rest of the lap, in the order the lap meets it"""
    import glob, meshpack; from scipy.spatial import cKDTree
    OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'assets', 'ochra'); os.makedirs(OUT+'/mesh', exist_ok=True); L = []; tr = cKDTree(P[::4]); LEN = o.L; F = glob.glob(work+'/lit/*_*_*.npz'); top = 1.6
    for fn in F:
        z = np.load(fn); size = int(os.path.basename(fn).split('_')[2].split('.')[0]); mid = (z['v0'].min(0)+z['v0'].max(0))/2; d, i = tr.query(z['v0'][::7]); k = d.argmin(); L.append((((i[k]*4*o.STEP-o.T['start']+2200) % LEN), fn, size, float(d[k])))
    L.sort(); A, B, meta, tot = [], [], [], [0, 0, 0]; offA = offB = 0
    for s, fn, size, d in L:
        z = np.load(fn); M = []
        for l in range(3):
            v, n, f, a, e, sun = [z[f'{k}{l}'] for k in 'vnfaes']; g = np.sqrt(np.clip((lift(e)+z[f'p{l}'])*(.30+.70*a[:, 1:2])/top, 0, 1)); m, b = meshpack.encode(v, n, f, np.c_[g, sun, .5+.5*a[:, 0]]); m['len'] = len(b); del m['raw']; tot[l] += len(b); late = l == 0 and not (s < 3300 and size <= 256)
            if late: m['late'] = 1; m['off'] = offB; B.append(b); offB += len(b)
            else: m['off'] = offA; A.append(b); offA += len(b)
            M.append(m)
        meta.append(dict(size=size, m=M))
    open(OUT+'/mesh/land.bin', 'wb').write(b''.join(A)); open(OUT+'/mesh/land-near.bin', 'wb').write(b''.join(B)); r = np.load(work+'/lit/road.npz'); q = lambda x: np.round(x, 3).tolist()
    json.dump(dict(top=top, tiles=meta, road=dict(up=q(lift(r['up'])+r['pup']), r=q(lift(r['r'])+r['pr']), l=q(lift(r['l'])+r['pl']), sun=q(r['sun']*((r['up'][:, 2]-.02)/(r['up'][:, 2].max()-.05) > .025)), sky=q(np.clip((r['up'][:, 2]-.02)/(r['up'][:, 2].max()-.05), .02, 1)))), open(OUT+'/land.json', 'w'), separators=(',', ':')); print('land.bin %.2f MB, land-near.bin %.2f MB, by level' % (offA/1e6, offB/1e6), [round(x/1e6, 2) for x in tot], 'json', os.path.getsize(OUT+'/land.json')//1000, 'kB')
if __name__ == '__main__':
    if sys.argv[1] == 'pack': pack(sys.argv[2])
    if sys.argv[1] == 'lamps': lamps(sys.argv[2])
    if sys.argv[1] == 'suns': suns(sys.argv[2])
    if sys.argv[1] == 'dress': dress(sys.argv[2])
    if sys.argv[1] == 'tiles': T = tiles(); print(len(T), np.unique([t[2] for t in T], return_counts=True))
    if sys.argv[1] == 'light': os.makedirs(sys.argv[2]+'/lit', exist_ok=True); light(sys.argv[2])
    if sys.argv[1] == 'mesh': mesh(sys.argv[2], int(sys.argv[3]), int(sys.argv[4]))
