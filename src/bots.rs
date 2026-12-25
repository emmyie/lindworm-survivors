//! Bots that play whole runs, to see how hard the game is.

use lindworm::prelude::*;

use crate::menu::{self, Does};
use crate::pickup::Kind;
use crate::{World, arsenal, hero, level_up, relics, stage};

/// Walks away from mobs and toward gems, and takes what helps an evolution.
/// Stops when the results are there.
pub fn survivor(world: &World) -> Option<Pad> {
    if world.results.iter().next().is_some() {
        return None;
    }
    Some(steer(world))
}

pub fn steer(world: &World) -> Pad {
    if let Some(menu) = menu::top(world) {
        return choose(world, menu);
    }
    let Some(hero) = hero::position(world) else { return Pad::default() };
    world.act(&[], &[("move", way(world, hero))], hero)
}

/// Points the mouse at the best row, and clicks every few ticks.
fn choose(world: &World, menu: EntityId) -> Pad {
    let rows = menu::rows_of(world, menu);
    let Some(row) = rows.into_iter().max_by_key(|row| worth(world, *row)) else {
        return Pad::default();
    };
    let place = world.objects.place(&world.place, row).position;
    let buttons: &[Button] = if world.tick.is_multiple_of(20) { &[Button::MouseLeft] } else { &[] };
    world.press(buttons, place)
}

fn worth(world: &World, row: EntityId) -> i32 {
    let (does, number) = (world.row[row].does, world.row[row].number);
    match does {
        Does::TakeCard => {
            let item = crate::items::WEAPONS
                .iter()
                .chain(&crate::items::CHARMS)
                .find(|item| item.frame() == number);
            // With a full build, more damage is worth the most.
            let Some(item) = item.copied() else {
                return if number == level_up::TAKES_STRENGTH { 2 } else { 1 };
            };
            let level = arsenal::level(world, item);
            let weapons = world.weapon.iter().count() as i32;
            if item.is_weapon() {
                // A few good weapons are better than many weak ones.
                return if level > 0 { 60 + level * 5 } else { 70 - weapons * 14 };
            }
            let helps = crate::items::WEAPONS
                .iter()
                .any(|weapon| weapon.pair() == Some(item) && arsenal::level(world, *weapon) > 0);
            if helps && level == 0 { 75 } else { 40 - level }
        }
        // Those that help without a plan come first.
        Does::TakeRelic => {
            let best = [
                relics::RAVEN_BANNER,
                relics::GIANTS_BELT,
                relics::FENRIRS_CHAIN,
                relics::ODINS_EYE,
                relics::FROST_HEART,
                relics::GLASS_EYE,
                relics::SLEIPNIRS_SHOE,
            ];
            let place = best.iter().position(|relic| *relic as i32 == number);
            50 - place.unwrap_or(20) as i32
        }
        Does::PickTier => 10,
        Does::Play | Does::PickHero | Does::PickStage | Does::CloseChest => 10,
        _ => 0,
    }
}

fn way(world: &World, hero: Vec2) -> Vec2 {
    let mut wanted = Vec2::ZERO;
    let away = |position: Vec2, reach: Fx| {
        let way = hero - position;
        let distance = way.length();
        if distance >= reach {
            return Vec2::ZERO;
        }
        way.normalized_or(vec2!(1, 0)) * ((reach - distance) / reach)
    };
    for (id, mob) in world.mob.iter().filter(|(_, mob)| !mob.is_harmless()) {
        let reach = fx!(3.2) + mob.radius * fx!(1.5);
        let push = away(world.place[id].position, reach);
        wanted += push * fx!(2.2);
    }
    for (id, _) in world.bolt.iter() {
        wanted += away(world.place[id].position, fx!(2.4)) * fx!(2);
    }
    for (id, geyser) in world.geyser.iter() {
        wanted += away(world.place[id].position, geyser.radius + fx!(1.2)) * fx!(3);
    }
    // The closest thing that is worth something.
    let value = |kind: Kind| match kind {
        Kind::Chest => fx!(3),
        Kind::Food => fx!(1.6),
        _ => fx!(1),
    };
    let goals = world.pickup.iter().filter(|(_, pickup)| !pickup.is_pulled);
    let goals = goals.map(|(id, pickup)| (world.place[id].position - hero, value(pickup.kind)));
    let goal = goals.min_by_key(|(way, value)| (way.length() / *value, way.x));
    if let Some((way, _)) = goal {
        wanted += way.normalized_or(Vec2::ZERO) * fx!(0.9);
    } else {
        // Nothing to pick up: walk on, in a wide circle.
        let turn = Angle::degrees((world.tick / 12 % 360) as i32);
        wanted += turn.direction() * fx!(0.6);
    }
    if stage::seconds(world) < 2 {
        return Vec2::ZERO;
    }
    // Eight directions, as with keys.
    let part = |value: Fx| match value {
        value if value > fx!(0.35) => Fx::ONE,
        value if value < fx!(-0.35) => -Fx::ONE,
        _ => Fx::ZERO,
    };
    Vec2::new(part(wanted.x), part(wanted.y))
}
