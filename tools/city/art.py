"""Neon tubes and spray paint. Every name on these walls is made up for the game."""
import math,os,random
from PIL import Image,ImageChops,ImageDraw,ImageEnhance,ImageFilter,ImageFont
FILES={'lime':'Limelight-Regular','bebas':'BebasNeue-Regular','lob':'Lobster-Regular','slab':'AlfaSlabOne-Regular','modak':'Modak-Regular','tag':'SedgwickAveDisplay-Regular','chango':'Chango-Regular','yellow':'Yellowtail-Regular'}
ROOT=['.']
def font(n,s):
    for d in('/dl/f/','/fonts/'):
        if os.path.exists(ROOT[0]+d+FILES[n]+'.ttf'): return ImageFont.truetype(ROOT[0]+d+FILES[n]+'.ttf',int(s))
    raise FileNotFoundError(FILES[n])

# Neon: drawn on black, the game adds it to what is behind it.
class Neon:
    def __init__(self,w,h,s=2): self.w,self.h,self.s=w*s,h*s,s; self.tubes=[]
    def _mask(self): m=Image.new('L',(self.w,self.h),0); return m,ImageDraw.Draw(m)
    def text(self,t,f,size,x,y,c,wide=1.2,fill=False):
        m,d=self._mask(); s=self.s; ft=font(f,size*s); k=max(1,round(wide*s))
        d.text((x*s,y*s),t,font=ft,fill=0 if not fill else 255,anchor='mm',stroke_width=k,stroke_fill=255)
        if not fill:
            i,e=self._mask(); e.text((x*s,y*s),t,font=ft,fill=255,anchor='mm'); m=ImageChops.subtract(m,i.filter(ImageFilter.MinFilter(3)))
        self.tubes.append((m,c)); return self
    def line(self,pts,c,wide=2.4,close=False):
        m,d=self._mask(); s=self.s; p=[(x*s,y*s) for x,y in pts]; p=p+p[:2] if close else p; d.line(p,fill=255,width=round(wide*s),joint='curve')
        for x,y in p: r=wide*s/2; d.ellipse((x-r,y-r,x+r,y+r),fill=255)
        self.tubes.append((m,c)); return self
    def ring(self,x,y,r,c,wide=2.4):
        m,d=self._mask(); s=self.s; d.ellipse(((x-r)*s,(y-r)*s,(x+r)*s,(y+r)*s),outline=255,width=round(wide*s)); self.tubes.append((m,c)); return self
    def frame(self,c,inset=5,r=9,wide=2.2):
        m,d=self._mask(); s=self.s; d.rounded_rectangle((inset*s,inset*s,self.w-inset*s,self.h-inset*s),r*s,outline=255,width=round(wide*s)); self.tubes.append((m,c)); return self
    def done(self,halo=.75):
        out=Image.new('RGB',(self.w,self.h)); s=self.s
        for m,c in self.tubes:
            flat=Image.new('RGB',out.size,c)
            for r,a in((9*s,halo),(3.2*s,.8)): out=ImageChops.add(out,Image.composite(flat,Image.new('RGB',out.size),m.filter(ImageFilter.GaussianBlur(r)).point(lambda v,a=a:int(v*a))))
        for m,c in self.tubes:
            # The gas is white in the middle of the tube.
            core=Image.blend(Image.new('RGB',out.size,c),Image.new('RGB',out.size,'#fff'),.55); out.paste(Image.new('RGB',out.size,c),(0,0),m); out.paste(core,(0,0),m.filter(ImageFilter.MinFilter(3)).filter(ImageFilter.GaussianBlur(.6*s)))
        # Its light must have died out before the edge of the picture, or the edge shows.
        e=Image.new('L',out.size,0); ImageDraw.Draw(e).rectangle((4*s,4*s,self.w-4*s,self.h-4*s),fill=255); e=e.filter(ImageFilter.GaussianBlur(2*s)); return Image.composite(out,Image.new('RGB',out.size),e)
def star(x,y,r,k=.42,n=5): return [(x+math.sin(i*math.pi/n)*r*(1 if i%2==0 else k),y-math.cos(i*math.pi/n)*r*(1 if i%2==0 else k)) for i in range(n*2)]

# Spray paint.
def ramp(size,stops):
    w,h=size; g=Image.new('RGB',(1,len(stops)))
    for i,c in enumerate(stops): g.putpixel((0,i),ImageColor(c))
    return g.resize((w,h),Image.BICUBIC)
def ImageColor(c):
    from PIL import ImageColor as I
    return I.getrgb(c)
def throwup(im,word,cx,cy,size,fill,line='#120d18',block='#2b1440',cloud=None,f='modak',seed=1,tight=.8,deep=7,lean=9,drips=5):
    """Fat letters leaning on each other: a cloud behind, a block of shadow, an outline, a fade and a shine."""
    R=random.Random(seed); ft=font(f,size); W,H=im.size; k=max(2,size//22); letters=[]
    adv=[ft.getlength(ch)*tight for ch in word]; x=cx-sum(adv)/2
    for ch,a in zip(word,adv):
        pad=size; box=(int(a+pad*2),int(size*1.2+pad*2)); one=[]
        turn=R.uniform(-lean,lean); up=R.uniform(-.07,.07)*size; grow=R.uniform(.94,1.12)
        for st in(0,k,k*3):
            m=Image.new('L',box,0); ImageDraw.Draw(m).text((box[0]/2,box[1]/2),ch,font=font(f,size*grow),fill=255,anchor='mm',stroke_width=st,stroke_fill=255); one.append(m.rotate(turn,Image.BICUBIC))
        letters.append((one,(int(x+a/2-box[0]/2),int(cy+up-box[1]/2)))); x+=a
    def layer(i):
        m=Image.new('L',(W,H),0)
        for one,at in letters: m.paste(255,at,one[i])
        return m
    if cloud: im.paste(Image.new('RGB',(W,H),cloud),(0,0),ImageChops.offset(layer(2).filter(ImageFilter.GaussianBlur(k*.7)),0,k))
    out=layer(1)
    for i in range(deep*k//2,0,-1): im.paste(ImageColor(block),(0,0),ImageChops.offset(out,i,i))
    d=ImageDraw.Draw(im)
    for _ in range(drips):
        dx=R.uniform(cx-sum(adv)/2.3,cx+sum(adv)/2.3); d.line((dx,cy+size*.2,dx,cy+size*R.uniform(.5,.78)),fill=ImageColor(block),width=max(1,k//2))
    paint=ramp((W,int(size*1.1)),fill); full=Image.new('RGB',(W,H),fill[-1]); full.paste(paint,(0,int(cy-size*.5)))
    for one,at in letters:
        im.paste(ImageColor(line),at,one[1]); m=Image.new('L',(W,H),0); m.paste(one[0],at); im.paste(full,(0,0),m)
        shine=ImageChops.subtract(m,ImageChops.offset(m,k,k)); im.paste(Image.new('RGB',(W,H),'#fff'),(0,0),shine.point(lambda v:int(v*.75)))
    return im
def tag(im,word,x,y,size,c,turn=0):
    m=Image.new('L',(int(size*len(word)*.8),int(size*1.6)),0); ImageDraw.Draw(m).text((m.width/2,m.height/2),word,font=font('tag',size),fill=255,anchor='mm',stroke_width=max(0,int(size//26)),stroke_fill=255); m=m.rotate(turn,Image.BICUBIC); im.paste(ImageColor(c),(int(x-m.width/2),int(y-m.height/2)),m)
def boombox(d,x,y,w,body='#d8d3c8',s=1):
    h=w*.5; k=w/100; r=lambda a,b,c,e,**q: d.rounded_rectangle((x-w/2+a*k,y-h/2+b*k,x-w/2+c*k,y-h/2+e*k),max(1,3*k),**q)
    r(22,-14,78,8,outline='#17131f',width=max(2,int(4*k))); r(-1.5,-1.5,101.5,51.5,fill='#17131f'); r(0,0,100,50,fill=body); r(33,5,67,14,fill='#17131f'); r(35,7,56,12,fill='#ffb52e')
    r(34,18,66,36,fill='#17131f'); r(38,22,62,32,fill='#5a5166')
    for i in range(5): r(34+i*6.6,39,39+i*6.6,45,fill='#e0261d' if i==0 else '#17131f')
    for cx in(17,83):
        for rr,c in((15.5,'#17131f'),(13,'#4a4356'),(10,'#17131f'),(4.5,'#c9c3b6')): d.ellipse((x-w/2+(cx-rr)*k,y-h/2+(25-rr)*k,x-w/2+(cx+rr)*k,y-h/2+(25+rr)*k),fill=c)
def onto(wall,im,keep=.5):
    """Paint on brick: the wall still shows through."""
    g=wall.convert('L').resize(im.size); lo=sum(g.getdata())/(im.width*im.height); g=g.point(lambda v:max(0,min(255,int(255*(1-keep)+keep*210*v/max(1,lo))))); return ImageChops.multiply(im,Image.merge('RGB',(g,)*3))
