"""The backdrop of the title, the name of the game, and a view of each level."""

import math

import numpy as np
from PIL import Image

from .kit import PICTURES, Canvas, noise, ramp, save

LETTERS = {
    "L": ["##....", "##....", "##....", "##....", "##....", "##....", "##....", "##...#", "######", "######"],
    "I": ["##", "##", "##", "##", "##", "##", "##", "##", "##", "##"],
    "N": ["##....##", "###...##", "###...##", "####..##", "##.##.##", "##.##.##", "##..####", "##...###", "##...###", "##....##"],
    "D": ["######..", "#######.", "##...###", "##....##", "##....##", "##....##", "##....##", "##...###", "#######.", "######.."],
    "W": ["##......##", "##......##", "##......##", "##..##..##", "##..##..##", "##..##..##", "##.####.##", "####..####", "###....###", "##......##"],
    "O": ["..####..", ".######.", "###..###", "##....##", "##....##", "##....##", "##....##", "###..###", ".######.", "..####.."],
    "R": ["#######.", "########", "##....##", "##....##", "########", "#######.", "##.##...", "##..##..", "##...##.", "##....##"],
    "M": ["##......##", "###....###", "####..####", "##.####.##", "##..##..##", "##..##..##", "##......##", "##......##", "##......##", "##......##"],
    "S": [".######.", "########", "##....##", "##......", "#######.", ".#######", "......##", "##....##", "########", ".######."],
    "U": ["##....##", "##....##", "##....##", "##....##", "##....##", "##....##", "##....##", "###..###", "########", ".######."],
    "V": ["##....##", "##....##", "##....##", "##....##", "##....##", "###..###", ".##..##.", ".######.", "..####..", "...##..."],
}


def write(c, words, x, y, scale, colors, gap=2):
    """Letters like cut stone: a light upper edge and a dark lower one."""
    for letter in words:
        rows = LETTERS[letter]
        for row, line in enumerate(rows):
            for column, there in enumerate(line):
                if there != "#":
                    continue
                part = row / (len(rows) - 1)
                for dy in range(scale):
                    for dx in range(scale):
                        px, py = x + column * scale + dx, y + row * scale + dy
                        shade = colors[int(np.clip((1 - part) * (len(colors) - 1) + (0.4 if dy == 0 else 0), 0, len(colors) - 1))]
                        c.dot(px, py, shade)
        x += (len(rows[0]) + gap) * scale
    return x


def width(words, scale, gap=2):
    return sum((len(LETTERS[letter][0]) + gap) * scale for letter in words) - gap * scale


def logo():
    c = Canvas(340, 104)
    gold = [(116, 58, 34), (164, 92, 40), (210, 138, 52), (240, 188, 88), (255, 232, 160)]
    ice = [(70, 98, 128), (100, 138, 164), (144, 184, 200), (190, 222, 226), (236, 250, 246)]
    write(c, "LINDWORM", (340 - width("LINDWORM", 4)) // 2, 8, 4, gold)
    write(c, "SURVIVORS", (340 - width("SURVIVORS", 2, 3)) // 2, 68, 2, ice, 3)
    # Cracks in the large letters
    random = np.random.default_rng(3)
    there = c.solid()
    for _ in range(26):
        x, y = random.integers(20, 320), random.integers(10, 46)
        for step in range(random.integers(3, 8)):
            if 0 <= x < 340 and 0 <= y < 104 and there[y, x] and y < 50:
                c.dot(x, y, (92, 44, 32))
            x, y = x + random.integers(-1, 2), y + 1
    # A line on both sides of the lower word
    for side in (-1, 1):
        for step in range(48):
            c.dot(170 + side * (110 + step), 78, gold[3 - step // 16])
            c.dot(170 + side * (110 + step), 79, gold[1])
        c.poly([(170 + side * 106, 78.5), (170 + side * 110, 74), (170 + side * 114, 78.5), (170 + side * 110, 83)], gold, 0.1)
    c.outline()
    c.outline()
    for step in range(3):
        dark = Canvas(340, 104)
        dark.fill(c.solid(), (5, 6, 14), 120 - step * 40)
    save("logo", c.glow((8, 8, 20), 4, 200))


def pines(c, base, high, color, seed, gap):
    random = np.random.default_rng(seed)
    x = -10
    while x < c.width + 10:
        tall = high * random.uniform(0.55, 1.1)
        wide = tall * random.uniform(0.2, 0.27)
        foot = base + random.uniform(-3, 3)
        for layer in range(5):
            y = foot - tall * layer / 5.5
            w = wide * (1 - layer / 5.6)
            c.fill(c.inside([(x - w, y), (x, y - tall * 0.34), (x + w, y)]), color)
        x += random.uniform(0.5, 1.4) * gap


def backdrop():
    c = Canvas(640, 360)
    sky = [(10, 11, 26), (14, 17, 36), (19, 25, 47), (25, 36, 60), (33, 50, 74), (46, 68, 90), (66, 92, 108)]
    grain = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]])
    yy, xx = np.mgrid[0:360, 0:640]
    grain = grain[yy % 4, xx % 4] / 16 - 0.5
    far = np.hypot((c.x - 470) / 1.5, c.y - 96)
    light = c.y / 360 * 0.9 + np.clip(1 - far / 230, 0, 1) * 0.42
    index = np.clip((light * len(sky) + grain * 0.9).astype(int), 0, len(sky) - 1)
    c.pixels[..., :3] = np.array(sky, np.uint8)[index]
    c.pixels[..., 3] = 255
    random = np.random.default_rng(12)
    for _ in range(170):
        x, y = random.integers(0, 640), int(random.integers(0, 190) ** 1.0)
        shade = random.integers(90, 220)
        c.dot(x, y, (shade, shade, min(255, shade + 26)))
    # Northern lights
    for band in range(3):
        for x in range(640):
            top = 40 + band * 24 + math.sin(x / 70 + band * 2) * 18 + math.sin(x / 23 + band) * 5
            long = 30 + 16 * math.sin(x / 41 + band * 1.7)
            for step in range(int(max(long, 0))):
                y = int(top + step)
                if grain[y % 360, x] + 0.5 < 0.5 * (1 - step / long):
                    old = c.pixels[y, x, :3].astype(int)
                    c.pixels[y, x, :3] = (old * 2 + np.array([60, 190, 160])) // 3
    # The moon
    moon = np.hypot(c.x - 470, c.y - 96)
    for size, color in [(62, (52, 74, 98)), (52, (76, 100, 122))]:
        c.fill((moon < size) & (grain > -0.1), color)
    c.blob(470, 96, 42, 42, ramp(0xDDE6E4, 6, 0.5), light=0.12)
    for x, y, r in [(456, 84, 7), (482, 104, 9), (464, 116, 5), (488, 78, 4), (448, 102, 4)]:
        c.fill(np.hypot(c.x - x, c.y - y) < r, (176, 192, 196))
        c.fill(np.hypot(c.x - x - 1, c.y - y - 1) < r - 1, (190, 206, 208))
    # Mountains
    for base, tall, color, snow, seed in [(236, 100, (30, 44, 68), (92, 118, 142), 4), (262, 70, (23, 34, 54), None, 9)]:
        rough = noise(640, 5, seed, 5)[seed]
        line = base - rough * tall
        for x in range(640):
            y = int(line[x])
            c.pixels[y:, x, :3] = color
            if snow:
                deep = max(0, int((base - 38 - y) * 0.5 + (x % 3)))
                c.pixels[y:y + deep, x, :3] = snow
    # The lindworm, lying around the hills
    hide, edge = (14, 28, 40), (74, 128, 132)
    points = []
    for step in range(260):
        t = step / 259
        x = 660 - t * 420
        y = 246 - math.sin(t * 9.4 + 0.5) * (34 - t * 6) - t * 26
        points.append((x, y, 9 + 11 * math.sin(min(t * 1.25, 1) * math.pi * 0.62)))
    for x, y, r in points:
        c.fill((c.x - x) ** 2 + (c.y - y) ** 2 < (r + 1) ** 2, edge)
    for x, y, r in points:
        c.fill((c.x - x + 0.6) ** 2 + (c.y - y - 1.6) ** 2 < r * r, hide)
    for number, (x, y, r) in enumerate(points):
        if number % 9 == 4:
            c.fill(c.inside([(x - 5, y - r + 2), (x + 3, y - r - 7), (x + 5, y - r + 2)]), (96, 52, 54))
    x, y, r = points[-1]
    head = [(x + 14, y - 20), (x - 8, y - 23), (x - 30, y - 12), (x - 58, y - 3), (x - 62, y + 4), (x - 30, y + 8), (x - 4, y + 18), (x + 18, y + 16)]
    c.fill(c.inside([(a, b - 1.4) for a, b in head]), edge)
    c.fill(c.inside(head), hide)
    jaw = [(x - 8, y + 12), (x - 34, y + 14), (x - 56, y + 13), (x - 30, y + 22), (x, y + 22)]
    c.fill(c.inside(jaw), hide)
    for tooth in range(6):
        a = x - 54 + tooth * 6.4
        c.fill(c.inside([(a, y + 4 + tooth * 0.6), (a + 3.4, y + 4 + tooth * 0.6), (a + 1.7, y + 10)]), (206, 214, 206))
    for dx, dy in [(6, -20), (-3, -22)]:
        c.limb(x + dx, y + dy, x + dx + 20, y + dy - 15, 3.4, 2, [hide, edge, edge])
        c.limb(x + dx + 20, y + dy - 15, x + dx + 34, y + dy - 14, 2, 0.8, [hide, edge, edge])
    c.blob(x - 20, y - 8, 5, 3, ramp(0xFFC23A), light=0.25)
    c.line(x - 20, y - 10, x - 20, y - 6, (30, 14, 20))
    # Mist between the trees
    mist = noise(640, 4, 77, 3)[:360]
    for low, high, color in [(236, 290, (40, 62, 80)), (266, 320, (32, 50, 66))]:
        band = np.clip(1 - np.abs(c.y - (low + high) / 2) / ((high - low) / 2), 0, 1)
        c.fill(band * 0.75 + mist * 0.5 - 0.42 > grain + 0.5, color)
    pines(c, 306, 66, (18, 32, 44), 21, 15)
    c.fill(c.y > 304, (18, 32, 44))
    mask = (np.abs(c.y - 312) < 16) & (mist * 1.1 - np.abs(c.y - 312) / 26 > grain + 0.55)
    c.fill(mask, (28, 44, 56))
    pines(c, 344, 112, (10, 19, 29), 33, 34)
    c.fill(c.y > 338, (10, 19, 29))
    # Large trees only at both sides, because the worm should be seen
    for x, tall in [(-6, 250), (34, 170), (612, 190), (652, 270)]:
        for layer in range(6):
            y, w = 366 - tall * layer / 6.4, tall * 0.2 * (1 - layer / 6.8)
            c.fill(c.inside([(x - w, y), (x, y - tall * 0.3), (x + w, y)]), (5, 9, 17))
    c.fill(c.y > 352, (5, 9, 17))
    save("title", c)


def preview(name, ground, things, tint=None):
    """A small view of a level, put together from its own pictures."""
    view = Image.open(PICTURES / f"{ground}.png").convert("RGBA").crop((150, 160, 318, 256))
    for picture, frames, frame, x, y, flip in sorted(things, key=lambda it: it[4]):
        sheet = Image.open(PICTURES / f"{picture}.png").convert("RGBA")
        wide = sheet.width // frames
        part = sheet.crop((frame * wide, 0, (frame + 1) * wide, sheet.height))
        if flip:
            part = part.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
        over = Image.new("RGBA", view.size)
        over.paste(part, (x - wide // 2, y - sheet.height + 5))
        view = Image.alpha_composite(view, over)
    pixels = np.array(view).astype(float)
    y, x = np.mgrid[0:96, 0:168]
    far = np.sqrt(((x - 84) / 84) ** 2 * 0.8 + ((y - 48) / 48) ** 2 * 0.7)
    dark = np.clip(1.12 - far * 0.62, 0.3, 1)
    pixels[..., :3] *= dark[..., None]
    c = Canvas(168, 96)
    c.pixels[:] = np.clip(pixels, 0, 255).astype(np.uint8)
    c.pixels[..., 3] = 255
    save(name, c)


def helheim():
    preview("helheim", "ground_helheim", [
        ("broken_gate", 1, 0, 50, 68, 0), ("broken_gate", 1, 0, 122, 66, 1),
        ("thorn_tree", 1, 0, 8, 56, 0), ("soul_stone", 1, 0, 156, 50, 0),
        ("hel_queen", 6, 0, 84, 90, 0),
        ("mara", 5, 0, 31, 69, 0), ("bone_giant", 5, 1, 142, 82, 1), ("shade", 5, 1, 47, 93, 0),
        ("hel_hound", 5, 0, 121, 95, 1), ("seeress", 5, 0, 17, 87, 0),
        ("ghost_lilies", 1, 0, 70, 101, 0), ("bone_heap", 1, 0, 154, 95, 0)])


def draw():
    logo()
    backdrop()
    helheim()
    preview("trollwood", "ground_forest", [
        ("pine", 1, 0, 22, 50, 0), ("old_pine", 1, 0, 146, 58, 0), ("pine", 1, 0, 112, 30, 0),
        ("troll", 5, 1, 122, 78, 1), ("wolf", 5, 0, 92, 90, 1), ("vatte", 5, 0, 74, 60, 1),
        ("wisp", 5, 1, 156, 90, 1), ("vatte", 5, 2, 92, 48, 1), ("ylva", 5, 1, 34, 78, 0),
        ("mushrooms", 1, 0, 12, 90, 0), ("lantern", 4, 0, 56, 46, 0)])
    preview("barrows", "ground_barrows", [
        ("pillar", 1, 0, 24, 62, 0), ("pillar", 1, 0, 150, 48, 0), ("dark_runestone", 1, 0, 88, 40, 0),
        ("barrow_wight", 5, 1, 122, 80, 1), ("draugr", 5, 1, 90, 88, 1), ("gast", 5, 0, 70, 52, 1),
        ("bone_archer", 5, 0, 154, 90, 1), ("candles", 1, 0, 52, 40, 0), ("torvald", 5, 2, 40, 86, 0),
        ("skulls", 1, 0, 12, 92, 0)])
    preview("fell", "ground_fell", [
        ("snow_pine", 1, 0, 18, 54, 0), ("ice", 1, 0, 150, 44, 0), ("snow_pine", 1, 0, 76, 26, 0),
        ("rime_troll", 5, 1, 126, 80, 1), ("frost_wolf", 5, 0, 92, 90, 1), ("rime_wisp", 5, 0, 92, 50, 1),
        ("wormling", 5, 2, 150, 92, 1), ("runa", 5, 1, 40, 80, 0), ("snow_rock", 1, 0, 14, 92, 0)])
