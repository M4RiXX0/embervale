"""64 px tint masks for character faces, textiles, leather and armour."""
from random import Random

from PIL import Image, ImageDraw

from generate import output_dir

out = output_dir("textures/characters")


def surface(name, material, slot):
    rng = Random(name)
    im = Image.new("L", (64, 64))
    d = ImageDraw.Draw(im)
    for y in range(64):
        for x in range(64):
            edge = min(x, 63-x, y, 63-y)
            if material == "skin":
                # Broad highlights and subtle mottling, neutral for every palette.
                v = 249 - y//12 + ((x//5 + 3*(y//5)) % 5)
            elif material == "hair":
                v = 228 + (x//4*17 % 26) - y//4
            elif material == "wood":
                grain = (x + (y//8 + x//16) % 3) % 16
                v = 158 if grain == 0 else 255 if grain == 1 else 216 + grain*2
            elif material == "leather":
                v = 229 + ((x//3 + y//5) * 7) % 17 - rng.randrange(22)
            elif material == "iron":
                v = 212 + (x+y//2) % 28 + (18 if (x+y//2)%28 < 5 else 0)
            else:
                v = 231 + (x//2+y//2)%2*7 - (12 if x%13 < 2 else 0)
            v -= max(0, 3-edge) * (3 if material == "skin" else 10)
            d.point((x, y), max(0, min(255, v + rng.randrange(-4, 5))))
    if material == "hair":
        for x in range(1, 63, 5):
            y = rng.randrange(3, 25)
            d.line((x, y, x, y+21), 186)
            d.line((x+1, y+3, x+1, y+16), 255)
    if slot is not None:
        # Welt, topstitching and rivets. Keep the centre clear for 3D buckles.
        for x in (4, 59):
            d.line((x, 0, x, 63), 147, 2)
            for y in range(4, 62, 6):
                d.line((x, y, x, y+2), 246)
        for y in ([9, 47, 55] if slot == 0 else [5, 54, 60]):
            d.line((0, y, 63, y), 139, 2)
            d.line((0, y-1, 63, y-1), 255)
        if material == "leather":
            for x in (11, 51):
                d.line((x, 0, x, 63), 163)
                for y in range(2, 63, 5):
                    d.line((x-2, y, x+2, y+2), 255)
            for x in range(1,63,4):
                d.line((x,8,x+1,rng.randint(10,14)), 249)
            if slot == 1:
                for y in range(18,49,7):
                    d.line((27,y,36,y+5), 138, 3)
                    d.line((27,y+5,36,y), 255, 2)
        elif material in ("wood", "iron"):
            for x in (9, 54):
                for y in (11, 48):
                    d.rectangle((x-2, y-2, x+2, y+2), 123)
                    d.rectangle((x-1, y-1, x+1, y+1), 255)
            if slot in (1, 2):
                for y in (14, 28):
                    d.line([(0,y), (31,y+10), (63,y)], 135, 3)
                    d.line([(0,y-2), (31,y+8), (63,y-2)], 255)
        elif slot == 1:
            for x in (12, 51):
                for y in range(12, 50, 9):
                    d.polygon([(x,y-3),(x+3,y),(x,y+3),(x-3,y)], 165)
                    d.point((x,y), 255)
        elif slot == 3:
            for y in range(13, 45, 10):
                d.line((17,y,46,y+7), 145, 3)
                d.line((17,y+7,46,y), 244, 2)
    im.convert("RGB").save(out / (name + ".png"))


surface("skin", "skin", None)
surface("linen", "cloth", None)
surface("hair", "hair", None)
surface("sleeve", "cloth", 0)
for layer in ("cloth", "wood", "iron", "leather"):
    for slot, section in enumerate(("head", "chest", "legs", "feet")):
        surface(f"{layer}_{section}", layer, slot)
