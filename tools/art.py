"""Rebuild the original Embervale pixel tiles with Python and Pillow."""
from sprites import field_sprite, item_sprite
from generate import output_dir
from random import Random
from math import hypot
from PIL import Image, ImageDraw

blocks = output_dir("textures/blocks")
items = output_dir("textures/items")
cracks = output_dir("textures/effects/cracks")
rng = Random(2137)
rand = rng.randrange
pick = rng.choice


def start(color=None):
    global tile, pen
    tile = Image.new('RGBA', (32, 32), color)
    pen = ImageDraw.Draw(tile)


def save(name, root=blocks):
    (item_sprite(tile) if root == items else tile).save(root / (name + '.png'))


def palette(colors):
    return ['#' + c for c in colors.split()]


earth = palette('573539 724239 89513c 965e45 aa7351 c88e60')
moss = palette('455e36 547639 65893e 749844 8bab4a b8c95d')
rock = palette('394255 505a6d 667389 7c8a9c 94a3b2 b6c5cc')
oak = palette('402730 60372f 814830 9e6138 c08247 e4ac62')
leaf = palette('163f38 21543c 2e6940 408547 689e45 a6c653')


def grain(colors, n, w, h):
    for _ in range(n):
        x, y = rand(32), rand(32)
        c = pick(colors)
        for dx in range(rand(1, w + 1)):
            for dy in range(rand(1, h + 1)):
                pen.point(((x+dx) % 32, (y+dy) % 32), c)


start(earth[2])
grain(earth[1:5], 150, 5, 3)
grain(earth, 70, 2, 1)
save('dirt')
save('grass_block_side')
start(moss[3])
grain(moss[1:5], 130, 4, 3)
for _ in range(52):
    x, y = rand(30), rand(2, 32)
    pen.line([(x, y-1), (x+1, y), (x+2, y-2)], pick(moss[2:]))
save('grass_block_top')
grass = tile
start()
for x in range(32):
    length = 5 + rand(4) + (x // 4) % 3
    pen.line((x, 0, x, length+1), earth[1])
    pen.line((x, 0, x, length), moss[0])
    for y in range(length):
        pen.point((x, y), grass.getpixel((x, y)))
save('grass_block_side_overlay')
start(rock[2])
grain(rock[1:4], 85, 8, 3)
for x, y in [(0, 7), (15, 5), (8, 18), (22, 24), (-2, 29)]:
    for dy, col in [(1, rock[4]), (0, rock[0])]:
        pen.line([(x+a, y+b+dy) for a,b in [(0,0),(5,0),(8,-3),(12,-3)]], col)
grain(rock[1:5], 51, 3, 1)
save('stone')
start(oak[2])
grain(oak[:4], 95, 3, 12)
grain(oak[1:5], 60, 1, 6)
for x,y in [(5,7),(23,19)]:
    pen.ellipse((x,y,x+4,y+9), oak[1], oak[3])
    pen.line((x+2,y+2,x+2,y+6), oak[0])
save('oak_log')
start(oak[1])
for x in range(32):
    for y in range(32):
        a, b = abs(x-15), abs(y-16)
        r = max(a,b) + min(a,b)*0.23
        if r < 15:
            pen.point((x,y), oak[[2,4,5,4][int(r)%4]])
pen.line([(8,1),(8,6),(12,10)],oak[1])
save('oak_log_top')
start(leaf[0])
for _ in range(97):
    x,y = rand(32),rand(32)
    c = rand(1,5)
    for i, width in enumerate([2,4,4,2]):
        for j in range(width):
            pen.point(((x+j-i//2)%32,(y+i)%32),leaf[c+1 if i==0 else c if i<3 else c-1])
grain([(0,0,0,0)], 39, 2, 3)
save('oak_leaves')
for name, colors, width in [('bricks',palette('493342 813d3b a44839 b95c46 d07552 f39767'),16),('planks',oak,32)]:
    start(colors[0])
    for y in range(0,32,8):
        for x in range(-width+y//8*width//2%width,32,width):
            pen.rectangle((x+1,y,x+width-1,y+6),pick(colors[2:4]))
            pen.line((x+1,y,x+width-2,y),colors[4])
            pen.line((x+2,y+6,x+width-1,y+6),colors[1])
            for _ in range(width//2):
                a,b = x+rand(2,width-4),y+rand(1,6)
                pen.line((a,b,a+rand(1,4),b),pick(colors[2:5]))
    save(name)
pen.rectangle((0,0,31,31),outline=rock[0],width=2)
for x in [3,25]:
    pen.rectangle((x,1,x+3,30),rock[1],rock[0])
    for y in [4,24]:
        pen.rectangle((x+1,y,x+2,y+1),oak[5])
pen.rectangle((0,10,31,12),rock[0])
pen.rounded_rectangle((11,8,20,19),2,'#d78938',oak[0])
pen.rectangle((13,9,18,11),'#ffdf75')
pen.rectangle((15,13,16,16),oak[0])
save('chest')
start()
for w,c in zip([6,4,2],[oak[0],oak[3],oak[5]]):
    pen.line([(3,20),(16,15),(28,13)],c,w)
    pen.line([(16,15),(20,9)],c,max(1,w-1))
save('stick')
start()
pen.rounded_rectangle((2,6,29,25),3,rock[1],rock[0])
pen.rounded_rectangle((2,5,29,19),3,rock[3],rock[0])
pen.line((5,7,26,7),rock[5],2)
for x,y in [(7,13),(13,9),(22,15),(16,14)]:
    pen.rectangle((x,y,x+2,y+1),rock[2])
save('pebble')
start()
for x in [3,27,9,22,15,1,29,12,21,6,25,17]:
    y = rand(1,16)
    a = 9+x//2
    pen.polygon([(a-4,30),(a-3,y+7),(x,y),(a+2,y+7),(a+3,30)],leaf[1],leaf[0])
    pen.line([(x,y),(a,y+7),(a,26)],pick(moss[4:]),2)
    pen.line([(a,21),(x,16)],moss[3],2)
save('tuft')
field_sprite(tile, 'tuft')
start()
for i in [0,5,10]:
    pen.ellipse((3+i,3,18+i,28),outline=oak[0],width=6)
    pen.ellipse((4+i,4,17+i,27),outline=oak[5],width=4)
    for y in range(9,24,4):
        pen.line((4+i,y,7+i,y-2),oak[3])
pen.rectangle((2,13,29,18),oak[4],oak[1])
pen.line((4,14,27,14),'#ffe595')
save('rope', items)
heads = [[(1,19),(5,11),(13,8),(20,8),(27,11),(31,19),(22,15),(10,15)],
         [(5,5),(21,10),(28,9),(28,17),(20,16),(5,24),(2,16)],
         [(6,6),(26,6),(25,19),(16,28),(7,19)],
         [(11,27),(11,10),(16,1),(21,10),(21,27)],
         [(10,24),(11,14),(21,4),(22,24)]]
for i,name in enumerate(['pick_head','axe_head','spade_head','sword_blade','knife_blade']):
    start()
    pen.polygon(heads[i],rock[2],rock[0])
    for x in range(1,31):
        for y in range(1,31):
            if tile.getpixel((x,y))[3] and all(tile.getpixel(p)[3] for p in [(x-1,y),(x+1,y),(x,y-1),(x,y+1)]):
                pen.point((x,y), rock[5 if not tile.getpixel((x-2,y))[3] else 4 if x+y//3<20 else pick([1,2,2,3])])
    save(name, items)

start()
for stage in range(6):
    for branch in range(2):
        x,y = 16,16
        dx,dy = [(3,1),(-2,-3),(1,-3),(-3,1),(2,3),(-1,3)][(stage+3*branch)%6]
        for step in range(2+stage):
            a,b = x+dx+rand(-2,2), y+dy+rand(-2,2)
            pen.line((x,y+1,a,b+1),'#d0bea1')
            pen.line((x,y,a,b),'#221d30',1+stage//4)
            x,y = a,b
    save('crack'+str(stage), cracks)
