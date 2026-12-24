"""Draw the Embervale wordmark on a pixel grid (Pillow)."""
from pathlib import Path
from PIL import Image, ImageDraw

letters = {
    'E': [31,16,16,30,16,16,31], 'M': [17,27,31,21,17,17,17],
    'B': [30,17,17,30,17,17,30], 'R': [30,17,17,30,20,18,17],
    'V': [17,17,17,17,17,10,4], 'A': [14,17,17,31,17,17,17],
    'L': [16,16,16,16,16,16,31],
}
image = Image.new('RGBA', (295,59))
draw = ImageDraw.Draw(image)
colors = ['#fff8ce','#ffebaa','#ffdb84','#ffc15b','#ffa144','#ff803a','#ee5734']
for inset, shift, color in [(3,6,'#101d31'),(2,4,'#204256'),(1,2,'#357674'),(0,0,None)]:
    for i, char in enumerate('EMBERVALE'):
        for j, row in enumerate(letters[char]):
            for k in range(5):
                if row & (16 >> k):
                    x, y = 15 + i*30 + k*5, 8 + j*6 + shift
                    draw.rectangle((x-inset,y-inset,x+4+inset,y+5+inset),color or colors[j])
for x,y,r in [(6,19,5),(288,32,5),(281,7,3),(10,44,2)]:
    draw.polygon([(x,y-r*2),(x+1,y-1),(x+r,y),(x+1,y+1),(x,y+r*2),(x-1,y+1),(x-r,y),(x-1,y-1)],'#8bffe3')
image.resize((1475,295),Image.Resampling.NEAREST).save(Path(__file__).resolve().parents[1]/'assets/menu/logo.png')
