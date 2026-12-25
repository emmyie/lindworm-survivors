//! What the player sees of a run: experience, time, weapons, health and the boss.

use lindworm::prelude::*;

use crate::ui::{self, Pen};
use crate::{World, arsenal, hero, layers, rage, stage};

/// The top of the scene `hud`, with the objects that rules change.
#[derive(Component)]
pub struct Hud {
    /// The bar of experience, and what is full of it.
    pub xp_bar: Option<EntityId>,
    pub xp_fill: Option<EntityId>,
    pub level: Option<EntityId>,
    pub time: Option<EntityId>,
    pub gold: Option<EntityId>,
    pub kills: Option<EntityId>,
    /// A line in the middle that is only there for a moment.
    pub news: Option<EntityId>,
    /// Around the bar of a boss. It is moved out of the view without one.
    pub boss: Option<EntityId>,
    pub boss_name: Option<EntityId>,
    pub boss_bar: Option<EntityId>,
    pub boss_fill: Option<EntityId>,
    #[hidden]
    pub news_left: Timer,
    /// The pictures of weapons and charms, and their levels, in turns.
    #[hidden]
    pub items: Vec<EntityId>,
    /// What the pictures show now, to notice when it changes.
    #[hidden]
    pub shown: Vec<i32>,
    #[hidden]
    pub health_back: Option<EntityId>,
    #[hidden]
    pub health_fill: Option<EntityId>,
    /// The thin bar of rage below that of health.
    #[hidden]
    pub rage_back: Option<EntityId>,
    #[hidden]
    pub rage_fill: Option<EntityId>,
}

const HEALTH: Vec2 = vec2!(1.7, 0.2);
const RAGE: Vec2 = vec2!(1.7, 0.12);

pub fn begin(world: &mut World, hero: EntityId) {
    let id = ui::open(world, "hud");
    // The bar below the hero goes where the hero goes.
    let place = vec2!(0, -1.15);
    let order = layers::NUMBER - 10;
    let back = ui::panel(world, hero, (place, HEALTH + vec2!(0.12, 0.12)), Color::BLACK, order);
    let fill = ui::panel(world, hero, (place, HEALTH), ui::BAD, order + 1);
    let below = vec2!(0, -1.4);
    let rage_back = ui::panel(world, hero, (below, RAGE + vec2!(0.12, 0.12)), Color::BLACK, order);
    let rage_fill = ui::panel(world, hero, (below, RAGE), ANGRY, order + 1);
    for bar in [back, fill, rage_back, rage_fill] {
        world.shape[bar].border = Fx::ZERO;
    }
    let hud = &mut world.hud[id];
    (hud.health_back, hud.health_fill) = (Some(back), Some(fill));
    (hud.rage_back, hud.rage_fill) = (Some(rage_back), Some(rage_fill));
}

const ANGRY: Color = Color::hex(0xD8703A);

/// Shows a line for a few seconds.
pub fn announce(world: &mut World, words: &str) {
    for (_, hud) in world.hud.iter_mut() {
        hud.news_left.start(fx!(3));
        if let Some(text) = hud.news.and_then(|news| world.text.get_mut(news)) {
            text.text = words.to_owned();
        }
    }
}

fn write(world: &mut World, id: Option<EntityId>, words: String) {
    if let Some(text) = id.and_then(|id| world.text.get_mut(id)) {
        text.text = words;
    }
}

/// Fills a bar from its left end. `part` is from 0 to 1.
fn fill(world: &mut World, bar: Option<EntityId>, fill: Option<EntityId>, part: Fx) {
    let (Some(bar), Some(fill)) = (bar, fill) else { return };
    let Some(width) = world.shape.get(bar).map(|shape| shape.size.x) else { return };
    let part = part.clamp(Fx::ZERO, Fx::ONE);
    if let (Some(shape), Some(place)) = (world.shape.get_mut(fill), world.place.get_mut(fill)) {
        shape.size.x = width * part;
        place.position.x = width * (part - Fx::ONE) / fx!(2);
    }
}

pub fn update(world: &mut World) {
    let Some(id) = world.hud.iter().next().map(|(id, _)| id) else { return };
    world.hud[id].news_left.run();
    let hud = world.hud[id].clone();
    if !hud.news_left.is_running() {
        write(world, hud.news, String::new());
    }
    write(world, hud.time, ui::time(stage::seconds(world)));
    show_boss(world, &hud);
    let Some(hero) = hero::find(world) else { return };
    let it = world.hero[hero].clone();
    let needed = Fx::int(hero::needed(it.level));
    fill(world, hud.xp_bar, hud.xp_fill, it.xp / needed);
    write(world, hud.level, format!("Level {}", it.level));
    write(world, hud.gold, it.gold.floor().to_string());
    write(world, hud.kills, it.kills.to_string());
    let part = it.health / Fx::int(hero::most_health(world).max(1));
    if let Some(shape) = hud.health_fill.and_then(|fill| world.shape.get_mut(fill)) {
        let part = part.clamp(Fx::ZERO, Fx::ONE);
        shape.size.x = HEALTH.x * part;
        shape.color = ui::BAD.mix(ui::GOOD, part);
    }
    if let Some(place) = hud.health_fill.and_then(|fill| world.place.get_mut(fill)) {
        place.position.x = HEALTH.x * (part.min(Fx::ONE) - Fx::ONE) / fx!(2);
    }
    fill(world, hud.rage_back, hud.rage_fill, rage::part(&it) * RAGE.x / (RAGE.x + fx!(0.12)));
    if let Some(shape) = hud.rage_fill.and_then(|fill| world.shape.get_mut(fill)) {
        shape.color = if it.raging.is_running() { ui::GOLD } else { ANGRY };
    }
    show_items(world, id);
}

fn show_boss(world: &mut World, hud: &Hud) {
    let boss = world.boss.iter().next().map(|(id, _)| id);
    if let Some(place) = hud.boss.and_then(|boss| world.place.get_mut(boss)) {
        place.position.y = if boss.is_some() { fx!(-10) } else { fx!(-30) };
    }
    let Some(boss) = boss else { return };
    let mob = &world.mob[boss];
    // Whole numbers reach further than an `Fx`.
    let part =
        Fx::ratio((i64::from(mob.left.max(0)) * 1000 / i64::from(mob.health.max(1))) as i32, 1000);
    let name = world.objects.name(boss).to_owned();
    write(world, hud.boss_name, name);
    fill(world, hud.boss_bar, hud.boss_fill, part);
}

/// Draws the rows of weapons, charms and relics again when something changed.
fn show_items(world: &mut World, id: EntityId) {
    let weapons = arsenal::weapons(world).into_iter().map(|id| &world.weapon[id]);
    let weapons = weapons.map(|weapon| (weapon.item, weapon.level, 0, weapon.slot));
    let charms = arsenal::charms(world).into_iter().map(|id| &world.charm[id]);
    let charms = charms.map(|charm| (charm.item, charm.level, 1, charm.slot));
    let items: Vec<_> = weapons.chain(charms).collect();
    let relics = world.hero.iter().next().map(|(_, hero)| hero.relics.clone());
    let relics = relics.unwrap_or_default();
    let shown = items.iter().flat_map(|(item, level, ..)| [item.frame(), *level]);
    let shown: Vec<i32> = shown.chain(relics.iter().copied()).collect();
    if world.hud[id].shown == shown {
        return;
    }
    for old in std::mem::take(&mut world.hud[id].items) {
        world.objects.remove(old);
    }
    let mut new = Vec::new();
    for (item, level, row, slot) in items {
        let x = fx!(-19.1) + fx!(1.35) * Fx::int(slot);
        let place = Vec2::new(x, fx!(9.75) - fx!(1.55) * Fx::int(row));
        let size = vec2!(1.25, 1.25);
        new.push(ui::icon(world, id, (place, size), ("items.png", item.frame()), layers::HUD + 5));
        let is_full = level >= item.most();
        let color = if item.is_evolved() || is_full { ui::GOLD } else { ui::TEXT };
        let words = if item.is_evolved() { "+".to_owned() } else { level.to_string() };
        let pen = Pen { size: fx!(0.3125), color, side: 1, order: layers::HUD + 6 };
        new.push(ui::text(world, id, place + vec2!(0.62, -0.45), pen, &words));
    }
    for (relic, slot) in relics.into_iter().zip(0..) {
        let place = Vec2::new(fx!(-19.2) + fx!(1.1) * Fx::int(slot), fx!(6.8));
        let size = vec2!(1.25, 1.25);
        new.push(ui::icon(world, id, (place, size), ("relics.png", relic), layers::HUD + 5));
    }
    let hud = &mut world.hud[id];
    (hud.items, hud.shown) = (new, shown);
}
