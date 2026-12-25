"""The effects. Each gives a mono signal at 44.1 kHz of exactly its length."""

import numpy as np

from . import dsp
from . import instruments as ins
from .dsp import SR

# name: (seconds, peak in dBFS of the finished file)
TABLE = {}


def effect(seconds, peak, fade_out=0.012):
    def keep(make):
        TABLE[make.__name__] = (seconds, peak, fade_out, make)
        return make

    return keep


def _n(seconds):
    return dsp.samples(seconds)


def _put(out, x, at, level=1.0):
    """Adds `x` into `out` from the second `at` on."""
    start = _n(at)
    part = x[: max(0, len(out) - start)]
    out[start : start + len(part)] += part * level
    return out


def _noise(rng, seconds, *chain):
    return dsp.filt(dsp.noise(rng, _n(seconds)), *chain)


def _tone(seconds, f, decay, attack=0.002, shape="sine"):
    n = _n(seconds)
    freq = f if np.isscalar(f) else f
    wave = dsp.sine(freq, n) if shape == "sine" else dsp.osc(shape, freq, n, top=6000, duty=0.25)
    return wave * dsp.env_perc(n, attack, decay)


def _whoosh(rng, seconds, path, shape, q=1.6):
    n = _n(seconds)
    out = dsp.sweep(dsp.noise(rng, n), dsp.points(n, path), q=q)
    return out * dsp.points(n, shape)


def _room(x, rng, seconds=0.5, wet=0.18):
    """A little room around the big sounds, inside of the same length."""
    ir = dsp.impulse(rng, seconds)[0]
    size = 1 << int(np.ceil(np.log2(len(x) + len(ir))))
    tail = np.fft.irfft(np.fft.rfft(x, size) * np.fft.rfft(ir, size), size)[: len(x)]
    return x + tail * wet


# --- weapons --------------------------------------------------------------------


@effect(0.15, -12)
def arrow(rng):
    out = np.zeros(_n(0.15))
    string = ins.pluck(146.0, 0.12, rng, ring=0.11, bright=0.45)
    _put(out, string, 0, 0.8)
    _put(out, _whoosh(rng, 0.14, [(0, 700), (0.05, 2600), (0.14, 1200)], [(0, 0), (0.035, 1), (0.14, 0)]), 0.008, 0.9)
    return dsp.filt(out, ("lp", 6500.0), ("hp", 90.0))


@effect(0.25, -12)
def axe(rng):
    n = _n(0.25)
    t = np.arange(n) / SR
    air = dsp.sweep(dsp.noise(rng, n), dsp.points(n, [(0, 450), (0.12, 1300), (0.25, 600)]), q=2.2)
    spin = 0.25 + 0.75 * (0.5 - 0.5 * np.cos(2 * np.pi * 13.0 * t)) ** 2
    out = air * spin * dsp.points(n, [(0, 0), (0.05, 1), (0.15, 0.85), (0.25, 0)])
    return dsp.filt(out, ("lp", 4500.0), ("hp", 120.0))


@effect(0.2, -11)
def sword(rng):
    out = _whoosh(rng, 0.2, [(0, 600), (0.07, 2800), (0.2, 1000)], [(0, 0), (0.065, 1), (0.11, 0.4), (0.2, 0)], q=2.4)
    for f, level in ((1760.0, 0.07), (2640.0, 0.035)):
        _put(out, _tone(0.14, f, 0.16, 0.02), 0.045, level)
    return dsp.filt(out, ("lp", 6500.0), ("hp", 300.0))


@effect(0.6, -7, 0.08)
def thunder(rng):
    n = _n(0.6)
    out = np.zeros(n)
    crack = _noise(rng, 0.09, ("hp", 500.0), ("lp", 5200.0)) * dsp.env_perc(_n(0.09), 0.001, 0.09)
    _put(out, crack, 0.0, 1.7)
    for i in range(7):
        burst = _noise(rng, 0.03, ("bp", rng.uniform(900, 3200), 1.0)) * dsp.env_perc(_n(0.03), 0.0005, 0.025)
        _put(out, burst, 0.012 + i * 0.016 + rng.uniform(0, 0.008), 2.4 * 0.82**i)
    rumble = _noise(rng, 0.6, ("lp", 190.0, 0.9), ("lp", 420.0), ("hp", 40.0))
    rumble *= dsp.points(n, [(0, 0.2), (0.05, 1), (0.18, 0.6), (0.27, 0.8), (0.6, 0)])
    out += rumble / np.max(np.abs(rumble)) * 0.6
    out += _tone(0.6, dsp.points(n, [(0, 110), (0.2, 55), (0.6, 40)]), 0.45) * 0.45
    return np.tanh(out * 1.3)


@effect(0.4, -9, 0.05)
def flask(rng):
    n = _n(0.4)
    out = np.zeros(n)
    _put(out, _noise(rng, 0.03, ("hp", 1800.0), ("lp", 7000.0)) * dsp.env_perc(_n(0.03), 0.0005, 0.03), 0, 0.9)
    for i in range(12):
        f = rng.uniform(1900, 5400)
        _put(out, _tone(0.1, f, rng.uniform(0.03, 0.09), 0.0007), rng.uniform(0, 0.07), rng.uniform(0.08, 0.22))
    fire = dsp.sweep(dsp.noise(rng, n), dsp.points(n, [(0, 250), (0.16, 1700), (0.4, 600)]), q=0.8, kind="lp")
    fire *= dsp.points(n, [(0, 0), (0.05, 0), (0.15, 1), (0.25, 0.65), (0.4, 0)])
    out += dsp.filt(fire, ("hp", 90.0)) * 1.1
    for _ in range(14):
        _put(out, _noise(rng, 0.008, ("bp", rng.uniform(1200, 3500), 2.0)) * dsp.env_perc(_n(0.008), 0.0003, 0.008), rng.uniform(0.1, 0.34), rng.uniform(0.2, 0.7))
    return out


@effect(0.25, -13, 0.04)
def ice(rng):
    out = np.zeros(_n(0.25))
    for i, f in enumerate((1976.0, 2349.0, 1760.0, 2960.0, 2637.0, 2093.0)):
        _put(out, _tone(0.2, f * rng.uniform(0.99, 1.01), 0.17, 0.001), i * 0.017, 0.3 * 0.86**i)
    air = _noise(rng, 0.25, ("bp", 3600.0, 1.5)) * dsp.points(_n(0.25), [(0, 0), (0.03, 1), (0.25, 0)])
    out += air * 0.35
    for _ in range(9):
        _put(out, _noise(rng, 0.004, ("hp", 2500.0), ("lp", 6000.0)), rng.uniform(0, 0.12), rng.uniform(0.15, 0.4))
    return dsp.filt(out, ("hp", 900.0), ("lp", 6200.0))


@effect(0.6, -9, 0.09)
def horn(rng):
    out = np.zeros(_n(0.6))
    for f, level in ((ins.hz("D3"), 1.0), (ins.hz("A3"), 0.55), (ins.hz("D2"), 0.4)):
        _put(out, ins.horn(f, 0.48, rng, attack=0.07), 0, level)
    return _room(dsp.filt(out, ("lp", 2600.0), ("hp", 60.0)), rng, 0.4, 0.12)


@effect(0.2, -12, 0.02)
def raven(rng):
    out = np.zeros(_n(0.2))
    for at, level in ((0.0, 1.0), (0.055, 0.7)):
        flap = _noise(rng, 0.05, ("lp", 1100.0), ("hp", 150.0)) * dsp.points(_n(0.05), [(0, 0), (0.014, 1), (0.05, 0)])
        _put(out, flap, at, level * 1.4)
    n = _n(0.11)
    t = np.arange(n) / SR
    f = dsp.points(n, [(0, 480), (0.03, 560), (0.11, 430)])
    voice = dsp.osc("saw", f, top=5000) * (0.6 + 0.4 * np.sin(2 * np.pi * 68 * t))
    voice += 0.4 * dsp.noise(rng, n)
    voice = dsp.filt(voice, ("bp", 1250.0, 3.0)) + 0.6 * dsp.filt(voice, ("bp", 2200.0, 4.0))
    _put(out, voice * dsp.points(n, [(0, 0), (0.015, 1), (0.07, 0.7), (0.11, 0)]), 0.085, 0.75)
    return out


@effect(0.07, -15, 0.012)
def hit(rng):
    n = _n(0.07)
    out = _tone(0.07, dsp.points(n, [(0, 190), (0.02, 110), (0.07, 75)]), 0.07, 0.0015)
    out += _noise(rng, 0.07, ("lp", 900.0), ("hp", 120.0)) * dsp.env_perc(n, 0.001, 0.025) * 0.8
    return dsp.filt(out, ("lp", 1800.0))


@effect(0.2, -13, 0.04)
def pop(rng):
    n = _n(0.2)
    puff = dsp.sweep(dsp.noise(rng, n), dsp.points(n, [(0, 2600), (0.06, 900), (0.2, 300)]), q=0.9, kind="lp")
    out = puff * dsp.points(n, [(0, 0), (0.012, 1), (0.07, 0.45), (0.2, 0)])
    out += _tone(0.2, dsp.points(n, [(0, 240), (0.05, 420), (0.2, 420)]), 0.08, 0.004) * 0.45
    return dsp.filt(out, ("hp", 140.0), ("lp", 4000.0))


@effect(0.3, -6, 0.04)
def hurt(rng):
    n = _n(0.3)
    f = dsp.points(n, [(0, 520), (0.05, 330), (0.11, 350), (0.3, 165)])
    voice = dsp.osc("pulse", f, top=6000, duty=0.25) + 0.6 * dsp.osc("saw", f * 0.5, top=4000)
    voice = dsp.filt(voice, ("peak", 800.0, 2.0, 8.0), ("lp", 3600.0))
    out = voice * dsp.points(n, [(0, 0), (0.004, 1), (0.1, 0.8), (0.3, 0)])
    out += _tone(0.3, dsp.points(n, [(0, 160), (0.08, 60), (0.3, 50)]), 0.18) * 0.9
    out += _noise(rng, 0.3, ("lp", 3000.0), ("hp", 300.0)) * dsp.env_perc(n, 0.001, 0.06) * 0.8
    return np.tanh(out * 1.2)


@effect(0.08, -13, 0.018)
def gem(rng):
    return ins.kalimba(ins.hz("A5"), 0.08, rng, ring=0.11) + 0.35 * ins.kalimba(ins.hz("E6"), 0.08, rng, ring=0.07)


@effect(0.15, -11, 0.02)
def coin(rng):
    out = np.zeros(_n(0.15))
    _put(out, ins.bell(ins.hz("B5"), 0.07, rng, ring=0.12, hollow=False), 0, 0.8)
    _put(out, ins.bell(ins.hz("E6"), 0.11, rng, ring=0.17, hollow=False), 0.04, 1.0)
    _put(out, ins.chip(ins.hz("E6"), 0.09, rng, shape="tri"), 0.04, 0.2)
    return dsp.filt(out, ("lp", 6500.0))


@effect(0.35, -9, 0.05)
def eat(rng):
    out = np.zeros(_n(0.35))
    for at, level in ((0.0, 1.0), (0.055, 0.7)):
        crunch = _noise(rng, 0.045, ("bp", 1500.0, 0.8)) * dsp.env_perc(_n(0.045), 0.001, 0.04)
        for _ in range(6):
            _put(crunch, dsp.noise(rng, _n(0.002)), rng.uniform(0, 0.02), 0.5)
        _put(out, dsp.filt(crunch, ("lp", 4200.0)), at, level * 0.9)
    n = _n(0.24)
    f = dsp.points(n, [(0, ins.hz("D4")), (0.07, ins.hz("D4")), (0.1, ins.hz("F#4")), (0.14, ins.hz("A4")), (0.24, ins.hz("A4"))])
    warm = dsp.osc("tri", f, top=3000) + 0.4 * dsp.sine(f * 2)
    _put(out, warm * dsp.points(n, [(0, 0), (0.04, 0.7), (0.15, 1), (0.24, 0)]), 0.11, 0.8)
    return out


@effect(0.7, -10, 0.09)
def magnet(rng):
    n = _n(0.7)
    t = np.arange(n) / SR
    f = 220.0 * 2 ** (dsp.points(n, [(0, 0), (0.7, 2.6)]))
    out = dsp.sine(f) + 0.5 * dsp.sine(f * 1.5) + 0.3 * dsp.sine(f * 2.01)
    speed = dsp.points(n, [(0, 9), (0.7, 26)])
    out *= 0.55 + 0.45 * np.sin(2 * np.pi * dsp.phase_of(speed))
    out *= dsp.points(n, [(0, 0), (0.12, 0.45), (0.55, 1), (0.7, 0)]) * 0.55
    scale = [74, 76, 78, 81, 83, 86, 88, 90, 93, 95]
    for i, note in enumerate(scale):
        _put(out, ins.kalimba(ins.hz(note), 0.16, rng, ring=0.18), 0.04 + i * 0.056, 0.22 + 0.015 * i)
    return dsp.filt(out, ("lp", 5500.0), ("hp", 180.0))


@effect(0.8, -8, 0.12)
def freeze(rng):
    n = _n(0.8)
    out = np.zeros(n)
    wind = dsp.sweep(dsp.noise(rng, n), dsp.points(n, [(0, 500), (0.35, 2600), (0.8, 4200)]), q=2.0)
    out += wind * dsp.points(n, [(0, 0), (0.09, 0.9), (0.4, 0.55), (0.8, 0)])
    for i in range(70):
        at = 0.62 * rng.random() ** 0.8
        crack = _noise(rng, 0.006, ("bp", rng.uniform(1800, 5000), 3.0)) * dsp.env_perc(_n(0.006), 0.0002, 0.005)
        _put(out, crack, at, rng.uniform(0.4, 1.6))
    for i, note in enumerate((86, 93, 89, 96, 91, 98)):
        _put(out, _tone(0.3, ins.hz(note), 0.3, 0.004), 0.08 + i * 0.075, 0.13)
    out += _tone(0.8, dsp.points(n, [(0, 130), (0.8, 70)]), 0.5, 0.01) * 0.35
    return dsp.filt(out, ("lp", 6000.0), ("hp", 70.0))


@effect(0.9, -5, 0.15)
def blast(rng):
    n = _n(0.9)
    out = _tone(0.9, dsp.points(n, [(0, 130), (0.08, 62), (0.9, 32)]), 0.85, 0.002) * 1.0
    body = dsp.sweep(dsp.noise(rng, n), dsp.points(n, [(0, 4500), (0.08, 1500), (0.3, 500), (0.9, 130)]), q=0.7, kind="lp")
    out += body * dsp.points(n, [(0, 0), (0.002, 1.5), (0.09, 0.9), (0.3, 0.5), (0.45, 0.6), (0.9, 0)])
    for i in range(6):
        burst = _noise(rng, 0.025, ("bp", rng.uniform(700, 2800), 1.0)) * dsp.env_perc(_n(0.025), 0.0004, 0.02)
        _put(out, burst, 0.01 + i * 0.022, 1.4 * 0.75**i)
    return _room(np.tanh(dsp.filt(out, ("hp", 32.0)) * 1.4), rng, 0.6, 0.12)


# --- rewards and menus ----------------------------------------------------------


@effect(0.8, -7, 0.12)
def level_up(rng):
    out = np.zeros(_n(0.8))
    run = ["D5", "E5", "F#5", "A5", "B5", "D6"]
    for i, note in enumerate(run):
        at = i * 0.055
        _put(out, ins.bell(ins.hz(note), 0.3, rng, ring=0.35, hollow=False), at, 0.55)
        _put(out, ins.chip(ins.hz(note), 0.06, rng), at, 0.3)
    for note, level in (("D5", 0.5), ("F#5", 0.35), ("A5", 0.35), ("D6", 0.55)):
        _put(out, ins.bell(ins.hz(note), 0.46, rng, ring=0.75, hollow=False), 0.34, level)
    for note in ("D4", "A4"):
        _put(out, ins.horn(ins.hz(note), 0.33, rng, attack=0.025), 0.33, 0.5)
    return _room(dsp.filt(out, ("lp", 6000.0), ("hp", 150.0)), rng, 0.5, 0.14)


@effect(1.6, -7, 0.25)
def chest(rng):
    out = np.zeros(_n(1.6))
    n = _n(0.22)
    creak = dsp.osc("saw", dsp.points(n, [(0, 62), (0.22, 118)]), top=3000)
    creak = dsp.filt(creak, ("bp", 900.0, 3.0)) * dsp.points(n, [(0, 0), (0.05, 1), (0.22, 0)])
    _put(out, creak, 0.0, 1.0)
    _put(out, ins.membrane(rng, 85.0, 0.4, slap=0.5), 0.18, 0.8)
    run = ["D4", "A4", "D5", "E5", "F#5", "A5", "B5", "D6", "E6", "F#6", "A6"]
    for i, note in enumerate(run):
        at = 0.22 + i * 0.072
        _put(out, ins.kalimba(ins.hz(note), 0.5, rng, ring=0.6), at, 0.5)
        _put(out, ins.chip(ins.hz(note), 0.07, rng, shape="tri"), at, 0.22)
    for note, level in (("D5", 0.4), ("F#5", 0.3), ("A5", 0.3), ("D6", 0.35)):
        _put(out, ins.bell(ins.hz(note), 0.55, rng, ring=0.8, hollow=False), 1.03, level)
    for note in ("D3", "A3", "F#4"):
        _put(out, ins.strings(ins.hz(note), 0.9, rng, attack=0.35), 0.55, 0.55)
    for _ in range(26):
        f = ins.hz(int(rng.choice([98, 100, 102, 105, 107])))
        _put(out, _tone(0.09, f, 0.08, 0.002), rng.uniform(0.5, 1.4), rng.uniform(0.02, 0.07))
    return _room(dsp.filt(out, ("lp", 6200.0), ("hp", 70.0)), rng, 0.8, 0.16)


@effect(1.8, -5, 0.3)
def evolve(rng):
    n = _n(1.8)
    out = np.zeros(n)
    _put(out, ins.war_drum(rng), 0.0, 1.1)
    _put(out, _tone(0.7, dsp.points(_n(0.7), [(0, 75), (0.3, 40), (0.7, 36)]), 0.7), 0.0, 0.6)
    chord = np.zeros(n)
    for i, note in enumerate(("D2", "A2", "D3", "A3", "E4", "F#4", "A4", "D5")):
        _put(chord, ins.strings(ins.hz(note), 1.6, rng, attack=0.3), 0.03 + 0.015 * i, 0.55)
    for note in ("D3", "A3", "D4"):
        _put(chord, ins.horn(ins.hz(note), 1.45, rng, attack=0.25), 0.12, 0.45)
    chord = dsp.sweep(chord, dsp.points(n, [(0, 250), (0.9, 4200), (1.8, 3000)]), q=0.7, kind="lp")
    out += chord * dsp.points(n, [(0, 0.5), (0.9, 1), (1.4, 0.85), (1.8, 0)])
    for i, note in enumerate(("A5", "D6", "E6", "F#6", "A6")):
        _put(out, ins.bell(ins.hz(note), 0.8, rng, ring=1.0, hollow=False), 0.62 + i * 0.09, 0.22)
    return _room(dsp.filt(out, ("hp", 35.0), ("lp", 6500.0)), rng, 0.9, 0.18)


@effect(0.05, -20, 0.012)
def move(rng):
    out = _tone(0.05, ins.hz("A5"), 0.035, 0.003)
    out += _noise(rng, 0.05, ("bp", 2200.0, 1.5)) * dsp.env_perc(_n(0.05), 0.001, 0.012) * 0.25
    return out


@effect(0.15, -12, 0.03)
def press(rng):
    out = np.zeros(_n(0.15))
    _put(out, ins.kalimba(ins.hz("D5"), 0.08, rng, ring=0.12), 0, 0.8)
    _put(out, ins.kalimba(ins.hz("A5"), 0.11, rng, ring=0.18), 0.04, 1.0)
    _put(out, ins.membrane(rng, 180.0, 0.07, slap=0.4, ring=0.06), 0, 0.35)
    return out


@effect(0.35, -9, 0.05)
def buy(rng):
    out = np.zeros(_n(0.35))
    for at, note, level in ((0.0, "B5", 0.6), (0.035, "F#6", 0.45), (0.075, "E6", 0.6), (0.11, "B6", 0.35)):
        _put(out, ins.bell(ins.hz(note), 0.14, rng, ring=0.14, hollow=False), at, level)
    _put(out, ins.membrane(rng, 125.0, 0.17, slap=1.2, ring=0.11, slap_hz=2600.0), 0.17, 0.75)
    return dsp.filt(out, ("lp", 6500.0))


@effect(0.2, -11, 0.025)
def deny(rng):
    out = np.zeros(_n(0.2))
    for at, note, seconds in ((0.0, "G3", 0.075), (0.085, "D3", 0.11)):
        n = _n(seconds)
        f = ins.hz(note)
        low = dsp.osc("pulse", f, n, top=3000, duty=0.5) + 0.5 * dsp.sine(f, n)
        _put(out, low * dsp.points(n, [(0, 0), (0.008, 1), (seconds * 0.6, 0.7), (seconds, 0)]), at)
    return dsp.filt(out, ("lp", 750.0), ("lp", 1400.0))


@effect(0.9, -7, 0.15)
def deed(rng):
    out = np.zeros(_n(0.9))
    # A bugle call in C: three short steps up and a long top note.
    for at, note, seconds in ((0.0, "G4", 0.09), (0.11, "C5", 0.09), (0.22, "E5", 0.13), (0.39, "G5", 0.4)):
        _put(out, ins.horn(ins.hz(note), seconds, rng, attack=0.018), at, 0.75)
        _put(out, ins.pluck(ins.hz(note), min(0.45, 0.88 - at), rng, ring=0.6, bright=0.65), at, 0.45)
    for note in ("C4", "E4"):
        _put(out, ins.horn(ins.hz(note), 0.4, rng, attack=0.03), 0.39, 0.35)
    _put(out, ins.membrane(rng, 110.0, 0.3, slap=0.5, ring=0.22), 0.39, 0.35)
    return _room(dsp.filt(out, ("lp", 5500.0), ("hp", 140.0)), rng, 0.5, 0.14)


@effect(0.8, -7, 0.15)
def relic(rng):
    n = _n(0.8)
    t = np.arange(n) / SR
    out = np.zeros(n)
    _put(out, ins.bell(ins.hz("D4"), 0.8, rng, ring=1.3), 0.0, 1.0)
    # A second bell a tritone up, late and soft: something is not right.
    _put(out, ins.bell(ins.hz("G#4"), 0.68, rng, ring=1.0), 0.12, 0.4)
    shimmer = np.zeros(n)
    for f in (ins.hz("D6"), ins.hz("D6") * 1.007, ins.hz("G#6"), ins.hz("A6") * 0.996, ins.hz("D7") * 1.003):
        shimmer += np.sin(2 * np.pi * f * t + rng.uniform(0, 6.28))
    shimmer *= 0.65 + 0.35 * np.sin(2 * np.pi * 11.0 * t)
    out += shimmer * dsp.points(n, [(0, 0), (0.25, 0.07), (0.45, 0.06), (0.8, 0)])
    return _room(dsp.filt(out, ("lp", 6000.0), ("hp", 100.0)), rng, 0.7, 0.2)


# --- the hero -------------------------------------------------------------------


@effect(0.9, -6, 0.14)
def rage(rng):
    n = _n(0.9)
    t = np.arange(n) / SR
    out = np.zeros(n)
    _put(out, ins.war_drum(rng), 0.0, 1.0)
    f = dsp.points(n, [(0, 62), (0.5, 118), (0.9, 108)])
    throat = dsp.osc("saw", f, top=5000) + 0.6 * dsp.osc("pulse", f * 0.503, top=3000, duty=0.3)
    throat += 0.35 * dsp.noise(rng, n)
    throat *= 0.65 + 0.35 * np.sin(2 * np.pi * 31 * t)
    vowel = dsp.points(n, [(0, 320), (0.55, 760), (0.9, 600)])
    growl = dsp.sweep(throat, vowel, q=2.6) + 0.55 * dsp.sweep(throat, vowel * 2.0, q=3.0)
    growl = np.tanh(growl / np.max(np.abs(growl)) * 2.5)
    out += growl * dsp.points(n, [(0, 0), (0.06, 0.15), (0.5, 0.75), (0.68, 0.6), (0.9, 0)])
    for note, level in (("D3", 0.4), ("A3", 0.3)):
        _put(out, ins.horn(ins.hz(note), 0.55, rng, attack=0.2), 0.14, level)
    return _room(dsp.filt(out, ("hp", 45.0), ("lp", 4200.0)), rng, 0.5, 0.14)


# --- foes -----------------------------------------------------------------------


@effect(1.8, -5, 0.25)
def roar(rng):
    n = _n(1.8)
    t = np.arange(n) / SR
    f = dsp.points(n, [(0, 52), (0.25, 92), (0.8, 78), (1.3, 66), (1.8, 44)])
    jitter = dsp.filt(dsp.noise(rng, n), ("lp", 28.0))
    f = f * (1 + 0.09 * jitter / np.max(np.abs(jitter)))
    throat = dsp.osc("saw", f, top=5000) + 0.7 * dsp.osc("pulse", f * 0.502, top=3000, duty=0.3)
    throat += 0.5 * dsp.noise(rng, n)
    rough = 0.55 + 0.45 * np.sin(2 * np.pi * dsp.phase_of(dsp.points(n, [(0, 24), (0.6, 36), (1.8, 19)])))
    throat *= rough
    vowel = dsp.points(n, [(0, 320), (0.45, 720), (1.1, 560), (1.8, 280)])
    out = dsp.sweep(throat, vowel, q=2.6) * 1.0 + dsp.sweep(throat, vowel * 1.9, q=3.0) * 0.55
    out += dsp.sweep(throat, vowel * 3.6, q=3.0) * 0.35 + dsp.filt(throat, ("lp", 190.0)) * 0.3
    out *= dsp.points(n, [(0, 0), (0.18, 0.85), (0.5, 1), (1.1, 0.8), (1.45, 0.5), (1.8, 0)])
    out = np.tanh(out / np.max(np.abs(out)) * 4.0)
    return _room(dsp.filt(out, ("hp", 55.0), ("lp", 3800.0)), rng, 0.7, 0.2)


@effect(0.6, -6, 0.1)
def stomp(rng):
    n = _n(0.6)
    out = _tone(0.6, dsp.points(n, [(0, 120), (0.07, 52), (0.6, 36)]), 0.5, 0.002)
    _put(out, ins.war_drum(rng)[: _n(0.6)], 0, 0.8)
    knock = _tone(0.6, dsp.points(n, [(0, 330), (0.05, 170), (0.6, 130)]), 0.16, 0.002, shape="tri")
    out += knock * 0.55
    ground = _noise(rng, 0.6, ("lp", 1500.0), ("hp", 150.0))
    out += ground * dsp.points(n, [(0, 0), (0.004, 1), (0.1, 0.35), (0.6, 0)]) * 1.1
    for _ in range(14):
        stone = _noise(rng, 0.012, ("bp", rng.uniform(500, 2200), 2.0)) * dsp.env_perc(_n(0.012), 0.0003, 0.01)
        _put(out, stone, rng.uniform(0.04, 0.35), rng.uniform(0.3, 1.0))
    return np.tanh(out * 1.3)


@effect(0.25, -10, 0.035)
def spit(rng):
    n = _n(0.25)
    out = dsp.sweep(dsp.noise(rng, n), dsp.points(n, [(0, 500), (0.04, 2900), (0.11, 900), (0.25, 450)]), q=4.0)
    out *= dsp.points(n, [(0, 0), (0.015, 1), (0.06, 0.55), (0.09, 0.8), (0.25, 0)])
    for at, f in ((0.05, 420), (0.09, 610), (0.125, 340), (0.165, 500)):
        m = _n(0.035)
        _put(out, _tone(0.035, dsp.points(m, [(0, f), (0.035, f * 1.9)]), 0.035, 0.003), at, 0.4)
    return dsp.filt(out, ("lp", 4800.0), ("hp", 180.0))


@effect(0.4, -10, 0.06)
def cast(rng):
    n = _n(0.4)
    t = np.arange(n) / SR
    air = dsp.noise(rng, n)
    path = dsp.points(n, [(0, 700), (0.2, 1800), (0.4, 900)])
    whisper = dsp.sweep(air, path, q=6.0) + 0.6 * dsp.sweep(air, path * 2.3, q=7.0)
    tone = dsp.sine(ins.hz("D3"), n) + 0.7 * dsp.sine(ins.hz("G#3"), n) + 0.35 * dsp.osc("tri", ins.hz("D4"), n)
    tone *= 0.7 + 0.3 * np.sin(2 * np.pi * 17 * t)
    out = whisper * 1.3 + tone * 0.45
    return out * dsp.points(n, [(0, 0), (0.11, 1), (0.25, 0.7), (0.4, 0)])


@effect(0.6, -11, 0.1)
def geyser(rng):
    n = _n(0.6)
    out = _tone(0.6, dsp.points(n, [(0, 105), (0.08, 62), (0.6, 45)]), 0.3, 0.006) * 0.7
    air = dsp.sweep(dsp.noise(rng, n), dsp.points(n, [(0, 350), (0.16, 1500), (0.6, 500)]), q=1.4)
    out += air * dsp.points(n, [(0, 0), (0.13, 1.0), (0.28, 0.55), (0.6, 0)]) * 1.1
    # The ghost in the fire: two thin voices that rise and waver.
    rise = dsp.points(n, [(0, 1.0), (0.6, 1.35)])
    ghost = dsp.sine(ins.hz("C5") * rise) + 0.7 * dsp.sine(ins.hz("F#5") * 1.004 * rise)
    out += ghost * dsp.points(n, [(0, 0), (0.18, 0.06), (0.6, 0)])
    return dsp.filt(out, ("lp", 4000.0), ("hp", 40.0))


@effect(0.8, -5, 0.1)
def warning(rng):
    out = np.zeros(_n(0.8))
    _put(out, ins.war_drum(rng, 0.85)[: _n(0.45)], 0.0)
    _put(out, ins.war_drum(rng, 1.0)[: _n(0.45)], 0.34)
    for at in (0.0, 0.34):
        _put(out, ins.frame_drum(rng, low=True), at, 0.8)
        _put(out, ins.membrane(rng, 145.0, 0.3, slap=1.4, ring=0.22), at, 0.7)
    return _room(np.tanh(out / np.max(np.abs(out)) * 1.8), rng, 0.45, 0.12)


# --- the end of a run -----------------------------------------------------------


@effect(4.0, -7, 0.5)
def win(rng):
    out = np.zeros(_n(4.0))
    beat = 0.25
    # A rising call, its answer, and home.
    tune = [("D4", 0, 1), ("A4", 1, 1), ("D5", 2, 1.5), ("C#5", 3.5, 0.5), ("B4", 4, 1), ("D5", 5, 1), ("E5", 6, 1.5), ("F#5", 7.5, 0.5), ("D5", 8, 6)]
    for note, at, length in tune:
        _put(out, ins.horn(ins.hz(note), length * beat, rng, attack=0.03), at * beat, 0.8)
        _put(out, ins.chip(ins.hz(note) * 2, length * beat * 0.9, rng), at * beat, 0.12)
        _put(out, ins.bowed(ins.hz(note), length * beat, rng), at * beat, 0.22)
    for notes, at, length in ((("D3", "A3", "F#4"), 0, 4), (("G3", "B3", "D4"), 4, 2), (("A3", "C#4", "E4"), 6, 2), (("D3", "A3", "D4", "F#4"), 8, 6.5)):
        for note in notes:
            _put(out, ins.strings(ins.hz(note), length * beat, rng, attack=0.06), at * beat, 0.45)
        _put(out, ins.bass(ins.hz(notes[0]) / 2, length * beat, rng), at * beat, 0.5)
    for at in (0, 2, 4, 6, 7, 7.5, 8):
        _put(out, ins.war_drum(rng, 1.0 if at in (0, 8) else 0.6), at * beat, 0.7)
    for i, note in enumerate(("D5", "F#5", "A5", "D6", "F#6", "A6")):
        _put(out, ins.bell(ins.hz(note), 1.6, rng, ring=1.8, hollow=False), 8 * beat + i * 0.085, 0.22)
    return _room(dsp.filt(out, ("hp", 40.0), ("lp", 6000.0)), rng, 1.2, 0.22)


@effect(3.0, -8, 0.5)
def lose(rng):
    out = np.zeros(_n(3.0))
    for note, at, length in (("A4", 0.0, 0.45), ("G4", 0.45, 0.22), ("F4", 0.67, 0.45), ("E4", 1.12, 0.4), ("D4", 1.55, 1.1)):
        _put(out, ins.flute(ins.hz(note), length, rng), at, 0.75)
        _put(out, ins.bowed(ins.hz(note) / 2, length, rng), at, 0.35)
    for note, at in (("D3", 0.0), ("Bb2", 0.67), ("A2", 1.12), ("D2", 1.55)):
        _put(out, ins.drone(ins.hz(note), 0.9 if at > 1.5 else 0.45, rng, fade=0.2), at, 1.1)
        _put(out, ins.pluck(ins.hz(note) * 2, 1.2, rng, ring=1.4, bright=0.35), at, 0.4)
    _put(out, ins.war_drum(rng, 0.7), 1.55, 0.6)
    return _room(dsp.filt(out, ("hp", 40.0), ("lp", 4200.0)), rng, 1.0, 0.25)


# --- finishing ------------------------------------------------------------------


def build(name):
    """The samples of one effect at 22050 Hz, ready to be written."""
    seconds, peak, fade_out, make = TABLE[name]
    x = make(dsp.rng_for(name))
    full = np.zeros(_n(seconds))
    full[: min(len(x), len(full))] = x[: len(full)]
    full = dsp.filt(full, ("hp", 28.0))
    y = dsp.halve(full)[: int(round(seconds * 22050))]
    a = max(2, int(0.0007 * 22050))
    b = min(len(y), int(fade_out * 22050))
    y[:a] *= dsp.ramp(a, True)
    y[-b:] *= dsp.ramp(b, False)
    y[0] = y[-1] = 0.0
    return y * (dsp.db(peak) / np.max(np.abs(y)))
