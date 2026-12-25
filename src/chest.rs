//! What a chest holds. The prizes show up one after the other.

use lindworm::prelude::*;

use crate::items::{CHARMS, Item, WEAPONS};
use crate::ui::{self, Pen};
use crate::{World, arsenal, hero, layers};

/// The top of the scene `menus/chest`.
#[derive(Component)]
pub struct Prizes {
    /// They were given to the hero already.
    #[hidden]
    pub items: Vec<Item>,
    #[hidden]
    pub shown: i32,
    #[hidden]
    pub next: Timer,
}

/// Gold that is in every chest.
const GOLD: i32 = 40;
const FRAME: i32 = layers::MENU + 10;

pub fn open(world: &mut World) {
    let Some(hero) = hero::find(world) else { return };
    let luck = world.hero[hero].luck;
    let lot = Fx::int(world.random.below(100) as i32);
    let count = match lot {
        _ if lot < fx!(5) * luck => 5,
        _ if lot < fx!(25) * luck => 3,
        _ => 1,
    };
    let mut items = Vec::new();
    if let Some(weapon) = arsenal::ready_to_evolve(world) {
        items.extend(arsenal::evolve(world, weapon));
    }
    while items.len() < count {
        let has = |item: &Item| arsenal::level(world, *item) > 0 && arsenal::can_take(world, *item);
        let able: Vec<Item> = WEAPONS.iter().chain(&CHARMS).copied().filter(has).collect();
        if able.is_empty() {
            break;
        }
        let item = able[world.random.below(able.len() as u32) as usize];
        arsenal::give(world, item);
        items.push(item);
    }
    // One that has nothing to teach has more gold.
    let gold = hero::earn(world, GOLD * if items.is_empty() { 3 } else { 1 });
    world.hero[hero].relics_due += 1;
    let has_evolved = items.first().is_some_and(|item| item.is_evolved());
    world.sounds.play(if has_evolved { "evolve.wav" } else { "chest.wav" });
    let menu = ui::open(world, "menus/chest");
    let next = Timer::of(fx!(0.45));
    world.prizes.set(menu, Prizes { items, next, ..Prizes::default() });
    let pen = Pen { size: fx!(0.46875), color: ui::GOLD, side: 0, order: FRAME + 2 };
    ui::text(world, menu, vec2!(0, -4.5), pen, &format!("and {gold} gold"));
    world.pause();
}

/// Runs while the game is paused.
pub fn update(world: &mut World) {
    for id in world.prizes.ids() {
        let prizes = &mut world.prizes[id];
        if !prizes.next.run() {
            continue;
        }
        let number = prizes.shown;
        let Some(item) = prizes.items.get(number as usize).copied() else { continue };
        prizes.shown += 1;
        prizes.next.start(fx!(0.4));
        let y = fx!(3.6) - fx!(1.6) * Fx::int(number);
        let place = Vec2::new(fx!(-6.6), y);
        let icon = ("items.png", item.frame());
        ui::icon(world, id, (place, vec2!(1.25, 1.25)), icon, FRAME + 2);
        let color = if item.is_evolved() { ui::GOLD } else { ui::TEXT };
        let pen = Pen { size: fx!(0.625), color, side: -1, order: FRAME + 2 };
        ui::text(world, id, Vec2::new(fx!(-5.4), y), pen, item.name());
        let words = match arsenal::level(world, item) {
            _ if item.is_evolved() => "Evolution!".to_owned(),
            level if level >= item.most() => "Full".to_owned(),
            level => format!("Level {level}"),
        };
        let pen = Pen { size: fx!(0.46875), color: ui::GOOD, side: 1, ..pen };
        ui::text(world, id, Vec2::new(fx!(7.4), y), pen, &words);
        world.sounds.play(Sound { volume: fx!(0.5), ..Sound::of("gem.wav") });
    }
}

/// Whether every prize was shown.
pub fn is_done(world: &World, menu: EntityId) -> bool {
    world.prizes.get(menu).is_none_or(|prizes| prizes.shown as usize >= prizes.items.len())
}
