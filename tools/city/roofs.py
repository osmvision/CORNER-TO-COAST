"""Roofs from above, the pavement and the plain materials."""
import sys; A=sys.argv[sys.argv.index('--')+1:]; sys.path.insert(0,A[0])
from base import *
import random
NIGHT='dusk' in A; OUT=ROOT+('/dusk' if NIGHT else '/day'); os.makedirs(OUT,exist_ok=True)
T=KIT
def tex(img,color,size,rough=.9):
    m=bpy.data.materials.new('t'); m.use_nodes=True; t=m.node_tree; b=t.nodes['Principled BSDF']; b.inputs['Roughness'].default_value=rough
    i=t.nodes.new('ShaderNodeTexImage'); i.image=bpy.data.images.load(T+img); g=t.nodes.new('ShaderNodeNewGeometry'); mp=t.nodes.new('ShaderNodeMapping'); mp.inputs['Scale'].default_value=(1/size,)*3
    t.links.new(g.outputs['Position'],mp.inputs[0]); t.links.new(mp.outputs[0],i.inputs[0])
    mix=t.nodes.new('ShaderNodeMix'); mix.data_type='RGBA'; mix.blend_type='MULTIPLY'; mix.inputs[0].default_value=1; mix.inputs[7].default_value=(*color,1)
    t.links.new(i.outputs[0],mix.inputs[6]); t.links.new(mix.outputs[2],b.inputs['Base Color']); return m
def flat(c,e=0):
    m=bpy.data.materials.new('f'); m.use_nodes=True; b=m.node_tree.nodes['Principled BSDF']; b.inputs['Base Color'].default_value=(*c,1); b.inputs['Roughness'].default_value=.6
    if e: b.inputs['Emission Color'].default_value=(*c,1); b.inputs['Emission Strength'].default_value=e
    return m
def box(x,y,z,w,d,h,m):
    bpy.ops.mesh.primitive_cube_add(size=1,location=(x,y,z+h/2)); o=bpy.context.object; o.scale=(w,d,h); o.data.materials.append(m); return o
def cyl(x,y,z,r,h,m):
    bpy.ops.mesh.primitive_cylinder_add(radius=r,depth=h,location=(x,y,z+h/2)); bpy.context.object.data.materials.append(m)
def light(x,y,z,c,e):
    if not NIGHT: return
    l=bpy.data.lights.new('l','POINT'); l.energy=e; l.color=c; l.shadow_soft_size=.15; o=bpy.data.objects.new('l',l); bpy.context.collection.objects.link(o); o.location=(x,y,z); o.visible_camera=False
LIT=(1,.5,.15)
for k,(kind,W,D) in enumerate([('roof0',12,12),('roof1',12,8),('roof2',12,12),('roof3',8,12),('roof4',12,12)]):
    s=reset(); s.cycles.samples=48; R=random.Random(k+7)
    tar=tex('T_Concrete_Asphalt_BaseColor.png',[(1.5,1.35,1.3),(2.6,2.4,2.3),(1.9,1.6,1.45),(2.3,2.2,2.25),(2.0,1.75,1.7)][k],5); con=tex('T_Concrete_BaseColor.png',(1.15,1.02,.9),4); dark=flat((.05,.05,.055)); met=flat((.3,.31,.35)); red=tex('T_RedBrick_BaseColor.png',(1,.8,.7),4); wood=flat((.32,.2,.12))
    box(0,0,-.1,W,D,.1,tar)
    for sx,sy,w,d in((0,D/2-.2,W,.4),(0,-D/2+.2,W,.4),(W/2-.2,0,.4,D),(-W/2+.2,0,.4,D)): box(sx,sy,0,w,d,.75,con)
    # Patches and seams in the tar, silver paint where it leaked.
    for i in range(6): box(R.uniform(-W/2.6,W/2.6),R.uniform(-D/2.6,D/2.6),0,R.uniform(1,3.4),R.uniform(.6,2),.01+i*.002,tex('T_Concrete_Asphalt_BaseColor.png',[(.9,.8,.8),(3.2,3.1,3.2),(1.2,1.0,.95)][i%3],3))
    for i in range(1,6): box(-W/2+i*W/6,0,0,.06,D-.8,.03,dark)
    if k<4:
        # The stairs come up here: a brick hut, its door open on the light.
        hx,hy=W*.24,D*.24; box(hx,hy,0,2.6,2.4,2.4,red); box(hx,hy,2.4,2.9,2.7,.14,con); box(hx,hy-1.23,0,.95,.06,1.9,flat(LIT,2.2 if NIGHT else .3)); light(hx,hy-1.9,1.2,LIT,60)
        if k in(0,2):
            # A skylight over somebody still working.
            gx,gy=-W*.2,D*.16; box(gx,gy,0,4.2,2.6,.45,met); box(gx,gy,.45,3.9,2.3,.05,flat(LIT if k==0 else (.35,.75,1),1.0 if NIGHT else .2))
            for i in range(5): box(gx-1.95+i*.975,gy,.5,.09,2.3,.06,dark)
            box(gx,gy,.5,3.9,.09,.06,dark); light(gx,gy,1.5,LIT if k==0 else (.35,.75,1),35)
        if k==1:
            for i in range(3): box(-W*.32+i*1.9,-D*.02,0,1.5,1.5,.9,met); cyl(-W*.32+i*1.9,-D*.02,.9,.6,.05,dark); cyl(-W*.32+i*1.9,-D*.02,.95,.14,.04,met)
        if k==3:
            for j in range(2):
                for i in range(6): box(-W*.36+i*.75,D*.1-j*1.5,.9,.62,.03,.95,flat(R.choice([(.85,.82,.75),(.65,.1,.08),(.12,.3,.55),(.8,.5,.1)]))).rotation_euler=(math.radians(62),0,0)
        # A deck of planks with two chairs, pots of tomatoes along the edge.
        dx,dy=[(W*.2,-D*.24),(W*.02,-D*.25),(W*.18,-D*.2),(-W*.12,-D*.3)][k]
        if k in(0,3):
            for i in range(6): box(dx,dy-1+i*.4,0,3,.34,.08,wood)
            for i in(-.7,.7): box(dx+i,dy,.08,.7,.7,.4,flat((.5,.16,.1) if k else (.3,.28,.3)))
            light(dx,dy+.3,1.4,(1,.6,.25),22)
        if k==1:
          for i in range(5): cyl(-W/2+.9,-D/2+1+i*.7,0,.22,.4,flat((.5,.2,.1))); cyl(-W/2+.9,-D/2+1+i*.7,.4,.25,.25,flat((.12,.35,.1)))
        for i in range(5): cyl(R.uniform(-W/2.6,W/2.6),R.uniform(-D/2.6,D/2.6),0,.16,.8,met)
        mx,my=[(-W*.26,-D*.24),(-W*.3,-D*.32),(-W*.25,-D*.22),(W*.2,-D*.32)][k]; box(mx,my,0,1.8,1.3,.9,met); cyl(mx,my,.9,.5,.05,dark); box(mx+1.3,my,.3,1.2,.4,.35,met)
    if NIGHT: sun((math.radians(58),0,math.radians(-46)),1.9,(1,.5,.42)); world((.3,.34,.8),.75)
    else: sun((math.radians(52),0,math.radians(-38)),4.2,(1,.86,.66)); world((.72,.8,1),.75)
    cam((0,0,40),(0,0,0),max(W,D),W*16,D*16); shot(f'{OUT}/{kind}.png'); print('OUT',kind)
