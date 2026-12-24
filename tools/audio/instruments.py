"""The instruments. Each call gives one note as a mono signal at 44.1 kHz."""

import numpy as np

from . import dsp
from .dsp import SR

_NAMES = {"C": 0, "D": 2, "E": 4, "F": 5, "G": 7, "A": 9, "B": 11}


def midi(name):
    """"C#4" or "Bb2" to the number of the key."""
    value = _NAMES[name[0]]
    rest = name[1:]
    while rest[0] in "#b":
        value += 1 if rest[0] == "#" else -1
        rest = rest[1:]
    return value + 12 * (int(rest) + 1)


def hz(note):
    if isinstance(note, str):
        note = midi(note)
    return 440.0 * 2 ** ((note - 69) / 12)


def _unit(x):
    return x / max(np.max(np.abs(x)), 1e-9)


def _vibrato(f, n, rng, depth, rate=5.3, after=0.18):
    t = np.arange(n) / SR
    grow = np.clip((t - after) / 0.35, 0, 1)
    return f * (1 + depth * grow * np.sin(2 * np.pi * rate * t + rng.uniform(0, 6.28)))


# --- plucked --------------------------------------------------------------------


def _phase_delay(taps, w):
    h = np.sum(taps * np.exp(-1j * w * np.arange(len(taps))))
    return -np.angle(h) / w, abs(h)


def pluck(f, seconds, rng, ring=2.0, bright=0.6, pick=0.18):
    """Karplus-Strong. The delay of the loop is solved for, so that it is in tune.

    `ring` is the time to -60 dB, `bright` how hard the string is plucked."""
    period = SR / f
    soft = 0.5 - 0.35 * bright
    w = 2 * np.pi * f / SR
    n = int(np.floor(period - soft - 0.05))
    low, high = -0.3, 1.6
    for _ in range(40):
        d = (low + high) / 2
        taps = np.convolve([1 - soft, soft], [1 - d, d])
        delay, _gain = _phase_delay(taps, w)
        if n + delay < period:
            low = d
        else:
            high = d
    _delay, size_at_f = _phase_delay(taps, w)
    keep = min(10 ** (-3 / (f * ring)) / size_at_f, 0.9996)

    length = dsp.samples(seconds)
    burst = int(round(period))
    exc = dsp.noise(rng, burst)
    spec = np.fft.rfft(exc)
    k = np.arange(len(spec))
    spec /= 1 + (k * f / (600 + 4200 * bright)) ** 2
    spec[0] = 0
    exc = np.fft.irfft(spec, burst)
    exc = exc - 0.9 * np.roll(exc, max(1, int(pick * burst)))

    pad = 4
    y = np.zeros(pad + length + burst)
    y[pad : pad + burst] = exc
    t0, t1, t2 = keep * taps
    for start in range(pad + n, pad + length, n):
        end = min(start + n, pad + length)
        y[start:end] += (
            t0 * y[start - n : end - n]
            + t1 * y[start - n - 1 : end - n - 1]
            + t2 * y[start - n - 2 : end - n - 2]
        )
    out = y[pad : pad + length]
    out = out - np.mean(out)
    return dsp.fade(_unit(out), 0.001, min(0.12, seconds * 0.3))


def kalimba(f, seconds, rng, ring=0.7):
    """A soft metal tongue: a strong fundamental and short upper partials."""
    t = dsp.times(seconds)
    out = np.sin(2 * np.pi * f * t) * dsp.env_perc(len(t), 0.002, ring)
    out += 0.16 * np.sin(2 * np.pi * 2.0 * f * t) * dsp.env_perc(len(t), 0.002, ring * 0.45)
    if f * 5.4 < 9000:
        out += 0.07 * np.sin(2 * np.pi * 5.4 * f * t) * dsp.env_perc(len(t), 0.001, ring * 0.12)
    return dsp.fade(out * 0.85, 0.001, min(0.03, seconds * 0.3))


# --- bowed and blown ------------------------------------------------------------


def bowed(f, seconds, rng, vel=1.0):
    """A reedy bowed string, like a nyckelharpa. The body is a filter of its track."""
    n = dsp.samples(seconds + 0.08)
    wobble = _vibrato(f, n, rng, 0.0075)
    out = dsp.osc("saw", wobble, start=rng.random(), top=7000)
    out += 0.28 * dsp.osc("saw", wobble * 1.0035, start=rng.random(), top=5000)
    scratch = dsp.filt(dsp.noise(rng, n), ("bp", 2400.0, 1.2))
    out += scratch * dsp.points(n, [(0, 0.5), (0.05, 0.12), (seconds + 0.1, 0.08)])
    swell = dsp.points(n, [(0, 0.8), (seconds * 0.45, 1.0), (seconds + 0.1, 0.82)])
    return out * swell * dsp.env_ar(n, 0.045, 0.09) * vel * 0.65


def flute(f, seconds, rng, vel=1.0):
    n = dsp.samples(seconds + 0.12)
    wobble = _vibrato(f, n, rng, 0.009, rate=4.8, after=0.25)
    phase = dsp.phase_of(wobble)
    out = np.sin(2 * np.pi * phase) + 0.2 * np.sin(4 * np.pi * phase) + 0.07 * np.sin(6 * np.pi * phase)
    air = dsp.filt(dsp.noise(rng, n), ("bp", f, 9.0)) * 1.2
    air += dsp.filt(dsp.noise(rng, n), ("bp", f * 2, 4.0)) * 0.35
    out += air * dsp.points(n, [(0, 1.6), (0.08, 0.7), (seconds + 0.2, 0.6)])
    swell = dsp.points(n, [(0, 0.7), (seconds * 0.5, 1.0), (seconds + 0.2, 0.75)])
    return out * swell * dsp.env_ar(n, 0.09, 0.16) * vel * 0.7


def horn(f, seconds, rng, vel=1.0, attack=0.06):
    """Brass-like: the upper partials open with the breath."""
    n = dsp.samples(seconds + 0.1)
    scoop = f * (1 - 0.018 * np.exp(-np.arange(n) / SR / 0.035))
    wobble = scoop * _vibrato(1.0, n, rng, 0.004, after=0.3)
    phase = dsp.phase_of(wobble)
    open_ = dsp.points(n, [(0, 0.6), (attack * 1.6, 4.5 * vel), (0.35, 2.8 * vel), (seconds + 0.1, 2.2)])
    out = np.zeros(n)
    for k in range(1, 17):
        if k * f > 7000:
            break
        out += np.sin(2 * np.pi * k * phase) * np.exp(-(k - 1) / open_) / k**0.6
    return out * dsp.env_ar(n, attack, 0.1) * vel * 0.45


def strings(f, seconds, rng, vel=1.0, rate=0.0, attack=0.12):
    """A section of strings. With `rate` it is played as a tremolo."""
    n = dsp.samples(seconds + 0.15)
    out = np.zeros(n)
    for detune in (0.9952, 1.0, 1.0046):
        wobble = _vibrato(f * detune, n, rng, 0.003, rate=rng.uniform(4.6, 5.8), after=0.05)
        out += dsp.osc("saw", wobble, start=rng.random(), top=6000)
    if rate:
        t = np.arange(n) / SR
        bow = 0.5 + 0.5 * np.cos(2 * np.pi * rate * t)
        out *= 0.3 + 0.7 * bow**1.4
    return out * dsp.env_ar(n, attack, 0.15) * vel * 0.25


# --- low ------------------------------------------------------------------------


def bass(f, seconds, rng, vel=1.0):
    n = dsp.samples(seconds + 0.05)
    out = dsp.osc("tri", f, n) + 0.45 * dsp.sine(f, n)
    out += 0.3 * dsp.osc("saw", f, n, top=900) * dsp.env_perc(n, 0.002, 0.5)
    e = dsp.env_ar(n, 0.006, 0.06) * dsp.points(n, [(0, 1.0), (0.12, 0.75), (seconds + 0.1, 0.55)])
    return out * e * vel * 0.5


def drone(f, seconds, rng, vel=1.0, fade=1.0):
    """A low bowed drone of slightly detuned strings, breathing slowly."""
    n = dsp.samples(seconds + fade)
    t = np.arange(n) / SR
    out = np.zeros(n)
    for detune, level in ((0.997, 0.7), (1.0, 1.0), (1.0035, 0.7)):
        out += level * dsp.osc("saw", f * detune, n, start=rng.random(), top=1800)
    breathe = 1 + 0.18 * np.sin(2 * np.pi * rng.uniform(0.11, 0.19) * t + rng.uniform(0, 6.28))
    return out * breathe * dsp.env_ar(n, fade, fade) * vel * 0.25


def throat(f, seconds, rng, vel=1.0, fade=0.8, overtones=(8, 9, 10, 9)):
    """A throat singer: a rough saw through two moving vowels, with a whistling overtone."""
    n = dsp.samples(seconds + fade)
    t = np.arange(n) / SR
    wobble = f * (1 + 0.004 * np.sin(2 * np.pi * 4.1 * t + rng.uniform(0, 6.28)))
    source = dsp.osc("saw", wobble, start=rng.random(), top=3500)
    source += 0.4 * dsp.osc("pulse", wobble * 1.002, start=rng.random(), top=2500, duty=0.3)
    dark = dsp.filt(source, ("peak", 380.0, 4.0, 15.0), ("peak", 760.0, 5.0, 10.0), ("lp", 1100.0))
    wide = dsp.filt(source, ("peak", 560.0, 5.0, 14.0), ("peak", 1150.0, 6.0, 12.0), ("lp", 1700.0))
    vowel = 0.5 + 0.5 * np.sin(2 * np.pi * t / 4.8 + rng.uniform(0, 6.28))
    out = _unit(dark) * (1 - vowel) + _unit(wide) * vowel
    step = seconds / len(overtones)
    pairs = []
    for i, harmonic in enumerate(overtones):
        pairs += [(i * step + 0.12, harmonic * f), ((i + 1) * step - 0.05, harmonic * f)]
    whistle = dsp.sine(dsp.points(n, pairs) * (wobble / f))
    out += 0.07 * whistle * dsp.points(n, [(0, 0), (fade, 1), (seconds, 1), (seconds + fade, 0)])
    return out * dsp.env_ar(n, fade, fade) * vel * 0.6


# --- chip -----------------------------------------------------------------------


def chip(f, seconds, rng, vel=1.0, shape="pulse"):
    """A soft pulse or triangle, to go with the pixel art."""
    n = dsp.samples(seconds)
    wobble = _vibrato(f, n, rng, 0.005, rate=6.0, after=0.22)
    out = dsp.osc(shape, wobble, top=4500, duty=0.25)
    e = dsp.env_ar(n, 0.006, min(0.05, seconds * 0.4)) * dsp.points(n, [(0, 1), (0.09, 0.65), (seconds, 0.55)])
    return out * e * vel * 0.6


# --- bells and drums ------------------------------------------------------------


def bell(f, seconds, rng, vel=1.0, ring=2.2, hollow=True):
    """A struck bell; the hollow one has the minor third of church bells."""
    t = dsp.times(seconds)
    if hollow:
        partials = [(0.5, 0.25, 1.3), (1.0, 1.0, 1.0), (1.183, 0.45, 0.8), (1.506, 0.2, 0.55), (2.0, 0.35, 0.5), (2.74, 0.18, 0.28), (3.76, 0.08, 0.18)]
    else:
        partials = [(1.0, 1.0, 1.0), (2.0, 0.35, 0.6), (3.01, 0.16, 0.35), (4.17, 0.08, 0.2)]
    out = np.zeros(len(t))
    for ratio, level, last in partials:
        if ratio * f < 9500:
            out += level * np.sin(2 * np.pi * ratio * f * t + rng.uniform(0, 0.3)) * dsp.env_perc(len(t), 0.003, ring * last)
    return dsp.fade(out * vel * 0.45, 0.001, min(0.1, seconds * 0.3))


def membrane(rng, f, seconds, vel=1.0, slap=0.5, bend=0.35, ring=None, slap_hz=2200.0):
    """A drum skin: inharmonic modes that drop a little in pitch, and the hit."""
    n = dsp.samples(seconds)
    t = np.arange(n) / SR
    ring = ring or seconds
    drop = 1 + bend * np.exp(-t / 0.028)
    out = np.zeros(n)
    for ratio, level, last in ((1.0, 1.0, 1.0), (1.59, 0.45, 0.6), (2.14, 0.28, 0.45), (2.3, 0.18, 0.4), (2.92, 0.12, 0.25)):
        out += level * dsp.sine(f * ratio * drop, start=rng.random() * 0.05) * dsp.env_perc(n, 0.0015, ring * last)
    hit = dsp.filt(dsp.noise(rng, n), ("lp", slap_hz), ("hp", 120.0))
    out += slap * 1.8 * hit * dsp.env_perc(n, 0.001, 0.05)
    return dsp.fade(out * vel * 0.55, 0.0008, min(0.08, seconds * 0.3))


def frame_drum(rng, vel=1.0, low=True):
    if low:
        return membrane(rng, 92.0, 0.55, vel, slap=0.35, ring=0.45)
    return membrane(rng, 190.0, 0.22, vel, slap=0.7, bend=0.15, ring=0.14, slap_hz=3200.0)


def war_drum(rng, vel=1.0):
    out = membrane(rng, 58.0, 1.1, vel, slap=0.45, bend=0.5, ring=0.95, slap_hz=1400.0)
    return out * 1.15


def bone(rng, f, vel=1.0):
    """A dry click of bone on bone."""
    n = dsp.samples(0.09)
    out = dsp.sine(f, n) * dsp.env_perc(n, 0.0004, 0.035)
    out += 0.5 * dsp.sine(f * 1.47, n) * dsp.env_perc(n, 0.0004, 0.022)
    tick = dsp.filt(dsp.noise(rng, n), ("bp", f * 1.2, 2.0))
    out += 1.4 * tick * dsp.env_perc(n, 0.0002, 0.012)
    return dsp.fade(out * vel * 0.5, 0.0003, 0.01)


def shaker(rng, vel=1.0):
    n = dsp.samples(0.09)
    out = dsp.filt(dsp.noise(rng, n), ("bp", 4800.0, 1.4), ("lp", 7000.0))
    return dsp.fade(out * dsp.env_perc(n, 0.012, 0.07) * vel, 0.001, 0.01)
