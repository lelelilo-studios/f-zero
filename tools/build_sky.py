"""Turns a Poly Haven HDRI (CC0) into the game's sky set.
usage: build_sky.py table_mountain_2_puresky_8k.hdr
 sky.jpg    8192x2048 upper hemisphere, log encoded (sun disc removed; the shader draws it)
 env.webp   octahedral GGX-prefiltered reflections, 7 roughness levels stacked, log encoded
 horizon.png azimuthal haze colour, log encoded
 sky.json   sun direction/irradiance, SH9 ambient, encode constants
"""
import sys, os, json, numpy as np, cv2
OUT = os.path.join(os.path.dirname(__file__), '..', 'assets')
A, M = 24.0, 96.0
enc = lambda x: np.log2(1+np.clip(x, 0, M)*A)/np.log2(1+M*A)
SUN_AZ = np.arctan2(-.885, -.465)                                    # where we want it in the world (x east, z south)
im = cv2.imread(sys.argv[1], cv2.IMREAD_UNCHANGED)[..., ::-1].astype('f4')
H, W = im.shape[:2]
small = cv2.resize(im, (W//8, H//8), interpolation=cv2.INTER_AREA)
j, i = np.unravel_index(small[:H//16].max(-1).argmax(), small[:H//16].shape[:2])
el = np.pi/2-np.pi*(j+.5)/(H//8); az = 2*np.pi*((i+.5)/(W//8)-.5)
im = np.roll(im, int(round((SUN_AZ-az)/(2*np.pi)*W)), 1)
sun = np.array([np.cos(el)*np.cos(SUN_AZ), np.sin(el), np.cos(el)*np.sin(SUN_AZ)])
print('sun el %.2f' % np.degrees(el), sun.round(4))
def dirs(h, w):
    e = np.pi/2-np.pi*(np.arange(h)+.5)/h; a = 2*np.pi*((np.arange(w)+.5)/w-.5)
    return np.stack([np.cos(e)[:, None]*np.cos(a), np.repeat(np.sin(e)[:, None], w, 1), np.cos(e)[:, None]*np.sin(a)], -1).astype('f4')
# sun energy inside 2.2 deg, above the surrounding aureole
y0 = int((np.pi/2-el)/np.pi*H); r = int(H/180*4); x0 = int((SUN_AZ/(2*np.pi)+.5)*W)
ys = slice(y0-r, y0+r); xs = np.arange(x0-r*2, x0+r*2) % W
D = dirs(H, W)[ys][:, xs]; ang = np.degrees(np.arccos(np.clip(D@sun, -1, 1)))
patch = im[ys][:, xs]; ring = np.median(patch[(ang > 2.4) & (ang < 3.4)], 0)
dw = (np.pi/H)*(2*np.pi/W)*np.sqrt(1-D[..., 1]**2)
E = ((np.maximum(patch-ring, 0)*dw[..., None])[ang < 2.2]).sum(0); print('sun irradiance', E.round(3), 'ring', ring.round(2))
im[ys.start:ys.stop, xs[:, None].T] = np.minimum(im[ys.start:ys.stop, xs[:, None].T], (ring*1.6)[None, None])   # leave the glow, drop the disc
up = im[:H//2]
b = cv2.GaussianBlur(up[:, :, ::-1], (0, 0), .4)
q = enc(up)*255; q += np.random.default_rng(1).uniform(-.5, .5, q.shape)*.6
cv2.imwrite(OUT+'/sky.jpg', np.clip(q+.5, 0, 255).astype('u1')[..., ::-1], [cv2.IMWRITE_JPEG_QUALITY, 96, cv2.IMWRITE_JPEG_SAMPLING_FACTOR, cv2.IMWRITE_JPEG_SAMPLING_FACTOR_444])
# lighting environment: sky above, sea below
h, w = 128, 256; env = cv2.resize(im, (w, h), interpolation=cv2.INTER_AREA); d = dirs(h, w); do = (np.pi/h)*(2*np.pi/w)*np.sqrt(1-d[..., 1]**2)
Eh = (env[:h//2]*np.maximum(d[:h//2, :, 1:2], 0)*do[:h//2, :, None]).sum((0, 1)) + E*sun[1]
print('horizontal irradiance', Eh.round(3))
low = d[h//2:]; F = .02+.98*(1-np.abs(low[..., 1:2]))**5; F = np.minimum(F, .55)
body = np.array([.008, .030, .036])*Eh.mean()/1.0
env[h//2:] = env[:h//2][::-1]*F + body*(1-F)
sh = []
x, y, z = d[..., 0], d[..., 1], d[..., 2]
B = [.282095+0*x, .488603*y, .488603*z, .488603*x, 1.092548*x*y, 1.092548*y*z, .315392*(3*y*y-1), 1.092548*x*z, .546274*(x*x-z*z)]
Al = [np.pi]+[2*np.pi/3]*3+[np.pi/4]*5
for bb, a in zip(B, Al): sh.append(((env*(bb*do)[..., None]).sum((0, 1))*a/np.pi).tolist())      # irradiance/pi => multiply by albedo
print('ambient up', sum(np.array(s)*c for s, c in zip(sh, [.282095, .488603, 0, 0, 0, 0, .315392*2, 0, 0])).round(3))
# octahedral prefilter
N = 128; rough = [0, .12, .25, .4, .55, .75, 1.0]
u, v = np.meshgrid((np.arange(N)+.5)/N*2-1, (np.arange(N)+.5)/N*2-1); oy = 1-np.abs(u)-np.abs(v)
fx = np.where(oy < 0, (1-np.abs(v))*np.where(u >= 0, 1, -1), u); fz = np.where(oy < 0, (1-np.abs(u))*np.where(v >= 0, 1, -1), v)
R = np.stack([fx, oy, fz], -1); R /= np.linalg.norm(R, axis=-1, keepdims=True); R = R.reshape(-1, 3).astype('f4')
big = cv2.resize(im, (1024, 512), interpolation=cv2.INTER_AREA); big[256:] = big[:256][::-1]*np.minimum(.02+.98*(1-np.abs(dirs(512, 1024)[256:, :, 1:2]))**5, .55)+body
def samp(img, V):
    hh, ww = img.shape[:2]; a = np.arctan2(V[:, 2], V[:, 0])/(2*np.pi)+.5; e = .5-np.arcsin(np.clip(V[:, 1], -1, 1))/np.pi
    return cv2.remap(img, (a*ww-.5).astype('f4')[None], (e*hh-.5).astype('f4')[None], cv2.INTER_LINEAR, borderMode=cv2.BORDER_WRAP)[0]
out = [samp(cv2.GaussianBlur(big, (0, 0), 1.2), R)]
fd = d.reshape(-1, 3); fe = (env*do[..., None]).reshape(-1, 3).astype('f4'); fw = do.reshape(-1).astype('f4')
for rr in rough[1:]:
    a2 = max(rr*rr, .03)**2; res = np.zeros((N*N, 3), 'f4')
    for c in range(0, N*N, 2048):
        cs = R[c:c+2048]@fd.T; nh2 = np.clip((1+cs)*.5, 0, 1)                # V=N=R approximation: n.h = cos(theta/2)
        wgt = np.where(cs > 0, cs*a2/((nh2*(a2-1)+1)**2), 0).astype('f4'); res[c:c+2048] = (wgt@fe)/((wgt@fw)[:, None]+1e-9)
    out.append(res)
atlas = np.concatenate([o.reshape(N, N, 3) for o in out], 0)
from PIL import Image; Image.fromarray((enc(atlas)*255+.5).astype('u1')).save(OUT+'/env.webp', lossless=True, quality=100, method=6)
band = im[int(H*(.5-3.2/180)):int(H*(.5-.25/180))].mean(0)[None]; g = cv2.resize(np.concatenate([band]*3, 1), (1536, 1), interpolation=cv2.INTER_AREA)
g = cv2.GaussianBlur(g, (0, 1), 9 if False else 9, sigmaY=.1) if False else np.stack([np.convolve(g[0, :, c], np.exp(-.5*(np.arange(-40, 41)/9.)**2)/np.exp(-.5*(np.arange(-40, 41)/9.)**2).sum(), 'same') for c in range(3)], -1)[None]
hz = g[:, 512:1024]; cv2.imwrite(OUT+'/horizon.png', (np.repeat(enc(hz), 4, 0)*255+.5).astype('u1')[..., ::-1])
json.dump(dict(sunDir=sun.round(5).tolist(), sunE=E.round(4).tolist(), sh=np.round(sh, 5).tolist(), A=A, M=M, rough=rough, N=N), open(OUT+'/sky.json', 'w'))
