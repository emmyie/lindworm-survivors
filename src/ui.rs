//! Small helpers to put texts, pictures and panels on the screen.
//!
//! Menus and the display of a run are inside of the camera, so that they stay where they
//! are on the screen. The camera belongs to the main scene, and what is inside of it is
//! not removed when the level changes. So [`clear`] does that.

use lindworm::prelude::*;

use crate::World;

pub const TEXT: Color = Color::hex(0xE4E0D2);
pub const FAINT: Color = Color::hex(0x9A97A6);
pub const GOLD: Color = Color::hex(0xF2C860);
pub const GOOD: Color = Color::hex(0x9BD88A);
pub const BAD: Color = Color::hex(0xE07A6A);
pub const PANEL: Color = Color::hex(0x1B1B28);
pub const CHOSEN: Color = Color::hex(0x34304A);
pub const LINE: Color = Color::hex(0x3E3B52);

pub fn camera(world: &World) -> Option<EntityId> {
    world.camera.iter().next().map(|(id, _)| id)
}

/// Adds a scene that stays where it is on the screen.
pub fn open(world: &mut World, scene: &str) -> EntityId {
    let camera = camera(world);
    let id = world.add_scene(scene, Vec2::ZERO);
    if let Some(object) = world.objects.get_mut(id) {
        object.parent = camera;
    }
    id
}

/// Removes every menu and the display of the run.
pub fn clear(world: &mut World) {
    let ids = world.menu.ids().into_iter().chain(world.hud.ids());
    let ids: Vec<EntityId> = ids.collect();
    ids.into_iter().for_each(|id| world.objects.remove(id));
}

fn inside(world: &mut World, parent: EntityId, name: &str, position: Vec2) -> EntityId {
    let id = world.objects.add(name);
    if let Some(object) = world.objects.get_mut(id) {
        object.parent = Some(parent);
    }
    world.place.set(id, Place::at(position));
    id
}

/// How a text looks.
#[derive(Clone, Copy)]
pub struct Pen {
    pub size: Fx,
    pub color: Color,
    /// -1 for the left end at the place, 0 for the middle, 1 for the right end.
    pub side: i32,
    pub order: i32,
}

pub fn text(
    world: &mut World,
    parent: EntityId,
    position: Vec2,
    pen: Pen,
    words: &str,
) -> EntityId {
    let id = inside(world, parent, "Text", position);
    let mut text = Text { text: words.to_owned(), ..Text::default() };
    (text.size, text.color, text.order) = (pen.size, pen.color, pen.order);
    text.align = match pen.side {
        ..0 => lindworm::Align::Left,
        0 => lindworm::Align::Center,
        _ => lindworm::Align::Right,
    };
    world.text.set(id, text);
    id
}

pub fn icon(
    world: &mut World,
    parent: EntityId,
    (position, size): (Vec2, Vec2),
    (picture, frame): (&str, i32),
    order: i32,
) -> EntityId {
    let id = inside(world, parent, "Icon", position);
    let sprite = Sprite { picture: picture.into(), size, frame, order, ..Sprite::default() };
    world.sprite.set(id, sprite);
    id
}

pub fn panel(
    world: &mut World,
    parent: EntityId,
    (position, size): (Vec2, Vec2),
    color: Color,
    order: i32,
) -> EntityId {
    let id = inside(world, parent, "Panel", position);
    let shape =
        Shape { size, color, border: fx!(0.0625), border_color: LINE, order, ..Shape::default() };
    world.shape.set(id, shape);
    id
}

/// Breaks a text into lines of at most this many letters.
pub fn wrap(words: &str, letters: usize) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in words.split_whitespace() {
        let last = lines.len() - 1;
        let length = lines[last].chars().count();
        if length == 0 {
            lines[last].push_str(word);
        } else if length + 1 + word.chars().count() <= letters {
            lines[last].push(' ');
            lines[last].push_str(word);
        } else {
            lines.push(word.to_owned());
        }
    }
    lines
}

/// Seconds as minutes and seconds, such as 4:05.
pub fn time(seconds: i32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}
