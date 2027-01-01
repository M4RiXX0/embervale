"""Draw original small item sprites on a 24 px grid, without antialiasing."""
from sprites import item_sprite
from generate import output_dir
from PIL import Image, ImageDraw, ImageFilter

OUT = output_dir("textures/items")
ink = '#191628'
wood = ['#542f30', '#934e31', '#d9823e', '#ffc777']
stone = ['#34415c', '#607799', '#a8bed0', '#e7f7ff']
flint = ['#4a3840', '#836454', '#b69a79', '#f4d293']
cloth = ['#193650', '#136270', '#20a397', '#78e5be']
gold = '#ffcb58'


def start():
    global im, draw
    im = Image.new('RGBA', (24, 24))
    draw = ImageDraw.Draw(im)


def save(name):
    mask = im.getchannel('A').filter(ImageFilter.MaxFilter(3))
    tile = Image.new('RGBA', im.size, ink)
    tile.putalpha(mask)
    tile.alpha_composite(im)
    item_sprite(tile).save(OUT / (name+'.png'))


def line(points, color, size=1):
    draw.line(points, color, size)


def poly(points, color):
    draw.polygon(points, color)


def rect(x, y, w, h, color):
    draw.rectangle((x,y,x+w-1,y+h-1), color)


def handle(end):
    line([(3,20), end], wood[0], 4)
    line([(3,20), end], wood[2], 2)
    line([(2,19), (end[0]-1,end[1]-1)], wood[3])
    for i in [3,5]:
        line([(i-1,21-i),(i+1,23-i)], wood[1])


def head(i, basic):
    dark, mid, light, edge = flint if basic else stone
    if i == 0:
        poly([(3,4),(7,2),(12,2),(16,4),(20,8),(21,12),(21,16),(19,19),(18,13),(15,10),(12,7),(8,5)],dark)
        poly([(3,4),(7,2),(12,2),(16,4),(20,8),(21,12),(20,16),(18,10),(13,6),(9,4)],light)
        line([(5,3),(10,2),(14,3),(20,9)],edge)
        line([(12,5),(18,11),(19,15)],mid,2)
        if basic:
            rect(6,2,2,2,mid); rect(19,12,2,2,dark)
    elif i == 1:
        poly([(7,4),(13,2),(20,9),(16,13),(12,10),(9,12),(4,9)],dark)
        poly([(7,4),(13,2),(17,6),(10,12),(4,9)],mid)
        poly([(7,4),(12,3),(8,8),(10,12),(4,9)],light)
        line([(7,4),(5,7),(5,9),(9,12)],edge,2)
        rect(16,7,2,2,edge)
    elif i == 2:
        poly([(10,8),(15,3),(21,2),(20,9),(15,14),(11,13),(9,10)],dark)
        poly([(10,8),(15,3),(21,2),(19,8),(15,12)],light)
        line([(10,8),(15,3),(21,2),(20,7)],edge)
        line([(13,10),(17,6)],mid,2)
    else:
        tip = 21 if i == 3 else 17
        poly([(7,13),(tip-4,24-tip),(tip,23-tip),(tip-1,27-tip),(10,16)],mid)
        line([(7,13),(tip-4,24-tip),(tip,23-tip)],edge,2)
        line([(9,14),(tip-1,24-tip)],light,2)
        line([(10,16),(tip-1,27-tip)],dark)
        line([(4,11),(12,19)],wood[0],3)
        line([(4,10),(12,18)],gold if not basic else wood[2],2)
        rect(7,13,3,3,ink); rect(8,14,2,2,cloth[3] if not basic else flint[2])
    if i < 3:
        line([(12,6),(16,10)],wood[0],3)
        line([(12,5),(17,10)],gold if not basic else wood[2],2)
        if basic:
            line([(11,7),(15,11)],flint[3]); line([(15,5),(12,8)],wood[1])


for i, part in enumerate(['pick_head','axe_head','spade_head','sword_blade','knife_blade']):
    for basic in [False, True]:
        start()
        handle((17,6) if i < 3 else (9,14))
        head(i,basic)
        save(('basic' if basic else 'stone')+str(i))
    start(); head(i, False)
    box = im.getbbox()
    im = im.crop(box)
    side = max(im.size)+4
    pad = Image.new('RGBA',(side,side)); pad.alpha_composite(im,((side-im.width)//2,(side-im.height)//2)); im = pad
    save(part)

start()
for offset in (3,0):
    for k in (0,3):
        box = (3+k,2+k+offset,20-k,16-k+offset)
        draw.ellipse(box,outline=wood[0],width=4)
        draw.ellipse(box,outline='#c37a37',width=3)
        draw.ellipse(box,outline='#ffd67d',width=1)
    for x,y in [(4,6),(7,3),(12,2),(16,3),(19,6),(19,10),(15,13),(8,13),(4,10)]:
        line([(x,y+offset),(x+1,y+offset+2)],wood[1]);rect(x-1,y+offset,1,1,'#ffe79d')
line([(17,14),(20,18),(20,21)],wood[0],4);line([(17,14),(20,18),(20,21)],gold,2)
rect(8,12,6,8,wood[0]);rect(9,12,4,8,wood[2]);rect(10,12,2,8,wood[3]);line([(8,17),(13,14)],wood[1]);save('rope')

leather = ['#422638','#80412d','#b16438','#ebae65']
for layer, palette in enumerate([cloth,wood,stone,leather]):
    d,m,l,h=palette
    for slot in range(4):
        start()
        if slot==0:
            poly([(3,16),(3,9),(7,4),(16,4),(20,8),(20,18),(16,19),(15,13),(8,13),(7,19),(3,18)],d)
            poly([(4,10),(8,4),(15,4),(19,8),(19,16),(17,17),(16,10)],m)
            poly([(4,9),(8,4),(13,4),(10,9)],l)
            line([(5,8),(9,4),(12,4)],h)
            rect(3,10,18,2,gold if layer else cloth[3]);rect(11,10,2,5,l)
            if not layer: rect(3,13,18,7,(0,0,0,0));rect(3,12,18,2,d)
        elif slot==1:
            poly([(2,6),(7,3),(9,3),(11,6),(13,6),(15,3),(17,3),(21,6),(21,12),(17,12),(17,20),(6,20),(6,12),(2,12)],d)
            rect(6,7,11,12,m);rect(7,8,4,9,l);rect(2,6,5,5,l);rect(17,6,5,5,m)
            rect(3,6,4,1,h);rect(17,6,4,1,l);rect(7,16,10,2,wood[0]);rect(11,16,2,2,gold)
            line([(7,4),(11,8),(16,4)],h)
            if layer:
                for y in [10,13]:rect(7,y,10,1,d);rect(7,y+1,6,1,l)
        elif slot==2:
            rect(5,3,14,8,m);rect(5,3,14,3,d);rect(10,3,4,3,gold)
            for x in [5,13]:
                rect(x,8,6,13,d);rect(x,7,5,12,m);rect(x+1,7,2,12,l);rect(x,14,5,1,h)
                if layer:rect(x,12,5,3,l);rect(x,12,4,1,h)
        else:
            for x,y in [(3,6),(13,4)]:
                rect(x+2,y,6,13,d);rect(x,y+9,8,6,d);rect(x+2,y,5,12,m);rect(x,y+9,6,4,l);rect(x+2,y,6,2,l);rect(x+2,y+5,6,2,wood[0]);rect(x+3,y+5,2,2,gold);rect(x+1,y+9,4,1,h)
        if palette == leather:
            # Off-white sheepskin edging and laces identify the hunting set.
            if slot == 0:
                line([(4,9),(10,8),(19,9)],'#fae2ad',3)
                for x in [5,9,13,17]:
                    rect(x,10,2,1,'#c38c61')
            elif slot == 1:
                line([(4,5),(11,9),(19,5)],'#f5dba4',3)
                line([(7,7),(11,11),(17,7)],'#cc9461')
                for y in [11,14]:
                    line([(10,y),(13,y+1)],h)
                    line([(10,y+1),(13,y)],gold)
            elif slot == 2:
                for x in [5,13]:
                    rect(x,7,5,2,'#dab184')
                    rect(x,12,5,3,d)
                    rect(x+1,12,3,2,l)
            else:
                for x,y in [(3,6),(13,4)]:
                    rect(x+1,y-1,8,3,'#f8e0ae')
                    rect(x+2,y+2,6,1,'#ba8268')
        save('wear'+str(layer*4+slot))

# Hunting materials use the same dark outline and pixel grid as the tools.
cream = '#fff2ca'
ivory = '#e7cc9d'
umber = '#9b6849'
start()
draw.ellipse((2, 6, 16, 20), '#892841')
poly([(6, 8), (13, 3), (18, 3), (21, 6), (21, 11), (15, 17), (8, 18)], '#ad3849')
poly([(2, 12), (4, 8), (13, 3), (18, 3), (21, 6), (19, 10), (13, 16),
      (7, 17), (3, 15)], '#ffd0a1')
poly([(4, 12), (5, 9), (12, 5), (14, 8), (12, 13), (8, 15), (5, 14)], '#df4954')
draw.ellipse((14, 4, 19, 9), '#ca394e')
line([(6, 10), (9, 8), (11, 9)], '#ff8b79')
rect(4, 12, 2, 2, '#fa6866')
line([(13, 5), (15, 9), (12, 14)], cream)
save('raw_meat')

start()
outline = [(3, 4), (7, 2), (10, 5), (14, 5), (17, 2), (21, 5), (18, 10),
           (18, 14), (21, 18), (17, 21), (13, 18), (10, 18), (6, 21),
           (2, 17), (6, 13), (6, 9)]
poly(outline, '#7b3b2b')
poly([(x, y-1 if y > 6 else y) for x, y in outline], '#bc602e')
line(outline[:7], '#ffbb64')
line([(6, 18), (9, 15), (13, 15), (16, 16)], '#8b452e', 2)
line([(8, 12), (8, 8), (10, 7), (13, 7)], '#e88e47', 2)
rect(15, 10, 2, 1, wood[1])
save('hide')

start()
line([(6, 17), (17, 6)], umber, 5)
line([(6, 16), (16, 6)], ivory, 4)
line([(6, 15), (15, 6)], cream, 2)
for x, y in [(5, 15), (9, 19), (15, 5), (19, 9)]:
    draw.ellipse((x-3, y-3, x+2, y+2), umber)
    draw.ellipse((x-3, y-3, x+2, y+1), ivory)
    rect(x-2, y-2, 3, 2, cream)
save('bone')

start()
poly([(3, 13), (5, 6), (9, 3), (15, 3), (19, 6), (21, 14), (18, 12),
      (19, 18), (16, 16), (14, 21), (11, 18), (8, 21), (7, 16),
      (3, 18), (5, 12)], '#532d34')
for x, y, shade in [(6, 11, '#b85b39'), (10, 14, '#d1713e'), (15, 13, '#ad5036'),
                    (11, 9, '#e48844'), (16, 8, '#d36b38'), (7, 7, '#ec9148'),
                    (12, 5, '#ffc576')]:
    poly([(x-2, y+5), (x-2, y), (x, y-2), (x+2, y), (x+1, y+3)], shade)
    line([(x-2, y+1), (x, y-1)], '#ffce80')
save('fur')

start()
poly([(2, 14), (6, 11), (10, 13), (15, 12), (19, 7), (21, 2),
      (21, 10), (18, 16), (12, 20), (6, 21)], umber)
poly([(5, 13), (11, 13), (16, 11), (21, 2), (20, 10), (16, 15),
      (10, 18), (7, 18)], ivory)
line([(7, 13), (13, 13), (17, 10), (20, 6)], cream, 2)
line([(3, 14), (6, 15), (8, 20)], '#784135', 3)
save('tusk')

start()
poly([(3, 17), (7, 12), (11, 8), (12, 4), (15, 2), (19, 2),
      (21, 5), (20, 10), (18, 6), (16, 7), (13, 16), (9, 21)], '#392c3a')
line([(4, 17), (11, 10), (14, 4), (18, 3), (20, 6)], '#97715f', 3)
line([(4, 16), (10, 10), (13, 4), (16, 2), (19, 3)], ivory)
for x, y in [(6, 14), (8, 12), (10, 10), (12, 8)]:
    line([(x, y), (x+4, y+3)], '#66433c', 2)
save('horn')

start()
poly([(2, 4), (7, 9), (13, 6), (18, 7), (21, 11), (19, 15), (12, 16),
      (8, 14), (3, 19), (4, 12)], '#276773')
poly([(4, 10), (9, 10), (13, 7), (17, 8), (20, 11), (16, 14),
      (10, 14), (7, 12), (4, 15)], '#5db8c6')
line([(9, 13), (13, 15), (18, 14), (20, 12)], '#c1f3ea', 2)
poly([(10, 8), (9, 4), (15, 6)], '#3e8096')
poly([(9, 13), (12, 18), (14, 15)], '#34778b')
line([(15, 8), (14, 11), (16, 14)], '#39768a')
rect(16, 9, 3, 3, cream)
rect(17, 10, 2, 2, ink)
save('raw_fish')

start()
for x, y in [(7, 6), (15, 7), (11, 13)]:
    poly([(x-4, y), (x, y-4), (x+4, y), (x+3, y+5), (x, y+7), (x-4, y+4)], '#284368')
    poly([(x-3, y), (x, y-3), (x+3, y), (x+2, y+4), (x, y+5), (x-3, y+3)], '#51b6c3')
    line([(x-2, y+2), (x, y+4), (x+2, y+2)], '#b3f4dc', 2)
    rect(x, y, 2, 1, '#f2ffea')
save('scales')

# Different cuts, fat caps and marbling stay readable at hotbar scale.
for name, lean, shade, glint, cut in [
    ('wolf_meat', '#a3324a', '#59253b', '#e77176', [(3,13),(6,6),(14,4),(20,6),(17,11),(18,16),(13,19),(5,18)]),
    ('bear_meat', '#8e2840', '#531c30', '#da6660', [(2,9),(6,4),(12,3),(20,7),(21,15),(16,19),(7,18),(3,16)]),
    ('fox_meat', '#cf4940', '#812236', '#ff9070', [(3,15),(8,9),(16,4),(20,6),(18,13),(10,18),(4,18)]),
    ('boar_meat', '#db5258', '#82203b', '#ff9a87', [(2,11),(6,6),(13,3),(20,5),(21,13),(15,18),(6,18),(3,16)]),
    ('hare_meat', '#ec8475', '#ae444f', '#ffbaa1', [(3,12),(7,8),(14,9),(16,13),(12,18),(5,18),(3,16)]),
    ('chamois_meat', '#bf3b45', '#742337', '#ff8276', [(3,13),(7,5),(13,3),(18,9),(20,15),(16,18),(5,18)]),
    ('venison', '#ab2442', '#631939', '#ec5b60', [(2,14),(6,9),(15,3),(21,5),(20,11),(12,18),(4,18)]),
]:
    start()
    if name == 'hare_meat':
        line([(12,12),(19,5)], ivory, 4)
        for x,y in [(17,4),(20,7)]:
            draw.ellipse((x-2,y-2,x+1,y+1), cream)
    poly([(x,y+2) for x,y in cut], shade)
    poly(cut, lean)
    line(cut[:4], ivory, 2)
    line(cut[:3], cream)
    line([(6,14),(8,11),(12,9)], glint, 2)
    line([(9,17),(13,14),(14,12)], shade)
    if name == 'bear_meat':
        line([(5,13),(9,14),(12,11),(17,10),(19,7)], ivory, 2)
        line([(9,6),(10,9),(12,11)], cream)
        line([(13,16),(17,13),(19,14)],glint)
    elif name == 'wolf_meat':
        line([(15,6),(12,11),(14,15),(13,17)], '#fcbaa7', 2)
        line([(16,9),(14,12),(17,13)], shade)
    elif name == 'boar_meat':
        draw.ellipse((13,6,19,12), cream)
        draw.ellipse((15,8,17,10), '#d08368')
        line([(4,15),(9,14),(12,10),(11,6)], '#ffc69a')
    elif name == 'chamois_meat':
        for x in (8,12,16):
            line([(x-2,9),(x+1,15)], ivory, 2)
            line([(x-2,9),(x,13)], cream)
    elif name == 'venison':
        line([(9,9),(14,10),(17,8)], '#f79b83')
        line([(16,5),(18,6)], cream)
    save(name)

for name, base, shadow, trim in [
    ('wolf_pelt', '#7283a0', '#344157', '#d2e3e1'),
    ('bear_hide', '#854737', '#3d2630', '#c7814f'),
    ('boar_hide', '#784235', '#482834', '#ba7450'),
    ('deer_hide', '#c1743d', '#793431', '#ffcc8a'),
    ('chamois_hide', '#ab8359', '#543b32', '#fce4a0'),
    ('fox_pelt', '#dc6127', '#82312f', '#ffbc57'),
    ('hare_pelt', '#c2a392', '#72575b', '#ffeed5'),
]:
    start()
    poly(outline, shadow)
    poly([(x, y-2 if y > 7 else y) for x,y in outline], base)
    line(outline[:7], trim)
    line([(7,14),(8,10),(8,8),(10,7)], trim, 2)
    if name == 'wolf_pelt':
        for y in [7,10,13]:
            line([(8,y),(12,y+3),(16,y)],shadow,2)
            line([(9,y),(12,y+2),(15,y)],trim)
        line([(11,15),(12,18),(14,19)],shadow,4)
        line([(11,16),(13,18)],trim,2)
    elif name == 'bear_hide':
        draw.ellipse((9,10,16,15), shadow)
        for x,y in [(8,9),(11,7),(14,7),(17,9)]:
            rect(x-1,y-1,2,3,shadow)
            rect(x-1,y-2,1,1,ivory)
    elif name == 'boar_hide':
        for i in range(3):
            line([(10+i*2,14),(13+i*2,9)], shadow)
    elif name == 'deer_hide':
        for x,y in [(11,8),(14,7),(15,10),(12,11),(10,14),(15,14)]:
            rect(x,y,2,1,cream)
    elif name == 'chamois_hide':
        line([(11,6),(12,14),(11,17)],shadow,3)
        line([(15,8),(16,14)],trim)
    elif name == 'fox_pelt':
        line([(13,7),(14,13),(10,18)],shadow,6)
        line([(13,7),(14,13),(10,18)],trim,4)
        line([(11,16),(8,19)],cream,4)
    else:
        draw.ellipse((10,11,16,17),trim)
        line([(11,13),(13,12)],'#ffffff')
    save(name)

start()
for branch in [[(4,20),(11,15),(17,9),(20,3)], [(8,17),(6,12),(7,7)],
               [(12,14),(11,9),(13,3)], [(14,12),(19,12),(21,9)]]:
    line(branch, umber, 4)
    line([(x-1,y-1) for x,y in branch], ivory, 2)
    line(branch[-2:],cream)
line([(2,17),(6,21)],wood[1],3)
line([(3,16),(7,20)],ivory)
save('antler')

for perch in (True, False):
    start()
    back, flank, fin = (('#3b5d43','#afbf55','#f57230') if perch else
                        ('#224877','#76c5e1','#477aaf'))
    top = 6 if perch else 9
    poly([(2,5),(7,10),(13,top),(18,top+1),(21,12),(17,16),(11,16),(7,14),(2,19),(4,12)],back)
    poly([(5,10),(9,11),(14,top+1),(19,top+3),(20,13),(14,16),(9,15),(6,13),(4,15)],flank)
    line([(9,14),(13,16),(17,15),(20,13)],cream,2)
    poly([(8,top+2),(11,top-3),(15,top)],back)
    poly([(11,14),(12,19),(16,15)],fin)
    if perch:
        for x in (9,12,15):
            line([(x,8),(x+1,12)],back,2)
        line([(3,6),(6,10)],fin,2)
    else:
        line([(7,12),(14,10),(17,11)],'#d9ffff')
    rect(17,10,3,3,cream)
    rect(18,11,2,2,ink)
    save('raw_perch' if perch else 'raw_herring')

# Auburn pheasant breast and a banded tail feather with a gold shaft.
start()
poly([(2,14),(6,7),(14,4),(20,9),(21,15),(16,19),(5,18)], '#ad4a51')
poly([(2,13),(7,6),(15,4),(19,8),(20,12),(15,16),(5,16)], '#f79b73')
line([(3,12),(8,7),(14,5),(17,7)], '#ffe0a2', 2)
for x in (8,12,16):
    line([(x-2,14),(x,11),(x+1,11)], '#cc5d5a', 2)
    rect(x,10,2,1,'#ffcb8e')
save('pheasant_meat')

start()
poly([(5,16),(5,10),(10,6),(17,3),(21,2),(19,9),(15,15),(8,17)], '#793c33')
poly([(6,15),(6,11),(11,6),(19,3),(19,7),(14,14)], '#d98036')
for x in (8,12,16):
    line([(x,17-x),(x+1,21-x),(x+4,21-x)], '#442938', 2)
line([(2,21),(11,12),(19,5)],ivory,2)
line([(2,20),(11,11)],cream)
save('feather')
