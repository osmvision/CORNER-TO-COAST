"""Builds the fronts of our buildings from the Downtown City MegaKit and photographs them flat."""
import sys; A=sys.argv[sys.argv.index('--')+1:]; sys.path.insert(0,A[0])
from base import *
import random, json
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
def brown1():
    t=RUST; row(0,[W36,None,W36],t); door(0); row(3,[W36]*3,t); row(6,[W37]*3,t); cornice('Trim',9,6); return 6,10
def brown2():
    t=DARK; row(0,[W36,W36,None],t); door(2); row(3,[W36]*3,t); row(6,[W37]*3,t); row(9,['Roof_SlateCornice_Center','Roof_SlateCornice_Window_1','Roof_SlateCornice_Center']); return 6,12.2
def brown3():
    t=TAN; row(0,[None,W36,W36],t); door(-2); row(3,[W36]*3,t); row(6,[W37]*3,t); cornice('Trim',9,6,OLIVE); return 6,10
def grocery():
    shop(16,[4]); row(3,[PT,W36,W36,PT,PT,W36,W36,PT],RUST); cornice('Brick',6,16,RUST); return 16,7
def pawn():
    shop(12,[4],MW,MD); row(3,['Metal_Window']*3); row(6,['Metal_Window']*3); cornice('Metal',9,12); return 12,10
def cinema():
    t=PLUM; shop(16,[1,3,4,6],MW,MD); row(3,['Brick_Inset','Brick_Window_CurvedDouble','Brick_Window_CurvedDouble','Brick_Inset'],t); row(6,['Brick_Inset','Brick_Inset_Window_Curved','Brick_Inset_Window_Curved','Brick_Inset'],t); cornice('Trim',9,16); return 16,10
def barber():
    shop(8,[2]); row(3,[PT,W36,W36,PT],GREY); cornice('Trim',6,8); return 8,7
def narrow():
    t=RUST; shop(6,[0],MW,MD); 
    for f in(1,2,3): row(f*3,[W37]*3,t)
    cornice('Metal',12,6); escape(0,[1,2,3]); return 6,13
def garage():
    t=TAN; row(0,[P]*8,t); 
    for x in(-5,0,5):
        box(x,0,4,2.8,-.16,.1,flatmat('shutter',(.23,.25,.27),0,.4,.5))
        for i in range(9): box(x,.3*i+.12,4,.05,-.24,.06,flatmat('slat',(.12,.13,.14),0,.4,.5))
        box(x,2.8,4.4,.25,-.2,.2,flatmat('lintel',(.7,.66,.55)))
    row(3,['Brick_Inset_Window']*4,t); cornice('Brick',6,16,t); return 16,7
def warehouse():
    t=BROWN; row(0,[P]*8,t)
    row(3,['Brick_Window_CurvedDouble']*4,t); cornice('Brick',6,16,t)
    for x in(-1.9,):
        pass
    box(-4.5,0,3.6,2.7,-.18,.1,flatmat('green',(.12,.25,.2),0,.5)); box(4.5,0,3.6,2.7,-.18,.1,flatmat('green',(.12,.25,.2),0,.5)); return 16,7
def store():
    shop(12,[2]); row(3,[PT,W37,W37,W37,W37,PT],TAN); cornice('Trim',6,12,OLIVE); return 12,7
def laundry():
    shop(14,[5],MW,MD); row(3,[PT,W35,W35,W35,W35,W35,PT],PALE); cornice('Trim',6,14); return 14,7
def precinct():
    row(0,['Trim_Plain_3','Trim_Window','Trim_Window',None,None,'Trim_Window','Trim_Window','Trim_Plain_3']); door(-1,SD,'Door_2',True); door(1,SD,'Door_2',True)
    row(3,['Trim_Window']*8); row(6,['Trim_Window']*8); cornice('Trim',9,16)
    for x in(-7.7,-2.2,2.2,7.7):
        put('Trim_Column_Bottom',x,0,-.25); put('Trim_Column_Center',x,3,-.25); put('Trim_Column_Top',x,6,-.25)
    return 16,10
def boss():
    t=PLUM; shop(12,[1,4],SW,SD); 
    for f in(1,2): row(f*3,['Brick_RedWhite_DoubleWindow']*3,t)
    row(9,['Roof_SlateCornice_Window_1' if i%2 else 'Roof_SlateCornice_Center' for i in range(6)]); return 12,12.2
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
PX=dict(brown1=34,brown2=34,brown3=34,grocery=30,pawn=30,cinema=32,barber=32,narrow=30,garage=26,warehouse=26,store=30,laundry=28,precinct=28,boss=28,side=20,f_tower=16)
names=['brown1','brown2','brown3','grocery','pawn','cinema','barber','narrow','garage','warehouse','store','laundry','precinct','boss','f_tene','f_tan','f_loft','f_stone','f_mans','f_ware','f_low','f_pale','f_tower','side']
size={}
for n in names:
    if only and n not in only: continue
    s=reset(); mats.clear(); TINT.clear(); R.seed(n); s.cycles.samples=32
    w,h=globals()[n](); px=PX.get(n,20)
    box(0,-.3,w,h+.1,1.0,.1,flatmat('back',(.05,.045,.04)))
    if NIGHT: sun((math.radians(58),0,math.radians(-46)),1.5,(1,.5,.42)); world((.3,.3,.72),.6)
    else: sun((math.radians(52),0,math.radians(-38)),4.2,(1,.86,.66)); world((.72,.8,1),.75)
    cam((0,-40,h/2),(math.pi/2,0,0),max(w,h),int(w*px),int(round(h*px))); shot(f'{OUT}/{n}.png'); size[n]=(w,h)
    print('OUT',n,w,h)
f=ROOT+'/size.json'; old=json.load(open(f)) if os.path.exists(f) else {}; old.update(size); json.dump(old,open(f,'w'))
