"""Embervale: tileable woodland palette. Run after art.py; Pillow only."""
from generate import output_dir
from random import Random
from PIL import Image, ImageDraw, ImageChops

root = output_dir("textures/blocks")
rng = Random(1347)
r = rng.randrange


def colors(hexes):
    return ['#' + c for c in hexes.split()]


def start(c=None):
    global tile, pen
    tile = Image.new('RGBA', (32, 32), c)
    pen = ImageDraw.Draw(tile)


def save(name):
    tile.save(root / (name + '.png'))


def dab(x, y, w, h, c):
    for i in range(w):
        for j in range(h):
            pen.point(((x+i) % 32, (y+j) % 32), c)


def fleck(n, w, h, palette):
    for _ in range(n):
        dab(r(32), r(32), r(1, w+1), r(1, h+1), rng.choice(palette))


soil = colors('543939 694739 79533f 855d44 946b4c a77e59 bc9569')
grass = colors('476f41 558841 629744 6aa047 76aa49 89bb52 a3c95e bbd874')
stone = colors('515466 646879 747987 808592 8d929c 999da6 adb1b7')
wood = colors('412831 513230 633e32 754d37 885e40 a1744a bd905f d9b47a')
leaf = colors('163f3a 1c583a 266d39 36833a 4f9a3e 6cb446 91cb4a b5dc62')
start(soil[3])
fleck(77, 6, 4, soil[2:5])
for _ in range(25):
    x, y = r(32), r(32)
    w = r(2, 5)
    dab(x, y+1, w, 2, soil[r(1, 3)])
    dab(x, y, w-1, 2, soil[r(3, 6)])
fleck(64, 2, 1, soil[1:6])
save('dirt')
save('grass_block_side')
start(grass[3])
fleck(80, 5, 3, grass[2:5])
for _ in range(42):
    x, y, c = r(32), r(32), r(2, 6)
    dab(x, y, 3, 1, grass[c-1])
    dab(x+1, y-1, 2, 1, grass[c])
    dab(x+3, y-2, 1, 2, grass[c+1])
save('grass_block_top')
cap = tile
start()
for x in range(32):
    h = [8, 6, 7, 10, 8, 6, 9, 7][x//4] + r(2)
    for y in range(h):
        pen.point((x, y), cap.getpixel((x, y)))
    pen.point((x, h), grass[1])
    pen.point((x, h+1), soil[1])
save('grass_block_side_overlay')
start(stone[3])
fleck(85, 8, 4, stone[2:5])
for x, y in [(1, 6), (19, 13), (7, 23), (26, 29)]:
    for i in range(10):
        a = y-(i > 3)-(i > 5)
        dab(x+i, a, 1, 1, stone[1 if i < 7 else 2])
        dab(x+i, a+1, 1, 1, stone[5])
fleck(45, 2, 1, stone[1:6])
save('stone')
start(wood[2])
for i in range(8):
    for y in range(32):
        x = i*4+int((y+5*i) % 16 < 8)
        dab(x, y, 1, 1, wood[1])
        dab(x+1, y, 2, 1, wood[3+i % 2])
fleck(51, 2, 7, wood[1:5])
fleck(25, 1, 4, wood[3:6])
save('oak_log')
start(wood[2])
for y in range(32):
    for x in range(32):
        a, b = abs(x-15.5), abs(y-15.5)
        d = max(a, b) + min(a, b)*0.22
        if d < 15:
            pen.point((x, y), wood[[4, 6, 6, 5][int(d) % 4]])
pen.line([(8, 1), (8, 6), (12, 10)], wood[2])
save('oak_log_top')


def leaflet(x, y, sign, c, wrap=False):
    for j, (left, w) in enumerate([(0, 3), (0, 5), (1, 4), (2, 4), (4, 2)]):
        for i in range(left, left+w):
            a, b = x+i*sign, y+j
            if wrap or (0 <= a < 32 and 0 <= b < 32):
                dab(a, b, 1, 1, leaf[c+int(j == 0 or i == j+1)-int(j >= 3)])


start()
for _ in range(64):
    leaflet(r(32), r(32), rng.choice([-1, 1]), r(1, 4), True)
for y in range(0, 32, 8):
    for x in range(0, 32, 8):
        a, b = x+r(5), y+r(6)
        leaflet(a, b, -1, r(2, 5), True)
        leaflet(a+1, b+1, 1, r(3, 6), True)
save('oak_leaves')
start()
for x, h in [(3, 10), (12, 3), (20, 7), (28, 12)]:
    pen.line((x, 31, x+1, h), leaf[1], 2)
    for y in range(28, h-1, -5):
        leaflet(x, y, -1, r(2, 5))
        leaflet(x+1, y-2, 1, r(3, 6))
save('oak_sprigs')

# Seamless cloud density, generated offline rather than sampling several octaves per pixel.

clouds = Image.new('L', (256, 256))
for size, weight in [(8, 118), (16, 70), (32, 38), (64, 18), (128, 10)]:
    pattern = Image.frombytes('L', (size, size), bytes(r(weight) for _ in range(size**2)))
    grid = Image.new('L', (3*size, 3*size))
    for i in range(3):
        for j in range(3):
            grid.paste(pattern, (i*size, j*size))
    layer = grid.resize((768, 768), Image.Resampling.BICUBIC).crop((256, 256, 512, 512))
    clouds = ImageChops.add(clouds, layer)
clouds.convert('RGB').save(output_dir("textures/environment") / 'clouds.png')

# Distinct 64 px silhouettes for the three sapling species.
shoots = output_dir("textures/field")
for name, bark, greens in [
    ('oak', '#75442a', ['#19452c', '#348435', '#7fbb36', '#c4e050']),
    ('birch', '#d2c49c', ['#38542b', '#69912c', '#b6d048', '#f7e679']),
    ('spruce', '#473338', ['#123931', '#255e44', '#44935d', '#72c472']),
]:
    sapling = Image.new("RGBA", (64, 64))
    brush = ImageDraw.Draw(sapling)
    brush.line((32,63,32,12),'#36232a',6)
    brush.line((31,63,31,12),bark,3)
    if name == 'spruce':
        for y in [42,31,20,10]:
            w = y//2+5
            brush.polygon([(32,y-9),(32+w,y+8),(32,y+4),(32-w,y+8)],greens[0])
            for side in (-1,1):
                for i in range(w):
                    h = y-8 + i*13//w
                    brush.line((32+side*i,h,32+side*i,h+8-i%4), greens[1+(i//3)%2])
                    brush.point((32+side*i,h),greens[3])
    else:
        for x, y in [(10,36),(51,31),(20,21),(43,16),(32,9)]:
            if name == 'birch':
                x = (x+32)//2
                brush.line((29,y+14,32,y+14),'#4a3830',2)
            brush.line((32,y+17,x,y),'#412732',4)
            brush.line((31,y+16,x,y),bark,2)
            for dx,dy in [(0,2),(-5,0),(6,2),(1,-4)]:
                u,v=x+dx,y+dy
                brush.rectangle((u-5,v-4,u+4,v+5),greens[0])
                brush.rectangle((u-5,v-4,u+2,v+2),greens[1])
                brush.rectangle((u-4,v-4,u+1,v),greens[2])
                brush.line((u-3,v-4,u,v-4),greens[3])
    sapling.save(shoots / (name + '_sapling.png'))
