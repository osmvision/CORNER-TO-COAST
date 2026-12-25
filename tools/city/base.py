"""What the other scripts share: the kits, the light and the camera."""
import bpy,os,math,sys
from mathutils import Vector
# The folder with the unpacked kits, where the pictures are written too: see README.md.
ROOT=os.environ["CITY_WORK"].replace("\\","/")
KIT=ROOT+"/x/downtown/Exports/glTF (Godot)/"
_c={}
def reset():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    s=bpy.context.scene; s.render.engine='CYCLES'
    try:
        p=bpy.context.preferences.addons['cycles'].preferences
        for t in ('OPTIX','CUDA'):
            try:
                p.compute_device_type=t; p.get_devices()
                for d in p.devices: d.use=d.type!='CPU'
                if any(d.use for d in p.devices): s.cycles.device='GPU'; print('GPU',t); break
            except Exception as e: print(e)
    except Exception as e: print(e)
    s.cycles.samples=48; s.cycles.use_denoising=True; s.render.film_transparent=True
    s.view_settings.view_transform='Standard'; s.render.image_settings.file_format='PNG'; s.render.image_settings.color_mode='RGBA'
    _c.clear(); return s
def piece(name,loc=(0,0,0),rot=0,scale=(1,1,1),folder=None):
    """Kit axes in Blender: x right, z up, front towards -y (checked by eye)."""
    key=name
    if key not in _c:
        before=set(bpy.data.objects)
        bpy.ops.import_scene.gltf(filepath=(folder or KIT)+name+'.gltf')
        new=[o for o in bpy.data.objects if o not in before]
        _c[key]=[(o.data,o.matrix_world.copy()) for o in new if o.type=='MESH']
        for o in new: bpy.data.objects.remove(o)
    from mathutils import Matrix
    out=[]
    M=Matrix.Translation(loc)@Matrix.Rotation(rot,4,'Z')@Matrix.Diagonal((*scale,1))
    for d,m in _c[key]:
        o=bpy.data.objects.new(name,d); bpy.context.collection.objects.link(o); o.matrix_world=M@m; out.append(o)
    return out
def sun(rot,energy,color=(1,.93,.8),angle=.03):
    l=bpy.data.lights.new('s','SUN'); l.energy=energy; l.color=color; l.angle=angle
    o=bpy.data.objects.new('s',l); bpy.context.collection.objects.link(o); o.rotation_euler=rot; return o
def world(c,s):
    w=bpy.data.worlds.new('w'); bpy.context.scene.world=w; w.use_nodes=True
    b=w.node_tree.nodes.get('Background') or w.node_tree.nodes.new('ShaderNodeBackground')
    b.inputs[0].default_value=(*c,1); b.inputs[1].default_value=s; return w
def cam(loc,rot,ortho,w,h):
    s=bpy.context.scene
    c=bpy.data.cameras.new('c'); c.type='ORTHO'; c.ortho_scale=ortho; c.clip_end=500
    o=bpy.data.objects.new('c',c); bpy.context.collection.objects.link(o); o.location=loc; o.rotation_euler=rot; s.camera=o
    s.render.resolution_x=w; s.render.resolution_y=h; s.render.resolution_percentage=100; return o
def shot(path):
    bpy.context.scene.render.filepath=path; bpy.ops.render.render(write_still=True)
