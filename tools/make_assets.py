#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif (PIL, deterministic)."""
import math, os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACC = (52, 211, 153)
BG, PANEL, LINE, TXT, MUT = (11,15,23), (22,32,47), (38,52,76), (232,237,245), (159,176,199)
TITLE = 'Kitchen Brigade Notebook'
SUB = 'Roles, stations and service load on one pass rail — see the bottleneck before service starts.'
STATS = [('Bottleneck load %', 123.4), ('Covers', 180), ('Tickets / 15 min', 18), ('Overloaded', 1)]
N = 1955

def font(size, bold=False):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    for base in ("/usr/share/fonts/truetype/dejavu/", "/usr/share/fonts/"):
        p = base + name
        if os.path.exists(p):
            return ImageFont.truetype(p, size)
    return ImageFont.load_default()

def motif(d, cx, cy, s, phase=0.0):
    d.rounded_rectangle([cx-330*s, cy-120*s, cx+330*s, cy-106*s], radius=6*s, fill=ACC)
    for i, (lab, hgt) in enumerate((("GRILL",150),("SAUTE",196),("GARDE",132),("PASTRY",168),("PASS",142))):
        x = cx + (-300 + i*132)*s; sway = 3*math.sin(phase+i)
        d.line([x+52*s, cy-112*s, x+52*s+sway, cy-88*s], fill=MUT, width=max(2,int(4*s)))
        d.rounded_rectangle([x+sway, cy-88*s, x+104*s+sway, cy+(-88+hgt)*s], radius=8*s, fill=(244,241,230))
        d.text((x+12*s+sway, cy-72*s), lab, font=font(int(17*s), True), fill=(28,36,48))
        for r in range(3):
            d.rounded_rectangle([x+12*s+sway, cy+(-38+r*26)*s, x+(88-r*14)*s+sway, cy+(-30+r*26)*s], radius=3, fill=(160,168,178))
        d.ellipse([x+38*s+sway, cy+(-88+hgt-34)*s, x+66*s+sway, cy+(-88+hgt-6)*s], fill=ACC)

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
    motif(d, wpx//2, int(hpx*0.52), 1.4 if full else 1.0, phase)
    dx = 48 + int((phase*110) % max(1,(wpx-120)))
    d.ellipse([dx, hpx-34, dx+18, hpx-16], fill=ACC)
    if full:
        cw = (wpx-96-3*16)//4
        for i, (lab, val) in enumerate(STATS[:4]):
            x = 48+i*(cw+16); y = hpx-168
            d.rounded_rectangle([x, y, x+cw, y+118], radius=18, fill=PANEL, outline=LINE, width=2)
            d.text((x+20, y+18), str(val), font=font(36, True), fill=ACC)
            d.text((x+20, y+72), lab.upper()[:26], font=font(15, True), fill=MUT)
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
