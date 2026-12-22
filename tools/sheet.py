import sys; from PIL import Image
o, c, w = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]); a = [Image.open(f).convert('RGB') for f in sys.argv[4:]]; h = round(a[0].height*w/a[0].width); S = Image.new('RGB', (c*w, -(-len(a)//c)*h))
for i, x in enumerate(a): S.paste(x.resize((w, h), Image.LANCZOS), (i % c*w, i//c*h))
S.save(o, quality=92)
