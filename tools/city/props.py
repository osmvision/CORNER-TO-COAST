"""Cars and street furniture as short lists of coloured triangles: no picture to load for them."""
import sys; A=sys.argv[sys.argv.index('--')+1:]; sys.path.insert(0,A[0])
from base import *
import json, bmesh, random
from mathutils import Matrix, noise
s=reset()
K=ROOT+'/x/kay/KayKit-City-Builder-Bits-1.0-main/addons/kaykit_city_builder_bits/Assets/gltf/'
img=None; out={}
def dump(name,o,scale,ratio,rot=0,colour=None):
    global img
    me=o.data.copy(); me.transform(Matrix.Rotation(rot,4,'Z')@o.matrix_world)
    q=bpy.data.objects.new('q',me); bpy.context.collection.objects.link(q)
    if ratio<1: d=q.modifiers.new('d','DECIMATE'); d.ratio=ratio
    g=q.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh(); g.calc_loop_triangles()
    uv=g.uv_layers.active; tris=[]; cols=[]
    z0=min(v.co.z for v in g.vertices)
    for t in g.loop_triangles:
        if colour: c=colour(g,t)
        else:
            u=sum((uv.data[l].uv for l in t.loops),start=uv.data[t.loops[0]].uv*0)/3
            x=int((u.x%1)*img.size[0]); y=int((u.y%1)*img.size[1]); p=(y*img.size[0]+x)*4; c=PX[p:p+3]
        for v in t.vertices:
            w=g.vertices[v].co; tris+=[round(w.x*scale*50),round((w.z-z0)*scale*50),round(-w.y*scale*50)]
        cols.append('%02x%02x%02x'%tuple(max(0,min(255,round(k*255))) for k in c))
    pal=sorted(set(cols)); out[name]={'p':tris,'c':[pal.index(c) for c in cols],'k':pal}; print('OUT',name,len(cols),len(pal),[round(max(tris[i::3])/50-min(tris[i::3])/50,1) for i in(0,1,2)])
for n,sc,r in [('car_taxi',7.2,.42),('car_police',7.2,.42),('car_sedan',7.2,.42),('car_stationwagon',7.2,.42),('watertower',14,1),('streetlight',11.5,.6),('firehydrant',8,.6),('dumpster',10,1),('trafficlight_A',12.5,.4)]:
    o=piece(n,folder=K)[0]
    if img is None:
        img=next(i for i in bpy.data.images if i.size[0]>1); PX=list(img.pixels)
    dump(n.replace('car_','').replace('_A',''),o,sc,r)
# A tree of three clumps, lighter where the sun falls.
for k in range(3):
    R=random.Random(k); bm=bmesh.new()
    for (x,y,z,r) in [(0,0,7.4,3.4),(1.7,.8,6.2,2.5),(-1.6,-.6,6.0,2.6)][:3 if k else 2]:
        b=bmesh.ops.create_icosphere(bm,subdivisions=2,radius=r)
        for v in b['verts']: v.co=v.co*(1+.28*noise.noise(v.co*.8+__import__('mathutils').Vector((k*9,0,0))))*1.0; v.co.z*=.86; v.co+=__import__('mathutils').Vector((x,y,z))
    n0=len(bm.faces); bmesh.ops.create_cone(bm,segments=5,radius1=.45,radius2=.3,depth=5,matrix=Matrix.Translation((0,0,2.5)))
    me=bpy.data.meshes.new('t'); bm.to_mesh(me); o=bpy.data.objects.new('t',me); bpy.context.collection.objects.link(o)
    def col(g,t,R=R):
        c=t.center
        if c.x**2+c.y**2<.3 and c.z<4.6: return (.33,.25,.18)
        a=max(0,min(1,(c.z-3.6)/6.2)); b=.92+R.random()*.16; l=max(0,t.normal.dot(__import__('mathutils').Vector((-.5,-.5,.7))))
        f=(.45+.4*a+.3*l)*b; return (.42*f,.52*f,.22*f)
    dump('tree%d'%k,o,1.0,.55,0,col)
json.dump(out,open(ROOT+'/props.json','w'),separators=(',',':'))
