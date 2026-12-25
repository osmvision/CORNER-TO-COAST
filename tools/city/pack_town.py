"""The second sheet: what fronts_town.py made, and what lies on the ground or hangs on a roof: python pack_town.py ROOT OUT"""
import sys,json,os,random,math
from PIL import Image,ImageDraw,ImageFont,ImageFilter,ImageChops
R,O=sys.argv[1:3]; S=3; rnd=random.Random(5)
def speck(w,h,color,amount=10,seed=0):
    """Plain ground is never one colour."""
    r=random.Random(seed); im=Image.new('RGB',(max(2,w//12),max(2,h//12)))
    im.putdata([tuple(max(0,min(255,int(c+k))) for c in color) for k in (r.uniform(-amount,amount) for _ in range(im.width*im.height))])
    fine=Image.effect_noise((w,h),amount*1.4).convert('L'); im=im.resize((w,h),Image.BICUBIC)
    return ImageChops.add(im,Image.merge('RGB',(fine,)*3),1,-128)
def on(w,h,color,amount=10,seed=0): im=speck(w*S,h*S,color,amount,seed); return im,ImageDraw.Draw(im,'RGBA')
def made():
    o={}
    # A playground: 26 by 15 units.
    im,d=on(208,120,(52,96,74),7,1); L=(238,232,214,235); W=S*1.6
    r=lambda a,b,c,e,**k: d.rectangle((a*S,b*S,c*S,e*S),**k); u=8
    r(12,10,196,110,fill=(168,72,48,255)); r(12,10,196,110,outline=L,width=int(W)); d.line((104*S,10*S,104*S,110*S),fill=L,width=int(W))
    d.ellipse((88*S,44*S,120*S,76*S),fill=(52,96,74,255),outline=L,width=int(W))
    for x,s in((12,1),(196,-1)):
        a,b=sorted((x,x+s*44)); r(a,40,b,80,fill=(52,96,74,255),outline=L,width=int(W)); c=x+s*44; d.ellipse(((c-16)*S,44*S,(c+16)*S,76*S),outline=L,width=int(W)); c=x+s*8; d.arc(((c-62)*S,-2*S,(c+62)*S,122*S),-52 if s>0 else 128,52 if s>0 else 232,fill=L,width=int(W))
    for i in range(9): x,y=rnd.randrange(190),rnd.randrange(110); d.line((x*S,y*S,(x+rnd.randrange(-20,20))*S,(y+rnd.randrange(4,16))*S),fill=(30,40,36,90),width=S)
    o['g_court']=im
    # A park a block wide: two paths, a round place where they meet, worn grass.
    im,d=on(200,200,(78,112,58),12,2); path=(190,172,136,255)
    for i in range(60): x,y,q=rnd.randrange(200),rnd.randrange(200),rnd.randrange(5,16); d.ellipse(((x-q)*S,(y-q*.7)*S,(x+q)*S,(y+q*.7)*S),fill=rnd.choice(((96,132,64,60),(62,92,50,70),(120,130,72,40))))
    for a,b in(((0,0),(200,200)),((0,200),(200,0))): d.line((a[0]*S,a[1]*S,b[0]*S,b[1]*S),fill=(120,106,82,255),width=20*S); d.line((a[0]*S,a[1]*S,b[0]*S,b[1]*S),fill=path,width=16*S)
    d.ellipse((64*S,64*S,136*S,136*S),fill=(120,106,82,255)); d.ellipse((67*S,67*S,133*S,133*S),fill=path); d.ellipse((84*S,84*S,116*S,116*S),fill=(150,146,140,255)); d.ellipse((87*S,87*S,113*S,113*S),fill=(66,128,150,255)); d.ellipse((96*S,94*S,106*S,100*S),fill=(150,200,210,200)); o['g_park']=im
    # Stalls for cars, two rows.
    im,d=on(200,120,(74,70,70),7,3)
    for y0,y1 in((4,42),(78,116)):
        for i in range(12): d.line(((10+i*16.4)*S,y0*S,(10+i*16.4)*S,y1*S),fill=(226,214,184,220),width=int(S*1.4))
    d.line((10*S,60*S,190*S,60*S),fill=(236,186,70,190),width=S)
    for i in range(14): x,y,q=rnd.randrange(200),rnd.randrange(120),rnd.randrange(3,9); d.ellipse(((x-q)*S,(y-q*.6)*S,(x+q)*S,(y+q*.6)*S),fill=(34,32,34,70))
    o['g_lot']=im
    im,d=on(128,128,(112,104,98),9,4)
    for i in range(1,5): d.line((i*26*S,0,i*26*S,128*S),fill=(70,64,62,150),width=S); d.line((0,i*26*S,128*S,i*26*S),fill=(70,64,62,150),width=S)
    for i in range(26): x,y=rnd.randrange(128),rnd.randrange(128); d.ellipse((x*S,y*S,(x+5)*S,(y+4)*S),fill=(74,96,52,120))
    o['g_yard']=im
    im,d=on(160,160,(116,92,68),13,6)
    for i in range(70): x,y,q=rnd.randrange(160),rnd.randrange(160),rnd.randrange(2,12); d.ellipse(((x-q)*S,(y-q*.7)*S,(x+q)*S,(y+q*.7)*S),fill=rnd.choice(((84,100,54,110),(140,112,84,90),(72,58,46,80),(100,110,62,120))))
    for i in range(40): x,y=rnd.randrange(160),rnd.randrange(160); d.rectangle((x*S,y*S,(x+3)*S,(y+2)*S),fill=rnd.choice(((150,76,56,255),(170,160,150,255),(60,54,52,255))))
    o['g_dirt']=im
    im,d=on(96,64,(206,188,160),6,7); d.rounded_rectangle((14*S,12*S,82*S,52*S),16*S,fill=(240,236,224,255)); d.rounded_rectangle((17*S,15*S,79*S,49*S),14*S,fill=(46,168,190,255))
    for i in range(12): x,y=rnd.randrange(22,68),rnd.randrange(19,44); d.arc((x*S,y*S,(x+9)*S,(y+4)*S),190,350,fill=(190,240,240,180),width=S)
    for i in range(6): d.rounded_rectangle(((8+i*14)*S,55*S,(16+i*14)*S,60*S),S,fill=(236,120,90,255) if i%2 else (240,214,120,255))
    o['g_pool']=im
    # The elevated line from above, and one car of its trains.
    im,d=on(96,48,(58,50,48),6,8)
    for x in range(0,96,6): d.rectangle((x*S,5*S,(x+3)*S,43*S),fill=(96,76,58,255))
    for y in(12,20,28,36): d.rectangle((0,y*S,96*S,(y+1.4)*S),fill=(196,186,176,255))
    for y in(0,46): d.rectangle((0,y*S,96*S,(y+2)*S),fill=(44,60,56,255))
    o['g_rail']=im
    return o
def signs():
    o={}
    def board(bg,W=150,H=72): im=Image.new('RGB',(W*S,H*S),bg); return im,ImageDraw.Draw(im,'RGBA')
    im,d=board((232,86,48)); c=lambda x,y,r,**k: d.ellipse(((x-r)*S,(y-r)*S,(x+r)*S,(y+r)*S),**k)
    for i in range(12):
        a=i*math.pi/6; d.polygon([(75*S,38*S)]+[((75+110*math.cos(a+e))*S,(38+110*math.sin(a+e))*S) for e in(-.13,.13)],fill=(246,176,58,255))
    d.arc((38*S,2*S,112*S,40*S),180,360,fill=(28,22,26,255),width=4*S); d.rounded_rectangle((26*S,20*S,124*S,62*S),5*S,fill=(28,22,26,255)); d.rounded_rectangle((29*S,23*S,121*S,59*S),4*S,fill=(196,192,184,255))
    for x in(46,104): c(x,42,14,fill=(28,22,26,255)); c(x,42,10,fill=(92,86,90,255)); c(x,42,4,fill=(28,22,26,255))
    d.rectangle((63*S,27*S,87*S,38*S),fill=(28,22,26,255)); d.rectangle((63*S,42*S,87*S,54*S),fill=(120,30,30,255)); c(70,48,3,fill=(230,220,200,255)); c(80,48,3,fill=(230,220,200,255)); o['b_box']=im
    im,d=board((26,58,96)); d.polygon([(0,72*S),(0,50*S),(150*S,22*S),(150*S,72*S)],fill=(214,44,52,255)); d.polygon([(0,50*S),(0,46*S),(150*S,18*S),(150*S,22*S)],fill=(250,240,214,255))
    d.polygon([(p[0]*S,p[1]*S) for p in((34,18),(56,15),(63,32),(88,42),(114,46),(121,56),(36,57))],fill=(250,246,234,255)); d.polygon([(p[0]*S,p[1]*S) for p in((34,57),(121,56),(120,62),(35,63))],fill=(228,218,196,255))
    for i in range(4): d.line(((60+i*8)*S,(33+i*3)*S,(66+i*8)*S,(27+i*3.6)*S),fill=(26,58,96,255),width=2*S)
    d.polygon([(p[0]*S,p[1]*S) for p in((44,34),(66,54),(76,54),(50,30))],fill=(214,44,52,255)); o['b_shoe']=im
    im,d=board((20,18,40)); d.rectangle((0,46*S,150*S,72*S),fill=(238,120,86,255)); c(108,44,24,fill=(255,206,104,255)); d.rectangle((0,54*S,150*S,72*S),fill=(32,96,120,255))
    for i in range(5): d.rectangle(((88+i*3)*S,(57+i*3)*S,(128-i*3)*S,(58+i*3)*S),fill=(255,206,104,230))
    d.line((40*S,72*S,46*S,30*S),fill=(12,10,20,255),width=4*S)
    for a in range(200,350,24): d.line((46*S,30*S,(46+26*math.cos(math.radians(a)))*S,(34+18*math.sin(math.radians(a)))*S),fill=(12,10,20,255),width=4*S)
    o['b_palm']=im
    im,d=board((242,196,62)); c(52,36,30,fill=(24,20,24,255)); [c(52,36,q,outline=(74,66,72,255),width=S) for q in(26,22,18,14)]; c(52,36,10,fill=(206,40,46,255)); c(52,36,2,fill=(242,196,62,255))
    d.line((112*S,8*S,112*S,34*S,78*S,50*S),fill=(24,20,24,255),width=3*S); c(112,10,6,fill=(24,20,24,255)); d.polygon([(p[0]*S,p[1]*S) for p in((72,48),(82,44),(86,52),(76,56))],fill=(206,40,46,255)); o['b_disc']=im
    # Spray paint for a blind wall: three fat letters falling over each other, a crown, an arrow, drips.
    im,d=board((94,62,56),170,72); f=ImageFont.truetype(R+'/dl/f/AlfaSlabOne-Regular.ttf',58*S)
    for x,y,q in((20,20,26),(60,52,30),(112,16,28),(150,50,24)): d.ellipse(((x-q)*S,(y-q*.6)*S,(x+q)*S,(y+q*.6)*S),fill=(56,120,150,120))
    for k,(ch,x,turn,a,b) in enumerate((('C',34,9,(255,214,70),(240,96,40)),('T',84,-7,(255,120,170),(190,40,120)),('C',132,8,(150,240,220),(40,140,190)))):
        g=Image.new('L',im.size); ImageDraw.Draw(g).text((x*S,40*S),ch,font=f,fill=255,anchor='mm',stroke_width=2*S); g=g.rotate(turn,Image.BICUBIC,center=(x*S,40*S))
        grow=lambda n: g.filter(ImageFilter.MaxFilter(n*2+1))
        fill=Image.new('RGB',im.size); fd=ImageDraw.Draw(fill)
        for y in range(im.height): e=y/im.height; fd.line((0,y,im.width,y),fill=tuple(int(p+(q-p)*e) for p,q in zip(a,b)))
        im.paste((18,16,30),(3*S,3*S),grow(7)); im.paste((250,246,236),(0,0),grow(6)); im.paste((18,16,30),(0,0),grow(4)); im.paste(fill,(0,0),g)
    d=ImageDraw.Draw(im,'RGBA')
    d.polygon([(p[0]*S,p[1]*S) for p in((70,11),(67,1),(76,6),(84,0),(92,6),(101,1),(98,11))],fill=(255,214,70,255),outline=(18,16,30,255))
    d.line([(p[0]*S,p[1]*S) for p in((146,66),(160,60),(158,40))],fill=(255,120,170,255),width=4*S); d.polygon([(p[0]*S,p[1]*S) for p in((151,42),(165,42),(157,30))],fill=(255,120,170,255))
    for x,l in((30,8),(88,12),(128,9)): d.line((x*S,58*S,x*S,(58+l)*S),fill=(250,246,236,220),width=S)
    o['b_wall']=im
    # One car of the elevated line, sprayed from end to end; its windows are lit.
    im,d=board((142,44,40),200,44); d.rectangle((0,0,200*S,5*S),fill=(150,146,140,255)); d.rectangle((0,38*S,200*S,44*S),fill=(38,34,36,255))
    for i,col in enumerate(((250,190,50),(60,170,196),(230,80,130),(240,236,220),(110,190,90),(240,120,40))): d.polygon([((i*34-8+a)*S,b*S) for a,b in((0,38),(12,24),(20,30),(34,22),(42,38))],fill=(*col,255))
    for i in range(10):
        x=6+i*19.4; w=9 if i%3==1 else 13; d.rectangle((x*S,9*S,(x+w)*S,(34 if i%3==1 else 21)*S),fill=(30,26,30,255)); d.rectangle(((x+1)*S,10*S,(x+w-1)*S,20*S),fill=(255,214,130,255))
    o['m_train']=im
    return o
size=json.load(open(R+'/size-town.json')); art={k:v.resize((v.width//S,v.height//S),Image.LANCZOS) for k,v in {**made(),**signs()}.items()}
def sheet(kind):
    im={n:Image.open(f'{R}/town-{kind}/{n}.png').convert('RGB') for n in size}
    # Only the fronts are drawn twice: the ground takes its evening from the lamps of the game.
    for n,i in art.items(): im[n]=i if kind=='day' or n in('m_train','b_box','b_shoe','b_palm','b_disc') or n[0]=='g' else ImageChops.multiply(i,Image.new('RGB',i.size,(170,140,176)))
    im['m_dot']=Image.new('RGB',(8,8),'#fff'); return im
day=sheet('day'); dusk=sheet('dusk'); W=1024; P=4; x=y=H=0; at={}
for n in sorted(day,key=lambda n:(-day[n].height,n)):
    w,h=day[n].size
    if x+w+P*2>W: x=0; y+=H; H=0
    at[n]=[x+P,y+P,w,h]; x+=w+P*2; H=max(H,h+P*2)
Hh=(y+H+3)//4*4; print('sheet',W,Hh,len(at))
for kind,im in(('day',day),('dusk',dusk)):
    s=Image.new('RGB',(W,Hh))
    for n,(x,y,w,h) in at.items(): s.paste(im[n].resize((w+P*2,h+P*2)),(x-P,y-P)); s.paste(im[n],(x,y))
    s.save(f'{O}/town-{kind}.webp',quality=78,method=6); s.save(f'{R}/sheet-town-{kind}.png'); print(kind,os.path.getsize(f'{O}/town-{kind}.webp'))
open(O+'/../js/townkit.js','w',newline='\n').write('// Written by tools/city/pack_town.py: where each picture sits on the second sheet, and how many metres a front measures.\nexport default '+json.dumps({'w':W,'h':Hh,'at':at,'size':size},separators=(',',':'))+';\n')
