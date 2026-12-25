# Lindworm survivors: design

A survivors-like in the Lindworm engine. You walk, your weapons fight by themselves, and you
choose what to become. A run lasts ten minutes and ends with a boss.

## Decided by the owner, 2026-12-24

- **Theme:** Nordic folklore. Hunters against draugr, trolls and wisps, with a giant lindworm
  as the final boss.
- **Runs:** levels of 10 minutes, three at first. Each has its own mobs, look and boss. The next one
  unlocks when you win.
- **Aiming:** all automatic. The player only moves.
- **Progress:** gold buys permanent upgrades and unlocks heroes with their own weapons.
- **Look:** pixel art, dark and moody, drawn by a script in this project.
- **Sound:** synthesized by a script in this project. No outside samples and no paid services.
- **Difficulty:** fair, and rising with each level. Level 1 can be won within a few tries.
  Level 3 wants a good build and some upgrades.

## Decided by the owner for 0.1.1, 2026-12-25

- **Reasons for one more run:** deeds, rage, relics and harder tiers, all four of them.
- **Items:** four new charms and no new weapons.
- **A fourth level** after Worm's Fell: Helheim, the hardest one.
- **The Barrows** get a little easier between 2:30 and 4:10. Their end stays tough.
- **Sound:** the style is right, so new sounds and songs follow it.

## What makes the genre work

From the research on Vampire Survivors and the games after it:

- **A reward every 20 seconds.** Level-ups come fast at first and slow down later.
- **Choices with limits.** Few slots, so every pick rules something out.
- **Evolutions.** A full weapon and the right charm become something much stronger. They come
  from chests, and chests come from elites.
- **Waves by the minute.** A list says which mobs come when, and tops them up to a minimum.
  Calm and pressure alternate. There is a limit on how many are alive at once.
- **Power from both sides.** Mobs grow with time, and the player grows faster if the build
  is good.
- **Always something left over.** Gold from a lost run still buys something. Besides what lies
  on the ground, every full minute pays: 10, 15 or 25 gold, depending on the level.

## The run

- 5 weapons with 7 levels, 5 charms with 5 levels.
- Level-up: choose 1 of 3, or of 4 with luck. Rerolls come from the shop. When few items are
  left, two small bonuses without a highest level fill up the choice.
- Elites drop chests: 1, 3 or 5 upgrades, and an evolution if one is ready. After the chest
  comes a relic: 1 of 3, each with something it gives and something it takes.
- **Rage:** a bar below the health fills with everyone defeated, and gets empty without. When
  it is full, there are 8 seconds of more damage, speed and reach for gems. It takes 60 mobs
  at the start, and 90 more with every minute, which is about ten rages in a good run.
- **Experience is never lost.** No more than 220 gems lie around. After that, a new one takes
  over what the furthest one is worth. At first it was the other way around: the furthest one
  got it all. In a late level, half of everyone defeated left nothing in view, and it looked
  like a bug.
- At 10:00 everything is swept away and the boss comes. Defeating it wins the run.
- Lanterns on the way hold gold, food, a magnet rune, a frost rune or a thunder rune.

| Weapon | What it does | Charm for the evolution | Evolution |
|---|---|---|---|
| Hunting Bow | Arrows at the nearest mob | Raven Feather | Ullr's Bow |
| Throwing Axe | Flies out and comes back | Mead Horn | Berserker's Oath |
| Old Sword | Sweeps to both sides | Whetstone | Tyrfing |
| Rune Stones | Circle around you | Moon Dial | Elder Circle |
| Thunder Amulet | Lightning at random mobs | Twin Knot | Mjolnir |
| Ember Flask | Burning ground | Amber | Muspel Fire |
| Rime Staff | Shards that slow | Wolfskin Boots | Fimbulwinter |
| War Horn | A wave that pushes back | Skald's Tale | Gjallarhorn |
| Tame Raven | Dives at mobs | Magpie's Eye | Hugin and Munin |
| Nettle Wreath | Hurts whatever is near | Healing Herbs | Wreath of Hel |

Six charms have no evolution: Iron Mail, Four-Leaf Clover, and the four that a deed opens:

| Charm | What it does | Deed that opens it |
|---|---|---|
| Wolf's Tooth | More lucky hits, that hurt more | Evolve a weapon |
| Loki's Spark | Some of those who fall burst, and hurt others | Win Trollwood |
| Idun's Apple | Every new level heals | Defeat 500 in one run |
| War Drum | Rage comes sooner, and lasts longer | Defeat 10000 in all |

A deed can be done in any run, and counts at once. Whoever played before there were deeds gets
those that the saved numbers already prove.

| Level | Mobs | Boss |
|---|---|---|
| Trollwood | Vatte, night raven, wolf, wisp, troll | The Troll King |
| The Barrows | Draugr, myling, gast, bone archer, barrow wight | The Barrow King |
| Worm's Fell | Frost wolf, rime wisp, wormling, valravn, rime troll | The Lindworm |
| Helheim | Shade, hound of Hel, mara, dead seeress, bone giant | Hel |

The barrows have walls above and below. The other levels never end. In Helheim, ghost fire
breaks out of the ground where the hero stands. A ring shows where, and it burns mobs too.

**Tiers:** a level that was won can be played at tier 1, and winning a tier opens the next, up
to 5. For each tier, mobs have 35 percent more health and hurt 12 percent more. All gold rises
by 30 percent, and experience by 10.

## How hard it is

A bot walks away from mobs and toward gems, and takes sensible cards. It is no good player,
so it shows how levels and heroes compare, not how often a person wins. Two rules came out of
measuring:

- **A level begins with weak mobs, however late it comes.** The third one first began with mobs
  that took five arrows. Nobody leveled up, and every run was lost after three minutes. Now
  health starts low everywhere and grows faster in later levels. A test watches over it.
- **A shop is measured by gold, not by percent.** The second life and the extra projectile
  cost a third of everything and decide the most.

| Level | Gold spent before | Runs that the bot wins, of 32 |
|---|---|---|
| Trollwood | 0 | 25 |
| The Barrows | 0 | 7 |
| The Barrows | 1500 | 23 |
| Worm's Fell | 3000 | 12 |
| Helheim | 5000 | 16 |

In 0.1.0, the bot won none of 32 runs in the barrows without upgrades, and most ended between
2:30 and 4:30. Two things made it hard: the experience that lay out of view, and the third and
fourth minute. Now fewer and weaker mobs come until 5:10, and tougher ones after that.

Rage, relics and the experience that is not lost any more make the hero stronger, so mobs grow
faster in every level than they did in 0.1.0.

## How it is built

- **No engine physics.** Hundreds of mobs that push each other and never bounce need less than
  a physics solver. `grid.rs` finds neighbors, and `mob.rs` keeps mobs apart.
- **Numbers live where they can be tuned.** Mobs, heroes, levels and waves are scenes, so they
  can be changed in the editor. Items are tables in `items.rs`, because their texts and levels
  belong together.
- **Weapons and charms are objects** inside of the hero. The editor shows them while a run
  is looked at.
- **Progress is saved as settings of the game.** An exported game remembers them. In the
  editor, every run starts without any, so `Game` in the main scene has switches for trying
  things out.
- **The view** is 40 by 22.5 units with 16 pixels per unit, which is 640 by 360 pixels: exactly
  2, 3 or 4 screen pixels each at 720p, 1080p and 1440p.
- The font of the engine has no `%`, `&` or umlauts, so texts avoid them.
