"""blender -b --factory-startup -P tools/bl_pillow.py -- <ears> <seed> <out.npz>
Sews two sheets of cloth together along their rim and blows them up, so that the creases of a pilot's pillow are those of a real one.
Axes: x to its left hand side as seen from the front, -y the front, z up. Out: verts, faces, uv (metres on the flat cloth), side (1 front, -1 back)."""
import bpy, sys, numpy as np, time; T0 = time.time()
A = sys.argv[sys.argv.index('--')+1:]; EARS, SEED, OUT = A[0], int(A[1]), A[2]; rng = np.random.default_rng(SEED)
bpy.ops.wm.read_factory_settings(use_empty=True); sc = bpy.context.scene
W, H, NX, NY = .665, .725, 74, 82
EAR = dict(pinched=(-.012, .42, .4), cat=(.105, .58, .30), round=(-.115, .50, 1.1), tassel=(.005, .40, .5), none=(0, .4, 1))[EARS]
ss = lambda a, b, x: (lambda t: t*t*(3-2*t))(np.clip((x-a)/(b-a), 0, 1))
def flat(u, v):
    x = u*W*(1+.062*(1-v*v)**1.3); z = v*H*(1+.020*(1-u*u)); e = ss(1-EAR[1], 1, abs(u))*ss(1-EAR[1], 1, v); x = x+np.sign(u)*e*EAR[0]*.45*EAR[2]; z = z+e*EAR[0]
    e2 = ss(.55, 1, abs(u))*ss(.55, 1, -v); return x-np.sign(u)*e2*.085, z+e2*.085
U, V = np.meshgrid(np.linspace(-1, 1, NX), np.linspace(-1, 1, NY)); X, Z = flat(U, V)
wob = sum(rng.normal(0, .0035, 1)*np.sin(U*k*2.1+rng.random()*6)*np.cos(V*k*1.7+rng.random()*6) for k in range(1, 7)); X = X+wob; Z = Z+np.roll(wob, 3, 0)
rim = (abs(U) == 1) | (abs(V) == 1); n = NX*NY; ib = np.arange(n); ib[~rim.ravel()] = n+np.arange((~rim).sum()); th = .012*((1-U**2)*(1-V**2))**.5
P = np.concatenate([np.stack([X.ravel(), -th.ravel(), Z.ravel()], 1), np.stack([X.ravel(), th.ravel(), Z.ravel()], 1)[~rim.ravel()]]); F = []
for j in range(NY-1):
    for i in range(NX-1):
        a, b, c, d = j*NX+i, j*NX+i+1, (j+1)*NX+i+1, (j+1)*NX+i; F.append((a, b, c, d)); F.append((ib[d], ib[c], ib[b], ib[a]))
me = bpy.data.meshes.new('p'); me.from_pydata(P.tolist(), [], [tuple(int(k) for k in f) for f in F]); me.update(); ob = bpy.data.objects.new('p', me); sc.collection.objects.link(ob)
g = ob.vertex_groups.new(name='seam'); R = np.zeros(len(P)); R[:n] = rim.ravel()
near = np.concatenate([np.minimum(1-abs(U), 1-abs(V)).ravel(), np.minimum(1-abs(U), 1-abs(V)).ravel()[~rim.ravel()]])
for i, r in enumerate(near): g.add([i], float(max(0, 1-r/.07)), 'REPLACE')
m = ob.modifiers.new('c', 'CLOTH'); s = m.settings; s.quality = 7; s.mass = .25; s.air_damping = 3; s.tension_stiffness = s.compression_stiffness = 38; s.shear_stiffness = 16; s.bending_stiffness = .35; s.tension_damping = s.compression_damping = s.shear_damping = 12; s.bending_damping = 1.2
s.use_pressure = True; s.uniform_pressure_force = 7.5; s.effector_weights.gravity = 0; s.vertex_group_shrink = 'seam'; s.shrink_min = -.015; s.shrink_max = .085; m.collision_settings.use_collision = False; m.collision_settings.use_self_collision = False; m.point_cache.frame_end = 46
for f in range(1, 47): sc.frame_set(f)
ev = ob.evaluated_get(bpy.context.evaluated_depsgraph_get()); q = np.empty(len(P)*3); ev.data.vertices.foreach_get('co', q); q = q.reshape(-1, 3); q -= [0, (q[:, 1].max()+q[:, 1].min())/2, 0]
uv = np.concatenate([np.stack([X.ravel(), Z.ravel()], 1), np.stack([X.ravel(), Z.ravel()], 1)[~rim.ravel()]]); side = np.concatenate([np.ones(n), -np.ones((~rim).sum())]); side[:n][rim.ravel()] = 0
UVn = np.concatenate([np.stack([U.ravel(), V.ravel()], 1), np.stack([U.ravel(), V.ravel()], 1)[~rim.ravel()]])
np.savez_compressed(OUT, v=q.astype('f4'), f=np.array(F, 'i4'), uv=uv.astype('f4'), p=UVn.astype('f4'), side=side.astype('f4'), nx=NX, ny=NY); print('PILLOW', EARS, SEED, 'size', np.round(q.max(0)-q.min(0), 3), 'sec', round(time.time()-T0, 1))
