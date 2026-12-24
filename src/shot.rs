//! What the weapons send out: things that fly, waves, burning ground, stones and ravens.

use lindworm::prelude::*;

use crate::grid::Grid;
use crate::mob::{self, Strike};
use crate::{World, effects, hero, layers, pickup, weapons};

#[derive(Choice, Default, Debug)]
pub enum Flight {
    #[default]
    Straight,
    /// Turns around, and flies back to the hero.
    Returning,
    /// In wider and wider circles.
    Spiral,
    /// Hits nobody on its way, and sets the ground on fire where it lands.
    Lobbed,
}

/// Flies, and hits what is in its way.
#[derive(Component)]
pub struct Shot {
    #[default(0.3)]
    #[range(0.1..=3)]
    pub radius: Fx,
    pub flight: Flight,
    /// Degrees per second. With 0, it looks to where it flies.
    pub spin: i32,
    /// Seconds that whoever it hits is slow.
    #[range(0..=5)]
    pub slow: Fx,
    #[hidden]
    pub weapon: Option<EntityId>,
    #[hidden]
    pub damage: Fx,
    #[hidden]
    pub push: Fx,
    #[hidden]
    pub velocity: Vec2,
    /// How many mobs it can still hit.
    #[hidden]
    pub pierce: i32,
    #[hidden]
    pub life: Timer,
    /// Those that it hit already.
    #[hidden]
    pub hits: Vec<EntityId>,
    #[hidden]
    pub is_back: bool,
    /// For burning ground: its size, and how many seconds it lasts.
    #[hidden]
    pub area: Fx,
    #[hidden]
    pub lasts: Fx,
}

/// A circle that grows, and hits everyone once.
#[derive(Component)]
pub struct Blast {
    #[hidden]
    pub weapon: Option<EntityId>,
    #[hidden]
    pub damage: Fx,
    #[hidden]
    pub push: Fx,
    #[hidden]
    pub freeze: Fx,
    #[hidden]
    pub radius: Fx,
    #[hidden]
    pub most: Fx,
    /// Units per second.
    #[hidden]
    pub speed: Fx,
    #[hidden]
    pub hits: Vec<EntityId>,
}

/// Burning ground.
#[derive(Component)]
pub struct Patch {
    #[hidden]
    pub weapon: Option<EntityId>,
    #[hidden]
    pub damage: Fx,
    #[hidden]
    pub radius: Fx,
    #[hidden]
    pub life: Timer,
    #[hidden]
    pub burns: Timer,
    /// Where it is around the hero, if it follows. Otherwise it stays.
    #[hidden]
    pub around: Option<Angle>,
}

/// Circles around the hero.
#[derive(Component)]
pub struct Stone {
    #[hidden]
    pub weapon: Option<EntityId>,
    /// Which one it is, and of how many.
    #[hidden]
    pub number: i32,
    #[hidden]
    pub count: i32,
    #[hidden]
    pub life: Timer,
    #[hidden]
    pub hits: Vec<EntityId>,
    /// Runs until it can hit the same mobs again.
    #[hidden]
    pub forgets: Timer,
}

/// A raven that dives at mobs.
#[derive(Component)]
pub struct Bird {
    #[hidden]
    pub weapon: Option<EntityId>,
    #[hidden]
    pub number: i32,
    #[hidden]
    pub target: Option<EntityId>,
    #[hidden]
    pub rests: Timer,
    #[hidden]
    pub velocity: Vec2,
}

/// Hurts everyone around the hero all the time.
#[derive(Component)]
pub struct Aura {
    #[hidden]
    pub weapon: Option<EntityId>,
}

pub fn fly(world: &mut World) {
    let goal = hero::position(world);
    let grid = Grid::new(world, goal.unwrap_or_default());
    for id in world.shot.ids() {
        let shot = &mut world.shot[id];
        let is_over = shot.life.run();
        let position = world.place[id].position;
        if is_over {
            if shot.flight == Flight::Lobbed {
                let shot = shot.clone();
                ignite(world, &shot, position);
            }
            world.objects.remove(id);
            continue;
        }
        match (shot.flight, goal) {
            (Flight::Returning, Some(goal)) => {
                let way = goal - position;
                let speed = shot.velocity.length();
                if shot.is_back {
                    if way.is_within(fx!(0.9), Vec2::ZERO) {
                        world.objects.remove(id);
                        continue;
                    }
                    let speed = (speed + fx!(26) * STEP).min(fx!(20));
                    shot.velocity = way.normalized_or(Vec2::ZERO) * speed;
                } else if speed < fx!(1) {
                    // On the way back it can hit everyone again.
                    shot.is_back = true;
                    shot.hits.clear();
                } else {
                    let slower = (speed - fx!(17) * STEP).max(Fx::ZERO);
                    shot.velocity = shot.velocity.normalized_or(Vec2::ZERO) * slower;
                }
            }
            (Flight::Spiral, _) => {
                shot.velocity = shot.velocity.turned_by(Angle::degrees(4)) * fx!(1.007);
            }
            _ => {}
        }
        let shot = &world.shot[id];
        let (velocity, spin) = (shot.velocity, shot.spin);
        let place = &mut world.place[id];
        place.position += velocity * STEP;
        if spin == 0 {
            place.angle = velocity.angle();
        } else {
            place.angle += Angle::degrees(spin / 60);
        }
        if world.shot[id].flight != Flight::Lobbed {
            let position = world.place[id].position;
            strike(world, &grid, id, position);
        }
    }
}

fn strike(world: &mut World, grid: &Grid, id: EntityId, position: Vec2) {
    let shot = &world.shot[id];
    let radius = shot.radius * world.place[id].scale.x;
    let way = shot.velocity.normalized_or(vec2!(1, 0));
    let hit = Strike {
        weapon: shot.weapon,
        damage: shot.damage,
        push: way * shot.push,
        slow: shot.slow,
        ..Strike::default()
    };
    for near in grid.touching(position, radius) {
        let shot = &mut world.shot[id];
        if shot.pierce <= 0 {
            break;
        }
        if shot.hits.contains(&near.id) || world.mob.get(near.id).is_none_or(|it| it.left <= 0) {
            continue;
        }
        shot.hits.push(near.id);
        shot.pierce -= 1;
        mob::hit(world, near.id, hit);
    }
    if world.shot[id].pierce <= 0 {
        world.objects.remove(id);
    }
}

fn ignite(world: &mut World, shot: &Shot, position: Vec2) {
    let id = world.add_scene("shots/fire", position);
    world.place[id].scale = Vec2::new(shot.area, shot.area);
    world.patch.set(
        id,
        Patch {
            weapon: shot.weapon,
            damage: shot.damage,
            radius: shot.area,
            life: Timer::of(shot.lasts),
            ..Patch::default()
        },
    );
    let sound = Sound { volume: fx!(0.35), vary: fx!(0.1), ..Sound::of("flask.wav") };
    world.sounds.play_at(sound, position);
}

pub fn grow(world: &mut World) {
    let grid = Grid::new(world, hero::position(world).unwrap_or_default());
    for id in world.blast.ids() {
        let blast = &mut world.blast[id];
        blast.radius += blast.speed * STEP;
        let (radius, most) = (blast.radius, blast.most);
        let hit = Strike {
            weapon: blast.weapon,
            damage: blast.damage,
            freeze: blast.freeze,
            slow: blast.freeze * fx!(2),
            ..Strike::default()
        };
        let push = blast.push;
        let center = world.place[id].position;
        for near in grid.touching(center, radius) {
            if world.blast[id].hits.contains(&near.id) {
                continue;
            }
            world.blast[id].hits.push(near.id);
            let way = (near.position - center).normalized_or(vec2!(0, 1));
            mob::hit(world, near.id, Strike { push: way * push, ..hit });
        }
        let size = radius * fx!(2);
        let sprite = &mut world.sprite[id];
        sprite.size = Vec2::new(size, size);
        // It fades on the last third of its way.
        let left = ((most - radius) / most * fx!(3)).clamp(Fx::ZERO, Fx::ONE);
        sprite.color = sprite.color.with_opacity(left * fx!(0.85));
        if radius >= most {
            world.objects.remove(id);
        }
    }
}

pub fn burn(world: &mut World) {
    let goal = hero::position(world);
    let grid = Grid::new(world, goal.unwrap_or_default());
    for id in world.patch.ids() {
        let patch = &mut world.patch[id];
        if patch.life.run() {
            world.objects.remove(id);
            continue;
        }
        let left = patch.life.left();
        if let (Some(angle), Some(goal)) = (&mut patch.around, goal) {
            *angle += Angle::degrees(1);
            world.place[id].position = goal + angle.direction() * fx!(4);
        }
        let (radius, hit) = (
            patch.radius,
            Strike { weapon: patch.weapon, damage: patch.damage, ..Strike::default() },
        );
        let is_burning = patch.burns.run_every(fx!(0.35));
        // The fire around the hero is always there, and must not hide what is in it.
        let most = if patch.around.is_some() { fx!(0.55) } else { fx!(0.9) };
        world.sprite[id].color = Color::WHITE.with_opacity((left * fx!(2.5)).min(most));
        if !is_burning {
            continue;
        }
        let position = world.place[id].position;
        for near in grid.touching(position, radius * fx!(0.9)) {
            mob::hit(world, near.id, hit);
        }
    }
}

pub fn circle(world: &mut World) {
    let Some(goal) = hero::position(world) else { return };
    let grid = Grid::new(world, goal);
    for id in world.stone.ids() {
        let stone = &mut world.stone[id];
        if stone.life.run() {
            world.objects.remove(id);
            continue;
        }
        let Some(numbers) = stone.weapon.and_then(|weapon| weapons::numbers(world, weapon)) else {
            world.objects.remove(id);
            continue;
        };
        let stone = &mut world.stone[id];
        if stone.forgets.run_every(fx!(0.5)) {
            stone.hits.clear();
        }
        let turned = world.tick as i32 * (numbers.speed / fx!(10)).floor() / 6;
        let angle = Angle::degrees(turned % 360 + 360 * stone.number / stone.count.max(1));
        let position = goal + angle.direction() * numbers.area;
        world.place[id].position = position;
        let push = angle.direction() * numbers.push;
        let hit =
            Strike { weapon: stone.weapon, damage: numbers.damage, push, ..Strike::default() };
        for near in grid.touching(position, fx!(0.55)) {
            let stone = &mut world.stone[id];
            if !stone.hits.contains(&near.id) {
                stone.hits.push(near.id);
                mob::hit(world, near.id, hit);
            }
        }
    }
}

pub fn hunt(world: &mut World) {
    let Some(goal) = hero::position(world) else { return };
    let grid = Grid::new(world, goal);
    let seen = grid.in_view(goal);
    for id in world.bird.ids() {
        let weapon = world.bird[id].weapon;
        let Some(numbers) = weapon.and_then(|weapon| weapons::numbers(world, weapon)) else {
            world.objects.remove(id);
            continue;
        };
        let position = world.place[id].position;
        let bird = &mut world.bird[id];
        bird.rests.run();
        let is_there = |id: &EntityId| world.mob.get(*id).is_some_and(|mob| mob.left > 0);
        bird.target = bird.target.filter(is_there);
        if bird.target.is_none() && !bird.rests.is_running() && !seen.is_empty() {
            let choice = world.random.below(seen.len().min(12) as u32) as usize;
            bird.target = Some(seen[choice].id);
        }
        // Without anyone to hunt, it flies in a circle above the hero.
        let turn = world.tick as i32 * 2 + 137 * bird.number;
        let home = goal + Angle::degrees(turn % 360).direction() * fx!(1.8) + vec2!(0, 0.8);
        let aim = bird.target.map_or(home, |target| world.place[target].position);
        let way = aim - position;
        let speed = if bird.target.is_some() { numbers.speed } else { numbers.speed * fx!(0.6) };
        // It slows down close to its place, so that it does not tremble.
        let wanted = way.normalized_or(Vec2::ZERO) * speed.min(way.length() * fx!(6));
        bird.velocity += (wanted - bird.velocity) * fx!(0.25);
        let velocity = bird.velocity;
        world.place[id].position += velocity * STEP;
        let sprite = &mut world.sprite[id];
        sprite.flip = velocity.x < Fx::ZERO;
        sprite.order = layers::FLYING;
        if world.bird[id].target.is_some() && way.is_within(fx!(0.8), Vec2::ZERO) {
            let bird = &mut world.bird[id];
            bird.target = None;
            bird.rests.start(numbers.cooldown);
            let push = velocity.normalized_or(vec2!(1, 0)) * numbers.push;
            let hit = Strike { weapon, damage: numbers.damage, push, ..Strike::default() };
            for near in grid.touching(aim, numbers.area) {
                mob::hit(world, near.id, hit);
            }
            effects::puff(world, aim, Color::hex(0x4A5068), numbers.area * fx!(1.8));
            let sound = Sound { volume: fx!(0.25), vary: fx!(0.15), ..Sound::of("raven.wav") };
            world.sounds.play_at(sound, aim);
        }
        if weapons::is(world, weapon, crate::items::Item::HuginAndMunin) {
            collect(world, position);
        }
    }
}

/// The ravens of the evolution bring what glitters.
fn collect(world: &mut World, position: Vec2) {
    for (id, pickup) in world.pickup.iter_mut() {
        let is_glittering = matches!(pickup.kind, pickup::Kind::Gem | pickup::Kind::Gold);
        if is_glittering && world.place[id].position.is_within(fx!(1.8), position) {
            pickup.is_pulled = true;
        }
    }
}
