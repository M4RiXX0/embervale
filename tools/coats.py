"""Species coats at one pixel per 1/64 block, plus the small-part palette."""
from random import Random

from PIL import Image, ImageDraw

from generate import output_dir

DEST = output_dir("textures/mobs")
# Order matches Paint in avatar/wildlife/paint.rs. Each swatch is 4x4.
MARKINGS = [
    "#ffed56",  # Glow
    "#513b36",  # Shell
    "#afffe3",  # Wing
    "#324831",  # PerchBack
    "#f16c29",  # Fin
    "#1d526e",  # SeaBack
    "#4ea2c7",  # SeaFin
    "#ffedc5",  # Belly
    "#273342",  # Gill
    "#ffde81",  # EyeRing
    "#101e29",  # FishEye
    "#d0e6c6",  # Stripe
    "#ffffcc",  # Shine
    "#126258",  # Emerald
    "#efab4a",  # Gold
    "#331f2f",  # Ink
    "#743338",  # Chest
    "#f28639",  # Breast
    "#ffefd4",  # Collar
    "#e4b972",  # Beak
    "#ffda8b",  # Tip
    "#c5202d",  # Wattle
    "#ffedb5",  # Iris
    "#15353f",  # Pupil
    "#cd8138",  # Leg
    "#cb7034",  # Amber
    "#904537",  # Rust
    "#522733",  # Umber
    "#b07344",  # Quill
    "#462b31",  # DarkFox
    "#ffe6bc",  # Cream
    "#3e2d32",  # DarkBoar
    "#c79172",  # Bristle
    "#694736",  # DarkHare
    "#ffeed2",  # White
    "#543225",  # DarkDeer
    "#ffe2b2",  # Pale
    "#382a29",  # DarkChamois
    "#ffe1ad",  # Buff
    "#d58b4c",  # Spot
    "#593838",  # Mane
    "#302327",  # Hoof
    "#9b3b22",  # Brush
    "#bf8073",  # Snout
    "#30242c",  # Nose
    "#e59a88",  # Pink
    "#835437",  # Antler
    "#c5925e",  # Beam
    "#cd9d69",  # Branch
    "#ffdf9f",  # Point
    "#dab788",  # Ivory
    "#ffebc6",  # Tusk
    "#fff4d2",  # Edge
    "#e5a38c",  # Ear
    "#e78c2b",  # Orange
    "#814231",  # Brown
    "#201c2b",  # Black
    "#fff8d8",  # Glint
    "#211c29",  # Shadow
    "#ffedc4",  # Bone
    "#4b2a29",  # DarkBear
    "#a8663e",  # Ruff
    "#d39866",  # Muzzle
    "#424759",  # DarkWolf
    "#697486",  # Saddle
    "#e5e2cd",  # Chin
    "#f1d3a1",  # Claw
    "#646374",  # Highlight
    "#632934",  # Lip
    "#e56d71",  # Tongue
    "#bc7b55",  # Inner
    "#d69b89",  # Tuft
    "#fab74e",  # Honey
]
palette = Image.new("RGB", (64, 64))
draw = ImageDraw.Draw(palette)
for i, color in enumerate(MARKINGS):
    x, y = 4 * (i % 16), 4 * (i // 16)
    draw.rectangle((x, y, x + 3, y + 3), color)
palette.save(DEST / "markings.png")

COATS = {
    "fox": "#d35b22",
    "boar": "#795044",
    "wolf": "#8795a1",
    "bear": "#844732",
    "hare": "#af8060",
    "deer": "#b26b37",
    "chamois": "#92704a",
    "perch": "#a9b54d",
    "herring": "#93d9ed",
    "pheasant": "#b85121",
}


def coat(name, base):
    image = Image.new("RGB", (64, 64), base)
    brush = ImageDraw.Draw(image)
    rng = Random(name)
    rgb = image.getpixel((0, 0))

    def shade(delta):
        return tuple(max(0, min(255, v + delta)) for v in rgb)

    if name in ("perch", "herring"):
        for y in range(0, 64, 2):
            for x in range(y % 4, 64, 4):
                glint = rng.randrange(6, 32)
                brush.line((x, y, x + 2, y), shade(glint))
                brush.line((x + 1, y + 1, x + 3, y + 1), shade(-glint))
        if name == "perch":
            for x in range(4, 64, 7):
                brush.polygon([(x, 24), (x + 3, 24), (x + 1, 34)], "#51652b")
    elif name == "pheasant":
        for y in range(0, 64, 4):
            for x in range(y % 8 - 4, 64, 8):
                brush.line((x, y, x + 3, y + 3, x + 6, y), "#672d22", 2)
                brush.line((x + 1, y, x + 3, y + 1, x + 5, y), "#e79a54")
    else:
        length = {"boar": 6, "bear": 5, "wolf": 4, "hare": 2}.get(name, 3)
        for _ in range(690):
            x, y = rng.randrange(64), rng.randrange(64)
            slant = (x - 32) // 15 + rng.randint(-1, 1)
            tone = rng.randrange(-24, 21) + (y - 32) // 3
            brush.line((x, y, x + slant, y + rng.randint(1, length)), shade(tone), rng.randint(1, 2))
        if name == "deer":
            for _ in range(32):
                x, y = rng.randrange(64), rng.randrange(15, 34)
                brush.rectangle((x, y, x + 2, y + 1), "#e8b278")
                brush.point((x, y), "#fff0bc")
        if name in ("wolf", "chamois", "fox"):
            for x in range(64):
                y = 41 + rng.randrange(5)
                brush.line((x, y, x, 63), "#ede2ca" if name != "chamois" else "#57412e")
                brush.line((x, 0, x, 18 + rng.randrange(5)), shade(-31))
    image.save(DEST / f"{name}.png")


for species, base_color in COATS.items():
    coat(species, base_color)
