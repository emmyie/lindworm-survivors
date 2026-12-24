//! What the shop on the title screen sells: upgrades that stay for every run.

use lindworm::prelude::*;

use crate::{World, save};

pub struct Gift {
    /// Its number is saved under this name, so never change it.
    pub key: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    pub most: i32,
    /// Gold for the first level. Each level after it costs that much more.
    pub price: i32,
}

/// The order is that of the frames in `gifts.png`, and of the places below.
pub static GIFTS: [Gift; 14] = [
    gift("might", "Strength", "Damage +5 percent.", 5, 90),
    gift("health", "Toughness", "Health +10.", 5, 60),
    gift("armor", "Thick Skin", "Every hit hurts 1 less.", 3, 180),
    gift("regen", "Recovery", "Heals 0.1 health per second.", 5, 80),
    gift("haste", "Haste", "Weapons are ready 3 percent sooner.", 3, 200),
    gift("area", "Reach", "Everything is 5 percent larger.", 3, 150),
    gift("walk", "Swiftness", "You walk 4 percent faster.", 3, 110),
    gift("magnet", "Long Arms", "You pick up things from further away.", 3, 70),
    gift("growth", "Wisdom", "Experience +4 percent.", 5, 120),
    gift("greed", "Greed", "Gold +10 percent.", 5, 100),
    gift("luck", "Luck", "Luck +10 percent: more choices, better chests.", 3, 140),
    gift("reroll", "Second Thoughts", "Two more rerolls in every run.", 3, 130),
    gift("revive", "Second Life", "Stand up again, once in every run.", 1, 900),
    gift("amount", "Twin Blessing", "One more arrow, axe, stone and so on.", 1, 1800),
];

pub const MIGHT: usize = 0;
pub const HEALTH: usize = 1;
pub const ARMOR: usize = 2;
pub const REGEN: usize = 3;
pub const HASTE: usize = 4;
pub const AREA: usize = 5;
pub const WALK: usize = 6;
pub const MAGNET: usize = 7;
pub const GROWTH: usize = 8;
pub const GREED: usize = 9;
pub const LUCK: usize = 10;
pub const REROLL: usize = 11;
pub const REVIVE: usize = 12;
pub const AMOUNT: usize = 13;

const fn gift(
    key: &'static str,
    name: &'static str,
    about: &'static str,
    most: i32,
    price: i32,
) -> Gift {
    Gift { key, name, about, most, price }
}

fn saved_as(gift: usize) -> String {
    format!("gift {}", GIFTS[gift].key)
}

/// How many levels of it were bought.
pub fn level(world: &World, gift: usize) -> i32 {
    save::number(world, &saved_as(gift)).min(GIFTS[gift].most)
}

/// The levels of all gifts, in their order.
pub fn levels(world: &World) -> Vec<i32> {
    (0..GIFTS.len()).map(|gift| level(world, gift)).collect()
}

/// The price of the next level, unless there is none.
pub fn price(world: &World, gift: usize) -> Option<i32> {
    let level = level(world, gift);
    (level < GIFTS[gift].most).then(|| GIFTS[gift].price * (level + 1))
}

/// Buys the next level. Returns whether it worked.
pub fn buy(world: &mut World, gift: usize) -> bool {
    let is_bought = price(world, gift).is_some_and(|price| save::pay(world, price));
    if is_bought {
        save::add(world, &saved_as(gift), 1);
    }
    is_bought
}

/// Gives everything back for the gold that it cost.
pub fn refund(world: &mut World) {
    for (gift, sold) in GIFTS.iter().enumerate() {
        let level = level(world, gift);
        let paid: i32 = (1..=level).map(|level| sold.price * level).sum();
        save::add(world, save::GOLD, paid);
        save::set_number(world, &saved_as(gift), 0);
    }
}

/// `count` percent of `level` as a part of 1.
pub fn percent(count: i32, level: i32) -> Fx {
    Fx::ratio(count * level, 100)
}
