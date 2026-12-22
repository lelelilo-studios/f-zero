"""blender -b --factory-startup -P bl_impostor.py -- model.gltf object_prefix out_prefix [cell]
Renders 8 azimuths x 2 elevations of a scanned plant: albedo, normal, ambient occlusion, coverage."""
import bpy, sys, math, mathutils
f, pre, out = sys.argv[sys.argv.index('--')+1:][:3]; CELL = 256
bpy.ops.wm.read_factory_settings(use_empty=True); bpy.ops.import_scene.gltf(filepath=f)
sc = bpy.context.scene; keep = [o for o in bpy.data.objects if o.type == 'MESH' and o.name.startswith(pre)][:1]
for o in list(bpy.data.objects):
    if o not in keep: bpy.data.objects.remove(o)
o = keep[0]; bpy.context.view_layer.update(); B = [o.matrix_world@mathutils.Vector(c) for c in o.bound_box]; lo = [min(b[i] for b in B) for i in range(3)]; hi = [max(b[i] for b in B) for i in range(3)]
cx, cy = (lo[0]+hi[0])/2, (lo[1]+hi[1])/2; H = hi[2]-lo[2]; rad = max(math.hypot(b[0]-cx, b[1]-cy) for b in B); S = max(H, 2*rad*.86)*1.06; cz = lo[2]+H/2
cam = bpy.data.objects.new('c', bpy.data.cameras.new('c')); sc.collection.objects.link(cam); cam.data.type = 'ORTHO'; cam.data.ortho_scale = S; cam.data.clip_end = 500; sc.camera = cam
sc.render.engine = 'CYCLES'; sc.cycles.samples = 40; sc.cycles.use_denoising = False; sc.cycles.max_bounces = 1; sc.cycles.pixel_filter_type = 'BLACKMAN_HARRIS'; sc.render.film_transparent = True; sc.render.resolution_x = sc.render.resolution_y = CELL; sc.render.threads_mode = 'FIXED'; sc.render.threads = 2
w = bpy.data.worlds.new('w'); sc.world = w; w.light_settings.distance = S*.22
vl = sc.view_layers[0]; vl.use_pass_diffuse_color = True; vl.use_pass_normal = True; vl.use_pass_ambient_occlusion = True
sc.render.image_settings.media_type = 'MULTI_LAYER_IMAGE' if hasattr(sc.render.image_settings, 'media_type') else None
sc.render.image_settings.file_format = 'OPEN_EXR_MULTILAYER'
for e, el in enumerate((4, 34)):
    for a in range(8):
        az = a*math.pi/4; d = mathutils.Vector((math.cos(az)*math.cos(math.radians(el)), math.sin(az)*math.cos(math.radians(el)), math.sin(math.radians(el))))
        cam.location = mathutils.Vector((cx, cy, cz))+d*(S*3); cam.rotation_euler = (-d).to_track_quat('-Z', 'Y').to_euler(); sc.render.filepath = f'{out}_{e}{a}.exr'; bpy.ops.render.render(write_still=True)
open(out+'.txt', 'w').write(f'{S} {H} {rad}')
