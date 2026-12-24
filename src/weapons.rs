//! When each weapon is used, and what it does then. What it sends out goes on by the
//! rules in `shot.rs`.

use lindworm::prelude::*;

use crate::arsenal;
use crate::grid::{Grid, Near};
use crate::items::{Item, Numbers};
use crate::mob::{self, Strike};
use crate::shot::{Aura, Bird, Blast, Flight, Patch, Stone};
use crate::stats::Stats;
use crate::{World, effects, hero, layers, stage, stats};

/// The numbers of a weapon right now, or nothing if it is gone.
pub fn numbers(world: &World, weapon: EntityId) -> Option<Numbers> {
    let hero = hero::find(world)?;
    let weapon = world.weapon.get(weapon)?;
    Some(stats::of(world, hero).apply(weapon.item, weapon.level))
}

pub fn is(world: &World, weapon: Option<EntityId>, item: Item) -> bool {
    weapon.and_then(|id| world.weapon.get(id)).is_some_and(|weapon| weapon.item == item)
}

/// What every weapon needs to know in a tick.
struct Fight {
    hero: Vec2,
    looks_left: bool,
    grid: Grid,
    /// The closest first.
    seen: Vec<Near>,
}

pub fn fight(world: &mut World) {
    let Some(id) = hero::find(world) else { return };
    if stage::is_won(world) {
        return;
    }
    let stats: Stats = stats::of(world, id);
    let position = world.place[id].position;
    let grid = Grid::new(world, position);
    let seen = grid.in_view(position);
    let fight = Fight { hero: position, looks_left: world.hero[id].looks_left, grid, seen };
    for weapon in arsenal::weapons(world) {
        let item = world.weapon[weapon].item;
        let numbers = stats.apply(item, world.weapon[weapon].level);
        let it = &mut world.weapon[weapon];
        it.loading.run();
        it.next.run();
        match item {
            Item::Bow | Item::UllrsBow => shoot(world, &fight, weapon, &numbers),
            Item::Axe => throw(world, &fight, weapon, &numbers),
            Item::Oath => whirl(world, &fight, weapon, &numbers),
            Item::Sword => sweep(world, &fight, weapon, &numbers),
            Item::Tyrfing => cut(world, &fight, weapon, &numbers),
            Item::Runes | Item::ElderCircle => lay_stones(world, weapon, &numbers),
            Item::Thunder | Item::Mjolnir => strike(world, &fight, weapon, &numbers),
            Item::Flask => lob(world, &fight, weapon, &numbers),
            Item::MuspelFire => surround(world, &fight, weapon, &numbers),
            Item::Rime => freeze(world, &fight, weapon, &numbers),
            Item::Horn | Item::Gjallarhorn | Item::Fimbulwinter => {
                blow(world, &fight, weapon, &numbers);
            }
            Item::Raven | Item::HuginAndMunin => call_birds(world, &fight, weapon, &numbers),
            Item::Nettle | Item::WreathOfHel => sting(world, &fight, weapon, &numbers),
            _ => {}
        }
    }
}

/// Whether it is ready. If so, it starts to load again.
fn use_it(world: &mut World, weapon: EntityId, cooldown: Fx) -> bool {
    let weapon = &mut world.weapon[weapon];
    let is_ready = !weapon.loading.is_running();
    if is_ready {
        weapon.loading.start(cooldown);
    }
    is_ready
}

/// Whether the next of several arrows, waves and so on goes out now, and its number.
fn next_one(world: &mut World, weapon: EntityId, gap: Fx) -> Option<i32> {
    let weapon = &mut world.weapon[weapon];
    if weapon.to_come <= 0 || weapon.next.is_running() {
        return None;
    }
    weapon.to_come -= 1;
    weapon.next.start(gap);
    weapon.turn = (weapon.turn + 1) % 10_000;
    Some(weapon.turn)
}

fn sound(world: &mut World, file: &str, volume: Fx) {
    world.sounds.play(Sound { volume, vary: fx!(0.08), ..Sound::of(file) });
}

fn send(
    world: &mut World,
    scene: &str,
    weapon: EntityId,
    numbers: &Numbers,
    (position, velocity): (Vec2, Vec2),
) -> EntityId {
    let id = world.add_scene(scene, position);
    world.place[id].angle = velocity.angle();
    let shot = &mut world.shot[id];
    shot.weapon = Some(weapon);
    shot.damage = numbers.damage;
    shot.push = numbers.push;
    shot.pierce = numbers.pierce;
    shot.velocity = velocity;
    shot.life = Timer::of(numbers.lasts);
    shot.area = numbers.area;
    shot.lasts = numbers.lasts;
    id
}

fn shoot(world: &mut World, fight: &Fight, weapon: EntityId, numbers: &Numbers) {
    let is_evolved = is(world, Some(weapon), Item::UllrsBow);
    if !fight.seen.is_empty() && use_it(world, weapon, numbers.cooldown) {
        world.weapon[weapon].to_come = numbers.count;
    }
    let gap = if is_evolved { fx!(0.01) } else { fx!(0.07) };
    let Some(turn) = next_one(world, weapon, gap) else { return };
    // Several arrows go to different mobs if there are any.
    let most = if is_evolved { 6 } else { numbers.count.max(1) };
    let choice = turn as usize % fight.seen.len().clamp(1, most as usize);
    let Some(target) = fight.seen.get(choice) else { return };
    let way = (target.position - fight.hero).normalized_or(vec2!(1, 0));
    let scene = if is_evolved { "shots/light_arrow" } else { "shots/arrow" };
    let start = fight.hero + way * fx!(0.5);
    let id = send(world, scene, weapon, numbers, (start, way * numbers.speed));
    world.place[id].scale = Vec2::new(numbers.area, numbers.area);
    let volume = if is_evolved { fx!(0.16) } else { fx!(0.35) };
    sound(world, "arrow.wav", volume);
}

fn throw(world: &mut World, fight: &Fight, weapon: EntityId, numbers: &Numbers) {
    if !fight.seen.is_empty() && use_it(world, weapon, numbers.cooldown) {
        world.weapon[weapon].to_come = numbers.count;
    }
    let Some(turn) = next_one(world, weapon, fx!(0.13)) else { return };
    let choice = turn as usize % fight.seen.len().clamp(1, 8);
    let aim = fight.seen.get(choice).map(|near| near.position - fight.hero);
    let way = aim.unwrap_or(vec2!(1, 0)).normalized_or(vec2!(1, 0));
    let numbers = Numbers { lasts: fx!(4), ..*numbers };
    let id = send(world, "shots/axe", weapon, &numbers, (fight.hero, way * numbers.speed));
    world.place[id].scale = Vec2::new(numbers.area, numbers.area);
    sound(world, "axe.wav", fx!(0.4));
}

fn whirl(world: &mut World, fight: &Fight, weapon: EntityId, numbers: &Numbers) {
    if !use_it(world, weapon, numbers.cooldown) {
        return;
    }
    let first = world.random.below(360) as i32;
    for number in 0..numbers.count {
        let way = Angle::degrees(first + 360 * number / numbers.count).direction();
        let id = send(world, "shots/axe", weapon, numbers, (fight.hero, way * numbers.speed));
        world.shot[id].flight = Flight::Spiral;
        world.sprite[id].color = Color::hex(0xFF9A7A);
        world.place[id].scale = Vec2::new(numbers.area, numbers.area);
    }
    sound(world, "axe.wav", fx!(0.6));
}

fn sweep(world: &mut World, fight: &Fight, weapon: EntityId, numbers: &Numbers) {
    if use_it(world, weapon, numbers.cooldown) {
        world.weapon[weapon].to_come = numbers.count;
        world.weapon[weapon].turn = 0;
    }
    let Some(turn) = next_one(world, weapon, fx!(0.14)) else { return };
    // The first one is in front of the hero, and the next one behind.
    let is_left = fight.looks_left == (turn % 2 == 1);
    let side = if is_left { fx!(-1) } else { Fx::ONE };
    let area = numbers.area;
    let center = fight.hero + Vec2::new(side * fx!(2.3) * area, Fx::ZERO);
    let half = vec2!(2.4, 1.3) * area;
    let id = effects::play(world, "shots/sweep", center, area);
    world.sprite[id].flip = is_left;
    let hit = Strike {
        weapon: Some(weapon),
        damage: numbers.damage,
        push: Vec2::new(side * numbers.push, Fx::ZERO),
        ..Strike::default()
    };
    for near in fight.grid.touching(center, half.x) {
        if (near.position.y - center.y).abs() < half.y + near.radius {
            mob::hit(world, near.id, hit);
        }
    }
    sound(world, "sword.wav", fx!(0.4));
}

fn cut(world: &mut World, fight: &Fight, weapon: EntityId, numbers: &Numbers) {
    if fight.seen.is_empty() || !use_it(world, weapon, numbers.cooldown) {
        return;
    }
    let radius = fx!(2.7) * numbers.area;
    let id = effects::play(world, "shots/tyrfing", fight.hero, numbers.area);
    world.place[id].angle = Angle::degrees(world.random.below(360) as i32);
    let mut count = 0;
    for near in fight.grid.touching(fight.hero, radius) {
        let push = (near.position - fight.hero).normalized_or(vec2!(1, 0)) * numbers.push;
        let hit = Strike {
            weapon: Some(weapon),
            damage: numbers.damage,
            push,
            ..Strike::default()
        };
        mob::hit(world, near.id, hit);
        count += i32::from(near.is_enemy);
    }
    // It drinks blood, but not without end.
    hero::heal(world, Fx::ratio(count.min(10), 4));
    sound(world, "sword.wav", fx!(0.6));
}

fn lay_stones(world: &mut World, weapon: EntityId, numbers: &Numbers) {
    let is_mine = |stone: &Stone| stone.weapon == Some(weapon);
    let is_evolved = is(world, Some(weapon), Item::ElderCircle);
    let there = world.stone.iter().filter(|(_, stone)| is_mine(stone)).count() as i32;
    if is_evolved && there == numbers.count {
        return;
    }
    if is_evolved {
        // There are more now than before, so all of them find a new place.
        let old = world.stone.iter().filter(|(_, stone)| is_mine(stone)).map(|(id, _)| id);
        let old: Vec<EntityId> = old.collect();
        old.into_iter().for_each(|id| world.objects.remove(id));
    } else if !use_it(world, weapon, numbers.lasts + numbers.cooldown) {
        return;
    }
    let Some(position) = hero::position(world) else { return };
    let scene = if is_evolved { "shots/elder_stone" } else { "shots/stone" };
    for number in 0..numbers.count {
        let id = world.add_scene(scene, position);
        let life = Timer::of(numbers.lasts);
        let count = numbers.count;
        world.stone.set(
            id,
            Stone { weapon: Some(weapon), number, count, life, ..Stone::default() },
        );
    }
    sound(world, "cast.wav", fx!(0.3));
}

fn strike(world: &mut World, fight: &Fight, weapon: EntityId, numbers: &Numbers) {
    if !fight.seen.is_empty() && use_it(world, weapon, numbers.cooldown) {
        world.weapon[weapon].to_come = numbers.count;
    }
    if fight.seen.is_empty() || next_one(world, weapon, fx!(0.09)).is_none() {
        return;
    }
    let is_evolved = is(world, Some(weapon), Item::Mjolnir);
    let choice = world.random.below(fight.seen.len() as u32) as usize;
    let position = fight.seen[choice].position;
    let radius = fx!(1.1) * numbers.area;
    let scene = if is_evolved { "shots/mjolnir" } else { "shots/lightning" };
    let id = effects::play(world, scene, position, Fx::ONE);
    // The lower end of the picture is where it strikes.
    let height = world.sprite[id].size.y;
    world.place[id].position.y += height * fx!(0.45);
    effects::ring(world, position, radius, Color::hex(0xBFD8FF));
    for near in fight.grid.touching(position, radius) {
        let push = (near.position - position).normalized_or(vec2!(0, 1)) * numbers.push;
        let hit = Strike {
            weapon: Some(weapon),
            damage: numbers.damage,
            push,
            ..Strike::default()
        };
        mob::hit(world, near.id, hit);
    }
    sound(world, "thunder.wav", fx!(0.3));
}

fn lob(world: &mut World, fight: &Fight, weapon: EntityId, numbers: &Numbers) {
    if !fight.seen.is_empty() && use_it(world, weapon, numbers.cooldown) {
        world.weapon[weapon].to_come = numbers.count;
    }
    if fight.seen.is_empty() || next_one(world, weapon, fx!(0.15)).is_none() {
        return;
    }
    let choice = world.random.below(fight.seen.len().min(14) as u32) as usize;
    let way = fight.seen[choice].position - fight.hero;
    let time = fx!(0.45);
    let id = send(world, "shots/flask", weapon, numbers, (fight.hero, way / time));
    world.shot[id].life = Timer::of(time);
}

fn surround(world: &mut World, fight: &Fight, weapon: EntityId, numbers: &Numbers) {
    if !use_it(world, weapon, numbers.lasts + fx!(0.2)) {
        return;
    }
    for number in 0..numbers.count {
        let around = Angle::degrees(360 * number / numbers.count);
        let position = fight.hero + around.direction() * fx!(4);
        let id = world.add_scene("shots/fire", position);
        world.place[id].scale = Vec2::new(numbers.area, numbers.area);
        world.patch.set(
            id,
            Patch {
                weapon: Some(weapon),
                damage: numbers.damage,
                radius: numbers.area,
                life: Timer::of(numbers.lasts),
                around: Some(around),
                ..Patch::default()
            },
        );
    }
    sound(world, "flask.wav", fx!(0.5));
}

fn freeze(world: &mut World, fight: &Fight, weapon: EntityId, numbers: &Numbers) {
    let Some(target) = fight.seen.first() else { return };
    // It does not reach further.
    let reach = numbers.speed * numbers.lasts + fx!(1);
    if !target.position.is_within(reach, fight.hero)
        || !use_it(world, weapon, numbers.cooldown)
    {
        return;
    }
    let way = (target.position - fight.hero).normalized_or(vec2!(1, 0));
    for number in 0..numbers.count {
        let turn = 11 * (2 * number - numbers.count + 1) / 2;
        let velocity = way.turned_by(Angle::degrees(turn)) * numbers.speed;
        let id = send(world, "shots/shard", weapon, numbers, (fight.hero, velocity));
        world.place[id].scale = Vec2::new(numbers.area, numbers.area);
    }
    sound(world, "ice.wav", fx!(0.4));
}

fn blow(world: &mut World, fight: &Fight, weapon: EntityId, numbers: &Numbers) {
    if !fight.seen.is_empty() && use_it(world, weapon, numbers.cooldown) {
        world.weapon[weapon].to_come = numbers.count;
    }
    if next_one(world, weapon, fx!(0.3)).is_none() {
        return;
    }
    let is_ice = is(world, Some(weapon), Item::Fimbulwinter);
    let scene = if is_ice { "shots/frost_wave" } else { "shots/wave" };
    let id = world.add_scene(scene, fight.hero);
    world.blast.set(
        id,
        Blast {
            weapon: Some(weapon),
            damage: numbers.damage,
            push: numbers.push,
            freeze: if is_ice { fx!(1.1) } else { Fx::ZERO },
            radius: fx!(0.3),
            most: numbers.area,
            speed: numbers.speed,
            ..Blast::default()
        },
    );
    if is_ice {
        sound(world, "freeze.wav", fx!(0.35));
    } else {
        sound(world, "horn.wav", fx!(0.35));
    }
}

fn call_birds(world: &mut World, fight: &Fight, weapon: EntityId, numbers: &Numbers) {
    let is_mine = |(_, bird): &(EntityId, &Bird)| bird.weapon == Some(weapon);
    let there = world.bird.iter().filter(is_mine).count() as i32;
    let is_evolved = is(world, Some(weapon), Item::HuginAndMunin);
    for number in there..numbers.count {
        let id = world.add_scene("shots/raven", fight.hero);
        world.bird.set(id, Bird { weapon: Some(weapon), number, ..Bird::default() });
        if is_evolved {
            world.place[id].scale = vec2!(1.7, 1.7);
            world.sprite[id].color = Color::hex(0xB8C8FF);
        }
    }
}

fn sting(world: &mut World, fight: &Fight, weapon: EntityId, numbers: &Numbers) {
    let is_evolved = is(world, Some(weapon), Item::WreathOfHel);
    let mine = world.aura.iter().find(|(_, aura)| aura.weapon == Some(weapon)).map(|(id, _)| id);
    let aura = mine.unwrap_or_else(|| {
        let scene = if is_evolved { "shots/hel" } else { "shots/nettle" };
        let id = world.add_scene(scene, fight.hero);
        world.aura.set(id, Aura { weapon: Some(weapon) });
        id
    });
    let size = numbers.area * fx!(2);
    let place = &mut world.place[aura];
    place.position = fight.hero;
    place.angle += Angle::from_raw(60);
    world.sprite[aura].size = Vec2::new(size, size);
    world.sprite[aura].order = layers::FLOOR;
    if !use_it(world, weapon, numbers.cooldown) {
        return;
    }
    let mut fallen = 0;
    for near in fight.grid.touching(fight.hero, numbers.area) {
        let push = (near.position - fight.hero).normalized_or(vec2!(1, 0)) * numbers.push;
        let hit = Strike {
            weapon: Some(weapon),
            damage: numbers.damage,
            push,
            ..Strike::default()
        };
        fallen += i32::from(mob::hit(world, near.id, hit) && near.is_enemy);
    }
    if is_evolved {
        hero::heal(world, Fx::ratio(fallen, 2));
    }
}
