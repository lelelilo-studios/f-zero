"""python3 -I tools/build_orbit.py <NASA picture GSFC_20171208_Archive_e002165, 5600x7200> : the cloud deck seen from orbit -> assets/orbit.webp
A 1000 km square of real stratocumulus off Peru (MODIS, NASA GSFC, public domain), reduced to how much cloud there is and made to tile."""
import sys, os, numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter, zoom
Image.MAX_IMAGE_PIXELS = None; OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'assets', 'orbit.webp')
a = np.asarray(Image.open(sys.argv[1]).convert('RGB'), np.float32)/255; g = a[..., 0]*.75+a[..., 1]*.25; N, M = 4096, 760; x0, y0 = 560, 900
c = g[y0:y0+N+M, x0:x0+N+M]; lo = gaussian_filter(c, 420); c = np.clip(c-(lo-lo.mean())*.45, 0, 1)                 # level the very broad brightness, or the tile shows as a chequerboard
rng = np.random.default_rng(4); nz = gaussian_filter(rng.normal(size=(N, N)), 34, mode='wrap'); nz /= nz.std()
def lap(t, ax):                                                                                    # fold the overhang back over the start through a ragged seam
    t = np.moveaxis(t, ax, 0); n = t.shape[1]; w = np.clip((np.arange(M)[:, None]/M-.5)*2.6+.5+zoom(nz, (1, n/N), order=1)[:M, :n]*.22, 0, 1); w = w*w*(3-2*w); o = t[:N].copy(); o[:M] = t[N:N+M]*(1-w)+t[:M]*w; return np.moveaxis(o, 0, ax)
c = lap(lap(c, 0), 1); c = np.clip((c-.05)/1.02, 0, 1); im = Image.fromarray((c**.8*255).astype(np.uint8)).resize((2048, 2048), Image.LANCZOS); im.save(OUT, quality=72, method=6); print(os.path.getsize(OUT)//1024, 'KB', c.mean())
if len(sys.argv) > 2: t = Image.new('L', (4096, 4096)); [t.paste(im, (i*2048, j*2048)) for i in (0, 1) for j in (0, 1)]; t.resize((1400, 1400), Image.LANCZOS).save(sys.argv[2])
