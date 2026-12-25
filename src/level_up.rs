//! The choice at every new level.

use lindworm::prelude::*;

use crate::hero::Hero;
use crate::items::{CHARMS, Item, WEAPONS};
use crate::menu::Does;
use crate::ui::{self, Pen};
use crate::{World, arsenal, hero, layers, menu, relics, stage};

/// The top of the scene `menus/level_up`.
#[derive(Component)]
pub struct Offer {
    /// The heading, which says the new level.
    pub title: Option<EntityId>,
    /// What the player can choose from.
    #[hidden]
    pub items: Vec<Item>,
}

const FRAME: i32 = layers::MENU + 10;
/// Chosen when nothing is left to learn.
const GOLD: i32 = 25;
const HEALTH: i32 = 30;
/// What the two without a highest level add each time: percent of damage, and health.
pub const STRENGTH: i32 = 3;
pub const VIGOR: i32 = 5;
/// Numbers of the cards that are no items.
pub const TAKES_GOLD: i32 = 100;
pub const TAKES_FOOD: i32 = 101;
/// These two fill up the choice when few items are left. They have no highest level, so that
/// a new level is always worth something.
pub const TAKES_STRENGTH: i32 = 102;
pub const TAKES_VIGOR: i32 = 103;

/// Opens the choice when there is enough experience.
pub fn check(world: &mut World) {
    let Some(id) = hero::find(world) else { return };
    let hero = &mut world.hero[id];
    let needed = Fx::int(hero::needed(hero.level));
    if hero.xp < needed || !world.menu.ids().is_empty() || stage::is_won(world) {
        return;
    }
    let hero = &mut world.hero[id];
    hero.xp -= needed;
    hero.level += 1;
    let level = hero.level;
    let apple = arsenal::level(world, Item::IdunsApple);
    hero::heal(world, Fx::int(6 * apple));
    world.log.write(format!("Level {level}"));
    world.sounds.play(Sound { volume: fx!(0.6), ..Sound::of("level_up.wav") });
    let menu = ui::open(world, "menus/level_up");
    let title = world.offer[menu].title;
    if let Some(text) = title.and_then(|title| world.text.get_mut(title)) {
        text.text = format!("Level {level}");
    }
    deal(world, menu);
    world.pause();
}

/// Puts new cards on the table.
fn deal(world: &mut World, menu: EntityId) {
    let old = world.row.iter().filter(|(_, row)| row.does == Does::TakeCard).map(|(id, _)| id);
    let old: Vec<EntityId> = old.collect();
    old.into_iter().for_each(|id| world.objects.remove(id));
    let items = choose(world);
    let mut cards: Vec<i32> = items.iter().map(|item| item.frame()).collect();
    if cards.len() < 3 {
        cards.extend([TAKES_STRENGTH, TAKES_VIGOR]);
    }
    if items.is_empty() {
        cards.push(TAKES_GOLD);
        let is_kissed = |(_, hero): (EntityId, &Hero)| relics::has(hero, relics::HELS_KISS);
        if !world.hero.iter().any(is_kissed) {
            cards.push(TAKES_FOOD);
        }
    }
    let count = cards.len() as i32;
    for (card, number) in cards.into_iter().zip(0..) {
        let y = fx!(1.7) * Fx::int(count - 1 - 2 * number) + fx!(0.7);
        let item = items.get(number as usize).copied();
        let row = show(world, menu, Vec2::new(Fx::ZERO, y), card, item);
        if number == 0 {
            world.menu[menu].chosen = Some(row);
        }
    }
    world.offer[menu].items = items;
}

/// Three different items, or four with some luck. Those that the hero has already come a
/// little more often.
fn choose(world: &mut World) -> Vec<Item> {
    let Some(hero) = hero::find(world) else { return Vec::new() };
    let luck = world.hero[hero].luck - Fx::ONE;
    let has_more = world.random.between(Fx::ZERO, Fx::ONE) < luck;
    let all = WEAPONS.iter().chain(&CHARMS).copied();
    let able: Vec<Item> = all.filter(|item| arsenal::can_take(world, *item)).collect();
    let mut pool: Vec<(Item, u32)> = able
        .into_iter()
        .map(|item| (item, if arsenal::level(world, item) > 0 { 5 } else { 3 }))
        .collect();
    let mut chosen = Vec::new();
    while chosen.len() < 3 + usize::from(has_more) && !pool.is_empty() {
        let total: u32 = pool.iter().map(|(_, weight)| weight).sum();
        let mut wanted = world.random.below(total);
        let is_it = |(_, weight): &(Item, u32)| {
            let is_it = wanted < *weight;
            wanted = wanted.saturating_sub(*weight);
            is_it
        };
        let index = pool.iter().position(is_it).unwrap_or(0);
        chosen.push(pool.remove(index).0);
    }
    chosen
}

fn show(world: &mut World, menu: EntityId, at: Vec2, card: i32, item: Option<Item>) -> EntityId {
    let row = menu::Row::new(Does::TakeCard, card);
    let Some(item) = item else {
        let (picture, name, about) = match card {
            TAKES_GOLD => (("coin.png", 0), "Gold", format!("{GOLD} gold for the shop.")),
            TAKES_FOOD => (("food.png", 0), "Supper", format!("Heals {HEALTH} health.")),
            TAKES_STRENGTH => {
                let about = format!("Damage +{STRENGTH} percent, as often as you like.");
                (("gifts.png", 0), "Old Strength", about)
            }
            _ => {
                let about = format!("Health +{VIGOR}, as often as you like.");
                (("gifts.png", 1), "Old Vigor", about)
            }
        };
        let row = self::card(world, menu, at, row, Card { picture, name });
        line(world, row, 0, ui::TEXT, &about);
        return row;
    };
    let picture = ("items.png", item.frame());
    let row = self::card(world, menu, at, row, Card { picture, name: item.name() });
    let level = arsenal::level(world, item) + 1;
    let (words, color) = match level {
        1 => ("New".to_owned(), ui::GOLD),
        _ if level == item.most() => ("Full".to_owned(), ui::GOLD),
        _ => (format!("Level {level}"), ui::GOOD),
    };
    let tag = Pen { size: fx!(0.46875), color, side: 1, order: FRAME + 2 };
    ui::text(world, row, vec2!(12, 0.85), tag, &words);
    line(world, row, 0, ui::TEXT, &item.gain(level));
    if let Some(hint) = hint(world, item) {
        line(world, row, 1, ui::FAINT, &hint);
    }
    row
}

/// What a card shows at its left and its top.
pub struct Card {
    /// A picture, and its frame.
    pub picture: (&'static str, i32),
    pub name: &'static str,
}

/// Adds a wide card to a menu, without its lines.
pub fn card(
    world: &mut World,
    menu: EntityId,
    at: Vec2,
    row: menu::Row,
    Card { picture, name }: Card,
) -> EntityId {
    let id = ui::panel(world, menu, (at, vec2!(25, 3.1)), ui::PANEL, FRAME);
    world.row.set(id, row);
    ui::icon(world, id, (vec2!(-10.9, 0), vec2!(2.5, 2.5)), picture, FRAME + 2);
    let pen = Pen { size: fx!(0.625), color: ui::TEXT, side: -1, order: FRAME + 2 };
    ui::text(world, id, vec2!(-9, 0.85), pen, name);
    id
}

/// Writes a line below the name of a card. `number` is 0 or 1.
pub fn line(world: &mut World, card: EntityId, number: i32, color: Color, words: &str) {
    let pen = Pen { size: fx!(0.46875), color, side: -1, order: FRAME + 2 };
    let y = fx!(-0.15) - fx!(0.8) * Fx::int(number);
    ui::text(world, card, Vec2::new(fx!(-9), y), pen, words);
}

/// How the item helps with an evolution.
fn hint(world: &World, item: Item) -> Option<String> {
    if let (Some(pair), Some(evolved)) = (item.pair(), item.evolution()) {
        return Some(format!("With {}: {}", pair.name(), evolved.name()));
    }
    let weapon = WEAPONS.into_iter().find(|weapon| weapon.pair() == Some(item))?;
    let has_it = arsenal::level(world, weapon) > 0;
    let with = format!("{} {}", if has_it { "Evolves your" } else { "Evolves the" }, weapon.name());
    Some(with)
}

/// The player took a card.
pub fn take(world: &mut World, card: i32) {
    match card {
        TAKES_GOLD => {
            hero::earn(world, GOLD);
        }
        TAKES_FOOD => {
            hero::eat(world, HEALTH);
        }
        TAKES_STRENGTH | TAKES_VIGOR => {
            if let Some(id) = hero::find(world) {
                let hero = &mut world.hero[id];
                if card == TAKES_STRENGTH {
                    hero.strength += 1
                } else {
                    hero.vigor += 1
                }
                hero::heal(world, Fx::int(if card == TAKES_VIGOR { VIGOR } else { 0 }));
            }
        }
        _ => {
            let item = WEAPONS.iter().chain(&CHARMS).find(|item| item.frame() == card);
            if let Some(item) = item {
                arsenal::give(world, *item);
            }
        }
    }
}

/// Other cards, if there are rerolls left. Returns whether there were.
pub fn reroll(world: &mut World, menu: EntityId) -> bool {
    let Some(hero) = hero::find(world) else { return false };
    if world.hero[hero].rerolls <= 0 {
        return false;
    }
    world.hero[hero].rerolls -= 1;
    deal(world, menu);
    true
}
