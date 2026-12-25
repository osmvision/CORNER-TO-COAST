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
for k,(kind,W,D) in enumerate([('roof0',12,12),('roof1',12,8),('roof2',12,12),('roof3',8,12)]):
    s=reset(); s.cycles.samples=32; R=random.Random(k+7)
    tar=tex('T_Concrete_Asphalt_BaseColor.png',[(.55,.5,.47),(1.5,1.35,1.15),(.75,.66,.58),(1.1,1.0,.95)][k],5); con=tex('T_Concrete_BaseColor.png',(1.05,.97,.84),4); dark=flat((.05,.05,.055)); met=flat((.42,.43,.44)); red=tex('T_RedBrick_BaseColor.png',(.8,.7,.6),4)
    box(0,0,-.1,W,D,.1,tar)
    for sx,sy,w,d in((0,D/2-.18,W,.36),(0,-D/2+.18,W,.36),(W/2-.18,0,.36,D),(-W/2+.18,0,.36,D)): box(sx,sy,0,w,d,.6,con)
    for i in range(3): box(R.uniform(-W/3,W/3),R.uniform(-D/3,D/3),0,R.uniform(1,3),R.uniform(1,3),.01,tex('T_Concrete_Asphalt_BaseColor.png',(.35,.33,.32) if i%2 else (1.2,1.1,1),3))
    box(W*.22,D*.2,0,2.4,2.8,2.2,red); box(W*.22,D*.2,2.2,2.7,3.1,.15,con)
    # One worn machine, somewhere else on every roof.
    mx,my=[(-W*.3,-D*.25),(W*.1,-D*.3),(-W*.25,D*.05),(0,-D*.1)][k]; box(mx,my,0,1.6,1.1,.8,flat((.2,.19,.18))); box(mx+.9,my,.2,1.4,.35,.3,flat((.16,.15,.15)))
    # Seams in the tar.
    for i in range(1,5): box(-W/2+i*W/5,0,0,.07,D-.8,.02,dark)
    if k==0:
        box(-W*.2,D*.22,0,2.6,1.6,.5,dark); box(-W*.2,D*.22,.5,2.3,1.3,.05,flat((1,.45,.12) if NIGHT else (.5,.55,.6),.7 if NIGHT else 0))
    for i in range(4): cyl(R.uniform(-W/2.6,W/2.6),R.uniform(-D/2.6,D/2.6),0,.14,.8,met)
    if k==3:
        for i in range(6): box(-W*.3+i*.55,D*.12,.9,.45,.02,.8,flat(R.choice([(.8,.8,.75),(.5,.12,.1),(.15,.25,.45),(.7,.5,.2)]))) .rotation_euler=(math.radians(60),0,0)
    if NIGHT: sun((math.radians(58),0,math.radians(-46)),1.5,(1,.5,.42)); world((.3,.3,.72),.6)
    else: sun((math.radians(52),0,math.radians(-38)),4.2,(1,.86,.66)); world((.72,.8,1),.75)
    cam((0,0,40),(0,0,0),max(W,D),W*16,D*16); shot(f'{OUT}/{kind}.png'); print('OUT',kind)
