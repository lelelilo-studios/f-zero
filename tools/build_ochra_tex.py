"""Rock and sand of Ochra: three scanned surfaces from Poly Haven (CC0), each packed into one picture: red and green lean of the surface, blue its tone against the mean.
The colours come from the beds (tools/ochra_land.py bands()), written here as a strip: rgb colour, alpha how massive the bed is.
usage: build_ochra_tex.py <folder with the 2k jpgs>"""
import sys, os, numpy as np, cv2
from PIL import Image
import ochra_land as o
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'assets', 'ochra', 'tex'); os.makedirs(OUT, exist_ok=True)
for name, src, k in (('cliff', 'cliff_side', 1.), ('smooth', 'sandstone_cracks', 1.), ('sand', 'gravelly_sand', 1.)):
    d = cv2.imread(f'{sys.argv[1]}/{src}_Diffuse.jpg')[..., ::-1].astype('f4')/255; n = cv2.imread(f'{sys.argv[1]}/{src}_nor_gl.jpg')[..., ::-1].astype('f4')/255; a = cv2.imread(f'{sys.argv[1]}/{src}_AO.jpg', 0).astype('f4')/255
    l = (d**2.2)@np.array([.4, .45, .15], 'f4'); n2 = np.tile(l, (3, 3)); h, w = l.shape; wide = cv2.GaussianBlur(n2, (0, 0), w/7)[h:2*h, w:2*w]; t = l/wide*(.55+.45*a/a.mean()); im = np.stack([n[..., 0], n[..., 1], np.clip(t*.5, 0, 1)], -1); im = cv2.resize(im, (1024, 1024), interpolation=cv2.INTER_AREA); Image.fromarray((im*255+.5).astype('u1')).save(f'{OUT}/{name}.jpg', quality=88, subsampling=0); print(name, os.path.getsize(f'{OUT}/{name}.jpg')//1000, 'kB', im.mean((0, 1)).round(3), im.std((0, 1)).round(3))
b = o.bands(); n = len(b); y = np.arange(n)*o.DS-60; m = np.zeros(n)
for top, bot, slope, mass in o.LAYERS: m[(y >= bot) & (y < top)] = mass
im = np.concatenate([b**(1/2.2), np.clip(m, 0, 1)[:, None]], 1); print('beds', n, 'massive', m.min(), m.max()); W = 2048; x = (np.arange(W)+.5)/W*n-.5; im = np.stack([np.interp(x, np.arange(n), im[:, c]) for c in range(4)], -1); Image.fromarray((im[None]*255+.5).astype('u1'), 'RGBA').save(OUT+'/beds.png'); print('beds.png', os.path.getsize(OUT+'/beds.png'))
