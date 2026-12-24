"""Measurements, since nobody can listen while building: tuning, levels, spectrum."""

import numpy as np

from . import dsp, master
from . import instruments as ins
from .dsp import SR

BANDS = ((0, 150), (150, 600), (600, 2000), (2000, 6000), (6000, 30000))


def bands(x, rate):
    """The share of the energy in each band, in percent."""
    x = np.atleast_2d(x)
    power = np.sum(np.abs(np.fft.rfft(x)) ** 2, axis=0)
    f = np.fft.rfftfreq(x.shape[1], 1 / rate)
    return [100 * power[(f >= a) & (f < b)].sum() / power.sum() for a, b in BANDS]


def _parabola(y, i):
    a, b, c = y[i - 1], y[i], y[i + 1]
    return i + 0.5 * (a - c) / (a - 2 * b + c)


def by_period(x, expect):
    """The pitch from how the wave repeats, searched widely enough to find a wrong octave."""
    period = SR / expect
    size = int(period * 6) + 4096
    hop = size // 2
    found = []
    for start in range(0, len(x) - size + 1, hop):
        part = x[start : start + size]
        spec = np.fft.rfft(part, 2 * size)
        corr = np.fft.irfft(np.abs(spec) ** 2)[:size]
        corr = corr / (size - np.arange(size))
        low, high = int(period * 0.4), int(period * 2.3)
        span = corr[low:high]
        peaks = [i for i in range(1, len(span) - 1) if span[i] >= span[i - 1] and span[i] > span[i + 1]]
        if not peaks:
            continue
        best = max(span[i] for i in peaks)
        first = next(i for i in peaks if span[i] > 0.9 * best)
        found.append(SR / (low + _parabola(span, first)))
    return float(np.median(found))


def by_spectrum(x, expect):
    """The pitch of the partial next to where it should be."""
    size = 1 << 20
    mag = np.log(np.abs(np.fft.rfft(x * np.hanning(len(x)), size)) + 1e-12)
    low, high = int(expect * 0.965 * size / SR), int(expect * 1.035 * size / SR) + 2
    i = low + int(np.argmax(mag[low:high]))
    return _parabola(mag, i) * SR / size


def cents(found, expect):
    return 1200 * np.log2(found / expect)


def tuning():
    """Each instrument at several notes it plays, in cents beside the intended pitch."""
    rng = dsp.rng_for("tuning")
    instruments = {
        "pluck (lyre)": (lambda f: ins.pluck(f, 1.5, rng, ring=2.0, bright=0.45), "D2 A2 D3 A3 D4 A4 D5 F5 B5", True),
        "kalimba": (lambda f: ins.kalimba(f, 0.6, rng), "D4 A5 E6 A6", True),
        "bowed": (lambda f: ins.bowed(f, 1.5, rng), "G3 D4 A4 E5 B5", True),
        "flute": (lambda f: ins.flute(f, 1.5, rng), "C4 A4 D5 G5 C6", True),
        "horn": (lambda f: ins.horn(f, 1.5, rng), "D2 D3 A3 E4 A4 A5", True),
        "strings": (lambda f: ins.strings(f, 1.5, rng), "E2 A3 E4 C5", True),
        "bass": (lambda f: ins.bass(f, 1.0, rng), "C2 E2 A2 D3 B3", True),
        "drone": (lambda f: ins.drone(f, 3.0, rng), "D2 A2", True),
        "throat": (lambda f: ins.throat(f, 6.0, rng), "E2", True),
        "chip pulse": (lambda f: ins.chip(f, 1.0, rng), "A3 D5 A5 B5", True),
        "chip triangle": (lambda f: ins.chip(f, 1.0, rng, shape="tri"), "A4 D6", True),
        "bell (strike tone)": (lambda f: ins.bell(f, 2.0, rng), "E4 B4 E5 B5", False),
    }
    worst = {}
    for name, (voice, names, periodic) in instruments.items():
        errors = []
        for note in names.split():
            f = ins.hz(note)
            x = voice(f)
            error = cents(by_spectrum(x, f), f)
            if periodic:
                # An octave off would show here, and not in the spectrum.
                octave = cents(by_period(x, f), f)
                if abs(octave) > 40:
                    error = octave
            errors.append((round(float(error), 1), note))
        worst[name] = errors
    return worst


def effect(path):
    x, rate = dsp.read_wav(path)
    x = x[0]
    step = np.abs(np.diff(x))
    loud = x[np.abs(x) > dsp.db(-50)]
    return {
        "seconds": len(x) / rate,
        "peak": 20 * np.log10(np.abs(x).max()),
        "mean": 10 * np.log10(np.mean(x**2)),
        "active": 10 * np.log10(np.mean(loud**2)),
        "ends": float(max(abs(x[0]), abs(x[-1]))),
        "step": float(step.max() / np.abs(x).max()),
        "clipped": int(np.sum(np.abs(x) > 0.999)),
        "lead": float(np.argmax(np.abs(x) > np.abs(x).max() * 0.05) / rate),
        "tail": float(np.argmax(np.abs(x[::-1]) > np.abs(x).max() * 0.02) / rate),
        "bands": bands(x, rate),
    }


def music(path):
    x = master.decode(path)
    level, peak = master.loudness(path)
    size = SR // 2
    parts = [10 * np.log10(np.mean(x[:, i : i + size] ** 2) + 1e-12) for i in range(0, x.shape[1] - size + 1, size)]
    mono = x.mean(axis=0)
    return {
        "seconds": x.shape[1] / SR,
        "lufs": level,
        "peak": peak,
        "bytes": path.stat().st_size,
        "clipped": int(np.sum(np.abs(x) > 0.999)),
        "quietest": float(min(parts)),
        "loudest": float(max(parts)),
        "mono_loss": float(10 * np.log10(np.mean(mono**2) / np.mean(x**2))),
        "bands": bands(x, SR),
        **master.seam(x),
    }


def stems(song):
    """How loud each part of a piece is, roughly as an ear weighs it."""
    weigh = (("hp", 90.0, 0.6), ("highshelf", 1500.0, 0.707, 4.0))
    out = {}
    for name, _track, audio in song.stems():
        heard = dsp.filt(audio, *weigh, circular=True)
        playing = heard[:, np.max(np.abs(heard), axis=0) > 1e-3]
        out[name] = (
            10 * np.log10(np.mean(heard**2) + 1e-12),
            10 * np.log10(np.mean(playing**2) + 1e-12) if playing.size else -120.0,
            bands(audio, SR),
        )
    return out
