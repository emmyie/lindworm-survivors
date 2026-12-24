"""Small signal tools: envelopes, oscillators, filters, reverb, limiter, files."""

import wave
import zlib

import numpy as np

SR = 44100
NYQ = SR / 2


def rng_for(name):
    """The same name gives the same chance, on every run."""
    return np.random.default_rng(zlib.crc32(name.encode()))


def samples(seconds):
    return int(round(seconds * SR))


def times(seconds):
    return np.arange(samples(seconds)) / SR


def db(value):
    return 10.0 ** (value / 20.0)


# --- envelopes ------------------------------------------------------------------


def ramp(n, up):
    """A raised cosine from 0 to 1 (or from 1 to 0)."""
    r = 0.5 - 0.5 * np.cos(np.pi * (np.arange(n) + 0.5) / max(n, 1))
    return r if up else r[::-1]


def fade(x, fade_in=0.002, fade_out=0.008):
    x = np.array(x, dtype=float)
    a = min(samples(fade_in), len(x))
    b = min(samples(fade_out), len(x))
    if a:
        x[:a] *= ramp(a, True)
        x[0] = 0.0
    if b:
        x[-b:] *= ramp(b, False)
        x[-1] = 0.0
    return x


def env_ar(n, attack, release, curve=1.0):
    """Holds at 1 with a smooth start and end."""
    e = np.ones(n)
    a = min(samples(attack), n)
    r = min(samples(release), n)
    if a:
        e[:a] *= ramp(a, True) ** curve
    if r:
        e[-r:] *= ramp(r, False) ** curve
    return e


def env_perc(n, attack, decay):
    """A quick rise and an exponential fall; `decay` is the time to -60 dB."""
    t = np.arange(n) / SR
    e = np.exp(-6.91 * t / decay)
    a = min(samples(attack), n)
    if a:
        e[:a] *= ramp(a, True)
    return e


def points(n, pairs):
    """A line through (seconds, value) points."""
    t = np.arange(n) / SR
    xs, ys = zip(*pairs)
    return np.interp(t, xs, ys)


# --- oscillators ----------------------------------------------------------------

_TABLE = 4096
_tables = {}


def _table(shape, harmonics, duty=0.5):
    key = (shape, harmonics, duty)
    if key not in _tables:
        p = 2 * np.pi * np.arange(_TABLE) / _TABLE
        w = np.zeros(_TABLE)
        for k in range(1, harmonics + 1):
            soft = np.cos(0.5 * np.pi * (k - 1) / harmonics) ** 0.5
            if shape == "saw":
                w += soft * np.sin(k * p) / k
            elif shape == "tri":
                if k % 2:
                    w += (-1) ** ((k - 1) // 2) * np.sin(k * p) / k**2
            elif shape == "pulse":
                w += soft * np.sin(np.pi * k * duty) * np.cos(k * p - np.pi * k * duty) / k
        w /= np.max(np.abs(w))
        _tables[key] = np.append(w, w[0])
    return _tables[key]


def phase_of(freq, n=None, start=0.0):
    """The phase in cycles for a frequency that may change over time."""
    if np.isscalar(freq):
        return start + freq * np.arange(n) / SR
    return start + np.concatenate(([0.0], np.cumsum(freq[:-1]))) / SR


def osc(shape, freq, n=None, start=0.0, top=9000.0, duty=0.5):
    """A band limited oscillator from a table."""
    highest = freq if np.isscalar(freq) else float(np.max(freq))
    harmonics = int(max(1, min(top / max(highest, 1.0), 200)))
    table = _table(shape, harmonics, duty)
    place = (phase_of(freq, n, start) % 1.0) * _TABLE
    i = place.astype(np.int64)
    part = place - i
    return table[i] * (1 - part) + table[i + 1] * part


def sine(freq, n=None, start=0.0):
    return np.sin(2 * np.pi * phase_of(freq, n, start))


def noise(rng, n):
    return rng.uniform(-1.0, 1.0, n)


# --- filters --------------------------------------------------------------------


def biquad(kind, freq, q=0.707, gain=0.0):
    """Coefficients after the cookbook of Robert Bristow-Johnson."""
    w = 2 * np.pi * min(freq, NYQ * 0.98) / SR
    c, s = np.cos(w), np.sin(w)
    alpha = s / (2 * q)
    a = 10 ** (gain / 40)
    if kind == "lp":
        b = [(1 - c) / 2, 1 - c, (1 - c) / 2]
        d = [1 + alpha, -2 * c, 1 - alpha]
    elif kind == "hp":
        b = [(1 + c) / 2, -(1 + c), (1 + c) / 2]
        d = [1 + alpha, -2 * c, 1 - alpha]
    elif kind == "bp":
        b = [alpha, 0, -alpha]
        d = [1 + alpha, -2 * c, 1 - alpha]
    elif kind == "peak":
        b = [1 + alpha * a, -2 * c, 1 - alpha * a]
        d = [1 + alpha / a, -2 * c, 1 - alpha / a]
    elif kind == "highshelf":
        root = 2 * np.sqrt(a) * alpha
        b = [
            a * ((a + 1) + (a - 1) * c + root),
            -2 * a * ((a - 1) + (a + 1) * c),
            a * ((a + 1) + (a - 1) * c - root),
        ]
        d = [
            (a + 1) - (a - 1) * c + root,
            2 * ((a - 1) - (a + 1) * c),
            (a + 1) - (a - 1) * c - root,
        ]
    else:
        raise ValueError(kind)
    return np.array(b) / d[0], np.array(d) / d[0]


def response(chain, size):
    """What a chain of filters does to each bin of a transform of this size."""
    z = np.exp(-2j * np.pi * np.fft.rfftfreq(size))
    h = np.ones(len(z), dtype=complex)
    for spec in chain:
        b, a = biquad(*spec)
        h *= (b[0] + z * (b[1] + z * b[2])) / (1 + z * (a[1] + z * a[2]))
    return h


def filt(x, *chain, circular=False):
    """Filters along the last axis. `circular` treats the signal as a loop."""
    if not chain:
        return x
    n = x.shape[-1]
    size = n if circular else 1 << int(np.ceil(np.log2(n + SR // 2)))
    y = np.fft.irfft(np.fft.rfft(x, size) * response(chain, size), size)
    return y[..., :n]


def sweep(x, freq, q=1.0, kind="bp"):
    """A filter whose frequency changes over time (state variable filter)."""
    freq = np.broadcast_to(freq, x.shape)
    g = np.tan(np.pi * np.minimum(freq, NYQ * 0.9) / SR)
    k = 1.0 / q
    a1 = 1.0 / (1.0 + g * (g + k))
    a2 = g * a1
    a3 = g * a2
    out = np.empty(len(x))
    s1 = s2 = 0.0
    rows = zip(x.tolist(), a1.tolist(), a2.tolist(), a3.tolist())
    for i, (v, c1, c2, c3) in enumerate(rows):
        v3 = v - s2
        v1 = c1 * s1 + c2 * v3
        v2 = s2 + c2 * s1 + c3 * v3
        s1 = 2 * v1 - s1
        s2 = 2 * v2 - s2
        if kind == "bp":
            out[i] = v1 * k
        elif kind == "lp":
            out[i] = v2
        else:
            out[i] = v - k * v1 - v2
    return out


# --- space and dynamics ---------------------------------------------------------


def impulse(rng, seconds, predelay=0.018, bright=5200.0):
    """A synthetic stereo room: fading noise whose highs die first."""
    n = samples(seconds)
    t = np.arange(n) / SR
    out = np.zeros((2, n + samples(predelay)))
    for side in range(2):
        low = filt(noise(rng, n), ("lp", 1200.0), ("hp", 180.0))
        high = filt(noise(rng, n), ("hp", 1200.0), ("lp", bright))
        tail = low * np.exp(-6.91 * t / seconds) + 0.7 * high * np.exp(-6.91 * t / (seconds * 0.55))
        tail[: samples(0.012)] *= ramp(samples(0.012), True)
        tail[-samples(0.05) :] *= ramp(samples(0.05), False)
        out[side, samples(predelay) :] = tail
    out /= np.sqrt(np.sum(out**2) / 2)
    return out


def convolve(x, ir, circular=False):
    """Stereo convolution, each side with its own side of the impulse."""
    n = x.shape[-1]
    if circular:
        wrapped = np.zeros((2, n))
        for start in range(0, ir.shape[-1], n):
            part = ir[:, start : start + n]
            wrapped[:, : part.shape[1]] += part
        return np.fft.irfft(np.fft.rfft(x, n) * np.fft.rfft(wrapped, n), n)
    size = 1 << int(np.ceil(np.log2(n + ir.shape[-1])))
    return np.fft.irfft(np.fft.rfft(x, size) * np.fft.rfft(ir, size), size)[..., : n + ir.shape[-1]]


def limit(x, ceiling, look=0.004, hold=0.06):
    """A soft limiter for a loop: the gain ducks before a peak and comes back after it."""
    peak = np.max(np.abs(x), axis=0)
    need = np.minimum(1.0, ceiling / np.maximum(peak, 1e-9))
    half = samples(look)
    wide = half + samples(hold)
    gain = need.copy()
    # The smallest value around each place, in growing steps.
    reach = 0
    while reach < wide:
        step = min(reach + 1, wide - reach)
        gain = np.minimum(gain, np.minimum(np.roll(gain, step), np.roll(gain, -step)))
        reach += step
    # Smoothing over less than the reach of the minimum never lifts it over `need`.
    window = np.zeros(x.shape[-1])
    bell = np.hanning(2 * wide + 1)
    bell /= bell.sum()
    window[: wide + 1] = bell[wide:]
    window[-wide:] = bell[:wide]
    gain = np.fft.irfft(np.fft.rfft(gain) * np.fft.rfft(window), x.shape[-1])
    return x * np.minimum(gain, need)


def halve(x):
    """From 44100 to 22050 samples a second, without folding the highs back."""
    n = len(x)
    size = (n + 4096) // 2 * 2
    spec = np.fft.rfft(x, size)[: size // 4 + 1]
    f = np.linspace(0, SR / 4, len(spec))
    spec *= np.clip((SR / 4 - f) / 1800.0, 0.0, 1.0) ** 0.5
    return np.fft.irfft(spec, size // 2)[: (n + 1) // 2] * 0.5


# --- files ----------------------------------------------------------------------


def write_wav(path, x, rate):
    """16 bit; `x` is mono (n) or stereo (2, n)."""
    x = np.atleast_2d(x)
    data = np.round(np.clip(x, -1, 1) * 32767).astype("<i2").T.tobytes()
    with wave.open(str(path), "wb") as f:
        f.setnchannels(x.shape[0])
        f.setsampwidth(2)
        f.setframerate(rate)
        f.writeframes(data)


def read_wav(path):
    with wave.open(str(path), "rb") as f:
        data = np.frombuffer(f.readframes(f.getnframes()), dtype="<i2")
        return data.reshape(-1, f.getnchannels()).T / 32767.0, f.getframerate()
