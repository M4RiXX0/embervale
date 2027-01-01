"""Two original 32 px crafting blocks. Grain lines follow the board direction."""
from random import Random

from PIL import Image, ImageDraw

from generate import output_dir

folder = output_dir("textures/blocks")
oak = ["#39232a", "#542f26", "#71412e", "#8e5031", "#ad6536", "#c88543", "#df9a54", "#fac270"]
iron = ["#232338", "#38364b", "#545061", "#69657b", "#8084a0", "#9aa1ba", "#bac6d9", "#e4ece8"]


def boards(pen, colors, rng):
    for y in range(32):
        tone = 1 if y % 8 == 7 else 6 if y % 8 == 0 else 4
        for x in range(0, 32, 2):
            c = colors[tone + rng.choice((-1, 0, 0, 0, 0, 1))]
            pen.line((x, y, x + 1, y), c)


def bolt(d, x, y):
    d.rectangle((x, y, x + 1, y + 1), iron[1])
    d.point((x, y), iron[7])
    d.point((x + 1, y), iron[4])


def surface(armory):
    base = Image.new("RGB", (32, 32))
    d = ImageDraw.Draw(base)
    boards(d, oak, Random(194))
    colors = iron if armory else oak
    for i, c in enumerate([0, 5, 3, 1]):
        d.rectangle((i, i, 31-i, 31-i), outline=colors[c])
    for x in [1, 29]:
        for y in [1, 29]:
            bolt(d, x, y)
    if armory:
        # Split anvil horn, polished face and a square hardy hole.
        d.polygon([(3, 15), (10, 10), (27, 10), (27, 22), (11, 22)], iron[0])
        d.polygon([(3, 14), (10, 9), (26, 9), (26, 19), (11, 19)], iron[4])
        d.rectangle((11, 9, 26, 19), iron[5], iron[2])
        d.line((11, 9, 26, 9), iron[7])
        d.line((4, 14, 10, 10), iron[6])
        d.rectangle((21, 12, 23, 14), iron[1])
        d.line((21, 15, 23, 15), iron[7])
        d.line((10, 25, 21, 25), oak[0], 3)
        d.line((10, 24, 21, 24), oak[7])
        d.rectangle((6, 21, 10, 26), iron[2], iron[0])
        d.line((7, 22, 9, 22), iron[6])
    else:
        d.rectangle((6, 6, 20, 18), "#512e24")
        d.rectangle((5, 5, 19, 17), "#27667a", "#94bab5")
        d.line([(7, 15), (7, 8), (16, 8), (16, 14), (11, 14)], "#8fdabc")
        d.line((9, 10, 17, 15), "#ffe49d")
        for x in (21, 25):
            d.line((x, 6, x, 14), iron[0], 3)
            d.line((x-1, 6, x-1, 14), iron[6])
            d.line((x, 6, x, 14), iron[4])
            d.line((x, 16, x, 21), oak[1], 3)
            d.line((x-1, 15, x-1, 20), oak[7])
        d.line((8, 24, 20, 24), oak[1], 3)
        d.line((8, 23, 20, 23), oak[7])
        d.rectangle((6, 20, 9, 26), iron[3], iron[0])
        d.line((6, 20, 8, 20), iron[6])
    return base


def side(armory):
    base = Image.new("RGB", (32, 32))
    d = ImageDraw.Draw(base)
    boards(d, oak, Random(551))
    colors = iron if armory else oak
    for x in [0, 26]:
        d.rectangle((x, 0, x+5, 31), colors[1], colors[0])
        d.rectangle((x+1, 0, x+3, 29), colors[3])
        d.line((x+1, 0, x+1, 29), colors[5])
        for y in [6, 24, 28]:
            bolt(d, x+2, y)
    for y in [0, 27]:
        for i, c in enumerate([6, 4, 3, 2, 0]):
            d.line((0, y+i, 31, y+i), colors[c])
        for x in [2, 27]:
            bolt(d, x, y+1)
    if armory:
        d.rectangle((6, 5, 25, 26), iron[1], iron[0])
        for i, c in enumerate([0, 3, 5]):
            d.polygon([(8+i, 9+i), (15, 7+i), (23-i, 9+i),
                       (22-i, 18), (15, 24-i), (9+i, 18)], iron[c])
        d.line([(10, 11), (15, 9), (20, 11)], iron[7])
        d.line((15, 10, 15, 21), iron[6])
        d.polygon([(15, 11), (19, 15), (15, 19), (12, 15)], oak[2])
        d.polygon([(15, 12), (18, 15), (15, 17), (13, 15)], oak[7])
    else:
        for i in [7, 17]:
            d.rectangle((6, i, 25, i+8), oak[3], oak[0])
            d.line((7, i+1, 24, i+1), oak[6])
            d.rectangle((12, i+3, 19, i+5), iron[1])
            d.line((13, i+3, 18, i+3), iron[6])
        d.rectangle((8, 5, 10, 15), "#22636b")
        d.line((9, 5, 9, 14), "#62bdb2")
    return base


for name, heavy in (("tool_bench", False), ("armorer", True)):
    surface(heavy).save(folder / f"{name}_top.png")
    side(heavy).save(folder / f"{name}.png")
