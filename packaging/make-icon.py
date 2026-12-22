#!/usr/bin/env python3
"""Regenerate assets/icon.png (1024 px) and assets/icon-256.png. Needs Pillow."""
from pathlib import Path

from PIL import Image, ImageDraw

SCALE = 4  # supersampling for smooth edges
BG, ACCENT, INK = (15, 15, 17, 255), (199, 244, 100, 255), (16, 16, 17, 255)


def box(*values):
    return [v * SCALE for v in values]


img = Image.new("RGBA", (1024 * SCALE, 1024 * SCALE), (0, 0, 0, 0))
draw = ImageDraw.Draw(img)
# Rounded tile with the transparent margin macOS icons use.
draw.rounded_rectangle(box(100, 100, 924, 924), radius=185 * SCALE, fill=BG)
# Microphone: capsule, grille slots, cradle, stem and base.
draw.rounded_rectangle(box(404, 232, 620, 596), radius=108 * SCALE, fill=ACCENT)
for y in (330, 396, 462):
    draw.rounded_rectangle(box(452, y, 572, y + 22), radius=11 * SCALE, fill=INK)
draw.arc(box(326, 306, 698, 678), start=0, end=180, fill=ACCENT, width=44 * SCALE)
for x in (348, 676):
    draw.ellipse(box(x - 22, 470, x + 22, 514), fill=ACCENT)
draw.rounded_rectangle(box(490, 656, 534, 770), radius=8 * SCALE, fill=ACCENT)
draw.rounded_rectangle(box(394, 750, 630, 794), radius=22 * SCALE, fill=ACCENT)

assets = Path(__file__).resolve().parent.parent / "assets"
for name, size in (("icon.png", 1024), ("icon-256.png", 256)):
    img.resize((size, size), Image.LANCZOS).save(assets / name, optimize=True)
