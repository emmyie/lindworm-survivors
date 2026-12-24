#!/usr/bin/env python3
"""Draws every picture of the game into `pictures`. Needs Pillow and numpy.

Run it from anywhere: python3 tools/make_pictures.py [part ...]
A part is one of the files in `tools/art`, such as `mobs`. Without any, all are drawn.
It prints how the sheets are cut, as JSON, for the files in `animations`.
"""

import importlib
import json
import sys

from art import kit

PARTS = ["heroes", "mobs", "bosses", "items", "effects", "land", "title"]


def main():
    for part in sys.argv[1:] or PARTS:
        importlib.import_module(f"art.{part}").draw()
    print(json.dumps(kit.SHEETS))


if __name__ == "__main__":
    main()
