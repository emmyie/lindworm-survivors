//! Ghost fire that breaks out of the ground in Helheim. It shows where before it does, and
//! it burns everyone: whoever leads mobs into it is rid of them.

use lindworm::prelude::*;

use crate::mob::Strike;
use crate::{World, effects, grid::Grid, hero, layers, mob, stage};

/// A level that has it.
#[derive(Component)]
pub struct Geysers {
    pub scene: SceneFile,
    /// Seconds between two of them.
    #[default(5)]
    #[range(0.5..=60)]
    pub every: Fx,
    /// The second in which it begins.
    pub from: i32,
    #[hidden]
    pub next: Timer,
}

/// One place where it breaks out.
#[derive(Component)]
pub struct Geyser {
    #[default(1.9)]
    #[range(0.5..=6)]
    pub radius: Fx,
    /// Before the level makes it stronger.
    #[default(12)]
    pub damage: i32,
    /// Seconds until it breaks out.
    #[default(1.4)]
    #[range(0.2..=10)]
    pub warns: Fx,
    #[hidden]
    pub waits: Timer,
}

/// Parts of the health that mobs lose. Bosses are not hurt.
const BURNS: Fx = fx!(0.6);

pub fn update(world: &mut World) {
    let Some(goal) = hero::position(world) else { return };
    let now = stage::seconds(world);
    for id in world.geysers.ids() {
        let geysers = &mut world.geysers[id];
        if now < geysers.from || !geysers.next.run_every(geysers.every) {
            continue;
        }
        let scene = geysers.scene.clone();
        if !stage::is_won(world) {
            call(world, &scene, goal, 1);
        }
    }
    let mut ready = Vec::new();
    for (id, geyser) in world.geyser.iter_mut() {
        let is_ready = geyser.waits.run();
        let part = Fx::ONE - geyser.waits.left() / geyser.warns;
        // It gets brighter until it breaks out.
        let sprite = &mut world.sprite[id];
        sprite.color = sprite.color.with_opacity(fx!(0.25) + part * fx!(0.6));
        if is_ready {
            ready.push(id);
        }
    }
    for id in ready {
        break_out(world, id, goal);
    }
}

/// Marks a place below the hero, and others around it.
pub fn call(world: &mut World, scene: &SceneFile, goal: Vec2, count: i32) {
    let first = world.random.below(360) as i32;
    for number in 0..count {
        let way = Angle::degrees(first + 360 * number / count).direction();
        let far = if number == 0 { fx!(0.5) } else { fx!(4.6) };
        let position = stage::keep_inside(world, goal + way * far, fx!(1));
        let id = world.add_scene(scene.clone(), position);
        let geyser = &mut world.geyser[id];
        geyser.waits.start(geyser.warns);
        let size = geyser.radius * fx!(2);
        world.sprite[id].size = Vec2::new(size, size);
        world.sprite[id].order = layers::FLOOR + 10;
    }
}

fn break_out(world: &mut World, id: EntityId, goal: Vec2) {
    let position = world.place[id].position;
    let (radius, damage) = (world.geyser[id].radius, world.geyser[id].damage);
    world.objects.remove(id);
    effects::play(world, "shots/geyser_fire", position, radius);
    effects::ring(world, position, radius, Color::hex(0x9FF0C8));
    world.sounds.play_at(Sound { vary: fx!(0.08), ..Sound::of("geyser.wav") }, position);
    if position.is_within(radius + hero::RADIUS * fx!(0.5), goal) {
        let more = stage::damage(world);
        hero::hurt(world, (Fx::int(damage) * more).floor());
    }
    let grid = Grid::new(world, goal);
    for near in grid.touching(position, radius) {
        if !near.is_enemy || world.boss.has(near.id) || world.mob[near.id].part_of.is_some() {
            continue;
        }
        let damage = mob::part_of_health(world, near.id, BURNS);
        mob::hit(world, near.id, Strike { damage, ..Strike::default() });
    }
}
