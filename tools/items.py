"""Draw original small item sprites on a 24 px grid, without antialiasing."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parents[1] / 'assets'
OUT = ROOT / 'items'
OUT.mkdir(exist_ok=True)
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


def save(name, root=OUT):
    mask = im.getchannel('A').filter(ImageFilter.MaxFilter(3))
    tile = Image.new('RGBA', im.size, ink)
    tile.putalpha(mask)
    tile.alpha_composite(im)
    tile.resize((32, 32) if root == ROOT else (96, 96), Image.Resampling.NEAREST).save(root / (name+'.png'))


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
    save(part, ROOT)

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
rect(8,12,6,8,wood[0]);rect(9,12,4,8,wood[2]);rect(10,12,2,8,wood[3]);line([(8,17),(13,14)],wood[1]);save('rope',ROOT)

for layer, palette in enumerate([cloth,wood,stone]):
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
        save('wear'+str(layer*4+slot))
