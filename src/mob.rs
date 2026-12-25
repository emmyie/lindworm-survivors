//! Mobs: how they walk, bite, get hurt and fall.

use lindworm::prelude::*;

use crate::grid::Grid;
use crate::items::Item;
use crate::shot::Blast;
use crate::{
    World, arsenal, bolt, boss, effects, hero, layers, pickup, prop, rage, relics, stage, worm,
};

#[derive(Choice, Default, Debug)]
pub enum Ways {
    /// Straight to the hero.
    #[default]
    Walk,
    /// To the hero, but not in a straight line.
    Weave,
    /// To the hero, with a leap now and then.
    Leap,
    /// Keeps its distance and shoots.
    Shoot,
    /// Straight on, past the hero.
    Cross,
    /// Stays where it is.
    Still,
    /// Moved by other rules, as a boss is.
    Other,
}

/// What is left of it.
#[derive(Choice, Default, Debug)]
pub enum Leaves {
    #[default]
    Gem,
    Chest,
    /// Something useful. A mob with this is harmless, and nothing aims at it.
    Treasure,
    Nothing,
}

/// Something that the hero fights. Its numbers are for the first minute of a level.
#[derive(Component)]
pub struct Mob {
    #[default(10)]
    pub health: i32,
    /// How much a touch hurts.
    #[default(5)]
    pub damage: i32,
    /// Units per second.
    #[default(2)]
    #[range(0..=12)]
    pub speed: Fx,
    /// Experience.
    #[default(1)]
    pub xp: i32,
    #[default(0.5)]
    #[range(0.1..=4)]
    pub radius: Fx,
    /// How hard it is to push back. 0 is for those that nothing can push.
    #[default(1)]
    #[range(0..=10)]
    pub weight: Fx,
    pub ways: Ways,
    /// Trees and stones do not stop it.
    pub flies: bool,
    pub leaves: Leaves,
    /// What it shoots, if it does.
    pub shoots: SceneFile,
    /// Seconds between two shots or leaps.
    #[default(3)]
    #[range(0.2..=10)]
    pub every: Fx,
    /// The color of its smoke.
    #[default(0x8A93AD)]
    pub smoke: Color,
    /// Health that is left.
    #[hidden]
    pub left: i32,
    #[hidden]
    pub is_elite: bool,
    /// The wave that it came with.
    #[hidden]
    pub wave: Option<EntityId>,
    /// All of its hits go to this one, as with the body of the lindworm.
    #[hidden]
    pub part_of: Option<EntityId>,
    /// How it is pushed right now, in units per second.
    #[hidden]
    pub pushed: Vec2,
    /// Where it goes if it leaps or crosses.
    #[hidden]
    pub way: Vec2,
    /// Different for every mob, so that they do not all do the same at once.
    #[hidden]
    pub luck: i32,
    #[hidden]
    pub clock: Timer,
    #[hidden]
    pub leaping: Timer,
    #[hidden]
    pub slow: Timer,
    #[hidden]
    pub frozen: Timer,
    #[hidden]
    pub flash: Timer,
    /// Runs until it can bite again.
    #[hidden]
    pub bite: Timer,
}

/// Seconds until a mob can show the next hit.
const FLASH: Fx = fx!(0.35);

impl Mob {
    /// Whoever is hit all the time only shows it now and then, or else there would be
    /// nothing but a white shape.
    fn show_hit(&mut self) {
        if !self.flash.is_running() {
            self.flash.start(FLASH);
        }
    }

    /// Whether it is shown in white now.
    pub fn is_white(&self) -> bool {
        self.flash.left() > FLASH - fx!(0.08)
    }

    pub fn is_harmless(&self) -> bool {
        self.leaves == Leaves::Treasure
    }
}

/// One hit of a weapon.
#[derive(Clone, Copy, Default)]
pub struct Strike {
    pub weapon: Option<EntityId>,
    pub damage: Fx,
    /// Units per second, away from where it came.
    pub push: Vec2,
    /// Seconds.
    pub slow: Fx,
    pub freeze: Fx,
}

/// Makes a new mob ready. `health` multiplies what its scene says.
pub fn add(world: &mut World, scene: &SceneFile, position: Vec2, health: Fx) -> EntityId {
    let id = world.add_scene(scene.clone(), position);
    let luck = world.random.below(3600) as i32;
    let Some(mob) = world.mob.get_mut(id) else {
        panic!("the scene `{}` has no mob at its top", scene.0);
    };
    mob.left = multiplied(mob.health, health);
    mob.health = mob.left;
    mob.luck = luck;
    mob.clock.start(mob.every * Fx::ratio(luck % 100 + 20, 100));
    id
}

/// Whole numbers reach further than an `Fx`.
fn multiplied(value: i32, times: Fx) -> i32 {
    let result = (i64::from(value) * i64::from(times.raw())) >> 16;
    result.clamp(1, 2_000_000) as i32
}

pub fn walk(world: &mut World) {
    let Some(goal) = hero::position(world) else { return };
    let grid = Grid::new(world, goal);
    let solids = prop::solids(world);
    let tick = world.tick as i32;
    let mut lost = Vec::new();
    for id in world.mob.ids() {
        let position = world.place[id].position;
        let to_hero = goal - position;
        let mob = &mut world.mob[id];
        if mob.ways == Ways::Other || mob.left <= 0 {
            continue;
        }
        if is_lost(mob, to_hero) {
            lost.push(id);
            continue;
        }
        let was_slow = mob.slow.is_running();
        mob.slow.run();
        mob.frozen.run();
        let is_frozen = mob.frozen.is_running();
        let mut velocity = if is_frozen { Vec2::ZERO } else { velocity(mob, to_hero, tick) };
        if was_slow {
            velocity = velocity * fx!(0.5);
        }
        let step = (velocity + mob.pushed) * STEP;
        mob.pushed = mob.pushed * fx!(0.84);
        let (radius, flies, ways) = (mob.radius, mob.flies, mob.ways);
        let mut next = position + step;
        if ways != Ways::Still && ways != Ways::Cross {
            next += apart(&grid, id, position, radius, flies);
            if !flies {
                next = prop::push_out(&solids, next, radius);
            }
        }
        world.place[id].position = next;
        if velocity.x.abs() > fx!(0.1) {
            world.sprite[id].flip = velocity.x < Fx::ZERO;
        }
        if let Some(animation) = world.animation.get_mut(id) {
            animation.speed = if is_frozen { Fx::ZERO } else { Fx::ONE };
        }
    }
    for id in lost {
        come_back(world, id, goal);
    }
}

/// Too far away to matter.
fn is_lost(mob: &Mob, to_hero: Vec2) -> bool {
    to_hero.x.abs() > fx!(29) || to_hero.y.abs() > fx!(20) + mob.radius
}

/// Puts a mob that was left behind in front of the hero again. It becomes a new object,
/// because the picture between two ticks would show the old one flying across the view.
fn come_back(world: &mut World, id: EntityId, goal: Vec2) {
    let mob = &world.mob[id];
    let is_gone = matches!(mob.ways, Ways::Cross | Ways::Still);
    if !is_gone {
        let position = stage::around_view(world, goal);
        let name = world.objects.name(id).to_owned();
        let new = world.objects.add(&name);
        world.place.set(new, Place { position, ..world.place[id].clone() });
        world.sprite.set(new, world.sprite[id].clone());
        world.mob.set(new, world.mob[id].clone());
        if let Some(animation) = world.animation.get(id).cloned() {
            world.animation.set(new, animation);
        }
    }
    world.objects.remove(id);
}

/// Where it wants to go, in units per second.
fn velocity(mob: &mut Mob, to_hero: Vec2, tick: i32) -> Vec2 {
    let way = to_hero.normalized_or(Vec2::ZERO);
    let speed = mob.speed;
    match mob.ways {
        Ways::Walk => way * speed,
        Ways::Weave => {
            // A full swing takes two seconds.
            let swing = Angle::degrees((tick + mob.luck) * 3 % 360).sin();
            let turn = Angle::degrees((swing * fx!(55)).floor());
            way.turned_by(turn) * speed
        }
        Ways::Leap => {
            let is_close = to_hero.is_within(fx!(7), Vec2::ZERO);
            if mob.leaping.is_running() {
                mob.leaping.run();
                // It crouches first, and then flies.
                let is_crouching = mob.leaping.left() > fx!(0.45);
                return if is_crouching { Vec2::ZERO } else { mob.way * speed * fx!(3) };
            }
            mob.clock.run();
            if is_close && !mob.clock.is_running() {
                mob.clock.start(mob.every);
                mob.leaping.start(fx!(0.8));
                mob.way = way;
            }
            way * speed
        }
        Ways::Shoot => {
            let is_near = to_hero.is_within(fx!(6.5), Vec2::ZERO);
            let is_too_near = to_hero.is_within(fx!(4.5), Vec2::ZERO);
            match (is_near, is_too_near) {
                (_, true) => way * -speed * fx!(0.7),
                (true, _) => way.turned_by(Angle::degrees(90)) * speed * fx!(0.4),
                _ => way * speed,
            }
        }
        Ways::Cross => mob.way * speed,
        Ways::Still | Ways::Other => Vec2::ZERO,
    }
}

/// How far a mob moves in this tick to get out of the others.
fn apart(grid: &Grid, id: EntityId, position: Vec2, radius: Fx, flies: bool) -> Vec2 {
    let mut way = Vec2::ZERO;
    for near in grid.touching(position, radius) {
        if near.id == id || near.flies != flies || !near.is_enemy {
            continue;
        }
        let between = position - near.position;
        let distance = between.length();
        let overlap = radius + near.radius - distance;
        // Two at the same place go apart by their ids.
        let side = if id > near.id { vec2!(1, 0.3) } else { vec2!(-1, -0.3) };
        // Small ones make room for large ones.
        let share = near.radius / (radius + near.radius);
        way += between.normalized_or(side) * overlap * share * fx!(0.22);
    }
    let most = fx!(0.12);
    Vec2::new(way.x.clamp(-most, most), way.y.clamp(-most, most))
}

/// Those that shoot do it if they can see the hero.
pub fn shoot(world: &mut World) {
    let Some(goal) = hero::position(world) else { return };
    for id in world.mob.ids() {
        let position = world.place[id].position;
        let mob = &mut world.mob[id];
        if mob.shoots.0.is_empty() || mob.ways == Ways::Other || mob.frozen.is_running() {
            continue;
        }
        mob.clock.run();
        let way = goal - position;
        if mob.clock.is_running() || way.x.abs() > fx!(17) || way.y.abs() > fx!(10.5) {
            continue;
        }
        mob.clock.start(mob.every);
        let (scene, is_elite) = (mob.shoots.clone(), mob.is_elite);
        let way = way.normalized_or(vec2!(1, 0));
        let turns: &[i32] = if is_elite { &[-15, 0, 15] } else { &[0] };
        for turn in turns {
            bolt::add(world, &scene, position, way.turned_by(Angle::degrees(*turn)));
        }
    }
}

/// Whoever touches the hero hurts.
pub fn bite(world: &mut World) {
    let Some(goal) = hero::position(world) else { return };
    let mut damage = 0;
    let more = stage::damage(world);
    for (id, mob) in world.mob.iter_mut() {
        mob.bite.run();
        let is_able = mob.damage > 0 && mob.left > 0 && !mob.frozen.is_running();
        let reach = mob.radius * fx!(0.85) + hero::RADIUS;
        if !is_able || mob.bite.is_running() || !world.place[id].position.is_within(reach, goal) {
            continue;
        }
        mob.bite.start(fx!(0.6));
        damage = damage.max(multiplied(mob.damage, more));
    }
    if damage > 0 {
        hero::hurt(world, damage);
    }
}

/// Hits a mob. Returns whether that was the end of it.
pub fn hit(world: &mut World, id: EntityId, strike: Strike) -> bool {
    let Some(mob) = world.mob.get(id) else { return false };
    if mob.left <= 0 {
        // Something else was faster in the same tick.
        return false;
    }
    if let Some(head) = mob.part_of {
        world.mob[id].show_hit();
        // Its scales are harder than its head.
        return hit(world, head, Strike { damage: strike.damage * fx!(0.6), ..strike });
    }
    let position = world.place[id].position;
    let (lucky_part, lucky_times) = hero::find(world)
        .map(|id| &world.hero[id])
        .map_or((Fx::ZERO, Fx::ONE), |hero| (hero.lucky_part, hero.lucky_times));
    let is_lucky = Fx::ratio(world.random.below(1000) as i32, 1000) < lucky_part;
    let vary = world.random.between(fx!(0.9), fx!(1.1));
    let times = if is_lucky { lucky_times } else { Fx::ONE };
    let damage = (strike.damage * vary * times).floor().max(1);

    let mob = &mut world.mob[id];
    let done = damage.min(mob.left);
    mob.left -= damage;
    mob.show_hit();
    if mob.weight > Fx::ZERO {
        // Elites are hard to push, and nobody can be thrown out of sight.
        let weight = if mob.is_elite { mob.weight * fx!(4) } else { mob.weight };
        let pushed = mob.pushed + strike.push / weight;
        let most = fx!(16);
        mob.pushed = Vec2::new(pushed.x.clamp(-most, most), pushed.y.clamp(-most, most));
        if strike.slow > mob.slow.left() {
            mob.slow.start(strike.slow);
        }
        if strike.freeze > mob.frozen.left() && !mob.is_elite {
            mob.frozen.start(strike.freeze);
        }
    }
    let is_gone = mob.left <= 0;
    let is_harmless = mob.is_harmless();
    if let Some(weapon) = strike.weapon.and_then(|weapon| world.weapon.get_mut(weapon)) {
        weapon.done = weapon.done.saturating_add(done);
    }
    if !is_harmless {
        effects::number(world, position, damage, is_lucky);
    }
    if is_gone {
        fall(world, id);
    } else {
        let sound = Sound { volume: fx!(0.35), vary: fx!(0.12), ..Sound::of("hit.wav") };
        world.sounds.play_at(sound, position);
    }
    is_gone
}

/// It is defeated, and leaves something behind.
fn fall(world: &mut World, id: EntityId) {
    let position = world.place[id].position;
    let mob = world.mob[id].clone();
    let size = mob.radius * world.place[id].scale.x;
    effects::puff(world, position, mob.smoke, size * fx!(2.2));
    let sound = Sound { volume: fx!(0.45), vary: fx!(0.15), ..Sound::of("pop.wav") };
    world.sounds.play_at(sound, position);
    if !mob.is_harmless()
        && let Some(hero) = hero::find(world)
    {
        world.hero[hero].kills += 1;
        relics::kiss(world);
        rage::feed(world, mob.is_elite);
        burst(world, id);
    }
    match mob.leaves {
        Leaves::Gem => pickup::leave_gem(world, position, mob.xp),
        Leaves::Chest => pickup::leave_chest(world, position, mob.xp),
        Leaves::Treasure => pickup::leave_treasure(world, position),
        Leaves::Nothing => {}
    }
    if world.boss.has(id) {
        boss::fall(world, id);
    }
    world.objects.remove(id);
}

/// Some of those who fall burst, with the charm of Loki. The fire hurts others, who may
/// burst as well.
fn burst(world: &mut World, id: EntityId) {
    let level = arsenal::level(world, Item::LokisSpark);
    if level == 0 || world.random.below(100) as i32 >= 5 * level {
        return;
    }
    let (position, damage) = (world.place[id].position, part_of_health(world, id, fx!(0.5)));
    let fire = world.add_scene("shots/spark", position);
    let blast = Blast {
        damage: damage + fx!(10),
        push: fx!(5),
        radius: fx!(0.3),
        most: fx!(2.4),
        speed: fx!(10),
        ..Blast::default()
    };
    world.blast.set(fire, blast);
    let sound = Sound { volume: fx!(0.25), vary: fx!(0.2), ..Sound::of("flask.wav") };
    world.sounds.play_at(sound, position);
}

/// A part of the full health of a mob. Champions have so much that it would be too strong.
pub fn part_of_health(world: &World, id: EntityId, part: Fx) -> Fx {
    let mob = &world.mob[id];
    let part = if mob.is_elite { part * fx!(0.2) } else { part };
    Fx::int(multiplied(mob.health, part).min(9000))
}

/// Everyone in view goes at once, without leaving anything but experience.
pub fn clear(world: &mut World, center: Vec2, radius: Fx, damage: Fx) {
    let grid = Grid::new(world, center);
    for near in grid.touching(center, radius) {
        let way = (near.position - center).normalized_or(vec2!(0, 1));
        let strike = Strike { damage, push: way * fx!(12), ..Strike::default() };
        if near.is_enemy {
            hit(world, near.id, strike);
        }
    }
}

/// Shows hits and frost, and who stands in front of whom.
pub fn show(world: &mut World) {
    let view = stage::view(world).y;
    for (id, mob) in world.mob.iter_mut() {
        mob.flash.run();
        let place = &world.place[id];
        let Some(sprite) = world.sprite.get_mut(id) else { continue };
        let feet = place.position.y - sprite.size.y * place.scale.y * fx!(0.42);
        sprite.order = layers::standing(feet, view);
        let is_cold = mob.frozen.is_running() || mob.slow.is_running();
        let is_hit = mob.is_white();
        sprite.color = match (mob.frozen.is_running(), is_cold) {
            _ if is_hit => Color::WHITE,
            (true, _) => Color::hex(0x6FA8FF),
            (_, true) => Color::hex(0xA8CCFF),
            _ if mob.is_elite => Color::hex(0xFFD27A),
            _ => Color::WHITE,
        };
        // Bosses choose their own animations.
        if let Some(animation) = world.animation.get_mut(id)
            && (is_hit || !world.boss.has(id))
        {
            animation.play(if is_hit { "hit" } else { "walk" });
        }
    }
    worm::show(world);
}
