//! What stays between two runs. An exported game remembers its settings, which are
//! numbers with names, so progress is saved as settings of our own. The editor starts
//! every run without any.

use lindworm::prelude::*;

use crate::World;

/// A setting reaches to 32,767, and gold can be more than that. The rest goes into a
/// second setting.
const PART: i32 = 10_000;
const MOST: i32 = 99_999_999;

pub fn number(world: &World, name: &str) -> i32 {
    let part = |name: &str| world.settings.get(name).map_or(0, Fx::floor);
    part(name) + part(&large(name)) * PART
}

pub fn set_number(world: &mut World, name: &str, value: i32) {
    let value = value.clamp(0, MOST);
    world.settings.set(name, Fx::int(value % PART));
    let large = large(name);
    if value >= PART || world.settings.get(&large).is_some() {
        world.settings.set(&large, Fx::int(value / PART));
    }
}

pub fn add(world: &mut World, name: &str, more: i32) {
    let value = number(world, name).saturating_add(more);
    set_number(world, name, value);
}

/// Pays, if there is enough gold.
pub fn pay(world: &mut World, price: i32) -> bool {
    let gold = number(world, GOLD);
    if gold < price {
        return false;
    }
    set_number(world, GOLD, gold - price);
    true
}

pub const GOLD: &str = "gold";
pub const KILLS: &str = "kills";

/// How often a level was won. Levels count from 0.
pub fn wins(stage: i32) -> String {
    format!("wins {}", stage + 1)
}

/// How often a hero won. Heroes count from 0.
pub fn hero_wins(hero: i32) -> String {
    format!("hero wins {hero}")
}

/// How many tiers of a level are open.
pub fn tiers(stage: i32) -> String {
    format!("tiers {}", stage + 1)
}

/// The longest time in a level, in seconds.
pub fn best(stage: i32) -> String {
    format!("best {}", stage + 1)
}

fn large(name: &str) -> String {
    format!("{name} x10000")
}
