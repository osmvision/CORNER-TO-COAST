"""Builds the fronts of our buildings from the Downtown City MegaKit and photographs them flat."""
import sys; A=sys.argv[sys.argv.index('--')+1:]; sys.path.insert(0,A[0])
from base import *
import random, json, bmesh
only=A[1].split(',') if len(A)>1 and A[1]!='all' else None
NIGHT='dusk' in A
OUT=ROOT+('/dusk' if NIGHT else '/day'); os.makedirs(OUT,exist_ok=True)
mats={}
def flatmat(name,color,emit=0,rough=.6,metal=0):
    if name in mats: return mats[name]
    m=bpy.data.materials.new(name); m.use_nodes=True; b=m.node_tree.nodes['Principled BSDF']
    b.inputs['Base Color'].default_value=(*color,1); b.inputs['Roughness'].default_value=rough; b.inputs['Metallic'].default_value=metal
    if emit: b.inputs['Emission Color'].default_value=(*color,1); b.inputs['Emission Strength'].default_value=emit
    mats[name]=m; return m
def glass():
    if 'gl' in mats: return mats['gl']
    m=bpy.data.materials.new('gl'); m.use_nodes=True; t=m.node_tree; t.nodes.clear()
    o=t.nodes.new('ShaderNodeOutputMaterial'); x=t.nodes.new('ShaderNodeMixShader'); a=t.nodes.new('ShaderNodeBsdfTransparent'); g=t.nodes.new('ShaderNodeBsdfGlossy')
    g.inputs['Roughness'].default_value=.15; g.inputs['Color'].default_value=(.75,.85,1,1); x.inputs[0].default_value=.22
    t.links.new(a.outputs[0],x.inputs[1]); t.links.new(g.outputs[0],x.inputs[2]); t.links.new(x.outputs[0],o.inputs[0]); mats['gl']=m; return m
def fixmat(m):
    """The vertex colours are masks for another engine: left in, they stain everything red."""
    if not m or not m.use_nodes or m.get('ok'): return
    m['ok']=1; t=m.node_tree
    for n in list(t.nodes):
        if n.type in('VERTEX_COLOR','ATTRIBUTE'):
            for l in list(n.outputs[0].links)+list(n.outputs[-1].links):
                s=l.to_socket
                try: t.links.remove(l)
                except Exception: pass
                try: s.default_value=(1,1,1,1) if hasattr(s.default_value,'__len__') else 1
                except Exception: pass
TINT={}
def tinted(m,name,color,amount):
    """A copy of a wall material leaning towards another colour of brick."""
    k=(m.name,name)
    if k in TINT: return TINT[k]
    c=m.copy(); t=c.node_tree; b=next(n for n in t.nodes if n.type=='BSDF_PRINCIPLED'); s=b.inputs['Base Color']
    mix=t.nodes.new('ShaderNodeMix'); mix.data_type='RGBA'; mix.blend_type='MULTIPLY'; mix.inputs[0].default_value=amount
    if s.links: src=s.links[0].from_socket; t.links.new(src,mix.inputs[6])
    mix.inputs[7].default_value=(*color,1); t.links.new(mix.outputs[2],s); TINT[k]=c; return c
R=random.Random(4)
def put(name,x,z,y=0,tint=None,lit=None,rot=0):
    lit=R.random()<(.5 if NIGHT else .22) if lit is None else lit
    warm=R.random()
    for o in piece(name,(x,y,z),rot):
        for sl in o.material_slots:
            m=sl.material; fixmat(m); n=m.name if m else ''
            new=None
            if n.startswith('MI_Glass'): new=glass()
            elif n.startswith('MI_FakeInterior'):
                if lit: new=flatmat('lit%d'%(warm*3),([(1,.36,.06),(1,.47,.12),(.95,.6,.24)] if NIGHT else [(1,.58,.2),(1,.7,.34),(1,.8,.5)])[int(warm*3)],.95 if NIGHT else .62)
                else: new=flatmat('dark%d'%(warm*3),[(.05,.07,.1),(.09,.1,.12),(.16,.14,.12)][int(warm*3)])
            elif tint and (n.startswith('MI_RedBrick') or n.startswith('MI_Trim') and not n.startswith('MI_Trim_M') and tint.get('trim')):
                q=tint.get('trim') if n.startswith('MI_Trim') else tint.get('brick')
                if q: new=tinted(m,str(q),q[:3],q[3])
            if new: sl.link='OBJECT'; sl.material=new
def box(x,z,w,h,y=-.1,d=.1,mat=None):
    bpy.ops.mesh.primitive_cube_add(size=1,location=(x,y,z+h/2)); o=bpy.context.object; o.scale=(w,d,h); o.data.materials.append(mat); return o
def escape(x,floors,w=3.4):
    """An iron fire escape: a landing on every floor, a ladder between them."""
    iron=flatmat('iron',(.03,.03,.035),0,.5,.4)
    for f in floors:
        z=f*3+.15; box(x,z,w,.08,-.65,1.1,iron); box(x,z+.95,w,.05,-1.18,.05,iron); box(x,z+.5,w,.03,-1.18,.03,iron)
        for i in range(12): box(x-w/2+i*w/11,z,.03,.95,-1.18,.03,iron)
        for s in(-1,1): box(x+s*w/2,z+.95,.05,.05,-.65,1.1,iron)
        if f!=floors[-1]:
            for dy in(0,.35):
                o=box(x,z+1.45,.07,3.5,-.6-dy,.07,iron); o.rotation_euler=(0,math.radians(38 if f%2 else -38),0)
            for i in range(9):
                k=(i+.5)/9; s=1 if f%2 else -1; box(x+s*(k-.5)*2.1,z+k*2.9,.5,.05,-.75,.4,iron)
def row(z,cells,tint=None,W=None,**k):
    """A floor: names of pieces 2 m or 4 m wide, centred on 0."""
    wide=lambda n: 4 if n in FOUR else 2
    W=W or sum(wide(c) if c else 2 for c in cells); x=-W/2
    for c in cells:
        w=wide(c) if c else 2
        if c: put(c,x+w/2,z,tint=tint,**k)
        x+=w
FOUR={'Brick_Inset','Brick_Inset_Window','Brick_Inset_Window_Curved','Brick_Inset_Window_Curved_Small','Brick_RedWhite_DoubleWindow','Brick_Window_CurvedDouble','Metal_Window'}
def door(x,frame='DoorFrame_Wooden',leaf='Door_1',lit=False,tint=None):
    put(frame,x,0,tint=tint); put(leaf,x+.12,0,y=.05) ; box(x,0,1.6,2.9,.35,.05,flatmat('hall',(.9,.38,.1) if NIGHT else (.9,.5,.2),.8 if NIGHT else .55) if lit else flatmat('hall0',(.04,.035,.03)))
def cornice(kind,z,W,tint=None):
    n=int(W/2)
    for i in range(n): put('Cornice_%s_%s'%(kind,'L' if i==0 else 'R' if i==n-1 else 'Center'),-W/2+1+2*i,z,tint=tint)
BROWN=dict(brick=(.62,.42,.33,.9)); DARK=dict(brick=(.55,.36,.32,.95)); TAN=dict(brick=(1.25,1.05,.8,1)); PALE=dict(brick=(1.35,1.2,1.05,1)); GREY=dict(brick=(.8,.85,.95,1)); PLUM=dict(brick=(.7,.35,.36,1)); RUST=dict(brick=(1.05,.62,.5,1)); OLIVE=dict(trim=(.7,.78,.62,1))
W37,W36,W35='Brick_Window_Trim_Single','Brick_Window_Trim','Brick_Window_Square_Single'
P,PT,PB='Brick_Plain_3_noWear','Brick_TopTrim','Brick_BottomTrim'
SW,SD='Trim_FirstFloor_Window_001','DoorFrame_Trim'
MW,MD,MM='Metal_FirstFloor_Window','DoorFrame_Metal_Single','Metal_FirstFloor_Wall'
def shop(W,doors,win=SW,frame=SD,z=0,tint=None):
    n=int(W/2)
    for i in range(n):
        x=-W/2+1+2*i
        if i in doors: door(x,frame,'Door_3',True,tint)
        else:
            put(win,x,z,lit=True,tint=tint)
            for k in range(5):
                c=R.choice([(.55,.08,.05),(.1,.28,.14),(.62,.4,.05),(.1,.16,.35),(.5,.42,.3),(.2,.1,.06)])
                hh=R.uniform(.35,1.0); box(x-.68+k*.34,z+.75,R.uniform(.2,.32),hh,.02,.02,flatmat('g%s'%(c,),c,.45 if NIGHT else .25))
            box(x,z+1.95,1.7,.06,.02,.02,flatmat('shelf',(.12,.07,.04)))
def porch(x):
    """The lamp over a front door: what makes a stoop a place to sit at night."""
    lamp(x,2.75,(1,.55,.2),26,-1.0,.12); bit(x,2.62,.3,.34,paint((1,.75,.4),3),-.5,.2)
def brown1():
    t=dict(brick=(1.9,.6,.42,1)); row(0,[W36,None,W36],t); door(0,lit=True); porch(0); row(3,[W36]*3,t); row(6,[W37]*3,t); cornice('Trim',9,6); return 6,10
def brown2():
    t=dict(brick=(2.2,1.35,.62,1)); row(0,[W36,W36,None],t); door(2,lit=True); porch(2); row(3,[W36]*3,t); row(6,[W37]*3,t); row(9,['Roof_SlateCornice_Center','Roof_SlateCornice_Window_1','Roof_SlateCornice_Center']); return 6,12.2
def brown3():
    t=dict(brick=(3.4,3.0,2.2,1)); row(0,[None,W36,W36],t); door(-2,lit=True); porch(-2); row(3,[W36]*3,t); row(6,[W37]*3,t); cornice('Trim',9,6,OLIVE); return 6,10
def brown4():
    t=dict(brick=(.62,2.3,2.3,1)); row(0,[None,'Brick_RedWhite_DoubleWindow'],t); door(-2,lit=True); porch(-2); row(3,[W36]*3,t); row(6,[W36]*3,t); cornice('Metal',9,6); return 6,10
def narrow():
    t=RUST; shop(6,[0],MW,MD); 
    for f in(1,2,3): row(f*3,[W37]*3,t)
    cornice('Metal',12,6); escape(0,[1,2,3]); return 6,13
def boss():
    t=PLUM; shop(12,[1,4],SW,SD); 
    for f in(1,2): row(f*3,['Brick_RedWhite_DoubleWindow']*3,t)
    row(9,['Roof_SlateCornice_Window_1' if i%2 else 'Roof_SlateCornice_Center' for i in range(6)]); return 12,12.2
# The shops people know by name: each has its own window, and its sign already lights the bricks above it.
CUBE=[None]
def bit(x,z,w,h,mat,y=-.05,d=.04):
    """A small box, quicker than `box`: a shelf holds hundreds."""
    if CUBE[0] is None:
        bm=bmesh.new(); bmesh.ops.create_cube(bm,size=1); CUBE[0]=bpy.data.meshes.new('bit'); bm.to_mesh(CUBE[0]); CUBE[0].materials.append(None)
    o=bpy.data.objects.new('bit',CUBE[0]); bpy.context.collection.objects.link(o); o.location=(x,y,z+h/2); o.scale=(w,d,h); o.material_slots[0].link='OBJECT'; o.material_slots[0].material=mat; return o
def paint(c,e=0): return flatmat('p%s%s'%(c,e),c,e*(1 if NIGHT else .45))
def disc(x,z,r,mat,y=-.08,d=.04):
    bpy.ops.mesh.primitive_cylinder_add(radius=r,depth=d,vertices=28,location=(x,y,z),rotation=(math.pi/2,0,0)); bpy.context.object.data.materials.append(mat)
def lamp(x,z,c,e,y=-1.1,r=.25):
    if not NIGHT: return
    l=bpy.data.lights.new('l','POINT'); l.energy=e*3; l.color=c; l.shadow_soft_size=r; o=bpy.data.objects.new('l',l); bpy.context.collection.objects.link(o); o.location=(x,y,z); o.visible_camera=o.visible_glossy=o.visible_transmission=False
def letters(t,x,z,size,mat,font,y=-.12):
    c=bpy.data.curves.new('t','FONT'); c.body=t; c.size=size; c.align_x='CENTER'; c.align_y='CENTER'; c.extrude=.02; c.font=bpy.data.fonts.load(ROOT+'/dl/f/'+font+'.ttf')
    o=bpy.data.objects.new('t',c); bpy.context.collection.objects.link(o); o.location=(x,y,z); o.rotation_euler=(math.pi/2,0,0); c.materials.append(mat); return o
FRUITS=[(.75,.06,.04),(.9,.42,.03),(.25,.5,.08),(.9,.65,.08),(.45,.08,.25),(.85,.2,.05),(.12,.35,.1)]
TINS=[(.6,.08,.05),(.1,.3,.45),(.75,.5,.08),(.12,.35,.18),(.8,.72,.55),(.4,.12,.3)]
def shopfront(W,frame,glow,doors=(),h=2.75,step=2,kick=.45,power=1.0):
    """An open shop: a bright room behind a frame of one colour. The things in it are put there by the caller."""
    m=paint(frame); box(0,0,W,h,.12,.05,paint(glow,power)); box(0,h-.05,W,.45,-.12,.3,m)
    n=int(W/step)
    for i in range(n+1): bit(-W/2+min(max(i*step,.08),W-.08),0,.13,h,m,-.16,.2)
    for i in range(n):
        x=-W/2+step*(i+.5)
        if i in doors:
            bit(x,0,step*.62,h-.5,paint((1,.55,.2),power*.55),-.02); bit(x,0,.06,h-.5,m,-.1); bit(x,h-.52,step,.1,m,-.12); bit(x,.0,step*.62,.35,m,-.08)
            for s in(-1,1): bit(x+s*step*.36,0,.16,h,m,-.12); bit(x+s*.16,1.0,.05,.35,paint((.8,.6,.2)),-.12)
        else: box(x,0,step,kick,-.12,.2,m); bit(x,h-.62,step,.06,m,-.12)
def shelves(x0,x1,z0,z1,colours,e,row=.42,y=0):
    z=z0
    while z<z1:
        bit((x0+x1)/2,z-.05,x1-x0,.05,paint((.1,.07,.05)),y-.03); x=x0+.06
        while x<x1-.21:
            c=R.choice(colours); n=R.randint(2,4)
            for _ in range(n):
                w=R.uniform(.12,.2)
                if x+w>x1: break
                bit(x+w/2,z,w*.86,row*R.uniform(.55,.8),paint(c,e),y); x+=w
        z+=row
def upper(name,n,z,tint=None,lit=()):
    """A floor of windows, some of them lit by choice and not by luck."""
    wide=4 if name in FOUR else 2
    for i in range(n): put(name,-n*wide/2+wide*(i+.5),z,tint=tint,lit=i in lit)
def grocery():
    shopfront(14,(.03,.16,.07),(1,.5,.17),(3,),power=.9); shelves(-6.8,-1.1,.55,2.1,FRUITS+TINS,.55); 
    for i in range(3):
        x=2.05+i*1.65; bit(x,.45,1.5,1.85,paint((.72,.95,1),1.15),0); shelves(x-.62,x+.62,.6,2.1,TINS,.6,.48,-.03); bit(x,.45,.05,1.85,paint((.3,.36,.38)),-.09)
    row(3,[PT,None,None,None,None,None,PT],RUST); 
    for i in range(5): put(W36,-4+2*i,3,tint=RUST,lit=i in(1,2,4))
    cornice('Trim',6,14,OLIVE)
    for x in(-5,-1.7,1.7,5): lamp(x,3.3,(.25,1,.4),32)
    return 14,7
def pawn():
    shopfront(12,(.05,.05,.09),(.95,.4,.07),(4,),power=.8)
    for i in(0,1,2,3,5):
        x=-5+2*i; k=i%3
        if k==0:
            for j in range(3): gx=x-.55+j*.55; c=paint([(.6,.1,.04),(.75,.4,.08),(.1,.12,.3)][j],.35); disc(gx,1.0,.22,c); disc(gx,1.32,.16,c); bit(gx,1.4,.06,.85,paint((.15,.08,.04)),-.09)
        elif k==1:
            for j in range(4): bit(x-.42+(j%2)*.84,.5+(j//2)*.75,.72,.62,paint((.1,.08,.07)),-.03); bit(x-.48+(j%2)*.84,.6+(j//2)*.75,.48,.42,paint((.4,.75,1),1.3),-.08)
        else: shelves(x-.85,x+.85,.55,2.0,[(1,.65,.1),(.9,.85,.7),(.7,.35,.05)],.9,.36)
    grille=paint((.05,.05,.06))
    for i in range(41): bit(-6+i*.3,.45,.025,1.75,grille,-.2) if not 1.95<-6+i*.3-1<4.05-1 else None
    upper('Metal_Window',3,3,DARK,(1,)); cornice('Metal',6,12)
    for x in(-4,0,4): lamp(x,3.35,(1,.58,.1),30)
    return 12,7
def cinema():
    """A picture palace: a pale front with fins, one tall window and a crown of steps."""
    pale=(.62,.42,.3); red=(.33,.03,.045); gold=(.9,.55,.13); hot=(1,.46,.13)
    box(0,0,18,9,.1,.2,paint(red)); box(0,2.9,18,6.1,-.02,.12,paint(pale)); box(0,2.9,9,8.0,-.1,.2,paint(pale)); box(0,2.9,5.4,9.2,-.2,.25,paint(red))
    for s in(-1,1):
        for i in range(4): bit(s*(5.2+i*1.02),2.9,.34,6.1-.0*i,paint((.75,.55,.42)),-.2,.3); bit(s*(5.7+i*1.02),2.9,.16,5.9,paint(red),-.1,.1)
        bit(s*3.6,2.9,.9,8.4,paint(gold),-.3,.4); bit(s*3.6,3.2,.2,7.6,paint((1,.24,.2),2.2),-.55,.06)
        box(s*6.9,8.9,4.6,.35,-.2,.5,paint(gold))
    for i in range(5): bit(-1.8+i*.9,3.4,.7,7.4-abs(i-2)*.7,paint(hot,1.0),-.36,.04)
    for z in(4.6,5.9,7.2,8.5): bit(0,z,4.4,.1,paint(red),-.4)
    box(0,11.9,6,.4,-.3,.6,paint(gold)); box(0,10.7,9.4,.3,-.2,.4,paint(gold))
    box(0,0,18,2.9,.0,.08,paint(hot,.95)); box(0,0,18,.3,-.1,.1,paint(red))
    for i in range(7): x=-4.2+i*1.4; bit(x,0,.12,2.9,paint(gold),-.14,.12); bit(x+.7,.95,1.2,.07,paint(gold),-.1); bit(x+.7,0,.06,2.3,paint(red),-.1); bit(x+.7,2.25,1.4,.1,paint(gold),-.12)
    for s in(-1,1):
        for j,c in enumerate([(.05,.3,.45),(.85,.35,.05)]):
            x=s*(5.7+j*1.9); bit(x,.35,1.6,2.35,paint(gold),-.1); bit(x,.5,1.35,2.05,paint(c,.9),-.14); disc(x,1.75,.4,paint((1,.85,.5),1.2),-.17); bit(x-.1,.6,.5,.9,paint((.04,.03,.05)),-.18); bit(x,.6,1.1,.16,paint((1,.95,.85),1),-.19)
    for x in(-7,-3.5,0,3.5,7): lamp(x,3.6,(1,.3,.16),40)
    for s in(-1,1): lamp(s*6.5,8,(1,.55,.3),40,-1.6)
    return 18,12.4
def barber():
    shopfront(8,(.42,.03,.03),(.95,.72,.55),(2,),power=.75)
    for x in(-3,-1,3):
        bit(x,1.0,1.7,.95,paint((.25,.55,.75),.9),0); bit(x,1.95,1.7,.12,paint((1,.95,.85),1.5),-.02)
        for s in(-.42,.42): bit(x+s,.55,.52,.3,paint((.75,.03,.03),.35),-.05); bit(x+s,.8,.42,.6,paint((.75,.03,.03),.35),-.05); bit(x+s,1.4,.28,.2,paint((.85,.85,.85),.3),-.06)
    row(3,[PT,None,None,PT],GREY)
    for x in(-1,1): put(W36,x,3,tint=GREY,lit=x<0)
    cornice('Trim',6,8,OLIVE); lamp(-2.4,3.4,(1,.14,.1),38); lamp(2.4,3.4,(.25,.4,1),45); return 8,7
def garage():
    t=TAN; row(0,[P]*8,t); yellow=paint((.95,.6,.04),.12); black=paint((.02,.02,.025))
    for n,x in enumerate((-5,0,5)):
        bit(x,2.75,4.5,.3,paint((.6,.55,.45)),-.2,.24)
        if n==1:
            box(x,0,4,2.8,-.14,.05,paint((1,.66,.24),1.0)); shelves(x-1.9,x+1.9,1.5,2.6,TINS,.4,.5,-.17)
            body=paint((.95,.55,.03),.7); bit(x,.35,2.3,.75,body,-.24); bit(x,1.05,1.7,.62,body,-.24); bit(x,1.12,1.45,.45,paint((.12,.14,.2)),-.28); bit(x,1.7,.6,.2,paint((1,.9,.6),1.6),-.28)
            for s in(-1,1): disc(x+s*.85,.72,.2,paint((1,.95,.75),2.2),-.3); bit(x+s*.8,0,.4,.4,black,-.22)
            for s in(-1.85,1.85): bit(x+s,0,.2,2.8,yellow,-.3)
        else:
            box(x,0,4,2.8,-.16,.1,flatmat('shutter',(.3,.31,.33),0,.4,.5))
            for i in range(9): box(x,.3*i+.12,4,.05,-.24,.06,flatmat('slat',(.12,.13,.14),0,.4,.5))
    for i in range(40):
        for j in range(2): bit(-7.8+i*.4,3.12+j*.3,.4,.3,black if (i+j)%2 else yellow,-.17)
    upper('Brick_Inset_Window',4,3.72,t,(0,3)); cornice('Brick',6.4,16,t)
    for x in(-5,0,5): lamp(x,3.9,(1,.62,.12),28)
    return 16,7.4
def warehouse():
    """A loading dock: three doors at the height of a truck, a lamp over each, and its number."""
    t=BROWN; row(0,[P]*8,t); green=paint((.05,.17,.15)); hot=paint((1,.62,.2),1.0)
    box(0,0,16,.75,-.3,.5,paint((.34,.32,.3)))
    for i in range(16): bit(-7.5+i,.55,.5,.18,paint((.9,.55,.04)),-.56)
    for n,x in enumerate((-5.9,-1.7,2.5)):
        bit(x,.75,3.1,2.5,paint((.03,.03,.035)),-.16,.1)
        if n==1: bit(x,.75,2.8,2.35,hot,-.24); [bit(x-.95+j*.65,.75,.56,.5+.35*(j%3),paint((.4,.22,.09)),-.28) for j in range(4)]
        else:
            bit(x,.75,2.8,2.35,green,-.24)
            for i in range(6): bit(x,.95+i*.38,2.8,.05,paint((.02,.07,.06)),-.27)
    disc(6.2,2.6,1.55,paint((.85,.8,.68),.1),-.17); letters('9',6.2,2.55,2.7,paint((.6,.05,.03),.1),'AlfaSlabOne-Regular',-.22)
    upper('Brick_Window_CurvedDouble',4,3.6,t,(0,1,3)); cornice('Brick',6.6,16,t)
    for x in(-5.9,-1.7,2.5,6.2): lamp(x,3.6,(1,.5,.12),45,-.8); bit(x,3.65,.5,.16,paint((1,.75,.35),3),-.5,.5)
    return 16,7.6
def pops():
    shopfront(12,(.3,.025,.02),(1,.5,.17),(2,),power=.9); shelves(-5.8,-2.1,.55,2.1,TINS+FRUITS,.55); shelves(.2,3.8,.55,2.1,TINS,.55)
    bit(4.95,.5,1.7,1.85,paint((.75,.95,1),1.15),0); shelves(4.2,5.7,.6,2.1,TINS,.6,.48,-.03)
    row(3,[PT,None,None,None,None,PT],TAN)
    for i in range(4): put(W37,-3+2*i,3,tint=TAN,lit=i in(0,3))
    cornice('Trim',6,12,OLIVE)
    for x in(-4,0,4): lamp(x,3.3,(1,.2,.1),32)
    return 12,7
def store():
    """Any shop of the city, in nobody's colour."""
    shopfront(12,(.09,.06,.05),(.9,.42,.13),(2,),power=.7); shelves(-5.8,-2.1,.55,2.1,TINS,.4); shelves(.2,5.8,.55,2.1,TINS,.4)
    row(3,[PT,W37,W37,W37,W37,PT],TAN); cornice('Trim',6,12,OLIVE); return 12,7
def laundry():
    """Two rows of round doors: a laundromat before anybody reads the sign."""
    shopfront(14,(.03,.14,.26),(.3,.72,.95),(5,),power=.8); steel=paint((.82,.86,.9),.55)
    for i in range(7):
        if i==5: continue
        x=-6+2*i
        for z in(.5,1.35):
            for s in(-.46,.46):
                bit(x+s,z,.84,.8,steel,-.02); disc(x+s,z+.36,.31,paint((.1,.35,.6),.7),-.06); disc(x+s,z+.36,.23,paint((.02,.05,.1)),-.09); disc(x+s-.04,z+.3,.13,paint(R.choice([(.8,.12,.1),(.85,.8,.7),(.9,.55,.1),(.2,.5,.9)]),.6),-.12); bit(x+s,z+.72,.6,.05,paint((.9,.3,.1),.8),-.07)
    row(3,[PT,None,None,None,None,None,PT],PALE)
    for i in range(5): put(W35,-4+2*i,3,tint=PALE,lit=i in(0,3))
    cornice('Trim',6,14); 
    for x in(-5,-1.7,1.7,5): lamp(x,3.3,(.12,.6,1),44)
    return 14,7
def precinct():
    row(0,['Trim_Plain_3']+['Trim_Window']*2+[None,None]+['Trim_Window']*2+['Trim_Plain_3']); stone=paint((.62,.58,.55))
    upper('Trim_Window',8,3,None,(0,1,5,7))
    box(0,0,4.6,3.1,-.1,.1,paint((.05,.06,.1))); 
    for s in(-1,1): bit(s*.72,0,1.3,2.5,paint((1,.78,.45),1.0),-.2); bit(s*.72,0,.1,2.5,paint((.1,.07,.05)),-.24); bit(s*.72,.9,1.3,.1,paint((.1,.07,.05)),-.24); bit(s*.72,0,1.3,.5,paint((.1,.07,.05)),-.23)
    for s in(-1.75,1.75): box(s,0,.55,3.1,-.5,.5,stone)
    box(0,3.1,5.2,.6,-.55,.9,stone)
    bpy.ops.mesh.primitive_cylinder_add(radius=1,depth=.8,vertices=3,location=(0,-.55,4.1),rotation=(math.pi/2,0,0)); o=bpy.context.object; o.scale=(3.1,.8,1); o.rotation_euler=(math.pi/2,0,0); o.data.materials.append(stone)
    cornice('Trim',6,16)
    for x in(-7.7,-2.9,2.9,7.7): put('Trim_Column_Bottom',x,0,-.25); put('Trim_Column_Top',x,3,-.25)
    for x in(-5.3,5.3): lamp(x,1.6,(.2,.42,1),70,-1.4)
    lamp(-1.8,2.6,(.25,.45,1),40); lamp(1.8,2.6,(.25,.45,1),40); lamp(0,5.6,(.25,.4,1),70,-1.8)
    return 16,7
# The rest of the city.
def f_tene():
    shop(8,[1])
    for f in(1,2,3,4): row(f*3,[W37]*4,RUST)
    cornice('Trim',15,8); escape(0,[1,2,3,4]); return 8,16
def f_tan():
    row(0,[W36,None,W36,W36],TAN); door(-1)
    for f in(1,2,3): row(f*3,[W36]*4,TAN)
    cornice('Trim',12,8); return 8,13
def f_loft():
    shop(12,[2],MW,MD)
    for f in range(1,6): row(f*3,['Metal_Window']*3,DARK)
    cornice('Metal',18,12); return 12,19
def f_stone():
    shop(10,[2])
    for f in range(1,8): row(f*3,['Trim_Window' if 0<i<4 or 1 else 'Trim_Plain_3' for i in range(5)])
    cornice('Trim',24,10); return 10,25
def f_mans():
    row(0,['Brick_RedWhite_DoubleWindow',None,PB,'Brick_RedWhite_DoubleWindow'],PLUM); door(-1)
    for f in(1,2,3): row(f*3,['Brick_RedWhite_DoubleWindow']*3,PLUM)
    row(12,['Roof_SlateCornice_Center','Roof_SlateCornice_Window_1']*3); return 12,15.2
def f_ware():
    row(0,['Brick_Window_CurvedDouble']*3,BROWN); row(3,['Brick_Window_CurvedDouble']*3,BROWN); row(6,['Brick_Inset_Window']*3,BROWN); cornice('Brick',9,12,BROWN); return 12,10
def f_low():
    shop(12,[1,4]); row(3,[W37]*6,GREY); cornice('Trim',6,12); return 12,7
def f_pale():
    shop(10,[3],MW,MD)
    for f in range(1,6): row(f*3,[W35,W35,P,W35,W35],PALE)
    cornice('Trim',18,10); escape(0,[1,2,3,4,5],3); return 10,19
def f_tower():
    shop(12,[2,3])
    for f in range(1,13): row(f*3,['Brick_Inset_Window']*3 if f<12 else ['Brick_Inset_Window_Curved']*3,GREY if f<12 else GREY)
    cornice('Trim',39,12); return 12,40
def side():
    """The blind wall between two houses, soot and all."""
    for f in(0,1,2): row(f*3,[P]*6,BROWN)
    return 12,9
PX=dict(brown1=34,brown2=34,brown3=34,brown4=34,grocery=32,pawn=32,cinema=30,barber=36,narrow=30,garage=30,warehouse=30,store=26,pops=32,laundry=32,precinct=28,boss=28,side=20,f_tower=16)
names=['brown1','brown2','brown3','brown4','grocery','pawn','cinema','barber','narrow','garage','warehouse','store','pops','laundry','precinct','boss','f_tene','f_tan','f_loft','f_stone','f_mans','f_ware','f_low','f_pale','f_tower','side']
size={}
for n in names:
    if only and n not in only: continue
    s=reset(); CUBE[0]=None; mats.clear(); TINT.clear(); R.seed(n); s.cycles.samples=32
    w,h=globals()[n](); px=PX.get(n,20)
    box(0,-.3,w,h+.1,1.0,.1,flatmat('back',(.05,.045,.04)))
    if NIGHT: sun((math.radians(58),0,math.radians(-46)),1.5,(1,.5,.42)); world((.3,.3,.72),.6)
    else: sun((math.radians(52),0,math.radians(-38)),4.2,(1,.86,.66)); world((.72,.8,1),.75)
    cam((0,-40,h/2),(math.pi/2,0,0),max(w,h),int(w*px),int(round(h*px))); shot(f'{OUT}/{n}.png'); size[n]=(w,h)
    print('OUT',n,w,h)
f=ROOT+'/size.json'; old=json.load(open(f)) if os.path.exists(f) else {}; old.update(size); json.dump(old,open(f,'w'))
