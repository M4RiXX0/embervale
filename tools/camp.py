"""Camp equipment and meals drawn on the Embervale item and block grids."""
import random
from PIL import Image, ImageDraw, ImageFilter
from generate import output_dir

items = output_dir("textures/items")
blocks = output_dir("textures/blocks")
ink = "#211b30"
ash = "#3e3542"
cream = "#ffe4a3"
light = "#f4ab55"
amber = "#d87532"
umber = "#923e29"
dark = "#552834"


def sprite():
    tile = Image.new("RGBA", (64, 64))
    return tile, ImageDraw.Draw(tile)


def save(tile, name):
    outline = Image.new("RGBA", tile.size, ink)
    outline.putalpha(tile.getchannel("A").filter(ImageFilter.MaxFilter(5)))
    outline.alpha_composite(tile)
    outline.save(items / (name + ".png"))


def waterskin(full):
    tile, d = sprite()
    d.line([(22, 16), (12, 16), (6, 25), (5, 37), (11, 45)], dark, 4)
    d.line([(22, 15), (11, 15), (5, 25), (5, 34)], light, 2)
    d.polygon([(24, 6), (36, 6), (34, 15), (26, 15)], umber)
    d.rectangle((24, 5, 36, 8), cream)
    d.rectangle((24, 9, 28, 12), amber)
    d.rectangle((22, 12, 38, 21), dark)
    d.rectangle((24, 13, 36, 16), light)
    d.rectangle((24, 17, 36, 18), amber)
    d.line([(34, 13), (31, 18)], dark, 2)
    d.line([(28, 13), (25, 18)], dark, 2)
    width = 21 if full else 15
    d.ellipse((32 - width, 22, 32 + width, 58), dark)
    d.polygon([(23, 19), (37, 19), (32 + width, 35), (32 - width, 36)], dark)
    d.ellipse((33 - width, 23, 30 + width, 54), umber)
    d.polygon([(24, 19), (36, 19), (28 + width, 33), (36 - width, 30)], amber)
    d.ellipse((35 - width, 24, 27 + width, 49), amber)
    d.arc((37 - width, 25, 27 + width, 47), 179, 266, light, 3)
    d.arc((36 - width, 25, 28 + width, 48), 195, 234, cream, 1)
    for x, y in [(39, 51), (44, 47), (47, 42), (47, 37), (44, 31)]:
        d.line([(x + width - 21, y), (x + width - 19, y + 1)], light, 2)
    if full:
        d.polygon([(33, 25), (42, 37), (42, 43), (37, 48), (30, 48), (24, 43),
                   (24, 37)], dark)
        d.polygon([(33, 28), (40, 38), (40, 42), (36, 46), (30, 46), (26, 42),
                   (26, 38)], "#14609d")
        d.polygon([(33, 28), (38, 38), (34, 43), (28, 41), (28, 37)], "#39cee2")
        d.line([(30, 38), (33, 33)], "#eefffb", 2)
    else:
        d.line([(23, 36), (33, 44), (38, 44)], umber, 3)
        d.line([(30, 28), (39, 36)], light, 2)
    save(tile, "full_waterskin" if full else "waterskin")


def roast():
    tile, d = sprite()
    d.line([(22, 42), (10, 52)], "#c59262", 9)
    d.line([(21, 41), (10, 51)], cream, 6)
    d.ellipse((5, 44, 14, 53), cream)
    d.ellipse((10, 50, 19, 58), cream)
    d.line([(12, 56), (16, 56), (18, 54)], "#d4a36a", 2)
    d.polygon([(13, 38), (22, 18), (34, 9), (49, 11), (58, 24), (53, 38), (28, 50),
               (20, 49)], dark)
    d.ellipse((19, 9, 57, 43), umber)
    d.polygon([(16, 38), (23, 22), (40, 17), (48, 34), (27, 47), (20, 46)], umber)
    d.ellipse((21, 10, 54, 37), amber)
    d.polygon([(20, 30), (29, 21), (45, 28), (29, 39), (21, 40)], amber)
    d.arc((24, 12, 52, 33), 183, 314, light, 4)
    d.arc((26, 13, 51, 34), 216, 270, cream, 2)
    for x, y in [(22, 30), (29, 23), (38, 19)]:
        d.line([(x, y + 3), (x + 7, y + 8), (x + 10, y + 13)], light, 2)
        d.line([(x, y), (x + 7, y + 5), (x + 11, y + 12)], dark, 3)
    d.line([(38, 15), (47, 8), (55, 7)], "#52813f", 4)
    d.line([(40, 14), (41, 8), (45, 5)], "#9ec34a", 3)
    save(tile, "roast")


def fish():
    tile, d = sprite()
    d.line([(6, 57), (57, 6)], dark, 4)
    d.line([(6, 56), (57, 5)], light, 2)
    d.polygon([(21, 41), (6, 39), (9, 48), (16, 54), (23, 56), (24, 42)], umber)
    d.line([(7, 40), (15, 44), (22, 43)], light, 2)
    d.polygon([(19, 42), (15, 34), (20, 25), (17, 18), (31, 18), (40, 11),
               (55, 12), (53, 26), (39, 39), (23, 47)], dark)
    d.polygon([(18, 40), (18, 34), (25, 23), (40, 13), (53, 13), (49, 26),
               (37, 38), (24, 44)], amber)
    d.polygon([(20, 40), (34, 33), (49, 19), (49, 26), (36, 38), (23, 44)], cream)
    d.line([(19, 34), (26, 23), (40, 14)], light, 3)
    d.line([(34, 17), (40, 25), (48, 28)], umber, 2)
    d.ellipse((40, 15, 47, 22), cream)
    d.ellipse((42, 16, 46, 20), ink)
    for x, y in [(21, 31), (26, 25), (31, 22)]:
        d.line([(x, y), (x + 8, y + 7)], dark, 3)
        d.line([(x, y + 2), (x + 5, y + 7)], light, 1)
    save(tile, "grilled_fish")


def ration():
    tile, d = sprite()
    d.polygon([(7, 22), (20, 12), (42, 9), (56, 20), (56, 41), (44, 52), (19, 54),
               (7, 44)], "#204047")
    d.polygon([(8, 24), (52, 24), (54, 41), (41, 49), (20, 51), (9, 43)], "#49702e")
    d.polygon([(8, 22), (22, 12), (40, 11), (55, 21), (37, 34), (23, 32)], "#86a738")
    d.line([(9, 23), (22, 14), (38, 12)], "#ccdc68", 3)
    d.line([(8, 25), (29, 37), (54, 25)], "#274c32", 3)
    d.line([(11, 23), (29, 34), (53, 23)], "#c1d152", 2)
    for x in [20, 40]:
        d.line([(x + 6, 12), (x, 20), (x, 51)], umber, 6)
        d.line([(x + 5, 12), (x - 1, 21), (x - 1, 50)], cream, 3)
    d.line([(8, 34), (42, 36), (55, 30)], light, 4)
    for x, y in [(28, 17), (34, 20), (28, 23)]:
        d.ellipse((x - 4, y - 4, x + 4, y + 4), dark)
        d.ellipse((x - 3, y - 3, x + 2, y + 2), "#df3945")
        d.point((x - 2, y - 2), "#ffba95")
    save(tile, "trail_meal")


def hearth():
    for top in (True, False):
        rng = random.Random(574)
        tile = Image.new("RGB", (32, 32), ash)
        d = ImageDraw.Draw(tile)
        for y in range(0, 32, 8):
            for x in range(-8 if y % 16 else 0, 32, 16):
                shade = rng.choice(["#69616b", "#645965", "#615865", "#776962"])
                d.rectangle((x, y, x + 14, y + 6), shade)
                d.line([(x + 1, y + 5), (x + 1, y), (x + 13, y)], "#958578")
                d.line([(x + 1, y + 6), (x + 14, y + 6)], "#514755")
                for _ in range(12):
                    d.point((x + rng.randrange(1, 14), y + rng.randrange(1, 6)),
                            rng.choice(["#938478", "#534a53", shade]))
        if top:
            d.rounded_rectangle((4, 4, 27, 27), 4, ink, "#53414a")
            for _ in range(66):
                x, y = rng.randrange(6, 25), rng.randrange(6, 25)
                d.rectangle((x, y, x + 1, y + 1), rng.choice([ash, "#61484a", ink]))
            for y in [10, 19]:
                d.line([(6, y), (24, y + 3)], "#65362e", 4)
                d.line([(6, y - 1), (23, y + 2)], "#a65b38", 1)
                d.line([(9, y), (14, y + 1)], "#3a232b")
            for x in [11, 20]:
                d.line([(x, 5), (x - 1, 25)], "#37242e", 5)
                d.line([(x - 1, 6), (x - 2, 24)], "#915637", 2)
        else:
            d.rectangle((4, 10, 27, 25), ash)
            d.rectangle((6, 12, 25, 24), ink)
            d.line([(4, 26), (27, 26)], "#b38c6a")
            for y in (17, 21):
                for x in range(8, 25, 6):
                    d.ellipse((x, y - 2, x + 4, y + 2), "#6f3a30")
                    d.line([(x, y), (x + 3, y - 2)], "#c57a45", 2)
            for x in [7, 13, 18, 24]:
                d.rectangle((x, 12, x + 1, 24), "#2c2835")
            d.line([(6, 23), (25, 23)], "#473745")
        tile.save(blocks / ("hearth_top.png" if top else "hearth.png"))


if __name__ == "__main__":
    waterskin(False)
    waterskin(True)
    roast()
    fish()
    ration()
    hearth()
