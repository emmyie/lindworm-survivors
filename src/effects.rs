//! Things that are only to look at: smoke, rings and numbers. They live too shortly to be
//! worth a scene.

use lindworm::prelude::*;

use crate::{World, layers, settings};

/// More of them would only hide the game.
const MOST_NUMBERS: usize = 45;
const MOST_PUFFS: usize = 60;

/// Grows and fades until its lifetime is over.
#[derive(Component)]
pub struct Fading {
    /// Units per second.
    pub rises: Fx,
    /// How large it is in the end. With 0, it keeps its size.
    pub grows_to: Fx,
    /// Seconds from the start to the end.
    #[default(0.5)]
    pub seconds: Fx,
}

fn picture(world: &mut World, name: &str, position: Vec2, order: i32) -> EntityId {
    let id = world.objects.add(name);
    world.place.set(id, Place::at(position));
    let sprite = Sprite { picture: name.into(), order, ..Sprite::default() };
    world.sprite.set(id, sprite);
    id
}

/// A cloud where something was.
pub fn puff(world: &mut World, position: Vec2, color: Color, size: Fx) {
    let count = world.sprite.iter().filter(|(_, it)| it.picture.0 == "puff.png").count();
    if count >= MOST_PUFFS {
        return;
    }
    let id = picture(world, "puff.png", position, layers::EFFECT);
    world.sprite[id].size = Vec2::new(size, size);
    world.sprite[id].color = color;
    world.animation.set(id, Animation::of("vanish"));
    world.lifetime.set(id, Lifetime::of(Fx::ZERO));
}

/// A circle that grows to `radius`.
pub fn ring(world: &mut World, position: Vec2, radius: Fx, color: Color) {
    let id = picture(world, "ring.png", position, layers::EFFECT);
    world.sprite[id].size = vec2!(1, 1);
    world.sprite[id].color = color;
    let seconds = fx!(0.4);
    world.fading.set(id, Fading { grows_to: radius * fx!(2), seconds, ..Fading::default() });
    world.lifetime.set(id, Lifetime::of(seconds));
}

/// An animation that plays once, such as a flash of lightning.
pub fn play(world: &mut World, scene: &str, position: Vec2, scale: Fx) -> EntityId {
    let id = world.add_scene(scene, position);
    world.place[id].scale = Vec2::new(scale, scale);
    id
}

/// How much damage something did.
pub fn number(world: &mut World, position: Vec2, damage: i32, is_lucky: bool) {
    if !settings::shows_numbers(world) || world.fading.iter().count() >= MOST_NUMBERS {
        return;
    }
    let mut scatter = || world.random.between(fx!(-0.35), fx!(0.35));
    let place = position + Vec2::new(scatter(), scatter() + fx!(0.5));
    let id = world.objects.add("Number");
    world.place.set(id, Place::at(place));
    let color = if is_lucky { Color::hex(0xFFD766) } else { Color::hex(0xF0F0F0) };
    let size = if is_lucky { fx!(0.625) } else { fx!(0.46875) };
    let text = damage.to_string();
    world.text.set(id, Text { text, size, color, order: layers::NUMBER, ..Text::default() });
    let seconds = fx!(0.5);
    world.fading.set(id, Fading { rises: fx!(1.6), seconds, ..Fading::default() });
    world.lifetime.set(id, Lifetime::of(seconds));
}

pub fn fade(world: &mut World) {
    for (id, fading) in world.fading.iter() {
        let Some(lifetime) = world.lifetime.get(id) else { continue };
        let left = (lifetime.seconds.left() / fading.seconds).min(Fx::ONE);
        world.place[id].position.y += fading.rises * STEP;
        if let Some(sprite) = world.sprite.get_mut(id) {
            if fading.grows_to > Fx::ZERO {
                // Quickly at first, and slower later.
                let size = fading.grows_to * (Fx::ONE - left * left);
                sprite.size = Vec2::new(size, size);
            }
            sprite.color = sprite.color.with_opacity(left);
        }
        // Texts stay solid: see-through letters are drawn from many more pieces.
    }
}
