"""blender -b --factory-startup -P tools/bl_ships.py -- <ship> <out.npz> [preview.png]
Hard-surface craft built from lofted, creased subdivision cages. Blender axes: +Y nose, +X right, +Z up (metres)."""
import bpy, bmesh, sys, math, time, numpy as np; T0 = time.time()
from mathutils import Vector, Matrix
A = sys.argv[sys.argv.index('--')+1:]; SHIP, OUT = A[0], A[1]; PRE = A[2] if len(A) > 2 else None
bpy.ops.wm.read_factory_settings(use_empty=True); COL = bpy.context.scene.collection
MATS = ['paint', 'carbon', 'metal', 'glass', 'hot', 'glow', 'dark', 'lampL', 'lampR', 'hover', 'x10', 'x11', 'x12', 'pad']; ML = {m: i for i, m in enumerate(MATS)}
mats = [bpy.data.materials.new(m) for m in MATS]
objs = []
def finish(name, bm, mat, sub=2, bevel=0, smooth=True, part=0, solid=0, mirror=False, auto=35):
    me = bpy.data.meshes.new(name); bmesh.ops.recalc_face_normals(bm, faces=bm.faces); bm.to_mesh(me); bm.free(); ob = bpy.data.objects.new(name, me); COL.objects.link(ob)
    for m in mats: me.materials.append(m)
    if isinstance(mat, str):
        for p in me.polygons: p.material_index = ML[mat]
    if solid: s = ob.modifiers.new('so', 'SOLIDIFY'); s.thickness = solid; s.offset = 0
    if bevel: b = ob.modifiers.new('b', 'BEVEL'); b.width = bevel; b.segments = 2; b.limit_method = 'ANGLE'; b.angle_limit = math.radians(30); b.harden_normals = False
    if sub: s = ob.modifiers.new('s', 'SUBSURF'); s.levels = s.render_levels = sub
    if mirror: m = ob.modifiers.new('m', 'MIRROR'); m.use_axis = (True, False, False); m.use_mirror_merge = False
    for p in me.polygons: p.use_smooth = smooth
    ob['part'] = part; ob['auto'] = auto; objs.append(ob); return ob
def loft(name, rings, mat='paint', cap=(True, True), crease=(), close=True, matfn=None, ends=0, rcrease=(), **k):
    """rings: list of point loops of equal length; crease: indices around the loop kept sharp"""
    bm = bmesh.new(); cl = bm.edges.layers.float.new('crease_edge'); V = [[bm.verts.new(p) for p in r] for r in rings]; n = len(rings[0]); m = n if close else n-1
    for i in range(len(V)-1):
        for j in range(m): f = bm.faces.new((V[i][j], V[i][(j+1) % n], V[i+1][(j+1) % n], V[i+1][j])); f.material_index = ML[matfn(i, j) if matfn else mat]
    for e, r in ((0, V[0]), (1, V[-1])):
        if cap[e] and close: f = bm.faces.new(r if e else r[::-1]); f.material_index = ML[mat]
    bm.edges.ensure_lookup_table()
    for j, w in crease:
        for i in range(len(V)-1): bm.edges.get((V[i][j], V[i+1][j]))[cl] = w
    for i, w in ([(0, ends), (len(V)-1, ends)] if ends else [])+list(rcrease):
        for j in range(m): bm.edges.get((V[i][j], V[i][(j+1) % n]))[cl] = w
    return finish(name, bm, None, **k)
def interp(tab, ys):
    t = np.array(tab, float); o = np.argsort(t[:, 0]); t = t[o]; from_ = t[:, 0]
    def h(c):                                                        # monotone-ish cubic
        d = np.gradient(t[:, c], from_); r = []
        for y in ys: i = int(np.clip(np.searchsorted(from_, y)-1, 0, len(t)-2)); H = from_[i+1]-from_[i]; u = (y-from_[i])/H; r.append((2*u**3-3*u*u+1)*t[i, c]+(u**3-2*u*u+u)*H*d[i]+(3*u*u-2*u**3)*t[i+1, c]+(u**3-u*u)*H*d[i+1])
        return r
    return np.array([h(c) for c in range(1, t.shape[1])]).T
def hull(name, tab, ys, crease_ch=.75, **k):
    """tab rows: y, ws, wc, zt, zs, zc, zb, wb  (shoulder/chine/bottom half widths and heights)"""
    R = []
    for y, (ws, wc, zt, zs, zc, zb, wb) in zip(ys, interp(tab, ys)): h = [(0, zt), (ws*.55, zt-(zt-zs)*.16), (ws, zs), ((ws+wc)/2+.02, (zs+zc)/2+.015), (wc, zc), (wb, zb), (wb*.5, zb-.005)]; R.append([Vector((x, y, z)) for x, z in h]+[Vector((0, y, zb-.005))]+[Vector((-x, y, z)) for x, z in h[1:][::-1]])
    n = len(R[0]); return loft(name, R, crease=[(4, crease_ch), (n-4, crease_ch), (5, .7), (n-5, .7), (2, .62), (n-2, .62)], **k)
def rrect(cx, cz, w, h, y, r=.35, rot=0, n=12, pw=6.0, rake=0):
    P = []
    for i in range(n): a = 2*math.pi*i/n+math.pi/n; c, s = math.cos(a), math.sin(a); q = (abs(c)**pw+abs(s)**pw)**(-1/pw); x, z = c*q*w, s*q*h; P.append(Vector((cx+x*math.cos(rot)-z*math.sin(rot), y+rake*z, cz+x*math.sin(rot)+z*math.cos(rot))))
    return P
def pod(name, tab, ys, cx, lean=0, mirror=True, lip=.05, depth=.9, rake=.9, cr=.62, **k):
    """nacelle: y, w, h, z, dx ; hollow intake at the front"""
    T = interp(tab, ys); Y1 = max(ys); Lh = (Y1-min(ys))*.45; rk = lambda y: rake*max(0, 1-(Y1-y)/Lh)**1.5; R = [rrect(cx+dx, z, w, h, y, rot=lean, rake=rk(y)) for y, (w, h, z, dx) in zip(ys, T)]; w, h, z, dx = T[-1] if ys[-1] > ys[0] else T[0]; y = max(ys); F = -1 if ys[-1] > ys[0] else 0
    if F == 0: R = R[::-1]; w, h, z, dx = T[0]
    ins = [rrect(cx+dx, z, w-lip, h-lip, y+.004, rot=lean, rake=rake), rrect(cx+dx, z, w-lip*1.5, h-lip*1.5, y-.07, rot=lean, rake=rake), rrect(cx+dx, z, w*.78, h*.78, y-depth*.5, rot=lean), rrect(cx+dx, z, w*.66, h*.66, y-depth, rot=lean)]
    n = len(R); return loft(name, R+ins, matfn=lambda i, j: 'dark' if i >= n+1 else 'carbon' if i >= n-2 else 'paint', crease=[(q, cr) for q in (1, 4, 7, 10)], rcrease=[(n-1, .9), (n, .9), (0, 1)], mirror=mirror, **k)
def wing(name, pts, th, mat='carbon', part=0, mirror=True, sub=2, camber=.0, matfn=None):
    """pts: spanwise list of (lead xyz, trail xyz); aerofoil section between"""
    R = []
    for (l, t) in pts:
        l, t = Vector(l), Vector(t); d = t-l; sp = Vector(pts[-1][0])-Vector(pts[0][0]); up = d.cross(sp).normalized(); c = d.length; tk = th*(c**.5)
        prof = [(0, 0), (.06, .55), (.30, 1.0), (.68, .62), (1, .06), (1, -.06), (.68, -.34), (.30, -.55), (.06, -.40)]; R.append([l+d*a+up*(b*tk*.5+camber*c*math.sin(a*math.pi)) for a, b in prof])
    return loft(name, R, mat=mat, matfn=matfn, crease=[(4, 1), (5, 1), (0, .8)], ends=1, part=part, mirror=mirror, sub=sub)
def lathe(name, prof, c, mat='metal', n=32, mirror=False, sub=1, matfn=None, tilt=0, sq=1., part=0):
    """prof: (r, dy) pairs revolved about Y"""
    R = [[Vector((c[0]+r*math.cos(2*math.pi*j/n), c[1]+dy, c[2]+r*sq*math.sin(2*math.pi*j/n))) for j in range(n)] for r, dy in prof]; return loft(name, R, mat=mat, matfn=matfn, cap=(False, False), sub=sub, mirror=mirror, part=part)
def nozzle(name, c, r, mirror=False, L=.62, sq=1.):
    # variable-area bell: turbine collar, overlapping petals inside and out, flame-holder and a glowing throat just proud of the hull's rear bulkhead
    lathe(name+'_ring', [(r*1.00, .30), (r*1.05, .18), (r*1.10, .02), (r*1.07, -.035), (r*1.0, .0), (r*.98, .2)], c, 'metal', mirror=mirror, sub=1, sq=sq)
    n = 18
    for k in range(n):
        a0, a1 = 2*math.pi*(k+.05)/n, 2*math.pi*(k+.95)/n; R = []
        for (rr, dy) in [(1.02, .02), (1.02, -L*.35), (.93, -L*.72), (.84, -L)]: R.append([Vector((c[0]+r*rr*q*math.cos(a), c[1]+dy, c[2]+r*rr*q*sq*math.sin(a))) for q, a in [(1, a0), (1.012, (a0+a1)/2), (1, a1), (.93, a1), (.93, a0)]])
        loft(f'{name}_p{k}', R, mat='hot', sub=0, mirror=mirror, smooth=True, auto=30)
    lathe(name+'_in', [(r*.80, -L*.86), (r*.88, -L*.5), (r*.90, -L*.3), (r*.72, -.12), (r*.70, -.05)], c, 'hot', mirror=mirror, sub=1, sq=sq); lathe(name+'_gl', [(r*.74, -.062), (r*.3, -.066), (.004, -.068)], c, 'glow', mirror=mirror, sub=0, sq=sq)
    lathe(name+'_pl', [(.004, -L*.70), (r*.10, -L*.6), (r*.22, -.18), (r*.24, -.05)], c, 'metal', n=20, mirror=mirror, sub=1, sq=sq); lathe(name+'_fh', [(r*.46, -.10), (r*.50, -.13), (r*.54, -.10)], c, 'metal', n=24, mirror=mirror, sub=0, sq=sq)
def box(name, c, s, mat='carbon', bevel=.012, rot=None, mirror=False, part=0, sub=0):
    bm = bmesh.new(); bmesh.ops.create_cube(bm, size=1); M = Matrix.Translation(c)@(rot.to_4x4() if rot else Matrix())@Matrix.Diagonal((*s, 1)); bmesh.ops.transform(bm, matrix=M, verts=bm.verts); 
    for f in bm.faces: f.material_index = ML[mat]
    return finish(name, bm, None, sub=sub, bevel=bevel, mirror=mirror, part=part)
E3 = lambda x=0, y=0, z=0: (Matrix.Rotation(math.radians(z), 3, 'Z')@Matrix.Rotation(math.radians(y), 3, 'Y')@Matrix.Rotation(math.radians(x), 3, 'X'))
L = lambda a, b, n: list(np.linspace(a, b, n))

def plate(name, half, z, th, mat='carbon', part=0):
    bm = bmesh.new(); P = [(x, y) for x, y in half]+[(-x, y) for x, y in half[::-1] if x > 1e-6]; f = bm.faces.new([bm.verts.new((x, y, z)) for x, y in P]); f.material_index = ML[mat]
    r = bmesh.ops.extrude_face_region(bm, geom=[f]); bmesh.ops.translate(bm, vec=(0, 0, th), verts=[v for v in r['geom'] if isinstance(v, bmesh.types.BMVert)])
    for q in bm.faces: q.material_index = ML[mat]
    return finish(name, bm, None, sub=0, bevel=.008, part=part)
def tube(name, a, b, r, mat='metal', n=10, mirror=True):
    a, b = Vector(a), Vector(b); d = (b-a).normalized(); u = d.orthogonal().normalized(); v = d.cross(u); loft(name, [[p+(u*math.cos(2*math.pi*j/n)+v*math.sin(2*math.pi*j/n))*r for j in range(n)] for p in (a, b)], mat=mat, sub=0, mirror=mirror)
def louvres(name, x, y, z, w, n, step=.085, ang=28, mirror=True, dz=0):
    for i in range(n): box(f'{name}{i}', (x, y-i*step, z+dz*i), (w, .058, .010), 'carbon', bevel=.003, rot=E3(ang), mirror=mirror)
def radiator(name, x, y, z, w, h, mirror=True):
    box(name, (x, y, z), (w, .05, h), 'dark', bevel=.004, mirror=mirror)
    for i in range(9): box(f'{name}f{i}', (x, y+.03, z-h/2+h*(i+.5)/9), (w*.98, .03, .008), 'metal', bevel=0, mirror=mirror)

def canopy(y0, y1, w, z0, h, tail=0.):
    ys = L(y0, y1, 9); R = []; m = len(ys)-1
    for i, y in enumerate(ys): t = i/m; s = math.sin(math.pi*min(1, t**.78*1.0))**.62 if 0 < t < 1 else .04; W = w*max(.05, s); H = h*max(.05, s); base = z0(y); R.append([Vector((W*math.cos(a), y, base-.10+(H+.10)*max(0, math.sin(a))**.86*(1 if a not in (0, math.pi) else 0))) for a in L(0, math.pi, 9)])
    loft('canopy', R, mat='glass', cap=(False, False), close=False, sub=2)
    # frame hoops
    for q in (.40, .66): i = q*m; a, b = int(i), min(m, int(i)+1); f = i-a; r = [R[a][j].lerp(R[b][j], f) for j in range(9)]; ce = Vector((0, r[0].y, r[0].z)); loft('hoop%d' % (q*100), [[ce+(p-ce)*1.012+Vector((0, .022, .003)) for p in r], [ce+(p-ce)*1.03+Vector((0, 0, .004)) for p in r], [ce+(p-ce)*1.012+Vector((0, -.022, .003)) for p in r]], mat='carbon', cap=(False, False), close=False, sub=1)

def cockpit(tab, yc, k=1.):
    """an open tub for a pilot who is a cushion: painted cowl faired into the hull, a leather roll round the edge, a frame for the windscreen"""
    ys = np.array([r[0] for r in tab][::-1]); f = lambda y, c: float(np.interp(y, ys, [r[c] for r in tab][::-1])); n = 40; zr = f(yc, 3)+.15; A = [2*math.pi*(i+.5)/n for i in range(n)]
    def at(a, w, lf, lr, pw=2.7): s, c = math.sin(a), math.cos(a); q = (abs(s)**pw+abs(c)**pw)**(-1/pw); return s*q*w, c*q*(lf if c > 0 else lr)
    def ring(w, lf, lr, z, pw=2.7): return [Vector((x*k, yc+y, z(a, yc+y))) for a in A for x, y in [at(a, w, lf, lr, pw)]]
    top = lambda a, y: zr+.075*max(0, math.cos(a))**2-.03*max(0, -math.cos(a)); si = lambda a: abs(math.sin(a))**1.6; deck = lambda a, y, u, d: f(y, 3)*(1-si(a))+f(y, 5)*si(a)+(u*(1-si(a))+d*si(a))
    R = [ring(.44, .34, .34, lambda a, y: zr-.42), ring(.60, .50, .46, lambda a, y: zr-.40), ring(.655, .56, .52, lambda a, y: top(a, y)-.10), ring(.675, .58, .54, lambda a, y: top(a, y)-.012), ring(.735, .65, .60, lambda a, y: top(a, y)), ring(.80, .78, .72, lambda a, y: top(a, y)-.055, 2.5), ring(.845, 1.06, .98, lambda a, y: top(a, y)*(.35+.10*si(a))+deck(a, y, .03, .16)*(.65-.10*si(a)), 2.25), ring(.86, 1.42, 1.30, lambda a, y: deck(a, y, .006, .10), 2.1), ring(.80, 1.75, 1.62, lambda a, y: deck(a, y, -.10, -.03), 2.)]
    loft('cowl', R, matfn=lambda i, j: 'dark' if i < 3 else 'carbon' if i < 4 else 'paint', cap=(True, False), rcrease=[(3, .8), (4, .5)], sub=2, mat='dark')
    P = ring(.700, .610, .565, lambda a, y: top(a, y)+.026); T = [(P[(i+1) % n]-P[i-1]).normalized() for i in range(n)]; U = [t.cross(Vector((0, 0, 1))).normalized() for t in T]; loft('roll', [[p+u*math.cos(b)*.056+Vector((0, 0, 1))*math.sin(b)*.050 for b in L(0, 2*math.pi, 11)[:-1]] for p, u in zip(P+P[:1], U+U[:1])], mat='pad', cap=(False, False), sub=1)
    for i in range(0, n, 2): x, y = at(A[i], .775, .725, .675, 2.5); box('stud%d' % i, (x*k, yc+y, top(A[i], 0)-.018), (.022, .022, .012), 'metal', bevel=.004)
    s = [(b, at(b, .735, .70, .6)) for b in L(-1.12, 1.12, 23)]; fr = lambda h, bk: [Vector((x*k*(1-.10*h/.3), yc+y-bk*h, top(b, 0)+.012+h*math.cos(b*1.25)**.5)) for b, (x, y) in s]; info_ws.extend([[list(v) for v in fr(0, .45)], [list(v) for v in fr(.25, .45)]])
    for nm, h, r in (('wst', .25, .012), ('wsb', .0, .014)): q = fr(h, .45); T = [(q[min(i+1, len(q)-1)]-q[max(i-1, 0)]).normalized() for i in range(len(q))]; loft(nm, [[p+(t.cross(Vector((0, 0, 1))).normalized()*math.cos(b)+Vector((0, 0, 1))*math.sin(b))*r for b in L(0, 2*math.pi, 7)[:-1]] for p, t in zip(q, T)], mat='metal', sub=1)
    print('COCKPIT', SHIP, 'centre', yc, 'rim', round(zr, 3))
info_ws = []
def kestrel():
    tab = [(4.40, .16, .30, .285, .275, .245, .205, .26), (3.85, .27, .50, .385, .355, .27, .17, .42), (3.1, .34, .62, .52, .47, .33, .15, .50), (2.2, .41, .70, .70, .62, .40, .13, .54), (1.3, .49, .77, .88, .78, .46, .12, .58), (.3, .55, .83, 1.03, .90, .50, .12, .62), (-.7, .53, .82, 1.08, .93, .52, .12, .62), (-1.7, .46, .74, 1.01, .86, .53, .14, .56), (-2.6, .40, .62, .90, .78, .54, .19, .48), (-3.25, .36, .50, .82, .72, .55, .27, .40)]
    hull('hull', tab, [4.40, 4.1, 3.7, 3.1, 2.3, 1.5, .7, -.2, -1.1, -2.0, -2.7, -3.25], ends=.8); zt = lambda y: float(np.interp(y, [r[0] for r in tab][::-1], [r[3] for r in tab][::-1])); cockpit(tab, .58)
    plate('floor', [(0, 3.15), (.30, 3.10), (.62, 2.55), (1.12, 1.95), (1.22, 1.70), (1.22, .75), (1.36, .55), (1.36, -1.6), (1.18, -1.75), (1.18, -2.65), (.95, -3.02), (.52, -3.02), (.48, -2.85), (0, -2.85)], .095, .028)
    pod('scoop', [(-.50, .19, .085, 1.33, 0), (-1.2, .20, .12, 1.24, 0), (-2.2, .15, .12, 1.09, 0), (-3.0, .055, .06, .93, 0)], [-3.0, -2.4, -1.8, -1.2, -.75, -.50], 0, mirror=False, lip=.026, depth=.45, sub=2, rake=1.2); box('spl', (0, -.62, 1.325), (.014, .16, .15), bevel=.003)
    pt = [(2.60, .20, .185, .455, -.12), (2.2, .27, .225, .47, -.10), (1.5, .34, .275, .49, -.05), (.4, .405, .335, .52, .01), (-.9, .42, .355, .55, .03), (-2.1, .37, .325, .57, .02), (-3.0, .30, .275, .565, 0), (-3.36, .265, .255, .56, 0)]
    pod('pod', pt, [-3.36, -3.0, -2.3, -1.4, -.4, .6, 1.5, 2.15, 2.48, 2.60], 1.68, lean=-.10, sub=2, rake=1.5, lip=.042)
    for z in (.38, .52): box('vane%d' % (z*100), (1.56, 2.36, z), (.32, .22, .010), bevel=.002, mirror=True)
    box('blade', (2.105, .25, .20), (.022, 2.9, .16), bevel=.006, mirror=True); box('sill', (2.085, -.30, .60), (.016, 2.2, .05), 'metal', bevel=.004, mirror=True)
    wing('strake', [((.42, 3.02, .33), (.55, 2.02, .38)), ((1.0, 2.52, .39), (1.04, 1.88, .42)), ((1.42, 2.12, .44), (1.42, 1.70, .46))], .10, 'paint'); wing('main', [((.70, .42, .50), (.60, -2.30, .55)), ((1.05, .02, .515), (1.03, -2.26, .565)), ((1.40, -.22, .53), (1.40, -2.20, .58))], .085, 'paint')
    for y in (1.45, 1.05): tube('strut%d' % (y*100), (.66, y, .44), (1.40, y-.10, .46), .026)
    tube('pipe1', (.80, 1.62, .33), (.96, -.05, .33), .035, 'hot'); radiator('rad', 1.07, .30, .33, .52, .30)
    wing('nosew', [((.12, 4.18, .225), (.12, 3.62, .22)), ((.62, 3.94, .22), (.62, 3.44, .225)), ((1.14, 3.52, .23), (1.14, 3.16, .245))], .040, 'carbon'); wing('nose2', [((.34, 3.66, .315), (.34, 3.40, .350)), ((1.13, 3.36, .335), (1.13, 3.12, .372))], .035, 'paint'); wing('nosep', [((1.14, 3.66, .15), (1.14, 3.08, .15)), ((1.16, 3.52, .30), (1.16, 3.06, .33)), ((1.20, 3.32, .46), (1.20, 3.04, .48))], .022, 'paint')
    wing('fin', [((1.90, -1.70, .80), (1.90, -3.22, .74)), ((2.02, -2.30, 1.20), (2.02, -3.44, 1.16)), ((2.12, -2.90, 1.56), (2.12, -3.66, 1.54))], .050, 'paint'); wing('finl', [((1.98, -2.0, .34), (1.98, -3.05, .36)), ((2.16, -2.45, .10), (2.16, -3.12, .10))], .035, 'carbon')
    wing('tail', [((.0, -2.60, 1.335), (.0, -3.06, 1.40)), ((1.0, -2.74, 1.35), (1.0, -3.18, 1.415)), ((2.02, -2.88, 1.36), (2.02, -3.30, 1.43))], .050, 'carbon'); wing('tail2', [((.0, -3.10, 1.435), (.0, -3.27, 1.50)), ((1.0, -3.22, 1.45), (1.0, -3.39, 1.515)), ((2.03, -3.34, 1.465), (2.03, -3.51, 1.53))], .030, 'paint')
    box('tpost', (.17, -2.78, 1.13), (.016, .42, .44), bevel=.004, rot=E3(-8), mirror=True)
    plate_flap(1.70, -.66, -1.66, .27, .945, .938)
    louvres('lv', .30, -1.25, .985, .24, 7, dz=-.0135); louvres('lp', 1.72, .72, .845, .28, 5, dz=.004, ang=20)
    for i in range(6): box('ribn%d' % i, (0, -2.55-i*.11, .885-i*.012), (.42, .05, .05), 'metal', bevel=.008)
    nozzle('mainn', (0, -3.22, .56), .37); nozzle('podn', (1.68, -3.34, .56), .232, mirror=True, L=.44)
def plate_flap(x, y0, y1, w, z0, z1, mirror=True):
    wing('flap', [((x-w, y0, z0), (x-w, y1, z1)), ((x+w, y0, z0-.02), (x+w, y1, z1-.02))], .030, 'carbon', part=1); box('flaph', (x, y0+.015, z0-.012), (w*2.0, .03, .04), 'metal', bevel=.006, mirror=mirror)
    for k in (-1, 1): box('flapr%d' % k, (x+k*w*.55, (y0+y1)/2, (z0+z1)/2+.018), (.025, (y0-y1)*.8, .02), 'carbon', bevel=.005, part=1, mirror=mirror)
def mantis():
    tab = [(3.05, .13, .24, .36, .34, .31, .25, .18), (2.3, .32, .50, .62, .56, .40, .18, .40), (1.3, .50, .72, .90, .79, .46, .13, .54), (.3, .58, .80, 1.09, .95, .50, .12, .60), (-.7, .56, .80, 1.13, .96, .52, .12, .60), (-1.7, .46, .70, 1.02, .86, .54, .16, .52), (-2.5, .38, .54, .90, .78, .55, .24, .42)]
    hull('hull', tab, [3.05, 2.7, 2.1, 1.4, .6, -.3, -1.2, -1.9, -2.5], ends=.8); zt = lambda y: float(np.interp(y, [r[0] for r in tab][::-1], [r[3] for r in tab][::-1])); cockpit(tab, .70)
    pt = [(4.35, .10, .13, .30, -.38), (4.0, .16, .16, .33, -.34), (3.0, .26, .23, .41, -.21), (1.6, .36, .31, .49, -.04), (.2, .42, .36, .54, .03), (-1.3, .40, .36, .57, .02), (-2.4, .31, .30, .58, -.02), (-2.8, .28, .275, .58, -.02)]
    pod('pod', pt, [-2.8, -2.5, -1.8, -.8, .3, 1.4, 2.5, 3.4, 4.1, 4.35], 1.55, lean=-.16, sub=2, lip=.024, rake=2.6, depth=.6)
    plate('floor', [(0, 2.2), (.55, 2.1), (1.15, 1.35), (1.15, -1.9), (.9, -2.35), (0, -2.35)], .095, .028)
    wing('main', [((.60, .55, .52), (.58, -1.80, .56)), ((1.02, .20, .535), (1.02, -1.78, .57)), ((1.40, -.05, .55), (1.40, -1.75, .59))], .09, 'paint'); wing('brace', [((.30, 2.42, .42), (.36, 1.80, .46)), ((.80, 2.62, .42), (.82, 2.14, .455)), ((1.24, 2.96, .43), (1.26, 2.54, .46))], .085, 'paint'); wing('bracel', [((.16, 2.72, .27), (.22, 2.30, .26)), ((1.14, 3.42, .27), (1.16, 3.06, .27))], .035, 'carbon')
    for y in (1.55, 1.15, .8): tube('strut%d' % (y*100), (.58, y, .44), (1.24, y+.12, .47), .024)
    tube('pipe1', (.74, 1.70, .32), (.92, .15, .32), .035, 'hot'); radiator('rad', 1.0, .42, .33, .44, .28)
    wing('fwd', [((1.90, -.62, .56), (1.90, -2.05, .57)), ((2.28, .05, .60), (2.28, -.98, .61)), ((2.58, .66, .655), (2.58, .02, .67))], .045, 'paint'); wing('fwdt', [((2.58, .86, .50), (2.58, -.10, .50)), ((2.61, .66, .72), (2.61, -.16, .74)), ((2.66, .38, .96), (2.66, -.24, .99))], .028, 'carbon')
    wing('fin', [((.40, -1.45, .93), (.40, -2.78, .84)), ((.62, -2.02, 1.34), (.62, -2.98, 1.31)), ((.84, -2.52, 1.70), (.84, -3.14, 1.69))], .050, 'paint'); wing('tailw', [((.0, -2.42, 1.44), (.0, -2.86, 1.50)), ((.72, -2.50, 1.45), (.72, -2.96, 1.51))], .045, 'carbon')
    plate_flap(1.58, -.60, -1.50, .27, .955, .955); louvres('lv', .32, -1.15, 1.005, .22, 4, dz=-.0115); louvres('lp', 1.60, .95, .845, .26, 6, dz=.006, ang=20)
    box('blade', (1.985, .55, .20), (.022, 2.2, .15), bevel=.006, mirror=True)
    for z in (.33, .45): box('vane%d' % (z*100), (1.24, 3.72, z), (.20, .22, .009), bevel=.002, mirror=True)
    nozzle('podn', (1.53, -2.78, .58), .255, mirror=True, L=.55); nozzle('mainn', (0, -2.48, .56), .33, L=.5)
    pod('scoop', [(-.45, .17, .085, 1.39, 0), (-1.2, .18, .11, 1.27, 0), (-2.3, .05, .05, .97, 0)], [-2.3, -1.8, -1.2, -.7, -.45], 0, mirror=False, lip=.024, depth=.4, rake=1.2); box('spl', (0, -.57, 1.385), (.014, .16, .15), bevel=.003)
def ironwood():
    tab = [(3.80, .40, .70, .44, .40, .32, .18, .60), (3.3, .54, .90, .60, .53, .36, .14, .74), (2.4, .64, 1.02, .82, .71, .44, .11, .82), (1.3, .72, 1.10, 1.02, .89, .52, .10, .86), (.2, .76, 1.12, 1.16, 1.01, .56, .10, .88), (-1.0, .74, 1.10, 1.21, 1.05, .60, .12, .86), (-2.1, .68, 1.02, 1.16, 1.00, .62, .16, .78), (-3.1, .60, .90, 1.06, .94, .62, .24, .68)]
    hull('hull', tab, [3.80, 3.5, 3.0, 2.3, 1.4, .4, -.6, -1.6, -2.5, -3.1], crease_ch=.95, ends=.9); zt = lambda y: float(np.interp(y, [r[0] for r in tab][::-1], [r[3] for r in tab][::-1])); cockpit(tab, .30)
    pt = [(2.25, .38, .30, .56, 0), (1.9, .45, .35, .57, 0), (.9, .53, .42, .60, .03), (-.6, .55, .45, .62, .03), (-2.1, .49, .42, .63, .01), (-3.2, .40, .36, .62, 0), (-3.5, .37, .34, .62, 0)]
    pod('pod', pt, [-3.5, -3.2, -2.5, -1.5, -.4, .7, 1.5, 2.0, 2.25], 1.86, lean=-.05, sub=2, lip=.05, rake=1.0, cr=.78)
    plate('floor', [(0, 3.3), (.7, 3.25), (1.3, 2.4), (1.5, 1.7), (1.5, -2.9), (1.2, -3.15), (0, -3.15)], .085, .03)
    for x in (1.74, 1.98): box('gr%d' % (x*100), (x, 1.98, .56), (.014, .24, .52), bevel=.003, mirror=True)
    for z in (.46, .66): box('gh%d' % (z*100), (1.86, 2.02, z), (.62, .2, .012), bevel=.003, mirror=True)
    wing('main', [((1.0, .95, .57), (.9, -2.6, .62)), ((1.30, .78, .585), (1.28, -2.55, .63)), ((1.60, .62, .60), (1.60, -2.5, .64))], .12, 'paint'); wing('chin', [((.0, 4.05, .17), (.0, 3.42, .165)), ((.85, 3.92, .17), (.85, 3.36, .17)), ((1.46, 3.34, .185), (1.46, 2.86, .20))], .045, 'carbon'); wing('chin2', [((.86, 3.46, .33), (.86, 3.12, .37)), ((1.45, 3.10, .34), (1.45, 2.80, .385))], .040, 'paint'); wing('chinp', [((1.46, 3.55, .08), (1.46, 2.74, .08)), ((1.48, 3.32, .32), (1.48, 2.72, .33)), ((1.52, 3.06, .54), (1.52, 2.70, .56))], .026, 'paint')
    tube('ram', (.86, 2.55, .50), (1.55, 1.55, .52), .045); tube('ram2', (.94, 2.10, .40), (1.52, 1.35, .42), .03, 'hot')
    wing('fin', [((2.08, -1.85, 1.00), (2.08, -3.48, .92)), ((2.13, -2.42, 1.36), (2.13, -3.62, 1.33)), ((2.18, -2.80, 1.64), (2.18, -3.72, 1.63))], .060, 'paint'); wing('tail', [((0, -2.85, 1.45), (0, -3.42, 1.53)), ((1.1, -2.88, 1.46), (1.1, -3.45, 1.54)), ((2.15, -2.92, 1.46), (2.15, -3.50, 1.54))], .055, 'carbon'); wing('tail2', [((0, -3.46, 1.57), (0, -3.68, 1.65)), ((1.1, -3.49, 1.58), (1.1, -3.71, 1.66)), ((2.16, -3.54, 1.58), (2.16, -3.76, 1.66))], .03, 'paint')
    box('tp', (.45, -3.0, 1.25), (.026, .46, .44), bevel=.008, rot=E3(-8), mirror=True)
    plate_flap(1.87, -.62, -1.75, .36, 1.095, 1.090); louvres('lp', 1.88, .55, 1.045, .40, 7, dz=.004, ang=20); louvres('lv', .42, -1.3, 1.135, .30, 5, dz=-.006)
    nozzle('mainn', (.38, -3.08, .60), .33, mirror=True); nozzle('podn', (1.86, -3.48, .62), .31, mirror=True, L=.5)
    for i in range(7): box('rib%d' % i, (0, -1.75-i*.17, 1.215-.016*i), (.34, .075, .06), bevel=.012, mat='metal' if i % 2 else 'carbon')
    box('blade', (2.445, -.10, .30), (.026, 3.0, .22), bevel=.007, mirror=True)
    for y in (.75, -.05, -.85, -1.65): box('bolt%d' % (y*100+200), (2.425, y, .62), (.03, .34, .085), 'metal', bevel=.012, mirror=True)
    pod('scoop', [(-.75, .30, .10, 1.42, 0), (-1.2, .29, .11, 1.36, 0), (-1.75, .20, .06, 1.22, 0)], [-1.75, -1.45, -1.1, -.75], 0, mirror=False, lip=.026, depth=.4, rake=1.0); box('spl', (0, -.88, 1.42), (.016, .18, .17), bevel=.003)
def sable():
    tab = [(4.85, .05, .10, .32, .312, .29, .26, .07), (4.1, .16, .32, .42, .385, .31, .20, .24), (3.2, .25, .52, .54, .48, .35, .16, .38), (2.2, .34, .74, .68, .59, .40, .13, .56), (1.2, .43, .98, .84, .73, .45, .11, .74), (.2, .50, 1.26, .98, .83, .49, .10, .92), (-.8, .50, 1.50, 1.04, .87, .51, .10, 1.06), (-1.8, .45, 1.62, 1.00, .83, .52, .14, 1.10), (-2.7, .38, 1.50, .90, .77, .53, .22, 1.02)]
    hull('hull', tab, [4.85, 4.45, 3.9, 3.2, 2.4, 1.6, .7, -.2, -1.1, -2.0, -2.7], crease_ch=1.0, ends=.9); zt = lambda y: float(np.interp(y, [r[0] for r in tab][::-1], [r[3] for r in tab][::-1])); cockpit(tab, .66)
    pt = [(1.05, .24, .16, .74, 0), (.7, .28, .195, .75, 0), (-.3, .34, .24, .755, 0), (-1.6, .35, .26, .74, 0), (-2.9, .30, .25, .66, 0), (-3.3, .275, .235, .64, 0)]
    pod('pod', pt, [-3.3, -3.0, -2.2, -1.3, -.4, .4, .8, 1.05], .98, lean=-.24, sub=2, lip=.030, rake=2.0, depth=.7)
    wing('delta', [((1.20, .72, .50), (1.36, -2.62, .53)), ((1.78, -.40, .505), (1.78, -2.74, .535)), ((2.42, -1.75, .53), (2.42, -2.98, .55))], .052, 'paint'); wing('tip', [((2.44, -1.45, .36), (2.44, -3.02, .37)), ((2.47, -1.80, .66), (2.47, -3.14, .69)), ((2.54, -2.30, 1.04), (2.54, -3.28, 1.09))], .026, 'carbon')
    plate('floor', [(0, 3.1), (.35, 3.0), (.8, 1.9), (1.35, .3), (1.62, -1.2), (1.55, -2.5), (1.1, -2.95), (0, -2.95)], .070, .028)
    wing('canard', [((.34, 3.42, .37), (.40, 2.80, .39)), ((.80, 3.02, .39), (.82, 2.62, .41)), ((1.16, 2.70, .41), (1.16, 2.44, .43))], .035, 'carbon'); wing('canp', [((1.16, 2.82, .34), (1.16, 2.36, .34)), ((1.18, 2.70, .52), (1.18, 2.36, .545))], .02, 'paint'); wing('fin', [((1.02, -1.60, .96), (1.02, -3.08, .86)), ((1.24, -2.28, 1.32), (1.24, -3.30, 1.29)), ((1.46, -2.92, 1.68), (1.46, -3.50, 1.67))], .046, 'paint')
    wing('flap', [((1.52, -1.22, .60), (1.52, -2.05, .605)), ((2.12, -1.66, .58), (2.12, -2.24, .585))], .030, 'carbon', part=1); box('flaph', (1.82, -1.42, .585), (.75, .03, .03), 'metal', bevel=.006, rot=E3(z=-36), mirror=True)
    louvres('lp', 1.00, -.15, .985, .24, 6, dz=.000, ang=20); louvres('lv', .26, -1.35, .985, .18, 6, dz=-.008); box('spine', (0, -1.75, 1.03), (.05, 1.9, .10), bevel=.012, rot=E3(3.2))
    wing('dors', [((0, -1.55, 1.05), (0, -2.75, .96)), ((0, -2.25, 1.36), (0, -2.98, 1.34))], .035, 'paint', mirror=False)
    for i in range(5): box('ribn%d' % i, (0, -2.28-i*.10, .93-i*.012), (.44, .045, .05), 'metal', bevel=.008)
    nozzle('mainn', (0, -2.67, .56), .36); nozzle('podn', (.98, -3.28, .64), .225, mirror=True, L=.42)
{'kestrel': kestrel, 'mantis': mantis, 'ironwood': ironwood, 'sable': sable}[SHIP]()
dims = {'kestrel': (1.68, .235, 2.05, -2.4, 2.12, -3.55, 1.50), 'mantis': (1.53, .26, 2.6, -1.9, .87, -3.05, 1.60), 'ironwood': (1.86, .22, 1.6, -2.6, 2.15, -3.62, 1.50), 'sable': (.98, .16, 1.4, -2.2, 2.51, -3.18, .95)}[SHIP]
px, pz, y0, y1, lx, ly, lz = dims
for i, y in enumerate((y0*.62, y1)): lathe('hov%d' % i, [(.05, 0), (.20, 0), (.23, .015), (.26, .0)], (0, 0, 0), 'hover', n=20, sub=0)
for o in [o for o in objs if o.name.startswith('hov')]: i = int(o.name[3]); o.matrix_world = Matrix.Translation((px, (y0*.62, y1)[i], pz-.055))@Matrix.Rotation(math.radians(-90), 4, 'X'); m = o.modifiers.new('m', 'MIRROR'); m.mirror_object = objs[0]; m.use_mirror_merge = False
box('lampR', (lx-.03, ly+.02, lz-.15), (.03, .05, .16), 'lampR', bevel=.004); box('lampL', (-lx+.03, ly+.02, lz-.15), (.03, .05, .16), 'lampL', bevel=.004)
floor = [(3.3, .22), (1.6, .48), (-.6, .58), (-2.6, .46)]
for x in (0,): box('skid', (0, -.4, .085), (.10, 4.6, .035), 'metal', bevel=.012)
# --- evaluate, triangulate, split normals, AO bake by ray casting
dg = bpy.context.evaluated_depsgraph_get(); V = []; N = []; F = []; M = []; Pt = []; base = 0
from mathutils.bvhtree import BVHTree
for o in objs:
    e = o.evaluated_get(dg); me = e.to_mesh(); me.transform(o.matrix_world); 
    if o.matrix_world.determinant() < 0: me.flip_normals()
    bm = bmesh.new(); bm.from_mesh(me); bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-5); bmesh.ops.triangulate(bm, faces=bm.faces); bm.normal_update(); ang = math.radians(o['auto'])
    bmesh.ops.split_edges(bm, edges=[x for x in bm.edges if len(x.link_faces) == 2 and x.calc_face_angle(0) > ang]); bm.normal_update(); bm.verts.index_update()
    for v in bm.verts:
        n = Vector((0, 0, 0))
        for f in v.link_faces: n += f.normal*f.calc_area()*(1 if True else 0)
        V.append(v.co[:]); N.append((n.normalized() if n.length > 1e-12 else Vector((0, 0, 1)))[:]); M.append(v.link_faces[0].material_index if v.link_faces else 0); Pt.append(0 if not o['part'] else (1 if v.co.x < 0 else 2))
    for f in bm.faces: F.append([base+v.index for v in f.verts])
    base += len(bm.verts); bm.free(); e.to_mesh_clear()
V, N, F, M, Pt = map(np.array, (V, N, F, M, Pt)); tree = BVHTree.FromPolygons([Vector(v) for v in V], F.tolist()); r = np.random.default_rng(1); H = r.normal(size=(40, 3)); H /= np.linalg.norm(H, axis=1, keepdims=True); ao = np.zeros(len(V))
for i, (v, n) in enumerate(zip(V, N)):
    p = Vector(v+n*.006); hit = 0.; tot = 0.
    for h in H:
        c = float(h@n)
        if c < 0: h = h-2*c*n; c = -c
        tot += c; q = tree.ray_cast(p, Vector(h), 2.2); hit += c*(1-min(1, q[3]/2.2)**.7) if q[0] else 0
    ao[i] = 1-hit/tot
np.savez(OUT, v=V[:, [0, 2, 1]]*[1, 1, -1], n=N[:, [0, 2, 1]]*[1, 1, -1], f=F, m=M, p=Pt, ao=ao, ws=np.array(info_ws)); print('SHIP', SHIP, 'verts', len(V), 'tris', len(F), 'dims', (V.max(0)-V.min(0)).round(2), 'ao', ao.mean().round(2), 't', round(time.time()-T0, 1), flush=True)
if PRE:
    sc = bpy.context.scene; cfg = dict(pad=((.30, .12, .05), 0, .45, 0), x10=((0, 0, 0), 0, .5, 0), x11=((0, 0, 0), 0, .5, 0), x12=((0, 0, 0), 0, .5, 0), paint=((.80, .78, .74), 0, .28, .8), carbon=((.018, .018, .02), 0, .35, .6), metal=((.55, .54, .52), 1, .3, 0), glass=((.01, .012, .016), 0, .04, 1), hot=((.36, .30, .27), 1, .38, 0), glow=((1, .5, .2), 0, .5, 0), dark=((.012, .012, .013), 0, .7, 0), lampL=((.1, .7, 1), 0, .5, 0), lampR=((1, .4, .1), 0, .5, 0), hover=((.4, .9, 1), 0, .5, 0))
    for m in mats: m.use_nodes = True; b = m.node_tree.nodes['Principled BSDF']; c, me, ro, co = cfg[m.name]; b.inputs['Base Color'].default_value = (*c, 1); b.inputs['Metallic'].default_value = me; b.inputs['Roughness'].default_value = ro; b.inputs['Coat Weight'].default_value = co; g = m.name in ('glow', 'lampL', 'lampR', 'hover'); b.inputs['Emission Color'].default_value = (*c, 1); b.inputs['Emission Strength'].default_value = 6 if g else 0
    w = bpy.data.worlds.new('w'); sc.world = w; w.use_nodes = True; nt = w.node_tree; t = nt.nodes.new('ShaderNodeTexEnvironment'); t.image = bpy.data.images.load('/opt/blender-5.3.0/5.3/datafiles/studiolights/world/sunset.exr'); nt.links.new(t.outputs[0], nt.nodes['Background'].inputs[0]); nt.nodes['Background'].inputs[1].default_value = .9
    s = bpy.data.objects.new('sun', bpy.data.lights.new('sun', 'SUN')); s.data.energy = 3; s.data.angle = .02; s.rotation_euler = (math.radians(58), 0, math.radians(-35)); COL.objects.link(s); gm = bpy.data.meshes.new('g'); gm.from_pydata([(-40, -40, -1.1), (40, -40, -1.1), (40, 40, -1.1), (-40, 40, -1.1)], [], [(0, 1, 2, 3)]); go = bpy.data.objects.new('g', gm); g = bpy.data.materials.new('gr'); g.use_nodes = True; g.node_tree.nodes['Principled BSDF'].inputs['Base Color'].default_value = (.08, .08, .085, 1); gm.materials.append(g); COL.objects.link(go)
    cam = bpy.data.objects.new('c', bpy.data.cameras.new('c')); COL.objects.link(cam); sc.camera = cam; e = bpy.data.objects.new('e', None); e.location = (0, .1, .5); COL.objects.link(e); k = cam.constraints.new('TRACK_TO'); k.target = e; sc.render.engine = 'CYCLES'; sc.cycles.samples = 8; sc.cycles.use_denoising = True; sc.view_settings.view_transform = 'AgX'
    for i, (loc, lens, res) in enumerate([((6.2, 8.6, 2.6), 50, (640, 360)), ((-2.2, -9.0, 3.9), 50, (640, 360)), ((0.01, 0, 17), 50, (640, 360))]): cam.location = loc; cam.data.lens = lens; sc.render.resolution_x, sc.render.resolution_y = res; sc.render.filepath = PRE.replace('.png', f'_{i}.png'); bpy.ops.render.render(write_still=True)
