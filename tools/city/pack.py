"""Signs, awnings and plain materials, then everything on one sheet: python pack.py ROOT OUT"""
import sys,json,os,random
from PIL import Image,ImageChops,ImageDraw,ImageFont,ImageFilter,ImageEnhance
R,O=sys.argv[1:3]; F=R+'/dl/f/'
K=R+'/x/downtown/Exports/glTF (Godot)/'
font=lambda n,s: ImageFont.truetype(F+{'lime':'Limelight-Regular','bebas':'BebasNeue-Regular','lob':'Lobster-Regular','slab':'AlfaSlabOne-Regular'}[n]+'.ttf',s)
S=2
def text(d,xy,t,f,fill,anchor='mm',shadow=None):
    if shadow: d.text((xy[0]+S*1.5,xy[1]+S*1.5),t,font=f,fill=shadow,anchor=anchor)
    d.text(xy,t,font=f,fill=fill,anchor=anchor)
def fit(n,t,w,h):
    s=h
    while font(n,s).getlength(t)>w: s-=1
    return font(n,s)
def plate(w,h,bg,edge=None):
    im=Image.new('RGB',(w*S,h*S),bg); d=ImageDraw.Draw(im)
    if edge: d.rectangle((S*2,S*2,w*S-S*2-1,h*S-S*2-1),outline=edge,width=S*2)
    return im,d
def bulbs(d,w,h,step=9,c='#fff0b8',m=4):
    for x in range(m,w-1,step):
        for y in(m,h-m): d.ellipse(((x-1.6)*S,(y-1.6)*S,(x+1.6)*S,(y+1.6)*S),fill=c)
    for y in range(m,h-1,step):
        for x in(m,w-m): d.ellipse(((x-1.6)*S,(y-1.6)*S,(x+1.6)*S,(y+1.6)*S),fill=c)
def make():
    o={}
    im,d=plate(64,270,'#a3141c','#ffd27a'); bulbs(d,64,270)
    for i,c in enumerate('RIALTO'): text(d,(32*S,(30+i*42)*S),c,font('lime',42*S),'#fff3cf',shadow='#4d0508')
    o['s_blade']=im
    im,d=plate(340,74,'#8f1119'); d.rectangle((8*S,26*S,332*S,68*S),fill='#fbf3da'); bulbs(d,340,74,8); text(d,(170*S,15*S),'R I A L T O',font('lime',22*S),'#ffe9a8')
    text(d,(170*S,37*S),'ALL NIGHT  ·  2 FILMS  $1.50',fit('bebas','ALL NIGHT  ·  2 FILMS  $1.50',300*S,22*S),'#1a1613'); text(d,(170*S,57*S),'LAST TRAIN TO MIDNIGHT',fit('bebas','LAST TRAIN TO MIDNIGHT',310*S,24*S),'#b3141c'); o['s_marquee']=im
    im,d=plate(90,74,'#8f1119'); d.rectangle((8*S,26*S,82*S,68*S),fill='#fbf3da'); bulbs(d,90,74,8); text(d,(45*S,15*S),'RIALTO',font('lime',17*S),'#ffe9a8'); text(d,(45*S,47*S),'2 FILMS',font('bebas',24*S),'#1a1613'); o['s_marqside']=im
    im,d=plate(320,46,'#1f5a34','#f2e7c4'); text(d,(74*S,24*S),"Kim's",font('lob',36*S),'#ffe27a',shadow='#0c2a17'); text(d,(214*S,24*S),'GROCERY',font('slab',28*S),'#fbf3da',shadow='#0c2a17'); o['s_kim']=im
    im,d=plate(270,44,'#16223d','#e8b330'); text(d,(135*S,23*S),'GOLD STAR PAWN',fit('slab','GOLD STAR PAWN',240*S,28*S),'#ffcf4a',shadow='#000'); o['s_pawn']=im
    im,d=plate(190,42,'#f4ecd6','#b3141c'); text(d,(66*S,21*S),"Shorty's",font('lob',30*S),'#b3141c'); text(d,(150*S,22*S),'BARBER',font('bebas',24*S),'#16223d'); o['s_barber']=im
    im,d=plate(300,48,'#f0b41e')
    for x in range(0,300,8):
        for r in(0,1): d.rectangle((((x+(r%2)*0)+0)*S,0,0,0)) if 0 else None
        d.rectangle((x*S,(0 if (x//8)%2 else 5)*S,(x+8)*S,(5 if (x//8)%2 else 10)*S),fill='#15130f'); d.rectangle((x*S,(38 if (x//8)%2 else 43)*S,(x+8)*S,(43 if (x//8)%2 else 48)*S),fill='#15130f')
    text(d,(150*S,24*S),'CHECKER CAB CO.',fit('slab','CHECKER CAB CO.',280*S,24*S),'#15130f'); o['s_cab']=im
    im,d=plate(200,56,'#22403c','#d9cfb0'); text(d,(100*S,29*S),'PIER 9',font('slab',36*S),'#efe6c8'); o['s_pier']=im
    im,d=plate(260,44,'#8a1f1a','#f2e7c4'); text(d,(82*S,22*S),"Pops'",font('lob',34*S),'#ffe9b0',shadow='#3b0a08'); text(d,(180*S,23*S),'CORNER STORE',font('bebas',25*S),'#fbf3da'); o['s_pops']=im
    im,d=plate(270,44,'#1f6d92','#dff4fb'); text(d,(76*S,22*S),'SUDS',font('slab',30*S),'#ffffff',shadow='#0c3347'); text(d,(186*S,23*S),'COIN LAUNDRY',font('bebas',25*S),'#dff4fb'); o['s_suds']=im
    im,d=plate(260,32,'#1b2f57','#dfe6f2'); text(d,(130*S,17*S),'POLICE  ·  9TH PRECINCT',fit('bebas','POLICE  ·  9TH PRECINCT',240*S,24*S),'#ffffff'); o['s_police']=im
    im,d=plate(220,110,'#0f5e58','#f2e7c4'); text(d,(110*S,38*S),'Corner Cola',font('lob',38*S),'#ffd98a',shadow='#052b28'); text(d,(110*S,78*S),'STAYS COLD. STAYS LOYAL.',fit('bebas','STAYS COLD. STAYS LOYAL.',190*S,24*S),'#fbf3da'); o['s_board']=im
    def neon(t,f,size,w,h,c,bg='#17121c'):
        im,d=plate(w,h,bg); g=Image.new('RGB',im.size,bg); gd=ImageDraw.Draw(g); gd.text((w*S/2,h*S/2+S),t,font=font(f,size*S),fill=c,anchor='mm',stroke_width=S,stroke_fill=c); g=g.filter(ImageFilter.GaussianBlur(5*S)); d=ImageDraw.Draw(g); d.text((w*S/2,h*S/2+S),t,font=font(f,size*S),fill='#fff6ee',anchor='mm',stroke_width=S,stroke_fill=c); d.rounded_rectangle((3*S,3*S,w*S-3*S,h*S-3*S),6*S,outline=c,width=S*2); return g
    o['s_bar']=neon('Blue Note Bar'.replace('Blue Note','Lucky'),'lob',30,180,48,'#ff5a3c'); o['s_club']=neon('CLUB PARADISE','lime',28,280,52,'#ff3fa4')
    im,d=plate(220,46,'#8f1d16','#f4efe2'); text(d,(110*S,24*S),'BOXING GYM',fit('slab','BOXING GYM',195*S,30*S),'#f4efe2'); o['s_gym']=im
    im,d=plate(240,42,'#e8b330','#15130f'); text(d,(120*S,22*S),'AUTO BODY & TOW',fit('bebas','AUTO BODY & TOW',215*S,32*S),'#15130f'); o['s_auto']=im
    im,d=plate(240,42,'#22402f','#e8b330'); text(d,(120*S,22*S),'NEWS  ·  CIGARS',fit('slab','NEWS  ·  CIGARS',215*S,26*S),'#ffe08a'); o['s_news']=im
    # A city bus.
    im,d=plate(260,74,'#e9e4d6'); d.rectangle((0,40*S,260*S,52*S),fill='#1f5f9c'); d.rectangle((0,0,260*S,5*S),fill='#c9c3b2')
    for i in range(8): d.rounded_rectangle(((10+i*31)*S,10*S,(36+i*31)*S,34*S),3*S,fill='#26313a'); d.polygon([((14+i*31)*S,33*S),((22+i*31)*S,11*S),((28+i*31)*S,11*S),((20+i*31)*S,33*S)],fill='#4a5a66')
    for x in(48,200): d.ellipse(((x-13)*S,(50)*S,(x+13)*S,(76)*S),fill='#17171a'); d.ellipse(((x-5)*S,58*S,(x+5)*S,68*S),fill='#8c8c88')
    text(d,(130*S,46*S),'METRO CITY TRANSIT',font('bebas',11*S),'#fff'); o['s_bus']=im
    im,d=plate(80,74,'#e9e4d6'); d.rounded_rectangle((7*S,18*S,73*S,44*S),3*S,fill='#26313a'); d.polygon([(16*S,43*S),(28*S,19*S),(40*S,19*S),(28*S,43*S)],fill='#4a5a66'); d.rectangle((14*S,4*S,66*S,15*S),fill='#15130f'); text(d,(40*S,10*S),'9  AVENUE',font('bebas',11*S),'#ffc24a'); d.rectangle((0,48*S,80*S,55*S),fill='#1f5f9c')
    for x in(14,66): d.ellipse(((x-5)*S,58*S,(x+5)*S,68*S),fill='#fff3c8')
    d.rectangle((0,70*S,80*S,74*S),fill='#333'); o['s_busfront']=im
    for n,a,b in(('aw_green','#2f8a52','#f6efdc'),('aw_red','#b3221f','#f6efdc'),('aw_blue','#2a78a8','#f6efdc'),('aw_gold','#d99a1c','#f6efdc')):
        im,d=plate(160,28,b)
        for x in range(0,160,20): d.rectangle((x*S,0,(x+10)*S-1,28*S),fill=a)
        d.rectangle((0,24*S,160*S,28*S),fill=a); g=Image.linear_gradient('L').resize(im.size).point(lambda v:255-v//4); o[n]=Image.composite(im,Image.new('RGB',im.size),g)
    im,d=plate(80,40,'#cfcac2')
    for x in range(0,80,5): d.rectangle((x*S,0,(x+1)*S,40*S),fill='#8f8b85'); d.rectangle(((x+2)*S,0,(x+3)*S,40*S),fill='#e8e4dc')
    d.rectangle((0,0,80*S,2*S),fill='#8f8b85'); d.rectangle((0,38*S,80*S,40*S),fill='#77736d'); o['m_box']=im
    c=Image.open(K+'T_Concrete_BaseColor.png').convert('RGB').resize((256,256)); o['m_concrete']=ImageEnhance.Brightness(c).enhance(1.25).crop((0,0,160,160))
    o['m_white']=Image.new('RGB',(16,16),'#fff'); return o
signs=make(); size=json.load(open(R+'/size.json')); names=list(size)+['roof%d'%i for i in range(4)]
def sheet(kind):
    im={n:Image.open(f'{R}/{kind}/{n}.png').convert('RGB') for n in names}
    for n,i in signs.items(): im[n]=i if kind=='day' or n.startswith('s_') and not n.startswith('s_bus') else ImageChops.multiply(i,Image.new('RGB',i.size,(150,128,178)))
    return im
day=sheet('day'); dusk=sheet('dusk')
W=2048; P=4; x=y=0; H=0; at={}
for n in sorted(day,key=lambda n:(-day[n].height,n)):
    w,h=day[n].size
    if x+w+P*2>W: x=0; y+=H; H=0
    at[n]=[x+P,y+P,w,h]; x+=w+P*2; H=max(H,h+P*2)
T=y+H; Hh=(T+3)//4*4; print('sheet',W,Hh,len(at))
os.makedirs(O,exist_ok=True)
for kind,im in(('day',day),('dusk',dusk)):
    s=Image.new('RGB',(W,Hh))
    for n,(x,y,w,h) in at.items():
        i=im[n]
        # Every picture bleeds a little past its edge, or its neighbour shows from far away.
        s.paste(i.resize((w+P*2,h+P*2)),(x-P,y-P)); s.paste(i,(x,y))
    s.save(f'{O}/{kind}.webp',quality=80,method=6); s.save(f'{R}/sheet-{kind}.png')
props=json.load(open(R+'/props.json'))
# One plain car is left white: the game paints it.
def white(h):
    r,g,b=(int(h[i:i+2],16) for i in(0,2,4))
    if b>r+18 and b>g+4: v=min(255,int(b*1.45)); return '%02x%02x%02x'%(v,v,v)
    return h
props['sedan']['k']=[white(k) for k in props['sedan']['k']]
data=json.dumps({'w':W,'h':Hh,'at':at,'size':size,'props':props},separators=(',',':'))
open(O+'/../js/citykit.js','w').write('// Written by tools/city/pack.py: where each picture sits on the sheet, and the cars and street furniture as triangles.\nexport default '+data+';\n')
# The ground: a crossing and its streets, one block wide, and the pavement of a block.
def tile(img,n,tone,br):
    t=Image.open(K+img).convert('RGB').resize((n,n)); g=Image.new('RGB',t.size,tone); return ImageEnhance.Brightness(Image.blend(ImageEnhance.Color(t).enhance(.5),g,.45)).enhance(br)
U=14 # pixels for one unit of the map
G=54*U; im=tile('T_Concrete_Asphalt_BaseColor.png',G,(122,112,100),1.12); d=ImageDraw.Draw(im,'RGBA')
b0,b1=0,40*U; m=47*U
rnd=random.Random(3)
for i in range(26):
    a,b=rnd.randrange(G),rnd.randrange(G); r=rnd.randrange(8,40); d.ellipse((a-r,b-r*.7,a+r,b+r*.7),fill=(40,34,30,rnd.randrange(8,26)))
for k in range(6,34,6):
    d.rectangle(((k+.6)*U,m-3,(k+3.8)*U,m+3),fill=(240,190,70,215)); d.rectangle((m-3,(k+.6)*U,m+3,(k+3.8)*U),fill=(240,190,70,215))
for k in range(41,54,2):
    for a in(1,36): 
        d.rectangle((k*U-6,a*U,k*U+8,(a+3)*U),fill=(238,230,210,205)); d.rectangle((a*U,k*U-6,(a+3)*U,k*U+8),fill=(238,230,210,205))
for a,b in((m,20*U),(18*U,m+30)): d.ellipse((a-11,b-11,a+11,b+11),fill=(58,52,48,255),outline=(90,82,74,255),width=2)
im=im.filter(ImageFilter.GaussianBlur(.6)); im.resize((768,768),Image.LANCZOS).save(O+'/street.webp',quality=78,method=6)
N=640; im=ImageEnhance.Contrast(tile('T_Concrete_BaseColor.png',N,(232,226,214),1.18)).enhance(1.1); d=ImageDraw.Draw(im,'RGBA')
for k in range(0,N,40): d.line((k,0,k,N),fill=(70,60,50,60),width=2); d.line((0,k,N,k),fill=(70,60,50,60),width=2)
d.rectangle((0,0,N-1,N-1),outline=(255,250,238,255),width=9); d.rectangle((10,10,N-11,N-11),outline=(60,52,44,90),width=2)
im.resize((512,512),Image.LANCZOS).save(O+'/pavement.webp',quality=78,method=6)
for f in os.listdir(O): print(f,os.path.getsize(O+'/'+f))
