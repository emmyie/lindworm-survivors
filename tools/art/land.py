"""The ground of each level, what stands on it, and the darkness around the view."""

import math

import numpy as np

from .kit import Canvas, grow, noise, ramp, save

SIZE = 512
DARK = (13, 11, 20)


def layered(colors, value):
    """Turns soft noise into flat patches of a few colors, with rough edges."""
    y, x = np.mgrid[0:SIZE, 0:SIZE]
    rough = ((x * 7 + y * 13) % 5 / 5 - 0.4) * 0.05
    index = np.clip(((value + rough) * len(colors)).astype(int), 0, len(colors) - 1)
    return np.array(colors, np.uint8)[index]


class Ground:
    """A tile that goes on at its other side."""

    def __init__(self, colors, seed, cells=5):
        self.random = np.random.default_rng(seed)
        self.pixels = layered(colors, noise(SIZE, cells, seed, 4))

    def spot(self, x, y, color):
        self.pixels[int(y) % SIZE, int(x) % SIZE] = color

    def scatter(self, count, paint):
        for _ in range(count):
            x, y = self.random.integers(0, SIZE, 2)
            paint(int(x), int(y), self.random)

    def patch(self, picture, x, y):
        for dy in range(picture.height):
            for dx in range(picture.width):
                if picture.pixels[dy, dx, 3] > 0:
                    alpha = picture.pixels[dy, dx, 3] / 255
                    at = (y + dy) % SIZE, (x + dx) % SIZE
                    self.pixels[at] = self.pixels[at] * (1 - alpha) + picture.pixels[dy, dx, :3] * alpha

    def save(self, name):
        c = Canvas(SIZE, SIZE)
        c.pixels[..., :3] = self.pixels
        c.pixels[..., 3] = 255
        save(name, c)


def tuft(ground, colors):
    def paint(x, y, random):
        for blade in range(random.integers(2, 6)):
            tall = random.integers(1, 4)
            lean = random.integers(-1, 2)
            color = colors[random.integers(0, len(colors))]
            for step in range(tall):
                ground.spot(x + blade * 2 + (lean if step > 1 else 0), y - step, color)
    return paint


def pebble(ground, colors, most=4):
    def paint(x, y, random):
        size = random.uniform(1.2, most)
        c = Canvas(12, 10)
        c.blob(6, 5, size, size * 0.7, colors)
        ground.patch(c.outline((20, 18, 26)), x, y)
    return paint


def forest_ground():
    ground = Ground([(24, 32, 30), (27, 37, 32), (31, 42, 34), (35, 48, 36), (40, 54, 39)], 11)
    path = noise(SIZE, 3, 40, 3)
    way = (path > 0.44) & (path < 0.53)
    ground.pixels[way] = layered([(36, 32, 32), (42, 37, 35), (48, 42, 38)], noise(SIZE, 9, 41, 2))[way]
    ground.scatter(1500, tuft(ground, [(48, 66, 44), (56, 78, 48), (40, 56, 40), (66, 86, 50)]))
    ground.scatter(120, pebble(ground, ramp(0x545866), 3.2))

    def leaf(x, y, random):
        color = [(92, 60, 40), (110, 74, 42), (78, 50, 40)][random.integers(0, 3)]
        ground.spot(x, y, color)
        ground.spot(x + 1, y + random.integers(-1, 2), color)

    ground.scatter(420, leaf)

    def flower(x, y, random):
        color = [(150, 140, 190), (190, 180, 130)][random.integers(0, 2)]
        for dx, dy in [(0, 0), (1, 0), (0, 1), (-1, 0), (0, -1)]:
            ground.spot(x + dx, y + dy, color)
        ground.spot(x, y, (230, 210, 140))

    ground.scatter(46, flower)
    ground.save("ground_forest")


def barrow_ground():
    ground = Ground([(30, 27, 34), (35, 31, 38), (40, 36, 42), (46, 41, 46)], 23)
    random = ground.random
    broken = noise(SIZE, 4, 51, 3)
    # Slabs in rows. Where the noise is low, they are gone.
    for row in range(16):
        x = -(row % 2) * 24
        while x < SIZE - (row % 2) * 24:
            wide = 32 if (x + 24 * (row % 2)) % 96 else 48
            wide = min(wide, SIZE - (row % 2) * 24 - x)
            y = row * 32
            if broken[(y + 16) % SIZE, (x + wide // 2) % SIZE] > 0.4 and wide > 10:
                c = Canvas(wide, 32)
                base = [0x4A4854, 0x444250, 0x504E5A, 0x3F3E4C][random.integers(0, 4)]
                colors = ramp(base, 5, 0.6)
                c.poly([(1, 1), (wide - 1, 1), (wide - 1, 31), (1, 31)], [colors[2]] * 2)
                c.line(1, 1, wide - 2, 1, colors[3])
                c.line(1, 1, 1, 30, colors[3])
                c.line(1, 30, wide - 2, 30, colors[1])
                c.line(wide - 2, 1, wide - 2, 30, colors[1])
                if random.random() < 0.35:
                    px, py = random.integers(4, wide - 4), 2
                    points = [(px, py)]
                    while py < 28:
                        px, py = px + random.integers(-5, 6), py + random.integers(4, 9)
                        points.append((min(max(px, 2), wide - 3), min(py, 29)))
                    c.path(points, colors[0])
                for _ in range(random.integers(3, 12)):
                    c.dot(random.integers(3, wide - 3), random.integers(3, 29), colors[random.integers(1, 4)])
                ground.patch(c, x, y)
            x += wide
    ground.scatter(420, tuft(ground, [(56, 66, 54), (48, 58, 50), (66, 74, 56)]))
    ground.scatter(170, pebble(ground, ramp(0x5C5866), 3))

    def bone(x, y, random):
        c = Canvas(16, 12)
        angle = random.uniform(0, 3.1)
        dx, dy = math.cos(angle) * 4.6, math.sin(angle) * 3.6
        c.limb(8 - dx, 6 - dy, 8 + dx, 6 + dy, 0.9, 0.9, ramp(0x9A917E))
        for side in (-1, 1):
            c.blob(8 + dx * side, 6 + dy * side, 1.5, 1.4, ramp(0x9A917E))
        ground.patch(c.outline((20, 18, 26)), x, y)

    ground.scatter(40, bone)
    ground.save("ground_barrows")


def fell_ground():
    ground = Ground([(74, 88, 112), (88, 103, 128), (104, 119, 143), (118, 133, 156), (130, 145, 167)], 37)
    rock = noise(SIZE, 4, 61, 4)
    bare = rock < 0.24
    ground.pixels[bare] = layered([(52, 56, 74), (60, 64, 82), (68, 72, 90)], noise(SIZE, 12, 62, 3))[bare]
    edge = (rock >= 0.24) & (rock < 0.262)
    ground.pixels[edge] = (150, 166, 188)

    def drift(x, y, random):
        long = random.integers(8, 26)
        for step in range(long):
            lift = int(round(math.sin(step / long * math.pi) * 2))
            ground.spot(x + step, y - lift, (146, 161, 183))
            ground.spot(x + step, y - lift + 1, (96, 111, 137))

    ground.scatter(230, drift)
    ground.scatter(110, pebble(ground, ramp(0x5E6480), 3.4))

    def glint(x, y, random):
        ground.spot(x, y, (196, 212, 232))

    ground.scatter(500, glint)
    ground.scatter(120, tuft(ground, [(84, 84, 92), (98, 96, 96)]))
    ground.save("ground_fell")


# What stands around. The lower end of a picture is where it stands.

def finish(c, shadow, name):
    c.outline()
    c.shadow(*shadow, alpha=110)
    save(name, c)


def pine(name, needles, bark, snow=None, tall=96, seed=1):
    random = np.random.default_rng(seed)
    c = Canvas(64, tall)
    foot = tall - 6
    c.limb(32, foot, 32, foot - 22, 3.8, 2.8, ramp(bark))
    colors = ramp(needles, 6)
    layers = 6
    for layer in range(layers):
        part = layer / (layers - 1)
        y = foot - 12 - part * (tall - 42)
        wide = 27 - part * 20
        high = 26 - part * 6
        points = [(32, y - high)]
        teeth = 7 - layer // 2
        for tooth in range(teeth + 1):
            x = 32 + wide - 2 * wide * tooth / teeth
            points.append((x, y + random.uniform(-1, 2)))
            if tooth < teeth:
                points.append((x - wide / teeth, y - 3 - random.uniform(0, 2)))
        c.poly(points, colors, 0.02 + part * 0.08, slope=(-0.6, -0.55))
        if snow:
            top = [(32, y - high)]
            for tooth in range(5):
                x = 32 + wide * 0.5 - wide * 1.1 * tooth / 4
                top.append((x, y - high * (0.46 - 0.16 * (tooth % 2))))
            c.poly(top, ramp(snow), 0.05)
    finish(c, (32, foot, 17, 4.4), name)


def bare_tree(name, bark, seed, snow=None):
    random = np.random.default_rng(seed)
    c = Canvas(72, 80)
    colors = ramp(bark, 6)

    def branch(x, y, angle, length, thick):
        nx, ny = x + math.cos(angle) * length, y - math.sin(angle) * length
        c.limb(x, y, nx, ny, thick, thick * 0.66, colors)
        if snow and thick < 2.4 and thick > 1:
            c.line(x, y - thick, nx, ny - thick * 0.66, snow)
        if thick > 1.1:
            for side in (-1, 1):
                branch(nx, ny, angle + side * random.uniform(0.35, 0.75), length * random.uniform(0.62, 0.8), thick * 0.62)

    branch(36, 74, math.pi / 2 + 0.06, 22, 5)
    c.limb(36, 72, 28, 75, 3, 1.4, colors)
    c.limb(36, 72, 45, 75, 3, 1.4, colors)
    finish(c, (36, 75, 14, 3.4), name)


def boulder(name, rock, cover, wide=48, tall=36, seed=1):
    random = np.random.default_rng(seed)
    c = Canvas(wide, tall)
    colors = ramp(rock, 6)
    m = wide / 2
    points = []
    for number in range(9):
        angle = number * 2 * math.pi / 9 + 0.2
        reach = random.uniform(0.82, 1)
        points.append((m + math.cos(angle) * (m - 4) * reach, tall / 2 - 1 + math.sin(angle) * (tall / 2 - 4) * reach))
    c.poly(points, colors)
    c.poly([points[5], points[6], points[7], (m + 2, tall * 0.4), (m - 6, tall * 0.42)], colors, 0.22)
    c.path([(m + 4, tall * 0.42), (m + 7, tall * 0.6), (m + 4, tall * 0.8)], colors[0])
    if cover:
        for _ in range(7):
            x, y = m + random.uniform(-m * 0.55, m * 0.5), tall * 0.27 + random.uniform(-2, 3)
            c.blob(x, y, random.uniform(3, 6), random.uniform(1.8, 3), ramp(cover))
    finish(c, (m, tall - 5, m - 3, 4), name)


def runestone(name, rock, light, cover):
    c = Canvas(40, 60)
    colors = ramp(rock, 6)
    c.poly([(8, 54), (6, 22), (11, 9), (20, 4), (29, 8), (34, 24), (32, 54)], colors)
    # A worm that bites its tail, and runes inside of it
    for angle in range(-60, 280, 5):
        x, y = math.cos(math.radians(angle)), math.sin(math.radians(angle))
        c.dot(20 + x * 9.6, 24 + y * 13, light)
        c.dot(20 + x * 8.8, 24 + y * 12.2, light)
    for y in (18, 25, 32):
        c.line(18, y - 3, 18, y + 2, light)
        c.line(18, y - 3, 21, y - 1, light)
        c.line(22, y + 2, 23, y - 2, light)
    for x in (9, 14, 27):
        c.blob(x, 53, 5, 2.6, ramp(cover))
    c.outline()
    c.shadow(20, 55, 17, 3.6, alpha=110)
    save(name, c)


def small_things():
    c = Canvas(28, 22)
    for x, y, r in [(9, 12, 5.4), (18, 9, 6.4), (22, 15, 3.6)]:
        c.limb(x, y, x, 18, 1.5, 1.7, ramp(0xD8CDB8))
        c.blob(x, y - 1, r, r * 0.66, ramp(0xA8403C))
        c.dots([(x - 2, y - 2), (x + 2, y - 1), (x, y - 3)], (236, 220, 200))
    finish(c, (15, 18.6, 11, 2), "mushrooms")

    c = Canvas(36, 24)
    for side in range(-3, 4):
        lean = side * 4.6
        c.path([(18, 20), (18 + lean * 0.6, 12 + abs(side)), (18 + lean, 7 + abs(side) * 2.6)], (60, 92, 52))
        for step in range(5):
            x, y = 18 + lean * step / 4.4, 20 - step * (3.2 - abs(side) * 0.55)
            c.dots([(x - 1, y), (x + 1, y - 1)], (82, 120, 62))
    save("fern", c.outline())

    c = Canvas(40, 30)
    wood = ramp(0x5E4836)
    c.poly([(9, 11), (31, 11), (34, 25), (27, 24), (20, 26), (13, 24), (5, 25)], wood)
    c.blob(20, 11, 11, 4.4, ramp(0xA8845C))
    c.blob(20, 11, 7, 2.6, [ramp(0xA8845C)[1]] * 2)
    c.blob(20, 11, 5.4, 1.9, [ramp(0xA8845C)[3]] * 2)
    c.blob(10, 21, 4, 2.6, ramp(0x4E7A3E))
    finish(c, (20, 25, 16, 3), "stump")

    c = Canvas(32, 40)
    stone = ramp(0x5E606E, 6)
    c.poly([(6, 35), (6, 14), (9, 7), (16, 4), (23, 7), (26, 14), (26, 35)], stone)
    c.line(16, 11, 16, 23, stone[1])
    c.line(11, 15, 21, 15, stone[1])
    c.path([(24, 20), (20, 25), (22, 30)], stone[0])
    c.blob(9, 34, 4.6, 2.2, ramp(0x4C5E48))
    finish(c, (16, 35, 13, 2.8), "grave")

    c = Canvas(40, 72)
    for y, wide in [(60, 15), (54, 12)]:
        c.poly([(20 - wide, y), (20 + wide, y), (20 + wide, y + 7), (20 - wide, y + 7)], stone)
    c.poly([(11, 54), (11, 14), (15, 10), (18, 15), (23, 8), (29, 12), (29, 54)], stone)
    for x in (15, 20, 25):
        c.line(x, 17, x, 53, stone[1])
        c.line(x + 1, 17, x + 1, 53, stone[4])
    for y in (28, 41):
        c.line(11, y, 28, y, stone[0])
    finish(c, (20, 66, 17, 3.6), "pillar")

    c = Canvas(36, 26)
    bone = ramp(0xB8AE98)
    for x, y in [(10, 17), (25, 17), (18, 18), (17, 9)]:
        c.blob(x, y, 5.6, 5, bone)
        c.blob(x + 1, y + 4, 3.4, 2.2, bone, light=-0.05)
        c.dots([(x - 1, y), (x, y), (x + 3, y), (x + 4, y), (x - 1, y + 1), (x + 3, y + 1)], (34, 26, 36))
    finish(c, (18, 22, 15, 2.6), "skulls")

    c = Canvas(28, 30)
    for x, tall in [(8, 9), (14, 15), (20, 7)]:
        c.limb(x, 25, x, 25 - tall, 2, 1.9, ramp(0xD8CDB0))
        c.poly([(x - 1.6, 23 - tall), (x, 17.6 - tall), (x + 1.6, 23 - tall)], [(255, 226, 150)] * 2)
    c.outline().glow((255, 190, 100), 4, 90)
    c.shadow(14, 26, 10, 2)
    save("candles", c)

    c = Canvas(44, 40)
    ice = ramp(0x7FB2E8, 6)
    for x, tall, wide, lean in [(12, 18, 5, -3), (30, 20, 5.4, 4), (21, 31, 7, 0)]:
        c.poly([(x - wide, 34), (x - wide * 0.7 + lean, 36 - tall * 0.8), (x + lean, 35 - tall), (x + wide * 0.8 + lean, 36 - tall * 0.7), (x + wide, 34)], ice, 0.05)
        c.line(x + lean, 36 - tall, x, 33, ice[5])
    c.blob(22, 35, 17, 3.4, ramp(0xC8D6E8))
    finish(c, (22, 36, 19, 3), "ice")

    c = Canvas(64, 44)
    for x, tall in [(12, 18), (24, 27), (36, 29), (48, 22)]:
        for step in range(12):
            angle = step / 11 * 1.9
            c.blob(x + math.sin(angle) * 7, 38 - tall + (1 - math.cos(angle)) * 3 + step * tall / 13, 1.7, 1.7, bone)
    c.limb(5, 37, 59, 36, 2.2, 2.2, bone)
    c.blob(32, 39, 26, 3, ramp(0xC8D6E8))
    finish(c, (32, 39, 28, 3), "ribs")


def wall():
    """The side of a barrow: large stones, and earth on top of them."""
    c = Canvas(96, 72)
    random = np.random.default_rng(6)
    c.fill(c.y > 0, (17, 15, 22))
    stone = [ramp(it, 6) for it in (0x4E4C5A, 0x474553, 0x56545F)]
    for row, (y, tall) in enumerate([(26, 15), (41, 15), (56, 15)]):
        x = -(row % 2) * 12
        while x < 96:
            wide = [24, 24, 24, 24][random.integers(0, 4)]
            colors = stone[random.integers(0, 3)]
            for left in (x, x + 96) if x < 0 else (x,):
                c.poly([(left + 1, y + 2), (left + 3, y), (left + wide - 3, y), (left + wide - 1, y + 3), (left + wide - 1, y + tall - 1), (left + 1, y + tall - 1)], colors, -0.02 * row)
                c.line(left + 3, y, left + wide - 4, y, colors[4])
            x += wide
    for x in range(-6, 102, 7):
        high = 8 + 4 * math.sin(x / 96 * 4 * math.pi)
        c.blob(x, 22 - high * 0.3, 9, 9, ramp(0x39403A))
    c.fill((c.y < 18) & (c.y > 0), (24, 27, 28))
    for _ in range(60):
        x, y = random.integers(0, 96), random.integers(2, 26)
        c.line(x, y, x, y - 2, (62, 72, 58))
    c.fill(c.y > 69, (17, 15, 22))
    save("wall", c)


def vignette():
    c = Canvas(320, 180)
    u, v = (c.x - 160) / 160, (c.y - 90) / 90
    far = np.sqrt(u * u * 0.8 + v * v * 0.85)
    y, x = np.mgrid[0:180, 0:320]
    grain = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]])[y % 4, x % 4] / 16
    alpha = np.clip((far - 0.62) * 1.5, 0, 0.78)
    steps = np.floor(alpha * 12 + grain) / 12
    c.pixels[..., :3] = (6, 6, 14)
    c.pixels[..., 3] = (np.clip(steps, 0, 0.8) * 255).astype(np.uint8)
    save("vignette", c)


# Helheim: wet black stone and ash, which stays darker than all who walk on it.

def hel_ground():
    ground = Ground([(17, 16, 24), (20, 18, 28), (23, 21, 32), (26, 23, 36), (29, 26, 40)], 71)
    wet = noise(SIZE, 5, 72, 3)
    ground.pixels[wet < 0.28] = layered([(13, 14, 23), (16, 17, 28)], noise(SIZE, 11, 73, 2))[wet < 0.28]
    ground.pixels[(wet >= 0.28) & (wet < 0.288)] = (25, 24, 38)

    def ash(x, y, random):
        color = [(40, 37, 50), (34, 31, 46), (46, 43, 56)][random.integers(0, 3)]
        ground.spot(x, y, color)
        if random.random() < 0.4:
            ground.spot(x + 1, y, color)

    ground.scatter(1100, ash)
    ground.scatter(150, pebble(ground, ramp(0x34303F), 3))

    def crack(x, y, random):
        angle = random.uniform(0, 6.3)
        for step in range(random.integers(14, 44)):
            angle += random.uniform(-0.6, 0.6)
            x, y = x + math.cos(angle) * 1.2, y + math.sin(angle) * 1.2
            ground.spot(x, y, (9, 9, 15))
            ground.spot(x, y + 1, (34, 31, 46))
            if 6 < step < 16:
                ground.spot(x, y, (34, 76, 62))

    ground.scatter(26, crack)
    ground.save("ground_helheim")


def thorn_tree():
    random = np.random.default_rng(8)
    c = Canvas(72, 80)
    colors = ramp(0x201C2A, 6)

    def branch(x, y, angle, length, thick):
        nx, ny = x + math.cos(angle) * length, y - math.sin(angle) * length
        c.limb(x, y, nx, ny, thick, thick * 0.66, colors)
        for part in (0.35, 0.75):
            side = 1 if random.random() < 0.5 else -1
            px, py = x + (nx - x) * part, y + (ny - y) * part
            tx = px + math.cos(angle + side * 1.3) * (thick + 3)
            ty = py - math.sin(angle + side * 1.3) * (thick + 3)
            c.poly([(px - 1.4, py), (tx, ty), (px + 1.4, py)], colors, 0.12)
        if thick > 1.1:
            for side in (-1, 1):
                branch(nx, ny, angle + side * random.uniform(0.4, 0.85), length * random.uniform(0.62, 0.8), thick * 0.6)

    branch(36, 74, math.pi / 2 - 0.1, 22, 5.4)
    c.limb(36, 72, 26, 75, 3, 1.2, colors)
    c.limb(36, 72, 46, 75, 3, 1.2, colors)
    c.path([(35, 70), (37, 62), (35, 56)], colors[0])
    c.outline()
    for x, y in [(14, 22), (58, 30), (44, 10), (22, 44), (55, 52)]:
        c.dot(x, y, (190, 255, 205))
        c.dots([(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)], (70, 180, 120), 150)
    c.shadow(36, 75, 14, 3.4, alpha=110)
    save("thorn_tree", c)


def bone(c, x0, y0, x1, y1, colors):
    c.limb(x0, y0, x1, y1, 1.0, 1.0, colors)
    for x, y in [(x0, y0), (x1, y1)]:
        c.blob(x, y, 1.6, 1.5, colors)


def hel_rock():
    c = Canvas(52, 38)
    colors = ramp(0x3C3850, 6)
    c.poly([(4, 30), (6, 16), (15, 8), (24, 4), (35, 9), (46, 17), (48, 30), (38, 35), (14, 35)], colors)
    c.poly([(15, 8), (24, 4), (35, 9), (27, 15), (17, 15)], colors, 0.24)
    c.path([(30, 14), (34, 22), (31, 30)], colors[0])
    old = ramp(0x8E9A8C)
    # A skull that looks out of the rock, and ribs
    c.blob(18, 22, 5, 4.6, old)
    c.blob(19, 26, 3.2, 2.2, old, light=-0.05)
    c.dots([(16, 21), (17, 21), (16, 22), (17, 22), (20, 21), (21, 21), (20, 22), (21, 22), (19, 24)], (20, 16, 30))
    c.limb(31, 20, 42, 23, 0.9, 0.9, old)
    for x in (32, 36, 40):
        c.path([(x, 20), (x + 2, 23), (x + 2, 26), (x, 29)], old[3])
    bone(c, 7, 33, 15, 31, old)
    finish(c, (26, 33, 23, 4), "hel_rock")


def soul_stone():
    c = Canvas(40, 60)
    colors = ramp(0x3A364E, 6)
    c.poly([(7, 54), (9, 30), (7, 16), (15, 8), (19, 2), (25, 9), (33, 13), (31, 30), (34, 54)], colors)
    c.poly([(15, 8), (19, 2), (25, 9), (20, 13)], colors, 0.25)
    c.path([(29, 17), (25, 22), (28, 27)], colors[0])
    light = (110, 240, 160)
    # Runes, one below the other
    for y, strokes in [(18, [(-3, 3), (3, -1), (-3, 1)]), (29, [(3, -3), (-3, 0), (3, 3)]), (40, [(-3, -3), (3, 3), (3, -3), (-3, 3)])]:
        c.line(20, y - 4, 20, y + 4, light)
        c.path([(20 + dx, y + dy) for dx, dy in strokes], light)
    for x, y, r in [(9, 53, 5), (30, 53, 5.4)]:
        c.blob(x, y, r, 2.6, ramp(0x4A3E68))
    c.outline()
    there = c.pixels[..., :3]
    lit = (there == light).all(axis=2)
    around = grow(lit) & ~lit & (c.pixels[..., 3] == 255)
    there[around] = (there[around].astype(int) + (40, 130, 90)) // 2
    c.shadow(20, 55, 17, 3.6, alpha=110)
    save("soul_stone", c)


def broken_gate():
    """One side of an arch that fell long ago."""
    c = Canvas(56, 72)
    stone = ramp(0x4A465C, 6)
    for y, wide in [(60, 15), (54, 12.6)]:
        c.poly([(20 - wide, y), (20 + wide, y), (20 + wide, y + 7), (20 - wide, y + 7)], stone)
    c.poly([(10, 54), (10, 24), (30, 24), (30, 54)], stone)
    for y in (33, 43):
        c.line(10, y, 29, y, stone[0])
        c.line(10, y + 1, 29, y + 1, stone[4])
    c.line(21, 25, 21, 32, stone[1])
    c.line(17, 44, 17, 53, stone[1])
    # Stones of the arch, each one turned a little more
    for number, angle in enumerate(range(180, 280, 22)):
        first, second = math.radians(angle), math.radians(angle + 20)
        points = [(36 + math.cos(a) * r, 26 + math.sin(a) * r * 1.0) for a, r in
                  [(first, 26), (second, 26), (second, 8), (first, 8)]]
        c.poly(points, stone, 0.12 - number * 0.05)
    c.poly([(36, 0.6), (45, 2), (42, 6), (48, 10), (40, 13), (42, 18), (36, 18)], stone, -0.08)
    c.path([(14, 26), (17, 31), (15, 37), (18, 42)], stone[0])
    light = (100, 220, 150)
    c.line(20, 36, 20, 41, light)
    c.path([(17, 37), (20, 39), (23, 37)], light)
    for x, y, r in [(12, 54, 4), (46, 64, 5), (38, 66, 3)]:
        c.poly([(x - r, y + 2), (x - r * 0.6, y - r * 0.8), (x + r * 0.7, y - r * 0.6), (x + r, y + 2)], stone, 0.05)
    finish(c, (22, 66, 20, 3.6), "broken_gate")


def bone_heap():
    c = Canvas(36, 26)
    old = ramp(0x8C948A)
    bone(c, 5, 19, 17, 13, old)
    bone(c, 30, 20, 19, 12, old)
    bone(c, 10, 11, 24, 18, old)
    for x, y in [(14, 17), (26, 19)]:
        c.blob(x, y, 4.6, 4.2, old)
        c.blob(x + 1, y + 3, 2.8, 1.8, old, light=-0.05)
        c.dots([(x - 1, y), (x - 1, y + 1), (x, y), (x + 2, y), (x + 3, y), (x + 2, y + 1)], (26, 20, 34))
    bone(c, 6, 22, 30, 23, old)
    finish(c, (18, 22, 15, 2.6), "bone_heap")


def ghost_lilies():
    c = Canvas(28, 22)
    stem = (58, 92, 100)
    for x, y, lean in [(8, 9, 1), (18, 5, -1), (21, 13, -2)]:
        c.path([(x + lean, 19), (x + lean * 0.6, (y + 19) / 2), (x, y + 2)], stem)
    for x in (6, 16, 24):
        c.poly([(x - 1, 20), (x - 4, 14), (x + 2, 18)], ramp(0x2E5A60), 0.05)
    c.outline()
    petal = ramp(0xA8ECC8, 6)
    for x, y in [(8, 9), (18, 5), (21, 13)]:
        flower = Canvas(28, 22)
        for dx, dy, tilt in [(-2.8, 0, 0.5), (2.8, 0, -0.5), (-1.6, -2.4, 1.1), (1.6, -2.4, -1.1)]:
            flower.blob(x + dx, y + dy, 2.3, 1.3, petal, tilt=tilt, light=0.1)
        flower.outline((30, 70, 70))
        flower.dots([(x, y), (x, y - 1)], (255, 240, 150))
        c.over(flower)
    c.glow((100, 240, 170), 3, 75)
    c.shadow(14, 19, 10, 2)
    save("ghost_lilies", c)


def dead_realm():
    hel_ground()
    thorn_tree()
    soul_stone()
    hel_rock()
    broken_gate()
    bone_heap()
    ghost_lilies()


def draw():
    dead_realm()
    forest_ground()
    barrow_ground()
    fell_ground()
    pine("pine", 0x2F5A44, 0x4A3A32, seed=2)
    pine("old_pine", 0x3A5A3A, 0x4A3A32, tall=112, seed=5)
    pine("snow_pine", 0x3A5A68, 0x4A4248, snow=0xD4E2F0, seed=3)
    bare_tree("dead_tree", 0x54464A, 4)
    bare_tree("frozen_tree", 0x5A5468, 9, snow=(206, 220, 238))
    boulder("boulder", 0x5E6470, 0x4E7A3E)
    boulder("barrow_stone", 0x565264, 0x4A5648, 44, 34, 4)
    boulder("snow_rock", 0x5E6A88, 0xD4E2F0, 52, 38, 7)
    runestone("runestone", 0x5E6470, (120, 220, 200), 0x4E7A3E)
    runestone("dark_runestone", 0x504E5E, (200, 130, 230), 0x4C5E48)
    runestone("snow_runestone", 0x5E6A88, (150, 210, 255), 0xD4E2F0)
    small_things()
    wall()
    vignette()
