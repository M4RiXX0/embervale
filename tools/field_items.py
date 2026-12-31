"""64-pixel stonework, handles and gathering sprites."""
from random import Random
from sprites import field_sprite, item_sprite
from generate import output_dir
from PIL import Image, ImageDraw, ImageFilter

items = output_dir("textures/items")
blocks = output_dir("textures/blocks")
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
            item_sprite(icon).save(items/(name+'.png'))
        im = haft(20 if i<3 else 10)
        im.alpha_composite(part)
        d = ImageDraw.Draw(im)
        x,y = [(19,10),(19,10),(16,14),(10,20),(10,20)][i]
        n = 3 if i<3 else 6
        for k,c in enumerate([0,2,3,1,0]):
            d.line([(x-n,y-n+k-2),(x+n,y+n+k-2)],wood[c])
        for k in (-2,0,2):
            d.line([(x+k-1,y+k+1),(x+k+1,y+k-1)],'#edc781' if k!=2 else '#bd8847')
        item_sprite(im).save(items/(('basic' if basic else 'stone')+str(i)+'.png'))

stick = blank()
d = ImageDraw.Draw(stick)
for i in range(5):
    d.line([(1+i,27),(27+i,1)],wood[[1,4,3,2,1][i]])
d.line([(17,13),(17,7),(19,5)],wood[2],2)
d.line([(2,28),(4,30)],wood[3],2)
d.line([(23,9),(30,9)],wood[2],2)
outline(stick,wood[0]).save(blocks/'stick.png')
field_sprite(outline(stick,wood[0]), 'stick')
pebble = blank()
d = ImageDraw.Draw(pebble)
d.polygon([(2,15),(8,8),(19,5),(27,10),(29,19),(21,25),(8,24),(2,20)], rock[1])
d.polygon([(2,15),(8,8),(19,5),(27,10),(24,17),(13,21),(4,19)],rock[2])
d.polygon([(3,14),(9,8),(19,5),(25,10),(17,14),(9,15)],rock[3])
d.line([(5,13),(10,9),(17,7)],rock[4],2)
d.line([(18,18),(22,16)],rock[3],2)
outline(pebble,rock[0]).save(blocks/'pebble.png')
field_sprite(outline(pebble,rock[0]), 'pebble')

# Knapped flint with a dark core, cool fracture planes and a chalky edge.
flint = blank()
d = ImageDraw.Draw(flint)
d.polygon([(3,20),(6,13),(15,8),(26,3),(29,4),(25,16),(19,25),(11,28),(4,25)], '#232639')
d.polygon([(4,20),(7,13),(17,8),(28,4),(19,14),(12,17)], '#667d94')
d.polygon([(5,20),(13,15),(21,12),(15,23),(10,25)], '#3d526e')
d.polygon([(13,15),(26,5),(21,14),(16,19)], '#94aeBD')
d.polygon([(27,6),(24,16),(18,24),(12,26),(18,20)], '#4b607d')
d.line([(4,20),(7,14),(13,10),(25,5)], '#e4e6d3', 2)
d.line([(7,17),(14,12),(18,11)], '#bfdbdd')
d.line([(11,24),(16,21),(20,15)], '#7f9db6')
d.line([(23,17),(20,21),(19,21)], '#abc8d0')
d.line([(5,23),(9,26),(12,26)], '#a08f78')
item_sprite(outline(flint, '#151c2d')).save(items/'flint.png')

# A forked bough with a fresh cut, exposed wood and patches of moss.
branch = blank()
d = ImageDraw.Draw(branch)
for path, width in [([(12,19),(10,11),(12,4)],4), ([(18,13),(24,14),(29,12)],3),
                    ([(4,27),(10,20),(16,16),(20,8),(26,4)],6)]:
    for dy, ink, thickness in [(0,wood[1],width),(-1,wood[2],width-1),(-2,wood[3],1)]:
        d.line([(x,y+dy) for x,y in path],ink,thickness,joint='curve')
d.line([(8,20),(11,17),(14,16)], '#87934c', 2)
d.line([(19,7),(22,5)], '#afba66', 2)
d.line([(15,15),(17,12)], wood[4])
d.ellipse((2,24,8,30), fill=wood[4], outline=wood[1])
d.line([(4,26),(6,28)], '#fff0aa', 2)
d.line([(24,3),(27,6)], wood[4], 2)
item_sprite(outline(branch,wood[0])).save(items/'branch.png')

# Small loose stones have their own fine mineral grain, separate from terrain.
chips = Random(621)
mineral = Image.new('RGB', (64,64), '#888994')
grain = ImageDraw.Draw(mineral)
for i in range(510):
    x,y = chips.randrange(64),chips.randrange(64)
    c = chips.choice(['#666676','#747682','#b6b5b7','#9899a8','#808091'])
    grain.line((x,y,x+chips.randrange(1,5),y),c,chips.randrange(1,4))
    if i % 4 == 0:
        grain.point((x, y-1), '#c5c6c7')
mineral.save(output_dir('textures/field') / 'rock_chip.png')
