"""Greyscale alpha masks for the character texture pack. Draw at 4x for soft edges."""
from PIL import Image, ImageDraw, ImageChops
from generate import output_dir

out = output_dir("textures/characters")
scale = 4


def blank():
    return Image.new("L", (64*scale, 64*scale))


def shape(im, kind, points, value=255, width=1):
    coords = [round(n*scale) for n in points]
    draw = ImageDraw.Draw(im)
    if kind == "line":
        draw.line(coords, value, round(width*scale), joint="curve")
    else:
        getattr(draw, kind)(coords, fill=value)


def save(alpha, name, shade=None):
    im = Image.new("L", alpha.size, 255) if shade is None else shade
    im = im.convert("RGBA")
    im.putalpha(alpha)
    im.resize((64,64), Image.Resampling.LANCZOS).save(out / (name+".png"))


def mirror(points, side):
    return [32 + side*x if i%2 == 0 else x for i,x in enumerate(points)]


# Eyes share the same centres. Only the lid silhouette and iris opening change.
for i, (height, tilt) in enumerate([(5.9,0.6), (6.8,0), (4.8,1.8), (5.5,-0.35)]):
    whites, iris, ink, light, brow, shade = [blank() for _ in range(6)]
    for s in (-1, 1):
        x = 32+s*13.8
        top = 35-height
        contour = [7,top+3+tilt, 10,top+0.9+tilt, 14,top, 19,top+0.15-tilt, 22,top+1.6-tilt]
        opening = contour + [21.5,36+height-2.8, 19,35+height-0.4,
                             15,35+height, 10.5,35+height-0.5, 7.5,35+height-2.7]
        shape(whites,"polygon", mirror(opening,s))
        shape(ink,"line",mirror(contour+[24,top+0.5-tilt],s),255,2.25)
        shape(ink,"line",mirror([17,35+height,20,34+height,21.5,32.4+height],s),135,1)
        shape(iris,"ellipse",[x-5.3,top-1,x+5.3,35+height+0.2])
        shape(shade,"ellipse",[x-6,top-2,x+6,44],99)
        shape(shade,"ellipse",[x-4.4,top+1.7,x+4.4,35+height-0.8],190)
        shape(shade,"ellipse",[x-3.5,35,x+3.5,35+height-1.1],255)
        shape(ink,"ellipse",[x-2.6,top+0.5,x+2.6,35+height*0.45])
        shape(light,"ellipse",[x-3.4,top+1.7,x-0.4,top+4.7])
        shape(light,"ellipse",[x+1.75,36.4,x+3.2,37.85],195)
        lift = [0, -0.5, 1.1, 0][i]
        shape(brow,"polygon",mirror([7,23.5+lift,14,21.8,19,21.8-lift,24,24.3-lift,
                                     18,24.1-lift,14,24.2,8,26+lift],s))
    save(whites,f"eyes_{i}")
    save(ImageChops.multiply(whites,iris),f"iris_{i}",shade)
    save(ink,f"lashes_{i}")
    save(light,f"shine_{i}")
    save(brow,f"brows_{i}")

for i, points in enumerate([[25,50,28,51.8,32,52.4,36,51.8,39,50],
                             [26,51.5,32,51.2,38,51.5],
                             [23,49.5,32,50,41,49.5,38,54,34,55.5,30,55.5,26,54],
                             [25,51.5,30,52,35,51.8,39,49.4]]):
    mouth = blank()
    shape(mouth,"polygon" if i==2 else "line",points,242,1.85)
    save(mouth,f"mouth_{i}")

# The silhouette is also the extrusion profile. Both ears share a single
# design oriented from the root (left) to the tip (right).
for pointed in (False, True):
    alpha, shade = blank(), blank()
    if pointed:
        outline = [0,24,12,23,30,18,47,10,63,0,61,13,56,26,47,39,31,53,18,62,7,63,0,57]
        folds = [7,32,24,28,41,21,55,11,45,29,30,42,18,52,7,55]
        ridge = [5,30,24,26,42,19,55,11]
        inner = [8,48,18,40,33,34,20,46,9,54]
    else:
        outline = [0,7,19,2,46,3,60,11,63,25,57,45,45,60,22,63,0,52]
        folds = [10,16,29,10,45,12,52,20,46,36,31,52,12,48]
        ridge = [9,13,27,8,45,10,54,18]
        inner = [10,30,23,25,40,26,28,40,9,44]
    shape(alpha,"polygon",outline)
    shade.paste(240,(0,0,*shade.size))
    shape(shade,"line",outline+outline[:2],186,3)
    shape(shade,"polygon",folds,165)
    shape(shade,"line",ridge,255,2)
    shape(shade,"polygon",inner,210)
    save(alpha,"ear_elf" if pointed else "ear",shade)

# Continuous hairlines, with the highest points of the crown above the forehead.
for i, tips in enumerate([
    [0,57,9,33,12,44,23,27,27,40,37,29,46,38,50,32,63,54],
    [0,60,7,43,21,35,14,44,33,36,46,25,42,36,52,31,63,55],
    [0,56,11,35,19,32,27,26,32,21,39,28,51,33,63,56],
    [0,39,16,32,24,36,32,51,42,29,51,35,63,39],
    [0,51,10,37,23,27,32,34,47,28,56,36,63,51],
    [0,57,7,46,13,48,19,34,26,43,33,33,39,30,48,43,52,37,63,56],
    [0,40,8,29,14,29,20,26,29,29,38,28,44,24,53,27,63,41],
]):
    alpha, shade = blank(), blank()
    crown = [63,55,63,12,55,6,40,2,21,4,8,7,0,15]
    if i == 1:
        crown = [63,55,63,12,54,5,43,0,29,3,10,12,0,20]
    shape(alpha,"polygon",tips+crown)
    shade.paste(228,(0,0,*shade.size))
    for x,y in zip(tips[::2],tips[1::2]):
        dx = 14 if i==1 else (32-x)*0.28
        shape(shade,"polygon",[x,y,x+dx*0.55,y-16,x+dx+2,5,x+7,y-10,x+6,y],189)
        shape(shade,"line",[x+dx+1,12,x+dx*0.65+1,18,x+1,y-5],244,1.5)
        shape(shade,"line",[x+dx*0.8+1,14,x+dx*0.6+3,17],255,2.5)
    shape(shade,"line",tips,147,2.5)
    save(alpha,f"fringe_{i}",shade)

for name in ["teeth","nose","cheeks","freckles","scar","paint","glasses"]:
    mask = blank()
    if name == "teeth":
        shape(mask,"polygon",[25,50,39,50,37,52,27,52])
    if name == "nose":
        shape(mask,"line",[31,43,32,44,34,43.5],85,1.6)
    if name == "scar":
        shape(mask,"line",[54,20,51,27,53,30,48,47],230,1.8)
    if name == "glasses":
        shape(mask,"line",[28,35,36,35],255,2)
    for s in (-1,1):
        x = 32+s*17
        if name == "cheeks":
            shape(mask,"ellipse",[x+s*2-5,42,x+s*2+5,46],60)
        if name == "freckles":
            for dx,y in [(-4,44),(0,46),(3,43),(6,45)]:
                shape(mask,"ellipse",[x+s*dx,y,x+s*dx+1.45,y+1.45],160)
        if name == "paint":
            for a in (18,23):
                shape(mask,"polygon",mirror([a,45,a+3,44,a+1,53,a-2,54],s))
        if name == "glasses":
            shape(mask,"ellipse",[x-12,25,x+12,47])
            shape(mask,"ellipse",[x-10,27,x+10,45],0)
            shape(mask,"line",mirror([28,32,32,30],s),255,2)
    save(mask,name)

for i in range(7):
    alpha = blank()
    for x in range(-4,70,7):
        drift = [1,7,3,0,-4,5,0][i]
        for y in range(0,64,16):
            mid = x + (drift if y%32==0 else -drift)
            shape(alpha,"line",[x,y,mid,y+8,x,y+16],145,1.5)
            if i==2:
                shape(alpha,"line",[x+6,y,mid,y+8,x+6,y+16],154,2)
    save(alpha,f"locks_{i}")

def briefs_outline(mask, shade, male, side):
    leg = 30 if male else 26
    if side == "side":
        shape(mask, "rectangle", [0, 0, 64, leg])
        shape(shade, "line", [0, leg-1, 64, leg-1], 198, 2)
        return
    # Draw one leg opening. The front curves inward toward the gusset,
    # while the rear hem follows the fuller outline of the seat.
    rear = side == "back"
    inset = (14 if rear else 18) - (2 if male else 0)
    control = 0.25 if rear else 0.61
    left = []
    for step in range(33):
        t = step / 32
        x = inset * (t*t + 2*t*(1-t)*control)
        y = leg + (64-leg) * (t*t + 2*t*(1-t)*(1-control))
        left.append((x, y))
    edge = left + [(64-x, y) for x, y in reversed(left)]
    outline = [v for point in edge for v in point]
    shape(mask, "polygon", [0, 0] + outline + [64, 0])
    shape(shade, "line", outline, 190, 4)
    shape(shade, "line", [v for x, y in edge for v in (x, y-3)], 255, 1)


for name in ("briefs_m","briefs_f","top"):
    for side in ("front","back","side"):
        mask = blank()
        shade = Image.new("L",mask.size,248)
        if name=="top":
            shape(mask,"rectangle",[0,32,64,64])
            if side!="side":
                for x in (11,53):
                    shape(mask,"rectangle",[x-4,0,x+4,36])
                if side=="front":
                    shape(mask,"polygon",[0,27,12,17,32,29,52,17,64,27,64,41,0,41])
            band = 55
        else:
            briefs_outline(mask, shade, name == "briefs_m", side)
            band = 0
        shape(shade,"rectangle",[0,band,64,band+9],180)
        shape(shade,"line",[0,band+3,64,band+3],235,1.4)
        for x in range(1,64,4):
            shape(shade,"line",[x,band+7,x+2,band+7],245,1)
        save(mask,f"{name}_{side}",shade)
