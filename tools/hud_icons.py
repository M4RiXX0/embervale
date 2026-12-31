"""Small original pixel sprites for Embervale menus and the HUD."""
from generate import output_dir
from PIL import Image, ImageDraw

root = output_dir("ui")
ink = "#0a1831"

def canvas():
    global image, draw
    image = Image.new("RGBA", (24,24))
    draw = ImageDraw.Draw(image)

def save(name):
    dest = root / (name + ".png")
    dest.parent.mkdir(parents=True, exist_ok=True)
    image.resize((72, 72), Image.Resampling.NEAREST).save(dest)

def poly(points, fill, line=ink):
    draw.polygon(points, fill, line)

def pine(x, y, h, light, dark):
    draw.rectangle((x-1,y-5,x+1,y),"#a5693a")
    for dy in [0,-4,-7]:
        w=6+dy//3
        base=y-2+dy
        poly([(x-w,base),(x,base-h),(x+w,base)],dark)
        draw.polygon([(x-w+2,base-1),(x,base-h+2),(x,base-1)],light)

for name in ["forest","grove","taiga"]:
    canvas()
    if name=="grove":
        for x,y in [(15,10),(8,7)]:
            draw.rectangle((x-1,y,x+1,21),"#fff5cd")
            for z in range(y,22,4):
                draw.line((x-1,z,x,z),ink)
            draw.ellipse((x-6,y-6,x+6,y+5),"#459842",ink)
            draw.ellipse((x-5,y-5,x+4,y+2),"#a4d744")
            draw.line((x-3,y-3,x,y-4),"#fff579",2)
    else:
        pine(16,21,6,"#2fc39f","#126261")
        pine(8,22,10,"#86dd61" if name=="forest" else "#acfff6",
             "#1c9457" if name=="forest" else "#368ba3")
    save("hud/"+name)
for name in ["lake","ocean","beach","peaks","legacy","meadow"]:
    canvas()
    if name=="meadow":
        draw.line((12,12,12,22),"#74cb53",2)
        poly([(12,21),(3,18),(2,13),(9,15)],"#a0ec55")
        poly([(12,20),(16,14),(22,13),(19,18)],"#52bd69")
        for x,y in [(12,5),(7,9),(16,9),(9,13),(15,13)]:
            draw.ellipse((x-3,y-3,x+3,y+3),"#ffebfc")
        draw.ellipse((9,6,15,12),"#ffb92c","#db6b19")
    else:
        if name!="ocean":
            draw.ellipse((13,2,21,10),"#ffe68a")
        if name=="beach":
            draw.polygon([(2,14),(16,12),(21,17),(2,20)],"#ffcc74")
            draw.line((8,14,9,6),"#ba7043",2)
            draw.polygon([(2,7),(4,3),(9,5),(12,3),(17,7),(10,6),(13,10),(8,7),(5,10),(6,6)],"#84ea68")
        elif name!="ocean":
            for x,y,w in [(16,6,7),(9,3,9)]:
                poly([(x-w,19),(x,y),(x+w,19)],"#5895b4")
                draw.polygon([(x-w+2,18),(x,y+2),(x,18)],"#b6ddfa")
                draw.polygon([(x-4,y+7),(x,y),(x+4,y+7),(x+1,y+5),(x,y+7)],"white")
        if name!="peaks":
            for y in range(7 if name=="ocean" else 16,22,4):
                points=[(1,y),(6,y-2),(12,y+1),(17,y-2),(22,y)]
                draw.line(points,"#149acc",4)
                draw.line(points,"#8dfff9",2)
    save("hud/"+name)
canvas()
poly([(1,4),(12,1),(22,4),(21,13),(18,18),(12,23),(5,18),(2,13)],"#fbb23d")
draw.line([(2,4),(12,2),(21,4)],"#fff1a7",2)
poly([(5,6),(12,4),(18,6),(17,14),(12,19),(6,14)],"#187dd3")
draw.polygon([(6,7),(11,5),(11,17),(7,13)],"#5de4ee")
draw.line((8,8,8,11),"#eeffff")
save("hud/shield")
for name in ["next","prev","increase","decrease"]:
    canvas()
    if name in ["prev","next"]:
        pts=[(5,3),(11,3),(20,11),(20,13),(11,21),(5,21),(5,18),(12,12),(5,6)]
        poly(pts,"#b67230")
        draw.polygon([(5,3),(10,3),(19,11),(10,19),(5,19),(13,11)],"#ffcd6a")
        draw.line([(6,3),(10,3),(18,10)],"#fff7cb",2)
        if name=="prev":
            image=image.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
    else:
        for dy,fill in [(2,"#a76632"),(0,"#ffd478")]:
            draw.rounded_rectangle((2,9+dy,21,13+dy),1,fill)
            if name=="increase":
                draw.rounded_rectangle((10,2+dy,14,20+dy),1,fill)
        draw.line((3,9,9,9),"#fff9c9")
        draw.line((15,9,20,9),"#fff9c9")
        if name=="increase":
            draw.line((10,3,10,9),"#fff9c9")
    save("menu/"+name)

canvas()
draw.rounded_rectangle((1,2,22,18),2,"#b8e3f7",ink)
draw.rectangle((3,4,20,16),"#2797d2")
draw.ellipse((14,5,18,9),"#ffe68a")
poly([(3,15),(10,7),(15,13),(19,10),(20,13),(20,16),(3,16)],"#56c68b",None)
draw.polygon([(7,11),(10,7),(13,11),(10,10)],"white")
draw.rectangle((10,18,13,20),"#72a2c6")
draw.rectangle((6,21,17,22),"#c1e9ff")
save("menu/monitor")

canvas()
poly([(1,6),(12,1),(22,6),(22,17),(12,23),(1,17)],"#965539")
draw.polygon([(2,7),(11,11),(11,21),(2,16)],"#c6854d")
draw.polygon([(2,6),(12,2),(21,6),(12,11)],"#a0ea57")
draw.polygon([(2,7),(11,11),(11,14),(7,12),(7,14),(5,13),(5,10),(2,10)],"#5ec04d")
draw.polygon([(12,11),(21,7),(21,11),(18,12),(18,14),(16,15),(16,13),(12,15)],"#2d9043")
draw.rectangle((8,16,9,17),"#805333")
draw.rectangle((15,16,16,17),"#d09052")
save("menu/world")

canvas()
poly([(2,22),(4,15),(17,2),(22,7),(9,20)],"#ffeac7")
draw.polygon([(5,15),(15,5),(19,9),(9,19)],"#f6ae33")
draw.line((6,15,15,6),"#fff5b4",2)
draw.line((15,5,19,9),"#99d6ed",2)
draw.line((17,3,21,7),"#fc7887",3)
draw.line((2,22,4,20),"#5388b8",2)
save("menu/pencil")

canvas()
draw.rectangle((2,2,15,21),"#fee599",ink)
draw.rectangle((4,4,13,20),"#153362")
poly([(4,4),(11,6),(11,22),(4,20)],"#ce8045")
draw.rectangle((8,12,9,13),"#fff281")
draw.line((13,12,22,12),"#ffda69",3)
draw.line([(17,7),(22,12),(17,17)],"#ffe896",3)
save("menu/exit")

canvas()
draw.arc((2,2,21,21),25,300,"#36cabe",4)
draw.arc((2,2,21,21),60,270,"#abffef",1)
poly([(10,8),(20,1),(20,10)],"#ffdb7b")
save("menu/refresh")

canvas()
poly([(4,6),(19,6),(17,22),(6,22)],"#70a0c4")
draw.rectangle((8,1,15,4),"#afd3ee",ink)
draw.rectangle((2,4,21,7),"#ceebf4",ink)
for x in [9,14]:
    draw.line((x,10,x,18),"#1c496a",2)
save("menu/trash")

canvas()
poly([(1,18),(9,3),(15,12),(18,8),(23,19)],"#778fa9")
draw.polygon([(5,13),(9,3),(13,10),(10,8),(9,11),(8,9)],"white")
poly([(1,15),(9,14),(15,17),(22,15),(22,21),(1,21)],"#89c55d")
draw.line((6,16,16,19),"#c9ee82",2)
save("hud/alpine")

canvas()
draw.ellipse((1,15,22,22),"#45c7bc",ink)
draw.line((5,18,16,18),"#a1f5da")
for x,y in [(6,6),(12,2),(18,5)]:
    draw.line((x,17,x,y),"#87bc56",2)
    draw.rectangle((x-1,y,x+1,y+6),"#b36b37",ink)
    draw.line((x,16,x-4,10),"#cef061",2)
save("hud/marsh")

canvas()
pine(11,22,10,"#6be3dd","#425187")
for x,y in [(5,7),(15,4),(18,14)]:
    draw.line((x-3,y,x+3,y),"#ce93ff",2)
    draw.line((x,y-3,x,y+3),"#ce93ff",2)
    draw.rectangle((x-1,y-1,x+1,y+1),"#fff5b4")
save("hud/hollow")

# A warm loaf with three scores and a cool, faceted water drop.
canvas()
poly([(1,14),(3,10),(10,4),(16,3),(21,6),(22,11),(20,15),(12,20),(6,21),(2,19)], "#b35627")
draw.polygon([(2,14),(4,10),(11,5),(16,4),(20,6),(20,10),(14,15),(7,18),(3,17)], "#f79a38")
draw.line([(4,13),(10,7),(15,5),(18,6)], "#ffe8a1", 2)
for x,y in [(6,11),(10,8),(14,6)]:
    draw.line((x,y,x+3,y+4), "#a54f25", 2)
    draw.line((x-1,y+1,x+1,y+4), "#ffe495")
save("hud/satiety")
canvas()
poly([(11,0),(13,0),(19,10),(20,15),(18,20),(14,23),(9,23),(5,20),(3,15),(4,11)], "#147dac")
draw.polygon([(12,2),(18,12),(18,16),(15,19),(10,20),(6,17),(5,13)], "#35d6eb")
draw.line([(7,15),(7,12),(11,6)], "#d7ffff", 2)
draw.point((9,17), "#ffffff")
save("hud/hydration")
