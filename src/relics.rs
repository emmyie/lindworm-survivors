//! Relics: strong things with a drawback. Every champion offers one of three, and they are
//! gone when the run ends. What each of them does to the hero is in `stats.rs`.

use lindworm::prelude::*;

use crate::hero::Hero;
use crate::level_up::{self, Card};
use crate::menu::{Does, Row};
use crate::{World, effects, hero, stage, ui};

pub struct Relic {
    pub name: &'static str,
    pub gives: &'static str,
    pub takes: &'static str,
}

/// The order is that of the frames in `relics.png`, and of the numbers below.
pub static RELICS: [Relic; 12] = [
    relic("Glass Eye", "Damage +30 percent.", "Health -20 percent."),
    relic("Giant's Belt", "Health +40 percent.", "You walk 8 percent slower."),
    relic("Sleipnir's Shoe", "You walk 18 percent faster.", "Damage -8 percent."),
    relic("Odin's Eye", "Experience +25 percent.", "Everything is 10 percent smaller."),
    relic("Fafnir's Gold", "Twice as much gold.", "Every hit hurts 2 more."),
    relic("Loki's Dice", "Luck +60 percent.", "Health -15 percent."),
    relic(
        "Frost Heart",
        "Weapons are ready 18 percent sooner.",
        "Food heals half, and nothing comes back by itself.",
    ),
    relic(
        "Fenrir's Chain",
        "Everything is 25 percent larger.",
        "Weapons are ready 8 percent later.",
    ),
    relic("Gungnir's Tip", "What you shoot pierces 2 more.", "Damage -10 percent."),
    relic("Raven Banner", "One more arrow, axe, stone and so on.", "Damage -12 percent."),
    relic("Hel's Kiss", "Every 12th mob that falls heals 1.", "Food does nothing."),
    relic("Bear Skin", "Rage lasts twice as long.", "Every hit hurts 1 more."),
];

pub const GLASS_EYE: usize = 0;
pub const GIANTS_BELT: usize = 1;
pub const SLEIPNIRS_SHOE: usize = 2;
pub const ODINS_EYE: usize = 3;
pub const FAFNIRS_GOLD: usize = 4;
pub const LOKIS_DICE: usize = 5;
pub const FROST_HEART: usize = 6;
pub const FENRIRS_CHAIN: usize = 7;
pub const GUNGNIRS_TIP: usize = 8;
pub const RAVEN_BANNER: usize = 9;
pub const HELS_KISS: usize = 10;
pub const BEAR_SKIN: usize = 11;

/// How many there are to choose from.
const CARDS: usize = 3;

const fn relic(name: &'static str, gives: &'static str, takes: &'static str) -> Relic {
    Relic { name, gives, takes }
}

pub fn has(hero: &Hero, relic: usize) -> bool {
    hero.relics.contains(&(relic as i32))
}

/// Opens the choice after the chest of a champion is closed.
pub fn check(world: &mut World) {
    let Some(id) = hero::find(world) else { return };
    if world.hero[id].relics_due <= 0 || !world.menu.ids().is_empty() || stage::is_won(world) {
        return;
    }
    world.hero[id].relics_due -= 1;
    let mut left: Vec<usize> =
        (0..RELICS.len()).filter(|relic| !has(&world.hero[id], *relic)).collect();
    if left.is_empty() {
        return;
    }
    let menu = ui::open(world, "menus/relic");
    for number in 0..CARDS.min(left.len()) as i32 {
        let relic = left.remove(world.random.below(left.len() as u32) as usize);
        let row = show(world, menu, number, relic);
        if number == 0 {
            world.menu[menu].chosen = Some(row);
        }
    }
    world.pause();
}

fn show(world: &mut World, menu: EntityId, number: i32, relic: usize) -> EntityId {
    let Relic { name, gives, takes } = RELICS[relic];
    let at = Vec2::new(Fx::ZERO, fx!(4.4) - fx!(3.8) * Fx::int(number));
    let row = Row::new(Does::TakeRelic, relic as i32);
    let card = Card { picture: ("relics.png", relic as i32), name };
    let id = level_up::card(world, menu, at, row, card);
    level_up::line(world, id, 0, ui::GOOD, gives);
    level_up::line(world, id, 1, ui::BAD, takes);
    id
}

/// The player chose one.
pub fn take(world: &mut World, relic: i32) {
    let Some(id) = hero::find(world) else { return };
    let before = hero::most_health(world);
    world.hero[id].relics.push(relic);
    let after = hero::most_health(world);
    // More health is there at once, and what is gone is gone.
    hero::heal(world, Fx::int((after - before).max(0)));
    let position = world.place[id].position;
    effects::ring(world, position, fx!(3), Color::hex(0xC8A0F0));
    world.sounds.play("relic.wav");
    world.log.write(format!("Relic: {}", RELICS[relic as usize].name));
}

/// How many mobs have to fall for one health, with the kiss of Hel.
const KISS: i32 = 12;

/// Called for everyone defeated, when it was counted.
pub fn kiss(world: &mut World) {
    let Some(id) = hero::find(world) else { return };
    let hero = &world.hero[id];
    if has(hero, HELS_KISS) && hero.kills % KISS == 0 {
        hero::heal(world, Fx::ONE);
    }
}
