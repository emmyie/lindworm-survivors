//! Rage: whoever defeats many quickly gets faster and stronger for a few seconds.

use lindworm::prelude::*;

use crate::items::Item;
use crate::{World, arsenal, effects, hero, layers, relics, settings, stage};

/// What rage does. 1 is normal for all of them.
pub const MIGHT: Fx = fx!(1.35);
pub const COOLDOWN: Fx = fx!(0.8);
pub const WALK: Fx = fx!(1.2);
pub const MAGNET: Fx = fx!(4);

/// Seconds that it lasts.
const LASTS: Fx = fx!(8);
/// Seconds without anyone defeated until the bar gets emptier, and how much per second.
const CALM: Fx = fx!(2.5);
const FADES: Fx = fx!(0.04);
/// How much more a champion counts than others.
const CHAMPION: i32 = 10;

/// How many have to fall for a full bar. Later there are far more of them.
fn needed(seconds: i32) -> i32 {
    60 + seconds * 3 / 2
}

/// Someone was defeated.
pub fn feed(world: &mut World, is_champion: bool) {
    let Some(id) = hero::find(world) else { return };
    if world.hero[id].raging.is_running() || stage::is_won(world) {
        return;
    }
    let drum = arsenal::level(world, Item::WarDrum);
    let count = if is_champion { CHAMPION } else { 1 };
    let part = Fx::ratio(count * (100 + 15 * drum), 100 * needed(stage::seconds(world)));
    let hero = &mut world.hero[id];
    hero.calm.start(CALM);
    hero.rage = (hero.rage + part).min(Fx::ONE);
    if hero.rage >= Fx::ONE {
        begin(world, id, drum);
    }
}

fn begin(world: &mut World, id: EntityId, drum: i32) {
    let lasts = LASTS + Fx::ratio(drum, 2);
    let hero = &mut world.hero[id];
    let times = if relics::has(hero, relics::BEAR_SKIN) { fx!(2) } else { Fx::ONE };
    hero.rage = Fx::ZERO;
    hero.rages += 1;
    hero.rage_lasts = lasts * times;
    hero.raging.start(hero.rage_lasts);
    let position = world.place[id].position;
    let flames = world.add_scene("shots/rage", position);
    world.hero[id].flames = Some(flames);
    effects::ring(world, position, fx!(5), Color::hex(0xFF9A50));
    world.shake_camera(fx!(0.25) * settings::shake(world));
    world.sounds.play("rage.wav");
    stage::announce(world, "Rage!");
}

/// How full the bar is, from 0 to 1. In a rage, it shows how much of that is left.
pub fn part(hero: &hero::Hero) -> Fx {
    if hero.raging.is_running() && hero.rage_lasts > Fx::ZERO {
        hero.raging.left() / hero.rage_lasts
    } else {
        hero.rage
    }
}

pub fn update(world: &mut World) {
    let Some(id) = hero::find(world) else { return };
    let position = world.place[id].position;
    let hero = &mut world.hero[id];
    hero.calm.run();
    if !hero.calm.is_running() {
        hero.rage = (hero.rage - FADES * STEP).max(Fx::ZERO);
    }
    let is_over = hero.raging.run();
    let left = hero.raging.left();
    let Some(flames) = hero.flames else { return };
    if is_over {
        hero.flames = None;
        world.objects.remove(flames);
        return;
    }
    world.place[flames].position = position - vec2!(0, 0.5);
    // They fade when it is almost over.
    world.sprite[flames].color = Color::WHITE.with_opacity(left.min(fx!(0.8)));
    world.sprite[flames].order = layers::FLOOR + 60;
}
