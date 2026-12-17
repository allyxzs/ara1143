#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic).

Mirrors the real UI: dark premium dashboard, blue/white neon, a large
closed-caption bar as hero, environment cards with big scores.
"""
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#38bdf8"
ACCENT2 = "#2563eb"


def font(size, bold=False):
    p = ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold
         else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf")
    if os.path.exists(p):
        return ImageFont.truetype(p, size)
    return ImageFont.load_default()


def hx(c):
    return tuple(int(c[i:i + 2], 16) for i in (1, 3, 5))


CAPTIONS = [
    "[Busy cafe] score 26.0 — very difficult",
    "[Family dinner] score 34.5 — very difficult",
    "[Office meeting] score 41.0 — difficult",
    "[Cinema] score 53.0 — difficult",
    "[Lecture hall] score 78.0 — accessible",
    "[Classroom A] score 83.0 — accessible",
]
CARDS = [
    ("Busy cafe", "26.0", (244, 63, 94), "CC off · loop off"),
    ("Office meeting", "41.0", (245, 158, 11), "CC off · loop off"),
    ("Cinema", "53.0", (245, 158, 11), "CC on · loop off"),
    ("Classroom A", "83.0", (56, 189, 248), "CC on · loop on"),
]


def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (4, 10, 22))
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        r = int(4 + 6 * y / H); g = int(10 + 18 * y / H); b = int(22 + 38 * y / H)
        d.line([(0, y), (W, y)], fill=(r, g, b))
    d.ellipse([-180, -220, 420, 320], fill=hx(ACCENT2) + (70,))
    d.ellipse([820, 420, 1360, 900], fill=hx(ACCENT) + (45,))
    # top bar pills
    d.rounded_rectangle([48, 36, 580, 92], 28, fill=(255, 255, 255, 18), outline=(125, 211, 252, 90))
    d.text((72, 50), "ARA 1143 · Hearing Support", font=font(26, True), fill=(240, 249, 255))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 36, x + 60, 92], 28, fill=hx(ACCENT) if i == 0 else (255, 255, 255, 20))
        d.text((x + 16, 52), lab, font=font(20, True), fill=(255, 255, 255) if i == 0 else (224, 242, 254))
    d.text((52, 112), "Captions first · hearing accessibility", font=font(30, True), fill=(240, 249, 255))
    # hero: closed-caption bar
    idx = min(len(CAPTIONS) - 1, int(t * len(CAPTIONS)))
    d.rounded_rectangle([48, 168, 1152, 292], 20, fill=(0, 0, 0, 255), outline=hx(ACCENT) + (255,), width=3)
    d.rounded_rectangle([76, 200, 168, 260], 12, outline=(255, 255, 255), width=5)
    d.text((96, 212), "CC", font=font(36, True), fill=(255, 255, 255))
    d.text((196, 208), CAPTIONS[idx], font=font(34, True), fill=(255, 255, 255))
    # sound-wave ticks under the caption text
    for i in range(28):
        x = 200 + i * 32
        h = 8 + int(14 * abs(((i * 37) % 10) / 10 - 0.5) * 2 * (0.5 + 0.5 * t))
        d.line([(x, 272 - h), (x, 272 + h)], fill=hx(ACCENT) + (220,), width=5)
    # environment cards
    for i, (name, val, col, chips) in enumerate(CARDS):
        x = 48 + (i % 2) * 562
        y = 324 + (i // 2) * 196
        sel = (i == min(3, idx * 2 // 3))
        d.rounded_rectangle([x, y, x + 542, y + 176], 26, fill=(255, 255, 255, 16),
                            outline=col + (255,) if sel else (125, 211, 252, 80), width=3 if sel else 2)
        d.text((x + 28, y + 20), name, font=font(24, True), fill=(240, 249, 255))
        d.text((x + 28, y + 54), val, font=font(58, True), fill=(255, 255, 255))
        d.text((x + 200, y + 82), "/ 100", font=font(24, True), fill=(186, 230, 253))
        d.rounded_rectangle([x + 28, y + 128, x + 514, y + 150], 11, fill=(255, 255, 255, 35))
        d.rounded_rectangle([x + 28, y + 128, x + 28 + 486 * float(val) / 100 * (0.85 + 0.15 * t), y + 150], 11, fill=col)
        d.text((x + 330, y + 24), chips, font=font(19, True), fill=(186, 230, 253))
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.9).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=220, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()
