"""The six heroes. 32 by 32 pixels, looking to the right."""

import math

from .kit import Canvas, ramp, save

SKIN = ramp(0xD9A07A)
BOOT = ramp(0x4A3428)
STEEL = ramp(0x8E9AAE)
WOOD = ramp(0x7A5234)
GOLD = ramp(0xD9A441)


def figure(step, look):
    """One frame. `step` is from 0 to 3, or None for standing."""
    c = Canvas(32, 32)
    swing = 0 if step is None else [0, 1, 0, -1][step] * 3
    bob = 0 if step is None else [0, -1, 0, -1][step]
    top = 1 + bob
    cloth, trim = ramp(look["cloth"]), ramp(look["trim"])
    cloak = ramp(look["cloak"])

    # The cloak swings behind.
    sway = -swing * 0.5
    c.poly([(11, 13 + top), (18, 12 + top), (17, 25 + top), (8 + sway, 26 + top)], cloak, -0.1)
    look["back"](c, top) if "back" in look else None
    # The arm that is further away.
    c.limb(18, 15 + top, 21 + swing * 0.4, 19 + top, 1.6, 1.4, ramp(look["cloth"]), -0.25)
    # Legs
    c.limb(14, 21 + top, 13.5 - swing, 26.5, 2, 1.7, ramp(look["legs"]), -0.12)
    c.limb(18, 21 + top, 18 + swing, 26.5, 2, 1.7, ramp(look["legs"]))
    c.limb(13.5 - swing, 27, 15 - swing, 27.6, 1.6, 1.5, BOOT, -0.1)
    c.limb(18 + swing, 27, 19.7 + swing, 27.6, 1.6, 1.5, BOOT)
    # Body
    c.poly([(12.5, 12.5 + top), (19.5, 12.5 + top), (21, 23 + top), (11, 23 + top)], cloth)
    c.poly([(11.5, 19 + top), (20.5, 19 + top), (20.7, 21 + top), (11.3, 21 + top)], BOOT, 0.1)
    c.dot(17, 19.5 + top, GOLD[3])
    # Head
    c.blob(16.5, 8.4 + top, 4.4, 4.6, SKIN)
    c.dot(18, 8.6 + top, (24, 18, 30))
    c.dot(20, 8.6 + top, (24, 18, 30))
    look["head"](c, top)
    # Neck and shoulders, over the hair
    c.limb(12.5, 14 + top, 19.5, 14 + top, 1.7, 1.6, trim)
    # The arm in front, with a weapon
    hand = (12.5 - swing * 0.6, 20 + top)
    look["hand"](c, hand, top) if "hand" in look else None
    c.limb(12.6, 15 + top, *hand, 1.9, 1.5, cloth, 0.08)
    c.blob(*hand, 1.4, 1.4, SKIN)
    c.outline()
    return c.shadow(16, 28.6, 8, 2.4)


# Heads

def braid(c, top):
    hair = ramp(0xC98A3E)
    c.poly([(11, 11 + top), (11.5, 5 + top), (15, 2.5 + top), (20, 3.4 + top), (21.6, 6.6 + top),
            (17, 6.4 + top), (15, 9 + top), (14.5, 12 + top)], hair, 0.1)
    c.limb(12.4, 11 + top, 10.6, 18 + top, 1.7, 1.1, hair)
    c.line(9.6, 17 + top, 11.6, 17 + top, (120, 40, 44))
    # A hood that lies on the back
    c.line(12, 5 + top, 20, 4.6 + top, (90, 40, 44))


def beard(c, top):
    hair = ramp(0xB8532E)
    c.poly([(14, 9.4 + top), (21.6, 9.4 + top), (21, 13 + top), (18.4, 17 + top), (15, 14 + top)], hair)
    c.line(17, 11 + top, 20, 11 + top, (90, 34, 26))
    c.poly([(11.4, 7.4 + top), (12.6, 3 + top), (16.6, 1.2 + top), (20.6, 3 + top), (21.6, 7.2 + top)], STEEL, 0.05)
    c.line(11.6, 6.6 + top, 21, 6.6 + top, GOLD[2])
    c.limb(12.4, 4.4 + top, 9.4, 0.6 + top, 1.5, 0.6, ramp(0xD8C9A8))
    c.limb(20.4, 4.4 + top, 23.4, 0.6 + top, 1.5, 0.6, ramp(0xD8C9A8))


def crone(c, top):
    hair = ramp(0xC9CCD8)
    c.poly([(10.6, 15 + top), (11.4, 5 + top), (15, 2.4 + top), (20, 3 + top), (21.6, 6 + top),
            (16.4, 6.4 + top), (14.8, 10 + top), (14, 16 + top)], hair)
    c.line(12, 5.6 + top, 21, 5.6 + top, (70, 150, 150))
    c.dot(17, 4.6 + top, (130, 240, 230))
    # Paint around her eyes
    c.dots([(17, 8.6 + top), (19, 8.6 + top)], (60, 90, 120))


def skald(c, top):
    hair = ramp(0x3B2A26)
    c.poly([(11.4, 12 + top), (11.4, 6 + top), (15, 3.4 + top), (20, 4 + top), (21, 7 + top),
            (16, 7 + top), (14.6, 11.6 + top)], hair)
    c.poly([(10.4, 6.6 + top), (12.4, 2.6 + top), (18, 1.4 + top), (22, 4 + top), (22.4, 6 + top)],
           ramp(0x4F7A4A))
    c.limb(12.6, 3.6 + top, 7.4, 0.8 + top, 1.1, 0.5, ramp(0xD6533F))
    c.dots([(18, 10.8 + top), (19, 10.8 + top), (20, 10.8 + top)], (60, 40, 36))


def bald(c, top):
    c.poly([(13.6, 10 + top), (21.6, 10 + top), (20.6, 15.6 + top), (17.6, 17.4 + top), (14.4, 14 + top)],
           ramp(0x2E2830))
    c.line(17, 11.6 + top, 20, 11.6 + top, (200, 110, 70))
    # Goggles for the furnace
    c.line(12, 6.4 + top, 21, 6.4 + top, BOOT[1])
    c.blob(17, 6 + top, 1.6, 1.6, ramp(0xE07A30))
    c.blob(20.4, 6 + top, 1.4, 1.5, ramp(0xE07A30))
    c.dots([(14.5, 9.6 + top), (15.5, 10.6 + top)], (70, 48, 50))


def hooded(c, top):
    hood = ramp(0x3D5A3C)
    c.poly([(9.6, 14 + top), (10.8, 5 + top), (15, 1.4 + top), (19.4, 2.6 + top), (22, 7 + top),
            (21.4, 12 + top), (19, 14.6 + top)], hood)
    c.blob(17.8, 9 + top, 3.3, 3.8, [(14, 14, 20), (18, 20, 26), (24, 28, 32)])
    c.dots([(17, 8.6 + top), (20, 8.6 + top)], (190, 255, 120))
    c.limb(12, 3.4 + top, 8.4, 0.4 + top, 1.0, 0.5, WOOD)
    c.limb(18.6, 2.6 + top, 21.4, -0.4 + top, 1.0, 0.5, WOOD)


# Weapons

def bow(c, hand, top):
    x, y = hand
    points = [(x + 2, y - 9), (x - 1.6, y - 5), (x - 2.4, y), (x - 1.6, y + 5), (x + 2, y + 8)]
    for first, second in zip(points, points[1:]):
        c.limb(*first, *second, 0.95, 0.95, WOOD, 0.15)
    c.line(x + 2, y - 9, x + 2, y + 8, (200, 196, 180))


def axe(c, hand, top):
    x, y = hand
    c.limb(x + 1, y + 5, x - 3, y - 9, 0.9, 0.9, WOOD)
    c.poly([(x - 4, y - 10), (x - 9, y - 11), (x - 8.6, y - 4), (x - 2.6, y - 6)], STEEL, 0.1)


def staff(c, hand, top):
    x, y = hand
    c.limb(x + 0.5, y + 7, x - 1.5, y - 12, 0.9, 0.9, WOOD)
    c.blob(x - 1.6, y - 13, 2.4, 2.4, ramp(0x4FC4B8), light=0.1)


def horn(c, hand, top):
    x, y = hand
    c.limb(x + 1, y + 1, x - 3, y - 1, 1.0, 1.7, ramp(0xD8C9A8))
    c.limb(x - 3, y - 1, x - 5, y - 5, 1.8, 2.6, ramp(0xD8C9A8))
    c.line(x - 3.6, y - 2, x - 2, y + 0.4, GOLD[3])


def flask(c, hand, top):
    x, y = hand
    c.blob(x - 1.4, y + 2.4, 2.9, 2.9, ramp(0xF07A2A), light=0.12)
    c.limb(x - 1.4, y - 0.6, x - 1.4, y - 1.6, 1.0, 1.0, STEEL)


def twigs(c, hand, top):
    x, y = hand
    c.limb(x, y, x - 4, y - 7, 0.8, 0.6, WOOD)
    leaf = ramp(0x7CB84A)
    for dx, dy in [(-1, -3), (-4, -4), (-2, -7), (-6, -7), (-4, -9)]:
        c.blob(x + dx, y + dy, 1.5, 1.1, leaf, tilt=0.6)


def quiver(c, top):
    c.limb(9.5, 14 + top, 12, 21 + top, 1.9, 1.7, ramp(0x7A3E30))
    c.dots([(8, 11 + top), (9, 10 + top), (10, 11 + top)], (226, 222, 206))
    c.dots([(8, 12 + top), (9, 12 + top), (10, 12 + top)], (180, 80, 70))


LOOKS = {
    "ylva": dict(cloth=0x5C7048, trim=0x8A6A48, cloak=0x7A2F34, legs=0x5A4638,
                 head=braid, hand=bow, back=quiver),
    "torvald": dict(cloth=0x6A4632, trim=0x9A8A78, cloak=0x5A4A40, legs=0x3E3A46,
                    head=beard, hand=axe),
    "runa": dict(cloth=0x3E5A78, trim=0xB8BCC8, cloak=0x2C3A58, legs=0x3A3A4E,
                 head=crone, hand=staff),
    "egil": dict(cloth=0xA8843C, trim=0x4F7A4A, cloak=0x3E6A44, legs=0x5A3E34,
                 head=skald, hand=horn),
    "brand": dict(cloth=0x4A4450, trim=0xC05A2C, cloak=0x5A2A24, legs=0x2E2A34,
                  head=bald, hand=flask),
    "changeling": dict(cloth=0x4A5236, trim=0x2E4430, cloak=0x3D5A3C, legs=0x3A3428,
                       head=hooded, hand=twigs),
}


def draw():
    for name, look in LOOKS.items():
        frames = [figure(None, look)] + [figure(step, look) for step in range(4)]
        save(name, frames, stand=dict(frames=[0, 0], speed=1), walk=dict(frames=[1, 4], speed=9))
