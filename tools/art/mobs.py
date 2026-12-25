"""Everyone that comes in waves. All of them look to the right.

Each sheet has four frames for walking and one that is bright, for the moment of a hit.
"""

import math

import numpy as np

from .kit import Canvas, ramp, save

BONE = ramp(0xCFC6AE)
SWING = [0, 1, 0, -1]
BOB = [0, -1, 0, -1]


def keep(name, frames, speed=7, shadow=None):
    done = []
    for canvas in frames:
        canvas.outline()
        done.append(canvas)
    last = done[0].white()
    done.append(last)
    if shadow:
        for canvas in done:
            canvas.shadow(*shadow)
    save(name, done, walk=dict(frames=[0, 3], speed=speed), hit=dict(frames=[4, 4], speed=1))


def eyes(c, places, color, halo=None):
    for x, y in places:
        if halo:
            c.dots([(x - 1, y), (x + 1, y)], halo)
        c.dot(x, y, color)


def vatte(step):
    """A small grey one with a pointed cap and a knife."""
    c = Canvas(24, 24)
    s, b = SWING[step] * 2, BOB[step]
    skin, coat, cap = ramp(0x8FA07A), ramp(0x5E5A6E), ramp(0x8C3B3B)
    c.limb(9.5, 17, 9 - s, 20, 1.5, 1.4, ramp(0x3A3038))
    c.limb(13, 17, 13.5 + s, 20, 1.5, 1.4, ramp(0x3A3038))
    c.blob(11.4, 15 + b, 4.6, 4.4, coat)
    c.blob(13, 10.4 + b, 3.8, 3.4, skin)
    c.limb(16, 11 + b, 18, 11.8 + b, 1.2, 0.9, skin, 0.1)
    c.poly([(8, 10 + b), (17.4, 8.6 + b), (12, 5 + b), (7 - s * 0.5, 0.6 + b)], cap)
    eyes(c, [(13.5, 10 + b), (16, 10 + b)], (255, 226, 120))
    c.poly([(12, 13 + b), (17, 13 + b), (14.6, 17.6 + b)], ramp(0xB8B4A8))
    c.limb(9, 14.6 + b, 7 + s, 17 + b, 1.4, 1.2, coat, 0.1)
    c.line(16.4, 15 + b, 20, 13 + b, (200, 208, 220))
    return c


def bird(step, size, colors, beak, eye, skull=False):
    c = Canvas(size, size)
    m = size / 24
    lift = [-5, 0, 5, 0][step]
    b = [1, 0, -1, 0][step]
    dark = colors
    # Wing behind
    c.poly([(11 * m, 12 * m + b), (15 * m, 11 * m + b), (17 * m, (11 + lift) * m), (12 * m, (9 + lift) * m)], dark, -0.25)
    # Tail and body
    c.poly([(8 * m, 12 * m + b), (2 * m, 14 * m + b), (3 * m, 16.6 * m + b), (9 * m, 15 * m + b)], dark, -0.1)
    c.blob(11.5 * m, 13 * m + b, 4.8 * m, 3 * m, dark, tilt=-0.15)
    c.blob(16.4 * m, 10.8 * m + b, 2.8 * m, 2.6 * m, BONE if skull else dark, light=0.05)
    c.poly([(18.6 * m, 9.8 * m + b), (22.6 * m, 11.6 * m + b), (18.4 * m, 12.4 * m + b)], ramp(beak))
    # Wing in front, with feathers
    tip = 12 + lift * 1.5
    c.poly([(8 * m, 12 * m + b), (14 * m, 11.4 * m + b), (11 * m, tip * m), (7.4 * m, (tip + 0.6) * m), (5 * m, (tip - 0.4) * m)], dark, 0.12)
    c.line(7.4 * m, (tip) * m, 9 * m, 12.4 * m + b, dark[0])
    c.line(9.4 * m, (tip) * m, 11 * m, 12.4 * m + b, dark[0])
    eyes(c, [(16.8 * m, 10.4 * m + b)], eye)
    return c


def wolf(step, fur, belly, eye):
    c = Canvas(36, 26)
    s = [3, 1, -3, -1][step]
    b = [-1, 0, -1, 0][step]
    dark = ramp(fur)
    # The legs on the other side
    c.limb(11, 15 + b, 10 - s, 22, 1.8, 1.2, dark, -0.3)
    c.limb(23, 15 + b, 23 + s, 22, 1.8, 1.2, dark, -0.3)
    # Tail
    c.limb(8, 12 + b, 2.6, 15 + b + s * 0.3, 1.8, 1.2, dark)
    # Body
    c.blob(12, 13.4 + b, 6, 4.4, dark)
    c.blob(19, 12.6 + b, 7.4, 5.2, dark)
    c.poly([(12, 16 + b), (24, 16 + b), (22, 18 + b), (14, 17.6 + b)], ramp(belly))
    # Fur that stands up
    for x in range(12, 25, 3):
        c.poly([(x, 9 + b), (x - 1.6, 5.8 + b), (x + 2.4, 8.4 + b)], dark, 0.05)
    # Head
    c.blob(26.6, 9.6 + b, 4.6, 3.9, dark, light=0.05)
    c.limb(28, 10.8 + b, 33, 12 + b, 2.3, 1.4, dark, 0.02)
    c.poly([(23.4, 7.4 + b), (23.6, 2.4 + b), (26.6, 6 + b)], dark, 0.1)
    c.poly([(26.4, 6.6 + b), (27.8, 2.4 + b), (29.4, 6.8 + b)], dark, 0)
    c.dot(33.4, 11 + b, (16, 12, 18))
    c.dots([(30, 13.6 + b), (32, 13.6 + b)], (236, 232, 220))
    eyes(c, [(28.4, 9 + b)], eye)
    # The legs on this side
    c.limb(13, 15.6 + b, 13 + s, 22, 2, 1.3, dark, 0.05)
    c.limb(25, 15.6 + b, 25 - s, 22, 2, 1.3, dark, 0.05)
    return c


def wisp(step, light, core, ice=False):
    c = Canvas(24, 28)
    colors = ramp(light)
    sway = [0, 1, 0, -1][step]
    top = [2, 1, 3, 1][step]
    c.poly([(5, 15), (7.6, 8), (10 + sway, top), (13, 7), (15.6 + sway, top + 2), (17, 9), (19, 15),
            (17, 20), (12, 22.4), (7, 20)], colors, 0.05, slope=(-0.2, 0.7))
    c.blob(12, 15.4, 5, 5, ramp(core), light=0.2)
    eyes(c, [(10.5, 15), (14.5, 15)], (20, 24, 40))
    c.dots([(10.5, 16), (14.5, 16)], (20, 24, 40))
    c.dots([(12, 18.6), (13, 18.6)], (20, 24, 40))
    if ice:
        for x, y in [(4, 10), (20, 9), (12, 25)]:
            c.poly([(x - 2, y), (x, y - 3), (x + 2, y), (x, y + 3)], ramp(0xBFE4FF))
    return c


def troll(step, hide, cloth, moss, ice=False):
    c = Canvas(52, 52)
    s, b = SWING[step] * 3, BOB[step]
    skin, dark = ramp(hide), ramp(cloth)
    # The arm on the other side
    c.limb(34, 21 + b, 40 + s, 33 + b, 4, 3.4, skin, -0.25)
    # Legs
    c.limb(20, 36 + b, 18 - s, 45, 4.6, 3.8, skin, -0.12)
    c.limb(31, 36 + b, 32 + s, 45, 4.6, 3.8, skin)
    c.blob(17.6 - s, 46.6, 5, 2.4, skin, light=-0.1)
    c.blob(33.4 + s, 46.6, 5, 2.4, skin)
    # Body
    c.blob(25.6, 27 + b, 13.4, 12.6, skin)
    c.poly([(14, 33 + b), (37, 33 + b), (34, 41 + b), (28, 38.6 + b), (24, 42 + b), (17, 39 + b)], dark)
    # Moss or ice on its back
    back = ramp(moss)
    for x, y, r in [(16, 17, 4.6), (22, 14.6, 4), (13.6, 23, 3.4), (28, 15, 3)]:
        c.blob(x, y + b, r, r * 0.8, back)
    if ice:
        for x, y in [(14, 14), (19, 11), (25, 11)]:
            c.poly([(x - 2.4, y + 3 + b), (x - 1.6, y - 6 + b), (x + 2.4, y + 2 + b)], ramp(0xBFE4FF), 0.1)
    # Head
    c.blob(35.6, 16.6 + b, 7.6, 7, skin, light=0.04)
    c.blob(41.6, 19 + b, 3.4, 2.6, skin, light=0.12)
    c.limb(30, 11.6 + b, 28.4, 6.6 + b, 1.8, 0.8, skin)
    c.poly([(29, 11 + b), (36, 7.6 + b), (42, 11 + b), (36, 12 + b)], back, 0.05)
    c.line(35, 22.4 + b, 41, 22.4 + b, skin[0])
    c.poly([(36, 22.6 + b), (37, 18.8 + b), (38.4, 22.6 + b)], BONE, 0.2)
    c.line(34.6, 13.6 + b, 38.6, 14.6 + b, skin[0])
    c.line(39.6, 14.6 + b, 41.6, 14 + b, skin[0])
    eyes(c, [(37, 15.6 + b), (40.4, 15.6 + b)], (255, 214, 90))
    # The arm on this side, with a club
    hand = (14 - s, 38 + b)
    c.limb(hand[0] - 2, hand[1] + 4, hand[0] + 6, hand[1] - 15, 2.0, 4.2, ramp(0x5E4430), 0.05)
    c.limb(18, 21 + b, *hand, 5, 3.8, skin, 0.08)
    return c


def dead(step, cloth, flesh, eye, tool):
    """A draugr: a dead warrior who still has a helmet and a weapon."""
    c = Canvas(32, 34)
    s, b = SWING[step] * 2.6, BOB[step]
    skin, coat, iron = ramp(flesh), ramp(cloth), ramp(0x6E7480)
    c.limb(18.4, 16 + b, 23 + s * 0.4, 18.6 + b, 1.7, 1.4, skin, -0.2)
    c.limb(14, 23 + b, 13 - s, 29, 1.8, 1.5, BONE, -0.2)
    c.limb(18, 23 + b, 19 + s, 29, 1.8, 1.5, ramp(0x3E3A40))
    c.poly([(11, 14 + b), (21, 13.6 + b), (22, 25 + b), (19, 23.6 + b), (17, 26.4 + b), (14, 24 + b), (10.6, 26 + b)], coat)
    for y in (16.6, 18.6, 20.6):
        c.line(15, y + b, 19, y + b, BONE[2])
    c.blob(17, 9 + b, 4.4, 4.8, skin)
    c.poly([(14, 11 + b), (21, 11 + b), (19.6, 15.8 + b), (16, 14.4 + b)], ramp(0x8E939A))
    c.poly([(11.6, 8 + b), (13, 3.4 + b), (17.4, 1.8 + b), (21.6, 4 + b), (22, 8 + b)], iron)
    c.line(18.6, 7 + b, 18.6, 10.4 + b, iron[1])
    eyes(c, [(17, 9 + b), (20.4, 9 + b)], eye)
    tool(c, s, b)
    c.limb(12.4, 16 + b, 11 - s * 0.6, 21 + b, 1.9, 1.4, skin, 0.08)
    return c


def sword(c, s, b):
    x, y = 11 - s * 0.6, 21 + b
    c.poly([(x - 1, y - 1), (x - 8, y - 11), (x - 6.4, y - 12), (x + 1, y - 2)], ramp(0x8A8478), 0.05)
    c.line(x - 3, y - 1, x + 1.6, y - 4, (92, 70, 48))


def longbow(c, s, b):
    x, y = 23 + s * 0.4, 18.6 + b
    wood = ramp(0x6A4C36)
    points = [(x - 2, y - 9), (x + 1.8, y - 5), (x + 2.8, y), (x + 1.8, y + 5), (x - 2, y + 8)]
    for first, second in zip(points, points[1:]):
        c.limb(*first, *second, 0.95, 0.95, wood)
    c.line(x - 2, y - 9, x - 5, y, (190, 190, 180))
    c.line(x - 5, y, x - 2, y + 8, (190, 190, 180))
    c.line(x - 5, y, x + 4, y, (220, 214, 190))


def archer(step):
    c = Canvas(32, 34)
    s, b = SWING[step] * 2.4, BOB[step]
    c.limb(14, 22 + b, 13 - s, 29, 1.3, 1.1, BONE, -0.2)
    c.limb(18, 22 + b, 19 + s, 29, 1.3, 1.1, BONE)
    c.limb(16, 13 + b, 16, 22 + b, 1.5, 1.7, BONE, -0.1)
    for y in (14.6, 16.8, 19):
        c.limb(12.6, y + b, 19.6, y + b, 1.0, 1.0, BONE)
        c.line(13, y + 1 + b, 19, y + 1 + b, (40, 34, 44))
    c.poly([(12, 21 + b), (20.6, 21 + b), (21, 25 + b), (17, 23.6 + b), (12, 26 + b)], ramp(0x5A3A40))
    c.blob(17, 8.4 + b, 4.7, 4.6, BONE)
    c.poly([(14.6, 11 + b), (20.8, 11 + b), (20, 13.4 + b), (15.6, 13.4 + b)], BONE, -0.05)
    c.dots([(17, 12 + b), (19, 12 + b)], (50, 42, 48))
    c.dots([(16.4, 8 + b), (17.4, 8 + b), (16.4, 9 + b), (17.4, 9 + b), (20.4, 8 + b), (20.4, 9 + b)], (28, 20, 30))
    eyes(c, [(17.4, 8.4 + b), (20.4, 8.4 + b)], (130, 240, 190))
    c.poly([(11.8, 9 + b), (12.4, 4 + b), (17, 2 + b), (21, 4 + b), (15, 6 + b)], ramp(0x4A3440))
    longbow(c, s, b)
    c.limb(18.6, 15 + b, 23 + s * 0.4, 18.6 + b, 1.1, 1.1, BONE, 0.05)
    c.limb(13, 15 + b, 17, 19 + b, 1.1, 1.0, BONE, 0.08)
    return c


def myling(step):
    """The ghost of a child. It runs very fast."""
    c = Canvas(24, 26)
    s, b = SWING[step], [0, -1, -2, -1][step]
    veil = ramp(0x8FB4C8)
    c.poly([(7, 12 + b), (16, 11 + b), (17.6, 19 + b), (14.6 + s, 23 + b), (12, 20 + b), (9 - s, 24 + b),
            (7.4, 20 + b), (3.6 - s, 22 + b)], veil, 0, slope=(-0.3, -0.9))
    c.blob(13, 8.4 + b, 5, 5, veil, light=0.08)
    c.poly([(7.6, 9 + b), (9, 4 + b), (13.6, 2.6 + b), (17.6, 5 + b), (12, 6.6 + b), (9.6, 12 + b)], ramp(0x4A5870))
    c.dots([(13, 8 + b), (13, 9 + b), (16, 8 + b), (16, 9 + b)], (18, 20, 34))
    c.dots([(14, 11 + b), (15, 11 + b), (14, 12 + b)], (18, 20, 34))
    c.limb(15, 14 + b, 20, 13 + b, 1.3, 0.9, veil, 0.1)
    return c


def gast(step):
    """A tall one that floats."""
    c = Canvas(36, 44)
    s, b = SWING[step], [0, -1, -2, -1][step]
    robe, dark = ramp(0x5A5480), ramp(0x3A3458)
    c.poly([(10, 14 + b), (24, 13 + b), (28, 30 + b), (25 + s, 40 + b), (21, 34 + b), (17 - s, 42 + b),
            (13, 35 + b), (7 - s, 40 + b), (7, 28 + b)], robe, 0, slope=(-0.4, -0.9))
    c.poly([(16, 18 + b), (21, 18 + b), (22, 34 + b), (17, 38 + b), (14, 32 + b)], dark, -0.1)
    c.poly([(9, 15 + b), (11, 5 + b), (17, 1.6 + b), (24, 4 + b), (26.6, 12 + b), (22, 17 + b), (14, 18 + b)], robe, 0.1)
    c.blob(20, 10.6 + b, 4.6, 5.4, [(14, 12, 24), (18, 16, 32), (26, 22, 44)])
    eyes(c, [(18.6, 10 + b), (22.4, 10 + b)], (200, 160, 255), (120, 80, 200))
    c.limb(24, 19 + b, 31, 21 + b + s, 2.6, 1.7, robe, 0.08)
    c.limb(11, 20 + b, 16 + s, 25 + b, 2.6, 1.8, robe, 0.1)
    for dx, dy in [(2, -1.6), (3, 0), (2.4, 1.6)]:
        c.line(31, 21 + b + s, 31 + dx, 21 + dy + b + s, BONE[3])
    return c


def wight(step):
    """Large, with a crown of iron and a shield."""
    c = Canvas(48, 52)
    s, b = SWING[step] * 2.6, BOB[step]
    mail, skin, cape = ramp(0x59606E), ramp(0x7E9A92), ramp(0x5A2C40)
    c.poly([(14, 18 + b), (30, 17 + b), (31, 41 + b), (22, 44 + b), (9 - s * 0.5, 43 + b)], cape, -0.1)
    c.limb(20, 34 + b, 18 - s, 45, 3.4, 2.8, ramp(0x3E3A48), -0.12)
    c.limb(28, 34 + b, 29 + s, 45, 3.4, 2.8, ramp(0x3E3A48))
    c.blob(17.4 - s, 46.4, 4, 2, ramp(0x4E4450))
    c.blob(30.4 + s, 46.4, 4, 2, ramp(0x4E4450))
    c.poly([(16, 18 + b), (32, 17.4 + b), (34, 36 + b), (15, 37 + b)], mail)
    for y in range(21, 35, 3):
        for x in range(18, 32, 3):
            c.dot(x + (y % 2), y + b, mail[1])
    c.poly([(15.4, 30 + b), (33, 30 + b), (33.4, 33 + b), (15.2, 33 + b)], ramp(0x7A5638))
    c.blob(25.6, 11.4 + b, 6, 6.4, skin)
    c.poly([(20.6, 13 + b), (31, 13 + b), (30, 21 + b), (25, 24 + b), (21, 19 + b)], ramp(0xA8ACB0))
    c.poly([(19, 8 + b), (18.6, 1 + b), (22, 5 + b), (25, 0 + b), (28, 5 + b), (31.8, 1 + b), (32, 8 + b)], ramp(0x8E8468))
    c.dots([(25, 6 + b), (29, 6 + b), (21, 6 + b)], (150, 250, 200))
    eyes(c, [(24.6, 11 + b), (29, 11 + b)], (150, 250, 200), (40, 90, 90))
    # Shield
    c.blob(35 + s * 0.4, 28 + b, 7.4, 9, ramp(0x4E6A72))
    c.blob(35 + s * 0.4, 28 + b, 5, 6.4, ramp(0x6A3440))
    c.blob(35 + s * 0.4, 28 + b, 2, 2.4, ramp(0xA89A70))
    # Axe
    hand = (13 - s * 0.6, 31 + b)
    c.limb(hand[0] + 2, hand[1] + 6, hand[0] - 4, hand[1] - 15, 1.3, 1.3, ramp(0x5A4232))
    c.poly([(hand[0] - 3, hand[1] - 15), (hand[0] - 11, hand[1] - 18), (hand[0] - 11, hand[1] - 6), (hand[0] - 2, hand[1] - 10)], ramp(0x8A93A0), 0.05)
    c.limb(17.4, 21 + b, *hand, 3.6, 2.6, mail, 0.08)
    return c


def wormling(step):
    """A young one. Its body moves in waves."""
    c = Canvas(36, 26)
    scales, belly = ramp(0x4F8A78), ramp(0xC8C08A)
    places = []
    for part in range(9):
        x = 4 + part * 2.7
        y = 18 + math.sin(part * 0.95 + step * math.pi / 2) * 2.4
        places.append((x, y))
    for part, (x, y) in enumerate(places):
        r = 1.5 + part * 0.32
        c.blob(x, y, r + 0.6, r, scales)
        if part % 2 == 1:
            c.poly([(x - 1.4, y - r + 0.6), (x - 1.6, y - r - 2.6), (x + 1.4, y - r + 0.4)], ramp(0xB0503E))
    x, y = places[-1]
    c.limb(x, y, x + 1.6, 9.4, 3.6, 3.0, scales)
    c.limb(x + 1.6, y - 1, x + 3, 11, 1.6, 1.4, belly)
    c.blob(x + 3.4, 8, 4.4, 3.6, scales, light=0.06)
    c.limb(x + 5, 9.2, x + 8.6, 10, 2, 1.4, scales, 0.06)
    c.poly([(x, 6), (x - 4, 1.6), (x + 2.6, 4.6)], ramp(0xB0503E))
    eyes(c, [(x + 4.6, 7.4)], (255, 214, 90))
    c.line(x + 9, 10.6, x + 10.8, 11.6, (220, 70, 80))
    return c


# Helheim. Its dead are pale green and cold violet, and have a light edge, so that they
# can be seen on its dark ground.

GHOST = ramp(0x7FC9A0, 6)
PALE = ramp(0xB8E8CC, 6)
DUSK = ramp(0x6A4C9A, 6)
GREEN_EYE = (170, 255, 190)


def rim(c, color):
    """Cold light on the upper edges."""
    there = c.solid()
    above = there.copy()
    above[1:] &= there[:-1]
    above[0] = False
    c.fill(there & ~above, color)


def fade(c, start, end, least=100):
    """Lets a figure get thinner toward the ground, as a ghost does."""
    part = np.clip((c.y - start) / (end - start), 0, 1)
    painted = c.pixels[..., 3] > 0
    c.pixels[..., 3][painted] = (c.pixels[..., 3] * (1 - part * (1 - least / 255)))[painted]


def keep_ghost(name, frames, speed, shadow, faded):
    """As `keep`, but the white shape is made before the feet fade away."""
    for canvas in frames:
        canvas.outline()
    done = frames + [frames[0].white()]
    for canvas in done:
        fade(canvas, *faded)
        canvas.shadow(*shadow)
    save(name, done, walk=dict(frames=[0, 3], speed=speed), hit=dict(frames=[4, 4], speed=1))


def shade(step):
    """A bent one in a shroud. Its head hangs before its back."""
    c = Canvas(32, 34)
    s, b = SWING[step], [0, 1, 0, 1][step]
    cloth = ramp(0x5E9C86, 6)
    c.limb(17, 16 + b, 25 + s, 23 + b, 1.5, 0.9, GHOST, -0.25)
    c.poly([(8, 16 + b), (11, 10 + b), (17, 9 + b), (21, 14 + b), (21, 24 + b), (19 + s, 30), (16, 26),
            (13 - s, 31), (11, 26), (6 - s, 29), (7, 22 + b)], cloth, 0.02, slope=(-0.4, -0.8))
    c.line(11, 17 + b, 13 - s, 28, cloth[1])
    c.line(16, 18 + b, 17 + s, 26, cloth[1])
    # The shroud over its head, and a thin face in it
    c.blob(20, 13 + b, 6, 5.8, cloth, light=0.14)
    c.blob(22, 14 + b, 4.6, 5, [(14, 30, 36), (20, 40, 46)])
    c.blob(22.8, 14.4 + b, 3.4, 4.2, PALE, light=0.02)
    c.poly([(20, 12 + b), (22.6, 12.4 + b), (22.4, 15 + b), (20.4, 14.6 + b)], [(14, 30, 36)] * 2)
    c.poly([(24, 12.4 + b), (26, 12 + b), (25.8, 14.6 + b), (24, 15 + b)], [(14, 30, 36)] * 2)
    c.dots([(21, 13 + b), (24, 13 + b)], GREEN_EYE)
    c.poly([(22.2, 16 + b), (24.4, 16 + b), (24, 19 + b), (22.6, 19 + b)], [(14, 30, 36)] * 2)
    hand = (27 - s, 24 + b)
    c.limb(15, 17 + b, *hand, 1.8, 1.1, PALE, -0.02)
    for dx in (0, 2):
        c.line(hand[0] + dx - 1, hand[1], hand[0] + dx, hand[1] + 3, PALE[4])
    return c


def hound(step):
    """A lean black dog of Hel. Its ribs show."""
    c = Canvas(36, 26)
    s = [3, 1, -3, -1][step]
    b = [-1, 0, -1, 0][step]
    fur = ramp(0x221E2E, 6)
    c.limb(11, 14 + b, 10 - s, 22, 1.6, 0.9, fur, -0.3)
    c.limb(23, 14 + b, 23 + s, 22, 1.6, 0.9, fur, -0.3)
    c.limb(9, 11 + b, 2.4, 7 + b + s * 0.4, 1.4, 0.8, fur, 0.05)
    # A deep chest and a thin waist
    c.blob(11.4, 12.4 + b, 4.6, 3.8, fur)
    c.limb(12, 11.6 + b, 20, 11.6 + b, 2.6, 3.2, fur)
    c.blob(21, 12.8 + b, 5.8, 5.2, fur)
    c.limb(23, 11 + b, 27, 8 + b, 3, 2.6, fur)
    c.blob(27.6, 8.4 + b, 3.8, 3.2, fur, light=0.08)
    c.limb(29, 9 + b, 34, 9.6 + b, 1.8, 1.0, fur, 0.06)
    c.limb(28, 12 + b, 33, 13 + b, 1.0, 0.7, fur, -0.05)
    c.poly([(24.6, 6 + b), (23, 0.8 + b), (27.6, 5 + b)], fur, 0.1)
    c.poly([(27.6, 5.6 + b), (29, 1 + b), (30.6, 6.4 + b)], fur)
    c.limb(13, 14 + b, 13 + s, 22, 1.8, 1.0, fur, 0.08)
    c.limb(24, 15 + b, 25 - s, 22, 1.8, 1.0, fur, 0.08)
    rim(c, (112, 96, 156))
    for number, x in enumerate((16, 19, 22)):
        c.path([(x, 10 + b), (x + 1.4, 12 + b), (x + 1.2, 14 + b), (x, 15.6 + b - (number == 0))], (176, 232, 196))
    c.dots([(30, 11 + b), (32, 11 + b)], (220, 244, 226))
    eyes(c, [(28.6, 7.6 + b)], (190, 255, 150), (60, 170, 90))
    return c


def mara(step):
    """A nightmare: she flies bent forward, and ends in smoke."""
    c = Canvas(36, 44)
    s, b = SWING[step], [0, -1, -2, -1][step]
    smoke, skin, hair = ramp(0x6E4EA8, 6), ramp(0xB9B0E0, 6), ramp(0x9ED8C0, 6)
    # Locks of hair that stream far back
    for root, bend, tip, thick in [((23, 7), (13, 2), (3, 5 - s), 2.4), ((22, 9), (12, 9), (1, 11 + s), 2.8),
                                   ((21, 11), (14, 15), (5, 20 - s), 2.4), ((22, 13), (17, 19), (10, 25 + s), 1.8)]:
        c.limb(root[0], root[1] + b, bend[0], bend[1] + b, thick, thick * 0.8, hair, -0.06)
        c.limb(bend[0], bend[1] + b, tip[0], tip[1] + b, thick * 0.8, 0.5, hair, -0.14)
    # The arm on the other side
    c.limb(22, 19 + b, 30, 14 + b - s, 1.6, 1.0, skin, -0.3)
    # The body turns into a tail of smoke
    c.poly([(18, 17 + b), (26, 18 + b), (25, 25 + b), (22, 31 + b), (23 + s, 38 + b), (18, 34 + b),
            (13 - s, 41 + b), (13, 34 + b), (6 + s, 36 + b - s), (13, 29 + b), (15, 23 + b)],
           smoke, 0.03, slope=(-0.3, -0.8))
    c.path([(20, 24 + b), (17, 29 + b), (18 + s, 34 + b)], smoke[4])
    c.path([(16, 25 + b), (13, 31 + b), (9 + s, 34 + b)], smoke[1])
    c.dots([(5 - s, 30 + b), (9, 40 + b + s), (21 - s, 41 + b)], smoke[4])
    c.blob(21.6, 20 + b, 4.6, 4.6, smoke, light=0.1)
    # Face
    c.blob(24, 10.6 + b, 4.4, 5, skin, light=0.05)
    c.poly([(19, 8 + b), (22, 4.6 + b), (27.6, 5.6 + b), (29, 9 + b), (24, 8 + b), (21, 14 + b)], hair, 0.1)
    c.dots([(23, 10 + b), (24, 10 + b), (27, 10 + b), (23, 11 + b), (27, 11 + b)], (30, 12, 50))
    c.dots([(24, 11 + b)], (255, 120, 200))
    c.dots([(27, 9 + b)], (255, 120, 200))
    c.dots([(25, 13 + b), (26, 13 + b), (25, 14 + b)], (44, 18, 56))
    # The arm with long claws
    hand = (30, 23 + b + s)
    c.limb(22, 19 + b, *hand, 2.2, 1.3, skin)
    for dx, dy in [(5, -3), (5.4, 0.6), (4, 3.6)]:
        c.line(hand[0], hand[1], hand[0] + dx, hand[1] + dy, (226, 255, 240))
    return c


def seeress(step):
    """A dead woman who saw what comes. Her staff holds a green light."""
    c = Canvas(32, 34)
    s, b = SWING[step] * 1.6, BOB[step]
    robe, trim, skin = ramp(0x523A7C, 6), ramp(0x8E78B8), ramp(0xB4D8C4, 6)
    c.blob(12.4 - s, 29.4, 2.4, 1.4, DUSK, light=-0.15)
    c.blob(18.4 + s, 29.4, 2.4, 1.4, DUSK)
    c.poly([(10.6, 13 + b), (20, 13 + b), (23 + s * 0.5, 29), (19, 27.6), (16, 29.6), (12, 27.6), (6 - s * 0.5, 29)], robe, 0.02)
    c.path([(15.6, 15 + b), (16 + s * 0.4, 27)], trim[3])
    c.line(10.6, 20 + b, 20.6, 20 + b, trim[2])
    for x in (12, 14.6, 17.4):
        c.dots([(x, 21 + b), (x, 22 + b)], PALE[4])
    # Hood with a point that hangs back
    c.poly([(10, 14 + b), (10, 7 + b), (13, 3 + b), (18, 2 + b), (22, 5 + b), (22.6, 13 + b), (16, 15 + b)], robe, 0.14)
    c.poly([(12, 5 + b), (7, 8 + b), (8, 16 + b), (11.6, 10 + b)], robe, -0.02)
    # A mantle of pale cloth with a torn edge
    c.poly([(9, 13 + b), (16, 12 + b), (22, 14 + b), (22, 18 + b), (19, 16.6 + b), (16.6, 19.4 + b),
            (13.6, 17 + b), (10.6, 19.6 + b), (8, 17 + b)], ramp(0x6FB498, 6), 0.08)
    c.blob(18.4, 9.6 + b, 3.6, 4.2, [(16, 12, 30)] * 2)
    c.blob(18.8, 11 + b, 2.6, 2.8, skin, light=0.02)
    c.line(16, 8.4 + b, 22, 8.4 + b, trim[4])
    c.dots([(18, 10 + b), (20.4, 10 + b)], GREEN_EYE)
    c.dot(19, 12.6 + b, (40, 50, 60))
    # Staff
    x = 26 + s * 0.3
    c.limb(x - 1, 30, x, 8 + b, 1.0, 0.9, ramp(0x8A7260))
    c.path([(x, 8 + b), (x - 2.6, 5 + b), (x - 2, 2 + b)], (168, 142, 116))
    c.path([(x, 8 + b), (x + 3, 6 + b), (x + 3, 2.6 + b)], (168, 142, 116))
    for dx, dy in [(-3, 0), (4, 0), (0, -3), (0, 4)]:
        c.dot(x + dx + (step % 2) * (dy != 0), 4.4 + dy + b, (90, 230, 150), 140)
    c.blob(x + 0.4, 4.6 + b, 2.4, 2.4, ramp(0x58E088), light=0.2)
    c.dots([(x, 3.6 + b), (x, 4.6 + b), (x + 1, 3.6 + b)], (240, 255, 230))
    c.limb(14, 15 + b, x - 0.6, 18.6 + b, 1.8, 1.2, robe, 0.12)
    c.blob(x - 0.4, 18.6 + b, 1.5, 1.5, skin)
    return c


def rib_cage(c, b):
    old = ramp(0xAFCBB4, 6)
    c.blob(25, 24 + b, 10, 10, [(26, 20, 44), (36, 28, 58)])
    c.blob(27, 25 + b, 3, 3.6, ramp(0x50D880), light=0.15)
    c.limb(23, 15 + b, 22, 35 + b, 2.0, 2.0, old, -0.1)
    for number, y in enumerate((17.6, 22.4, 27.2)):
        wide = 13 - number * 1.6
        c.limb(23, y + b, 23 + wide * 0.75, y + 0.6 + b, 1.5, 1.5, old, 0.08)
        c.limb(23 + wide * 0.75, y + 0.6 + b, 23 + wide * 0.86, y + 3 + b, 1.4, 0.9, old, 0.02)
        c.limb(22, y + b, 22 - wide * 0.7, y + 2 + b, 1.5, 1.1, old, -0.08)


def bone_giant(step):
    """The bones of a giant, with the thigh of another one as a club."""
    c = Canvas(52, 52)
    s, b = SWING[step] * 3, BOB[step]
    old = ramp(0xAFCBB4, 6)
    # The arm on the other side
    c.limb(34, 18 + b, 42 + s, 26 + b, 2.6, 2.0, old, -0.22)
    c.limb(42 + s, 26 + b, 44 + s, 34 + b, 2.0, 2.2, old, -0.22)
    c.blob(44 + s, 35 + b, 2.8, 2.8, old, light=-0.2)
    # Legs with knees
    for hip, foot, light in [(21, 18 - s, -0.15), (29, 32 + s, 0.02)]:
        knee = ((hip + foot) / 2 + 2, 41 + b * 0.5)
        c.limb(hip, 36 + b, *knee, 2.8, 2.0, old, light)
        c.limb(*knee, foot, 47, 2.2, 1.8, old, light)
        c.blob(*knee, 2.8, 2.6, old, light=light)
        c.blob(foot + 2, 47.4, 4.6, 2, old, light=light)
    rib_cage(c, b)
    c.poly([(17, 34 + b), (33, 34 + b), (30, 38 + b), (20, 38 + b)], old, -0.05)
    c.poly([(20, 36 + b), (30, 36 + b), (29, 44 + b), (26, 41 + b), (23, 45 + b), (21, 41 + b)], DUSK, -0.1)
    # Skull
    c.blob(33, 10 + b, 7.4, 7, old, light=0.04)
    c.poly([(30, 14 + b), (42, 13 + b), (41, 19.4 + b), (33, 20 + b)], old, -0.02)
    c.line(32, 16 + b, 41, 15.6 + b, (26, 20, 44))
    for x in (34, 36, 38, 40):
        c.dot(x, 16.6 + b, (26, 20, 44))
    c.blob(34.6, 10 + b, 2.2, 2.4, [(20, 14, 36)] * 2)
    c.blob(40, 10 + b, 1.8, 2.2, [(20, 14, 36)] * 2)
    eyes(c, [(35, 10 + b), (40, 10 + b)], GREEN_EYE)
    c.dots([(34, 10 + b), (35, 11 + b)], (80, 220, 130))
    c.dots([(38, 13 + b)], (20, 14, 36))
    c.path([(29, 4 + b), (31, 6 + b), (30, 8 + b)], old[1])
    # Shoulders, and the arm with the club
    c.blob(16, 17 + b, 4.4, 4, old)
    c.blob(33, 18 + b, 3.4, 3, old, light=-0.1)
    hand = (10 - s * 0.6, 33 + b)
    club = ramp(0xD8D2B8, 6)
    c.limb(hand[0] + 3, hand[1] + 6, hand[0] - 2, hand[1] - 16, 1.6, 2.8, club, 0.02)
    c.blob(hand[0] - 4.4, hand[1] - 18, 3.6, 3.6, club)
    c.blob(hand[0] + 0.6, hand[1] - 19, 3.4, 3.4, club)
    c.limb(16, 18 + b, 9 - s * 0.3, 25 + b, 2.8, 2.0, old, 0.06)
    c.limb(9 - s * 0.3, 25 + b, *hand, 2.0, 2.2, old, 0.06)
    c.blob(*hand, 3, 3, old, light=0.05)
    return c


def draw_dead_realm():
    keep_ghost("shade", [shade(step) for step in range(4)], 6, (15, 31, 8, 2), (19, 32))
    keep("hel_hound", [hound(step) for step in range(4)], 10, (18, 23, 13, 2.2))
    keep_ghost("mara", [mara(step) for step in range(4)], 6, (17, 42.6, 7.6, 1.3), (25, 42))
    keep("seeress", [seeress(step) for step in range(4)], 5, (16, 30.4, 8, 2.2))
    keep("bone_giant", [bone_giant(step) for step in range(4)], 5, (26, 48.4, 17, 3.2))


def draw():
    draw_dead_realm()
    keep("vatte", [vatte(step) for step in range(4)], 8, (11.6, 21, 6, 1.9))
    night = ramp(0x3E4668)
    keep("night_raven", [bird(step, 24, night, 0xC9A24A, (255, 90, 80)) for step in range(4)], 11, (11.5, 22.6, 4.4, 1.2))
    keep("wolf", [wolf(step, 0x5E5A66, 0x8E8890, (255, 200, 80)) for step in range(4)], 10, (18, 23, 13, 2.2))
    keep("wisp", [wisp(step, 0x4FA8B8, 0xD8F8E8) for step in range(4)], 6, (12, 26, 5, 1.4))
    keep("troll", [troll(step, 0x6E7A5A, 0x5A4030, 0x4E7A3E) for step in range(4)], 5, (25.6, 48, 17, 3.4))
    keep("draugr", [dead(step, 0x4E4A5E, 0x6E8E88, (140, 230, 255), sword) for step in range(4)], 6, (16, 30.4, 8, 2.3))
    keep("myling", [myling(step) for step in range(4)], 8, (11.6, 24.6, 5.4, 1.3))
    keep("gast", [gast(step) for step in range(4)], 5, (17.6, 42.6, 7.6, 1.3))
    keep("bone_archer", [archer(step) for step in range(4)], 6, (16, 30.4, 7.6, 2.2))
    keep("barrow_wight", [wight(step) for step in range(4)], 5, (24, 48.4, 15, 3))
    keep("frost_wolf", [wolf(step, 0x9FB4CC, 0xDCE8F2, (90, 220, 255)) for step in range(4)], 10, (18, 23, 13, 2.2))
    keep("rime_wisp", [wisp(step, 0x5A86D8, 0xE4F2FF, True) for step in range(4)], 6, (12, 26, 5, 1.4))
    keep("wormling", [wormling(step) for step in range(4)], 7, (17, 22, 13, 2.2))
    keep("valravn", [bird(step, 34, ramp(0x34405E), 0xC8BC9A, (120, 230, 255), True) for step in range(4)], 11, (16, 32.4, 6, 1.4))
    keep("rime_troll", [troll(step, 0x7C94AC, 0x4A4258, 0xE2ECF4, True) for step in range(4)], 5, (25.6, 48, 17, 3.4))
