//! Snow, fireflies and dust that drift through the view.

use lindworm::prelude::*;

use crate::{World, stage};

/// What drifts through the air of a level.
#[derive(Component)]
pub struct Weather {
    /// One flake: an object with a sprite.
    pub flake: SceneFile,
    #[default(30)]
    #[range(0..=80)]
    pub count: i32,
    /// Units per second.
    pub wind: Vec2,
    /// How far each of them swings to both sides, in units per second.
    pub swing: Fx,
}

#[derive(Component)]
pub struct Flake {
    #[hidden]
    pub velocity: Vec2,
    #[hidden]
    pub swing: Fx,
    /// Different for each, so that they do not swing together.
    #[hidden]
    pub luck: i32,
}

/// Half of the part of the world in which there are flakes.
const HALF: Vec2 = vec2!(22, 13);

pub fn drift(world: &mut World) {
    let view = stage::view(world);
    let Some(weather) = world.weather.iter().next().map(|(_, weather)| weather.clone()) else {
        return;
    };
    let there = world.flake.iter().count() as i32;
    for _ in there..weather.count {
        let x = world.random.between(-HALF.x, HALF.x);
        let y = world.random.between(-HALF.y, HALF.y);
        add(world, &weather, view + Vec2::new(x, y));
    }
    let tick = world.tick as i32;
    for id in world.flake.ids() {
        let flake = &world.flake[id];
        let wave = Angle::degrees((tick * 2 + flake.luck) % 360).sin();
        let velocity = flake.velocity + Vec2::new(wave * flake.swing, Fx::ZERO);
        let place = &mut world.place[id];
        place.position += velocity * STEP;
        let way = place.position - view;
        if way.x.abs() > HALF.x || way.y.abs() > HALF.y {
            // A new one comes in on the other side. The old one cannot jump there, because
            // the picture between two ticks would show it on its way.
            let turn = |value: Fx, half: Fx| {
                if value.abs() > half { -value.clamp(-half, half) * fx!(0.98) } else { value }
            };
            let start = Vec2::new(turn(way.x, HALF.x), turn(way.y, HALF.y));
            world.objects.remove(id);
            add(world, &weather, view + start);
        }
    }
}

fn add(world: &mut World, weather: &Weather, position: Vec2) {
    let id = world.add_scene(weather.flake.clone(), position);
    let speed = world.random.between(fx!(0.6), fx!(1.3));
    let luck = world.random.below(360) as i32;
    let swing = weather.swing * speed;
    world.flake.set(id, Flake { velocity: weather.wind * speed, swing, luck });
    world.place[id].scale = Vec2::new(speed, speed);
}
