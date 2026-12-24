"""Loudness, limiting, encoding and the test of the finished loop."""

import re
import subprocess

import numpy as np

from . import dsp

LOUDNESS = -19.0
MOST_PEAK = -2.0
MOST_BYTES = 1_500_000


def ffmpeg(*args):
    done = subprocess.run(["ffmpeg", "-hide_banner", "-nostdin", *map(str, args)], capture_output=True)
    if done.returncode:
        raise RuntimeError(done.stderr.decode(errors="replace")[-2000:])
    return done


def loudness(path):
    """Integrated loudness in LUFS and true peak in dBFS, after EBU R 128."""
    text = ffmpeg("-i", path, "-af", "ebur128=peak=true:framelog=quiet", "-f", "null", "-").stderr.decode()
    text = text[text.rindex("Summary:") :]
    return (
        float(re.search(r"I:\s+(-?[\d.]+) LUFS", text).group(1)),
        float(re.search(r"Peak:\s+(-?[\d.]+) dBFS", text).group(1)),
    )


def decode(path, channels=2, rate=44100):
    raw = ffmpeg("-i", path, "-f", "f32le", "-ac", channels, "-ar", rate, "-").stdout
    return np.frombuffer(raw, dtype="<f4").reshape(-1, channels).T.astype(float)


def last_granule(path):
    """The length in samples that the file names, which the engine goes by."""
    data = path.read_bytes()
    page = data.rindex(b"OggS")
    return int.from_bytes(data[page + 6 : page + 14], "little")


def seam(x, ref=None):
    """How the step from the last sample to the first compares with all other steps.

    `jump` and `kink` (the second difference, which shows a click) are given as parts
    of what 99.9 percent of the file stays under, so that up to 1 is nothing that the
    music does not do all the time. With the `ref` that went into the encoder,
    `edge_error` is the coding noise at the two ends compared with all of it."""
    n = x.shape[1]

    def around(y, order):
        step = np.abs(np.diff(np.concatenate((y, y[:, :64]), axis=1), order, axis=1))
        here = step[:, n - 1] if order == 1 else step[:, n - 34 : n + 30]
        return float(here.max() / np.percentile(step[:, : n - 34], 99.9))

    out = {"jump": around(x, 1), "kink": around(x, 2)}
    if ref is not None:
        error = x - ref
        edges = np.concatenate((error[:, :1024], error[:, -1024:]), axis=1)
        out["edge_error"] = float(np.sqrt(np.mean(edges**2)) / np.sqrt(np.mean(error**2)))
    return out


def master(mix, tmp):
    """Brings a loop to the wanted loudness under a soft limiter."""
    probe = tmp / "probe.wav"
    mix = mix / np.max(np.abs(mix))
    gain = 0.25
    ceiling = dsp.db(-3.4)
    for _ in range(5):
        out = dsp.limit(np.tanh(mix * gain * 1.1) / 1.1, ceiling)
        dsp.write_wav(probe, out, dsp.SR)
        level, _peak = loudness(probe)
        if abs(level - LOUDNESS) < 0.15:
            break
        gain *= dsp.db((LOUDNESS - level) * 1.05)
    return out


def _encode(audio, path, tmp):
    """One try: writes OGG Vorbis and measures what comes out of it again."""
    source = tmp / (path.stem + ".wav")
    dsp.write_wav(source, audio, dsp.SR)
    ref = dsp.read_wav(source)[0]
    quality, trim = 4.0, 1.0
    for _ in range(8):
        dsp.write_wav(source, audio * trim, dsp.SR)
        ffmpeg("-y", "-i", source, "-c:a", "libvorbis", "-q:a", quality, "-map_metadata", "-1", "-fflags", "+bitexact", "-flags:a", "+bitexact", path)
        level, peak = loudness(path)
        if path.stat().st_size > MOST_BYTES:
            quality -= 0.5
        elif peak >= MOST_PEAK - 0.2:
            trim *= dsp.db(MOST_PEAK - 0.4 - peak)
        else:
            break
    n = audio.shape[1]
    back = decode(path)
    if back.shape[1] != n or last_granule(path) != n:
        raise RuntimeError(f"{path.name}: {n} samples went in, {back.shape[1]} came out, the file names {last_granule(path)}")
    if peak >= MOST_PEAK or path.stat().st_size > MOST_BYTES:
        raise RuntimeError(f"{path.name}: peak {peak} dBFS, {path.stat().st_size} bytes")
    return {"seconds": n / dsp.SR, "lufs": level, "peak": peak, "bytes": path.stat().st_size, "q": quality, **seam(back, ref * trim)}


def encode(audio, path, tmp):
    """Writes the loop so that the encoder leaves no step at its seam.

    The encoder does not know that the end goes on at the start, and its noise is not
    the same on both sides. A loop may start anywhere, so if that shows, it is turned
    by a few milliseconds at a time until it does not."""
    for turn in range(24):
        shift = turn * 331
        found = _encode(np.roll(audio, shift, axis=1), path, tmp)
        if found["jump"] <= 1.0 and found["kink"] <= 1.0 and found["edge_error"] < 2.0:
            return {**found, "shift_ms": 1000 * shift / dsp.SR}
    raise RuntimeError(f"{path.name}: the seam of the loop can be heard: {found}")
