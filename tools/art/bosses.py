"""The Troll King, the Barrow King, and the Lindworm with its parts.

The kings have four frames for walking, one for the moment before they do something, and a
bright one for hits.
"""

import math

from .kit import Canvas, ramp, save

BONE = ramp(0xCFC6AE)
GOLD = ramp(0xD9A441, 6)


def keep(name, frames, shadow, speed=5):
    for canvas in frames:
        canvas.outline(corners=False)
    frames.append(frames[0].white())
    for canvas in frames:
        canvas.shadow(*shadow)
    save(name, frames, walk=dict(frames=[0, 3], speed=speed), aim=dict(frames=[4, 4], speed=1),
         hit=dict(frames=[5, 5], speed=1))


def troll_king(step):
    c = Canvas(104, 104)
    aims = step == 4
    s = 0 if aims else [0, 1, 0, -1][step] * 5
    b = 4 if aims else [0, -2, 0, -2][step]
    skin, fur, moss = ramp(0x5F6B4C, 7), ramp(0x54402E, 6), ramp(0x4A7A3A, 5)
    # The arm on the other side
    if aims:
        c.limb(70, 42 + b, 88, 24 + b, 8, 7, skin, -0.2)
        c.blob(90, 21 + b, 8, 7, skin, light=-0.15)
    else:
        c.limb(70, 42 + b, 82 + s, 66 + b, 8, 7, skin, -0.25)
        c.blob(83 + s, 70 + b, 8, 7, skin, light=-0.2)
    # Legs
    for x, side, light in [(40, -1, -0.12), (62, 1, 0.0)]:
        c.limb(x, 74 + b, x + side * (2 + s), 92, 9.4, 7.6, skin, light)
        c.blob(x + side * (2 + s) + 2, 94.4, 10, 4.6, skin, light=light)
        for toe in (6, 9.6):
            c.blob(x + side * (2 + s) + 2 + toe, 96, 1.6, 1.4, BONE)
    # Body, with a belly
    c.blob(50, 54 + b, 27, 26, skin)
    c.blob(56, 60 + b, 19, 17, skin, light=0.08)
    for x, y in [(44, 50), (60, 46), (52, 66), (36, 62)]:
        c.blob(x, y + b, 2.2, 1.6, skin, light=-0.22)
    c.poly([(26, 68 + b), (75, 67 + b), (72, 82 + b), (64, 78 + b), (58, 86 + b), (50, 79 + b), (42, 87 + b), (34, 80 + b), (28, 83 + b)], fur)
    c.limb(26, 69 + b, 75, 68 + b, 2.6, 2.6, ramp(0x7A5638))
    c.blob(51, 70 + b, 5, 4.6, BONE)
    c.dots([(49, 70 + b), (53, 70 + b), (49, 69 + b), (53, 69 + b)], (30, 22, 32))
    # A coat of moss with small trees
    for x, y, r in [(30, 34, 8), (40, 29, 8), (24, 45, 6.4), (52, 29, 6), (35, 41, 5)]:
        c.blob(x, y + b, r, r * 0.76, moss)
    for x, y in [(26, 27), (37, 21)]:
        c.limb(x, y + 8 + b, x, y + b, 1.4, 1, fur)
        for up, wide in [(4, 5.4), (0, 4.2), (-4, 2.8)]:
            c.poly([(x - wide, y + up + b), (x, y + up - 6 + b), (x + wide, y + up + b)], ramp(0x35603A), 0.05)
    # Head
    c.blob(70, 32 + b, 15, 13.4, skin, light=0.04)
    c.blob(80, 38 + b, 9, 6.4, skin, light=0.04)
    c.blob(82, 31 + b, 6, 5, skin, light=0.16)
    c.poly([(58, 32 + b), (47, 25 + b), (57, 26 + b)], skin, 0.1)
    c.line(72, 42.4 + b, 87, 41.4 + b, skin[0])
    c.line(72, 43.4 + b, 87, 42.4 + b, (44, 24, 30))
    for x in (75, 84):
        c.poly([(x - 2.4, 43 + b), (x - 0.6, 34.4 + b), (x + 2, 42.6 + b)], BONE, 0.15)
    c.poly([(66, 27 + b), (76, 29.6 + b), (76, 31 + b), (66, 29.6 + b)], skin, -0.4)
    c.poly([(78, 30 + b), (85, 27.4 + b), (85, 29 + b), (78, 31.4 + b)], skin, -0.4)
    for x in (72, 80):
        c.dots([(x, 32 + b), (x + 1, 32 + b), (x, 33 + b), (x + 1, 33 + b)], (255, 190, 70))
        c.dot(x + 1, 33 + b, (190, 60, 40))
    # Beard of roots
    for x in range(64, 76, 3):
        c.limb(x, 43 + b, x - 2 + (x % 2), 52 + b + (x % 4), 1.5, 0.6, fur)
    # Crown of gold and antlers
    c.poly([(58, 24 + b), (57, 15 + b), (62, 19 + b), (66, 11.4 + b), (71, 17.4 + b), (76, 11 + b), (79, 18.6 + b), (83, 15.6 + b), (83, 23 + b), (71, 21 + b)], GOLD)
    c.blob(71, 19.6 + b, 1.8, 1.8, ramp(0xC03848), light=0.2)
    for side in (-1, 1):
        x = 70 + side * 11
        c.limb(x, 18 + b, x + side * 7, 6 + b, 1.8, 1.1, BONE)
        c.limb(x + side * 4, 11 + b, x + side * 11, 9 + b, 1.2, 0.8, BONE)
    # The arm on this side, with a tree for a club
    if aims:
        hand = (30, 20 + b)
        c.limb(hand[0] - 8, hand[1] + 6, hand[0] + 26, hand[1] - 16, 3.2, 6.6, fur, 0.05)
    else:
        hand = (22 - s, 72 + b)
        c.limb(hand[0] + 10, hand[1] + 14, hand[0] - 12, hand[1] - 24, 3.2, 6.6, fur, 0.05)
        for x, y in [(-14, -18), (-6, -22), (-10, -10)]:
            c.limb(hand[0] + x, hand[1] + y, hand[0] + x - 5, hand[1] + y - 3, 1.6, 0.6, BONE)
    c.limb(32, 42 + b, *hand, 10, 7.4, skin, 0.06)
    c.blob(*hand, 8, 7.4, skin, light=0.1)
    return c


def barrow_king(step):
    c = Canvas(80, 96)
    aims = step == 4
    s = 0 if aims else [0, 1, 0, -1][step] * 3
    b = 0 if aims else [0, -1, -2, -1][step]
    robe, mail, skin = ramp(0x43304E, 6), ramp(0x515A6A, 6), ramp(0x8AA89C, 6)
    glow = (150, 255, 200)
    # A cape that ends in mist
    c.poly([(24, 28 + b), (50, 26 + b), (60, 62 + b), (56 + s, 86 + b), (48, 76 + b), (42 - s, 90 + b), (34, 78 + b), (24 - s, 90 + b), (20, 76 + b), (10 - s, 84 + b), (14, 54 + b)], robe, -0.05, slope=(-0.4, -0.9))
    # The arm on the other side
    if aims:
        c.limb(50, 33 + b, 66, 22 + b, 5, 4, mail, -0.15)
        c.blob(68, 20 + b, 3.6, 3.6, skin)
        c.blob(72, 14 + b, 5, 5, ramp(0x7FE0B0), light=0.25)
    else:
        c.limb(50, 33 + b, 60 + s * 0.6, 50 + b, 5, 4, mail, -0.2)
        c.blob(61 + s * 0.6, 53 + b, 3.6, 3.6, skin, light=-0.1)
    # Body in mail
    c.poly([(25, 29 + b), (52, 28 + b), (53, 62 + b), (46, 72 + b), (38, 66 + b), (30, 73 + b), (24, 63 + b)], mail)
    for y in range(34, 64, 4):
        for x in range(28, 52, 4):
            c.dot(x + (y // 4 % 2) * 2, y + b, mail[1])
            c.dot(x + 1 + (y // 4 % 2) * 2, y - 1 + b, mail[4])
    c.poly([(23.6, 52 + b), (53.6, 51 + b), (53.8, 56 + b), (23.4, 57 + b)], ramp(0x6A4A34))
    c.blob(40, 54 + b, 4, 3.6, GOLD)
    # Fur on the shoulders
    for x in range(22, 57, 4):
        c.blob(x, 30 + b + abs(39 - x) * 0.1, 4.2, 4.4, ramp(0x7A7480))
    # Head: a dead face with a long beard
    c.blob(41, 17 + b, 9, 10, skin)
    c.poly([(34, 20 + b), (50, 20 + b), (49, 30 + b), (44, 43 + b), (39, 46 + b), (35, 34 + b)], ramp(0xB4BCC0, 6))
    for x in (38, 42, 46):
        c.line(x, 24 + b, x - 0.6, 38 + b, (120, 130, 142))
    c.poly([(37, 13 + b), (50, 13 + b), (50, 17.6 + b), (37, 17.6 + b)], ramp(0x3A4A4A), -0.2)
    for x in (40, 46):
        c.dots([(x, 15 + b), (x + 1, 15 + b), (x, 16 + b), (x + 1, 16 + b)], glow)
    c.line(43.5, 15 + b, 43.5, 20 + b, skin[1])
    # Crown
    c.poly([(31, 13 + b), (29, 2 + b), (34, 7 + b), (36.6, 0 + b), (41, 6.6 + b), (45.4, 0 + b), (48, 7 + b), (53, 2 + b), (51.6, 13 + b)], GOLD, -0.05)
    for x in (35, 41, 47):
        c.dots([(x, 10 + b), (x, 9 + b)], glow)
    # A large sword in front
    if aims:
        hand = (20, 26 + b)
        tip = (4, -4 + b)
    else:
        hand = (20 - s * 0.6, 54 + b)
        tip = (6 - s * 0.6, 14 + b)
    dx, dy = tip[0] - hand[0], tip[1] - hand[1]
    length = math.hypot(dx, dy)
    ux, uy = dx / length, dy / length
    c.poly([(hand[0] + uy * 3, hand[1] - ux * 3), (hand[0] + dx * 0.9 + uy * 2.6, hand[1] + dy * 0.9 - ux * 2.6), tip,
            (hand[0] + dx * 0.9 - uy * 2.6, hand[1] + dy * 0.9 + ux * 2.6), (hand[0] - uy * 3, hand[1] + ux * 3)], ramp(0x9FD8C0, 6), 0.05)
    c.line(hand[0] + ux * 4, hand[1] + uy * 4, hand[0] + dx * 0.8, hand[1] + dy * 0.8, (220, 255, 236))
    c.limb(hand[0] + uy * 7, hand[1] - ux * 7, hand[0] - uy * 7, hand[1] + ux * 7, 1.6, 1.6, GOLD)
    c.limb(*hand, hand[0] - ux * 7, hand[1] - uy * 7, 1.4, 1.8, ramp(0x5A4232))
    c.limb(28, 34 + b, *hand, 6, 4.4, mail, 0.08)
    c.blob(*hand, 3.8, 3.8, skin)
    return c


# The lindworm looks to the right, and is turned by the game. So it is lit from above only
# a little, and mostly from its middle.

SCALE = ramp(0x2F6B66, 7)
BACK = ramp(0x24525A, 7)
FIN = ramp(0xB0483C, 6)


def ridge(c, x, y, width, height, r):
    """Scales in rows, as seen from above."""
    for row in range(-3, 4):
        for column in range(-6, 7):
            px = x + column * 5 + (row % 2) * 2.5
            py = y + row * 4.4
            u, v = (px - x) / width, (py - y) / height
            if u * u + v * v < 0.86 and c.inside_at(px, py):
                c.dot(px, py, SCALE[1])
                c.dot(px + 1, py - 1, SCALE[5])
                c.dot(px + 1, py + 1, SCALE[1])


def inside_at(self, x, y):
    x, y = int(x), int(y)
    return 0 <= x < self.width and 0 <= y < self.height and self.pixels[y, x, 3] > 0


Canvas.inside_at = inside_at


def tube(c, x, y, rx, ry):
    """A piece of the body from above: bright in the middle and dark at both sides."""
    dx, dy = (c.x - x) / rx, (c.y - y) / ry
    mask = dx * dx + dy * dy <= 1
    c.shaded(mask, 0.86 - abs(dy) ** 1.6 * 0.86 - dy * 0.08, SCALE)


def body():
    c = Canvas(52, 52)
    for side in (-1, 1):
        c.poly([(20, 26 + side * 15), (8, 26 + side * 25), (30, 26 + side * 17)], FIN, 0.05 * -side)
    tube(c, 26, 26, 20, 18.4)
    ridge(c, 26, 26, 20, 18, 0)
    c.poly([(38, 26), (22, 20.6), (10, 26), (22, 31.4)], FIN, 0.1, slope=(0, -0.9))
    c.line(12, 26, 36, 26, FIN[5])
    return c.outline()


def tail():
    c = Canvas(64, 40)
    c.limb(50, 20, 10, 20, 11, 2.4, SCALE)
    mask = c.solid()
    c.shaded(mask, 0.82 - (abs(c.y - 20) / (2.6 + c.x * 0.19)) ** 1.6 * 0.8, SCALE)
    ridge(c, 36, 20, 22, 10, 0)
    c.poly([(16, 20), (2, 7), (9, 20), (2, 33)], FIN, 0.05, slope=(-0.3, -0.7))
    c.poly([(54, 20), (40, 17), (26, 20), (40, 23)], FIN, 0.1, slope=(0, -0.9))
    return c.outline()


def head(opens, bright=False):
    c = Canvas(88, 72)
    m = 36
    # Horns that lie back
    for side in (-1, 1):
        c.limb(34, m + side * 15, 14, m + side * 25, 4.4, 2.8, BONE)
        c.limb(14, m + side * 25, 3, m + side * 23, 2.8, 0.9, BONE)
        c.poly([(28, m + side * 14), (8, m + side * 17), (24, m + side * 6)], FIN, 0.05)
    # The jaw opens on both sides, as seen from above
    gap = 5 if opens else 0
    if opens:
        c.poly([(44, m - 11), (80, m - 7), (84, m), (80, m + 7), (44, m + 11)], ramp(0x7A2030, 5), -0.05, slope=(-0.6, 0))
        c.limb(56, m, 82, m, 1.6, 1.2, ramp(0xE0606A))
        c.line(82, m, 87, m - 3, (224, 96, 106))
        c.line(82, m, 87, m + 3, (224, 96, 106))
    for side in (-1, 1):
        c.poly([(30, m + side * 2), (46, m + side * (19 + gap * 0.4)), (66, m + side * (13 + gap)), (80, m + side * (8 + gap)), (83, m + side * (3 + gap)), (62, m + side * (1 + gap)), (44, m)], SCALE, 0.12 if side < 0 else -0.02, slope=(-0.2, -0.5))
        # Teeth
        for x in range(60, 82, 5):
            y = m + side * ((1 + gap) + (3 if opens else 0))
            if opens:
                c.poly([(x - 1.6, y), (x + 1.6, y), (x, y - side * 4)], BONE, 0.2)
    c.blob(38, m, 17, 18, SCALE, light=0.02)
    if not opens:
        c.poly([(40, m - 12), (66, m - 10), (80, m - 6), (84, m), (80, m + 6), (66, m + 10), (40, m + 12)], SCALE, 0.04, slope=(-0.1, -0.8))
        c.line(58, m + 9.6, 80, m + 6, SCALE[0])
        c.line(58, m - 9.6, 80, m - 6, SCALE[0])
        for x in (64, 70, 76):
            for side in (-1, 1):
                c.dot(x, m + side * (10 - (x - 58) * 0.17), BONE[4])
                c.dot(x, m + side * (11 - (x - 58) * 0.17), BONE[3])
    ridge(c, 36, m, 16, 16, 0)
    # A crest on its brow, eyes and nostrils
    c.poly([(58, m), (40, m - 5), (18, m), (40, m + 5)], FIN, 0.1, slope=(0, -0.9))
    for side in (-1, 1):
        y = m + side * 10.6
        c.poly([(42, y - side * 1), (56, y - side * 3.4), (54, y + side * 2.4), (44, y + side * 3)], ramp(0x1A2A30), -0.2)
        c.blob(49.6, y, 3.9, 2.3, ramp(0xF2B83A), light=0.25)
        c.line(49.5, y - 1.4, 49.5, y + 1.4, (24, 12, 20))
        c.limb(41, y - side * 3.4, 57, y - side * 5, 1.5, 1.1, BACK, 0.15)
        c.dot(76, m + side * (3 + gap), (14, 24, 30))
        c.dot(77, m + side * (3 + gap), (14, 24, 30))
    return c.outline()


def draw():
    keep("troll_king", [troll_king(step) for step in range(5)], (51, 97, 36, 6))
    keep("barrow_king", [barrow_king(step) for step in range(5)], (38, 92, 22, 3.4))
    closed, opened = head(False), head(True)
    save("worm_head", [closed, opened, closed.white()], walk=dict(frames=[0, 0], speed=1),
         aim=dict(frames=[1, 1], speed=1), hit=dict(frames=[2, 2], speed=1))
    for name, part in [("worm_body", body()), ("worm_tail", tail())]:
        save(name, [part, part.white()], walk=dict(frames=[0, 0], speed=1), hit=dict(frames=[1, 1], speed=1))
