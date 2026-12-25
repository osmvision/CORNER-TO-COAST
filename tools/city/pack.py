"""Signs, awnings and plain materials, then everything on one sheet: python pack.py ROOT OUT"""
import sys,json,os,random,math; sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from PIL import Image,ImageChops,ImageDraw,ImageFont,ImageFilter,ImageEnhance
R,O=sys.argv[1:3]; F=R+'/dl/f/'
K=R+'/x/downtown/Exports/glTF (Godot)/'
import art; from art import font; art.ROOT[0]=R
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
    def neon(t,f,size,w,h,c,bg='#17121c'):
        im,d=plate(w,h,bg); g=Image.new('RGB',im.size,bg); gd=ImageDraw.Draw(g); gd.text((w*S/2,h*S/2+S),t,font=font(f,size*S),fill=c,anchor='mm',stroke_width=S,stroke_fill=c); g=g.filter(ImageFilter.GaussianBlur(5*S)); d=ImageDraw.Draw(g); d.text((w*S/2,h*S/2+S),t,font=font(f,size*S),fill='#fff6ee',anchor='mm',stroke_width=S,stroke_fill=c); d.rounded_rectangle((3*S,3*S,w*S-3*S,h*S-3*S),6*S,outline=c,width=S*2); return g
    o['s_bar']=neon('Blue Note Bar'.replace('Blue Note','Lucky'),'lob',30,180,48,'#ff5a3c'); o['s_club']=neon('CLUB PARADISE','lime',28,280,52,'#ff3fa4')
    im,d=plate(220,46,'#8f1d16','#f4efe2'); text(d,(110*S,24*S),'BOXING GYM',fit('slab','BOXING GYM',195*S,30*S),'#f4efe2'); o['s_gym']=im
    im,d=plate(240,42,'#e8b330','#15130f'); text(d,(120*S,22*S),'AUTO BODY & TOW',fit('bebas','AUTO BODY & TOW',215*S,32*S),'#15130f'); o['s_auto']=im
    im,d=plate(240,42,'#22402f','#e8b330'); text(d,(120*S,22*S),'NEWS  ·  CIGARS',fit('slab','NEWS  ·  CIGARS',215*S,26*S),'#ffe08a'); o['s_news']=im
    for n,a,b in(('aw_green','#2f8a52','#f6efdc'),('aw_red','#b3221f','#f6efdc'),('aw_blue','#2a78a8','#f6efdc'),('aw_gold','#d99a1c','#f6efdc')):
        im,d=plate(160,28,b)
        for x in range(0,160,20): d.rectangle((x*S,0,(x+10)*S-1,28*S),fill=a)
        d.rectangle((0,24*S,160*S,28*S),fill=a); g=Image.linear_gradient('L').resize(im.size).point(lambda v:255-v//4); o[n]=Image.composite(im,Image.new('RGB',im.size),g)
    im,d=plate(80,40,'#cfcac2')
    for x in range(0,80,5): d.rectangle((x*S,0,(x+1)*S,40*S),fill='#8f8b85'); d.rectangle(((x+2)*S,0,(x+3)*S,40*S),fill='#e8e4dc')
    d.rectangle((0,0,80*S,2*S),fill='#8f8b85'); d.rectangle((0,38*S,80*S,40*S),fill='#77736d'); o['m_box']=im
    c=Image.open(K+'T_Concrete_BaseColor.png').convert('RGB').resize((256,256)); o['m_concrete']=ImageEnhance.Brightness(c).enhance(1.25).crop((0,0,160,160))
    o['m_white']=Image.new('RGB',(16,16),'#fff'); return o
from art import Neon,star,throwup,tag,boombox,onto,ramp
def neon_signs():
    """Tubes on black, for `Walls.neon`."""
    G,Y,P,C,Q,W0,B='#28f07a','#ffc22e','#ff3f8e','#2fc8ff','#ff3a26','#fff0d8','#4a7dff'; o={}
    o['n_kims']=Neon(300,132).text("Kim's",'yellow',112,150,54,Y,1.2,True).line([(30,113),(110,105),(200,106),(274,96)],G,7).done()
    o['n_open']=Neon(66,190).frame(G,6,10,4).text('OPEN','bebas',30,33,30,W0,.6,True).line([(16,48),(50,48)],P,2.4).text('24','slab',38,33,80,P,1.2,True).text('HRS','bebas',30,33,116,W0,.6,True).line([(16,134),(33,150),(50,134)],G,3).line([(16,150),(33,166),(50,150)],G,3).done()
    n=Neon(220,220)
    for i in range(20):
        a=i*math.pi/10; n.line([(110+math.sin(a)*88,114-math.cos(a)*88),(110+math.sin(a)*(103 if i%2 else 97),114-math.cos(a)*(103 if i%2 else 97))],Q if i%2 else Y,5)
    o['n_star']=n.line(star(110,114,82),Y,9,True).line(star(110,114,58),'#ff7a1e',6,True).line(star(110,114,26),Q,6,True).done()
    n=Neon(62,220).frame(Q,6,8,4)
    for i,ch in enumerate('LOANS'): n.text(ch,'slab',33,31,34+i*38,Y,.7,True)
    o['n_loans']=n.done()
    n=Neon(320,140).text('SUDS','modak',116,150,84,C,5)
    for x,y,r,c in((262,40,17,W0),(292,68,10,C),(288,22,8,P),(26,40,11,W0),(48,20,7,C),(236,18,6,W0)): n.ring(x,y,r,c,4.5)
    o['n_suds']=n.done()
    o['n_shorty']=Neon(300,120).text("Shorty's",'yellow',92,146,48,Q,1.4,True).line([(34,106),(266,94)],C,7).done()
    o['n_pops']=Neon(250,130).text("Pops'",'lob',92,125,54,Q,1,True).line([(30,116),(125,108),(222,113)],Y,6).done()
    o['n_cola']=Neon(60,150).line([(24,14),(36,14),(37,48),(46,66),(46,138),(14,138),(14,66),(23,48)],G,5,True).line([(17,84),(43,84)],Y,5).line([(17,114),(43,114)],Y,5).done()
    n=Neon(230,130).text('Lucky','yellow',80,88,58,Q,1.2,True).line([(166,34),(214,34),(190,70),(166,34)],C,5).line([(190,70),(190,104)],C,5).line([(174,106),(206,106)],C,5).ring(184,28,6,G,2.6).line([(30,112),(150,100)],Y,5)
    o['n_bar']=n.done()
    n=Neon(330,130).text('PARADISE','lime',48,186,82,P,1.6,True).line([(50,122),(46,92),(52,62),(60,40)],Y,6).line([(40,112),(320,112)],C,5)
    for a in((-34,-4),(-26,-22),(-4,-30),(20,-24),(32,-4),(24,14),(-26,14)): n.line([(60,40),(60+a[0]*.6,40+a[1]-4),(60+a[0],40+a[1]+4)],G,5)
    o['n_club']=n.done()
    o['n_gym']=Neon(260,110).frame(Q,6,10,5).text('BOXING','slab',44,130,42,W0,.8,True).text('GYM','slab',34,130,82,Q,.8,True).line([(24,82),(82,82)],Y,3).line([(178,82),(236,82)],Y,3).done()
    return o
def pictures(night):
    o={}; S2=S
    def canvas(w,h,c): return Image.new('RGB',(w*S2,h*S2),c)
    brick=Image.open(f"{R}/{'dusk' if night else 'day'}/side.png").convert('RGB')
    # The wall over the dancers: rays, the box that plays, and the crew's name on top.
    w,h=360,380; im=canvas(w,h,'#0d6f78'); d=ImageDraw.Draw(im); cx,cy=180*S,262*S
    for i in range(18):
        a=i*math.pi/9; b=a+math.pi/18; L=900*S; d.polygon([(cx,cy),(cx+math.cos(a)*L,cy+math.sin(a)*L),(cx+math.cos(b)*L,cy+math.sin(b)*L)],fill='#f39a1f' if i%2 else '#e8462a')
    for r,c in((150,'#ffd45a'),(128,'#e02f55'),(108,'#4b1d6e')): d.ellipse((cx-r*S,cy-r*S,cx+r*S,cy+r*S),fill=c)
    boombox(d,cx,cy+2*S,236*S)
    for x,y,k in((40,190,1.1),(322,205,1),(60,346,.8),(306,344,.9)): d.polygon([(p*S,q*S) for p,q in star(x,y,20*k)],fill='#fff3cf',outline='#17131f')
    throwup(im,'BOOGIE',176*S,84*S,112*S,('#fff27a','#ffb01f','#ff4fa0'),block='#2a0f52',cloud='#19c2c9',seed=5,deep=8)
    im=im.resize((w*5//4,h*5//4),Image.LANCZOS); o['g_mural']=onto(brick.crop((0,0,240,180)),im,.35)
    # A long wall where everybody left something.
    w,h=640,118; im=canvas(w,h,'#8d8791'); con=Image.open(K+'T_Concrete_BaseColor.png').convert('RGB'); im=onto(con.crop((0,0,512,96)),im,.9); d=ImageDraw.Draw(im)
    d.rectangle((0,96*S,w*S,h*S),fill='#5d5764')
    for x,t,s2,c,a in((22,'NITE',34,'#1c1722',8),(210,'zep 3',30,'#e8e2d2',-6),(424,'RAE',36,'#c21f2a',6),(610,'MOZ',34,'#1c1722',-10),(300,'koze',24,'#1c1722',4)): tag(im,t,x*S,24*S,s2*S,c,a)
    throwup(im,'DUSK',112*S,64*S,84*S,('#8ff2ff','#1f8fe8','#4b2bc0'),cloud='#ff4f9a',seed=2)
    throwup(im,'KOZE',318*S,64*S,86*S,('#ffe95a','#ff9a1f','#e8321f'),block='#3a0d2a',cloud='#1fb8a8',seed=9)
    throwup(im,'SPIN9',524*S,64*S,78*S,('#d8ff6a','#3fcf5a','#0d7f6a'),block='#1b1548',cloud='#f2ede0',seed=4); o['g_wall']=im.resize((w*5//4,h*5//4),Image.LANCZOS)
    # Two cars of the train that crosses over it, painted end to end.
    for name,word,fill,cloud,sd in(('s_train','NIGHTOWL',('#ffef7a','#ff7a2a','#e0246a'),'#2a1a78',3),('s_train2','ROYALZ',('#c9fbff','#35b8ff','#7a2be8'),'#e8321f',8)):
        w,h=420,92; im=canvas(w,h,'#a9adb4' if not night else '#777a92'); d=ImageDraw.Draw(im)
        for y in range(56,88,5): d.line((0,y*S,w*S,y*S),fill='#8b8f98' if not night else '#5f627a',width=S)
        d.rectangle((0,0,w*S,7*S),fill='#5a5c68'); d.rectangle((0,84*S,w*S,h*S),fill='#24222c')
        throwup(im,word,w//2*S,58*S,66*S,fill,block='#1a0f3a',cloud=cloud,seed=sd,tight=.92,deep=4,drips=3); d=ImageDraw.Draw(im)
        for i in range(11):
            x=(14+i*36)*S
            if i in(2,8): d.rectangle((x,12*S,x+24*S,84*S),outline='#24222c',width=2*S); d.rectangle((x+4*S,16*S,x+20*S,38*S),fill='#ffd98a'); continue
            d.rounded_rectangle((x,13*S,x+28*S,36*S),3*S,fill='#ffd98a' if (i*7+sd)%5 else '#ffb95a',outline='#24222c',width=2*S)
            if (i*5+sd)%3: d.ellipse((x+9*S,19*S,x+18*S,28*S),fill='#3a2a30'); d.rectangle((x+7*S,27*S,x+20*S,34*S),fill='#3a2a30')
        o[name]=im.resize((w*5//4,h*5//4),Image.LANCZOS)
    # The bus: a bright room on wheels.
    w,h=260,74; im=canvas(w,h,'#e9e4d6' if not night else '#b9aebb'); d=ImageDraw.Draw(im); lit='#d8f0e0' if night else '#33424c'
    d.rectangle((0,38*S,w*S,47*S),fill='#d9531e'); d.rectangle((0,49*S,w*S,52*S),fill='#1f3f7c'); d.rectangle((0,0,w*S,6*S),fill='#8a8494'); d.rectangle((0,70*S,w*S,h*S),fill='#221f28')
    for i in range(8):
        x=(8+i*31)*S; door=i in(2,7); d.rounded_rectangle((x,10*S,x+27*S,(35 if not door else 68)*S),3*S,fill=lit,outline='#221f28',width=2*S)
        if door: d.line((x+13*S,10*S,x+13*S,68*S),fill='#221f28',width=2*S)
        elif i!=5: d.ellipse((x+8*S,17*S,x+17*S,26*S),fill='#3b2d35'); d.rectangle((x+6*S,25*S,x+20*S,33*S),fill=['#7a2a2a','#2f4a7a','#6a5a2a'][i%3])
        d.line((x+3*S,14*S,x+24*S,14*S),fill='#ffffff',width=S)
    text(d,(142*S,43*S),'METRO CITY TRANSIT',font('bebas',11*S),'#fff'); o['s_bus']=im
    im=canvas(80,74,'#e9e4d6' if not night else '#b9aebb'); d=ImageDraw.Draw(im); d.rounded_rectangle((6*S,17*S,74*S,45*S),4*S,fill=lit,outline='#221f28',width=2*S); d.line((40*S,17*S,40*S,45*S),fill='#221f28',width=2*S); d.ellipse((52*S,24*S,64*S,36*S),fill='#3b2d35'); d.rectangle((50*S,35*S,67*S,44*S),fill='#2f4a7a')
    d.rectangle((10*S,3*S,70*S,15*S),fill='#15130f'); text(d,(40*S,9*S),'9  AVENUE',font('bebas',13*S),'#ffc24a'); d.rectangle((0,48*S,80*S,55*S),fill='#d9531e'); d.rectangle((0,68*S,80*S,74*S),fill='#221f28')
    for x in(13,67): d.ellipse(((x-6)*S,56*S,(x+6)*S,68*S),fill='#fffbe0')
    o['s_busfront']=im
    # The big board over the roofs, seen from three streets away.
    w,h=300,142; im=canvas(w,h,'#0b5a63'); d=ImageDraw.Draw(im); cx,cy=236*S,84*S
    for i in range(16):
        a=i*math.pi/8; b=a+math.pi/16; d.polygon([(cx,cy),(cx+math.cos(a)*600*S,cy+math.sin(a)*600*S),(cx+math.cos(b)*600*S,cy+math.sin(b)*600*S)],fill='#11747a')
    d.ellipse((cx-50*S,cy-50*S,cx+50*S,cy+50*S),fill='#ff8f1f'); d.ellipse((cx-40*S,cy-40*S,cx+40*S,cy+40*S),fill='#ffc64a')
    for k,c in((5,'#fff3cf'),(0,'#8a3a14')): d.rounded_rectangle((cx-(17+k)*S,cy-(18+k)*S,cx+(17+k)*S,cy+(50+k)*S),7*S,fill=c); d.polygon([(cx-(17+k)*S,cy-10*S),(cx-(7+k)*S,cy-38*S),(cx+(7+k)*S,cy-38*S),(cx+(17+k)*S,cy-10*S)],fill=c); d.rectangle((cx-(7+k)*S,cy-(64+k)*S,cx+(7+k)*S,cy-36*S),fill=c)
    d.rectangle((cx-17*S,cy+2*S,cx+17*S,cy+30*S),fill='#fff3cf'); d.ellipse((cx-10*S,cy+6*S,cx+10*S,cy+26*S),fill='#0b5a63'); d.rectangle((cx-9*S,cy-68*S,cx+9*S,cy-60*S),fill='#e8462a')
    text(d,(98*S,36*S),'Corner',font('yellow',62*S),'#ffd27a',shadow='#052b2e'); text(d,(100*S,84*S),'COLA',font('chango',50*S),'#fff3cf',shadow='#052b2e'); text(d,(98*S,123*S),'STAYS COLD. STAYS LOYAL.',font('bebas',20*S),'#ffd27a'); d.rectangle((0,0,w*S-1,h*S-1),outline='#fff3cf',width=4*S); o['s_board']=im
    # The picture palace: what plays tonight, on a wall of light.
    w,h=340,74; im=canvas(w,h,'#7a0c16'); d=ImageDraw.Draw(im); d.rectangle((7*S,8*S,(w-7)*S,(h-8)*S),fill='#fff6dc'); f1=fit('bebas','LAST TRAIN TO MIDNIGHT',312*S,37*S)
    text(d,(170*S,26*S),'LAST TRAIN TO MIDNIGHT',f1,'#b3141c'); text(d,(170*S,53*S),'ALL NIGHT  ·  2 FILMS  $1.50',fit('bebas','ALL NIGHT  ·  2 FILMS  $1.50',300*S,23*S),'#1a1613')
    for y in(39,63): d.line((10*S,y*S,(w-10)*S,y*S),fill='#d8c9a8',width=S)
    o['s_marquee']=im; im=canvas(90,74,'#7a0c16'); d=ImageDraw.Draw(im); d.rectangle((7*S,8*S,83*S,66*S),fill='#fff6dc'); text(d,(45*S,27*S),'2 FILMS',font('bebas',28*S),'#b3141c'); text(d,(45*S,53*S),'$1.50',font('bebas',24*S),'#1a1613'); o['s_marqside']=im
    im=canvas(58,270,'#8f0d18'); d=ImageDraw.Draw(im); d.rectangle((3*S,3*S,55*S,267*S),outline='#ffd27a',width=S*2)
    for i,c in enumerate('RIALTO'): text(d,(29*S,(33+i*41)*S),c,font('lime',46*S),'#fff3cf',shadow='#4d0508')
    o['s_blade']=im
    # Bills pasted over older bills.
    rr=random.Random(6); im=canvas(150,60,'#3a2b2c'); d=ImageDraw.Draw(im)
    for i in range(7):
        x,y=2+i*21,rr.randint(3,12); c=['#e8462a','#f2e3b8','#1f8f8a','#ffb52e','#d8d3c8','#7a2be8','#e02f55'][i]; d.rectangle((x*S,y*S,(x+19)*S,(y+40)*S),fill=c); d.ellipse(((x+4)*S,(y+6)*S,(x+15)*S,(y+17)*S),fill='#17131f'); d.rectangle(((x+3)*S,(y+22)*S,(x+16)*S,(y+26)*S),fill='#17131f'); d.rectangle(((x+3)*S,(y+30)*S,(x+13)*S,(y+33)*S),fill='#17131f')
    o['m_bills']=im
    return o
signs=make(); tubes=neon_signs(); size=json.load(open(R+'/size.json')); names=[n for n in size if n!='roofs']+['roof%d'%i for i in range(5)]
# Paper, cloth and stone take the colour of the evening.
DIM=('aw_','m_concrete','m_white','m_bills')
# The player's own streets are only ever seen in the evening: by day these places on the sheet stay black.
EVENING=('g_','s_train','s_bus','s_board','s_mar','s_blade','s_barber','barber','grocery','brown4','m_bills','n_kims','n_open','n_shorty')
def sheet(kind):
    im={n:Image.open(f'{R}/{kind}/{n}.png').convert('RGB') for n in names}
    for n,i in {**signs,**tubes,**pictures(kind=='dusk')}.items(): im[n]=ImageChops.multiply(i,Image.new('RGB',i.size,(150,128,178))) if kind=='dusk' and n.startswith(DIM) else i
    return {n:Image.new('RGB',i.size) if kind=='day' and n.startswith(EVENING) else i for n,i in im.items()}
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
