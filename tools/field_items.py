"""Native 32-pixel stonework, handles and gathering sprites."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter

root = Path(__file__).resolve().parents[1] / 'assets/textures'
items = root / 'items'
blocks = root / 'blocks'
wood = ['#382322','#673822','#99572f','#c68246','#e7ac64']
rock = ['#2a2931','#444450','#636573','#898b96','#b5b6b9']
rough = ['#322d30','#51494b','#736964','#998c7c','#c3b39c']


def blank():
    return Image.new('RGBA', (32, 32))


def outline(im, color):
    out = Image.new('RGBA', im.size, color)
    out.putalpha(im.getchannel('A').filter(ImageFilter.MaxFilter(3)))
    out.alpha_composite(im)
    return out


def haft(end):
    im = blank()
    d = ImageDraw.Draw(im)
    for i, c in enumerate([4,3,2,1]):
        d.line([(2+i,26),(end+i,28-end)],wood[c])
    for x in (4,9,16):
        if x < end:
            d.line([(x,29-x),(x+2,27-x)],wood[2])
    return outline(im,wood[0])


shapes = [
    ([(4,4),(9,2),(15,2),(21,5),(26,10),(29,17),(29,22),(27,27),(25,19),(21,14),(16,9),(11,6)],
     [(5,4),(12,3),(18,5),(24,10),(27,16),(28,22)], [(10,5),(16,7),(23,14),(26,19)]),
    ([(8,5),(14,2),(20,3),(28,11),(24,15),(21,12),(15,15),(12,19),(7,16),(4,12)],
     [(9,5),(5,12),(8,15),(12,18)], [(13,4),(10,10),(14,14),(20,10),(24,13)]),
    ([(14,11),(22,3),(29,2),(28,9),(20,17),(16,17),(14,15)],
     [(15,11),(23,3),(29,2),(28,8)], [(18,15),(26,7)]),
]
for basic,palette in enumerate([rock,rough]):
    ink,shadow,mid,light,edge = palette
    for i,name in enumerate(['pick_head','axe_head','spade_head','sword_blade','knife_blade']):
        part = blank()
        d = ImageDraw.Draw(part)
        if i < 3:
            shape,rim,crease = shapes[i]
            d.polygon(shape,mid)
            d.line(shape+[shape[0]],shadow,2)
            d.line(rim,light,3)
            d.line(rim[:3],edge)
            d.line(crease,shadow,2)
            if basic:
                for x,y in [(15,4),(11,8),(23,9),(22,6),(26,17),(17,11),(8,5)]:
                    if part.getpixel((x,y))[3]:
                        d.rectangle((x,y,x+1,y+1),light)
                        d.point((x+1,y+2),shadow)
        else:
            tip = (29 if i==3 else 23) - 2*basic
            d.polygon([(8,18),(tip-5,31-tip),(tip,31-tip),(tip,36-tip),(13,23)],mid)
            d.line([(8,18),(tip-5,31-tip),(tip,31-tip)],edge,2)
            d.line([(10,20),(tip-2,33-tip)],light,2)
            d.line([(13,23),(tip,36-tip)],shadow,2)
            if basic:
                for x in range(14,tip-3,4):
                    d.line([(x,29-x),(x+2,31-x)],shadow)
        part = outline(part,ink)
        if not basic:
            cut = part.crop(part.getbbox())
            icon = blank()
            icon.paste(cut,((32-cut.width)//2,(32-cut.height)//2))
            icon.save(items/(name+'.png'))
        im = haft(20 if i<3 else 10)
        im.alpha_composite(part)
        d = ImageDraw.Draw(im)
        x,y = [(19,10),(19,10),(16,14),(10,20),(10,20)][i]
        n = 3 if i<3 else 6
        for k,c in enumerate([0,2,3,1,0]):
            d.line([(x-n,y-n+k-2),(x+n,y+n+k-2)],wood[c])
        for k in (-2,0,2):
            d.line([(x+k-1,y+k+1),(x+k+1,y+k-1)],'#edc781' if k!=2 else '#bd8847')
        im.save(items/(('basic' if basic else 'stone')+str(i)+'.png'))

stick = blank()
d = ImageDraw.Draw(stick)
for i in range(5):
    d.line([(1+i,27),(27+i,1)],wood[[1,4,3,2,1][i]])
d.line([(17,13),(17,7),(19,5)],wood[2],2)
d.line([(2,28),(4,30)],wood[3],2)
d.line([(23,9),(30,9)],wood[2],2)
outline(stick,wood[0]).save(blocks/'stick.png')
pebble = blank()
d = ImageDraw.Draw(pebble)
d.polygon([(2,15),(8,8),(19,5),(27,10),(29,19),(21,25),(8,24),(2,20)], rock[1])
d.polygon([(2,15),(8,8),(19,5),(27,10),(24,17),(13,21),(4,19)],rock[2])
d.polygon([(3,14),(9,8),(19,5),(25,10),(17,14),(9,15)],rock[3])
d.line([(5,13),(10,9),(17,7)],rock[4],2)
d.line([(18,18),(22,16)],rock[3],2)
outline(pebble,rock[0]).save(blocks/'pebble.png')
