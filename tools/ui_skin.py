"""Generate original translucent nine-slice UI overlays and pixel glyphs."""
from generate import output_dir
from PIL import Image, ImageDraw

menu = output_dir("ui/menu")
hud = output_dir("ui/hud")

for panel in (True, False):
    w, h = (256, 256) if panel else (128, 48)
    image = Image.new("RGBA", (w, h))
    draw = ImageDraw.Draw(image)
    if panel:
        # Keep all horizontal details inside the fixed nine-slice caps.
        draw.rounded_rectangle((2, 2, w-3, h-3), 6, outline="#0a111c", width=2)
        for y in range(5, 68):
            draw.line((5, y, w-6, y), (79, 119, 170, 120-y))
        draw.line((6, 6, w-7, 6), "#56718d")
        draw.line((5, 68, w-6, 68), "#080f19", 2)
        draw.line((5, 70, w-6, 70), "#33455b")
        for x, dx in [(5, 1), (w-6, -1)]:
            for y, dy in [(5, 1), (h-6, -1)]:
                draw.polygon([(x,y), (x+dx*16,y), (x,y+dy*16)], "#101926")
                draw.line((x,y+dy*16,x+dx*16,y), "#99815e", 2)
                draw.rectangle((x+dx*4-1,y+dy*4-1,x+dx*4+1,y+dy*4+1), "#efcc89")
            draw.line((x,68,x+dx*36,68), "#b89560")
            tip = x+dx*38
            draw.polygon([(tip,65),(tip+3,68),(tip,71),(tip-3,68)], "#e2bb79")
    else:
        for y in range(3, h-4):
            draw.line((3,y,w-4,y), (156,206,255,max(0,39-y)))
        draw.line((4,2,w-5,2),(201,229,255,65))
        draw.line((3,h-4,w-4,h-4),(0,7,20,115),3)
    image.save(menu / ("filigree.png" if panel else "bevel.png"))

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
    image.resize((64,64),Image.Resampling.NEAREST).save(hud / f"{name}.png")
