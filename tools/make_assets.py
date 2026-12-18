#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif (PIL, deterministic)."""
import math, os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACC = (250, 204, 21)
ACC2 = (163, 230, 53)
BG, PANEL, LINE, TXT, MUT = (11,15,23), (22,32,47), (38,52,76), (232,237,245), (159,176,199)
TITLE = 'Manioc and Cassava Guide'
SUB = 'Cassava flour, tucupi and manioc preparations, pressed with respect.'
STATS = [('Roots (kg)', 10), ('Tucupi (L)', 6), ('Boil (min)', 240), ('Preparations', 7)]
N = 1947

def font(size, bold=False):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    for base in ("/usr/share/fonts/truetype/dejavu/", "/usr/share/fonts/"):
        p = base + name
        if os.path.exists(p):
            return ImageFont.truetype(p, size)
    return ImageFont.load_default()

def motif(d, cx, cy, s, phase=0.0):
    d.line([cx-92*s, cy-104*s, cx+92*s, cy-104*s], fill=ACC, width=max(3, int(9*s)))
    d.line([cx-92*s, cy-104*s, cx-92*s, cy+44*s], fill=ACC, width=max(3, int(9*s)))
    d.line([cx+92*s, cy-104*s, cx+92*s, cy+44*s], fill=ACC, width=max(3, int(9*s)))
    d.rounded_rectangle([cx-62*s, cy-80*s, cx+62*s, cy+6*s], radius=14*s, fill=(23,20,8), outline=ACC, width=4)
    for yy in (-70, -38):
        d.line([cx-58*s, cy+yy*s, cx+58*s, cy+(yy+30)*s], fill=ACC2, width=max(2, int(6*s)))
        d.line([cx+58*s, cy+yy*s, cx-58*s, cy+(yy+30)*s], fill=ACC2, width=max(2, int(6*s)))
    drop = (phase*14) % 26
    for dx in (-18, 18):
        d.ellipse([cx+(dx-10)*s, cy+(22+drop)*s, cx+(dx+10)*s, cy+(50+drop)*s], fill=ACC)
    d.ellipse([cx-78*s, cy+72*s, cx+78*s, cy+96*s], fill=tuple(int(c*0.55) for c in ACC))

def frame(wpx, hpx, phase=0.0, full=True):
    img = Image.new("RGB", (wpx, hpx), BG)
    d = ImageDraw.Draw(img)
    for i in range(160):
        d.line([(wpx-i*3, 0), (wpx, i*2)], fill=tuple(int(BG[c]+(ACC[c]-BG[c])*0.10*(1-i/160)) for c in range(3)))
    d.text((48, 40), f"ara{N}", font=font(30, True), fill=ACC)
    d.text((48, 82), TITLE, font=font(42 if full else 32, True), fill=TXT)
    d.text((48, 140 if full else 128), SUB[:76], font=font(20), fill=MUT)
    for i, lab in enumerate(("EN", "PT", "ES")):
        x = wpx-250+i*66
        d.rounded_rectangle([x, 44, x+56, 84], radius=20, fill=ACC if i == 0 else PANEL, outline=LINE)
        d.text((x+14, 54), lab, font=font(19, True), fill=BG if i == 0 else MUT)
    motif(d, wpx//2, int(hpx*0.54), 1.4 if full else 1.0, phase)
    if full:
        cw = (wpx-96-3*16)//4
        for i, (lab, val) in enumerate(STATS[:4]):
            x = 48+i*(cw+16); y = hpx-168
            d.rounded_rectangle([x, y, x+cw, y+118], radius=18, fill=PANEL, outline=LINE, width=2)
            d.text((x+20, y+18), str(val), font=font(38, True), fill=ACC)
            d.text((x+20, y+72), lab.upper()[:26], font=font(16, True), fill=MUT)
    return img

def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(1280, 800).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(800, 500, phase=i*0.45, full=False) for i in range(14)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=110, loop=0)
    print("assets ok")

if __name__ == "__main__":
    main()
