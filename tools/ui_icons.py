"""Draw scalable menu glyphs independently from the 32 px terrain atlas."""
from pathlib import Path
from math import sin, cos, pi
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1] / 'assets' / 'menu'
snow = '#fff5de'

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
