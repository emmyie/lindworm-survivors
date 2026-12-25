//! The hero: walking, health, experience.

use lindworm::prelude::*;

use crate::items::Item;
use crate::stats::Stats;
use crate::{World, effects, game, gifts, layers, prop, relics, settings, stage, stats};

/// Everyone who can be played. Their scenes hold their numbers.
pub static HEROES: [Person; 6] = [
    Person {
        name: "Ylva",
        scene: "heroes/ylva",
        picture: "ylva.png",
        weapon: Item::Bow,
        about: "The hunter. Her arrows are a fifth faster.",
        price: 0,
    },
    Person {
        name: "Torvald",
        scene: "heroes/torvald",
        picture: "torvald.png",
        weapon: Item::Axe,
        about: "The smith. More health and armor, but slow on his feet.",
        price: 250,
    },
    Person {
        name: "Runa",
        scene: "heroes/runa",
        picture: "runa.png",
        weapon: Item::Runes,
        about: "The seeress. Her weapons are ready sooner, but she is frail.",
        price: 500,
    },
    Person {
        name: "Egil",
        scene: "heroes/egil",
        picture: "egil.png",
        weapon: Item::Horn,
        about: "The skald. Learns faster than anyone else.",
        price: 800,
    },
    Person {
        name: "Brand",
        scene: "heroes/brand",
        picture: "brand.png",
        weapon: Item::Flask,
        about: "The outcast. Hits a fifth harder, but does not stand much.",
        price: 1200,
    },
    Person {
        name: "Changeling",
        scene: "heroes/changeling",
        picture: "changeling.png",
        weapon: Item::Nettle,
        about: "Raised by trolls. Tough, and heals quickly.",
        price: 2000,
    },
];

pub struct Person {
    pub name: &'static str,
    pub scene: &'static str,
    pub picture: &'static str,
    /// The weapon at the start.
    pub weapon: Item,
    pub about: &'static str,
    /// Gold to unlock it.
    pub price: i32,
}

/// The one that the player steers. Everything here is before upgrades.
#[derive(Component)]
pub struct Hero {
    #[default(100)]
    pub max_health: i32,
    /// Units per second.
    #[default(5)]
    #[range(1..=12)]
    pub speed: Fx,
    /// Every hit hurts this much less.
    pub armor: i32,
    /// Health that comes back per second.
    #[range(0..=5)]
    pub regen: Fx,
    /// Multiplies all damage.
    #[default(1)]
    #[range(0.5..=2)]
    pub might: Fx,
    /// Multiplies the time between two uses of a weapon.
    #[default(1)]
    #[range(0.5..=2)]
    pub cooldown: Fx,
    /// Multiplies the size of everything.
    #[default(1)]
    #[range(0.5..=2)]
    pub area: Fx,
    /// Multiplies how fast things fly.
    #[default(1)]
    #[range(0.5..=2)]
    pub flight: Fx,
    /// Multiplies experience.
    #[default(1)]
    #[range(0.5..=2)]
    pub growth: Fx,
    #[hidden]
    pub health: Fx,
    /// These three are taken from the stats in every tick, because every hit asks for them.
    #[hidden]
    pub luck: Fx,
    /// How likely a hit is a lucky one, and how much more it hurts.
    #[hidden]
    pub lucky_part: Fx,
    #[hidden]
    pub lucky_times: Fx,
    #[hidden]
    pub looks_left: bool,
    #[hidden]
    pub level: i32,
    #[hidden]
    pub xp: Fx,
    /// Gold that was found in this run.
    #[hidden]
    pub gold: Fx,
    #[hidden]
    pub kills: i32,
    #[hidden]
    pub rerolls: i32,
    #[hidden]
    pub lives: i32,
    /// Runs until something can hurt the hero again.
    #[hidden]
    pub safe: Timer,
    /// Runs while the hero shows that it was hurt.
    #[hidden]
    pub flash: Timer,
    /// The levels of what was bought in the shop.
    #[hidden]
    pub gifts: Vec<i32>,
    /// The numbers of the relics that were chosen, and how many choices are still to come.
    #[hidden]
    pub relics: Vec<i32>,
    #[hidden]
    pub relics_due: i32,
    /// How often the player took more damage and more health, when few items were left.
    #[hidden]
    pub strength: i32,
    #[hidden]
    pub vigor: i32,
    /// How full the bar of rage is, from 0 to 1.
    #[hidden]
    pub rage: Fx,
    /// Runs as long as a rage does.
    #[hidden]
    pub raging: Timer,
    #[hidden]
    pub rage_lasts: Fx,
    /// Runs until the bar gets emptier.
    #[hidden]
    pub calm: Timer,
    /// How often there was a rage.
    #[hidden]
    pub rages: i32,
    #[hidden]
    pub flames: Option<EntityId>,
    /// Ticks since something hurt the hero.
    #[hidden]
    pub unhurt: i32,
}

/// How large the hero is for mobs.
pub const RADIUS: Fx = fx!(0.4);
/// From the middle of the picture down to the feet.
const FEET: Fx = fx!(0.8);

pub fn find(world: &World) -> Option<EntityId> {
    world.hero.iter().next().map(|(id, _)| id)
}

pub fn position(world: &World) -> Option<Vec2> {
    find(world).map(|id| world.place[id].position)
}

/// Everything that a run needs, once the hero is there.
pub fn begin(world: &mut World, id: EntityId) {
    let gifts = gifts::levels(world);
    let hero = &mut world.hero[id];
    hero.level = 1;
    hero.rerolls = 1 + 2 * gifts[gifts::REROLL];
    hero.lives = gifts[gifts::REVIVE];
    hero.gifts = gifts;
    let health = Fx::int(most_health(world));
    world.hero[id].health = health;
}

pub fn most_health(world: &World) -> i32 {
    find(world).map_or(0, |id| stats::of(world, id).health)
}

/// Something to eat. Returns whether it helped.
pub fn eat(world: &mut World, health: i32) -> bool {
    let has = |relic: usize| world.hero.iter().any(|(_, hero)| relics::has(hero, relic));
    if has(relics::HELS_KISS) {
        return false;
    }
    let part = if has(relics::FROST_HEART) { 2 } else { 1 };
    heal(world, Fx::ratio(health, part));
    true
}

/// Adds gold, and more of it with greed, a relic or a harder tier. Returns how much it was.
pub fn earn(world: &mut World, gold: i32) -> i32 {
    let Some(id) = find(world) else { return 0 };
    let gold = Fx::int(gold) * stats::of(world, id).greed;
    let hero = &mut world.hero[id];
    hero.gold = (hero.gold + gold).min(fx!(30000));
    gold.floor()
}

pub fn heal(world: &mut World, health: Fx) {
    let most = Fx::int(most_health(world));
    for (_, hero) in world.hero.iter_mut() {
        hero.health = (hero.health + health).min(most);
    }
}

pub fn walk(world: &mut World) {
    let Some(id) = find(world) else { return };
    let way = world.keys.direction_of("move");
    let stats = stats::of(world, id);
    let mut position = world.place[id].position + way * stats.walk * STEP;
    position = prop::push_out(&prop::solids(world), position, RADIUS);
    position = stage::keep_inside(world, position, RADIUS);
    world.place[id].position = position;
    let hero = &mut world.hero[id];
    (hero.luck, hero.lucky_part, hero.lucky_times) =
        (stats.luck, stats.lucky_part, stats.lucky_times);
    hero.unhurt += 1;
    if way.x != Fx::ZERO {
        hero.looks_left = way.x < Fx::ZERO;
    }
    hero.safe.run();
    hero.flash.run();
    recover(world, id, &stats);
    let hero = &world.hero[id];
    let hurt = Color::hex(0xFF7060);
    let order = layers::standing(position.y - FEET, stage::view(world).y);
    let sprite = &mut world.sprite[id];
    sprite.flip = hero.looks_left;
    sprite.color = if hero.flash.is_running() { hurt } else { Color::WHITE };
    sprite.order = order;
    world.animation[id].play(if way == Vec2::ZERO { "stand" } else { "walk" });
}

fn recover(world: &mut World, id: EntityId, stats: &Stats) {
    let hero = &mut world.hero[id];
    let most = Fx::int(stats.health);
    hero.health = (hero.health + stats.regen * STEP).min(most);
}

/// Something hit the hero. Armor always lets at least 1 through.
pub fn hurt(world: &mut World, damage: i32) {
    let Some(id) = find(world) else { return };
    if world.hero[id].safe.is_running() || stage::is_won(world) {
        return;
    }
    let armor = stats::of(world, id).armor;
    let hero = &mut world.hero[id];
    hero.safe.start(fx!(0.16));
    hero.flash.start(fx!(0.12));
    hero.unhurt = 0;
    hero.health -= Fx::int((damage - armor).max(1));
    let is_over = hero.health <= Fx::ZERO;
    world.sounds.play(Sound { volume: fx!(0.7), vary: fx!(0.08), ..Sound::of("hurt.wav") });
    world.shake_camera(fx!(0.18) * settings::shake(world));
    if is_over {
        fall(world, id);
    }
}

fn fall(world: &mut World, id: EntityId) {
    let position = world.place[id].position;
    let health = Fx::int(most_health(world)) / fx!(2);
    let hero = &mut world.hero[id];
    if hero.lives > 0 {
        hero.lives -= 1;
        hero.health = health;
        hero.safe.start(fx!(3));
        stage::sweep(world, position, fx!(9));
        world.sounds.play("evolve.wav");
        stage::announce(world, "You stand up again");
        return;
    }
    hero.health = Fx::ZERO;
    world.log.write("The hero falls");
    effects::puff(world, position, Color::hex(0xC8D2E6), fx!(2));
    world.shake_camera(fx!(0.6) * settings::shake(world));
    stage::lose(world);
    game::keep(world);
    if let Some(flames) = world.hero[id].flames {
        world.objects.remove(flames);
    }
    world.objects.remove(id);
}

/// Experience for the next level.
pub fn needed(level: i32) -> i32 {
    match level {
        ..=1 => 5,
        2..=14 => 5 + (level - 1) * 7,
        15..=29 => 96 + (level - 14) * 13,
        _ => 291 + (level - 29) * 22,
    }
}

pub fn learn(world: &mut World, xp: i32) {
    let Some(id) = find(world) else { return };
    let growth = stats::of(world, id).growth;
    // The next level takes some of it away again, long before this is too much.
    world.hero[id].xp += (Fx::int(xp.min(5000)) * growth).min(fx!(9000));
}
