"""Generate original translucent nine-slice UI overlays and pixel glyphs."""
from pathlib import Path
from PIL import Image, ImageDraw

root = Path(__file__).resolve().parents[1] / "assets/ui"

for panel in (True, False):
    w, h = (256, 256) if panel else (128, 48)
    image = Image.new("RGBA", (w, h))
    draw = ImageDraw.Draw(image)
    if panel:
        draw.rounded_rectangle((5,5,w-6,h-6), 9, outline=(109,184,227,75))
        for x, dx in [(13,1),(w-14,-1)]:
            for y, dy in [(13,1),(h-14,-1)]:
                for i in range(2):
                    draw.line((x+dx*8,y+i*dy,x+dx*30,y+i*dy), "#ca9652")
                    draw.line((x+i*dx,y+dy*8,x+i*dx,y+dy*30), "#ca9652")
                for r, color in [(8,"#533b32"),(7,"#ffda88"),(5,"#184265"),(3,"#51eaff")]:
                    draw.polygon([(x,y-r),(x+r,y),(x,y+r),(x-r,y)],color)
    else:
        draw.line((7,2,w-8,2),(206,249,255,100),2)
        draw.line((6,h-4,w-7,h-4),(0,7,30,93),4)
    image.save(root / "menu" / ("filigree.png" if panel else "bevel.png"))

for name, colors, points in [
    ("heart", ("#9f123e","#fa2149","#ff8086"), [(1,4),(3,2),(6,2),(8,4),(10,2),(13,2),(15,4),(15,8),(8,15),(1,8)]),
    ("crystal", ("#1364da","#04baff","#8cffff"), [(1,7),(8,0),(15,7),(8,15)]),
    ("bolt", ("#e78210","#ffca17","#fff798"), [(7,0),(13,0),(9,6),(14,6),(4,15),(6,9),(2,9)])
]:
    image = Image.new("RGBA", (16,16))
    draw = ImageDraw.Draw(image)
    draw.polygon(points, colors[1])
    for y in range(16):
        for x in range(16):
            if image.getpixel((x,y))[3]:
                if y > 10 or x > 12:
                    draw.point((x,y),colors[0])
                elif 7 <= x+y <= 9 or (name == "crystal" and x < 8 and y < 8):
                    draw.point((x,y),colors[2])
    image.resize((64,64),Image.Resampling.NEAREST).save(root / "hud" / f"{name}.png")
