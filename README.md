# Lindworm Survivors

A survivors-like in the [Lindworm engine](https://github.com/emmyie/Lindworm), version 0.1.7.
Its first version was made in one prompt.

You only walk. Your weapons fight by
themselves, and with every level you choose what to become. After ten minutes the boss comes.

- **4 levels**, each with 5 kinds of mobs, a look, music and a boss of its own. Winning one
  opens the next, and **5 harder tiers** of the same level that pay more.
- **6 heroes**, 5 of them for gold.
- **10 weapons** with 7 levels, **16 charms** with 5 levels, and **10 evolutions**.
- **12 relics** from champions, each with a price, for one run.
- **Rage**: defeat many quickly, and you are faster and stronger for a few seconds.
- **20 deeds** that pay gold, and open 4 of the charms.
- **14 upgrades** that stay for every run.
- Everything works with keys, the mouse or a controller.

## Play

Download it for [Linux](https://github.com/emmyie/lindworm-survivors/releases/latest/download/lindworm-survivors-linux.tar.gz),
[Windows](https://github.com/emmyie/lindworm-survivors/releases/latest/download/lindworm-survivors-windows.zip)
or the [web](https://github.com/emmyie/lindworm-survivors/releases/latest/download/lindworm-survivors-web.zip),
and unpack it. The web version is a single page that opens in a browser.

To open the game in the editor:

1. Install the newest [Rust](https://rustup.rs) and the editor of
   [Lindworm 0.1.7](https://github.com/emmyie/Lindworm/releases/tag/v0.1.7).
2. Clone this repository, open its folder in the editor, and press F5. The editor also
   corrects the path to the engine in `Cargo.toml`, which `cargo test` needs.

To export it yourself, press Ctrl E in the editor. Then start one of these:

- `exports/linux/lindworm-survivors`
- `exports/windows/lindworm-survivors.exe`
- `exports/web/index.html`, in a browser

The editor forgets gold, upgrades, deeds and unlocked heroes and levels after every run. The
exported games remember them. To try things out in the editor, set `test_gold` or
`test_opens_all` on `Game` in the scene `main`, and take that back before you export.

| | Keys | Controller |
|---|---|---|
| Walk, choose | W A S D or arrows | Left stick or D-pad |
| Press | Enter or Space | A |
| Take a card | 1 to 4 | |
| Pause | Escape or P | Start |
| Back | Escape or Backspace | B |

## How a weapon evolves

Bring it to level 7, own the charm that belongs to it, and open a chest. Elites
carry chests. Every card names what belongs together, and so does the book of items.

## Change things

| What | Where |
|---|---|
| Mobs, bosses and heroes | `scenes/mobs`, `scenes/bosses`, `scenes/heroes` |
| Waves, and how hard a level is | the objects in `scenes/levels` |
| Weapons, charms and evolutions | the tables in `src/items.rs` |
| Upgrades and their prices | `src/gifts.rs` |
| Relics | their texts in `src/relics.rs`, and what they do in `src/stats.rs` |
| Rage | `src/rage.rs` |
| Deeds | `src/deeds.rs` |
| Pictures | `tools/art`, then `python3 tools/make_pictures.py` |
| Sounds and music | `tools/audio`, then `python3 tools/make_sounds.py` |

The two scripts write over the files in `pictures` and `sounds`, so change either the script
or the file, not both.

## Test and measure

`cargo test --release` takes a few seconds. These tools only run when they are asked for:

```sh
# 32 whole runs of the bot: level, runs, gold spent in the shop before, number of the hero,
# and the tier if you like
BALANCE="levels/barrows 32 1500 0" cargo test --release tools::balance -- --ignored --nocapture
# What each weapon does alone against a crowd
cargo test --release tools::weapons -- --ignored --nocapture
# A picture of a level after 5 and 45 seconds, without a window
LOOK="levels/trollwood 1 5 45" cargo test --release tools::look -- --ignored
python3 tools/look.py target/look/levels-trollwood-*.txt
```

The design, and why it is like this, is in `docs/DESIGN.md`.

## License

Lindworm Survivors uses the [MIT license](LICENSE).
