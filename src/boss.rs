//! The bosses at the end of each level. Each has a health bar, and gets angry when half of
//! its health is gone.

use lindworm::prelude::*;

use crate::{World, bolt, effects, geyser, hero, mob, pickup, settings, stage, worm};

#[derive(Choice, Default, Debug)]
pub enum Kind {
    /// Charges, and throws stones all around.
    #[default]
    Troll,
    /// Vanishes, throws blades, and wakes the dead.
    King,
    /// Moved by `worm.rs`.
    Worm,
    /// Throws spirals, calls ghost fire and the dead, and vanishes.
    Hel,
}

#[derive(Component)]
pub struct Boss {
    pub kind: Kind,
    /// What it throws.
    pub throws: SceneFile,
    /// Who comes to help it.
    pub helper: SceneFile,
    /// The ghost fire that it calls out of the ground, if it does.
    pub fire: SceneFile,
    /// Runs until it does the next thing.
    #[hidden]
    pub waits: Timer,
    /// What it does right now. 0 is walking.
    #[hidden]
    pub act: i32,
    /// Runs until that is over.
    #[hidden]
    pub acting: Timer,
    /// Counts what it did, so that it takes turns.
    #[hidden]
    pub turn: i32,
    #[hidden]
    pub way: Vec2,
}

const WALKS: i32 = 0;
/// It shows what it is about to do.
const AIMS: i32 = 1;
const CHARGES: i32 = 2;
const FADES: i32 = 3;
const SPINS: i32 = 4;

pub fn appear(world: &mut World, scene: &SceneFile) {
    let Some(goal) = hero::position(world) else { return };
    let position = stage::keep_inside(world, goal + vec2!(0, 13), fx!(2));
    let health = stage::health(world);
    let id = mob::add(world, scene, position, health);
    world.boss[id].waits.start(fx!(3));
    if world.boss[id].kind == Kind::Worm {
        worm::grow(world, id);
    }
    world.sounds.play("roar.wav");
    world.sounds.play_music(Sound { volume: fx!(0.5), ..Sound::of("boss.ogg") });
    world.shake_camera(fx!(0.5) * settings::shake(world));
    let name = world.objects.name(id).to_owned();
    stage::announce(world, &name);
}

/// Called when its health is gone, before it is removed.
pub fn fall(world: &mut World, id: EntityId) {
    let position = world.place[id].position;
    for _ in 0..24 {
        let mut scatter = || world.random.between(fx!(-3), fx!(3));
        let place = position + Vec2::new(scatter(), scatter());
        pickup::leave(world, "pickups/coin", place, 5);
    }
    effects::ring(world, position, fx!(12), Color::hex(0xFFE8B0));
    world.sounds.play("blast.wav");
    world.shake_camera(fx!(0.8) * settings::shake(world));
    if world.boss[id].kind == Kind::Worm {
        worm::fall(world, id);
    }
    stage::win(world);
}

fn is_angry(world: &World, id: EntityId) -> bool {
    let mob = &world.mob[id];
    mob.left < mob.health / 2
}

pub fn update(world: &mut World) {
    let Some(goal) = hero::position(world) else { return };
    for id in world.boss.ids() {
        if world.boss[id].kind == Kind::Worm {
            continue;
        }
        let (kind, is_angry) = (world.boss[id].kind, is_angry(world, id));
        let position = world.place[id].position;
        let way = (goal - position).normalized_or(vec2!(0, -1));
        let boss = &mut world.boss[id];
        boss.waits.run();
        let is_done = boss.acting.run();
        if boss.act == WALKS && !boss.waits.is_running() {
            boss.turn += 1;
            choose(world, id, way, is_angry);
        } else if is_done {
            finish(world, id, way, is_angry);
        }
        // One that fades is somewhere else now.
        let position = world.place[id].position;
        let speed = world.mob[id].speed;
        let haste = if is_angry { fx!(1.25) } else { Fx::ONE };
        let boss = &world.boss[id];
        let velocity = match boss.act {
            CHARGES => boss.way * fx!(13),
            WALKS => way * speed * haste,
            _ => Vec2::ZERO,
        };
        let next = position + velocity * STEP;
        world.place[id].position = keep_close(next, goal);
        world.sprite[id].flip = way.x < Fx::ZERO;
        if world.boss[id].act == SPINS && world.tick.is_multiple_of(9) {
            spin(world, id, position, is_angry);
        }
        if matches!(kind, Kind::King | Kind::Hel) {
            let is_faint = world.boss[id].act == FADES;
            let opacity = if is_faint { fx!(0.25) } else { Fx::ONE };
            world.mob[id].damage = if is_faint { 0 } else { 22 };
            let sprite = &mut world.sprite[id];
            sprite.color = sprite.color.with_opacity(opacity);
        }
        let is_aiming = matches!(world.boss[id].act, AIMS | SPINS);
        let animation = if is_aiming { "aim" } else { "walk" };
        if !world.mob[id].is_white() {
            world.animation[id].play(animation);
        }
    }
}

/// A hero who runs away does not get rid of it.
fn keep_close(position: Vec2, goal: Vec2) -> Vec2 {
    let way = position - goal;
    let most = vec2!(19, 13);
    goal + Vec2::new(way.x.clamp(-most.x, most.x), way.y.clamp(-most.y, most.y))
}

fn start(world: &mut World, id: EntityId, act: i32, seconds: Fx) {
    let boss = &mut world.boss[id];
    boss.act = act;
    boss.acting.start(seconds);
}

fn rest(world: &mut World, id: EntityId, is_angry: bool) {
    let boss = &mut world.boss[id];
    boss.act = WALKS;
    boss.waits.start(if is_angry { fx!(1.6) } else { fx!(2.8) });
}

fn choose(world: &mut World, id: EntityId, way: Vec2, is_angry: bool) {
    let kind = world.boss[id].kind;
    world.boss[id].way = way;
    match (kind, world.boss[id].turn % turns(kind)) {
        (Kind::King, 1) | (Kind::Hel, 3) => {
            world.sounds.play("cast.wav");
            start(world, id, FADES, fx!(1));
        }
        (Kind::Hel, 1) => {
            world.sounds.play("cast.wav");
            start(world, id, SPINS, if is_angry { fx!(3.4) } else { fx!(2.6) });
        }
        _ => start(world, id, AIMS, if is_angry { fx!(0.55) } else { fx!(0.8) }),
    }
}

/// What it was about to do happens now, or is over.
fn finish(world: &mut World, id: EntityId, way: Vec2, is_angry: bool) {
    let position = world.place[id].position;
    let (kind, act) = (world.boss[id].kind, world.boss[id].act);
    let turn = world.boss[id].turn % turns(kind);
    let throws = world.boss[id].throws.clone();
    match (kind, act, turn) {
        (Kind::Troll, AIMS, 1 | 2) => {
            world.sounds.play(Sound { volume: fx!(0.6), pitch: fx!(1.3), ..Sound::of("roar.wav") });
            world.boss[id].way = way;
            start(world, id, CHARGES, if is_angry { fx!(1.1) } else { fx!(0.8) });
            return;
        }
        (Kind::Troll, CHARGES, _) if is_angry => stomp(world, position, &throws, 10),
        (Kind::Troll, AIMS, _) => {
            stomp(world, position, &throws, if is_angry { 20 } else { 14 });
            helpers(world, id, 6);
        }
        (Kind::Hel, AIMS, 2) => {
            let fire = world.boss[id].fire.clone();
            let goal = hero::position(world).unwrap_or(position);
            geyser::call(world, &fire, goal, if is_angry { 7 } else { 5 });
            world.sounds.play("cast.wav");
        }
        (Kind::Hel, AIMS, _) => {
            helpers(world, id, if is_angry { 18 } else { 12 });
            circle(world, position, &throws, if is_angry { 18 } else { 12 });
        }
        (Kind::King | Kind::Hel, FADES, _) => {
            // It comes out of the ground on the other side of the hero.
            let new = hero::position(world).unwrap_or(position) + way * fx!(6);
            effects::puff(world, position, Color::hex(0x7FC9A0), fx!(3));
            effects::puff(world, new, Color::hex(0x7FC9A0), fx!(3));
            world.place[id].position = new;
            blades(world, new, -way, &throws, if is_angry { 9 } else { 5 });
        }
        (Kind::King, AIMS, 2) => {
            blades(world, position, way, &throws, if is_angry { 11 } else { 7 })
        }
        (Kind::King, AIMS, _) => {
            helpers(world, id, if is_angry { 16 } else { 10 });
            circle(world, position, &throws, if is_angry { 16 } else { 10 });
        }
        _ => {}
    }
    rest(world, id, is_angry);
}

/// How many things it does, one after the other.
fn turns(kind: Kind) -> i32 {
    if kind == Kind::Hel { 4 } else { 3 }
}

/// Throws to several sides, a little further around every time.
fn spin(world: &mut World, id: EntityId, position: Vec2, is_angry: bool) {
    let throws = world.boss[id].throws.clone();
    let arms = if is_angry { 4 } else { 3 };
    let first = (world.tick % 3600) as i32 * 2;
    for arm in 0..arms {
        let way = Angle::degrees((first + 360 * arm / arms) % 360).direction();
        bolt::add(world, &throws, position, way);
    }
    let sound = Sound { volume: fx!(0.25), vary: fx!(0.1), ..Sound::of("spit.wav") };
    world.sounds.play(sound);
}

fn stomp(world: &mut World, position: Vec2, throws: &SceneFile, count: i32) {
    world.sounds.play("stomp.wav");
    world.shake_camera(fx!(0.4) * settings::shake(world));
    effects::ring(world, position, fx!(3.5), Color::hex(0xB8A888));
    circle(world, position, throws, count);
}

/// Throws something to all sides.
fn circle(world: &mut World, position: Vec2, throws: &SceneFile, count: i32) {
    let first = world.random.below(360) as i32;
    for number in 0..count {
        let way = Angle::degrees(first + 360 * number / count).direction();
        bolt::add(world, throws, position, way);
    }
}

/// Throws something in the shape of a fan.
fn blades(world: &mut World, position: Vec2, way: Vec2, throws: &SceneFile, count: i32) {
    world.sounds.play("cast.wav");
    for number in 0..count {
        let turn = 13 * (2 * number - count + 1) / 2;
        bolt::add(world, throws, position, way.turned_by(Angle::degrees(turn)));
    }
}

/// Calls others to help, in a circle around the hero.
fn helpers(world: &mut World, id: EntityId, count: i32) {
    let scene = world.boss[id].helper.clone();
    let Some(goal) = hero::position(world) else { return };
    if scene.0.is_empty() || world.mob.iter().count() > 90 {
        return;
    }
    let health = stage::health(world);
    for number in 0..count {
        let way = Angle::degrees(360 * number / count).direction();
        let position = goal + Vec2::new(way.x * fx!(11), way.y * fx!(9));
        effects::puff(world, position, Color::hex(0x6C7A8C), fx!(1.2));
        mob::add(world, &scene, position, health);
    }
}
