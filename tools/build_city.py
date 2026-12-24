"""The city across the strait, laid out the way a harbour town grows: a drowned river mouth with the old centre on both banks, a port on filled land, a beach in a bay,
districts each with their own street grid, suburbs up the valleys, wooded hills left over between them, an airfield on a reclaimed strip.
Writes assets/city.webp   the town seen from straight above, 2.3 m to the texel (colour, with the shade of houses and trees on it)
       assets/city_map.webp (lossless) red = height of the ground (square root, 0..256 m), green = distance to the shore (128 = shoreline, 0.5 m a step, land above), blue = how built-up
       assets/city.json   the square they cover, the towers, every block of any size (packed), the quay walls, the bridge
usage: build_city.py [preview.png]"""
import sys, os, json, base64, numpy as np, cv2
from scipy.ndimage import distance_transform_edt, gaussian_filter, map_coordinates
from scipy.spatial import cKDTree
from skimage.measure import find_contours, approximate_polygon
from PIL import Image
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'); K = 2.; NX, NZ = 3584, 2304; W, D = NX*K, NZ*K; x0, z0 = -3484., -6480.
Z, X = np.mgrid[0:NZ, 0:NX].astype('f4'); X = X*K+x0+K/2; Z = Z*K+z0+K/2; rng = np.random.default_rng(23)
sun = np.array(json.load(open(ROOT+'/assets/sky.json'))['sunDir']); saz = sun[[0, 2]]/np.hypot(sun[0], sun[2])
px = lambda x, z: ((np.asarray(x)-x0)/K-.5, (np.asarray(z)-z0)/K-.5)
sm = lambda a, b, x: (lambda t: t*t*(3-2*t))(np.clip((x-a)/(b-a), 0, 1)); mix = lambda a, b, t: a+(b-a)*t
def noise(size, seed, oct=1):
    o = np.zeros((NZ, NX), 'f4'); a = 1.
    for k in range(oct):
        c = size/2**k/K; m = int(np.ceil(NX/c))+4; r = np.random.default_rng(seed*7+k).normal(0, 1, (m, m)).astype('f4'); s = int(m*c)+1; o += a*cv2.resize(r, (s, s), interpolation=cv2.INTER_CUBIC)[int(c):int(c)+NZ, int(c):int(c)+NX]; a *= .5
    return o/o.std()*.5
def h01(*k):                                                            # one even random number per combination of whole numbers
    v = np.zeros(np.broadcast(*k).shape, 'u4')+np.uint32(2166136261)
    for q in k: v = (v ^ (np.asarray(q).astype('i8') & 0xffffffff).astype('u4'))*np.uint32(16777619); v ^= v >> np.uint32(13)
    v *= np.uint32(0x5bd1e995); v ^= v >> np.uint32(15); v *= np.uint32(0x9E3779B1); v ^= v >> np.uint32(16); return v.astype('f4')/4294967296.
def poly(p, a=None): a = np.zeros((NZ, NX), 'u1') if a is None else a; cv2.fillPoly(a, [np.round(np.stack(px(*np.array(p, float).T), 1)*16).astype('i4')], 1, shift=4); return a
def line(p, w): a = np.zeros((NZ, NX), 'u1'); cv2.polylines(a, [np.round(np.stack(px(*np.array(p, float).T), 1)*16).astype('i4')], False, 1, max(1, int(round(w/K))), cv2.LINE_8, 4); return a > 0
def spline(p, n=24, closed=False):
    p = np.array(p, float); m = len(p); g = lambda i: p[i % m] if closed else p[min(max(i, 0), m-1)]; o = []
    for i in range(m if closed else m-1):
        a, b, c, d = g(i-1), g(i), g(i+1), g(i+2)
        for t in np.arange(n)/n: o.append(.5*(2*b+(c-a)*t+(2*a-5*b+4*c-d)*t*t+(3*b-a-3*c+d)*t**3))
    return np.array(o if closed else o+[p[-1]])
def rect(cx, cz, l, w, an): c, s = np.cos(an), np.sin(an); return [(cx+c*a*l/2-s*b*w/2, cz+s*a*l/2+c*b*w/2) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
# ---- the shore: drawn by hand, then worn by noise; what people have filled in is laid on afterwards with straight edges
SHORE = [(-2980, -2760), (-2700, -2430), (-2330, -2330), (-2120, -2130), (-1900, -2120), (-1720, -2260), (-1600, -2470), (-1430, -2450), (-1370, -2200), (-1000, -2130), (-560, -2125), (-300, -2140), (-205, -2230), (-215, -2480), (-330, -2700),
    (-420, -2960), (-300, -3190), (-60, -3260), (180, -3190), (240, -3010), (80, -2860), (-30, -2660), (-60, -2420), (-55, -2210), (40, -2125), (330, -2106), (620, -2112), (830, -2170), (960, -2320), (1130, -2400), (1330, -2350), (1470, -2190), (1640, -2115), (1800, -2170), (1960, -2360),
    (2150, -2460), (2420, -2440), (2640, -2600), (2760, -2900), (3010, -3080), (3080, -3420), (2840, -3650), (2560, -3700), (2480, -3920), (2700, -4180), (3020, -4400), (3060, -4850), (2720, -5230), (2280, -5330), (1980, -5150), (1720, -5230), (1560, -5600),
    (1180, -5880), (760, -5760), (560, -5420), (300, -5300), (120, -5560), (-160, -5960), (-620, -6080), (-960, -5800), (-900, -5330), (-640, -4960), (-820, -4700), (-1180, -4760), (-1420, -5120), (-1880, -5420), (-2380, -5260), (-2560, -4820), (-2280, -4480), (-2330, -4180), (-2760, -3980), (-3060, -3560), (-2890, -3220)]
land = poly(spline(SHORE, 14, True)); sd = (distance_transform_edt(land)-distance_transform_edt(1-land))*K; wild = np.clip(1-sm(-2350, -2150, Z)*sm(-1500, -1350, X)*(1-sm(700, 900, X)), .06, 1)
sd = sd+wild*(noise(640, 1, 5)*135+noise(150, 2, 4)*34); land = sd > 0
RIVER = spline([(-250, -3170), (-380, -3420), (-250, -3700), (-420, -3980), (-330, -4260), (-90, -4480), (60, -4760), (260, -5000)], 20)
rv = np.zeros((NZ, NX), bool)
for i in range(len(RIVER)-1): rv |= line(RIVER[i:i+2], mix(96, 3, (i/len(RIVER))**1.4))
land &= ~rv; land &= poly([(-262, -1900), (-68, -1900), (-62, -2300), (-40, -2760), (-330, -2760), (-232, -2300)]) == 0
PORT = [rect(-1010, -2205, 760, 190, 0)]+[rect(-1310+i*0, -2330-i*0, 120, 220, 0) for i in (0,)]; QUAY = [rect(320, -2170, 660, 120, .012)]; PIERS = [rect(-385+j*0, -2175, 300, 100, 0) for j in (0,)]+[rect(-470, -2990-i*78, 170, 26, .18) for i in range(3)]+[rect(250, -3290+i*74, 150, 22, -.25) for i in range(3)]
FA = np.pi-.55; FC = np.array([2830., -2900.]); FIELD = rect(*FC, 1620, 250, FA)     # its line of approach keeps clear of the rocks off the point
fill = np.zeros((NZ, NX), 'u1')
for p in PORT+QUAY+PIERS+[FIELD]: poly(p, fill)
fill = fill > 0
land = (land | fill); sd = (distance_transform_edt(land)-distance_transform_edt(~land))*K; sd = np.where(fill | (distance_transform_edt(~fill)*K < 26), sd, gaussian_filter(sd, 2.2)); land = sd > 0
lab, m = cv2.connectedComponents((~land).astype('u1'))[::-1]; big = np.bincount(lab.ravel()); land |= (big[lab] < 2500) & (lab > 0)     # no puddles
# ---- height: flat where the river has been, hills between
isl = json.load(open(ROOT+'/assets/cliffs.json')); rock, foot = np.zeros((NZ, NX), 'f4'), np.zeros((NZ, NX), 'f4'); fn = noise(120, 44, 3)
for i, x, z, s, sy, yaw, l in isl['inst']:
    if x0 < x < x0+W and z0 < z < z0+D: b = isl['isles'][int(i)][0]; r = .40*max(b['hi'][0]-b['lo'][0], b['hi'][2]-b['lo'][2])*s; q = np.hypot(X-x, Z-z)/r; q = q+fn*.34; rock = np.maximum(rock, 1-sm(.8, 1.5, q)); foot = np.maximum(foot, 1-sm(.70, 1.95, q))        # what has fallen off a rock lies round its foot, and the forest has taken it
HILL = [(-1500, -3480, 400, 190), (-2420, -3560, 330, 140), (-1750, -4420, 460, 230), (640, -4060, 340, 160), (1180, -3560, 260, 110), (1620, -4620, 430, 220), (2620, -4760, 330, 160), (-450, -5520, 330, 190), (900, -5380, 330, 150), (-1000, -4150, 240, 110), (2000, -3820, 250, 120)]
w1, w2 = noise(300, 5, 2)*95, noise(300, 6, 2)*95; hill = sum(a*np.exp(-((X+w1-x)**2+(Z+w2-z)**2)/(r*r*.62)) for x, z, r, a in HILL); ridge = 1-np.abs(noise(230, 8, 4))*1.5
hill = np.clip(hill*(.70+.42*ridge)-26, 0, None)*sm(20, 260, sd); H = np.where(land, 3.4+np.clip(sd, 0, 60)/60*1.6+gaussian_filter(hill, 5)+26*foot*sm(2, 34, sd), -4)
# ---- how built-up
CORE = [(-760, -2560, 260, 215), (-540, -2440, 150, 130), (330, -2560, 230, 250), (580, -2420, 190, 150), (1240, -2620, 190, 150), (-1760, -2560, 190, 130), (-160, -3480, 200, 80), (2050, -2760, 170, 70), (-560, -3300, 200, 90)]
core = np.maximum.reduce([h*np.exp(-((X-x)**2+(Z-z)**2)/(r*r)) for x, z, r, h in CORE]); pop = sum(np.exp(-((X-x)**2+(Z-z)**2)/(r*r*5.2)) for x, z, r, h in CORE)
flat = 1-sm(9, 34, hill); pop = np.clip(pop*.86+.30*(1-sm(500, 2100, np.hypot(X-0, (Z+2700)*.8)))+.24*noise(480, 9, 3)+.16*(1-sm(60, 420, sd))+.10, 0, 1.3)*flat*(1-rock)*(1-.42*sm(-4000, -5300, Z)); town = pop > .20
# ---- districts, each with its own grid
sites = []; tries = 0
gx, gz = np.gradient(gaussian_filter(sd, 40)); an = noise(900, 11)*1.3
while len(sites) < 170 and tries < 60000:
    tries += 1; i, j = rng.integers(0, NZ), rng.integers(0, NX)
    if land[i, j] and pop[i, j] > .1:
        p = (X[i, j], Z[i, j]); d = 175+170*(1-min(1, pop[i, j]))
        if all((p[0]-q[0])**2+(p[1]-q[1])**2 > d*d for q in sites): t = np.arctan2(gz[i, j], gx[i, j]); near = 1-sm(320, 620, sd[i, j]); a = an[i, j]*1.0; b = -t; b = (b+np.pi/4) % (np.pi/2)-np.pi/4; sites.append((*p, b if near > .5 else a, pop[i, j]))
sites = np.array(sites); wx, wz = X+noise(260, 12)*16, Z+noise(260, 13)*16; dd, ii = cKDTree(sites[:, :2]).query(np.stack([wx.ravel(), wz.ravel()], 1), 2, workers=4); D1 = ii[:, 0].reshape(NZ, NX); s1, s2 = sites[ii[:, 0]], sites[ii[:, 1]]
border = ((dd[:, 1]**2-dd[:, 0]**2)/(2*np.maximum(np.hypot(*(s1-s2)[:, :2].T), 1))).reshape(NZ, NX).astype('f4'); s1 = s1.astype('f4'); ang, dp = s1[:, 2].reshape(NZ, NX), s1[:, 3].reshape(NZ, NX); cx, cz = s1[:, 0].reshape(NZ, NX), s1[:, 1].reshape(NZ, NX); ca, sa = np.cos(ang), np.sin(ang)
P = (X-cx)*ca+(Z-cz)*sa; Q = -(X-cx)*sa+(Z-cz)*ca; ind = (cx > -1560) & (cx < -500) & (cz > -2660) & (dp > .3); BW = np.where(ind, 128., np.where(dp > .75, 92., 104.)); BH = np.where(ind, 84., np.where(dp > .75, 74., 52.)); SW = np.where(ind, 18., np.where(dp > .75, 15., 9.5))
bu, bv = np.floor(P/BW), np.floor(Q/BH); fu, fv = P-bu*BW, Q-bv*BH; street = (fu < SW) | (fv < SW); iu, iv = fu-SW, fv-SW; IW, IH = BW-SW, BH-SW
bh = h01(D1, bu, bv); park = (bh < .075) & (dp > .2)
nl = np.where(ind, np.where(bh > .5, 1., 2.), np.where(dp > .75, np.where(bh > .55, 2., 3.), np.where(dp > .42, 5., 8.))); lw = IW/nl; lu = np.clip(np.floor(iu/lw), 0, nl-1); lv = (iv > IH/2)*1.; one = (dp > .75) & (bh > .72) | ind; lv = np.where(one, 0, lv); ld = np.where(one, IH, IH/2)
hh = [h01(D1, bu, bv, lu, lv, k) for k in range(8)]
den = sm(.40, .62, dp); hw, hd = lw*mix(.41-.11*hh[0], .488-.10*hh[0]**2, den), ld*mix(.38-.12*hh[1], .485-.15*hh[1]**1.5, den); ox, oz = (hh[2]-.5)*lw*mix(.12, .02, den), (hh[3]-.5)*ld*mix(.14, .02, den); du, dv = iu-(lu+.5)*lw-ox, iv-(lv+.5)*ld-oz
LX = cx+(bu*BW+SW+(lu+.5)*lw+ox)*ca-(bv*BH+SW+(lv+.5)*ld+oz)*sa; LZ = cz+(bu*BW+SW+(lu+.5)*lw+ox)*sa+(bv*BH+SW+(lv+.5)*ld+oz)*ca
at = lambda A, x, z: A[np.clip(((z-z0)/K).astype('i4'), 0, NZ-1), np.clip(((x-x0)/K).astype('i4'), 0, NX-1)]
field = poly(rect(*FC, 1680, 310, FA)) > 0; port = poly(rect(-1010, -2215, 800, 230, 0)) > 0
HWY = spline([(-2720, -2990), (-2480, -2790), (-2100, -2560), (-1650, -2760), (-1150, -2420), (-760, -2330), (-420, -2262), (-130, -2262), (170, -2262), (560, -2280), (900, -2480), (1250, -2820), (1700, -2620), (2100, -2800), (2350, -3000), (2300, -3500), (2250, -3750), (1900, -4300), (2100, -4900), (1500, -5300)], 26)
HW2 = spline([(-760, -2330), (-900, -2700), (-640, -3080), (-620, -3500), (-640, -3900), (-60, -4150), (330, -4600), (700, -5000), (700, -5500)], 26); hwy = np.minimum(distance_transform_edt(~line(HWY, 2)), distance_transform_edt(~line(HW2, 2)))*K
# the avenues came before the districts: long, bending with the ground, and nothing stands in them
AVE = [[(-560, -2170), (-600, -2700), (-790, -3180), (-860, -3700), (-1270, -4020)], [(-400, -2930), (-900, -2960), (-1480, -2900), (-2080, -2830), (-2760, -2980), (-2950, -3350)], [(-430, -3390), (-1000, -3420), (-1480, -3130), (-2050, -3120), (-2160, -3560), (-1980, -4100)], [(-1960, -2200), (-1900, -2600), (-1480, -2900), (-1010, -3420), (-690, -3760)],
    [(330, -2140), (390, -2700), (320, -3280), (520, -3640), (860, -3760)], [(-30, -2600), (500, -2560), (980, -2760), (1480, -2990), (2060, -3260), (2700, -3360)], [(270, -3230), (800, -3130), (1290, -2720), (1660, -2170)], [(620, -2160), (700, -2620), (800, -3130), (1150, -3300), (1640, -3240), (2060, -3260), (2480, -2520)], [(-300, -4180), (-150, -4650), (260, -5010)]]
art = np.full((NZ, NX), 1e3, 'f4')
for a in AVE: art = np.minimum(art, distance_transform_edt(~line(spline(a, 26), 2))*K)
free = lambda x, z, r: (at(art, x, z) > r+8) & (at(pop, x, z) > .20) & (at(sd, x, z) > r+7) & (at(hwy, x, z) > r+13) & ~at(field, x, z) & ~at(port, x, z)
r0 = np.hypot(hw, hd); inb = (np.abs(du) < hw) & (np.abs(dv) < hd); prob = np.where(dp > .42, 1., .80+dp*.4); ok = inb & ~park & (hh[4] < prob) & town & (at(border, LX, LZ) > np.minimum(hw, hd)+7) & (at(D1, LX, LZ) == D1) & free(LX, LZ, r0*np.where(ind, .62, .8))
lp, lc = at(pop, LX, LZ), at(core, LX, LZ); tower = ok & ~ind & (lc > 34) & (hh[5] < .22+.6*sm(40, 200, lc)) & (np.minimum(hw, hd) > 8.5)
bhgt = np.where(tower, np.maximum(36, lc*(.42+.70*hh[6])), np.where(ind, 9+6*hh[6], 5.+3.5*hh[6]+np.clip(lp-.30, 0, 1)*(8+44*hh[6]**2.2)))
# ---- lots with something on them that is worth a solid of its own
key = np.where(ok, (D1.astype('i8')*400+(bu.astype('i8')+200))*400*16+(bv.astype('i8')+200)*16+lu.astype('i8')*2+lv.astype('i8'), -1); _, first = np.unique(key.ravel(), return_index=True); first = first[1:]; g = lambda A: A.ravel()[first]
lots = np.stack([g(LX), g(LZ), g(hw)*2, g(hd)*2, g(ang), g(bhgt), g(tower)*1., g(hh[7]), g(lp)], 1); gr = at(H, lots[:, 0], lots[:, 1]); tw = lots[lots[:, 6] > .5]; solid = lots[lots[:, 6] < .5]; print(len(sites), 'districts', len(lots), 'buildings', len(tw), 'towers', len(solid), 'solids')
# ---- colour, in linear light
C = np.zeros((NZ, NX, 3), 'f4'); a1, a2, a3 = noise(60, 21, 2), noise(14, 22, 2), noise(5, 23); V = lambda *q: np.array(q, 'f4')
def put(mask, c): C[mask] = (c[mask] if np.ndim(c) == 3 else c)
def lay(t, c): global C; C = C+(c-C)*np.clip(t, 0, 1)[..., None]
C[:] = mix(V(.026, .046, .016), V(.066, .086, .030), np.clip(.5+.35*a1+.30*a2, 0, 1)[..., None])*(1+.30*a3[..., None]); u1, v1 = X+noise(170, 26, 2)*22, Z+noise(170, 27, 2)*22; fs = np.random.default_rng(4).uniform((x0, z0), (x0+W, z0+D), (330, 2)); fd, fi = cKDTree(fs).query(np.stack([u1.ravel(), v1.ravel()], 1), 2, workers=4); fj = fi[:, 0].reshape(NZ, NX); fa = h01(fj, 3)*3.1416; fx, fz = fs[fj, 0].astype('f4'), fs[fj, 1].astype('f4'); fp, fq = (u1-fx)*np.cos(fa)+(v1-fz)*np.sin(fa), -(u1-fx)*np.sin(fa)+(v1-fz)*np.cos(fa); fw = 24+38*h01(fj, 4); fb = np.floor(fq/fw); fl = 90+120*h01(fj, fb, 5); fp = fp+fl*h01(fj, fb, 6); fc = np.floor(fp/fl); fk = h01(fj, fb, fc); fe = np.minimum.reduce([np.minimum(fq-fb*fw, fw-(fq-fb*fw)), np.minimum(fp-fc*fl, fl-(fp-fc*fl)), ((fd[:, 1]-fd[:, 0]).reshape(NZ, NX)*.5).astype('f4')])
farm = (1-sm(10, 24, hill))*(1-rock)*sm(-.35, .15, noise(420, 28, 3)+.2)*(sd > 25); FC4 = np.array([[.135, .130, .058], [.085, .120, .036], [.060, .095, .030], [.170, .140, .085], [.105, .125, .050], [.050, .075, .026]], 'f4'); lay(farm*.92, FC4[(fk*6).astype('i4') % 6]*(1+.12*a3[..., None])); lay(farm*(fe < 2.6)*(.35+.5*(h01(fj, fb) > .4)), V(.034, .056, .020)); lay(farm*(np.sin(fq*1.05) > .2)*(fk > .45)*.18, V(.05, .06, .03)); lay(sm(.05, .75, foot+.18*a1)*.92, mix(V(.026, .046, .017), V(.048, .066, .026), np.clip(.5+.6*a2, 0, 1)[..., None]))       # small fields and hedges wherever it is flat
subs = sm(.75, .45, pop)[..., None]; yard = mix(V(.165, .160, .148), V(.085, .098, .050), subs*(.55+.45*np.clip(a2+.5, 0, 1)[..., None]))*(1+.22*a3[..., None]); u = town & (sd > 6); put(u, yard)
tree = np.clip(noise(7, 31)+.35*a1, -1, 1); trees = u & (tree > mix(.62, .22, subs[..., 0])) & ~street; put(trees, V(.034, .056, .020)*(1+.3*a3[..., None])); pk = park & u; put(pk, mix(V(.060, .092, .028), V(.030, .052, .018), (tree > .05)[..., None]*1.)); trees |= pk & (tree > .05)
road = u & (street | (border < np.where(dp > .55, 10, 7))) & ~(pk & street & False); put(road, V(.108, .109, .112)*(1+.10*a2[..., None])); kerb = u & ~road & ((iu < 2.6) | (iv < 2.6) | (IW-iu < 2.6) | (IH-iv < 2.6)) & (dp > .42); put(kerb, V(.215, .210, .198)*(1+.10*a3[..., None])); lay((u & (border < 1.2) & (dp > .5))*.8, V(.040, .060, .024)); avt = u & street & (h01(np.floor(P/9), np.floor(Q/9), D1) < .20) & (a3 > -.1); put(avt, V(.036, .056, .021)); trees |= avt
ROOF = np.array([[.40, .39, .37], [.56, .55, .53], [.24, .24, .25], [.30, .26, .21], [.15, .155, .165], [.30, .135, .080], [.36, .185, .115], [.20, .25, .30]], 'f4'); wt = np.where((lp > .55)[..., None], np.cumsum([.27, .18, .20, .15, .15, .02, .01, .02]), np.cumsum([.14, .09, .13, .13, .07, .22, .16, .06])); ri = np.minimum((hh[7][..., None] > wt).sum(-1), 7); ri = np.where(ind, np.array([1, 0, 1, 7, 1, 0, 2, 1])[(hh[7]*7.99).astype('i4')], ri); roof = ROOF[ri]*(.84+.32*hh[3][..., None])*(1+.06*a3[..., None]); put(ok, roof)
plant = ok & (np.abs(du-hw*(hh[1]-.5)) < hw*.32) & (np.abs(dv-hd*(hh[2]-.5)) < hd*.30) & (lp > .45); put(plant, roof*.62+.05)
E = np.where(ok, bhgt, 0)+np.where(trees & ~ok, 6., 0)+np.where(~u & land & (hill > 3), 5+3*a2, 0)
# the port: slabs, stacks of containers in rows, sheds
bx, bz = np.floor((X+1400)/15), np.floor((Z+2310)/7); s0 = h01(np.floor(bx/7), np.floor(bz/3), 5); st = port & land & (Z > -2292) & (Z < -2140) & ((bx % 7) > 0) & ((bz % 3) > 0) & (s0 < .72); put(port & land, V(.235, .230, .215)*(1+.10*a2[..., None])); BOX = np.array([[.30, .06, .035], [.045, .12, .24], [.32, .15, .04], [.36, .36, .35], [.05, .15, .12], [.20, .07, .06]], 'f4'); put(st, BOX[(h01(bx, bz, 3)*6).astype('i4') % 6]*.9+.02); E[st] = 6+5*np.floor(h01(np.floor(bx/7), bz, 9)*3)[st]
av = land & (art < 17) & (sd > 5) & (hill < 44) & (gaussian_filter(pop, 9) > .16) & (rock < .75) & ~port & ~field; put(av, V(.215, .210, .198)); put(land & (art < 13.5) & av, V(.104, .105, .108)); vg = av & (art < 3.2) & (h01(np.floor(X/8), np.floor(Z/8), 8) < .8); put(vg, V(.042, .066, .024)); E[av] = 0; E[vg] = 5; av2 = av & (art > 12.5) & (h01(np.floor(X/10), np.floor(Z/10), 9) < .42); put(av2, V(.038, .060, .022)); E[av2] = 6
shed = np.zeros((NZ, NX), 'u1'); [poly(rect(-1330+i*108, -2322, 84, 34, 0), shed) for i in range(7)]; shed = (shed > 0) & land & (hwy > 26); put(shed, (V(.42, .42, .41)*(.72+.5*h01(np.floor((X+1384)/108), 7)[..., None]))); E[shed] = 12
# the airfield
fu, fv = (X-FC[0])*np.cos(FA)+(Z-FC[1])*np.sin(FA), -(X-FC[0])*np.sin(FA)+(Z-FC[1])*np.cos(FA); f = field & land; E[f] = 0; put(f, mix(V(.090, .112, .044), V(.150, .148, .090), np.clip(.5+.5*a1, 0, 1)[..., None])); rw = f & (np.abs(fv+42) < 23) & (np.abs(fu) < 770); tx = f & ((np.abs(fv-30) < 9) & (np.abs(fu) < 760) | (np.abs(np.abs(fu) % 380-190) < 8) & (fv > -42) & (fv < 60)); ap = f & (np.abs(fu+60) < 330) & (fv > 48); put(tx | ap, V(.205, .203, .195)); put(rw, V(.088, .090, .094)*(1+.12*a2[..., None]))
mk = rw & (((np.abs(fv+42) < 1.6) & (fu % 60 < 34)) | (np.abs(np.abs(fv+42)-20) < 1.4) | ((np.abs(fu) > 710) & (np.abs(fu) < 745) & (np.abs(fv+42) % 6 < 3) & (np.abs(fv+42) < 19))); put(mk, V(.62, .62, .60)); term = f & (np.abs(fu+60) < 250) & (np.abs(fv-98) < 13) | f & (np.abs((fu+60) % 100-50) < 9) & (fv > 62) & (fv < 100) & (np.abs(fu+60) < 250); put(term, V(.55, .55, .54)); E[term] = 14
for i in range(9):                                                     # aircraft at the gates
    a, b = fu-(-272+i*50+4*np.sin(i*7)), fv-73; pl = f & ((np.abs(a) < 2.4) & (np.abs(b) < 17) | (np.abs(b+2-np.abs(a)*.45) < 3) & (np.abs(a) < 16) | (np.abs(b-14) < 2) & (np.abs(a) < 6)) & (i % 4 != 2); put(pl, V(.78, .78, .77)); E[pl] = 5
# motorways, and sand along the open shore
hy = land & (hwy < 15); put(hy, V(.20, .20, .19)); put(land & (hwy < 12.5), V(.120, .121, .123)); put(land & (hwy < 1.3), V(.26, .26, .25)); E[land & (hwy < 17)] = 0
quay = fill | (sm(-2250, -2100, Z)*sm(-1500, -1350, X)*(1-sm(700, 830, X)) > .5) | ((np.hypot(X+100, Z+2800) < 760) & (pop > .5)); rocky = sm(.0, .35, noise(300, 42, 2)+.25*sm(20, 60, hill)); sandw = (4+30*sm(-.1, .9, noise(380, 41, 2)))*(1-.8*rocky)+34*np.exp(-((X-1130)**2+(Z+2330)**2)/250**2); beach = land & ~quay & (sd < sandw) & (rock < .5); put(beach, mix(V(.60, .52, .385), V(.17, .155, .125)*(1+.5*a3[..., None]), rocky[..., None])*(1+.07*a3[..., None])*mix(.62, 1, sm(1, 7, sd))[..., None]); E[beach] = 0; prom = land & quay & (sd < 9); put(prom & ~port, V(.30, .292, .272)); E[prom] = 0
# shade: march towards the sun over roofs and crowns
sh = np.zeros((NZ, NX), 'f4'); T0 = E.astype('f4')
for k in range(1, 40): d = k*1.35*(1+k*.03); q = np.roll(T0, (-int(round(saz[1]*d)), -int(round(saz[0]*d))), (0, 1)); sh = np.maximum(sh, sm(0, 2.5, q-d*K*.66-T0))
occ = np.clip(gaussian_filter(T0, 5)-T0, 0, 14)/14; C *= (1-sh[..., None]*V(.60, .54, .44))*(1-.24*occ[..., None])*(1-.30*sm(.55, 1, rock)[..., None]); C = np.clip(C, 0, 1); C[~land] = V(.30, .30, .26)
out = cv2.resize(C, (3072, 1975), interpolation=cv2.INTER_AREA); s = np.where(out < .0031308, out*12.92, 1.055*np.maximum(out, 1e-6)**(1/2.4)-.055); Image.fromarray((np.clip(s, 0, 1)*255+.5).astype('u1')).save(ROOT+'/assets/city.webp', quality=82, method=6)
r = lambda A: cv2.resize(A.astype('f4'), (1024, 658), interpolation=cv2.INTER_AREA); sdm = r(sd); Image.fromarray(np.stack([np.sqrt(np.clip(r(np.maximum(H, 0)), 0, 255.9)/256)*255, np.clip(sdm*2+128, 0, 255), np.clip(r(gaussian_filter(np.where(town, pop, 0), 3)), 0, 1)*255], -1).round().astype('u1')).save(ROOT+'/assets/city_map.webp', lossless=True, quality=100, method=6)
walls = []
for c in find_contours(gaussian_filter(sd, .8)[::2, ::2], 0):
    if len(c) < 24: continue
    c = approximate_polygon(c, .7); p = c[:, ::-1]*2*K+K/2+[x0, z0]; walls.append([[int(round(q[0])), int(round(q[1])), int(at(quay, np.array(q[0]), np.array(q[1])))] for q in p])
print('walls', len(walls), sum(map(len, walls)))
pack = np.round(np.stack([solid[:, 0]*4, solid[:, 1]*4, solid[:, 2]*16, solid[:, 3]*16, solid[:, 4]*8192, solid[:, 5]*32, at(ri, solid[:, 0], solid[:, 1])*4096+np.floor(solid[:, 7]*4095), at(H, solid[:, 0], solid[:, 1])*32], 1)).astype('<i2')
json.dump({'sq': [x0, z0, W, D], 'towers': [[round(float(v), 2) for v in (*q[:6], q[7])]+[round(float(at(H, q[0], q[1])), 1)] for q in tw], 'n': len(solid), 'solids': base64.b64encode(pack.tobytes()).decode(), 'walls': walls}, open(ROOT+'/assets/city.json', 'w'), separators=(',', ':'))
for f in ('city.webp', 'city_map.webp', 'city.json'): print(f, os.path.getsize(ROOT+'/assets/'+f)//1024, 'KB')
if len(sys.argv) > 1: v = s.copy(); v[cv2.resize(land.astype('f4'), (3072, 1975), interpolation=cv2.INTER_AREA) < .5] = (.05, .22, .33); Image.fromarray((np.clip(v, 0, 1)*255).astype('u1')[::-1, ::-1]).resize((1920, 1234)).save(sys.argv[1])
