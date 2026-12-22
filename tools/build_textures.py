"""Resizes the CC0 scans used by the game and paints the (fictional) sponsor panels."""
import sys, os, numpy as np
from PIL import Image, ImageDraw, ImageFont, ImageFilter
SRC = sys.argv[1]; FONT = sys.argv[2]; OUT = os.path.join(os.path.dirname(__file__), '..', 'assets', 'tex')
os.makedirs(OUT, exist_ok=True)
def rs(a, m, n, name, q=88, gray=False):
    im = Image.open(f'{SRC}/{a}/{m}.jpg').convert('L' if gray else 'RGB').resize((n, n), Image.LANCZOS); im.save(f'{OUT}/{name}.jpg', quality=q, subsampling=0)
rs('asphalt_pit_lane', 'Diffuse', 1024, 'asphalt_d'); rs('asphalt_pit_lane', 'nor_gl', 1024, 'asphalt_n', 90); rs('asphalt_pit_lane', 'Rough', 512, 'asphalt_r', 85, True)
rs('marble_cliff_05', 'Diffuse', 2048, 'rock_d', 86); rs('marble_cliff_05', 'nor_gl', 2048, 'rock_n', 88)
rs('rock_boulder_dry', 'Diffuse', 1024, 'rock2_d', 86); rs('rock_boulder_dry', 'nor_gl', 1024, 'rock2_n', 88)
rs('concrete_layers_02', 'Diffuse', 1024, 'conc_d', 86); rs('concrete_layers_02', 'nor_gl', 1024, 'conc_n', 88)
rs('aerial_rocks_04', 'Diffuse', 1024, 'scrub_d', 84); rs('aerial_rocks_04', 'nor_gl', 1024, 'scrub_n', 86)
# 8 panels, each 48 m x 0.77 m of barrier -> 4096 x 128 per row
W, H = 4096, 128; F = lambda n, s: ImageFont.truetype(f'{FONT}/{n}.ttf', s)
rows = [('#ECE7DC', '#15181C', 'HALDEN AERO', 'KronaOne-Regular', 58, 'bar'), ('#0E2A33', '#F2F0E8', 'SEVENTH TIDE', 'UnicaOne-Regular', 92, 'wave'), ('#D8451B', '#FFF6EC', 'ORRERY WORKS', 'SairaExtraCondensed-Bold', 104, 'ring'), ('#F3F1EC', '#0B5D63', 'MERROW DEEPWATER', 'KronaOne-Regular', 50, 'wave'),
        ('#121316', '#D9C48A', 'NOCTURNE', 'PlayfairDisplaySC-Bold', 84, 'none'), ('#E9E5DB', '#7A1F16', 'BRANDT & SONS', 'PlayfairDisplaySC-Bold', 80, 'bar'), ('#18324F', '#FFFFFF', 'KITTIWAKE AIR FERRY', 'SairaExtraCondensed-SemiBold', 100, 'bar'), ('#F4B81F', '#141414', 'PALLAS ICE', 'UnicaOne-Regular', 96, 'ring')]
S = Image.new('RGB', (W, H*8))
for i, (bg, fg, t, fn, sz, mark) in enumerate(rows):
    r = Image.new('RGB', (W, H), bg); d = ImageDraw.Draw(r); f = F(fn, sz); tw = d.textlength(t, font=f); x = 90; gap = 210
    while x < W-tw*.6:
        cy = H//2
        if mark == 'ring': d.ellipse((x, cy-34, x+68, cy+34), outline=fg, width=9); d.ellipse((x+25, cy-9, x+43, cy+9), fill=fg)
        if mark == 'wave':
            for q in range(3): d.line([(x+k*1.4, cy-22+q*22+9*np.sin(k*.22+q)) for k in range(52)], fill=fg, width=7, joint='curve')
        if mark == 'bar':
            for q in range(3): d.polygon([(x+q*24, cy+32), (x+q*24+14, cy+32), (x+q*24+34, cy-32), (x+q*24+20, cy-32)], fill=fg)
        X = x+(100 if mark != 'none' else 0); b = d.textbbox((0, 0), t, font=f); d.text((X, cy-(b[1]+b[3])/2), t, font=f, fill=fg); x = X+tw+gap
    a = np.asarray(r).astype(float); n = np.random.default_rng(i).normal(0, 1, (H//2, W//2)); n = np.asarray(Image.fromarray(n.astype('f4')).resize((W, H), Image.BICUBIC)); a = a*(1+.012*n[..., None]); S.paste(Image.fromarray(np.clip(a, 0, 255).astype('u1')), (0, H*i))
S.save(f'{OUT}/banner.jpg', quality=90, subsampling=0); print(sum(os.path.getsize(f'{OUT}/{f}') for f in os.listdir(OUT))/1e6, 'MB')
