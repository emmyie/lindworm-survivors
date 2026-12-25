"""The six pieces. All are written here note by note."""

from . import dsp
from . import instruments as ins
from .instruments import hz
from .mix import Song

# Root, fifth, octave and the third above it.
CHORDS = {
    "Dm": ("D3", "A3", "D4", "F4"),
    "C": ("C3", "G3", "C4", "E4"),
    "F": ("F2", "C3", "F3", "A3"),
    "G": ("G2", "D3", "G3", "B3"),
    "Am": ("A2", "E3", "A3", "C4"),
    "Bb": ("A#2", "F3", "A#3", "D4"),
    "Em": ("E2", "B2", "E3", "G3"),
    "D": ("D3", "A3", "D4", "F#4"),
    "E": ("E2", "B2", "E3", "G#3"),
    "B": ("B2", "F#3", "B3", "D#4"),
    "Cm": ("C3", "G3", "C4", "Eb4"),
    "Ab": ("G#2", "D#3", "G#3", "C4"),
    "Fm": ("F2", "C3", "F3", "G#3"),
    "Eb": ("D#3", "A#3", "D#4", "G4"),
}


def notes(chord):
    return [ins.midi(n) for n in CHORDS[chord]]


def low(chord, floor="C2"):
    """The root of a chord, in the octave from `floor` on."""
    root = notes(chord)[0] % 12
    base = ins.midi(floor)
    return base + (root - base) % 12


def walking_bass(song, bar, chord, following, scale, level=1.0, track="bass"):
    """Root, fifth, root and a step that leads into the next chord."""
    root = low(chord)
    target = low(following)
    steps = [m for m in range(target - 5, target + 6) if m % 12 in scale and m != target]
    lead = min(steps, key=lambda m: (abs(m - target), m > root))
    for beat, note, size, strength in ((0, root, 1.4, 1.0), (1.5, root, 0.45, 0.6), (2, root + 7, 0.9, 0.8), (3, root, 0.45, 0.7), (3.5, lead, 0.45, 0.75)):
        song.add(track, bar * 4 + beat, ins.bass(hz(note), size * song.beat, song.rng), level * strength, loose=0.003)


def arpeggio(song, track, bar, chord, order, seconds, level=1.0, ring=1.2, bright=0.5, spread=0.25):
    """Eighth notes through a chord; None is a gap."""
    pool = notes(chord)
    for i, which in enumerate(order):
        if which is None:
            continue
        strength = 1.0 if i == 0 else 0.82 if i == 4 else 0.64
        sig = ins.pluck(hz(pool[which]), seconds, song.rng, ring=ring, bright=bright)
        song.add(track, bar * 4 + i * 0.5, sig, level * strength, pan=song.tracks[track].pan + spread * (which - 1.5) / 3)


def held(song, track, bar, bars, names, voice, level=1.0, **more):
    for i, name in enumerate(names):
        sig = voice(hz(name), bars * 4 * song.beat, song.rng, **more)
        song.add(track, bar * 4, sig, level, loose=0.0, pan=song.tracks[track].pan + 0.35 * (i - (len(names) - 1) / 2))


def body(song, name, **more):
    """The wooden box of the bowed fiddle."""
    song.track(name, ("hp", 190.0), ("peak", 380.0, 1.6, 3.0), ("peak", 1150.0, 2.2, 3.0), ("peak", 2300.0, 3.0, 2.0), ("lp", 4200.0), **more)


# --- title: calm and mysterious, D dorian --------------------------------------


def title():
    song = Song("title", bpm=72, bars=20, room=3.0, room_level=0.9, echo_beats=1.5, echo_back=0.38)
    song.track("drone", ("hp", 55.0), ("peak", 220.0, 1.0, 3.0), ("lp", 850.0), gain=-11.0, room=0.2)
    song.track("lyre", ("hp", 110.0), ("peak", 900.0, 1.0, 1.5), ("lp", 5000.0), gain=-9.0, pan=-0.25, room=0.3, echo=0.12)
    song.track("lead", ("hp", 160.0), ("lp", 5200.0), gain=-7.0, pan=-0.1, room=0.35, echo=0.2)
    song.track("flute", ("hp", 240.0), ("lp", 4500.0), gain=-11.0, pan=0.2, room=0.45, echo=0.22)
    song.track("chip", ("hp", 300.0), ("lp", 3000.0), gain=-25.0, pan=0.35, room=0.5, echo=0.35)
    song.track("drum", ("hp", 48.0), ("lp", 1500.0), gain=-8.0, room=0.55)

    chords = "Dm C G Dm  Dm Dm C Dm G Dm C Dm  F C Dm Am F G Am Dm".split()
    orders = ([0, None, 1, 2, 3, None, 2, None], [0, 1, None, 2, None, 3, 2, 1], [0, None, 2, 1, 3, None, None, 2])
    assert len(chords) == song.bars, f"{song.name}: {len(chords)} chords for {song.bars} bars"
    for bar, chord in enumerate(chords):
        arpeggio(song, "lyre", bar, chord, orders[bar % 3], 2.4, level=0.62 if 12 <= bar < 20 else 0.8 if bar >= 4 else 1.0, ring=2.2, bright=0.4)
    for bar in range(0, 20, 4):
        held(song, "drone", bar, 4, ["D2", "A2"], ins.drone, fade=1.8)
    for bar in range(2, 20):
        song.pattern("drum", bar, "x.......", lambda: ins.frame_drum(song.rng), level=1.0 if bar >= 4 else 0.6)
        if bar % 2 and bar >= 4:
            song.pattern("drum", bar, ".....o.o", lambda: ins.frame_drum(song.rng), level=0.8)

    first = "A4:2 D5:1.5 C5:.5 | A4:3 -:1 | G4:1.5 E4:.5 G4:1 C5:1 | A4:3 -:1 | B4:1.5 D5:.5 B4:1 G4:1 | A4:2 F4:1 E4:1 | E4:1.5 G4:.5 E4:1 C4:1 | D4:3 -:1"
    song.melody("flute", ins.flute, first, 4, level=0.9)
    song.melody("chip", ins.chip, first, 4, octave=1, level=0.55, shape="tri")

    answer = "C5:2 A4:1 F4:1 | G4:3 -:1 | F4:1 A4:1 D5:2 | C5:1.5 B4:.5 A4:2"
    song.melody("lead", ins.pluck, answer, 12, level=1.0, length=2.2, ring=2.6, bright=0.62)
    ending = "A4:1.5 C5:.5 F5:2 | E5:1 D5:1 B4:2 | C5:1.5 A4:.5 E4:2 | D4:4"
    song.melody("flute", ins.flute, ending, 16, level=0.95)
    song.melody("lead", ins.pluck, ending, 16, level=0.45, octave=-1, length=1.8, ring=2.4)
    echo = "-:4 | -:2 E4:1 G4:1 | -:4 | -:2 E4:1 C4:1"
    song.melody("flute", ins.flute, echo, 12, level=0.6)
    return song


# --- trollwood: level 1, dark but adventurous, D minor and dorian --------------


def trollwood():
    song = Song("trollwood", bpm=112, bars=44, room=1.7, room_level=0.65, echo_beats=0.75, echo_back=0.3)
    song.track("drone", ("hp", 60.0), ("lp", 700.0), gain=-14.0, room=0.15)
    song.track("bass", ("hp", 42.0), ("lp", 1100.0), gain=-9.0, room=0.04)
    song.track("pluck", ("hp", 120.0), ("lp", 4800.0), gain=-10.0, pan=-0.35, room=0.18, echo=0.08)
    body(song, "fiddle", gain=-10.5, pan=0.12, room=0.22, echo=0.1)
    song.track("flute", ("hp", 260.0), ("lp", 4800.0), gain=-9.5, pan=0.28, room=0.3, echo=0.18)
    song.track("horns", ("hp", 110.0), ("lp", 2000.0), gain=-15.0, pan=-0.15, room=0.3)
    song.track("chip", ("hp", 280.0), ("lp", 3400.0), gain=-19.0, pan=0.4, room=0.15, echo=0.25)
    song.track("drum", ("hp", 48.0), ("lp", 5500.0), gain=-3.0, room=0.15)
    song.track("toms", ("hp", 60.0), ("lp", 3500.0), gain=-6.0, pan=-0.1, room=0.2)
    song.track("shaker", ("hp", 2500.0), ("lp", 7500.0), gain=-17.0, pan=0.45, room=0.1)

    a = "Dm Dm C Dm F C Am Dm".split()
    b = "F C G Dm Bb C Dm Am".split()
    # Interlude, A, A', B, a break, A'', and a turn back to the start.
    chords = "Dm Dm C C".split() + a + a + b + "Dm Dm C Am".split() + a + "Dm C F Am".split()
    scale = {0, 2, 4, 5, 7, 9, 10}
    assert len(chords) == song.bars, f"{song.name}: {len(chords)} chords for {song.bars} bars"
    for bar, chord in enumerate(chords):
        order = [0, 1, 2, 1, 3, 1, 2, 1] if not 20 <= bar < 28 else [0, 2, 1, 3, 0, 2, 1, 3]
        if 28 <= bar < 32:
            order = [0, 1, 2, 3, 2, 1, 2, 1]
        arpeggio(song, "pluck", bar, chord, order, 0.6, level=0.85 if 4 <= bar < 28 else 1.0, ring=0.8, bright=0.55)
        walking_bass(song, bar, chord, chords[(bar + 1) % len(chords)], scale, level=0.8 if bar < 4 else 1.0)

        quiet = bar < 4
        fill = bar % 4 == 3 and bar > 3
        song.pattern("drum", bar, "X.....x.X.......", lambda: ins.frame_drum(song.rng), level=0.75 if quiet else 1.0)
        song.pattern("drum", bar, "....x..o....x.oo" if not fill else "....x..o........", lambda: ins.frame_drum(song.rng, low=False), level=0.8, pan=0.2)
        if fill:
            for i, (note, strength) in enumerate((("A2", 0.7), ("A2", 0.55), ("F2", 0.75), ("F2", 0.6), ("D2", 0.9), ("D2", 0.8))):
                sig = ins.membrane(song.rng, hz(note), 0.3, slap=0.35, ring=0.25)
                song.add("toms", bar * 4 + 2.5 + i * 0.25, sig, strength, pan=0.35 - i * 0.12)
        elif not quiet:
            song.pattern("toms", bar, "..........o...x.", lambda: ins.membrane(song.rng, hz("D2"), 0.35, slap=0.3, ring=0.3))
        if 4 <= bar:
            song.pattern("shaker", bar, "o.x.o.x.o.x.o.xo", lambda: ins.shaker(song.rng))

    for bar in range(0, 44, 4):
        held(song, "drone", bar, 4, ["D2", "A2"], ins.drone, fade=0.8, level=1.0 if bar < 20 or bar >= 28 else 0.7)

    tune = (
        "A4:1 D5:.5 C5:.5 A4:1 G4:.5 F4:.5 | G4:.5 A4:.5 F4:.5 D4:.5 D4:1 -:1 | E4:1 G4:.5 A4:.5 G4:1 E4:.5 C4:.5 | D4:.5 E4:.5 F4:.5 G4:.5 A4:2 | "
        "A4:1 C5:.5 D5:.5 C5:1 A4:.5 F4:.5 | G4:.5 A4:.5 G4:.5 E4:.5 C4:1 E4:1 | A4:1 E4:.5 G4:.5 A4:.5 G4:.5 E4:1 | F4:.5 E4:.5 D4:.5 C4:.5 D4:2"
    )
    middle = (
        "C5:1.5 A4:.5 F4:1 A4:1 | G4:1.5 E4:.5 G4:1 C5:1 | B4:1.5 A4:.5 G4:1 B4:1 | A4:3 -:1 | "
        "D5:1.5 C5:.5 A#4:1 D5:1 | E5:1 D5:.5 C5:.5 G4:2 | F4:.5 G4:.5 A4:1 D5:1 C5:1 | A4:.5 G4:.5 E4:1 A4:2"
    )
    # The interlude calls, before the tune comes.
    song.melody("horns", ins.horn, "-:4 | D4:2 -:2 | -:4 | C4:1 G3:3", 0, level=0.8)
    # A: the fiddle alone.
    song.melody("fiddle", ins.bowed, tune, 4, length=0.96)
    song.melody("chip", ins.chip, tune, 4, level=0.45, length=0.8, shape="tri")
    # A': the flute takes it, the fiddle holds long notes under it.
    song.melody("flute", ins.flute, tune, 12, length=0.92)
    song.melody("fiddle", ins.bowed, "F4:4 | D4:4 | E4:4 | F4:2 E4:2 | C4:4 | E4:4 | C4:4 | A3:4", 12, level=0.55)
    song.melody("chip", ins.chip, tune, 12, level=0.7, octave=1, length=0.55)
    # B: a new tune, with horns under it.
    song.melody("fiddle", ins.bowed, middle, 20)
    song.melody("flute", ins.flute, "-:4 | -:4 | -:4 | -:1 D5:.5 E5:.5 F5:1 E5:1 | -:4 | -:4 | -:4 | -:2 E5:2", 20, level=0.8)
    for i, chord in enumerate(b):
        pool = notes(chord)
        held(song, "horns", 20 + i, 1, [pool[2] - 12, pool[1]], ins.horn, level=0.75, attack=0.14)
    # The break: drums and strings, and the fiddle waits.
    song.melody("flute", ins.flute, "A4:3 -:1 | D5:1 C5:1 A4:2 | G4:3 -:1 | E4:1 G4:1 A4:2", 28, level=0.75)
    song.melody("horns", ins.horn, "D3:4 | D3:4 | C3:4 | E3:4", 28, level=0.9)
    # A'': everyone.
    song.melody("fiddle", ins.bowed, tune, 32, length=0.96, level=1.05)
    song.melody("flute", ins.flute, tune, 32, octave=1, length=0.8, level=0.42)
    song.melody("chip", ins.chip, tune, 32, level=0.55, length=0.7)
    for i, chord in enumerate(a):
        held(song, "horns", 32 + i, 1, [notes(chord)[0], notes(chord)[1]], ins.horn, level=0.6, attack=0.18)
    # The turn: the last words of the tune, handed round.
    turn = "F4:.5 E4:.5 D4:1 A4:2 | E4:.5 G4:.5 C5:1 G4:2 | A4:.5 C5:.5 F5:1 C5:2 | E5:1 C5:1 A4:1 E4:1"
    song.melody("fiddle", ins.bowed, turn, 40, level=0.85)
    song.melody("flute", ins.flute, "-:4 | -:4 | -:4 | -:2 A4:1 G4:1", 40, level=0.7)
    song.melody("horns", ins.horn, "D4:4 | C4:4 | C4:4 | E4:4", 40, level=0.7)
    return song


# --- barrows: level 2, sinister, E phrygian ------------------------------------


def barrows():
    song = Song("barrows", bpm=100, bars=40, room=2.6, room_level=0.75, echo_beats=1.5, echo_back=0.34)
    song.track("throat", ("hp", 65.0), ("lp", 2400.0), gain=-8.5, room=0.2)
    song.track("bass", ("hp", 40.0), ("lp", 800.0), gain=-10.0, room=0.05)
    song.track("pluck", ("hp", 90.0), ("lp", 2600.0), gain=-9.5, pan=-0.3, room=0.2, echo=0.1)
    song.track("bell", ("hp", 170.0), ("lp", 4600.0), gain=-10.5, pan=0.2, room=0.45, echo=0.2)
    body(song, "fiddle", gain=-12.5, pan=-0.08, room=0.35, echo=0.12)
    song.track("flute", ("hp", 300.0), ("lp", 4000.0), gain=-13.0, pan=0.35, room=0.6, echo=0.3)
    song.track("chip", ("hp", 300.0), ("lp", 2800.0), gain=-21.0, pan=-0.4, room=0.3, echo=0.4)
    song.track("drum", ("hp", 45.0), ("lp", 3500.0), gain=-4.5, room=0.2)
    song.track("bones", ("hp", 800.0), ("lp", 6000.0), gain=-9.5, room=0.3, echo=0.08)

    a = "Em Em F Em Em Dm F Em".split()
    b = "Am Am F G Am C F Em".split()
    # Intro, A, A', B, A'', outro.
    chords = "Em Em Em F".split() + a + a + b + a + "Em Em F F".split()
    assert len(chords) == song.bars, f"{song.name}: {len(chords)} chords for {song.bars} bars"
    for bar, chord in enumerate(chords):
        pool = notes(chord)
        root = low(chord, "C2")
        if bar >= 2:
            # Three, three and two eighths.
            figure = [(0, pool[0], 1.0), (1.5, pool[1], 0.75), (3, pool[2], 0.85)]
            if bar % 2:
                figure += [(2.5, pool[1], 0.45), (3.5, pool[1], 0.55)]
            for beat, note, strength in figure:
                song.add("pluck", bar * 4 + beat, ins.pluck(hz(note), 0.9, song.rng, ring=0.9, bright=0.35), strength)
        if bar >= 4:
            for beat, size, strength in ((0, 1.4, 1.0), (1.5, 1.4, 0.7), (3, 0.9, 0.8)):
                song.add("bass", bar * 4 + beat, ins.bass(hz(root), size * song.beat, song.rng), strength, loose=0.003)
            song.pattern("drum", bar, "X.....x.....x...", lambda: ins.frame_drum(song.rng))
            song.pattern("drum", bar, "........x......." if bar % 4 != 3 else "........x...o.oo", lambda: ins.frame_drum(song.rng, low=False))
            if bar % 2 == 0:
                song.add("drum", bar * 4, ins.war_drum(song.rng), 0.6)
        clicks = ("x..o..x...o.x.o.", "x..o..x...x...oo")[bar % 2]
        pitches = (1750.0, 2150.0, 2600.0, 1950.0)
        for i, mark in enumerate(clicks):
            if mark != ".":
                sig = ins.bone(song.rng, pitches[(i + bar) % 4] * song.rng.uniform(0.97, 1.03))
                song.add("bones", bar * 4 + i * 0.25, sig, (1.0 if mark == "x" else 0.5) * (0.8 if bar < 2 else 1.0), pan=0.5 if i % 3 else -0.45)

    for bar in range(0, 40, 4):
        held(song, "throat", bar, 4, ["E2"], ins.throat, fade=0.9, overtones=((8, 9, 10, 9), (6, 8, 9, 8), (10, 9, 8, 6))[(bar // 4) % 3], level=0.75 if 20 <= bar < 28 else 1.0)

    tolling = (
        "E5:2 B4:1 -:1 | C5:1.5 B4:.5 G4:2 | A4:1.5 C5:.5 F5:1 E5:1 | E5:3 -:1 | "
        "G4:1 B4:1 E5:1 D5:1 | F5:1.5 E5:.5 D5:2 | C5:1 A4:1 F4:1 G4:.5 A4:.5 | E4:3 -:1"
    )
    under = (
        "A3:1 C4:1 E4:1.5 D4:.5 | C4:.5 B3:.5 A3:3 | F4:1.5 E4:.5 C4:2 | D4:1 B3:1 G3:2 | "
        "A3:.5 B3:.5 C4:1 E4:1 A4:1 | G4:2 E4:1 C4:1 | F4:1 E4:.5 D4:.5 C4:1 A3:1 | B3:.5 C4:.5 B3:3"
    )
    song.melody("bell", ins.bell, "-:4 | -:4 | E4:4 | F4:4", 0, level=0.7, length=2.0)
    # A: the bell alone.
    song.melody("bell", ins.bell, tolling, 4, length=1.8)
    song.melody("chip", ins.chip, tolling, 4, level=0.5, length=0.7)
    # A': the fiddle shadows it an octave down, a far flute cries between.
    song.melody("bell", ins.bell, tolling, 12, length=1.8, level=0.9)
    song.melody("fiddle", ins.bowed, tolling, 12, octave=-1, level=0.55)
    song.melody("flute", ins.flute, "-:2 E5:.5 F5:1.5 | -:4 | -:4 | -:2 B5:1 A5:1 | -:4 | -:4 | -:4 | -:1 B4:1 C5:.5 B4:1.5", 12, level=0.7)
    # B: the low fiddle answers.
    song.melody("fiddle", ins.bowed, under, 20, level=1.05)
    song.melody("chip", ins.chip, under, 20, level=0.6, octave=1, length=0.6, shape="tri")
    for i, chord in enumerate(b):
        song.add("bell", (20 + i) * 4, ins.bell(hz(notes(chord)[2] + 12), 2.4, song.rng), 0.4)
    # A'': the tune comes back, fuller.
    song.melody("bell", ins.bell, tolling, 28, length=1.8)
    song.melody("fiddle", ins.bowed, tolling, 28, level=0.6)
    song.melody("chip", ins.chip, tolling, 28, level=0.6, octave=-1, length=0.7)
    song.melody("flute", ins.flute, "E5:4 | E5:4 | F5:4 | G5:2 F5:2", 36, level=0.6)
    song.melody("bell", ins.bell, "-:4 | B4:4 | -:4 | C5:2 F4:2", 36, level=0.55, length=1.6)
    return song


# --- fell: level 3, cold and urgent, A minor -----------------------------------


def fell():
    song = Song("fell", bpm=126, bars=52, room=2.1, room_level=0.65, echo_beats=0.75, echo_back=0.28)
    song.track("trem", ("hp", 210.0), ("peak", 900.0, 0.8, 2.0), ("lp", 3600.0), gain=-12.5, room=0.3)
    song.track("bass", ("hp", 42.0), ("lp", 1000.0), gain=-11.0, room=0.04)
    body(song, "fiddle", gain=-10.0, pan=0.18, room=0.25, echo=0.12)
    song.track("horns", ("hp", 130.0), ("peak", 500.0, 1.0, 2.0), ("lp", 2600.0), gain=-10.0, pan=-0.28, room=0.35, echo=0.1)
    song.track("chip", ("hp", 300.0), ("lp", 3600.0), gain=-18.0, pan=0.4, room=0.15, echo=0.25)
    song.track("war", ("hp", 42.0), ("lp", 3000.0), gain=-5.5, room=0.22)
    song.track("toms", ("hp", 80.0), ("lp", 4500.0), gain=-7.5, pan=0.1, room=0.18)
    song.track("shaker", ("hp", 2500.0), ("lp", 7500.0), gain=-18.0, pan=-0.45, room=0.1)

    a = "Am Am F G Am F Dm E".split()
    b = "F C G Am F C Dm E".split()
    # Intro, A, B, A', horn calls, A'', and the storm that leads back.
    chords = "Am Am F E".split() + a + b + a + "Am Am F F Dm Dm E E".split() + a + "Am F G E Am F Dm E".split()
    assert len(chords) == song.bars, f"{song.name}: {len(chords)} chords for {song.bars} bars"
    for bar, chord in enumerate(chords):
        calm = 28 <= bar < 36
        pool = notes(chord)
        voicing = [pool[2], pool[3], pool[1] + 12]
        voicing = [m + 12 if m < ins.midi("G3") else m for m in voicing]
        for i, note in enumerate(voicing):
            sig = ins.strings(hz(note), 4 * song.beat, song.rng, rate=song.bpm / 60 * 6, attack=0.08)
            song.add("trem", bar * 4, sig, 0.75 if calm else 1.0, pan=(i - 1) * 0.55, loose=0.0)
        root = low(chord, "C2")
        for i in range(8):
            if calm and i % 4:
                continue
            note = root + (12 if i in (3, 7) else 0)
            song.add("bass", bar * 4 + i * 0.5, ins.bass(hz(note), 0.42 * song.beat, song.rng), 1.0 if i % 4 == 0 else 0.68, loose=0.002)

        fill = bar % 8 == 7
        if calm:
            song.pattern("war", bar, "X.......x.......", lambda: ins.war_drum(song.rng), level=0.8)
            if bar >= 32:
                song.pattern("toms", bar, "o.o.o.o.x.x.x.x." if bar % 2 == 0 else "x.x.x.x.xxxxXXXX", lambda: ins.membrane(song.rng, hz("A2"), 0.25, slap=0.45, ring=0.2), level=0.45 + 0.09 * (bar - 32))
        else:
            song.pattern("war", bar, "X.....x.X......." if bar % 2 == 0 else "X.....x.X.....x.", lambda: ins.war_drum(song.rng))
            song.pattern("toms", bar, "....x.oo....x.oo" if not fill else "x.xx.xx.x.xxXXXX", lambda: ins.membrane(song.rng, hz("A2"), 0.25, slap=0.45, ring=0.2))
            song.pattern("shaker", bar, "xooox.ooxooox.oo", lambda: ins.shaker(song.rng))

    hero = (
        "A4:1 E5:1.5 D5:.5 C5:1 | B4:.5 C5:.5 A4:3 | C5:1 F5:1.5 E5:.5 C5:1 | D5:2 -:2 | "
        "E5:1 A5:1.5 G5:.5 E5:1 | F5:1.5 E5:.5 C5:2 | D5:1 F5:1 E5:1 D5:1 | E5:2 B4:1 G#4:1"
    )
    answers = "-:4 | -:2 E4:.5 A4:1.5 | -:4 | -:2 D4:.75 G4:.25 B4:1 | -:4 | -:2 F4:.5 A4:1.5 | -:4 | -:2 E4:.75 G#4:.25 B4:1"
    low_tune = (
        "F4:1.5 G4:.5 A4:2 | G4:1.5 E4:.5 C4:2 | G4:1.5 A4:.5 B4:2 | C5:2 B4:1 A4:1 | "
        "A4:1.5 C5:.5 F5:2 | E5:1.5 D5:.5 C5:2 | D5:1 C5:.5 B4:.5 A4:1 D5:1 | B4:2 G#4:2"
    )
    reply = "-:4 | -:2 G5:1 E5:1 | -:4 | -:2 E5:.5 D5:.5 C5:1 | -:4 | -:2 G5:1 C6:1 | -:4 | -:2 E5:1 B5:1"
    song.melody("horns", ins.horn, "A3:4 | -:2 E3:1 A3:1 | C4:4 | B3:2 E4:2", 0, level=0.85)
    # A: the fiddle leads, the horn answers.
    song.melody("fiddle", ins.bowed, hero, 4, length=0.95)
    song.melody("horns", ins.horn, answers, 4, level=0.9)
    song.melody("chip", ins.chip, hero, 4, level=0.5, length=0.7)
    # B: the horn takes the tune.
    song.melody("horns", ins.horn, low_tune, 12, level=1.05, length=0.95)
    song.melody("fiddle", ins.bowed, reply, 12, level=0.8)
    song.melody("chip", ins.chip, low_tune, 12, level=0.45, octave=1, length=0.5, shape="tri")
    # A': both together.
    song.melody("fiddle", ins.bowed, hero, 20, length=0.95)
    song.melody("horns", ins.horn, hero, 20, octave=-1, level=0.7)
    song.melody("chip", ins.chip, hero, 20, level=0.55, octave=1, length=0.5)
    # Calls from fell to fell.
    calls = "A3:1 E4:3 | -:4 | A3:1 F4:3 | -:4 | D4:1 A4:3 | -:4 | E4:1 B4:3 | -:4"
    song.melody("horns", ins.horn, calls, 28)
    song.melody("fiddle", ins.bowed, "-:4 | A4:1 E5:3 | -:4 | C5:1 F5:3 | -:4 | D5:1 A5:3 | -:4 | G#4:1 B4:1 E5:2", 28, level=0.65)
    # A'': the hero once more.
    song.melody("fiddle", ins.bowed, hero, 36, length=0.95, level=1.05)
    song.melody("horns", ins.horn, answers, 36)
    song.melody("horns", ins.horn, "A3:4 | A3:4 | F3:4 | G3:4 | A3:4 | F3:4 | D3:4 | E3:4", 36, level=0.55)
    song.melody("chip", ins.chip, hero, 36, level=0.55, length=0.7)
    # The storm: short cells that climb.
    storm = "A4:.5 C5:.5 E5:1 A4:.5 C5:.5 E5:1 | A4:.5 C5:.5 F5:1 A4:.5 C5:.5 F5:1 | B4:.5 D5:.5 G5:1 B4:.5 D5:.5 G5:1 | B4:.5 E5:.5 G#5:3"
    song.melody("fiddle", ins.bowed, storm, 44, level=0.9)
    song.melody("horns", ins.horn, "A3:4 | C4:4 | D4:4 | E4:4", 44, level=0.8)
    song.melody("fiddle", ins.bowed, "E5:4 | F5:4 | F5:2 D5:2 | E5:2 B4:1 G#4:1", 48, level=0.85)
    song.melody("horns", ins.horn, "-:2 E4:1 A4:1 | -:2 F4:1 C4:1 | D4:4 | E4:1 E4:1 E4:2", 48, level=0.95)
    return song


# --- boss: heavy, E minor ------------------------------------------------------


def boss():
    song = Song("boss", bpm=140, bars=40, room=1.5, room_level=0.55, echo_beats=0.75, echo_back=0.25)
    song.track("low", ("hp", 55.0), ("peak", 700.0, 1.0, 3.0), ("lp", 1900.0), gain=-12.0, room=0.08)
    song.track("sub", ("hp", 38.0), ("lp", 600.0), gain=-12.0, room=0.02)
    song.track("stabs", ("hp", 160.0), ("peak", 900.0, 1.0, 2.0), ("lp", 3000.0), gain=-12.5, pan=-0.25, room=0.28, echo=0.08)
    body(song, "fiddle", gain=-11.0, pan=0.2, room=0.2, echo=0.14)
    song.track("chip", ("hp", 300.0), ("lp", 3600.0), gain=-18.5, pan=0.4, room=0.12, echo=0.2)
    song.track("war", ("hp", 42.0), ("lp", 3200.0), gain=-5.5, room=0.15)
    song.track("gallop", ("hp", 90.0), ("lp", 5000.0), gain=-6.0, pan=-0.1, room=0.14)
    song.track("toms", ("hp", 60.0), ("lp", 3500.0), gain=-7.0, pan=0.15, room=0.2)
    song.track("shaker", ("hp", 2500.0), ("lp", 7500.0), gain=-18.0, pan=0.45, room=0.08)

    a = "Em Em C D Em Em F B".split()
    b = "Am Am Em Em C D B B".split()
    # Intro, A, A', B, break, A''.
    chords = "Em Em F B".split() + a + a + b + "Em F Em B".split() + a
    assert len(chords) == song.bars, f"{song.name}: {len(chords)} chords for {song.bars} bars"
    for bar, chord in enumerate(chords):
        root = low(chord, "C2")
        pause = 28 <= bar < 32
        for beat in range(4):
            for offset, size, strength in ((0, 0.42, 1.0), (0.5, 0.2, 0.62), (0.75, 0.2, 0.74)):
                at = bar * 4 + beat + offset
                # The last beat of every other bar steps up.
                up = 1 if beat == 3 and offset and bar % 2 else 0
                for j, interval in enumerate((0, 7)):
                    sig = ins.strings(hz(root + interval + up), size * song.beat, song.rng, attack=0.008)
                    # Cut short, so that the gallop stays clear.
                    cut = dsp.samples(size * song.beat + 0.05)
                    sig = sig[:cut] * dsp.env_ar(cut, 0.002, 0.04)
                    song.add("low", at, sig, strength, pan=-0.3 + 0.6 * j, loose=0.002)
                song.add("sub", at, ins.bass(hz(root + up), size * song.beat, song.rng), strength, loose=0.002)
        song.pattern("war", bar, "X.......X......." if bar % 4 != 3 else "X.......X...x.x.", lambda: ins.war_drum(song.rng))
        if not pause:
            song.pattern("gallop", bar, "o.ooX.ooo.ooX.oo", lambda: ins.frame_drum(song.rng, low=False))
            song.pattern("shaker", bar, "x.o.x.o.x.o.x.o.", lambda: ins.shaker(song.rng))
        if bar % 4 == 3 or pause:
            for i, note in enumerate(("B2", "B2", "G2", "G2", "E2", "E2", "E2", "E2")):
                sig = ins.membrane(song.rng, hz(note), 0.3, slap=0.4, ring=0.24)
                song.add("toms", bar * 4 + 2 + i * 0.25, sig, 0.55 + 0.06 * i, pan=0.45 - i * 0.12)

        pool = notes(chord)
        stab = [pool[2], pool[1] + 12, pool[3] + 12]
        stab = [m - 12 if m > ins.midi("B4") else m for m in stab]
        if bar < 4 or pause:
            hits = ((0, 0.5, 1.0), (1.5, 0.4, 0.8))
        elif bar % 2 == 0:
            hits = ((0, 0.3, 0.9), (1.5, 0.3, 0.7))
        else:
            hits = ((2.5, 0.3, 0.65), (3.5, 0.3, 0.75))
        for beat, size, strength in hits:
            for i, note in enumerate(stab):
                sig = ins.horn(hz(note), size * song.beat, song.rng, attack=0.022)
                song.add("stabs", bar * 4 + beat, sig, strength, pan=-0.25 + 0.25 * (i - 1))

    wrath = (
        "E5:1.5 F#5:.5 G5:1 F#5:1 | E5:2 B4:2 | C5:1 E5:1 G5:1.5 E5:.5 | F#5:3 D5:1 | "
        "B5:1.5 A5:.5 G5:1 F#5:1 | G5:1 E5:1 B4:2 | A5:1.5 G5:.5 F5:1 C5:1 | D#5:2 F#5:1 B4:1"
    )
    rise = (
        "A4:1 C5:1 E5:2 | D5:.5 E5:.5 C5:1 A4:2 | G4:1 B4:1 E5:2 | F#5:.5 G5:.5 E5:1 B4:2 | "
        "C5:1 G5:1.5 F#5:.5 E5:1 | D5:1 A5:1.5 G5:.5 F#5:1 | F#5:2 B5:2 | A5:1 G5:.5 F#5:.5 D#5:2"
    )
    song.melody("fiddle", ins.bowed, "-:4 | -:4 | -:4 | -:2 B4:1 D#5:1", 0, level=0.9)
    song.melody("fiddle", ins.bowed, wrath, 4, length=0.94)
    song.melody("chip", ins.chip, wrath, 4, level=0.45, octave=-1, length=0.6)
    song.melody("fiddle", ins.bowed, wrath, 12, length=0.94)
    song.melody("fiddle", ins.bowed, wrath, 12, octave=-1, level=0.5)
    song.melody("chip", ins.chip, wrath, 12, level=0.6, length=0.6)
    song.melody("fiddle", ins.bowed, rise, 20, length=0.94)
    song.melody("chip", ins.chip, rise, 20, level=0.5, length=0.6)
    song.melody("stabs", ins.horn, "A3:4 | A3:4 | B3:4 | B3:4 | C4:4 | D4:4 | D#4:4 | F#4:4", 20, level=0.6)
    song.melody("fiddle", ins.bowed, "E4:4 | F4:4 | G4:4 | F#4:2 B4:2", 28, level=0.7)
    song.melody("fiddle", ins.bowed, wrath, 32, length=0.94, level=1.05)
    song.melody("fiddle", ins.bowed, wrath, 32, octave=-1, level=0.55)
    song.melody("chip", ins.chip, wrath, 32, level=0.65, length=0.6)
    return song


# --- helheim: level 4, the realm of the dead, C minor ---------------------------


def helheim():
    song = Song("helheim", bpm=96, bars=40, room=3.0, room_level=0.75, echo_beats=1.5, echo_back=0.34)
    song.track("drone", ("hp", 50.0), ("peak", 200.0, 1.0, 3.0), ("lp", 800.0), gain=-14.0, room=0.2)
    song.track("throat", ("hp", 60.0), ("lp", 2000.0), gain=-12.5, room=0.3)
    song.track("bass", ("hp", 40.0), ("lp", 900.0), gain=-9.5, room=0.04)
    song.track("pluck", ("hp", 100.0), ("lp", 3000.0), gain=-11.0, pan=-0.35, room=0.25, echo=0.12)
    song.track("cold", ("hp", 220.0), ("lp", 2800.0), gain=-15.0, room=0.45)
    body(song, "fiddle", gain=-11.0, pan=0.08, room=0.35, echo=0.14)
    song.track("horns", ("hp", 120.0), ("lp", 2200.0), gain=-12.5, pan=-0.2, room=0.45, echo=0.1)
    song.track("flute", ("hp", 300.0), ("lp", 4200.0), gain=-13.0, pan=0.32, room=0.55, echo=0.28)
    song.track("bell", ("hp", 180.0), ("lp", 4600.0), gain=-13.0, pan=0.3, room=0.55, echo=0.25)
    song.track("chip", ("hp", 300.0), ("lp", 2800.0), gain=-21.0, pan=-0.4, room=0.3, echo=0.35)
    song.track("drum", ("hp", 45.0), ("lp", 3800.0), gain=-3.0, room=0.22)
    song.track("war", ("hp", 42.0), ("lp", 2800.0), gain=-4.5, room=0.3)
    song.track("bones", ("hp", 800.0), ("lp", 6000.0), gain=-13.0, room=0.4, echo=0.15)

    a = "Cm Cm Bb Cm Cm Ab Fm G".split()
    b = "Eb Cm Bb Ab Eb Fm G G".split()
    # Intro, A, A', B that lifts, a thin part, A''.
    chords = "Cm Cm Ab G".split() + a + a + b + "Cm Cm Ab G".split() + a
    assert len(chords) == song.bars, f"{song.name}: {len(chords)} chords for {song.bars} bars"
    scale = {0, 2, 3, 5, 7, 8, 10}
    for bar, chord in enumerate(chords):
        pool = notes(chord)
        intro = bar < 4
        lift = 20 <= bar < 28
        thin = 28 <= bar < 32

        # The pulse of the frame drum never stops.
        if thin:
            song.pattern("drum", bar, "X..o....X..o....", lambda: ins.frame_drum(song.rng), level=0.85)
        else:
            song.pattern("drum", bar, "X..x..o.X.x...o.", lambda: ins.frame_drum(song.rng), level=0.8 if intro else 1.0)
        if not intro and not thin:
            song.pattern("drum", bar, "....x.......x.o." if bar % 4 != 3 else "....x.......xooX", lambda: ins.frame_drum(song.rng, low=False), level=0.85, pan=0.2)
            song.pattern("war", bar, "X.......x......." if not lift else "X.....x.X.......", lambda: ins.war_drum(song.rng), level=0.85)
        if bar % 2 == 1:
            song.pattern("bones", bar, "......o.....x.o.", lambda: ins.bone(song.rng, 1900.0 * song.rng.uniform(0.85, 1.2)), pan=-0.45 if bar % 4 == 1 else 0.45)

        if not thin:
            if intro:
                song.add("bass", bar * 4, ins.bass(hz(low(chord)), 3.6 * song.beat, song.rng), 0.7, loose=0.003)
            else:
                walking_bass(song, bar, chord, chords[(bar + 1) % len(chords)], scale)
            order = [0, None, 1, 2, 3, None, 2, 1] if not lift else [0, 1, 2, 3, 2, 1, 2, 1]
            arpeggio(song, "pluck", bar, chord, order, 0.8, level=0.7 if intro else 1.0, ring=1.1, bright=0.4)
        if not intro:
            # A cold breath of strings above, held for the bar.
            held(song, "cold", bar, 1, [CHORDS[chord][2], CHORDS[chord][3]], ins.strings, level=1.0 if lift else 0.7, attack=0.5)

    for bar in range(0, 40, 4):
        held(song, "drone", bar, 4, ["C2", "G2"], ins.drone, fade=1.2)
    for bar in (0, 4, 8, 28):
        held(song, "throat", bar, 4, ["C2"], ins.throat, fade=1.0, overtones=(8, 9, 10, 8), level=0.8)

    # The song of the dead: a long note that falls, twice, then climbs and sinks.
    dead = (
        "G4:2 D#4:1 F4:1 | G4:1.5 G#4:.5 G4:2 | F4:2 D4:1 D#4:1 | C4:3 -:1 | "
        "G4:2 D#4:1 F4:1 | G4:1.5 A#4:.5 C5:2 | A#4:1 G#4:1 G4:1 F4:1 | G4:4"
    )
    rise = (
        "D#5:1.5 D5:.5 A#4:2 | C5:1 D5:1 D#5:2 | F5:1.5 D#5:.5 D5:1 A#4:1 | C5:3 -:1 | "
        "D#5:1.5 F5:.5 G5:2 | F5:1 D#5:1 C5:2 | D5:1 D#5:1 F5:1 D5:1 | B4:2 D5:2"
    )
    # The intro tolls the first words of it.
    song.melody("bell", ins.bell, "G4:4 | -:4 | D#4:4 | D4:4", 0, level=0.8, length=2.0)
    # A: the fiddle sings it alone.
    song.melody("fiddle", ins.bowed, dead, 4, length=0.97)
    # A': again, the horn low under it and a far flute above.
    song.melody("fiddle", ins.bowed, dead, 12, length=0.97)
    song.melody("horns", ins.horn, dead, 12, octave=-1, level=0.6)
    song.melody("chip", ins.chip, dead, 12, level=0.6, length=0.6, shape="tri")
    song.melody("flute", ins.flute, "-:4 | -:2 C5:2 | -:4 | -:2 G5:1 D#5:1 | -:4 | -:4 | -:4 | -:2 D5:1 B4:1", 12, level=0.8)
    # B: it lifts into the major, everyone climbs.
    song.melody("fiddle", ins.bowed, rise, 20, length=0.95)
    song.melody("flute", ins.flute, rise, 20, level=0.6)
    song.melody("horns", ins.horn, "D#4:2 G4:2 | D#4:4 | D4:2 F4:2 | D#4:4 | G4:2 A#4:2 | G#4:4 | G4:4 | D4:2 G4:2", 20, level=0.9)
    song.melody("chip", ins.chip, rise, 20, level=0.5, length=0.5)
    # The thin part: drum, drone and throat; the bell remembers the song.
    song.melody("bell", ins.bell, "G4:2 D#4:2 | -:4 | G#4:2 G4:2 | D4:4", 28, level=0.85, length=2.0)
    song.melody("flute", ins.flute, "-:4 | -:2 C5:1.5 D5:.5 | D#5:4 | D5:2 B4:2", 28, level=0.6)
    # A'': the song once more, with all.
    song.melody("fiddle", ins.bowed, dead, 32, length=0.97, level=1.05)
    song.melody("horns", ins.horn, dead, 32, octave=-1, level=0.75)
    song.melody("bell", ins.bell, dead, 32, level=0.45, length=1.4)
    song.melody("chip", ins.chip, dead, 32, level=0.6, octave=1, length=0.5)
    return song


SONGS = {f.__name__: f for f in (title, trollwood, barrows, fell, boss, helheim)}
