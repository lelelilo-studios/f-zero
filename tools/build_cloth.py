"""Twelve cloths as tiling relief: assets/cloth.webp, 4 x 3 tiles of 512. Red and green: which way the surface leans; blue: how high it is. Made from threads and strokes, no pictures.
0 felt, 1 chunky knit, 2 flannel twill, 3 burlap, 4 velvet, 5 corduroy, 6 sailcloth, 7 leather, 8 quilted nylon, 9 webbing, 10 rib knit, 11 fleece"""
import numpy as np, os, sys; from scipy.ndimage import gaussian_filter as gf, map_coordinates; from PIL import Image
N = 512; rng = np.random.default_rng(9); y, x = np.mgrid[0:N, 0:N]/N; G = lambda a, s: gf(a, s, mode='wrap'); noise = lambda s: (lambda a: (a-a.mean())/a.std())(G(rng.standard_normal((N, N)), s))
def unit(h): h = h-np.percentile(h, .5); return np.clip(h/np.percentile(h, 99.5), 0, 1)
def warp(h, a, s): return map_coordinates(h, [(y*N+noise(s)*a) % N, (x*N+noise(s)*a) % N], order=1, mode='grid-wrap')
def strokes(n, L, wid, curl, dirs=None):
    """a mat of fibres lying over each other"""
    h = np.zeros((N, N)); S = 26
    for k in range(n):
        a = rng.random()*2*np.pi if dirs is None else rng.normal(dirs, .35); p = rng.random(2)*N; l = L*(.5+rng.random()); c = rng.normal(0, curl); t = np.linspace(0, l, S*2); an = a+c*t/l; X = p[0]+np.cumsum(np.cos(an))*l/(S*2); Y = p[1]+np.cumsum(np.sin(an))*l/(S*2)
        v = .4+.6*rng.random(); f = np.sin(np.linspace(0, np.pi, S*2))**.5*v
        for dx, dy, w in ((0, 0, 1), (1, 0, .6), (0, 1, .6)): i, j = ((Y+dy) % N).astype(int), ((X+dx) % N).astype(int); h[i, j] = np.maximum(h[i, j]*.55, 0)+f*w*.8
    return G(h, wid)
def thread(d, r): return np.sqrt(np.clip(1-(d/r)**2, 0, 1))
def weave(nx, ny, ux, vy, over, rough=.10):
    """threads that dip under one another; over(i, j): the upright thread is on top"""
    jx, jy = noise(26)*.10, noise(26)*.10; gx, gy = x*nx+jx, y*ny+jy; i, j = np.floor(gx).astype(int) % nx, np.floor(gy).astype(int) % ny; fx, fy = gx-np.floor(gx)-.5, gy-np.floor(gy)-.5; tw = rng.random((nx,))*.22+.80, rng.random((ny,))*.22+.80
    o = over(i, j); lift = np.where(o, 1, -1); up = thread(fx, .5*ux*tw[0][i])*(.62+.38*lift*np.cos(fy*np.pi)); si = thread(fy, .5*vy*tw[1][j])*(.62-.38*lift*np.cos(fx*np.pi))
    ply = .5+.5*np.sin((fx*2.2+gy*3.0)*2*np.pi)*(up > si)+.5*np.sin((fy*2.2+gx*3.0)*2*np.pi)*(up <= si); return np.maximum(up, si)*(1-rough+rough*ply)
def knit(nx, ny, tall=1.0):
    h = np.zeros((N, N)); cw = 1/nx; ch = 1/ny
    for side in (-1, 1):
        for row in range(-1, 2):
            gx, gy = x*nx, y*ny; cx = np.floor(gx)+.5+side*.235; cy = np.floor(gy)+.5+row; dx = (gx-cx); dy = (gy-cy)*tall; a = -side*.46; u = dx*np.cos(a)+dy*np.sin(a); v = -dx*np.sin(a)+dy*np.cos(a); d = (u/.232)**2+(v/.70)**2; top = np.sqrt(np.clip(1-d, 0, 1)); ply = .5+.5*np.sin((v*2.6+u*2.6*side)*2*np.pi)
            h = np.maximum(h, top*(.86+.14*ply)-.05*abs(row))
    return h
def cells(n, seed, jit=.8):
    r = np.random.default_rng(seed); p = r.random((n, n, 2))*jit+(1-jit)/2; d1 = np.full((N, N), 9.); d2 = d1.copy(); gx, gy = x*n, y*n; i, j = np.floor(gx).astype(int), np.floor(gy).astype(int)
    for a in (-1, 0, 1):
        for b in (-1, 0, 1): q = p[(j+b) % n, (i+a) % n]; d = np.hypot(i+a+q[..., 0]-gx, j+b+q[..., 1]-gy); m = d < d1; d2 = np.where(m, d1, np.minimum(d2, d)); d1 = np.where(m, d, d1)
    return d1, d2
L = []
L.append((unit(unit(strokes(5200, 46, .75, 2.2))*.55+unit(noise(9))*.30+unit(noise(30))*.25), 5.0))
k = knit(8, 10); L.append((unit(warp(k, 1.6, 10)+.10*unit(strokes(2600, 26, .7, 2.))*k), 17.))
tw = weave(64, 64, .98, .98, lambda i, j: (i+j) % 4 < 2, .05); L.append((unit(G(tw, .8)*.6+unit(strokes(3000, 26, .8, 2.))*.55+unit(noise(14))*.2), 4.2))
bu = weave(20, 20, .86, .86, lambda i, j: (i+j) % 2 == 0, .30); L.append((unit(warp(bu, 2.4, 9)+.10*unit(strokes(900, 34, .7, 1.4))), 13.))
L.append((unit(unit(noise(22))*.30+unit(noise(6))*.16+unit(noise(1.1))*.55), 2.4))
w = np.abs(np.sin((x*13)*np.pi))**.62; L.append((unit(w*(.86+.14*unit(noise(1.0)))+.05*unit(noise(12))), 11.))
sc = weave(56, 56, .97, .97, lambda i, j: (i+j) % 2 == 0, .06); rip = np.maximum(thread((x*7) % 1-.5, .055), thread((y*7) % 1-.5, .055)); L.append((unit(G(sc, .7)*.5+rip*.75+unit(noise(20))*.16), 4.0))
d1, d2 = cells(34, 3); d3, d4 = cells(9, 5); L.append((unit(np.clip((d2-d1)*3.2, 0, 1)**.6*.6+np.clip((d4-d3)*5, 0, 1)**.5*.30+unit(noise(24))*.25), 4.4))
qa, qb = ((x+y)*4) % 1, ((x-y)*4) % 1; pf = (np.sin(qa*np.pi)*np.sin(qb*np.pi))**.38; st = np.minimum(np.abs(qa-.5*0-np.round(qa)), np.abs(qb-np.round(qb))); L.append((unit(pf+.02*unit(noise(1.4))+.10*unit(noise(12))*pf), 12.))
he = weave(24, 24, .98, .98, lambda i, j: ((i+np.where((i//6) % 2 == 0, j, -j)) % 4) < 2, .10); L.append((unit(he), 9.))
rb = np.abs(np.sin(x*10*np.pi))**.7; kk = knit(20, 22); L.append((unit(warp(rb*(.55+.45*kk), 1.2, 9)), 13.))
d1, d2 = cells(26, 8, 1.); curl = np.cos(d1*9)*np.exp(-d1*1.2); L.append((unit(warp(curl+.4*np.clip(1-d1, 0, 1), 5, 6)+.15*unit(strokes(2200, 18, .7, 5.))), 9.))
im = np.zeros((N*3, N*4, 3), 'u1')
for k, (h, s) in enumerate(L):
    s = s*N/512; dx = (np.roll(h, -1, 1)-np.roll(h, 1, 1))*s*.5; dy = (np.roll(h, -1, 0)-np.roll(h, 1, 0))*s*.5; q = 1/np.sqrt(1+dx*dx+dy*dy); r, c = divmod(k, 4); im[r*N:(r+1)*N, c*N:(c+1)*N] = np.stack([(-dx*q*.5+.5)*255, (-dy*q*.5+.5)*255, h*255], -1).round()
p = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'assets', 'cloth.webp'); Image.fromarray(im).save(p, quality=93, method=6); print(os.path.getsize(p)//1000, 'kB')
if len(sys.argv) > 1: Image.fromarray(im).save(sys.argv[1])
