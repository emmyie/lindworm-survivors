"""Shapes with a few flat shades, as small pixel art needs them.

Everything is lit from the upper left. A ramp is a list of colors from dark to light.
"""

import colorsys
import math
from pathlib import Path

import numpy as np
from PIL import Image

PICTURES = Path(__file__).resolve().parents[2] / "pictures"
OUTLINE = (13, 11, 20)


def rgb(value):
    """0xRRGGBB as three numbers."""
    return ((value >> 16) & 255, (value >> 8) & 255, value & 255)


def ramp(value, steps=5, spread=1.0):
    """Shades of one color. Dark ones lean to blue, and light ones to yellow."""
    red, green, blue = (part / 255 for part in rgb(value))
    hue, light, sat = colorsys.rgb_to_hls(red, green, blue)
    colors = []
    for step in range(steps):
        way = (step / (steps - 1) - 0.55) * 2 * spread
        shade = light * (1 + way * 0.62) if way < 0 else light + (1 - light) * way * 0.42
        goal = 0.68 if way < 0 else 0.14
        turn = ((goal - hue + 0.5) % 1) - 0.5
        new_hue = (hue + turn * abs(way) * 0.13) % 1
        new_sat = min(1, sat * (1.0 if way < 0 else 1 - way * 0.15))
        part = colorsys.hls_to_rgb(new_hue, max(0, min(1, shade)), new_sat)
        colors.append(tuple(int(round(it * 255)) for it in part))
    return colors


class Canvas:
    def __init__(self, width, height):
        self.width, self.height = width, height
        self.pixels = np.zeros((height, width, 4), np.uint8)
        y, x = np.mgrid[0:height, 0:width]
        self.x, self.y = x + 0.5, y + 0.5

    # Painting

    def fill(self, mask, color, alpha=255):
        self.pixels[mask] = (*color, alpha)

    def shaded(self, mask, light, colors):
        """`light` is from 0 to 1 for every pixel."""
        index = np.clip((light * len(colors)).astype(int), 0, len(colors) - 1)
        table = np.array(colors, np.uint8)
        self.pixels[mask, :3] = table[index[mask]]
        self.pixels[mask, 3] = 255

    def dot(self, x, y, color, alpha=255):
        x, y = int(math.floor(x)), int(math.floor(y))
        if 0 <= x < self.width and 0 <= y < self.height:
            self.pixels[y, x] = (*color, alpha)

    def dots(self, places, color, alpha=255):
        for x, y in places:
            self.dot(x, y, color, alpha)

    def blob(self, cx, cy, rx, ry, colors, tilt=0.0, light=0.0):
        """An ellipse that is shaded like a ball."""
        cos, sin = math.cos(tilt), math.sin(tilt)
        dx, dy = self.x - cx, self.y - cy
        u = (dx * cos + dy * sin) / rx
        v = (-dx * sin + dy * cos) / ry
        far = u * u + v * v
        mask = far <= 1
        up = np.sqrt(np.clip(1 - far, 0, 1))
        nx, ny = u * cos - v * sin, u * sin + v * cos
        bright = 0.42 + 0.30 * up - 0.27 * nx - 0.38 * ny + light
        self.shaded(mask, bright, colors)
        return mask

    def limb(self, x0, y0, x1, y1, r0, r1, colors, light=0.0):
        """A round stick, thicker at one end if you like."""
        dx, dy = x1 - x0, y1 - y0
        length = max(dx * dx + dy * dy, 1e-6)
        along = np.clip(((self.x - x0) * dx + (self.y - y0) * dy) / length, 0, 1)
        radius = r0 + (r1 - r0) * along
        ox = (self.x - x0 - along * dx) / radius
        oy = (self.y - y0 - along * dy) / radius
        far = ox * ox + oy * oy
        mask = far <= 1
        up = np.sqrt(np.clip(1 - far, 0, 1))
        self.shaded(mask, 0.42 + 0.28 * up - 0.27 * ox - 0.36 * oy + light, colors)
        return mask

    def inside(self, points):
        """Which pixels are inside of a polygon."""
        mask = np.zeros((self.height, self.width), bool)
        last = points[-1]
        for point in points:
            (x0, y0), (x1, y1) = last, point
            if y0 != y1:
                crosses = (y0 > self.y) != (y1 > self.y)
                at = (x1 - x0) * (self.y - y0) / (y1 - y0) + x0
                mask ^= crosses & (self.x < at)
            last = point
        return mask

    def poly(self, points, colors, light=0.0, slope=(-0.5, -0.8)):
        """A flat shape that gets darker toward the lower right."""
        mask = self.inside(points)
        xs, ys = [p[0] for p in points], [p[1] for p in points]
        width, height = max(max(xs) - min(xs), 1), max(max(ys) - min(ys), 1)
        u = (self.x - (max(xs) + min(xs)) / 2) / width
        v = (self.y - (max(ys) + min(ys)) / 2) / height
        self.shaded(mask, 0.5 + light + slope[0] * u + slope[1] * v, colors)
        return mask

    def line(self, x0, y0, x1, y1, color, alpha=255):
        steps = int(max(abs(x1 - x0), abs(y1 - y0)) * 2) + 1
        for step in range(steps + 1):
            part = step / steps
            self.dot(x0 + (x1 - x0) * part, y0 + (y1 - y0) * part, color, alpha)

    def path(self, points, color, alpha=255):
        for first, second in zip(points, points[1:]):
            self.line(*first, *second, color, alpha)

    # Finishing

    def solid(self):
        return self.pixels[..., 3] > 0

    def outline(self, color=OUTLINE, corners=False):
        """A dark line around everything that is painted so far."""
        there = self.solid()
        grown = grow(there, corners)
        self.fill(grown & ~there, color)
        return self

    def glow(self, color, radius=4, strength=110):
        """Light around everything, that gets weaker in steps."""
        there = self.solid()
        ring, before = there, there
        for step in range(radius):
            ring = grow(before, step % 2 == 1)
            alpha = int(strength * (1 - step / radius) ** 1.4)
            self.fill(ring & ~before & ~there, color, max(alpha, 8))
            before = ring
        return self

    def shadow(self, cx, cy, rx, ry, alpha=95):
        """Darkness on the ground, below everything that is painted so far."""
        mask = ((self.x - cx) / rx) ** 2 + ((self.y - cy) / ry) ** 2 <= 1
        empty = self.pixels[..., 3] == 0
        self.fill(mask & empty, (6, 5, 12), alpha)
        return self

    def under(self, other):
        """Puts another canvas of the same size below this one."""
        empty = self.pixels[..., 3] == 0
        self.pixels[empty] = other.pixels[empty]
        return self

    def over(self, other, dx=0, dy=0):
        """Puts another canvas on top, moved by whole pixels."""
        for y in range(other.height):
            for x in range(other.width):
                if other.pixels[y, x, 3] > 0 and 0 <= x + dx < self.width and 0 <= y + dy < self.height:
                    self.pixels[y + dy, x + dx] = other.pixels[y, x]
        return self

    def white(self, color=(255, 244, 232)):
        """The same shape in one bright color, for the moment of a hit."""
        other = Canvas(self.width, self.height)
        full = self.pixels[..., 3] == 255
        dark = full & (self.pixels[..., :3].sum(axis=2) <= sum(OUTLINE) + 6)
        other.pixels[:] = self.pixels
        other.fill(full & ~dark, color)
        return other

    def image(self):
        return Image.fromarray(self.pixels, "RGBA")


def grow(mask, corners=False):
    more = mask.copy()
    more[1:] |= mask[:-1]
    more[:-1] |= mask[1:]
    more[:, 1:] |= mask[:, :-1]
    more[:, :-1] |= mask[:, 1:]
    if corners:
        more[1:, 1:] |= mask[:-1, :-1]
        more[:-1, :-1] |= mask[1:, 1:]
        more[1:, :-1] |= mask[:-1, 1:]
        more[:-1, 1:] |= mask[1:, :-1]
    return more


SHEETS = {}


def save(name, frames, columns=None, **animations):
    """Puts frames next to each other, and remembers how the sheet is cut."""
    if not isinstance(frames, list):
        frames = [frames]
    columns = columns or len(frames)
    rows = math.ceil(len(frames) / columns)
    width, height = frames[0].width, frames[0].height
    sheet = Image.new("RGBA", (width * columns, height * rows))
    for index, frame in enumerate(frames):
        sheet.paste(frame.image(), (index % columns * width, index // columns * height))
    PICTURES.mkdir(exist_ok=True)
    sheet.save(PICTURES / f"{name}.png", optimize=True)
    SHEETS[name] = {
        "columns": columns,
        "rows": rows,
        "size": [width / 16, height / 16],
        "animations": animations,
    }


def noise(size, cells, seed, octaves=3):
    """Soft noise from 0 to 1 that repeats at its edges."""
    random = np.random.default_rng(seed)
    total, weight = np.zeros((size, size)), 0
    for octave in range(octaves):
        count = cells * 2**octave
        grid = random.random((count, count))
        at = np.arange(size) / size * count
        low = at.astype(int) % count
        part = at - np.floor(at)
        part = part * part * (3 - 2 * part)
        high = (low + 1) % count
        top = grid[low][:, low] * (1 - part) + grid[low][:, high] * part
        bottom = grid[high][:, low] * (1 - part) + grid[high][:, high] * part
        value = top * (1 - part[:, None]) + bottom * part[:, None]
        total += value / 2**octave
        weight += 1 / 2**octave
    total /= weight
    return (total - total.min()) / (total.max() - total.min())
