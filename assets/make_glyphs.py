# Renders the HUD glyphs (white on transparent, tinted at draw time) from Oswald (SIL OFL 1.1).
import sys
from PIL import Image, ImageDraw, ImageFont
fonts = sys.argv[1]
S = 3  # supersampling relative to the 1080p CSS layout
def glyph(name, text, weight, px, skew=0.2, stroke=0):
    f = ImageFont.truetype(f"{fonts}/Oswald-{weight}.ttf", px * S)
    l, t, r, b = f.getbbox(text, anchor="ls", stroke_width=stroke * S)
    pad = 2 * S
    h = b - t + 2 * pad
    lean = int(h * skew) + 1
    im = Image.new("L", (r - l + 2 * pad + lean, h), 0)
    ImageDraw.Draw(im).text((pad - l, pad - t), text, font=f, fill=255, anchor="ls",
                            stroke_width=stroke * S, stroke_fill=255)
    if skew:
        im = im.transform(im.size, Image.AFFINE, (1, skew, -skew * h, 0, 1, 0), Image.BICUBIC)
    out = Image.new("RGBA", im.size, (255, 255, 255, 0))
    out.putalpha(im)
    out.save(f"assets/{name}.png")
    print(f'    ("{name}", {im.width/S:.1f}, {im.height/S:.1f}),')
for d in "0123456789": glyph(f"d{d}", d, "Light", 117)
for d in "123456NR": glyph(f"g{d}", d, "Regular", 38, stroke=1)
for d in "0123456789": glyph(f"t{d}", d, "Regular", 22, skew=0)
for n in ("KMH", "MPH"): glyph(n, n, "Regular", 22)
for n in ("ABS", "HBK"): glyph(n, n, "Regular", 18, skew=0)
