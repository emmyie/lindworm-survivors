//! The lindworm: a head that hunts, and a long body that follows on the same way.

use lindworm::prelude::*;

use crate::{World, bolt, effects, hero, layers, settings};

/// The head. Rules add the body.
#[derive(Component)]
pub struct Worm {
    pub body: SceneFile,
    pub tail: SceneFile,
    /// How many parts follow the head.
    #[default(18)]
    #[range(1..=60)]
    pub length: i32,
    /// Units between two parts.
    #[default(1.3)]
    #[range(0.3..=4)]
    pub gap: Fx,
    /// From the head to the tail.
    #[hidden]
    pub parts: Vec<EntityId>,
    /// Where the head was, the latest place first. They are [`TRAIL`] apart.
    #[hidden]
    pub trail: Vec<Vec2>,
    /// Where the head looks.
    #[hidden]
    pub heading: Angle,
    #[hidden]
    pub act: i32,
    /// Runs until it does something else.
    #[hidden]
    pub acting: Timer,
    #[hidden]
    pub turn: i32,
    /// Runs until it spits again.
    #[hidden]
    pub spits: Timer,
}

/// Units between two places of the trail.
const TRAIL: Fx = fx!(0.25);

const CIRCLES: i32 = 0;
const CHARGES: i32 = 1;
const SPITS: i32 = 2;
const COILS: i32 = 3;

/// Adds the body to a new head.
pub fn grow(world: &mut World, head: EntityId) {
    let position = world.place[head].position;
    let (length, gap) = (world.worm[head].length, world.worm[head].gap);
    let mut parts = Vec::new();
    for number in 0..length {
        let worm = &world.worm[head];
        let scene = if number + 1 == length { worm.tail.clone() } else { worm.body.clone() };
        let place = position + Vec2::new(Fx::ZERO, gap * Fx::int(number + 1));
        let part = world.add_scene(scene, place);
        // The last ones get thinner and thinner.
        let thin = Fx::ratio((length - number).min(8), 8) * fx!(0.55) + fx!(0.45);
        world.place[part].scale = Vec2::new(thin, thin);
        let mob = &mut world.mob[part];
        mob.radius = mob.radius * thin;
        mob.left = 1;
        mob.part_of = Some(head);
        parts.push(part);
    }
    let count = ((gap * Fx::int(length + 2)) / TRAIL).floor();
    let worm = &mut world.worm[head];
    worm.parts = parts;
    worm.trail =
        (0..count).map(|number| position + Vec2::new(Fx::ZERO, TRAIL * Fx::int(number))).collect();
    worm.heading = Angle::degrees(-90);
    worm.acting.start(fx!(4));
}

pub fn update(world: &mut World) {
    let Some(goal) = hero::position(world) else { return };
    for id in world.worm.ids() {
        let is_angry = world.mob[id].left < world.mob[id].health / 2;
        if world.worm[id].acting.run() {
            decide(world, id, is_angry);
        }
        steer(world, id, goal, is_angry);
        follow(world, id);
        spit(world, id, goal, is_angry);
    }
}

fn decide(world: &mut World, id: EntityId, is_angry: bool) {
    let worm = &mut world.worm[id];
    if worm.act != CIRCLES {
        worm.act = CIRCLES;
        worm.acting.start(if is_angry { fx!(1.6) } else { fx!(2.8) });
        return;
    }
    worm.turn += 1;
    let (act, seconds) = match worm.turn % 4 {
        1 | 3 => (CHARGES, fx!(2)),
        2 => (SPITS, fx!(2.4)),
        _ if is_angry => (COILS, fx!(5)),
        _ => (SPITS, fx!(2.4)),
    };
    worm.act = act;
    worm.acting.start(seconds);
    if act == CHARGES {
        world.sounds.play(Sound { volume: fx!(0.7), pitch: fx!(1.2), ..Sound::of("roar.wav") });
        world.shake_camera(fx!(0.25) * settings::shake(world));
    }
}

/// Turns the head a little toward where it wants to go, and moves it on.
fn steer(world: &mut World, id: EntityId, goal: Vec2, is_angry: bool) {
    let position = world.place[id].position;
    let worm = &mut world.worm[id];
    let from_hero = position - goal;
    // A place ahead of it on a circle around the hero.
    let circle = |radius: Fx| {
        let ahead = from_hero.normalized_or(vec2!(0, 1)).turned_by(Angle::degrees(40));
        goal + ahead * radius
    };
    let (target, speed, most_turn) = match worm.act {
        CHARGES => (goal, fx!(10.5), 2),
        COILS => (circle(fx!(4.6)), fx!(8.5), 5),
        SPITS => (circle(fx!(9)), fx!(5), 4),
        _ => (circle(fx!(8.5)), fx!(7), 4),
    };
    let speed = if is_angry { speed * fx!(1.15) } else { speed };
    let wanted = (target - position).angle();
    // The shorter way around.
    let way = (wanted - worm.heading).raw().cast_signed();
    let most = Angle::degrees(most_turn).raw().cast_signed();
    worm.heading = worm.heading.turned_by(way.clamp(-most, most));
    let next = position + worm.heading.direction() * speed * STEP;
    if !next.is_within(TRAIL, worm.trail[0]) {
        worm.trail.insert(0, next);
        worm.trail.pop();
    }
    world.place[id].position = next;
    world.place[id].angle = world.worm[id].heading;
    if !world.mob[id].flash.is_running() {
        let is_open = matches!(world.worm[id].act, CHARGES | SPITS);
        world.animation[id].play(if is_open { "aim" } else { "walk" });
    }
}

/// Puts each part on the way of the head, at its own distance behind it.
fn follow(world: &mut World, id: EntityId) {
    let head = world.place[id].position;
    let worm = world.worm[id].clone();
    let since = (head - worm.trail[0]).length();
    let mut before = head;
    for (part, number) in worm.parts.iter().zip(1..) {
        if world.mob.get(*part).is_none() {
            continue;
        }
        let along = ((worm.gap * Fx::int(number) - since) / TRAIL).max(Fx::ZERO);
        let index = (along.floor() as usize).min(worm.trail.len() - 2);
        let part_way = along - Fx::int(along.floor());
        let (near, far) = (worm.trail[index], worm.trail[index + 1]);
        let position = near + (far - near) * part_way;
        world.place[*part].position = position;
        world.place[*part].angle = (before - position).angle();
        before = position;
    }
}

fn spit(world: &mut World, id: EntityId, goal: Vec2, is_angry: bool) {
    let worm = &mut world.worm[id];
    worm.spits.run();
    if worm.act != SPITS || worm.spits.is_running() {
        return;
    }
    worm.spits.start(if is_angry { fx!(0.32) } else { fx!(0.5) });
    let throws = world.boss[id].throws.clone();
    let position = world.place[id].position;
    let way = (goal - position).normalized_or(vec2!(0, -1));
    for turn in [-14, 0, 14] {
        bolt::add(world, &throws, position, way.turned_by(Angle::degrees(turn)));
    }
    world.sounds.play(Sound { volume: fx!(0.6), vary: fx!(0.1), ..Sound::of("spit.wav") });
}

/// The head is above the neck, and all of it above everyone else.
pub fn show(world: &mut World) {
    for (id, worm) in world.worm.iter() {
        let top = layers::FLYING - 20;
        if let Some(sprite) = world.sprite.get_mut(id) {
            sprite.order = top;
        }
        for (part, number) in worm.parts.iter().zip(1..) {
            if let Some(sprite) = world.sprite.get_mut(*part) {
                sprite.order = top - number;
            }
        }
    }
}

/// The body bursts when the head is defeated.
pub fn fall(world: &mut World, id: EntityId) {
    for part in world.worm[id].parts.clone() {
        if let Some(place) = world.place.get(part) {
            let position = place.position;
            effects::puff(world, position, Color::hex(0x9FD8C0), fx!(2.4));
            world.objects.remove(part);
        }
    }
}
