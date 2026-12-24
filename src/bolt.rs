//! What mobs shoot at the hero.

use lindworm::prelude::*;

use crate::{World, hero, stage};

#[derive(Component)]
pub struct Bolt {
    #[default(8)]
    pub damage: i32,
    /// Units per second.
    #[default(6)]
    #[range(1..=20)]
    pub speed: Fx,
    #[default(0.3)]
    #[range(0.1..=2)]
    pub radius: Fx,
    /// Degrees per second. With 0, it looks to where it flies.
    pub spin: i32,
    #[hidden]
    pub velocity: Vec2,
}

pub fn add(world: &mut World, scene: &SceneFile, position: Vec2, way: Vec2) {
    let id = world.add_scene(scene.clone(), position);
    let bolt = &mut world.bolt[id];
    bolt.velocity = way * bolt.speed;
    if bolt.spin == 0 {
        world.place[id].angle = way.angle();
    }
}

pub fn fly(world: &mut World) {
    let Some(goal) = hero::position(world) else { return };
    let more = stage::damage(world);
    for id in world.bolt.ids() {
        let bolt = &world.bolt[id];
        let (radius, damage) = (bolt.radius, Fx::int(bolt.damage) * more);
        let place = &mut world.place[id];
        place.position += bolt.velocity * STEP;
        place.angle += Angle::degrees(bolt.spin / 60);
        if place.position.is_within(radius + hero::RADIUS * fx!(0.8), goal) {
            hero::hurt(world, damage.floor());
            world.objects.remove(id);
        }
    }
}
