"""Cuts the frames written by film.cjs to the race music (174 bpm: every cut lands on a beat) and lays the titles over it.
python3 tools/cut_film.py frames_dir fonts_dir out.mp4      fonts_dir holds the Saira .ttf files (the game ships them as .woff2)"""
import os, subprocess, sys
from PIL import Image, ImageDraw, ImageFont
src, fonts, out = sys.argv[1:4]; FPS = 30; BEAT = 60 / 174 * FPS
CUT = [('a_bay', 8, 0), ('b_grid', 4, 1), ('c_needles', 12, 0), ('d_tunnel', 10, 2), ('e_leap', 6, 6), ('f_cormorant', 8, 6), ('g_corkscrew', 10, 8), ('h_line', 6, 2), ('i_end', 8, 0)]
files, beat = [], 0
for name, n, off in CUT:
    a, b = round(beat * BEAT), round((beat + n) * BEAT); beat += n; have = sorted(f for f in os.listdir(f'{src}/{name}') if f.endswith('.jpg'))
    off = min(off, len(have) - (b - a)); assert off >= 0, (name, len(have), b - a); files += [f'{src}/{name}/{have[off + i]}' for i in range(b - a)]
W, H = Image.open(files[0]).size; end = len(files); card = round(8 * BEAT); total = end + card
F = lambda f, px: ImageFont.truetype(f'{fonts}/{f}.ttf', round(px * H / 1080))
big, small = F('SairaExtraCondensed-Bold', 210), F('SairaSemiCondensed-Medium', 33)
def spaced(d, xy, s, f, fill, track):
    x, y = xy
    for c in s: d.text((x, y), c, font=f, fill=fill, anchor='ls'); x += d.textlength(c, font=f) + track
    return x - track - xy[0]
def title(cx=None):
    im = Image.new('RGBA', (W, H)); d = ImageDraw.Draw(im); k = H / 1080; w = spaced(d, (0, -9999), 'OVERTIDE', big, 'white', 9 * k); s = 'Saltglass Strait Grand Circuit'; w2 = d.textlength(s, font=small)
    x = 112 * k if cx is None else cx - w / 2; y = 880 * k if cx is None else 590 * k; spaced(d, (x, y), 'OVERTIDE', big, (246, 243, 235, 255), 9 * k); d.text((x + 4 * k if cx is None else cx - w2 / 2, y + 62 * k), s, font=small, fill=(246, 243, 235, 220), anchor='ls'); return im
open_t, end_t = title(), title(W / 2); shade = Image.new('L', (1, H)); shade.putdata([round(150 * max(0, (y / H - .52) / .48) ** 1.2) for y in range(H)]); shade = shade.resize((W, H)); black = Image.new('RGB', (W, H))
def ease(x): x = min(1, max(0, x)); return x * x * (3 - 2 * x)
def over(im, ov, a):
    if a <= 0: return im
    m = ov.getchannel('A').point(lambda v: round(v * a)); im = im.copy(); im.paste(ov.convert('RGB'), (0, 0), m); return im
t0 = 60 / 174 * 4 * 5; ff = subprocess.Popen(['ffmpeg', '-v', 'error', '-y', '-f', 'rawvideo', '-pix_fmt', 'rgb24', '-s', f'{W}x{H}', '-r', str(FPS), '-i', '-', '-ss', f'{t0:.4f}', '-i', 'assets/audio/race-beat.mp3', '-ss', f'{t0:.4f}', '-i', 'assets/audio/race-tune.mp3', '-t', f'{total / FPS:.3f}', '-filter_complex', f'[1:a][2:a]amix=2:normalize=0,volume=-2.5dB,alimiter=limit=0.82:attack=4:release=80:level=false,afade=t=in:st=0:d=0.25,afade=t=out:st={end / FPS + .1:.3f}:d={card / FPS - .15:.3f}', '-c:v', 'libx264', '-preset', 'slow', '-crf', '18', '-pix_fmt', 'yuv420p', '-color_primaries', 'bt709', '-color_trc', 'bt709', '-colorspace', 'bt709', '-vf', 'scale=out_color_matrix=bt709:out_range=tv', '-c:a', 'aac', '-b:a', '224k', '-movflags', '+faststart', out], stdin=subprocess.PIPE)
first = round(CUT[0][1] * BEAT)
for i in range(total):
    if i < end:
        im = Image.open(files[i]).convert('RGB')
        if i < first: a = ease((i - 6) / 16) * (1 - ease((i - first + 12) / 11)); im = Image.composite(black, im, shade.point(lambda v: round(v * a))); im = over(im, open_t, a)
        if i < 10: im = Image.blend(black, im, ease((i + 1) / 10))
        if i > end - 9: im = Image.blend(im, black, ease((i - end + 9) / 9))
    else: j = i - end; im = over(black, end_t, ease(j / 9) * (1 - ease((j - card + 16) / 14)))
    ff.stdin.write(im.tobytes())
ff.stdin.close(); assert ff.wait() == 0; print(out, total, 'frames', round(total / FPS, 1), 's')
