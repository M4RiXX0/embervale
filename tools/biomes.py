"""Generate Embervale's 32 px terrain and botanical sprites."""
from sprites import field_sprite, item_sprite
from generate import output_dir
from random import Random
from math import sin, tau
from PIL import Image, ImageDraw

items = output_dir("textures/items")
rng = Random(829)
blocks = output_dir("textures/blocks")

def canvas():
    global im, draw
    im = Image.new("RGBA", (32, 32))
    draw = ImageDraw.Draw(im)

def save(name, item=False):
    if name in {"poppy", "daisy", "cornflower", "fern", "reed", "bush", "raspberry_bush",
                "blueberry_bush", "mushroom", "heather", "edelweiss", "waterweed"}:
        field_sprite(im, name)
    (item_sprite(im) if item else im).save((items if item else blocks) / (name + ".png"))

for name, colors in [
    ("sand", ["#dfb975","#eecb88","#f9db98","#ffebb1","#c39866"]),
    ("snow", ["#cddff4","#e3eefa","#eef8ff","#ffffff","#b8d5f3"]),
    ("sandstone", ["#c58a56","#dda666","#edbd77","#ffd798","#aa7049"]),
]:
    canvas()
    draw.rectangle((0,0,31,31), colors[1])
    for i in range(225):
        x,y = rng.randrange(32),rng.randrange(32)
        w,h = rng.choice([(2,1),(3,2),(1,1),(1,1)])
        draw.rectangle((x,y,x+w-1,y+h-1),rng.choice(colors[:4]))
    for i in range(28):
        x,y = rng.randrange(32),rng.randrange(32)
        draw.point((x,y),colors[4])
        draw.point((x,y-1),colors[3])
    if name == "sandstone":
        for y in range(0,32,8):
            draw.line((0,y,31,y),colors[4])
            draw.line((0,y+1,31,y+1),colors[3])
            for x in range((y+3)%16,32,16):
                draw.line((x,y,x,y+7),colors[4])
                draw.line((x+1,y+1,x+1,y+6),colors[2])
    save(name)

leaf = ["#173e2c","#276040","#438237","#69a637","#a2d84a"]
def stem(x,y,base):
    draw.line((base,31,x,y),leaf[1],3)
    draw.line((base-1,31,x-1,y),leaf[3])
    for direction in [-1,1]:
        t=(y+31)//2+direction*2
        a=(x+base)//2
        draw.polygon([(a,t+3),(a+direction*7,t-4),(a+direction*6,t+1)],leaf[2])
        draw.line((a,t+2,a+direction*6,t-3),leaf[4])

for name, rim, mid, light in [
    ("poppy","#8a1835","#ed2c38","#ff7347"),
    ("daisy","#afb2d9","#fff6d2","#ffffff"),
    ("cornflower","#313681","#4b6de8","#92bbff")
]:
    canvas()
    for x,y,base in [(9,15,13),(23,11,19),(14,6,16)]:
        stem(x,y,base)
        for dx,dy in [(0,-3),(-3,0),(0,3),(3,0),(-2,-2),(2,2)]:
            a,b=x+dx,y+dy
            draw.rectangle((a-2,b-2,a+2,b+2),rim)
            draw.rectangle((a-2,b-2,a+1,b+1),mid)
            draw.line((a-1,b-2,a+1,b-2),light)
        draw.rectangle((x-2,y-2,x+2,y+2),"#6b2334" if name=="poppy" else "#e19529")
        draw.rectangle((x-1,y-2,x+1,y),"#ffda53")
    save(name)

canvas()
for x,y in [(5,9),(12,4),(22,7),(27,13),(16,11)]:
    draw.line((x,31,x,y),"#948136",2)
    draw.rectangle((x-1,y-4,x+1,y+3),"#6d381d")
    draw.line((x-1,y-4,x-1,y+1),"#db9740")
    for d in (-1,1):
        draw.polygon([(x,31),(x+6*d,y+4),(x+2*d,30)],rng.choice(leaf[1:]))
save("reed")

canvas()
for x,y in [(5,11),(28,12),(17,3),(3,21),(27,22)]:
    for i in range(8):
        a,b=round(16+(x-16)*i/8),round(31+(y-31)*i/8)
        for d in (-1,1):
            draw.line((a,b,a+d*(6-i//2),b-4),leaf[1+i//3],3)
            draw.line((a,b-1,a+d*(6-i//2),b-5),leaf[2+i//3])
    draw.line((16,31,x,y),leaf[4])
save("fern")

canvas()
for x,y,w in [(11,9,10),(23,18,8)]:
    draw.rectangle((x-3,y,x+3,31),"#be885c")
    draw.rectangle((x-2,y,x+1,31),"#ffe7b5")
    draw.ellipse((x-w,y-7,x+w,y+5),"#6d3221")
    draw.ellipse((x-w+1,y-7,x+w-2,y+1),"#b75429")
    draw.line((x-w+4,y-4,x-1,y-5),"#fa9953",2)
save("mushroom")

def berry(x,y,size,palette):
    a,b,c,d=palette
    draw.ellipse((x-size,y-size,x+size,y+size),a)
    draw.ellipse((x-size+1,y-size,x+size-1,y+size-2),b)
    draw.ellipse((x-size+1,y-size+1,x,y),c)
    draw.point((x-1,y-1),d)

canvas()
for x,y in [(15,6),(8,17),(25,12),(19,17)]:
    draw.line((16,31,x,y),"#694326",3)
for i in range(106):
    x,y=rng.randint(3,28),rng.randint(5,26)
    if (x-16)**2+(y-17)**2>175: continue
    n=rng.choice([0,1,1,2])
    draw.rectangle((x-3,y-3,x+3,y+3),leaf[n])
    draw.rectangle((x-3,y-3,x+1,y+1),leaf[n+1])
    draw.line((x-2,y-3,x,y-3),leaf[n+2])
save("bush")
for name,colors in [("raspberry",["#761e3e","#eb1a47","#ff785f","#ffdbad"]),
                    ("blueberry",["#29214c","#4d54d0","#859fff","#e1eaff"])]:
    canvas()
    im.alpha_composite(Image.open(blocks/"bush.png"))
    for x,y in [(6,14),(14,9),(21,15),(10,22),(25,22),(18,24)]:
        berry(x,y,2,colors)
        berry(x+3,y+2,2,colors)
    save(name+"_bush")
    canvas()
    draw.polygon([(16,15),(4,3),(13,4),(17,9),(24,2),(29,2),(24,10)],leaf[2])
    draw.line((13,9,23,4),leaf[4],2)
    for x,y in [(10,16),(22,16),(16,23)]:
        berry(x,y,7,colors)
    save(name,True)

# Periodic mineral beds. Wrap crystals and bedding planes at both tile edges.

for name, palette, grain in [
    ("granite", ["#775958", "#a67469", "#bc8e7c", "#d0a592", "#efd2b4"], 3),
    ("basalt", ["#303042", "#434255", "#504e60", "#5a596d", "#717187"], 4),
    ("limestone", ["#a8987e", "#c5b697", "#d2c4a4", "#e2d5b8", "#f1e7cf"], 5),
    ("slate", ["#394b62", "#495e74", "#566c85", "#667d94", "#859caf"], 6),
]:
    canvas()
    mineral = Random(name)
    for x in range(32):
        drift = round(1.3 * sin(tau * x / 32) + 0.6 * sin(tau * x / 16))
        for y in range(32):
            band = (y + drift) % (8 if name == "limestone" else 4)
            tone = 2
            if name in ("slate", "limestone"):
                tone += (band == 1) - (band == 0)
            elif name == "basalt":
                tone -= (x + round(1.5 * sin(tau * y / 32))) % 16 == 0
            draw.point((x, y), palette[tone])
    for _ in range(238 if name == "granite" else 103):
        x, y = mineral.randrange(32), mineral.randrange(32)
        width = mineral.randint(1, grain)
        height = 1 if name == "slate" else mineral.randint(1, 3)
        tone = mineral.choices(range(5), [1, 4, 3, 4, 1])[0]
        for j in range(height):
            for i in range(width):
                draw.point(((x+i+j//2) % 32, (y+j) % 32), palette[tone])
    save(name)

# A neutral, pixel-sized undercoat multiplied by species markings in the mesh.
coat = Image.new("RGB", (64, 64), "#f6f4f3")
fur = ImageDraw.Draw(coat)
tufts = Random(5821)
for _ in range(145):
    x, y = tufts.randrange(0, 64, 2), tufts.randrange(0, 64, 2)
    shade = tufts.choice(["#fffefe", "#fffefe", "#e7e6ea", "#dedde0", "#f0eff3"])
    fur.rectangle((x, y, x + 3, y + 3), shade)
    fur.rectangle((x + 2, y + 4, x + 5, y + 5), shade)
coat.save(output_dir("textures/mobs") / "fur.png")

# Alpine rosettes with woolly silver petals.
canvas()
for x, y, base in [(8, 15, 13), (23, 13, 18), (15, 7, 16)]:
    stem(x, y, base)
    for dx, dy in [(5, 0), (3, 4), (-3, 4), (-5, 0), (-3, -4), (3, -4)]:
        draw.line((x, y, x + dx, y + dy), "#719295", 4)
        draw.line((x, y, x + dx, y + dy), "#d8f6e5", 2)
        draw.point((x + dx, y + dy), "#ffffff")
    draw.ellipse((x-2, y-2, x+2, y+2), "#f6bc4c", "#935431")
    draw.line((x-1, y-1, x+1, y-1), "#fff5ac")
save("edelweiss")

canvas()
for x, y in [(4, 14), (26, 10), (12, 4), (19, 7), (9, 15), (22, 16)]:
    stem(x, y, 16)
    for i in range(5):
        cx = x + (16 - x) * i // 10 + (i % 2) * 2
        cy = y + i * 2
        draw.rectangle((cx-2, cy, cx+1, cy+3), "#692866")
        draw.rectangle((cx-1, cy, cx+1, cy+1), "#c057af")
        draw.point((cx, cy), "#ffbde6")
save("heather")

canvas()
for x, y in [(5, 11), (11, 4), (17, 15), (21, 7), (27, 16)]:
    for row in range(y, 32):
        cx = x + round(2 * sin((row-y) * 0.29))
        draw.line((cx-1, row, cx+1, row), "#125453")
        draw.point((cx, row), "#56b36c")
        if (row-y) % 4 == 0:
            s = 1 if (row-y) % 8 == 0 else -1
            draw.line((cx, row, cx+s*4, row-3), "#1b8261", 3)
            draw.line((cx, row-1, cx+s*3, row-3), "#a3d56b")
save("waterweed")

# Overlapping silver scales, one texel per 1/64 of a block.
scales = Image.new("RGB", (64, 64), "#f0f3ff")
pattern = ImageDraw.Draw(scales)
for y in range(0, 64, 2):
    for x in range((y % 4), 64, 4):
        pattern.point((x, y), "#ffffff")
        for dx in (1, 2):
            pattern.point(((x+dx) % 64, y+1), "#cfd6e2")
scales.save(output_dir("textures/mobs") / "scales.png")

# A seamless breccia floor. Dark seams divide angular blue-black fragments.
canvas()
fractures = Random(13473)
stones = [(x+fractures.randrange(6), y+fractures.randrange(6), fractures.randrange(4))
          for x in range(0, 32, 8) for y in range(0, 32, 8)]
for y in range(32):
    for x in range(32):
        distances = sorted((((x-u+16) % 32-16)**2 + ((y-v+16) % 32-16)**2, k)
                           for u, v, k in stones)
        dist, k = distances[0]
        gap = distances[1][0] - dist
        value = 35 + k*6 + fractures.randrange(9)
        if gap < 7:
            value = 14
        elif gap < 15:
            value += 21
        draw.point((x,y), (value, value+5, value+15))
save("bedrock")

plumage = Image.new("RGB", (64, 64), "#f6f3eb")
pattern = ImageDraw.Draw(plumage)
for y in range(0, 64, 4):
    for x in range(y % 8, 64, 8):
        pattern.line((x, y, x+3, y+2, x+6, y), "#cfc5c3")
        pattern.line((x+1, y+2, x+3, y+3, x+5, y+2), "#ffffff")
plumage.save(output_dir("textures/mobs") / "plumage.png")
