#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic).

Reflects the real UI: dark premium dashboard, turquoise neon, and the
clickable museum floor plan as hero component (numbered route stops,
dashed skipped rooms, door gaps), with the route path drawing itself.
"""
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#14e0d4"
ACCENT2 = "#0d9488"

# name, minutes, appeal, stop order (0 = skipped)
ROOMS = [
    ("Atrium of Maps", 15, 82, 1),
    ("Maritime Gallery", 25, 90, 2),
    ("Print Workshop", 20, 88, 3),
    ("Clock Tower Stairs", 15, 95, 0),
    ("Portrait Rooms", 30, 92, 4),
    ("Natural Curiosities", 25, 76, 0),
    ("Ceramic Court", 15, 68, 5),
    ("Archive Vault", 20, 60, 0),
]
# floor-plan rectangles (x0, y0, x1, y1) inside the hero panel
RECTS = [
    (80, 250, 370, 400), (386, 250, 676, 400),
    (80, 416, 276, 566), (292, 416, 480, 566), (496, 416, 676, 566),
    (80, 582, 370, 700), (386, 582, 530, 700), (546, 582, 676, 700),
]


def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else \
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    if os.path.exists(p):
        return ImageFont.truetype(p, size)
    return ImageFont.load_default()


def hx(c):
    return tuple(int(c[i:i + 2], 16) for i in (1, 3, 5))


def wrap(d, text, f, maxw):
    words, lines, cur = text.split(), [], ""
    for w in words:
        trial = (cur + " " + w).strip()
        if d.textlength(trial, font=f) <= maxw or not cur:
            cur = trial
        else:
            lines.append(cur)
            cur = w
    if cur:
        lines.append(cur)
    return lines


def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (2, 22, 26))
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(2 + int(4 * y / H), 22 + int(14 * y / H), 26 + int(14 * y / H)))
    d.ellipse([-200, -240, 420, 320], fill=hx(ACCENT) + (52,))
    d.ellipse([840, 430, 1380, 920], fill=hx(ACCENT2) + (46,))
    # top bar pills
    d.rounded_rectangle([48, 36, 540, 92], 28, fill=(255, 255, 255, 16), outline=hx(ACCENT) + (90,))
    d.text((72, 50), "ARA 1311 · Museum Guide", font=font(26, True), fill=(230, 255, 250))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 36, x + 60, 92], 28,
                            fill=hx(ACCENT) if i == 0 else (255, 255, 255, 20))
        d.text((x + 16, 52), lab, font=font(20, True),
               fill=(4, 47, 46) if i == 0 else (204, 251, 241))
    d.text((52, 118), "Floor plan · stories · route", font=font(30, True), fill=(230, 255, 250))
    d.text((52, 158), "120 min budget · interest: art · step-free only",
           font=font(20), fill=(153, 246, 228))
    # hero floor-plan panel
    d.rounded_rectangle([48, 205, 708, 722], 32, fill=(255, 255, 255, 13),
                        outline=hx(ACCENT) + (80,), width=2)
    centers = {}
    for (name, minutes, appeal, order), (x0, y0, x1, y1) in zip(ROOMS, RECTS):
        on = order > 0
        if on:
            d.rounded_rectangle([x0, y0, x1, y1], 10, fill=hx(ACCENT) + (34,),
                                outline=hx(ACCENT) + (235,), width=3)
        else:
            # dashed outline for skipped rooms
            dash = 12
            for x in range(x0, x1, dash * 2):
                d.line([(x, y0), (min(x + dash, x1), y0)], fill=(255, 255, 255, 70), width=2)
                d.line([(x, y1), (min(x + dash, x1), y1)], fill=(255, 255, 255, 70), width=2)
            for y in range(y0, y1, dash * 2):
                d.line([(x0, y), (x0, min(y + dash, y1))], fill=(255, 255, 255, 70), width=2)
                d.line([(x1, y), (x1, min(y + dash, y1))], fill=(255, 255, 255, 70), width=2)
            d.rounded_rectangle([x0, y0, x1, y1], 10, fill=(255, 255, 255, 8))
        # door gap on the bottom wall
        cx = (x0 + x1) // 2
        d.rectangle([cx - 22, y1 - 4, cx + 22, y1 + 3], fill=(4, 34, 39))
        d.line([(cx - 22, y1 - 4), (cx + 22, y1 - 4)], fill=hx(ACCENT) + (160,), width=2)
        centers[order] = (cx, (y0 + y1) // 2)
        lines = wrap(d, name, font(19, True), x1 - x0 - 56)
        for j, ln in enumerate(lines[:2]):
            d.text((x0 + 14, y0 + 12 + j * 24), ln, font=font(19, True),
                   fill=(230, 255, 250) if on else (143, 184, 180))
        d.text((x0 + 14, y1 - 34), f"{minutes} min · appeal {appeal}", font=font(14),
               fill=(153, 246, 228) if on else (125, 156, 153))
        if on:
            bx, by = x1 - 46, y0 + 12
            d.ellipse([bx, by, bx + 34, by + 34], fill=hx(ACCENT), outline=(230, 255, 250), width=2)
            d.text((bx + 11, by + 6), str(order), font=font(19, True), fill=(4, 47, 46))
    # route path draws itself with t
    path = [centers[i] for i in range(1, 6)]
    total_seg = len(path) - 1
    upto = t * total_seg
    for i in range(total_seg):
        if upto <= i:
            break
        frac = min(1.0, upto - i)
        (ax, ay), (bx, by) = path[i], path[i + 1]
        ex, ey = ax + (bx - ax) * frac, ay + (by - ay) * frac
        d.line([(ax, ay), (ex, ey)], fill=hx(ACCENT) + (230,), width=5)
        d.ellipse([ex - 8, ey - 8, ex + 8, ey + 8], fill=(230, 255, 250))
    # side stat cards
    cards = [("TOTAL", "105 min"), ("REMAINING", "15 min"), ("STOPS", "5"), ("APPEAL", "420")]
    for i, (lab, val) in enumerate(cards):
        y = 205 + i * 132
        d.rounded_rectangle([732, y, 1152, y + 112], 28, fill=(255, 255, 255, 16),
                            outline=hx(ACCENT) + (70,))
        d.text((762, y + 18), lab, font=font(19, True), fill=hx(ACCENT))
        d.text((762, y + 48), val, font=font(40, True), fill=(255, 255, 255))
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.85).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()
