#!/usr/bin/env python3
"""Makes every sound and all music of the game, synthesized from nothing.

    python3 tools/make_sounds.py               builds all of sounds/
    python3 tools/make_sounds.py hit title     only what is named
    python3 tools/make_sounds.py --check       measures what is there (names work too)
    python3 tools/make_sounds.py --tuning      compares played with intended pitches
    python3 tools/make_sounds.py --stems boss  shows how loud each part of a piece is

It needs numpy and ffmpeg with libvorbis. The same script gives the same files.
"""

import os
import shutil
import sys
import tempfile
from multiprocessing import Pool
from pathlib import Path

os.environ.setdefault("OMP_NUM_THREADS", "1")
sys.dont_write_bytecode = True

from audio import check, dsp, master, sfx, songs  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
SOUNDS = ROOT / "sounds"
SCRATCH = ROOT / "target" / "audio-tmp"


def path_of(name):
    return SOUNDS / (name + (".ogg" if name in songs.SONGS else ".wav"))


def build(name):
    if name in sfx.TABLE:
        dsp.write_wav(path_of(name), sfx.build(name), 22050)
        return f"{name}.wav"
    SCRATCH.mkdir(parents=True, exist_ok=True)
    tmp = Path(tempfile.mkdtemp(prefix=name + "-", dir=SCRATCH))
    try:
        mix = songs.SONGS[name]().render()
        r = master.encode(master.master(mix, tmp), path_of(name), tmp)
    finally:
        shutil.rmtree(tmp)
    return (
        f"{name}.ogg  {r['seconds']:.1f} s  {r['lufs']:.1f} LUFS  peak {r['peak']:.1f} dBFS  "
        f"{r['bytes'] / 1e6:.2f} MB (q{r['q']:g})  seam jump {r['jump']:.2f} kink {r['kink']:.2f} "
        f"edge error {r['edge_error']:.2f} start moved {r['shift_ms']:.0f} ms"
    )


def measure(names):
    head = "  ".join(f"{a}-{b if b < 30000 else ''}" for a, b in check.BANDS)
    print(f"energy by band in percent: {head} Hz")
    for name in names:
        share = lambda r: " ".join(f"{v:5.1f}" for v in r["bands"])
        if name in sfx.TABLE:
            r = check.effect(path_of(name))
            print(
                f"{name:9} {r['seconds']:.3f} s peak {r['peak']:6.1f} mean {r['mean']:6.1f} active {r['active']:6.1f} "
                f"| ends {r['ends']:.4f} step {r['step']:.2f} clip {r['clipped']} lead {r['lead'] * 1000:3.0f} ms "
                f"quiet end {r['tail'] * 1000:3.0f} ms | {share(r)}"
            )
        else:
            r = check.music(path_of(name))
            print(
                f"{name:9} {r['seconds']:.2f} s {r['lufs']:.1f} LUFS peak {r['peak']:.1f} {r['bytes'] / 1e6:.2f} MB "
                f"clip {r['clipped']} half seconds {r['quietest']:.1f}..{r['loudest']:.1f} dB mono {r['mono_loss']:.1f} dB "
                f"| seam jump {r['jump']:.2f} kink {r['kink']:.2f} | {share(r)}"
            )


def main():
    args = sys.argv[1:]
    flags = {a for a in args if a.startswith("--")}
    names = [a.removesuffix(".wav").removesuffix(".ogg") for a in args if a not in flags]
    known = [*sfx.TABLE, *songs.SONGS]
    unknown = [n for n in names if n not in known]
    if unknown or flags - {"--check", "--tuning", "--stems"}:
        sys.exit(f"unknown: {' '.join(unknown or flags)}\nthere are: {' '.join(known)}")
    names = names or known

    if "--tuning" in flags:
        for instrument, errors in check.tuning().items():
            print(f"{instrument:20}", "  ".join(f"{note} {error:+.1f}" for error, note in errors))
    elif "--stems" in flags:
        for name in (n for n in names if n in songs.SONGS):
            for part, (mean, playing, share) in check.stems(songs.SONGS[name]()).items():
                print(f"{name:9} {part:8} mean {mean:6.1f} while playing {playing:6.1f} |", " ".join(f"{v:5.1f}" for v in share))
    elif "--check" in flags:
        measure(names)
    else:
        SOUNDS.mkdir(exist_ok=True)
        # The long ones first, so that no core waits at the end.
        order = sorted(names, key=lambda n: n not in songs.SONGS)
        try:
            with Pool(min(len(order), os.cpu_count() or 1)) as pool:
                for line in pool.imap(build, order):
                    print(line, flush=True)
        finally:
            if SCRATCH.is_dir() and not any(SCRATCH.iterdir()):
                SCRATCH.rmdir()


if __name__ == "__main__":
    main()
