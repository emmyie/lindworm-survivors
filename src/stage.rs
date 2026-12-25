//! A level: its clock, its waves, and how a run ends.

use lindworm::prelude::*;

use crate::mob::Ways;
use crate::{World, boss, effects, game, hero, hud, mob, pickup, results, settings};

/// The levels, in the order they unlock.
pub static STAGES: [Level; 4] = [
    Level {
        name: "Trollwood",
        scene: "levels/trollwood",
        picture: "trollwood.png",
        about: "Something moves between the pines.",
    },
    Level {
        name: "The Barrows",
        scene: "levels/barrows",
        picture: "barrows.png",
        about: "The dead do not like to be woken.",
    },
    Level {
        name: "Worm's Fell",
        scene: "levels/fell",
        picture: "fell.png",
        about: "Snow, and something very old beneath it.",
    },
    Level {
        name: "Helheim",
        scene: "levels/helheim",
        picture: "helheim.png",
        about: "The dead walk here, and the ground itself burns.",
    },
];

pub struct Level {
    pub name: &'static str,
    pub scene: &'static str,
    pub picture: &'static str,
    pub about: &'static str,
}

/// No more than this many mobs at once. A boss and its helpers can still come.
const MOST_MOBS: usize = 260;
/// The view, and a bit more, so that mobs do not appear out of nothing.
const EDGE: Vec2 = vec2!(21.5, 12.6);

/// What a level is like. Every level has one.
#[derive(Component)]
pub struct Stage {
    /// Seconds until the boss comes.
    #[default(600)]
    pub length: i32,
    pub boss: SceneFile,
    pub music: SoundFile,
    /// Multiplies the health of all mobs.
    #[default(1)]
    #[range(0.1..=20)]
    pub health: Fx,
    /// Gold for every full minute, so that no run is for nothing.
    #[default(10)]
    #[range(0..=1000)]
    pub wage: i32,
    /// How much of their health mobs get on top with every minute.
    #[default(0.15)]
    #[range(0..=2)]
    pub growth: Fx,
    /// Multiplies the damage of all mobs.
    #[default(1)]
    #[range(0.1..=10)]
    pub damage: Fx,
    /// Half of the width and height in which the hero can walk. With 0, there is no end.
    pub room: Vec2,
    /// How many ticks the run has lasted.
    #[hidden]
    pub ticks: i32,
    #[hidden]
    pub has_begun: bool,
    /// Runs until the boss is there.
    #[hidden]
    pub boss_comes: Timer,
    #[hidden]
    pub has_boss: bool,
    #[hidden]
    pub is_won: bool,
    #[hidden]
    pub is_lost: bool,
    /// Runs until the results are shown.
    #[hidden]
    pub ending: Timer,
    /// How many deeds were done in this run.
    #[hidden]
    pub deeds: i32,
}

#[derive(Choice, Default, Debug)]
pub enum Shape {
    /// From all sides, until there are enough.
    #[default]
    Around,
    /// One flock that crosses the view.
    Flock,
    /// One circle around the hero.
    Circle,
    /// A single large one with a chest.
    Elite,
}

/// Which mobs come, and when. A level has many.
#[derive(Component)]
pub struct Wave {
    pub mob: SceneFile,
    pub shape: Shape,
    /// The second in which it begins.
    pub from: i32,
    /// The second in which it ends. Only for those from all sides.
    pub to: i32,
    /// How many there should be at once, or how many come together.
    #[default(20)]
    #[range(1..=200)]
    pub count: i32,
    /// Seconds between two that come. More come at once while there are too few.
    #[default(1)]
    #[range(0.05..=20)]
    pub every: Fx,
    /// Multiplies their health on top of everything else.
    #[default(1)]
    #[range(0.1..=100)]
    pub health: Fx,
    #[hidden]
    pub next: Timer,
    #[hidden]
    pub is_done: bool,
}

/// The level that is played, if there is one.
pub fn find(world: &World) -> Option<EntityId> {
    world.stage.iter().next().map(|(id, _)| id)
}

fn get(world: &World) -> Option<&Stage> {
    world.stage.iter().next().map(|(_, stage)| stage)
}

pub fn is_won(world: &World) -> bool {
    get(world).is_some_and(|stage| stage.is_won)
}

/// Whole seconds since the start.
pub fn seconds(world: &World) -> i32 {
    get(world).map_or(0, |stage| stage.ticks / 60)
}

/// Multiplies the damage of everything that hurts the hero.
pub fn damage(world: &World) -> Fx {
    get(world).map_or(Fx::ONE, |stage| {
        // A quarter more in the end than at the start.
        let later = Fx::ONE + Fx::ratio((stage.ticks / 60).min(1200), 2400);
        stage.damage * later * (Fx::ONE + Fx::ratio(12 * game::tier(world), 100))
    })
}

/// Multiplies the health of mobs that come now.
pub fn health(world: &World) -> Fx {
    get(world).map_or(Fx::ONE, |stage| {
        let minutes = Fx::ratio((stage.ticks / 6).min(9000), 600);
        // Slowly at first, and faster later, as the hero does.
        let later = Fx::ONE + stage.growth * minutes * (Fx::ONE + minutes / fx!(6));
        stage.health * later * (Fx::ONE + Fx::ratio(35 * game::tier(world), 100))
    })
}

/// The middle of the view.
pub fn view(world: &World) -> Vec2 {
    let camera = world.camera.iter().next();
    camera.map_or(Vec2::ZERO, |(id, _)| world.place[id].position)
}

/// Sets everything up in the first tick.
pub fn begin(world: &mut World) {
    let Some(id) = find(world) else { return };
    if world.stage[id].has_begun {
        return;
    }
    world.stage[id].has_begun = true;
    let person = &hero::HEROES[game::chosen_hero(world)];
    let hero = world.add_scene(person.scene, Vec2::ZERO);
    hero::begin(world, hero);
    crate::arsenal::give(world, person.weapon);
    let room = world.stage[id].room;
    for (_, camera) in world.camera.iter_mut() {
        camera.follow = Some(hero);
        // A bit of what is outside can be seen, so that the hero is never below the display.
        let around = |half: Fx| if half > Fx::ZERO { half * fx!(2) + fx!(7) } else { half };
        camera.area = Vec2::new(around(room.x), around(room.y));
    }
    hud::begin(world, hero);
    let music = Sound { volume: fx!(0.5), ..Sound::of(world.stage[id].music.clone()) };
    world.sounds.play_music(music);
    let tier = game::tier(world);
    if tier > 0 {
        announce(world, &format!("Tier {tier}"));
    }
    world.log.write(format!("{} begins", person.name));
}

pub fn update(world: &mut World) {
    let Some(id) = find(world) else { return };
    let stage = &mut world.stage[id];
    if stage.ending.run() {
        results::open(world);
        return;
    }
    if stage.is_lost || stage.is_won {
        return;
    }
    stage.ticks += 1;
    let (ticks, length, wage) = (stage.ticks, stage.length, stage.wage);
    if ticks % 3600 == 0 {
        hero::earn(world, wage);
    }
    if ticks == length * 60 {
        call_boss(world, id);
    }
    if world.stage[id].boss_comes.run() {
        let scene = world.stage[id].boss.clone();
        world.stage[id].has_boss = true;
        boss::appear(world, &scene);
    }
    if !world.stage[id].boss_comes.is_running() {
        waves(world, ticks);
    }
}

/// Everyone else goes, and all experience is the hero's.
fn call_boss(world: &mut World, id: EntityId) {
    if world.stage[id].boss.0.is_empty() {
        return;
    }
    let ids = world.mob.iter().filter(|(_, mob)| !mob.is_harmless()).map(|(id, _)| id);
    let ids: Vec<EntityId> = ids.collect();
    for id in ids {
        let (position, smoke) = (world.place[id].position, world.mob[id].smoke);
        effects::puff(world, position, smoke, fx!(1.2));
        world.objects.remove(id);
    }
    pickup::pull_all(world);
    world.stage[id].boss_comes.start(fx!(3.5));
    world.sounds.play("warning.wav");
    announce(world, "Something is coming");
}

fn waves(world: &mut World, ticks: i32) {
    let now = ticks / 60;
    let mobs = world.mob.iter().filter(|(_, mob)| !mob.is_harmless());
    let owners: Vec<Option<EntityId>> = mobs.map(|(_, mob)| mob.wave).collect();
    let mut count = owners.len();
    for id in world.wave.ids() {
        let wave = &mut world.wave[id];
        if wave.is_done || now < wave.from {
            continue;
        }
        if wave.shape != Shape::Around {
            wave.is_done = true;
            surge(world, id);
            continue;
        }
        if now >= wave.to {
            wave.is_done = true;
            continue;
        }
        if !wave.next.run_every(wave.every) {
            continue;
        }
        let there = owners.iter().filter(|owner| **owner == Some(id)).count() as i32;
        // Up to a fifth of what is missing comes at once.
        let wanted = 1 + (wave.count - there).max(0) / 5;
        if there >= wave.count * 2 {
            continue;
        }
        for _ in 0..wanted {
            if count >= MOST_MOBS {
                break;
            }
            count += 1;
            let middle = view(world);
            let position = around_view(world, middle);
            spawn(world, id, position);
        }
    }
}

fn spawn(world: &mut World, wave: EntityId, position: Vec2) -> EntityId {
    let scene = world.wave[wave].mob.clone();
    let health = health(world) * world.wave[wave].health;
    let mob = mob::add(world, &scene, position, health);
    world.mob[mob].wave = Some(wave);
    mob
}

/// Those that come once, and together.
fn surge(world: &mut World, id: EntityId) {
    let Some(goal) = hero::position(world) else { return };
    let count = world.wave[id].count;
    match world.wave[id].shape {
        Shape::Around => {}
        Shape::Flock => {
            let from = Angle::from_raw(world.random.next_u32() as u16).direction();
            let start = goal + Vec2::new(from.x * fx!(25), from.y * fx!(16));
            let way = (goal - start).normalized_or(vec2!(1, 0));
            for _ in 0..count {
                let mut scatter = || world.random.between(fx!(-3.5), fx!(3.5));
                let position = start + Vec2::new(scatter(), scatter());
                let mob = spawn(world, id, position);
                world.mob[mob].ways = Ways::Cross;
                world.mob[mob].way = way;
            }
        }
        Shape::Circle => {
            for number in 0..count {
                let way = Angle::degrees(360 * number / count).direction();
                spawn(world, id, goal + Vec2::new(way.x * fx!(15), way.y * fx!(10.5)));
            }
        }
        Shape::Elite => {
            let position = around_view(world, goal);
            let elite = spawn(world, id, position);
            make_elite(world, elite);
            announce(world, "A champion hunts you");
            world.sounds.play(Sound { volume: fx!(0.7), ..Sound::of("warning.wav") });
        }
    }
}

fn make_elite(world: &mut World, id: EntityId) {
    let mob = &mut world.mob[id];
    mob.is_elite = true;
    mob.leaves = mob::Leaves::Chest;
    mob.radius = mob.radius * fx!(1.7);
    mob.damage = mob.damage * 3 / 2;
    // It is always a little slower than the hero.
    mob.speed = (mob.speed * fx!(1.15)).min(fx!(3.9));
    world.place[id].scale = vec2!(1.8, 1.8);
}

/// A place just outside of the view, somewhere on its edge.
pub fn around_view(world: &mut World, center: Vec2) -> Vec2 {
    let (width, height) = (EDGE.x, EDGE.y);
    // All four sides, as if the edge was one line.
    let line = world.random.between(Fx::ZERO, (width + height) * fx!(4));
    let side = |start: Fx| line - start;
    let offset = if line < width * fx!(2) {
        Vec2::new(side(width), height)
    } else if line < width * fx!(4) {
        Vec2::new(side(width * fx!(3)), -height)
    } else if line < width * fx!(4) + height * fx!(2) {
        Vec2::new(width, side(width * fx!(4) + height))
    } else {
        Vec2::new(-width, side(width * fx!(4) + height * fx!(3)))
    };
    center + offset
}

/// The closest place at which something of this size is inside of the level.
pub fn keep_inside(world: &World, position: Vec2, radius: Fx) -> Vec2 {
    let Some(stage) = get(world) else { return position };
    let keep = |value: Fx, half: Fx| {
        if half <= Fx::ZERO { value } else { value.clamp(radius - half, half - radius) }
    };
    Vec2::new(keep(position.x, stage.room.x), keep(position.y, stage.room.y))
}

/// Half of the width and height of the level. With 0, there is no end.
pub fn room(world: &World) -> Vec2 {
    get(world).map_or(Vec2::ZERO, |stage| stage.room)
}

/// Throws back and hurts everyone close to a place.
pub fn sweep(world: &mut World, center: Vec2, radius: Fx) {
    mob::clear(world, center, radius, fx!(400));
    effects::ring(world, center, radius, Color::hex(0xFFE8B0));
    world.shake_camera(fx!(0.4) * settings::shake(world));
}

/// The boss is defeated.
pub fn win(world: &mut World) {
    let Some(id) = find(world) else { return };
    if world.stage[id].is_lost || world.stage[id].is_won {
        return;
    }
    world.stage[id].is_won = true;
    world.stage[id].ending.start(fx!(4.5));
    let ids = world.mob.iter().filter(|(_, mob)| !mob.is_harmless()).map(|(id, _)| id);
    let ids: Vec<EntityId> = ids.collect();
    for id in ids {
        let (position, smoke) = (world.place[id].position, world.mob[id].smoke);
        effects::puff(world, position, smoke, fx!(1.4));
        world.objects.remove(id);
    }
    for id in world.bolt.ids() {
        world.objects.remove(id);
    }
    pickup::pull_all(world);
    world.sounds.stop_music();
    world.sounds.play("win.wav");
    announce(world, "Victory");
    world.log.write("The run is won");
}

/// The hero fell.
pub fn lose(world: &mut World) {
    let Some(id) = find(world) else { return };
    world.stage[id].is_lost = true;
    world.stage[id].ending.start(fx!(2));
    world.sounds.stop_music();
    world.sounds.play("lose.wav");
}

/// Shows a line in the upper part of the view for a moment.
pub fn announce(world: &mut World, words: &str) {
    hud::announce(world, words);
    world.log.write(words);
}
