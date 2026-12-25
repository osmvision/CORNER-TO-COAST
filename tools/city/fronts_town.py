"""The fronts of the other cities (stucco, adobe, towers, housing blocks) and their roofs, in the style of facades.py."""
import sys; A=sys.argv[sys.argv.index('--')+1:]; sys.path.insert(0,A[0])
# Only its tools are wanted: with no name on its list, facades.py builds nothing.
ASK=A; sys.argv=['x','--',A[0],'none']+A[2:]
import facades
from facades import *
only=ASK[1].split(',') if len(ASK)>1 and ASK[1]!='all' else None
OUT=ROOT+('/town-dusk' if NIGHT else '/town-day'); os.makedirs(OUT,exist_ok=True)
CUBE=None
def box(x,z,w,h,y=0,d=.1,mat=None,rot=None):
    """As in facades.py, without the slow operator: a tower has a thousand of them."""
    global CUBE
    try: CUBE.name
    except Exception:
        CUBE=bpy.data.meshes.new('c'); v=[(a,b,c) for a in(-.5,.5) for b in(-.5,.5) for c in(-.5,.5)]
        CUBE.from_pydata(v,[],[(0,1,3,2),(4,6,7,5),(0,4,5,1),(2,3,7,6),(0,2,6,4),(1,5,7,3)]); CUBE.materials.append(None)
    o=bpy.data.objects.new('b',CUBE); bpy.context.collection.objects.link(o); o.location=(x,y,z+h/2); o.scale=(w,d,h)
    if rot: o.rotation_euler=rot
    o.material_slots[0].link='OBJECT'; o.material_slots[0].material=mat; return o
def rod(x,y,z,r,l,mat,axis='y',n=14):
    bpy.ops.mesh.primitive_cylinder_add(radius=r,depth=l,vertices=n,location=(x,y,z),rotation=(math.pi/2,0,0) if axis=='y' else (0,math.pi/2,0) if axis=='x' else (0,0,0))
    o=bpy.context.object; o.data.materials.append(mat); return o
def tex(img,color,size,rough=.9):
    k='t%s%s%s'%(img,color,size)
    if k in mats: return mats[k]
    m=bpy.data.materials.new('t'); m.use_nodes=True; t=m.node_tree; b=t.nodes['Principled BSDF']; b.inputs['Roughness'].default_value=rough
    i=t.nodes.new('ShaderNodeTexImage'); i.image=bpy.data.images.load(KIT+img); i.projection='BOX'
    g=t.nodes.new('ShaderNodeNewGeometry'); mp=t.nodes.new('ShaderNodeMapping'); mp.inputs['Scale'].default_value=(1/size,)*3
    t.links.new(g.outputs['Position'],mp.inputs[0]); t.links.new(mp.outputs[0],i.inputs[0])
    mix=t.nodes.new('ShaderNodeMix'); mix.data_type='RGBA'; mix.blend_type='MULTIPLY'; mix.inputs[0].default_value=1; mix.inputs[7].default_value=(*color,1)
    t.links.new(i.outputs[0],mix.inputs[6]); t.links.new(mix.outputs[2],b.inputs['Base Color']); mats[k]=m; return m
plaster=lambda c,s=7: tex('T_Concrete_BaseColor.png',c,s)
brick=lambda c: tex('T_RedBrick_BaseColor.png',c,2.4)
WARM=[(1,.36,.06),(1,.47,.12),(.95,.6,.24),(1,.42,.09)] if NIGHT else [(.9,.5,.2),(.9,.6,.3),(.92,.7,.42),(.9,.56,.25)]
def lit(i=None,k=1):
    i=R.randrange(4) if i is None else i
    return flatmat('L%d%s'%(i,k),WARM[i],(.95 if NIGHT else .3)*k)
DARK_G=[(.05,.07,.13),(.07,.09,.16),(.1,.12,.2)] if NIGHT else [(.13,.2,.27),(.2,.29,.36),(.3,.4,.46)]
def dark(): i=R.randrange(3); return flatmat('D%d'%i,DARK_G[i],.16,.2)
def neon(c,e=1.6): return flatmat('N%s'%(c,),c,e if NIGHT else .35)
def pane(x,z,w,h,p=.45,frame=(.85,.82,.76),bars=1,rows=1,sill=True,k=1):
    """A window: frame, glass, bars, and now and then a blind pulled halfway down."""
    f=flatmat('f%s'%(frame,),frame); on=R.random()<p
    box(x,z-.07,w+.16,h+.14,-.03,.08,f); box(x,z,w,h,-.075,.03,lit(k=k) if on else dark())
    if on and R.random()<.45: s=R.uniform(.2,.6)*h; box(x,z+h-s,w,s,-.095,.02,flatmat('blind',(.62,.4,.22),.25 if NIGHT else .1))
    for i in range(1,bars+1): box(x-w/2+w*i/(bars+1),z,.05,h,-.11,.05,f)
    for i in range(1,rows): box(x,z+h*i/rows-.02,w,.05,-.11,.05,f)
    if sill: box(x,z-.16,w+.3,.12,-.12,.24,f)
def window_shop(x,w,h=2.1,z=.45,frame=(.12,.1,.1)):
    f=flatmat('sf%s'%(frame,),frame); box(x,z-.35,w,h+.55,-.03,.06,f); box(x,z,w-.24,h,-.07,.03,lit(1))
    for k in range(int(w/.42)):
        c=R.choice([(.55,.08,.05),(.1,.28,.14),(.62,.4,.05),(.1,.16,.35),(.5,.42,.3),(.2,.1,.06)]); box(x-w/2+.34+k*.42,z,R.uniform(.2,.34),R.uniform(.3,.95),-.09,.02,flatmat('g%s'%(c,),c,.45 if NIGHT else .25))
def entry(x,w=1.3,h=2.5,leaf=(.2,.08,.05),on=True):
    box(x,0,w+.3,h+.15,-.03,.08,flatmat('ef',(.1,.08,.08))); box(x,0,w,h,-.08,.03,flatmat('leaf%s'%(leaf,),leaf)); box(x,h*.45,w*.62,h*.42,-.1,.02,lit(0) if on else dark())
def awn(x,z,w,c):
    a,b=flatmat('a%s'%(c,),c),flatmat('aw',(.9,.86,.76)); n=max(4,int(w/.4))
    for i in range(n): box(x-w/2+w*(i+.5)/n,z,w/n,.85,-.42,.05,a if i%2 else b,(math.radians(-48),0,0))
def t_deco():
    W=12; H=14; w=plaster((1.3,1.24,1.16)); box(0,0,W,H,.5,1,w); trim=plaster((1.5,1.45,1.4),3); band=flatmat('band',(.55,.8,.8))
    for x in(-3.7,3.7): window_shop(x,3.6,2.2)
    entry(0,2,2.7,(.6,.5,.3)); box(0,3.05,W,.28,-.5,1.1,trim); box(0,3.0,W,.07,-1.06,.05,neon((1,.12,.42)))
    for f in range(3):
        z=4.4+f*2.95
        for s in(-1,1):
            pane(s*4.55,z,1.7,1.5,.5,bars=2); pane(s*2.35,z,1.3,1.5,.5,bars=1); box(s*3.6,z+1.72,4.7,.14,-.35,.72,trim)
        pane(0,z,.9,1.6,.7,rows=3,bars=0)
    for s in(-1,1): box(s*.95,3.3,.36,H-3.3,-.25,.5,trim); box(s*.95,3.6,.09,H-4.2,-.53,.05,neon((.1,.8,.95)))
    for k in(.35,.75): box(0,H-k-.6,W,.13,-.06,.14,band)
    box(0,H-.28,W,.28,-.12,.3,trim); return W,H
def t_stucco():
    W=12; H=7.4; w=plaster((1.32,1.2,1.0)); box(0,0,W,H,.5,1,w); trim=plaster((1.45,1.35,1.2),3)
    for i,x in enumerate((-4,0,4)):
        box(x,0,2.9,2.1,-.02,.06,trim); rod(x,-.02,2.1,1.45,.06,trim,n=28)
        c=flatmat('sf',(.12,.1,.1)); box(x,0,2.4,2.1,-.05,.05,c); rod(x,-.05,2.1,1.2,.05,c,n=28)
        g=lit(1); box(x,.4,2.1,1.7,-.09,.03,g); rod(x,-.09,2.1,1.05,.03,g,n=28); box(x,.4,.07,2.7,-.12,.04,c); box(x,2.1,2.1,.07,-.12,.04,c)
        if i==1: box(x,0,1.1,2.1,-.13,.03,flatmat('dr',(.3,.12,.06)))
        else:
            for k in range(5): box(x-.8+k*.4,.4,.28,R.uniform(.3,.9),-.11,.02,flatmat('gg%d'%k,[(.55,.08,.05),(.1,.28,.14),(.62,.4,.05),(.1,.16,.35),(.5,.42,.3)][k],.4 if NIGHT else .2))
    sh=flatmat('shut',(.1,.26,.24))
    for x in(-4.6,-1.55,1.55,4.6):
        pane(x,4.15,1.05,1.75,.5,rows=2)
        for s in(-1,1): box(x+s*.85,4.05,.5,1.95,-.07,.1,sh)
    for i in range(3): box(-1.55+i*1.55,3.72,.03,.02,-.1,.02,sh)
    t=flatmat('tile',(.62,.22,.1)); t2=flatmat('tile2',(.5,.16,.08))
    for i in range(40): o=rod(-W/2+.15+i*.3,-.42,6.95,.165,1.2,t if i%3 else t2,n=10); o.rotation_euler=(math.radians(90+30),0,0)
    box(0,6.45,W,.14,-.3,.6,flatmat('eave',(.25,.12,.07))); return W,H
def t_dingbat():
    W=14; H=7.2; w=plaster((1.34,1.28,1.14)); box(0,0,W,H,.5,1,w); trim=plaster((1.5,1.45,1.35),3)
    box(-2.4,0,8.6,2.6,-.02,.05,flatmat('car',(.05,.045,.06)))
    for x,c in((-5.1,(.5,.1,.08)),(-2.4,(.12,.3,.36)),(.4,(.6,.55,.4))):
        m=flatmat('c%s'%(c,),c,0,.3,.3); box(x,.35,1.8,.6,-.06,.05,m); box(x,.95,1.35,.5,-.06,.05,flatmat('cg',(.12,.16,.2),0,.2)); 
        for s in(-.6,.6): box(x+s,.6,.28,.16,-.1,.03,flatmat('tl',(.9,.08,.04),.7))
    for x in(-6.6,-3.75,-1,1.85): box(x,0,.16,2.7,-.2,.16,trim)
    entry(3.4,1.1,2.3,(.1,.3,.3)); window_shop(5.4,2,1.4,.9,(.6,.55,.45)); box(0,2.75,W,.4,-.18,.4,trim)
    for x in(-5.2,-1.9): pane(x,4.2,2.5,1.4,.55,bars=2)
    pane(5.2,4.2,2.2,1.4,.5,bars=2)
    n=neon((1,.62,.16),1.3)
    for a in range(0,180,30): box(1.7,5.0-1.05,.07,2.1,-.1,.06,n,(0,math.radians(a),0))
    box(0,H-.35,W,.35,-.1,.24,trim); return W,H
def t_adobe():
    W=12; H=4.8; c=(1.25,.86,.58); w=plaster(c,6); box(0,0,W,H,.5,1,w); wood=flatmat('wood',(.2,.1,.05)); tq=(.08,.42,.42)
    for i in range(11): rod(-5.4+i*1.08,-.3,3.75,.13,.7,wood,n=10)
    for x in(-4.3,-1.6,4.4): box(x,1.1,1.7,1.6,-.02,.05,plaster((.9,.6,.4),3)); pane(x,1.3,1.15,1.15,.6,frame=tq,rows=2,sill=False); box(x,2.6,1.9,.22,-.1,.25,wood)
    entry(1.5,1.25,2.4,tq,False); box(1.5,2.5,2,.24,-.1,.26,wood); box(2.55,1.9,.2,.35,-.15,.18,neon((1,.6,.2)))
    for x in(-5.7,0,3): box(x,0,.5,R.uniform(.5,1),-.1,.4,plaster((1.1,.74,.5),4))
    box(0,H-.35,W,.35,-.06,.2,plaster((1.4,1,.7),4)); return W,H
def t_pueblo():
    W=10; H=8.2; w=plaster((1.22,.8,.52),6); box(0,0,W,H,.5,1,w); wood=flatmat('wood',(.2,.1,.05)); tq=(.08,.42,.42); sh=flatmat('sh',(.1,.055,.04))
    box(0,0,W-1,2.75,-.02,.05,sh)
    for x in(-3,0): window_shop(x,2.3,1.4,.75,(.3,.15,.08))
    entry(3,1.2,2.35,tq); box(0,2.7,W-.6,.32,-.55,.4,wood)
    for x in(-4.4,-1.5,1.5,4.4): box(x,0,.3,2.7,-.55,.3,wood)
    for i in range(9): rod(-4.4+i*1.1,-.5,3.3,.12,1.1,wood,n=10); rod(-4.4+i*1.1,-.25,7.2,.12,.6,wood,n=10)
    for x in(-3.2,0,3.2): pane(x,4.8,1.05,1.25,.5,frame=tq,rows=2,sill=False); box(x,6.15,1.6,.2,-.1,.24,wood)
    box(0,H-.35,W,.35,-.06,.2,plaster((1.4,.96,.64),4)); return W,H
def t_glass():
    W=14; F=16; H=F*3+2; box(0,0,W,H,.5,1,flatmat('gb',(.06,.08,.12))); m=flatmat('mul',(.32,.36,.42),0,.4,.4); n=10
    window_shop(0,W-1,2.6,.3,(.3,.3,.32))
    for f in range(1,F):
        busy=R.random(); p=.85 if busy<.22 else .12 if busy<.6 else .4; run=R.randrange(3)
        for i in range(n):
            x=-W/2+W*(i+.5)/n; on=R.random()<p
            sky=.5+.5*f/F; g=flatmat('sky%d%d'%(f,i%3),((.02+.07*sky*sky,.035+.05*sky*sky,.1+.09*sky) if NIGHT else (.07+.13*sky,.14+.17*sky,.2+.2*sky)),.22,.15)
            box(x,f*3+.55,W/n,2.35,-.03,.04,lit(run,.9) if on else g)
        box(0,f*3,W,.6,-.05,.08,flatmat('sp',(.1,.13,.19) if NIGHT else (.2,.27,.33),0,.3))
    for i in range(n+1): box(-W/2+W*i/n,3,.13 if i%5 else .3,H-3,-.12,.16,m)
    box(0,H-2,W,2,-.1,.2,m); box(0,H-.9,W,.16,-.22,.05,neon((1,.75,.4),1.2)); return W,H
def t_step():
    W=12; F=14; H=F*3+4; w=plaster((1.25,1.12,.94),9); box(0,0,W,H,.5,1,w); st=plaster((1.45,1.3,1.1),6); sp=flatmat('spd',(.14,.11,.13)); n=8
    for x in(-3.9,3.9): window_shop(x,3.3,2.6,.4)
    entry(0,2.6,3,(.45,.3,.1)); box(0,3.5,W,.4,-.15,.3,st)
    for i in range(n):
        x=-W/2+.9+(W-1.8)*(i+.5)/n; box(x,4,.86,H-7,-.02,.05,sp)
        for f in range(1,F-1): on=R.random()<.38; box(x,f*3+1.25,.74,1.8,-.06,.03,lit() if on else dark())
    for i in range(n+1): x=-W/2+.9+(W-1.8)*i/n; box(x,3.9,.36 if i%2 else .56,H-(6 if i%2 else 4.4),-.2,.4,st)
    for s in(-1,1): box(s*(W/2-.42),0,.84,H-2,-.12,.3,st)
    box(0,H-2.6,W,2.6,-.1,.3,st); box(0,H-2.9,W,.25,-.32,.14,neon((1,.56,.18),1.5))
    for i in range(13): box(-W/2+.5+i*.917,H-2.2,.42,1.7,-.27,.05,flatmat('gild',(.62,.4,.12),.35 if NIGHT else 0,.4,.5))
    return W,H
def t_proj():
    W=16; F=10; H=F*2.9+1.6; w=brick((1.02,.66,.55)); box(0,0,W,H,.5,1,w); c=plaster((1,.95,.88),5)
    for f in range(F):
        z=f*2.9
        if f: box(0,z-.05,W,.16,-.03,.07,c)
        for x in(-6.6,-4.4,-1.75,1.75,4.4,6.6):
            if f==0 and abs(x)<2: continue
            pane(x,z+1.05,1.35,1.3,.42,(.62,.62,.62),bars=1)
            if R.random()<.22: box(x+.3,z+1.05,.55,.42,-.25,.35,flatmat('ac',(.5,.5,.48)))
        for x in(-3.05,3.05): box(x,z,.35,2.9,-.05,.1,brick((.7,.42,.36)))
    entry(0,2,2.4,(.15,.22,.25)); box(0,2.6,4,.25,-.6,1.2,c); box(0,2.5,3,.08,-.6,.5,neon((1,.8,.5))); box(0,H-1,W,1,-.08,.2,c); return W,H
def t_slab():
    W=14; F=11; H=F*3+2; w=plaster((1.3,1.25,1.16),9); box(0,0,W,H,.5,1,w); r=plaster((1.5,1.44,1.35),6)
    window_shop(-3.6,5.6,2.4,.3); window_shop(3.6,5.6,2.4,.3); entry(0,1.5,2.6,(.5,.4,.3)); 
    for f in range(1,F):
        z=f*3; box(0,z,W,.2,-.55,1.1,r); box(0,z+.2,W,.62,-1.05,.06,flatmat('rail',(.5,.74,.78) if f%2 else (.72,.8,.8)))
        for i in range(5):
            x=-W/2+W*(i+.5)/5; box(x,z+.2,2.3,2.5,-.03,.05,lit() if R.random()<.42 else dark()); box(x,z+.2,.07,2.5,-.08,.06,r)
    for i in range(6): box(-W/2+W*i/5,3,.24,H-3,-.55,1.1,r)
    box(0,H-1.6,W,1.6,-.1,.3,r); box(0,H-1.75,W,.14,-1.1,.06,neon((1,.2,.55))); return W,H
def t_creole():
    W=11; H=10.4; w=plaster((1.3,1.12,.92),6); box(0,0,W,H,.5,1,w); iron=flatmat('iron',(.03,.035,.04),0,.5,.4); gr=(.09,.24,.2); st=plaster((1.45,1.35,1.2),4)
    for i,x in enumerate((-4.1,-1.37,1.37,4.1)):
        entry(x,1.35,2.6,gr) if i%2 else window_shop(x,1.7,2,.5)
        for f in(1,2):
            z=f*3.25+.1; pane(x,z+.1,1.05,2.2,.62,rows=3,sill=False)
            for s in(-1,1): box(x+s*.82,z,.46,2.35,-.08,.1,flatmat('gsh',gr))
    for f in(1,2):
        z=f*3.25; box(0,z-.1,W,.16,-.7,1.4,iron); box(0,z+.95,W,.07,-1.36,.06,iron); box(0,z+2.75,W,.06,-1.36,.06,iron)
        for i in range(45): box(-W/2+.12+i*.244,z,.03,.95,-1.36,.03,iron)
        for i in range(9): x=-W/2+.15+i*1.34; box(x,z,.08,2.85,-1.36,.08,iron); box(x+.2,z+2.3,.03,.6,-1.36,.03,iron,(0,math.radians(42),0)); box(x-.2,z+2.3,.03,.6,-1.36,.03,iron,(0,math.radians(-42),0))
        for x in(-3,.4,3.4): box(x,z+.95,.7,.35,-1.4,.3,flatmat('fern',(.09,.26,.1)))
    box(0,H-.7,W,.5,-.15,.35,st); box(0,H-.25,W,.25,-.25,.55,st); return W,H
def t_home():
    W=9; H=3.3; w=flatmat('board',(.78,.74,.66)); box(0,0,W,H,.5,1,w); l=flatmat('line',(.52,.49,.44))
    for i in range(12): box(0,.2+i*.27,W,.03,-.01,.03,l)
    pane(-2.6,1,1.9,1.4,1,bars=2); pane(3.1,1.1,1.3,1.2,.4); entry(.6,1,2.2,(.35,.09,.06)); box(.6,2.4,2.2,.14,-.5,1,flatmat('port',(.85,.82,.74))); box(1.5,1.8,.16,.24,-.1,.12,neon((1,.7,.3))); return W,H
def side(w,seed,p):
    box(0,0,12,9,.5,1,w)
    for x,z in seed: pane(x,z,.8,1.2,p,(.5,.46,.42),rows=2)
    return 12,9
def t_side(): return side(plaster((1.2,1.13,1.02),8),[(-3.5,5.2),(1.8,5.2),(1.8,2.0)],.45)
def t_sidebrick(): return side(brick((.74,.5,.44)),[(-4,1.2),(-4,4.2),(-4,7.2),(1,1.2),(1,4.2),(1,7.2),(4,4.2)],.5)
# From above.
def top(w,d,mat): box(0,-.1,w,.1,0,d,mat)
def r_gravel():
    top(12,12,plaster((.72,.7,.68),6)); met=flatmat('met',(.42,.43,.45),0,.4,.3); dk=flatmat('dk',(.12,.12,.13))
    for x,y,w,d,h in((-3,2.6,2.6,1.8,1.3),(.6,2.6,2.6,1.8,1.3),(3.4,-3,1.6,1.6,1)): box(x,0,w,h,y,d,met); rod(x,y,h+.02,min(w,d)*.36,.06,dk,'z')
    box(-1.2,0,3.4,.5,1.2,.4,met); box(-2.7,0,.4,.5,-1,4.4,met); box(3.2,0,3,2.4,1.4,3.6,plaster((1,.95,.88),5))
    for i in range(5): rod(R.uniform(-5,5),R.uniform(-5,-2),.4,.16,.8,met,'z')
    return 12,12
def r_tile():
    t=[flatmat('t%d'%i,c) for i,c in enumerate(((.6,.2,.09),(.52,.16,.07),(.68,.26,.12)))]; top(12,12,flatmat('un',(.3,.1,.05)))
    for i in range(30):
        x=-5.8+i*.4
        for s in(-1,1): o=rod(x,s*3,1.75,.2,6.9,R.choice(t),n=8); o.rotation_euler=(math.radians(90+s*30),0,0)
    rod(0,0,3.5,.28,12,t[1],'x'); return 12,12
def r_snow():
    top(12,12,flatmat('snow',(.78,.84,.94))); met=flatmat('met',(.42,.43,.45)); w=flatmat('snow2',(.9,.94,1)); dk=flatmat('tar',(.13,.13,.15))
    for i in range(9): x,y=R.uniform(-5,5),R.uniform(-5,5); r=R.uniform(.5,1.6); rod(x,y,.02+i*.004,r,.02,w,'z',24)
    for x,y in((-3,-2.4),(3.8,1)): rod(x,y,.03,1.1,.05,dk,'z',20); box(x,0,1.1,1.1,y,.9,met)
    box(2,0,2.6,2,-3,2.8,brick((.8,.6,.55))); box(2,2,2.9,.3,-3,3.1,w); return 12,12
def r_deck():
    wd=[flatmat('w%d'%i,c) for i,c in enumerate(((.34,.2,.11),(.3,.17,.09),(.38,.23,.13)))]; top(12,12,flatmat('tar',(.1,.1,.115)))
    for i in range(18): box(-3.6+i*.42,0,.38,.12,-1.4,7,wd[i%3])
    gr=flatmat('pl',(.08,.24,.09)); g=neon((1,.6,.22),1.5)
    for x,y in((-4,1.6),(3.8,1.6),(-4,-4.4),(3.8,-4.4)): box(x,.1,1,.5,y,1,flatmat('pot',(.4,.2,.12))); rod(x,y,.9,.55,.6,gr,'z')
    for y in(2,-1.4,-4.8):
        for i in range(12): rod(-3.7+i*.68,y+math.sin(i/11*math.pi)*-.35,2,.09,.05,g,'z',8)
    for x,y in((-1.8,.2),(1.6,-2.6)): rod(x,y,.8,.7,.08,flatmat('tb',(.75,.7,.6)),'z',20)
    box(3,0,3.4,2.4,4,2.6,brick((.8,.6,.55))); return 12,12
PX=dict(t_glass=12,t_step=13,t_proj=13,t_slab=12,t_side=18,t_sidebrick=18,t_home=20); ROOFS=('r_gravel','r_tile','r_snow','r_deck')
names=['t_deco','t_stucco','t_dingbat','t_adobe','t_pueblo','t_glass','t_step','t_proj','t_slab','t_creole','t_home','t_side','t_sidebrick',*ROOFS]
facades.R=R; size={}
for n in names:
    if only and n not in only: continue
    s=reset(); mats.clear(); TINT.clear(); R.seed(n); s.cycles.samples=32; CUBE=None
    w,h=globals()[n](); roof=n in ROOFS; px=12 if roof else PX.get(n,20)
    if NIGHT: sun((math.radians(58),0,math.radians(-46)),1.5,(1,.5,.42)); world((.3,.3,.72),.6)
    else: sun((math.radians(52),0,math.radians(-38)),4.2,(1,.86,.66)); world((.72,.8,1),.75)
    if roof: cam((0,0,40),(0,0,0),12,144,144)
    else: cam((0,-40,h/2),(math.pi/2,0,0),max(w,h),int(w*px),int(round(h*px)))
    shot(f'{OUT}/{n}.png'); size[n]=(w,h); print('OUT',n,w,h)
f=ROOT+'/size-town.json'; old=json.load(open(f)) if os.path.exists(f) else {}; old.update(size); json.dump(old,open(f,'w'))
