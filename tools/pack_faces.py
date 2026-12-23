"""Pictures of the pilots for the interface, from the Cycles renders of bl_pilots.py. python3 tools/pack_faces.py <dir with name_expression.png>
assets/pilots/<name>.webp, and assets/faces.webp: twelve across, smile / open / hurt down. assets/faces_s.webp is the same
sheet for labels and tables: closer on the eyes and mouth, and brought down to size here rather than by the browser."""
import sys, os
from PIL import Image, ImageFilter, ImageEnhance
P = 'lumina nori pip tansy mochi wren biscuit juno quill sorrel moss marlow'.split()          # in the order of src/pilots.js
D = sys.argv[1]; os.makedirs('assets/pilots', exist_ok=True); C = 160; sheet = Image.new('RGBA', (C * len(P), C * 3)); K = 80; small = Image.new('RGBA', (K * len(P), K * 3))
for i, n in enumerate(P):
    for j, e in enumerate(('smile', 'open', 'hurt')):
        im = Image.open(f'{D}/{n}_{e}.png').convert('RGBA')
        if j == 0:
            im.save(f'assets/pilots/{n}.webp', quality=86, alpha_quality=92, method=6); a = im.getchannel('A').point(lambda v: 255 if v > 90 else 0); box = a.getbbox()
            # the face: across the whole cushion, from the brow down to the scarf
            w = box[2] - box[0]; cx = (box[0] + box[2]) / 2; s = w * .90; cy = box[1] + (box[3] - box[1]) * .385; crop = tuple(int(round(v)) for v in (cx - s / 2, cy - s / 2, cx + s / 2, cy + s / 2)); t = s * .80; cy += s * .045; close = tuple(int(round(v)) for v in (cx - t / 2, cy - t / 2, cx + t / 2, cy + t / 2))
        sheet.paste(im.crop(crop).resize((C, C), Image.LANCZOS), (i * C, j * C)); f = im.crop(close).resize((K, K), Image.LANCZOS); a = f.getchannel('A'); f = ImageEnhance.Brightness(f.convert('RGB')).enhance(1.14).filter(ImageFilter.UnsharpMask(1.1, 70, 2)); f.putalpha(a); small.paste(f, (i * K, j * K))
sheet.save('assets/faces.webp', quality=88, alpha_quality=92, method=6); small.save('assets/faces_s.webp', quality=90, alpha_quality=92, method=6); print('faces', os.path.getsize('assets/faces.webp') // 1024, 'kB; portraits', sum(os.path.getsize(f'assets/pilots/{n}.webp') for n in P) // 1024, 'kB')
