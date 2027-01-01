"""Layered clumps of meadow grass. A blade has a dark fold and a sunlit edge."""
from random import Random
from PIL import Image, ImageDraw
from generate import output_dir


def meadow(seed, breeze, height, grains):
    image = Image.new("RGBA", (64, 64))
    pen = ImageDraw.Draw(image)
    rng = Random(seed)
    colors = ("#1e501c", "#356621", "#477722", "#59891c",
              "#6c9c24", "#82ae2c", "#93ba36", "#a9ce48", "#c5dc61")
    for row in range(3):
        for i in range(17):
            root = 6 + i * 3.2 + rng.uniform(-1.7, 1.7)
            lean = (root - 32) * 0.24 + breeze + rng.uniform(-9, 9)
            span = max(8, round((height - row * 13 - abs(root - 32) * 0.6)
                                * rng.uniform(0.65, 1.2)))
            width = rng.uniform(2.4, 4.8)
            offset = rng.choice((-1, 0, 0, 1))
            for y in range(span):
                t = y / span
                x = round(root + lean * t**1.85)
                w = round(width * (1 - t**1.7))
                tone = max(0, min(7, round(t * 5 + row * 0.4) + offset))
                pen.line((x - w // 2, 63 - y, x + w // 2, 63 - y), colors[tone])
                if w > 0:
                    pen.point((x + w // 2, 63 - y), colors[tone + 1])
                if w > 2:
                    pen.point((x - w // 2, 63 - y), colors[max(0, tone - 1)])
    for i in range(grains):
        x = rng.randint(8, 48)
        y = rng.randint(4, 13)
        pen.line([(x, 62), (x + 1, 35), (x + 6, y)], "#afc657")
        for j in range(4):
            px = x + 5 + j % 2 - j // 3
            py = y + 2 * j
            pen.line((px, py, px + 1, py + 2), "#dfcc76")
            pen.point((px + 1, py), "#fff0a5")
    return image


folder = output_dir("textures/field")
for name, args in (
    ("meadow_grass", (583, 1, 52, 0)),
    ("bent_grass", (546, -5, 47, 0)),
    ("wild_oats", (344, 3, 47, 4)),
):
    meadow(*args).save(folder / (name + ".png"))
