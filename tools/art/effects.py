"""What flies, burns, glitters or lies on the ground."""

import math

import numpy as np

from .items import GOLD, ICE, STEEL, WOOD, flask, rune
from .kit import Canvas, ramp, save

WHITE = [(150, 150, 160), (190, 190, 200), (224, 224, 232), (250, 250, 255)]


def once(count, speed):
    return dict(frames=[0, count - 1], speed=speed, repeat=False)


def around(angle):
    return math.cos(math.radians(angle)), math.sin(math.radians(angle))


def puff():
    """A cloud that the game gives a color."""
    frames = []
    for step in range(6):
        c = Canvas(24, 24)
        far = 2 + step * 1.7
        size = [6, 5.6, 4.6, 3.4, 2.3, 1.2][step]
        for number in range(7):
            x, y = around(number * 360 / 7 + step * 9)
            c.blob(12 + x * far, 12 + y * far - step * 0.5, size, size, WHITE)
        if step < 2:
            c.blob(12, 12, 6 - step, 6 - step, WHITE, light=0.2)
        frames.append(c)
    save("puff", frames, vanish=once(6, 16))


def circle(size, thick, color, dots=0, alpha=255):
    c = Canvas(size, size)
    m = size / 2
    far = np.hypot(c.x - m, c.y - m)
    for step in range(3):
        mask = (far < m - 1 - step * thick) & (far > m - 1 - (step + 1) * thick)
        c.fill(mask, color, int(alpha * [1, 0.45, 0.18][step]))
    for number in range(dots):
        x, y = around(number * 360 / dots)
        c.blob(m + x * (m - 5), m + y * (m - 5), 2, 2, [color] * 2)
    return c


def blade(c, cx, cy, radius, start, end, width, colors):
    """A bright crescent that is thickest in its middle."""
    angle = np.degrees(np.arctan2(c.y - cy, c.x - cx)) % 360
    far = np.hypot(c.x - cx, c.y - cy)
    start %= 360
    along = (angle - start) % 360 / (end if end else 1)
    thick = width * np.sin(np.clip(along, 0, 1) * math.pi) ** 0.7
    mask = (along <= 1) & (far <= radius) & (far >= radius - thick)
    part = np.clip((far - (radius - thick)) / np.maximum(thick, 0.01), 0, 0.999)
    c.shaded(mask, part, colors)


def sweep():
    colors = [(70, 84, 120), (120, 142, 184), (196, 214, 238), (250, 252, 255)]
    frames = []
    for step in range(5):
        c = Canvas(80, 44)
        if step < 4:
            # A half circle that is stretched to the side.
            u, v = (c.x - 1) / 78, (c.y - 22) / 21.5
            far, angle = np.hypot(u, v), np.degrees(np.arctan2(v, u))
            first, last = [(-88, -20), (-84, 62), (-40, 86), (24, 88)][step]
            along = np.clip((angle - first) / (last - first), 0, 1)
            thick = [0.3, 0.42, 0.3, 0.14][step] * np.sin(along * math.pi) ** 0.6
            mask = (angle > first) & (angle < last) & (far <= 1) & (far >= 1 - thick)
            part = np.clip((far - (1 - thick)) / np.maximum(thick, 0.01), 0, 0.999)
            c.shaded(mask, part, colors)
        frames.append(c)
    save("sweep", frames, swing=once(5, 22))
    red = [(110, 24, 44), (190, 44, 62), (240, 120, 110), (255, 232, 214)]
    frames = []
    for step in range(5):
        c = Canvas(96, 96)
        if step < 4:
            blade(c, 48, 48, 45, step * 80, [150, 230, 200, 110][step], [15, 18, 12, 5][step], red)
        frames.append(c)
    save("tyrfing", frames, swing=once(5, 20))


def lightning(name, colors, width, seed):
    random = np.random.default_rng(seed)
    frames = []
    for step in range(4):
        c = Canvas(48, 160)
        x, places = 24 + random.integers(-8, 9), []
        for y in range(0, 153, 8):
            places.append((x, y))
            x += random.integers(-7, 8)
            x = 24 + (x - 24) * (0.94 if y < 110 else 0.5)
        places[-1] = (24, 152)
        thick = width * [1, 0.75, 0.45, 0.2][step]
        for first, second in zip(places, places[1:]):
            c.limb(*first, *second, thick + 2, thick + 2, [colors[0]] * 2)
        for first, second in zip(places, places[1:]):
            c.limb(*first, *second, thick + 0.8, thick + 0.8, [colors[1]] * 2)
        for first, second in zip(places, places[1:]):
            c.limb(*first, *second, max(thick - 0.2, 0.5), max(thick - 0.2, 0.5), [colors[2]] * 2)
        if step < 3:
            for branch in range(3):
                x, y = places[4 + branch * 4]
                side = 1 if branch % 2 else -1
                c.path([(x, y), (x + side * 7, y + 8), (x + side * 9, y + 17)], colors[1])
            c.blob(24, 152, 11 - step * 3, 5 - step, [colors[1], colors[2]])
        frames.append(c)
    save(name, frames, strike=once(4, 16))


def fire():
    frames = []
    for step in range(4):
        c = Canvas(32, 32)
        far = np.hypot(c.x - 16, (c.y - 16))
        c.fill(far < 15.4, (70, 24, 20), 120)
        c.fill(far < 12.4, (150, 50, 24), 150)
        for number in range(9):
            x, y = around(number * 137)
            reach = 3 + (number * 5 % 9)
            px, py = 16 + x * reach, 18 + y * reach * 0.86
            tall = 4 + (number + step) % 4 * 1.6
            for size, color in [(2.7, (222, 88, 32)), (1.7, (250, 168, 52)), (0.8, (255, 240, 170))]:
                c.poly([(px - size, py), (px + (step % 2 - 0.5), py - tall * size / 2.4), (px + size, py), (px, py + size)], [color] * 2)
        frames.append(c)
    save("fire", frames, burn=dict(frames=[0, 3], speed=9))


def wreaths():
    for name, leaf, light, alpha in [("nettle", 0x5E9A3C, (110, 180, 70), 46), ("hel", 0x5AA08E, (90, 220, 180), 60)]:
        c = Canvas(128, 128)
        far = np.hypot(c.x - 64, c.y - 64)
        colors = ramp(leaf)
        random = np.random.default_rng(5)
        for number in range(44):
            angle = number * 360 / 44
            x, y = around(angle)
            reach = 55 + random.integers(-2, 3)
            c.blob(64 + x * reach, 64 + y * reach, 6, 2.9, colors, tilt=math.radians(angle + 62))
        for number in range(11):
            x, y = around(number * 360 / 11 + 8)
            c.blob(64 + x * 53, 64 + y * 53, 2, 2, ramp(0xD8607A if name == "nettle" else 0xB8FFE0))
        c.outline()
        empty = c.pixels[..., 3] == 0
        c.fill(empty & (far < 52), light, alpha // 2)
        c.fill(empty & (far < 52) & ((far // 9) % 2 == 0), light, alpha)
        save(name, c)


def flying():
    c = Canvas(20, 9)
    c.line(2, 4, 15, 4, WOOD[4])
    c.poly([(13, 1), (19.6, 4.5), (13, 8)], STEEL, 0.25)
    c.poly([(0, 1), (5, 4), (0, 8), (1.6, 4.5)], ramp(0xD8605A), 0.2)
    save("arrow", c.outline())

    c = Canvas(24, 11)
    c.limb(3, 5.5, 18, 5.5, 1.2, 2.2, ramp(0xFFE48A), 0.3)
    c.poly([(16, 1), (23.6, 5.5), (16, 10)], ramp(0xFFF2B8), 0.3)
    save("light_arrow", c.glow((255, 200, 90), 2, 130))

    for name, steel in [("axe", STEEL), ("oath", ramp(0xF0685A))]:
        c = Canvas(28, 28)
        c.limb(8, 23, 16, 6, 1.4, 1.4, WOOD)
        c.poly([(13, 5), (22, 4), (24, 15), (17, 13), (12, 12)], steel, 0.05)
        c.poly([(11, 6), (5, 8), (6, 14), (10, 13)], steel, -0.05)
        c.outline()
        save(name, c if name == "axe" else c.glow((255, 110, 80), 2, 130))

    c = Canvas(18, 11)
    c.poly([(1, 5.5), (6, 1.4), (17, 5.5), (6, 9.6)], ICE, 0.12)
    c.line(4, 5, 14, 5, (244, 250, 255))
    save("shard", c.outline((40, 70, 130)))

    c = Canvas(20, 20)
    flask(c)
    save("flask", c.outline())

    for name, light, size in [("stone", (110, 235, 225), 1.5), ("elder_stone", (196, 150, 255), 1.9)]:
        c = Canvas(22, 22)
        rune(c, 10.6, 11, size, light)
        save(name, c.outline().glow(light, 3, 120))

    # What mobs shoot is red, or has a dark core, so that nobody takes it for a gem.
    c = Canvas(16, 16)
    c.poly([(3, 5), (8, 2), (13.6, 5), (14, 11), (9, 14), (3, 12)], ramp(0x8C8276))
    c.line(6, 5, 9, 8, (60, 54, 56))
    save("rock", c.outline().glow((230, 120, 70), 2, 120))

    c = Canvas(20, 20)
    c.blob(10, 10, 6.4, 6.4, ramp(0xD84A6A), light=0.05)
    c.blob(10, 10, 3.4, 3.4, ramp(0xFFD0C0), light=0.25)
    save("ember", c.outline((70, 14, 44)).glow((255, 90, 110), 3, 120))

    c = Canvas(24, 11)
    c.line(2, 5, 17, 5, ramp(0xCFC6AE)[3])
    c.poly([(15, 2), (23, 5.5), (15, 9)], ramp(0xCFC6AE), 0.2)
    save("bone_arrow", c.outline().glow((230, 80, 90), 2, 130))

    c = Canvas(34, 14)
    c.poly([(2, 7), (8, 3), (24, 2.6), (32, 7), (24, 11.4), (8, 11)], ramp(0x9FD8C0), 0.05)
    c.line(6, 7, 28, 7, (236, 255, 244))
    save("soul_blade", c.outline((22, 50, 60)).glow((255, 90, 130), 2, 130))

    c = Canvas(20, 16)
    c.blob(12, 8, 5.6, 5.4, ramp(0xB6D83C), light=0.05)
    c.poly([(9, 4), (1, 8), (9, 12)], ramp(0xB6D83C), -0.05)
    c.blob(13, 7, 2, 1.8, ramp(0xF4FFB0), light=0.2)
    save("venom", c.outline((60, 40, 20)).glow((255, 120, 60), 2, 110))

    c = Canvas(20, 20)
    for angle in range(0, 360, 45):
        x, y = around(angle)
        c.limb(10, 10, 10 + x * 7.4, 10 + y * 7.4, 1.8, 0.7, ramp(0x7A9AF0), 0.05)
    c.blob(10, 10, 3.4, 3.4, ramp(0xFFD8E8), light=0.2)
    save("ice_star", c.outline((40, 30, 90)).glow((255, 100, 150), 2, 120))


def dead_realm():
    """What flies and burns in Helheim, and what Hel throws."""
    c = Canvas(20, 20)
    bone = ramp(0x98E8BC, 6)
    c.poly([(9, 5), (0.6, 8), (5, 10), (1, 14), (10, 15)], ramp(0x3CA878), 0.05)
    c.blob(11.4, 9, 5.6, 5.2, bone, light=0.05)
    c.poly([(9, 12), (15.6, 12), (14, 16), (10.4, 16)], bone, -0.02)
    dark = (16, 40, 44)
    c.dots([(10, 9), (11, 9), (10, 10), (11, 10), (14, 9), (15, 9), (14, 10), (15, 10), (13, 12)], dark)
    c.dots([(11, 14), (13, 14)], dark)
    save("soul_bolt", c.outline((20, 60, 56)).glow((100, 255, 160), 3, 130))

    c = Canvas(34, 14)
    c.poly([(2, 7), (9, 3.4), (22, 2.6), (32.4, 7), (22, 11.4), (9, 10.6)], ramp(0x8A58D8, 6), 0.05)
    c.poly([(8, 7), (16, 4.6), (30, 7), (16, 9.4)], ramp(0x80E8B0), 0.15)
    c.line(9, 7, 27, 7, (236, 255, 244))
    save("hel_shard", c.outline((30, 16, 60)).glow((110, 240, 170), 2, 140))

    ghost_fire()
    rage()
    soul_lantern()


def ghost_fire():
    frames = []
    for step in range(4):
        c = Canvas(32, 32)
        far = np.hypot(c.x - 16, (c.y - 16))
        c.fill(far < 15.4, (18, 58, 52), 120)
        c.fill(far < 12.4, (30, 104, 82), 150)
        for number in range(9):
            x, y = around(number * 137)
            reach = 3 + (number * 5 % 9)
            px, py = 16 + x * reach, 18 + y * reach * 0.86
            tall = 4 + (number + step) % 4 * 1.6
            for size, color in [(2.7, (56, 176, 128)), (1.7, (124, 232, 172)), (0.8, (224, 255, 236))]:
                c.poly([(px - size, py), (px + (step % 2 - 0.5), py - tall * size / 2.4), (px + size, py), (px, py + size)], [color] * 2)
        frames.append(c)
    save("ghost_fire", frames, burn=dict(frames=[0, 3], speed=9))


def rage():
    """A ring of flames on the ground around the hero, so the far ones are drawn first."""
    frames = []
    for step in range(4):
        c = Canvas(48, 48)
        u, v = (c.x - 24) / 21, (c.y - 29) / 13
        far = np.hypot(u, v)
        c.fill((far < 1.05) & (far > 0.66), (150, 30, 24), 90)
        c.fill((far < 0.95) & (far > 0.76), (220, 74, 28), 160)
        places = sorted((around(number * 360 / 16 + 6) + (number,) for number in range(16)), key=lambda it: it[1])
        for x, y, number in places:
            px, py = 24 + x * 18, 29 + y * 11
            beat = (number + step) % 4
            tall = [6, 9, 11.4, 8][beat] * (1 + y * 0.12)
            lean = [-1.2, 0, 1.4, 0.4][(beat + number) % 4]
            for size, color in [(1, (168, 34, 30)), (0.68, (238, 96, 30)), (0.36, (255, 196, 70))]:
                c.poly([(px - 3.4 * size, py), (px - 1.8 * size, py - tall * size * 0.45), (px + lean, py - tall * size),
                        (px + 2.2 * size, py - tall * size * 0.4), (px + 3.4 * size, py), (px, py + 2.4 * size)], [color] * 2)
            if beat == 2:
                c.dot(px + lean, py - tall - 3, (255, 160, 60))
        frames.append(c)
    save("rage", frames, burn=dict(frames=[0, 3], speed=10))


def soul_lantern():
    frames = []
    wood, iron = ramp(0x6A5878), ramp(0x8A84A8)
    for step in range(3):
        c = Canvas(24, 36)
        # A crooked post with an arm that the lantern hangs from
        c.limb(6, 33.4, 8, 22, 1.8, 1.5, wood)
        c.limb(8, 22, 5.4, 13, 1.5, 1.3, wood)
        c.limb(5.4, 13, 8, 4.4, 1.3, 1.2, wood)
        c.limb(8, 4.4, 15, 3, 1.2, 0.9, wood)
        c.limb(3.4, 33.6, 10, 33.4, 1.4, 1.4, wood)
        c.line(15, 3, 15, 8, iron[3])
        c.poly([(10.6, 12), (19.4, 12), (18.4, 22), (11.6, 22)], ramp(0x1E6E58), 0.05)
        c.poly([(9.6, 12.4), (15, 7), (20.4, 12.4)], iron, 0.02)
        c.limb(11.6, 22.4, 18.4, 22.4, 1.1, 1.1, iron)
        # The soul: a little face that rises and sinks
        y = 16.4 + [0, -0.8, 0][step]
        c.blob(15, y, 2.8, 3, SOUL_GREEN, light=0.2)
        c.poly([(13, y + 1), (15 + step - 1, y + 5.6), (17, y + 1)], SOUL_GREEN, 0.1)
        c.dots([(14, y), (16, y)], (16, 60, 50))
        for x in (11, 19):
            c.line(x, 13, x - (0.6 if x > 15 else -0.6), 21, iron[2])
        c.outline().glow((110, 255, 170), 3 + step % 2, 100)
        frames.append(c)
    frames.append(frames[0].white())
    for c in frames:
        c.shadow(9, 34, 7, 1.6)
    save("soul_lantern", frames, walk=dict(frames=[0, 2], speed=6), hit=dict(frames=[3, 3], speed=1))


SOUL_GREEN = ramp(0x70F0A8)


def pickups():
    frames = []
    for color, size in [(0x4FA0E8, 0), (0x58C860, 1), (0xE05058, 2), (0xE0A8FF, 3)]:
        c = Canvas(16, 16)
        w, h = 3 + size * 0.7, 4.4 + size * 0.8
        c.poly([(8, 8 - h), (8 + w, 8 - h * 0.2), (8, 8 + h), (8 - w, 8 - h * 0.2)], ramp(color), 0.1)
        c.line(8 - w * 0.4, 8 - h * 0.3, 8, 8 - h * 0.7, (240, 248, 255))
        c.outline()
        frames.append(c.glow(ramp(color)[3], 2, 90))
    save("gem", frames)

    frames = []
    for width in (4.6, 3.2, 1.2, 3.2):
        c = Canvas(14, 14)
        c.blob(7, 7, width, 4.8, GOLD, light=0.05)
        if width > 2:
            c.line(7, 4.6, 7, 9, GOLD[1])
        frames.append(c.outline())
    save("coin", frames, spin=dict(frames=[0, 3], speed=7))

    c = Canvas(20, 20)
    c.blob(10, 12.4, 6.8, 5.8, ramp(0x9A6238))
    c.poly([(6, 4), (14, 4), (12, 8), (8, 8)], ramp(0x9A6238), 0.1)
    c.line(7, 7.6, 13, 7.6, GOLD[3])
    c.blob(10, 12.6, 2.6, 2.6, GOLD, light=0.1)
    save("purse", c.outline().glow(GOLD[3], 2, 90))

    c = Canvas(20, 20)
    c.limb(5, 15, 9, 11, 1.4, 1.4, ramp(0xE8E0CC))
    c.blob(4.4, 16, 1.8, 1.6, ramp(0xE8E0CC))
    c.blob(12, 8.6, 6, 5, ramp(0xB05A34), tilt=-0.6, light=0.06)
    c.dots([(10, 6), (11, 5), (12, 5)], (244, 186, 130))
    save("food", c.outline().glow((255, 150, 110), 2, 90))

    def draw_magnet(c):
        c.path([(7, 13), (7, 8)], (255, 255, 255))
        c.path([(13, 13), (13, 8)], (255, 255, 255))
        c.path([(7, 8), (10, 5), (13, 8)], (255, 255, 255))

    def draw_frost(c):
        for angle in range(0, 180, 60):
            x, y = around(angle + 30)
            c.line(10 - x * 4.6, 10 - y * 4.6, 10 + x * 4.6, 10 + y * 4.6, (240, 250, 255))

    def draw_thunder(c):
        c.path([(12, 4), (8, 10), (12, 10), (8, 16)], (255, 252, 210))

    for name, color, paint in [("magnet", 0x8A5AC8, draw_magnet), ("frost", 0x4A84D8, draw_frost), ("thunder", 0xC89A3C, draw_thunder)]:
        c = Canvas(24, 24)
        inner = Canvas(20, 20)
        inner.poly([(4, 3), (13, 1.4), (17, 6), (16, 16), (8, 18.4), (3, 14)], ramp(color))
        paint(inner)
        inner.outline()
        c.over(inner, 2, 2)
        save(name, c.glow(ramp(color)[4], 3, 120))

    c = Canvas(32, 28)
    chest = ramp(0x8A5434)
    c.poly([(4, 13), (28, 13), (27, 24), (5, 24)], chest)
    c.poly([(4, 13), (5, 7), (9, 4), (23, 4), (27, 7), (28, 13)], chest, 0.1)
    for x in (8, 23):
        c.limb(x, 5, x, 23.4, 1.3, 1.3, GOLD)
    c.line(4, 13, 28, 13, (50, 28, 26))
    c.poly([(13, 10), (19, 10), (19, 17), (13, 17)], GOLD, 0.1)
    c.dots([(15.5, 13), (15.5, 14)], (60, 34, 24))
    c.outline()
    glow = c.glow((255, 214, 110), 4, 150)
    save("chest", glow)


def lanterns():
    for name, post, light in [("lantern", 0x5A4636, 0xFFB648), ("brazier", 0x565A68, 0x7FE0B0), ("ice_lantern", 0x6E86A8, 0x8FD0FF)]:
        frames = []
        for step in range(3):
            c = Canvas(24, 36)
            colors = ramp(post)
            c.limb(12, 33, 12, 15, 1.7, 1.4, colors)
            c.limb(8, 33.4, 16, 33.4, 1.5, 1.5, colors)
            c.poly([(7, 16), (17, 16), (16, 6), (8, 6)], ramp(light), 0.1)
            c.poly([(5.6, 6.6), (12, 1.4), (18.4, 6.6)], colors, 0.05)
            for x in (7, 12, 16.4):
                c.line(x, 7, x, 16, colors[1])
            c.limb(6.6, 16.4, 17.4, 16.4, 1.1, 1.1, colors)
            flame = 2.4 + step % 2
            c.blob(12, 12.4, 2.6, flame, [(255, 250, 220)] * 2)
            c.outline().glow(ramp(light)[3], 3 + step % 2, 90)
            frames.append(c)
        frames.append(frames[0].white())
        for c in frames:
            c.shadow(12, 34, 6, 1.6)
        save(name, frames, walk=dict(frames=[0, 2], speed=6), hit=dict(frames=[3, 3], speed=1))


def draw():
    puff()
    save("ring", circle(96, 1.6, (255, 255, 255)))
    save("wave", circle(128, 2.4, (255, 214, 130), 24))
    save("frost_wave", circle(128, 3.4, (170, 214, 255), 36))
    sweep()
    lightning("lightning", [(60, 90, 190), (150, 196, 255), (250, 252, 255)], 1.6, 3)
    lightning("mjolnir", [(180, 110, 40), (255, 214, 120), (255, 255, 240)], 3.2, 8)
    fire()
    wreaths()
    flying()
    pickups()
    lanterns()
    dead_realm()
    for name, size in [("flake", 1.6), ("firefly", 1.0), ("mote", 1.2)]:
        c = Canvas(8, 8)
        c.blob(4, 4, size, size, [(255, 255, 255)] * 2)
        if name != "flake":
            c.glow((255, 255, 255), 2, 90)
        save(name, c)
