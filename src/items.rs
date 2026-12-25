//! Every weapon and charm: its texts, its numbers, and what each level adds.
//!
//! The frames of `items.png` are in the order of [`Item`].

use lindworm::prelude::*;

/// Everything that a hero can carry.
#[derive(Choice, Default, Debug)]
pub enum Item {
    #[default]
    Bow,
    Axe,
    Sword,
    Runes,
    Thunder,
    Flask,
    Rime,
    Horn,
    Raven,
    Nettle,
    UllrsBow,
    Oath,
    Tyrfing,
    ElderCircle,
    Mjolnir,
    MuspelFire,
    Fimbulwinter,
    Gjallarhorn,
    HuginAndMunin,
    WreathOfHel,
    Whetstone,
    Feather,
    MoonDial,
    Amber,
    MeadHorn,
    Herbs,
    IronMail,
    Boots,
    MagpiesEye,
    TwinKnot,
    SkaldsTale,
    Clover,
    WolfsTooth,
    LokisSpark,
    IdunsApple,
    WarDrum,
}

/// Those that can be found, without evolutions.
pub const WEAPONS: [Item; 10] = [
    Item::Bow,
    Item::Axe,
    Item::Sword,
    Item::Runes,
    Item::Thunder,
    Item::Flask,
    Item::Rime,
    Item::Horn,
    Item::Raven,
    Item::Nettle,
];
/// Some of them have to be opened by a deed first.
pub const CHARMS: [Item; 16] = [
    Item::Whetstone,
    Item::Feather,
    Item::MoonDial,
    Item::Amber,
    Item::MeadHorn,
    Item::Herbs,
    Item::IronMail,
    Item::Boots,
    Item::MagpiesEye,
    Item::TwinKnot,
    Item::SkaldsTale,
    Item::Clover,
    Item::WolfsTooth,
    Item::LokisSpark,
    Item::IdunsApple,
    Item::WarDrum,
];
/// The highest level of a weapon. After that, only a chest makes it better.
pub const MOST_WEAPON: i32 = 7;
/// How many of each kind a hero can carry.
pub const SLOTS: usize = 5;

/// What a weapon does at some level, before charms.
#[derive(Clone, Copy, Debug)]
pub struct Numbers {
    pub damage: Fx,
    /// Seconds between two uses.
    pub cooldown: Fx,
    /// Arrows, stones, flashes and so on.
    pub count: i32,
    /// 1 is the size of the picture. For circles around the hero, it is the radius.
    pub area: Fx,
    /// Units per second of what flies.
    pub speed: Fx,
    /// Seconds that it lasts.
    pub lasts: Fx,
    /// How many mobs it can hit before it is gone.
    pub pierce: i32,
    /// How fast it throws mobs back.
    pub push: Fx,
}

/// What a level adds to a weapon.
#[derive(Clone, Copy, Debug)]
enum Gain {
    Damage(i32),
    More(i32),
    /// Added to the area, in hundredths.
    Area(i32),
    /// What is left of the cooldown, in hundredths.
    Sooner(i32),
    /// In tenths of a second.
    Longer(i32),
    Pierce(i32),
}
use Gain::{Area, Damage, Longer, More, Pierce, Sooner};

struct Weapon {
    first: Numbers,
    /// What there is more of, such as an arrow.
    unit: &'static str,
    /// For the levels from 2.
    gains: [&'static [Gain]; 6],
}

const BASE: Numbers = Numbers {
    damage: fx!(10),
    cooldown: fx!(1),
    count: 1,
    area: fx!(1),
    speed: fx!(12),
    lasts: fx!(1),
    pierce: 1,
    push: fx!(4),
};

const fn weapon(first: Numbers, unit: &'static str, gains: [&'static [Gain]; 6]) -> Weapon {
    Weapon { first, unit, gains }
}

static LEVELS: [Weapon; 10] = [
    // Hunting Bow
    weapon(
        Numbers { damage: fx!(10), cooldown: fx!(0.95), speed: fx!(15), pierce: 1, ..BASE },
        "arrow",
        [
            &[More(1)],
            &[Damage(5)],
            &[More(1)],
            &[Pierce(1), Damage(3)],
            &[More(1), Sooner(88)],
            &[Damage(10), Pierce(2)],
        ],
    ),
    // Throwing Axe
    weapon(
        Numbers {
            damage: fx!(16),
            cooldown: fx!(1.7),
            speed: fx!(13),
            pierce: 99,
            push: fx!(6),
            ..BASE
        },
        "axe",
        [
            &[Damage(6)],
            &[More(1)],
            &[Area(20), Damage(4)],
            &[Sooner(82)],
            &[More(1)],
            &[Damage(12), Area(20)],
        ],
    ),
    // Old Sword
    weapon(
        Numbers { damage: fx!(14), cooldown: fx!(1.25), pierce: 99, push: fx!(7), ..BASE },
        "sweep",
        [
            &[More(1)],
            &[Damage(6)],
            &[Area(15)],
            &[Damage(6), Sooner(88)],
            &[Area(20)],
            &[Damage(12), More(1)],
        ],
    ),
    // Rune Stones
    weapon(
        Numbers {
            damage: fx!(9),
            cooldown: fx!(2.6),
            count: 2,
            area: fx!(2.5),
            speed: fx!(200),
            lasts: fx!(4),
            pierce: 99,
            push: fx!(5),
        },
        "stone",
        [
            &[More(1)],
            &[Damage(4), Longer(5)],
            &[More(1)],
            &[Area(35), Sooner(80)],
            &[More(1), Longer(5)],
            &[Damage(8), More(1)],
        ],
    ),
    // Thunder Amulet
    weapon(
        Numbers { damage: fx!(22), cooldown: fx!(2), count: 2, push: fx!(1), ..BASE },
        "flash",
        [
            &[More(1)],
            &[Damage(12)],
            &[More(1), Area(20)],
            &[Damage(14)],
            &[More(1), Sooner(85)],
            &[Damage(22), More(1)],
        ],
    ),
    // Ember Flask
    weapon(
        Numbers {
            damage: fx!(6),
            cooldown: fx!(2.7),
            area: fx!(1.55),
            lasts: fx!(3),
            push: fx!(0),
            ..BASE
        },
        "flask",
        [
            &[Damage(2), Area(15)],
            &[More(1)],
            &[Longer(6), Damage(2)],
            &[More(1)],
            &[Area(30), Sooner(88)],
            &[Damage(5), More(1)],
        ],
    ),
    // Rime Staff
    weapon(
        Numbers {
            damage: fx!(9),
            cooldown: fx!(1.4),
            count: 3,
            speed: fx!(12),
            lasts: fx!(0.6),
            pierce: 3,
            push: fx!(2),
            ..BASE
        },
        "shard",
        [
            &[Damage(4)],
            &[More(2)],
            &[Pierce(2), Longer(1)],
            &[Damage(6), Sooner(85)],
            &[More(2)],
            &[Damage(10), Pierce(2)],
        ],
    ),
    // War Horn
    weapon(
        Numbers {
            damage: fx!(9),
            cooldown: fx!(2.8),
            area: fx!(3.4),
            speed: fx!(11),
            pierce: 99,
            push: fx!(11),
            ..BASE
        },
        "wave",
        [
            &[Damage(5)],
            &[Area(50)],
            &[Sooner(80)],
            &[Damage(8), Area(40)],
            &[More(1)],
            &[Damage(12), Sooner(85)],
        ],
    ),
    // Tame Raven
    weapon(
        Numbers {
            damage: fx!(13),
            cooldown: fx!(0.9),
            area: fx!(0.9),
            speed: fx!(14),
            push: fx!(3),
            ..BASE
        },
        "raven",
        [
            &[Damage(5)],
            &[More(1)],
            &[Sooner(75), Damage(4)],
            &[Area(35)],
            &[More(1)],
            &[Damage(14)],
        ],
    ),
    // Nettle Wreath
    weapon(
        Numbers { damage: fx!(5), cooldown: fx!(0.45), area: fx!(2.4), push: fx!(2), ..BASE },
        "ring",
        [
            &[Area(25)],
            &[Damage(2)],
            &[Area(25)],
            &[Damage(2), Sooner(88)],
            &[Area(30)],
            &[Damage(5)],
        ],
    ),
];

/// The evolutions, in the order of the weapons.
static EVOLVED: [Numbers; 10] = [
    // Ullr's Bow
    Numbers {
        damage: fx!(30),
        cooldown: fx!(0.11),
        speed: fx!(20),
        pierce: 4,
        push: fx!(5),
        ..BASE
    },
    // Berserker's Oath
    Numbers {
        damage: fx!(46),
        cooldown: fx!(1.5),
        count: 8,
        area: fx!(1.5),
        speed: fx!(9),
        lasts: fx!(2.6),
        pierce: 99,
        push: fx!(8),
    },
    // Tyrfing
    Numbers { damage: fx!(58), cooldown: fx!(0.8), area: fx!(1.5), push: fx!(8), ..BASE },
    // Elder Circle
    Numbers {
        damage: fx!(30),
        cooldown: fx!(1),
        count: 8,
        area: fx!(3.4),
        speed: fx!(230),
        lasts: fx!(1000),
        pierce: 99,
        push: fx!(6),
    },
    // Mjolnir
    Numbers { damage: fx!(120), cooldown: fx!(1.1), count: 8, area: fx!(2), push: fx!(2), ..BASE },
    // Muspel Fire
    Numbers {
        damage: fx!(22),
        cooldown: fx!(2.4),
        count: 6,
        area: fx!(2.1),
        lasts: fx!(4.4),
        push: fx!(0),
        ..BASE
    },
    // Fimbulwinter
    Numbers {
        damage: fx!(58),
        cooldown: fx!(2),
        area: fx!(8),
        speed: fx!(12),
        pierce: 99,
        push: fx!(3),
        ..BASE
    },
    // Gjallarhorn
    Numbers {
        damage: fx!(66),
        cooldown: fx!(1.8),
        count: 3,
        area: fx!(8.5),
        speed: fx!(15),
        pierce: 99,
        push: fx!(8),
        ..BASE
    },
    // Hugin and Munin
    Numbers {
        damage: fx!(52),
        cooldown: fx!(0.18),
        count: 2,
        area: fx!(1.6),
        speed: fx!(20),
        push: fx!(4),
        ..BASE
    },
    // Wreath of Hel
    Numbers { damage: fx!(17), cooldown: fx!(0.35), area: fx!(3.9), push: fx!(2), ..BASE },
];

/// The name, and what it does. At most 100 letters, so that it fits on a card.
static TEXTS: [(&str, &str); 36] = [
    ("Hunting Bow", "Shoots at whoever is closest."),
    ("Throwing Axe", "Flies through everything, and comes back."),
    ("Old Sword", "Sweeps in front of you, and behind you."),
    ("Rune Stones", "Circle around you for a while."),
    ("Thunder Amulet", "Lightning strikes wherever it likes."),
    ("Ember Flask", "Sets the ground on fire."),
    ("Rime Staff", "Shards of ice that make mobs slow."),
    ("War Horn", "A loud wave throws everyone back."),
    ("Tame Raven", "Dives at your enemies."),
    ("Nettle Wreath", "Stings all who come close."),
    ("Ullr's Bow", "Never stops shooting."),
    ("Berserker's Oath", "Eight axes spin outward."),
    ("Tyrfing", "Cuts all around, and drinks blood."),
    ("Elder Circle", "Eight stones that never rest."),
    ("Mjolnir", "The storm itself."),
    ("Muspel Fire", "A ring of fire that follows you."),
    ("Fimbulwinter", "A cold that stops everything."),
    ("Gjallarhorn", "Three waves that end the world."),
    ("Hugin and Munin", "They see all, and bring you what glitters."),
    ("Wreath of Hel", "Whoever dies in it heals you."),
    ("Whetstone", "Damage +10 percent."),
    ("Raven Feather", "What you shoot is 12 percent faster and pierces more."),
    ("Moon Dial", "Weapons are ready 7 percent sooner."),
    ("Amber", "Everything is 10 percent larger."),
    ("Mead Horn", "Health +15 percent."),
    ("Healing Herbs", "Heals 0.4 health per second."),
    ("Iron Mail", "Every hit hurts 1 less."),
    ("Wolfskin Boots", "You walk 8 percent faster."),
    ("Magpie's Eye", "You pick up things from further away."),
    ("Twin Knot", "One more arrow, axe, stone and so on."),
    ("Skald's Tale", "Experience +8 percent."),
    ("Four-Leaf Clover", "Luck +10 percent: more choices, better chests."),
    ("Wolf's Tooth", "Lucky hits come 4 percent more often, and hurt more."),
    ("Loki's Spark", "5 percent of all who fall burst, and hurt others."),
    ("Idun's Apple", "Every new level heals 6 health."),
    ("War Drum", "Rage comes 15 percent sooner, and lasts longer."),
];

/// The charm that each weapon needs, in the order of the weapons.
const PAIRS: [Item; 10] = [
    Item::Feather,
    Item::MeadHorn,
    Item::Whetstone,
    Item::MoonDial,
    Item::TwinKnot,
    Item::Amber,
    Item::Boots,
    Item::SkaldsTale,
    Item::MagpiesEye,
    Item::Herbs,
];
const EVOLUTIONS: [Item; 10] = [
    Item::UllrsBow,
    Item::Oath,
    Item::Tyrfing,
    Item::ElderCircle,
    Item::Mjolnir,
    Item::MuspelFire,
    Item::Fimbulwinter,
    Item::Gjallarhorn,
    Item::HuginAndMunin,
    Item::WreathOfHel,
];

impl Item {
    /// The frame in `items.png`.
    pub fn frame(self) -> i32 {
        self as i32
    }

    pub fn name(self) -> &'static str {
        TEXTS[self as usize].0
    }

    pub fn about(self) -> &'static str {
        TEXTS[self as usize].1
    }

    /// Also true for an evolution.
    pub fn is_weapon(self) -> bool {
        (self as usize) < 20
    }

    pub fn is_evolved(self) -> bool {
        (10..20).contains(&(self as usize))
    }

    /// The highest level.
    pub fn most(self) -> i32 {
        match self {
            Item::TwinKnot => 2,
            _ if self.is_evolved() => 1,
            _ if self.is_weapon() => MOST_WEAPON,
            _ => 5,
        }
    }

    /// The charm that a weapon needs for its evolution.
    pub fn pair(self) -> Option<Item> {
        PAIRS.get(self as usize).copied()
    }

    /// What a weapon can become.
    pub fn evolution(self) -> Option<Item> {
        EVOLUTIONS.get(self as usize).copied()
    }

    /// The numbers of a weapon at a level, before charms.
    ///
    /// # Panics
    ///
    /// If it is a charm.
    pub fn numbers(self, level: i32) -> Numbers {
        let index = self as usize;
        if self.is_evolved() {
            return EVOLVED[index - 10];
        }
        let mut numbers = LEVELS[index].first;
        let gains = LEVELS[index].gains.iter().take((level - 1).max(0) as usize);
        for gain in gains.copied().flatten() {
            match *gain {
                Damage(more) => numbers.damage += Fx::int(more),
                More(more) => numbers.count += more,
                Area(more) => numbers.area += Fx::ratio(more, 100),
                Sooner(left) => numbers.cooldown = numbers.cooldown * Fx::ratio(left, 100),
                Longer(more) => numbers.lasts += Fx::ratio(more, 10),
                Pierce(more) => numbers.pierce += more,
            }
        }
        numbers
    }

    /// What the next level adds. `level` is the one that it gets.
    pub fn gain(self, level: i32) -> String {
        if level <= 1 || !self.is_weapon() || self.is_evolved() {
            return self.about().to_owned();
        }
        let weapon = &LEVELS[self as usize];
        let gains = weapon.gains.get(level as usize - 2).copied().unwrap_or_default();
        let words = gains.iter().map(|gain| match *gain {
            Damage(more) => format!("Damage +{more}."),
            More(1) => format!("One more {}.", weapon.unit),
            More(more) => format!("{more} more {}s.", weapon.unit),
            Area(_) => "Larger.".to_owned(),
            Sooner(left) => format!("Ready {} percent sooner.", 100 - left),
            Longer(_) => "Lasts longer.".to_owned(),
            Pierce(1) => "Goes through one more mob.".to_owned(),
            Pierce(more) => format!("Goes through {more} more mobs."),
        });
        words.collect::<Vec<_>>().join(" ")
    }
}
