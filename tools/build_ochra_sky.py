"""The sky of Ochra: thin dusty air, butterscotch low down and slate above, a pale blue glow where dust scatters the sun
forwards, and high ice cloud whose shapes come from a photograph (Poly Haven, scythian_tombs_puresky, CC0).
The ring and the moons are drawn by the shader; they are too sharp for a picture.
usage: build_ochra_sky.py scythian_tombs_puresky_8k.hdr     writes assets/ochra/{sky.jpg, env.webp, horizon.png, sky.json}
"""
import sys, os, json, numpy as np
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'assets', 'ochra'); A, M = 24., 96.
SUN = np.array([-.80, .42, .43]); SUN /= np.linalg.norm(SUN); SUNE = np.array([4.35, 3.36, 2.30])
enc = lambda x: np.log2(1+np.clip(x, 0, M)*A)/np.log2(1+M*A)
def mix(a, b, t): return a*(1-t[..., None])+np.asarray(b)*t[..., None]
def air(d):
    """clear sky, linear light, any direction above the horizon"""
    y = np.clip(d[..., 1], 0, 1); m = np.clip((d*SUN).sum(-1), -1, 1); g = np.degrees(np.arccos(m)); h = np.exp(-y*2.9); h2 = np.exp(-y*7.6); hs = d[..., 0]*SUN[0]+d[..., 2]*SUN[2]; hs = .5+.5*hs/np.sqrt((SUN[0]**2+SUN[2]**2)*np.maximum(d[..., 0]**2+d[..., 2]**2, 1e-9))
    c = np.zeros(d.shape)+[.128, .172, .330]; c = mix(c, [.50, .385, .390], h*.90); c = mix(c, mix(np.zeros(d.shape)+[.690, .395, .300], [1.08, .690, .420], hs**1.4), h2*.95)
    c += np.array([.62, .64, .74])*(.62*np.exp(-g/21.))[..., None]+np.array([.80, 1.0, 1.36])*(.62*np.exp(-g/8.)+1.5*np.exp(-g/2.6))[..., None]+np.array([.34, .22, .13])*(.50*np.exp(-g/46.)*(.4+.6*h))[..., None]; return c.astype('f4')
def dirs(h, w):
    e = np.pi/2-np.pi*(np.arange(h)+.5)/h; a = 2*np.pi*((np.arange(w)+.5)/w-.5); return np.stack([np.cos(e)[:, None]*np.cos(a), np.repeat(np.sin(e)[:, None], w, 1), np.cos(e)[:, None]*np.sin(a)], -1).astype('f4')
def ground(E): return np.array([.46, .245, .150])*E/np.pi
def main(src):
    import cv2; from PIL import Image
    im = cv2.imread(src, cv2.IMREAD_UNCHANGED)[..., ::-1].astype('f4'); H, W = im.shape[:2]; up = im[:H//2]; s = cv2.resize(up, (W//8, H//16), interpolation=cv2.INTER_AREA); j, i = np.unravel_index(cv2.GaussianBlur(s, (0, 0), 3).max(-1).argmax(), s.shape[:2]); az = 2*np.pi*((i+.5)/(W//8)-.5); print('sun in the photograph: az %.0f el %.1f' % (np.degrees(az), 90-180*(j+.5)/(H//8)))
    up = np.roll(up, int(round((np.arctan2(SUN[2], SUN[0])-az)/(2*np.pi)*W)), 1); L = up@np.array([.2126, .7152, .0722], 'f4'); warm = up[..., 0]/np.maximum(up[..., 2], 1e-4)
    # cloud is what is paler than the blue behind it; how blue that is changes with height and with the distance from the sun
    def wrap(q, f, p): return f(np.concatenate([q[:, -p:], q, q[:, :p]], 1))[:, p:-p]                                    # the picture goes all the way round: no filter may see an edge there
    sm = cv2.resize(warm, (W//16, H//32), interpolation=cv2.INTER_AREA); lo = wrap(sm, lambda q: cv2.GaussianBlur(cv2.erode(q, np.ones((25, 25))), (0, 0), 14), 80); hi = wrap(sm, lambda q: cv2.GaussianBlur(cv2.dilate(q, np.ones((41, 41))), (0, 0), 16), 90); R = lambda q: wrap(q, lambda v: cv2.resize(v, (v.shape[1]*16, H//2), interpolation=cv2.INTER_LINEAR)[:, 60:-60], 4); a = np.clip((warm-R(lo))/np.maximum(R(hi)-R(lo), .05), 0, 1.4)
    det = L/np.maximum(wrap(L, lambda q: cv2.GaussianBlur(q, (0, 0), 46), 200), 1e-4); e = 90-90*(np.arange(H//2)+.5)/(H//2); e = e[:, None]; a = np.clip((a-.30)/.72, 0, 1)**1.35; k = np.clip((e-2.5)/9, 0, 1)*(1-.45*np.clip((e-38)/40, 0, 1))
    D = dirs(H, W)[:H//2]; g = np.degrees(np.arccos(np.clip(D@SUN.astype('f4'), -1, 1))); c = air(D).astype('f4'); a = a*k*.74
    # keep the north open: that is where the ring stands
    n = np.clip(-(D[..., 2])*1.25+.25*np.abs(D[..., 0]), 0, 1); a *= 1-.62*n
    lit = np.array([1.02, .80, .68], 'f4')*(.60+.34*np.exp(-g/50))[..., None]+np.array([1.25, 1.22, 1.30], 'f4')*(.75*np.exp(-g/14))[..., None]; lit = lit*np.clip(det, .55, 1.75)[..., None]**.9; c = c*(1-a[..., None]*.86)+lit*a[..., None]
    Image.fromarray((np.clip(cv2.resize(a, (4096, 1024), interpolation=cv2.INTER_AREA)*1.3, 0, 1)*255).astype('u1')).save(OUT+'/cirrus.jpg', quality=82); print('cirrus.jpg', os.path.getsize(OUT+'/cirrus.jpg')//1000, 'kB')                                    # how much of what lies beyond the air the cloud hides
    q = enc(c)*255+np.random.default_rng(1).uniform(-.5, .5, c.shape)*.8; Image.fromarray(np.clip(q+.5, 0, 255).astype('u1')).save(OUT+'/sky.jpg', quality=90, subsampling=0); print('sky.jpg', os.path.getsize(OUT+'/sky.jpg')//1000, 'kB')
    v = 1-np.exp(-c*1.35); Image.fromarray((np.clip(v, 0, 1)**(1/2.2)*255).astype('u1')).resize((2048, 512)).save(sys.argv[2]) if len(sys.argv) > 2 else None
    # what lights the scene: this sky above, sunlit sand and rock below
    h, w = 128, 256; d = dirs(h, w); env = np.zeros((h, w, 3)); env[:h//2] = cv2.resize(c, (w, h//2), interpolation=cv2.INTER_AREA); do = (np.pi/h)*(2*np.pi/w)*np.sqrt(1-d[..., 1]**2); E = (env[:h//2]*np.maximum(d[:h//2, :, 1:2], 0)*do[:h//2, :, None]).sum((0, 1)); gr = ground(E+SUNE*SUN[1]*.72); hz = np.exp(np.minimum(d[h//2:, :, 1], 0)*9.)[..., None]; env[h//2:] = gr*(1-hz*.7)+env[h//2-1][None]*hz*.7; print('sky on level ground', E.round(3), 'ground gives back', gr.round(3))
    x, y, z = d[..., 0], d[..., 1], d[..., 2]; B = [.282095+0*x, .488603*y, .488603*z, .488603*x, 1.092548*x*y, 1.092548*y*z, .315392*(3*y*y-1), 1.092548*x*z, .546274*(x*x-z*z)]; Al = [np.pi]+[2*np.pi/3]*3+[np.pi/4]*5; sh = [((env*(b*do)[..., None]).sum((0, 1))*k/np.pi).tolist() for b, k in zip(B, Al)]
    N = 128; rough = [0, .12, .25, .4, .55, .75, 1.]; u, v = np.meshgrid((np.arange(N)+.5)/N*2-1, (np.arange(N)+.5)/N*2-1); oy = 1-np.abs(u)-np.abs(v); fx = np.where(oy < 0, (1-np.abs(v))*np.where(u >= 0, 1, -1), u); fz = np.where(oy < 0, (1-np.abs(u))*np.where(v >= 0, 1, -1), v); R_ = np.stack([fx, oy, fz], -1); R_ /= np.linalg.norm(R_, axis=-1, keepdims=True); R_ = R_.reshape(-1, 3).astype('f4')
    aa = np.arctan2(R_[:, 2], R_[:, 0])/(2*np.pi)+.5; ee = .5-np.arcsin(np.clip(R_[:, 1], -1, 1))/np.pi; big = cv2.resize(env.astype('f4'), (1024, 512), interpolation=cv2.INTER_CUBIC); big[:256] = cv2.resize(c, (1024, 256), interpolation=cv2.INTER_AREA); out = [cv2.remap(cv2.GaussianBlur(big, (0, 0), 1.2), (aa*1024-.5).astype('f4')[None], (ee*512-.5).astype('f4')[None], cv2.INTER_LINEAR, borderMode=cv2.BORDER_WRAP)[0]]; fd = d.reshape(-1, 3); fe = (env*do[..., None]).reshape(-1, 3).astype('f4'); fw = do.reshape(-1).astype('f4')
    for rr in rough[1:]:
        a2 = max(rr*rr, .03)**2; q = np.zeros((N*N, 3), 'f4')
        for b in range(0, N*N, 2048): cs = R_[b:b+2048]@fd.T; nh = np.clip((1+cs)*.5, 0, 1); wg = np.where(cs > 0, cs*a2/((nh*(a2-1)+1)**2), 0).astype('f4'); q[b:b+2048] = (wg@fe)/((wg@fw)[:, None]+1e-9)
        out.append(q)
    Image.fromarray((enc(np.concatenate([q.reshape(N, N, 3) for q in out], 0))*255+.5).astype('u1')).save(OUT+'/env.webp', lossless=True, quality=100, method=6)
    a = 2*np.pi*((np.arange(512)+.5)/512-.5); hc = air(np.stack([np.cos(a), 0*a+.012, np.sin(a)], -1)[None]); Image.fromarray((np.repeat(enc(hc), 4, 0)*255+.5).astype('u1')).save(OUT+'/horizon.png')
    json.dump(dict(sunDir=SUN.round(5).tolist(), sunE=SUNE.tolist(), sh=np.round(sh, 5).tolist(), A=A, M=M, rough=rough, N=N), open(OUT+'/sky.json', 'w'))
if __name__ == '__main__': main(sys.argv[1])
