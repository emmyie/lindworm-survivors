#!/usr/bin/env python3
"""Draws what the test `look` wrote, without a window. Needs Pillow.

    LOOK="levels/fell 1 30 90" cargo test look -- --ignored
    python3 tools/look.py target/look/levels-fell-30.txt ...

It is not the renderer of the engine, only close to it.
"""

import re
import sys
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
SCALE = 32  # Pixels for one unit, as in a window of 1280 by 720
FONT = {}


def font():
    """The letters, from the source of the engine."""
    cargo = (ROOT / "Cargo.toml").read_text()
    engine = re.search(r'lindworm = \{[^}]*path = "([^"]+)"', cargo).group(1)
    source = (ROOT / engine).resolve()
    while not (source / "crates").exists():
        source = source.parent
    text = (source / "crates/lindworm-draw/src/pixel_font.rs").read_text()
    for letter, rows in re.findall(r"'(\\?.)' => \[(.*?)\],", text):
        letter = letter[-1]
        width = {"M": 5, "W": 5, "N": 4, ",": 2, "(": 2, ")": 2, "[": 2, "]": 2, ".": 1, ":": 1, "!": 1, "'": 1}.get(letter, 3)
        FONT[letter] = (width, [int(row, 0) for row in rows.split(",")])


def color(text):
    parts = re.findall(r"\d+", text)
    return tuple(int(part) for part in parts[:4])


def split(line):
    """Words, where everything in brackets is one word."""
    return re.findall(r"[^\s(){}]+(?:\s*[({][^)}]*[)}])?", line)


def draw(path):
    lines = Path(path).read_text().split("\n")
    _, x, y, high = lines[0].split()
    cx, cy, high = float(x), float(y), float(high)
    size = (int(high * 16 / 9 * SCALE), int(high * SCALE))
    view = Image.new("RGBA", size, (6, 6, 14, 255))
    sheets = {}
    for line in lines[1:]:
        if not line:
            continue
        words = split(line)
        kind = words[0]
        x, y, w, h = (float(word) for word in words[1:5])
        angle = int(words[5]) * 360 / 65536
        tint = color(words[6])
        px, py = (x - cx) * SCALE + size[0] / 2, size[1] / 2 - (y - cy) * SCALE
        if kind == "sprite":
            name, columns, rows, number, flip = words[7], *map(int, words[8:11]), words[11] == "true"
            key = (name, columns, rows, number)
            if key not in sheets:
                sheet = Image.open(ROOT / "pictures" / name).convert("RGBA")
                fw, fh = sheet.width // columns, sheet.height // rows
                left, top = number % columns * fw, number // columns * fh
                sheets[key] = sheet.crop((left, top, left + fw, top + fh))
            part = sheets[key]
            wide, tall = max(1, round(w * 2 * SCALE)), max(1, round(h * 2 * SCALE))
            if wide > 3000 or abs(px) > 3000 or abs(py) > 3000:
                continue
            part = part.resize((wide, tall), Image.Resampling.NEAREST)
            if flip:
                part = part.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
            if tint != (255, 255, 255, 255):
                part = ImageChops.multiply(part, Image.new("RGBA", part.size, tint))
            if angle:
                part = part.rotate(angle, expand=True)
            paste(view, part, px - part.width / 2, py - part.height / 2)
        elif kind == "shape":
            wide, tall = max(1, round(w * 2 * SCALE)), max(1, round(h * 2 * SCALE))
            if wide > 6000:
                continue
            form, _, border, line_color = words[7], float(words[8]), float(words[9]), color(words[10])
            part = Image.new("RGBA", (wide, tall))
            pen = ImageDraw.Draw(part)
            edge = round(border * SCALE)
            shape = pen.ellipse if form == "Round" else pen.rectangle
            shape((0, 0, wide - 1, tall - 1), fill=tint, outline=line_color if edge else None, width=edge)
            paste(view, part, px - wide / 2, py - tall / 2)
        elif kind == "text":
            side = int(words[7])
            text = line.split(" ", 7)[-1] if False else line[line.index(words[6]) + len(words[6]):].strip()
            text = text[len(words[7]):].strip()
            letters(view, px, py, h * 2 * SCALE / 5, tint, side, text)
    out = Path(path).with_suffix(".png")
    view.convert("RGB").save(out)
    print(out)


def letters(view, px, py, dot, tint, side, text):
    text = text.upper()
    wide = sum(FONT.get(letter, (3, []))[0] + 1 for letter in text) - 1
    x = px - wide * dot * (side + 1) / 2
    pen = ImageDraw.Draw(view, "RGBA")
    for letter in text:
        width, rows = FONT.get(letter, (3, []))
        for row, bits in enumerate(rows):
            for column in range(width):
                if bits >> (width - 1 - column) & 1:
                    left, top = x + column * dot, py + (row - 2.5) * dot
                    pen.rectangle((left, top, left + dot - 0.5, top + dot - 0.5), fill=tint)
        x += (width + 1) * dot


def paste(view, part, x, y):
    x, y = round(x), round(y)
    left, top = max(0, -x), max(0, -y)
    if left < part.width and top < part.height and x < view.width and y < view.height:
        view.alpha_composite(part.crop((left, top, part.width, part.height)), (max(x, 0), max(y, 0)))


if __name__ == "__main__":
    font()
    for path in sys.argv[1:]:
        draw(path)
