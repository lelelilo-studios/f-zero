"""blender -b --factory-startup -P tools/bl_pilots.py -- <pilot> <dir with pillows> <mesh.npz or -> [picture.png size samples expression view]
Builds one pilot (pilot_kit.py), writes its mesh for the game and, if asked, takes its portrait in Cycles with the same cloth."""
import bpy, sys, os, math, numpy as np, time; T0 = time.time()
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE); import pilot_kit as pk
from mathutils import Vector, Matrix
A = sys.argv[sys.argv.index('--')+1:]; NAME, DIR, OUT = A[:3]; sp = pk.P[NAME]; info = {}
b = np.load(f"{DIR}/{sp['ears']}_{sp['seed']}.npz"); body = {k: b[k] for k in b.files}; k = pk.build(NAME, body, info)
V = np.concatenate(k.V); AX = np.concatenate(k.A); UV = np.concatenate(k.uv); names = list(pk.M)
bpy.ops.wm.read_factory_settings(use_empty=True); sc = bpy.context.scene
me = bpy.data.meshes.new(NAME); me.from_pydata(V.tolist(), [], [f for f, _ in k.F]); mi = np.array([m for _, m in k.F]); ms = np.array(k.L); me.polygons.foreach_set('material_index', mi.astype('i4')); me.polygons.foreach_set('use_smooth', np.ones(len(mi), bool)); at = me.attributes.new('lodm', 'INT', 'FACE'); at.data.foreach_set('value', ms.astype('i4')); me.update()
ob = bpy.data.objects.new(NAME, me); sc.collection.objects.link(ob)
def attr(n, a): at = me.attributes.new(n, 'FLOAT', 'POINT'); at.data.foreach_set('value', a.astype('f4'))
attr('wind', AX[:, 0]); attr('aux', AX[:, 1]); at = me.attributes.new('flat', 'FLOAT_VECTOR', 'POINT'); at.data.foreach_set('vector', np.stack([np.nan_to_num(UV[:, 0]), np.nan_to_num(UV[:, 1]), np.isfinite(UV[:, 0])*1.], 1).ravel().astype('f4'))
print('PILOT', NAME, 'verts', len(V), 'faces', len(mi), 'sec', round(time.time()-T0, 1))
if OUT != '-':
    me.calc_loop_triangles(); t = len(me.loop_triangles); lv = np.empty(t*3, 'i4'); me.loop_triangles.foreach_get('vertices', lv); tm = np.empty(t, 'i4'); me.loop_triangles.foreach_get('material_index', tm); tp = np.empty(t, 'i4'); me.loop_triangles.foreach_get('polygon_index', tp); solid = (ms[tp] & 1) > 0; n = np.empty(len(V)*3, 'f4'); me.vertices.foreach_get('normal', n)
    from mathutils.bvhtree import BVHTree
    tree = BVHTree.FromPolygons([Vector(q) for q in V], [tuple(q) for q in lv.reshape(-1, 3)[solid].tolist()]); r = np.random.default_rng(1); H = r.normal(size=(28, 3)); H /= np.linalg.norm(H, axis=1, keepdims=True); NN = n.reshape(-1, 3); uq, ix = np.unique(np.round(np.concatenate([V, NN*.3], 1), 2), axis=0, return_index=True); D = H @ NN[ix].T; ao = np.zeros(len(ix)); HV = [Vector(h) for h in H]
    for j, i in enumerate(ix):
        for sg in (1, -1):                                                  # a sheet has two sides and may be wound either way
            p = Vector(V[i]+sg*NN[i]*.009); hit = tot = 0.
            for h, hv, c in zip(H, HV, sg*D[:, j]):
                if c < 0: hv = hv-2*float(c)*sg*Vector(NN[i]); c = -c
                tot += c; q = tree.ray_cast(p, hv, .8); hit += c*(1-(q[3]/.8)**.6) if q[0] else 0
            ao[j] = max(ao[j], 1-hit/tot)
            if ao[j] > .30: break
    _, inv = np.unique(np.round(np.concatenate([V, NN*.3], 1), 2), axis=0, return_inverse=True); ao = ao[inv.ravel()]
    np.savez_compressed(OUT, ao=ao.astype('f4'), v=V.astype('f4'), n=n.reshape(-1, 3), f=lv.reshape(-1, 3), m=tm, lod=ms[tp], wind=AX[:, 0].astype('f4'), aux=AX[:, 1].astype('f4'), uv=UV.astype('f4'), eyes=np.array(info['eyes']), mouth=np.array(info['mouth']), ez=info['ez'], ztop=info['ztop'])
if len(A) > 3:
    PNG, SIZE, SPP = A[3], A[4], int(A[5]); EXPR = A[6] if len(A) > 6 else 'smile'; VIEW = A[7] if len(A) > 7 else 'front'
    # what is not worn with this face goes
    hide = {'smile': ('openm', 'opent', 'wobble', 'squint'), 'open': ('smile', 'wobble', 'squint'), 'hurt': ('smile', 'openm', 'opent', 'eye', 'white', 'lid')}[EXPR]; bad = {pk.M[h] for h in hide}; import bmesh; bm = bmesh.new(); bm.from_mesh(me); lm = bm.faces.layers.int.get('lodm'); bmesh.ops.delete(bm, geom=[f for f in bm.faces if f.material_index in bad or not f[lm] & 1 or VIEW == 'portrait' and all(v.co.z < -.455 and v.co.y < -.62 for v in f.verts)], context='FACES'); bm.to_mesh(me); bm.free()
    img = bpy.data.images.load(os.path.join(HERE, '..', 'assets', 'cloth.webp')); img.colorspace_settings.name = 'Non-Color'
    TILE = dict(felt=3.0, knit=1.5, flannel=2.6, burlap=1.7, velvet=1.6, cord=1.35, sail=1.7, leather=3.2, quilt=1.05, web=5., rib=2.1, fleece=2.4)
    def material(mn):
        m = bpy.data.materials.new(mn); m.use_nodes = True; nt = m.node_tree; N, Lk = nt.nodes, nt.links; bs = N['Principled BSDF']; W = lambda a, b: Lk.new(a, b)
        def node(t, **kw):
            n = N.new(t)
            for q, z in kw.items(): setattr(n, q, z)
            return n
        def mth(op, *a):
            n = node('ShaderNodeMath', operation=op)
            for i, q in enumerate(a):
                if isinstance(q, (int, float)): n.inputs[i].default_value = q
                else: W(q, n.inputs[i])
            return n.outputs[0]
        def mixc(f, a, b2):
            n = node('ShaderNodeMix', data_type='RGBA')
            for i, q in ((0, f), (6, a), (7, b2)):
                if isinstance(q, (int, float)): n.inputs[i].default_value = q
                elif isinstance(q, (list, tuple)): n.inputs[i].default_value = (*q[:3], 1)
                else: W(q, n.inputs[i])
            return n.outputs[2]
        def at(name, vec=False): n = node('ShaderNodeAttribute', attribute_name=name); return n.outputs['Vector' if vec else 'Fac']
        H = pk.hexc; cloth, col = None, None
        if mn == 'body': cloth, c = sp['body']; col = H(c)
        elif mn == 'suit' and sp['suit']: cloth, c = sp['suit']; col = H(c)
        elif mn == 'scarf' and sp['scarf']: cloth, c = sp['scarf']; col = H(c)
        elif mn == 'trim': cloth, c = sp['trim']; col = H(c)
        elif mn == 'hat' and sp.get('hat'): cloth, c = sp['hat']; col = H(c)
        elif mn == 'hat': cloth, col = 'fleece', H('#efe2c4')
        elif mn == 'patch': cloth, col = 'felt', H(sp.get('hat2', '#f3ead6' if NAME != 'marlow' else '#f3ead6'))
        elif mn == 'mitt': cloth, col = 'felt', H(sp['mitt'])
        elif mn == 'leather': cloth, col = 'leather', H(sp['leather'])
        elif mn == 'belt': cloth, col = 'web', H(sp['belt'])
        elif mn in ('smile', 'openm', 'wobble', 'squint', 'mouth'): cloth, col = 'felt', H('#2a1512' if mn != 'mouth' else '#1b1a1c')
        elif mn == 'opent': cloth, col = 'felt', H('#e0685f')
        elif mn == 'white': cloth, col = None, H('#ffffff')
        elif mn == 'thread': cloth, col = None, H(sp['thread'])
        elif mn == 'lid': cloth, c = sp['body']; col = [q*.80 for q in H(c)]
        if cloth:
            fl = at('flat', True); sx = node('ShaderNodeSeparateXYZ'); W(fl, sx.inputs[0]); pos = node('ShaderNodeNewGeometry'); spx = node('ShaderNodeSeparateXYZ'); W(pos.outputs['Position'], spx.inputs[0]); nm = node('ShaderNodeSeparateXYZ'); W(pos.outputs['Normal'], nm.inputs[0])
            side = mth('GREATER_THAN', mth('ABSOLUTE', nm.outputs[0]), mth('ABSOLUTE', nm.outputs[1])); u = mth('ADD', mth('MULTIPLY', spx.outputs[0], mth('SUBTRACT', 1, side)), mth('MULTIPLY', spx.outputs[1], side)); top = mth('GREATER_THAN', mth('ABSOLUTE', nm.outputs[2]), .75); vv = mth('ADD', mth('MULTIPLY', spx.outputs[2], mth('SUBTRACT', 1, top)), mth('MULTIPLY', spx.outputs[1], top)); has = sx.outputs[2]
            U = mth('ADD', mth('MULTIPLY', sx.outputs[0], has), mth('MULTIPLY', u, mth('SUBTRACT', 1, has))); Vv = mth('ADD', mth('MULTIPLY', sx.outputs[1], has), mth('MULTIPLY', vv, mth('SUBTRACT', 1, has))); s = TILE[cloth]*(1.0 if mn in ('body', 'suit', 'lid') else 1.25); id = pk.F[cloth]
            fu = mth('MULTIPLY', mth('ADD', mth('FRACT', mth('MULTIPLY', U, s)), id % 4), .25); fv = mth('SUBTRACT', 1, mth('MULTIPLY', mth('ADD', mth('SUBTRACT', 1, mth('FRACT', mth('MULTIPLY', Vv, s))), id//4), 1/3)); cb = node('ShaderNodeCombineXYZ'); W(fu, cb.inputs[0]); W(fv, cb.inputs[1]); tx = node('ShaderNodeTexImage', image=img, interpolation='Cubic'); W(cb.outputs[0], tx.inputs[0]); sc3 = node('ShaderNodeSeparateColor'); W(tx.outputs[0], sc3.inputs[0]); h = sc3.outputs[2]
            bp = node('ShaderNodeBump'); bp.inputs['Strength'].default_value = 1.; bp.inputs['Distance'].default_value = dict(felt=.0035, knit=.026, flannel=.004, burlap=.015, velvet=.004, cord=.017, sail=.004, leather=.0045, quilt=.022, web=.003, rib=.014, fleece=.013)[cloth]; W(h, bp.inputs['Height']); W(bp.outputs[0], bs.inputs['Normal'])
            ns = node('ShaderNodeTexNoise'); ns.inputs['Scale'].default_value = 3.1; ns.inputs['Detail'].default_value = 4; W(pos.outputs['Position'], ns.inputs['Vector']); c0 = col
            if mn in ('body', 'lid') and sp.get('plaid'):
                def band(x, per, w, o): return mth('LESS_THAN', mth('ABSOLUTE', mth('SUBTRACT', mth('FRACT', mth('ADD', mth('DIVIDE', x, per), o)), .5)), w)
                p1, p2 = [H(q) for q in sp['plaid']]; q = mth('MULTIPLY', mth('ADD', band(U, .36, .20, .5), band(Vv, .36, .20, .5)), .36); c0 = mixc(q, c0, p2); l = mth('MAXIMUM', band(U, .36, .020, 0), band(Vv, .36, .020, 0)); c0 = mixc(mth('MULTIPLY', l, .8), c0, p1); l2 = mth('MAXIMUM', band(U, .36, .012, .5), band(Vv, .36, .012, .5)); c0 = mixc(mth('MULTIPLY', l2, .75), c0, H('#fff4dc'))
            if mn in ('body',) and sp.get('panels'):
                p1, p2 = [H(q) for q in sp['panels']]; dg = mth('ADD', mth('MULTIPLY', U, .42), Vv); c0 = mixc(mth('GREATER_THAN', dg, .43), c0, p1); lo = mth('LESS_THAN', mth('SUBTRACT', Vv, mth('MULTIPLY', U, .25)), -.33); c0 = mixc(lo, c0, p2)
                for e in (mth('SUBTRACT', dg, .43), mth('ADD', mth('SUBTRACT', Vv, mth('MULTIPLY', U, .25)), .33)): zz = mth('MULTIPLY', mth('LESS_THAN', mth('ABSOLUTE', mth('SUBTRACT', e, mth('MULTIPLY', mth('PINGPONG', mth('MULTIPLY', U, 30), .5), .030))), .006), 1); c0 = mixc(zz, c0, H('#f7edd2'))
            dep = dict(knit=.62, burlap=.66, cord=.60, quilt=.35, rib=.6, fleece=.55, web=.6).get(cloth, .34); lum = mth('ADD', 1-dep, mth('MULTIPLY', h, dep*1.35)); lum = mth('MULTIPLY', lum, mth('ADD', .80, mth('MULTIPLY', ns.outputs[0], .40))); vm = node('ShaderNodeVectorMath', operation='SCALE')
            if isinstance(c0, list): vm.inputs[0].default_value = c0
            else: W(c0, vm.inputs[0])
            W(lum, vm.inputs[3]); c1 = vm.outputs[0]
            if mn == 'body': c1 = mixc(mth('MULTIPLY', at('aux'), .62), c1, H('#ef6f78'))
            W(c1, bs.inputs['Base Color']); bs.inputs['Roughness'].default_value = dict(leather=.42, sail=.62, quilt=.42).get(cloth, .92); bs.inputs['Specular IOR Level'].default_value = .5 if cloth in ('leather', 'quilt') else .25; sh = dict(velvet=1.0, felt=.32, knit=.35, flannel=.4, fleece=.6, cord=.6, rib=.35, burlap=.15).get(cloth, 0); bs.inputs['Sheen Weight'].default_value = sh; bs.inputs['Sheen Roughness'].default_value = .35 if cloth == 'velvet' else .55; bs.inputs['Sheen Tint'].default_value = (*[min(1, .35+q) for q in (col or (1, 1, 1))], 1)
            if cloth not in ('leather', 'web', 'quilt'): bs.inputs['Subsurface Weight'].default_value = .12; bs.inputs['Subsurface Radius'].default_value = (.05, .03, .02); bs.inputs['Subsurface Scale'].default_value = .6
            if sp.get('glow') and mn == 'body': bs.inputs['Emission Color'].default_value = (*H('#ff9a2a'), 1); bs.inputs['Emission Strength'].default_value = .55
            if sp.get('glow') and mn == 'trim': bs.inputs['Emission Color'].default_value = (*H('#ffd070'), 1); bs.inputs['Emission Strength'].default_value = .35
        else:
            bs.inputs['Base Color'].default_value = (*(col or H('#808080')), 1); bs.inputs['Roughness'].default_value = .7
            if mn == 'eye': bs.inputs['Base Color'].default_value = (.004, .0035, .004, 1); bs.inputs['Roughness'].default_value = .04; bs.inputs['Coat Weight'].default_value = 1
            if mn == 'white': bs.inputs['Emission Color'].default_value = (1, 1, 1, 1); bs.inputs['Emission Strength'].default_value = .22; bs.inputs['Roughness'].default_value = .35
            if mn == 'metal': bs.inputs['Base Color'].default_value = (*pk.hexc(sp['metal']), 1); bs.inputs['Metallic'].default_value = 1; bs.inputs['Roughness'].default_value = .24
            if mn == 'glass': bs.inputs['Base Color'].default_value = (*pk.hexc(sp.get('lens', '#cfe6ee' if 'eyeshade' not in sp['gear'] else '#1f9a5a')), 1); bs.inputs['Transmission Weight'].default_value = .9 if 'eyeshade' in sp['gear'] or 'safety' in sp['gear'] else .55; bs.inputs['Roughness'].default_value = .03; bs.inputs['Coat Weight'].default_value = 1; bs.inputs['IOR'].default_value = 1.12
            if mn in ('plastic', 'plastic2'): bs.inputs['Base Color'].default_value = (*pk.hexc(sp.get(mn, '#888888')), 1); bs.inputs['Roughness'].default_value = .26; bs.inputs['Coat Weight'].default_value = .6; bs.inputs['Coat Roughness'].default_value = .08
            if mn == 'lamp': c = pk.hexc(dict(nori='#4fd8ff', pip='#fff0c4').get(NAME, '#4fd8ff')); bs.inputs['Base Color'].default_value = (*c, 1); bs.inputs['Emission Color'].default_value = (*c, 1); bs.inputs['Emission Strength'].default_value = 2.4
        return m
    for mn in names: me.materials.append(material(mn))
    dg = bpy.data.objects.new('cam', bpy.data.cameras.new('cam')); sc.collection.objects.link(dg); sc.camera = dg; dg.data.lens = 70
    d, h, az, tgt = {'front': (4.0, .32, .30, (0, 0, .0)), 'back': (4.6, .9, math.pi+.42, (0, 0, .08)), 'side': (4.6, .4, 1.35, (0, 0, .08)), 'face': (2.6, .10, .16, (0, 0, .02)), 'portrait': (3.65, .22, .30, (.0, 0, .075))}[VIEW]; dg.location = (math.sin(az)*d, -math.cos(az)*d, h); dg.rotation_euler = (Vector(tgt)-dg.location).to_track_quat('-Z', 'Y').to_euler()
    def area(p, size, e, c, t=(0, 0, .1)): l = bpy.data.lights.new('a', 'AREA'); l.size = size; l.energy = e; l.color = c; o = bpy.data.objects.new('a', l); o.location = p; o.rotation_euler = (Vector(t)-o.location).to_track_quat('-Z', 'Y').to_euler(); sc.collection.objects.link(o)
    s = -1 if VIEW == 'back' else 1; area((-2.6*s, -3.0*s, 2.8), 1.6, 230, (1, .90, .76)); area((3.6*s, -1.6*s, .8), 2.4, 60, (.62, .80, 1)); area((1.6*s, 3.0*s, 2.2), 1.4, 260, (1, .72, .42)); area((-2.6*s, 2.4*s, .6), 1.4, 120, (.45, .72, 1))
    w = bpy.data.worlds.new('w'); sc.world = w; w.use_nodes = True; w.node_tree.nodes['Background'].inputs[0].default_value = (.16, .22, .34, 1); w.node_tree.nodes['Background'].inputs[1].default_value = .55
    r = sc.render; r.engine = 'CYCLES'; c = sc.cycles; c.samples = SPP; c.use_denoising = True; c.use_adaptive_sampling = True; c.adaptive_threshold = .03; c.max_bounces = 6; X, Y = [int(q) for q in SIZE.split('x')]; r.resolution_x = X; r.resolution_y = Y; r.film_transparent = True; sc.view_settings.view_transform = 'Khronos PBR Neutral'; sc.view_settings.exposure = -.12; r.image_settings.color_mode = 'RGBA'; r.filepath = PNG; bpy.ops.render.render(write_still=True); print('SHOT', NAME, 'sec', round(time.time()-T0, 1))
