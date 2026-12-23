"""Pictures of the pilots for the interface, from the Cycles renders of bl_pilots.py. python3 tools/pack_faces.py <dir with name_expression.png>
assets/pilots/<name>.webp, and assets/faces.webp: twelve across, smile / open / hurt down."""
import sys, os
from PIL import Image
P = 'lumina nori pip tansy mochi wren biscuit juno quill sorrel moss marlow'.split()          # in the order of src/pilots.js
D = sys.argv[1]; os.makedirs('assets/pilots', exist_ok=True); C = 160; sheet = Image.new('RGBA', (C * len(P), C * 3))
for i, n in enumerate(P):
    for j, e in enumerate(('smile', 'open', 'hurt')):
        im = Image.open(f'{D}/{n}_{e}.png').convert('RGBA')
        if j == 0:
            im.save(f'assets/pilots/{n}.webp', quality=86, alpha_quality=92, method=6); a = im.getchannel('A').point(lambda v: 255 if v > 90 else 0); box = a.getbbox()
            # the face: across the whole cushion, from the brow down to the scarf
            w = box[2] - box[0]; cx = (box[0] + box[2]) / 2; s = w * .90; cy = box[1] + (box[3] - box[1]) * .385; crop = tuple(int(round(v)) for v in (cx - s / 2, cy - s / 2, cx + s / 2, cy + s / 2))
        sheet.paste(im.crop(crop).resize((C, C), Image.LANCZOS), (i * C, j * C))
sheet.save('assets/faces.webp', quality=88, alpha_quality=92, method=6); print('faces', os.path.getsize('assets/faces.webp') // 1024, 'kB; portraits', sum(os.path.getsize(f'assets/pilots/{n}.webp') for n in P) // 1024, 'kB')
