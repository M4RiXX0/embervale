"""Pixel-art output for inventory sprites and world actors."""
from PIL import Image


def item_sprite(source):
    # Scale2x rounds diagonal stair steps without mixing palette or alpha values.
    source = source.convert("RGBA")
    if source.size != (32, 32):
        return source.resize((64, 64), Image.Resampling.NEAREST)
    result = Image.new("RGBA", (64, 64))
    src, dst = source.load(), result.load()
    for y in range(32):
        for x in range(32):
            top, bottom = src[x, max(0, y-1)], src[x, min(31, y+1)]
            left, right = src[max(0, x-1), y], src[min(31, x+1), y]
            corner = top != bottom and left != right
            for dy, v in enumerate((top, bottom)):
                for dx, h in enumerate((left, right)):
                    dst[2*x+dx, 2*y+dy] = v if corner and v == h else src[x, y]
    return result


def field_sprite(source, name):
    """Trace stems and silhouettes at 64 px, with one-texel rim light."""
    from generate import output_dir

    sprite = item_sprite(source)
    raw = sprite.copy()
    for y in range(64):
        for x in range(64):
            r, g, b, alpha = raw.getpixel((x, y))
            if alpha == 0:
                continue
            above = raw.getpixel((x, max(0, y-1)))
            below = raw.getpixel((x, min(63, y+1)))
            if above[3] == 0 or sum(above[:3]) + 90 < r + g + b:
                light = 18
            elif below[3] == 0:
                light = -12
            else:
                continue
            rgb = tuple(max(0, min(255, v + light)) for v in (r, g, b))
            sprite.putpixel((x, y), (*rgb, alpha))
    sprite.save(output_dir("textures/field") / (name + ".png"))
