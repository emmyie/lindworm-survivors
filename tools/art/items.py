"""Pictures of weapons, charms, their evolutions, and of what the shop sells. 20 by 20."""

import math

from .kit import Canvas, ramp, save

WOOD, STEEL, GOLD = ramp(0x8A5C38), ramp(0x9AA6BA), ramp(0xE0AC45)
BONE, RED, LEAF = ramp(0xDCD0B4), ramp(0xB8403C), ramp(0x6FAE48)
ICE, STONE, LEATHER = ramp(0x8FCBF2), ramp(0x7E8490), ramp(0x7A4E34)


def bow(c, wood=WOOD, string=(214, 210, 196)):
    points = [(6, 2.4), (11.6, 4.4), (14.6, 8.4), (15.6, 13.4), (17.4, 17.4)]
    for first, second in zip(points, points[1:]):
        c.limb(*first, *second, 1.15, 1.15, wood, 0.05)
    c.line(6, 2.6, 17, 17, string)


def arrow(c, tip=STEEL, feather=RED):
    c.line(4, 16.4, 15, 5.4, WOOD[3])
    c.poly([(17.4, 2.6), (16.6, 7.6), (12.4, 3.4)], tip, 0.15)
    c.poly([(3, 14), (2, 18), (6.4, 17), (5.6, 14.4)], feather)


def axe(c, steel=STEEL, wood=WOOD):
    c.limb(5, 17.4, 13, 3.4, 1.1, 1.1, wood)
    c.poly([(10.6, 3), (17.6, 2), (18.4, 11.4), (13.4, 9.6), (10, 8.4)], steel, 0.05)
    c.line(17.4, 2.6, 18, 10.4, (236, 242, 250))


def sword(c, blade=STEEL, hilt=GOLD):
    c.poly([(16.6, 1.6), (18.4, 3.4), (8.6, 14), (6, 11.4)], blade, 0.08)
    c.line(16.4, 3.6, 8, 12, (240, 246, 252))
    c.limb(3.6, 9.4, 10.6, 16.4, 1.2, 1.2, hilt)
    c.limb(6, 14, 3, 17, 1.2, 1.5, LEATHER)


def rune(c, cx, cy, size, light):
    c.poly([(cx - 3 * size, cy - 3.4 * size), (cx + 1.6 * size, cy - 4.4 * size), (cx + 3.6 * size, cy + size),
            (cx + 1.4 * size, cy + 4.4 * size), (cx - 3 * size, cy + 3.4 * size)], STONE)
    c.line(cx - 0.6, cy - 2.4 * size, cx - 0.6, cy + 2.4 * size, light)
    c.line(cx - 0.6, cy - 2 * size, cx + 1.4 * size, cy - 0.4, light)


def runes(c, light=(110, 235, 225)):
    rune(c, 6.4, 6.4, 1, light)
    rune(c, 14, 8, 1, light)
    rune(c, 9.6, 14.4, 1, light)


def hammer(c, metal=STEEL, light=(150, 200, 255)):
    c.poly([(3.6, 7.4), (16.4, 7.4), (16.4, 14), (13, 16.4), (7, 16.4), (3.6, 14)], metal, 0.05)
    c.limb(10, 7, 10, 3.6, 1.4, 1.3, LEATHER)
    c.blob(10, 2.6, 1.8, 1.6, metal)
    c.path([(8, 9), (11, 11), (9, 12), (12, 14.6)], light)


def flask(c, fire=ramp(0xF07A2A)):
    c.blob(10, 12.4, 6, 5.8, fire, light=0.08)
    c.limb(10, 7, 10, 4.4, 1.9, 1.9, ramp(0x9FB4B8))
    c.limb(8.6, 3, 11.4, 3, 1.2, 1.2, WOOD)
    c.dots([(7, 10), (7, 11), (8, 9)], (255, 240, 190))


def staff(c):
    c.limb(5, 18, 12, 7.4, 1.1, 1.1, WOOD)
    for angle in range(0, 360, 60):
        x, y = math.cos(math.radians(angle)), math.sin(math.radians(angle))
        c.limb(13.4, 5.6, 13.4 + x * 4.2, 5.6 + y * 4.2, 1.1, 0.7, ICE, 0.12)
    c.blob(13.4, 5.6, 1.8, 1.8, ramp(0xE6F4FF), light=0.2)


def horn(c, bone=BONE, band=GOLD):
    points = [(3.6, 5), (5, 10), (9, 13.6), (14, 13)]
    radii = [0.9, 1.7, 2.7, 3.6]
    for (first, r0), (second, r1) in zip(zip(points, radii), zip(points[1:], radii[1:])):
        c.limb(*first, *second, r0, r1, bone)
    c.blob(16.4, 11.6, 2.2, 4.2, band, tilt=-0.2)
    c.blob(16.8, 11.4, 1.1, 2.8, [(40, 28, 30)] * 2, tilt=-0.2)
    c.line(6.6, 8, 4.4, 11, band[3])


def raven(c, colors=ramp(0x3E4668), eye=(255, 90, 80), dx=0, dy=0):
    c.poly([(2 + dx, 16 + dy), (7 + dx, 9 + dy), (13 + dx, 8 + dy), (12 + dx, 14 + dy), (6 + dx, 18 + dy)], colors)
    c.blob(13 + dx, 6.6 + dy, 3.6, 3.4, colors, light=0.05)
    c.poly([(15.6 + dx, 5.4 + dy), (19.4 + dx, 7.6 + dy), (15.4 + dx, 8.6 + dy)], ramp(0xC9A24A))
    c.dot(14 + dx, 6 + dy, eye)
    c.line(6 + dx, 12 + dy, 11 + dx, 11 + dy, colors[0])
    c.line(5 + dx, 14 + dy, 10 + dx, 13.4 + dy, colors[0])


def wreath(c, leaf=LEAF, berry=(220, 90, 90)):
    for angle in range(0, 360, 30):
        x, y = math.cos(math.radians(angle)), math.sin(math.radians(angle))
        c.blob(10 + x * 6.2, 10 + y * 6.2, 2.9, 1.7, leaf, tilt=math.radians(angle + 60))
    for angle in range(15, 360, 90):
        x, y = math.cos(math.radians(angle)), math.sin(math.radians(angle))
        c.blob(10 + x * 6, 10 + y * 6, 1.2, 1.2, ramp((berry[0] << 16) | (berry[1] << 8) | berry[2]), light=0.1)


def whetstone(c):
    c.poly([(3, 12), (12, 4), (17.4, 8), (8, 16.6)], STONE, 0.05)
    c.poly([(3, 12), (8, 16.6), (8, 18.4), (3, 14)], STONE, -0.25)
    c.poly([(8, 16.6), (17.4, 8), (17.4, 10), (8, 18.4)], STONE, -0.35)
    c.line(7, 11.4, 12, 7, (220, 226, 236))


def feather(c, colors=ramp(0x46507A)):
    c.poly([(17, 2), (17.4, 7), (11, 14.6), (6, 15.6), (5.4, 12), (10, 5)], colors, 0.05)
    c.line(3, 18, 16, 3.4, (206, 206, 216))
    c.line(9, 8, 10.4, 10, colors[0])
    c.line(12, 5.4, 13.4, 7.4, colors[0])


def moon_dial(c):
    c.blob(10, 10, 7.8, 7.8, GOLD)
    c.blob(10, 10, 5.8, 5.8, ramp(0x2C3458))
    c.blob(9.6, 10, 3.8, 3.8, ramp(0xE8E8F4), light=0.1)
    c.blob(11.4, 9, 3.2, 3.2, [ramp(0x2C3458)[2]] * 2)
    for angle in range(0, 360, 90):
        x, y = math.cos(math.radians(angle)), math.sin(math.radians(angle))
        c.dot(10 + x * 6.8, 10 + y * 6.8, (90, 58, 30))


def amber(c):
    c.poly([(10, 2), (15.6, 6), (16.4, 13), (10.6, 18), (4, 14), (4, 6.6)], ramp(0xE8942C), 0.08)
    c.dots([(10, 10), (11, 10), (9, 9), (12, 9), (9, 11), (12, 11), (10, 9), (11, 11)], (90, 40, 22))
    c.line(6.6, 6.6, 9.6, 4.4, (255, 232, 170))


def mead(c):
    horn(c, ramp(0xA87A4C), STEEL)
    c.blob(16.6, 9, 1.8, 1.4, ramp(0xF6EBC8), light=0.2)


def herbs(c):
    for dx, tilt in [(-3.4, -0.5), (0, 0), (3.4, 0.5)]:
        c.line(10, 17.6, 10 + dx, 6, (74, 110, 56))
        for step in range(4):
            y = 13 - step * 2.8
            x = 10 + dx * (17.6 - y) / 11.6
            c.blob(x - 1.4, y, 1.7, 1.1, LEAF, tilt=0.5)
            c.blob(x + 1.4, y - 0.8, 1.7, 1.1, LEAF, tilt=-0.5)
    c.limb(7.6, 15, 12.4, 15, 1.2, 1.2, RED)
    c.dots([(6, 4), (10, 2), (14, 4)], (250, 236, 150))


def mail(c):
    c.poly([(3, 4), (7.6, 2.6), (10, 4.6), (12.4, 2.6), (17, 4), (18.4, 9), (15, 10), (15, 17.6), (5, 17.6), (5, 10), (1.6, 9)], STEEL)
    for y in range(6, 17, 2):
        for x in range(6, 15, 2):
            c.dot(x + (y // 2) % 2, y, STEEL[1])
    c.line(5, 13.4, 15, 13.4, LEATHER[2])
    c.dot(10, 13.4, GOLD[4])


def boots(c):
    for dx, light in [(6, -0.12), (0, 0.04)]:
        c.poly([(3 + dx, 3), (8.4 + dx, 3), (8.4 + dx, 11), (12.4 + dx, 13.6), (12.4 + dx, 16.6), (3 + dx, 16.6)], ramp(0x7E6A5E), light)
        c.limb(3.4 + dx, 3.6, 8 + dx, 3.6, 1.5, 1.5, ramp(0xD6D2CC), light)
        c.line(3 + dx, 16.6, 12 + dx, 16.6, LEATHER[0])


def eye(c):
    c.poly([(1.6, 10), (6, 5), (14, 5), (18.4, 10), (14, 15), (6, 15)], ramp(0xE8E4DA), 0.1)
    c.blob(10, 10, 4.2, 4.2, ramp(0x3C8FA8))
    c.blob(10, 10, 2, 2, [(18, 16, 28)] * 2)
    c.dot(9, 8, (255, 255, 255))
    c.line(4, 4.6, 16, 4.6, GOLD[2])


def knot(c):
    for dx in (-3.4, 3.4):
        for angle in range(0, 360, 12):
            x, y = math.cos(math.radians(angle)), math.sin(math.radians(angle))
            colors = GOLD if dx < 0 else STEEL
            c.blob(10 + dx + x * 4.2, 10 + y * 4.8, 1.3, 1.3, colors, light=-y * 0.1)
    for angle in range(-40, 50, 12):
        x, y = math.cos(math.radians(angle)), math.sin(math.radians(angle))
        c.blob(6.6 + x * 4.2, 10 + y * 4.8, 1.3, 1.3, GOLD) if angle > 0 else None


def tale(c):
    c.poly([(3.4, 4), (16, 4), (16, 16), (3.4, 16)], ramp(0xD8C49A), 0.05)
    c.limb(3.6, 3.6, 16.4, 3.6, 1.8, 1.8, ramp(0xC2A878))
    c.limb(3.6, 16.6, 16.4, 16.6, 1.8, 1.8, ramp(0xC2A878))
    for y in (7, 9, 11, 13):
        c.line(5.6, y, 13.6 - y % 3, y, (110, 74, 60))
    c.blob(13.6, 14.6, 2, 2, RED)


def clover(c):
    c.line(10, 11, 13, 18, (74, 110, 56))
    for dx, dy in [(-3, -3), (3, -3), (-3, 3), (3, 3)]:
        c.blob(10 + dx, 8.6 + dy, 3.1, 3.1, LEAF, light=0.05)
        c.dot(10 + dx * 0.8, 8.6 + dy * 0.8, (170, 220, 130))


def evolved(picture, color, *args):
    def paint(c):
        picture(c, *args)
    paint.glow = color
    return paint


def two_ravens(c):
    raven(c, ramp(0x5A648E), (120, 220, 255), 0.4, -2.4)
    c.outline()
    raven(c, ramp(0x343C5C), (255, 200, 90), -1, 2)


def winter(c):
    for angle in range(0, 360, 60):
        x, y = math.cos(math.radians(angle + 30)), math.sin(math.radians(angle + 30))
        c.limb(10, 10, 10 + x * 8, 10 + y * 8, 1.3, 0.8, ICE, 0.12)
        for turn in (-40, 40):
            a, b = math.cos(math.radians(angle + 30 + turn)), math.sin(math.radians(angle + 30 + turn))
            c.line(10 + x * 5, 10 + y * 5, 10 + x * 5 + a * 3, 10 + y * 5 + b * 3, (220, 240, 255))
    c.blob(10, 10, 2.2, 2.2, ramp(0xF0FAFF), light=0.2)


def elder(c):
    rune(c, 10, 10, 1.9, (190, 140, 255))
    c.line(9.4, 6, 12.6, 9, (240, 220, 255))


def ullr(c):
    bow(c, GOLD, (255, 248, 210))
    c.line(4, 17, 14, 6, (255, 244, 190))
    c.poly([(16.6, 3.4), (15.6, 8), (11.8, 4.4)], ramp(0xFFF0B0), 0.2)


ITEMS = [
    lambda c: (bow(c), arrow_small(c)), axe, sword, runes, hammer, flask, staff, horn, raven, wreath,
    evolved(ullr, (255, 220, 120)),
    evolved(axe, (255, 90, 70), ramp(0xD8584C), LEATHER),
    evolved(sword, (255, 70, 90), ramp(0xD24A5A), ramp(0x4A3440)),
    evolved(elder, (170, 120, 255)),
    evolved(hammer, (130, 190, 255), GOLD, (255, 255, 230)),
    evolved(flask, (255, 150, 60), ramp(0xFFC23A)),
    evolved(winter, (140, 200, 255)),
    evolved(horn, (255, 210, 110), GOLD, RED),
    evolved(two_ravens, (150, 170, 255)),
    evolved(wreath, (150, 255, 190), ramp(0x5E7E8E), (150, 255, 200)),
    whetstone, feather, moon_dial, amber, mead, herbs, mail, boots, eye, knot, tale, clover,
]


def arrow_small(c):
    c.line(4, 17, 12, 8, (222, 214, 190))
    c.poly([(14, 5.4), (13.4, 9.6), (9.8, 6.4)], STEEL, 0.2)


# The shop

def fist(c):
    c.poly([(4, 8), (7, 4), (14, 4), (16.6, 8), (15.6, 14), (6, 14.6)], ramp(0xD9A07A))
    for x in (8, 11, 14):
        c.line(x, 5, x, 9, ramp(0xD9A07A)[0])
    c.poly([(6, 14), (15, 14), (15, 18.4), (6, 18.4)], LEATHER)


def heart(c):
    c.poly([(10, 17.6), (2.4, 9.6), (2.6, 5), (6, 3), (10, 6), (14, 3), (17.4, 5), (17.6, 9.6)], RED, 0.05)
    c.dots([(5, 6), (6, 5), (5, 7)], (255, 200, 190))


def shield(c):
    c.blob(10, 10, 8, 8, ramp(0x4F6E86))
    c.poly([(10, 2.4), (10, 10), (2.4, 10), (4.6, 4.6)], RED)
    c.poly([(10, 10), (17.6, 10), (15.4, 15.4), (10, 17.6)], RED, -0.1)
    c.blob(10, 10, 2.6, 2.6, STEEL)


def drop(c):
    herbs(c)
    c.poly([(14.6, 9), (18, 14.4), (14.8, 18), (11.4, 14.6)], RED, 0.1)


def glass(c):
    c.poly([(5, 3.4), (15, 3.4), (10.8, 10), (15, 16.6), (5, 16.6), (9.2, 10)], ramp(0xBFD4DC), 0.1)
    c.poly([(8, 7), (12, 7), (10, 9.6)], GOLD, 0.1)
    c.poly([(10, 12), (13.4, 16), (6.6, 16)], GOLD, 0.1)
    c.limb(4, 2.8, 16, 2.8, 1.2, 1.2, WOOD)
    c.limb(4, 17.4, 16, 17.4, 1.2, 1.2, WOOD)


def rings(c):
    for r, color in [(7.6, (150, 200, 235)), (4.8, (190, 226, 250)), (2, (240, 250, 255))]:
        for angle in range(0, 360, 6):
            c.dot(10 + math.cos(math.radians(angle)) * r, 10 + math.sin(math.radians(angle)) * r, color)


def hand(c):
    c.limb(3, 17, 8, 12, 2.6, 2.4, ramp(0xD9A07A))
    for x, y in [(15.6, 3.6), (17.4, 7), (17, 11), (9, 4.4)]:
        c.limb(9.6, 10.4, x, y, 1.6, 1.1, ramp(0xD9A07A), 0.05)


def book(c):
    c.poly([(3, 4), (15, 2.6), (17.4, 14), (5, 17)], ramp(0x4A6A9A))
    c.poly([(5, 17), (17.4, 14), (17.4, 16), (5.4, 18.6)], ramp(0xE8E0C8), 0.1)
    c.line(5.4, 4, 7.4, 16, GOLD[2])
    c.poly([(10, 6), (13, 9), (11, 12.4), (8.6, 9.4)], GOLD, 0.15)


def coins(c):
    for x, y in [(6.6, 14.6), (13.4, 14.6), (10, 10), (10, 5.4)]:
        c.blob(x, y, 4, 2.6, GOLD, light=0.08)
        c.line(x - 1.6, y, x + 1.6, y, GOLD[1])


def dice(c):
    c.poly([(3, 7), (10, 3), (17, 7), (10, 11)], BONE, 0.2)
    c.poly([(3, 7), (10, 11), (10, 18), (3, 14)], BONE, 0)
    c.poly([(17, 7), (10, 11), (10, 18), (17, 14)], BONE, -0.2)
    c.dots([(10, 7), (5, 10), (7, 14), (12, 14), (14, 11), (13, 12)], (70, 40, 46))


def phoenix(c):
    c.poly([(10, 8), (2, 2.6), (4, 11), (9, 14), (8, 18.4), (10, 16.6), (12, 18.4), (11, 14), (16, 11), (18, 2.6)], ramp(0xF08030), 0.1)
    c.blob(10, 7, 2.4, 2.6, ramp(0xFFC850), light=0.15)
    c.dot(10, 7, (60, 20, 20))


def twins(c):
    for dx, light in [(5, -0.1), (0, 0.05)]:
        c.line(3 + dx, 17, 11 + dx, 6, WOOD[3])
        c.poly([(13 + dx, 2.6), (13 + dx, 8), (8.6 + dx, 5)], GOLD, light + 0.1)


GIFTS = [fist, heart, shield, drop, glass, rings, lambda c: boots(c), hand, book, coins, clover, dice, phoenix, twins]


def finished(paint):
    c = Canvas(20, 20)
    paint(c)
    c.outline()
    if hasattr(paint, "glow"):
        c.glow(paint.glow, 3, 150)
    return c


def draw():
    save("items", [finished(paint) for paint in ITEMS], 8)
    save("gifts", [finished(paint) for paint in GIFTS], 7)
