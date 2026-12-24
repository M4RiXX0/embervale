"""Draw scalable menu glyphs independently from the 32 px terrain atlas."""
from pathlib import Path
from math import sin, cos, pi
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1] / 'assets' / 'menu'
ink, gold, snow, blue = '#29364d', '#ffce79', '#fff5de', '#90b9e2'

def begin():
    global image, draw
    image = Image.new('RGBA', (256, 256))
    draw = ImageDraw.Draw(image)

def save(name):
    image.resize((96, 96),Image.Resampling.LANCZOS).save(ROOT / (name+'.png'))

def line(points,color=snow,width=19):
    draw.line(points, color, width, joint='curve')
    r=width//2
    for x,y in points:
        draw.ellipse((x-r,y-r,x+r,y+r),color)

def shape(points,color=snow):
    draw.polygon(points,color)

begin()
for i in range(8):
    a=i*pi/4
    line([(128+81*cos(a),128+81*sin(a)),(128+101*cos(a),128+101*sin(a))],snow,36)
draw.ellipse((33,33,223,223),snow)
draw.ellipse((80,80,176,176),(0,0,0,0))
save('gear')
for name,points in [('plus',[(128,34),(128,222),(34,128),(222,128)]),('close',[(50,50),(206,206),(206,50),(50,206)])]:
    begin()
    line(points[:2],snow,26)
    line(points[2:],snow,26)
    save(name)
begin()
line([(119,46),(34,128),(119,210)],snow,24)
line([(40,128),(228,128)],snow,24)
save('left')
begin()
shape([(56,30),(227,128),(56,226)])
line([(56,30),(227,128),(56,226),(56,30)],snow,16)
save('play')
begin()
line([(128,66),(128,222)])
for side in [-1,1]:
    line([(128,66),(128+side*42,43),(128+side*102,36),(128+side*102,192),(128+side*47,201),(128,222)])
save('book')
begin()
line([(35,36),(176,36),(222,82),(222,220),(35,220),(35,36)])
line([(85,36),(85,94),(164,94),(164,36)])
line([(79,220),(79,149),(178,149),(178,220)])
save('save')
# Layered steel, enamel and brass.
begin()
draw.pieslice((25,28,231,236),180,360,blue)
shape([(25,120),(231,120),(222,217),(170,229),(164,161),(92,161),(86,229),(34,217)],blue)
shape([(36,122),(220,122),(202,161),(55,161)],ink)
line([(128,34),(128,181)],gold,21)
line([(43,99),(89,58)],snow,11)
save('gear1')
begin()
shape([(15,79),(69,29),(98,32),(128,71),(158,32),(187,29),(241,79),(200,114),(197,220),(128,235),(59,220),(56,114)],blue)
line([(48,86),(128,126),(208,86)],snow,13)
line([(61,185),(128,202),(195,185)],gold,15)
shape([(128,91),(145,121),(128,149),(111,121)],gold)
save('gear2')
begin()
shape([(54,31),(202,31),(223,221),(153,227),(128,113),(103,227),(33,221)],blue)
line([(58,48),(198,48)],gold,27)
for side in [-1,1]:
    line([(128+side*44,150),(128+side*76,145)],snow,12)
save('gear3')
begin()
for x,y in [(98,5),(12,48)]:
    shape([(x,y+21),(x+78,y+21),(x+85,y+112),(x+140,y+131),(x+140,y+170),(x+5,y+170)],ink)
    shape([(x+7,y+26),(x+73,y+26),(x+80,y+120),(x+132,y+138),(x+132,y+159),(x+10,y+159)],blue)
    line([(x+8,y+50),(x+73,y+50)],gold,15)
save('gear4')
for i in range(5):
    begin()
    line([(128,92),(128,228)],'#ce8547',24)
    if i==0:shape([(12,110),(50,53),(125,30),(206,53),(244,110),(167,78),(89,78)],blue)
    if i==1:shape([(66,54),(160,49),(215,19),(239,134),(165,123),(135,91),(66,91)],blue)
    if i==2:shape([(61,55),(128,17),(195,55),(183,112),(128,129),(73,112)],blue)
    if i>=3:
        y=8 if i==3 else 62
        shape([(128,y),(163,y+46),(149,172),(107,172),(93,y+46)],blue)
        line([(68,173),(188,173)],gold,19)
        line([(128,y+26),(128,152)],snow,10)
    else:line([(111,81),(146,81)],gold,20)
    image=image.rotate(-40,resample=Image.Resampling.BICUBIC)
    save('tool'+str(i))

# Timber plates and linen pieces share the slot silhouettes.
for slot in range(1,5):
    src=Image.open(ROOT / f'gear{slot}.png').convert('RGBA')
    panel=src.copy()
    panel.putdata([(min(255,b),int(g*.68),int(r*.46),a) for r,g,b,a in src.getdata()])
    panel.save(ROOT / f'wood{slot}.png')
    begin()
    if slot==1:
        draw.pieslice((25,40,231,256),180,360,'#539c79')
        line([(31,153),(223,153)],gold,25)
    if slot==2:
        shape([(15,79),(69,29),(98,32),(128,71),(158,32),(187,29),(241,79),(211,130),(194,119),(201,225),(55,225),(62,119),(45,130)],'#539c79')
        line([(60,169),(196,169)],gold,13)
    if slot==3:
        shape([(54,31),(202,31),(221,221),(153,227),(128,113),(103,227),(33,221)],'#63869a')
        line([(58,48),(198,48)],gold,17)
    if slot==4:
        for x in (68,188):
            draw.rounded_rectangle((x-46,23,x+46,233),38,'#9b6141')
            line([(x-37,62),(x+37,132)],gold,18)
            line([(x+37,62),(x-37,132)],gold,18)
    save('cloth'+str(slot))
