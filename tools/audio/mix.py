"""A song is a loop: notes, filters, echo and room all wrap from its end to its start.

This is the same as rendering the tails beyond the end and adding them to the start,
and it is exact also for the filters and the echo, so the seam cannot be heard."""

import numpy as np

from . import dsp
from . import instruments as ins
from .dsp import SR


class Track:
    def __init__(self, n, chain, gain, pan, room, echo):
        self.audio = np.zeros((2, n))
        self.chain = chain
        self.gain = gain
        self.pan = pan
        self.room = room
        self.echo = echo


class Song:
    def __init__(self, name, bpm, bars, room=2.0, room_level=0.8, echo_beats=1.5, echo_back=0.32):
        self.name = name
        self.bpm = bpm
        self.bars = bars
        self.beat = 60.0 / bpm
        self.n = dsp.samples(bars * 4 * self.beat)
        self.rng = dsp.rng_for(name)
        self.room = room
        self.room_level = room_level
        self.echo_beats = echo_beats
        self.echo_back = echo_back
        self.tracks = {}

    def track(self, name, *chain, gain=0.0, pan=0.0, room=0.15, echo=0.0):
        self.tracks[name] = Track(self.n, chain, gain, pan, room, echo)

    def add(self, name, beat, sig, level=1.0, pan=None, loose=0.006):
        """Puts a note at a beat, a little early or late, a little louder or softer."""
        track = self.tracks[name]
        at = beat * self.beat + self.rng.normal(0, loose * 0.5)
        level *= float(np.clip(self.rng.normal(1.0, 0.07), 0.82, 1.18))
        place = np.clip(track.pan if pan is None else pan, -1, 1)
        angle = (place + 1) * np.pi / 4
        sides = np.array([np.cos(angle), np.sin(angle)]) * np.sqrt(2) * level
        start = dsp.samples(at) % self.n
        done = 0
        while done < len(sig):
            size = min(len(sig) - done, self.n - start)
            track.audio[:, start : start + size] += sides[:, None] * sig[done : done + size]
            done += size
            start = 0

    def melody(self, name, voice, text, bar, level=1.0, octave=0, length=1.0, pan=None, **more):
        """Plays "A4:1 D5:.5 -:.5 ... | ..." from a bar on. Each bar has to be full."""
        for i, one in enumerate(text.split("|")):
            beat = (bar + i) * 4.0
            used = 0.0
            for token in one.split():
                note, size = token.split(":")
                size = float(size)
                if note != "-":
                    # The first beat of a bar and the middle one are leaned on.
                    weight = 1.08 if used == 0 else 1.02 if used == 2 else 0.94
                    f = ins.hz(ins.midi(note) + 12 * octave)
                    sig = voice(f, size * self.beat * length, self.rng, **more)
                    self.add(name, beat + used, sig, level * weight, pan)
                used += size
            assert abs(used - 4) < 1e-6, f"{self.name}, bar {bar + i}: {used} beats in '{one}'"

    def pattern(self, name, bar, text, make, level=1.0, pan=None, loose=0.004):
        """A grid of one bar: X strong, x normal, o soft, . nothing."""
        step = 4.0 / len(text)
        for i, mark in enumerate(text):
            if mark != ".":
                strength = {"X": 1.0, "x": 0.68, "o": 0.4}[mark]
                self.add(name, bar * 4 + i * step, make(), level * strength, pan, loose)

    def stems(self):
        """Each track after its filters and its level, and what it sends away."""
        for name, track in self.tracks.items():
            audio = dsp.filt(track.audio, *track.chain, circular=True) * dsp.db(track.gain)
            yield name, track, audio

    def render(self):
        dry = np.zeros((2, self.n))
        room = np.zeros((2, self.n))
        echo = np.zeros((2, self.n))
        for _name, track, audio in self.stems():
            dry += audio
            room += audio * track.room
            echo += audio * track.echo
        echoed = self._echo(echo)
        room += echoed * 0.3
        ir = dsp.impulse(dsp.rng_for(self.name + " room"), self.room)
        wet = dsp.convolve(room, ir, circular=True) * self.room_level
        mix = dry + echoed + wet
        return dsp.filt(mix, ("hp", 34.0), ("highshelf", 6500.0, 0.707, -2.5), ("lp", 12500.0), circular=True)

    def _echo(self, x):
        """A ping-pong delay with feedback that gets darker, around the loop."""
        x = dsp.filt(x, ("hp", 300.0), ("lp", 3200.0), circular=True)
        delay = self.echo_beats * self.beat * SR
        w = np.fft.rfftfreq(self.n) * 2 * np.pi
        one = np.exp(-1j * w * round(delay))
        damp = 1 / np.sqrt(1 + (w * SR / (2 * np.pi) / 3500.0) ** 2)
        back = self.echo_back * damp
        both = one * one * back * back
        near = one / (1 - both)
        far = one * one * back / (1 - both)
        left, right = np.fft.rfft(x.mean(axis=0)), np.fft.rfft(x.mean(axis=0))
        return np.stack([np.fft.irfft(left * near, self.n), np.fft.irfft(right * far, self.n)])
