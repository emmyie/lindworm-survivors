//! The ground, and what stands on it. Both go on without end: they are added around the
//! view and removed behind it. What stands where only depends on the place, so that the
//! hero finds the same tree again.

use lindworm::prelude::*;

use crate::{World, hero, layers, mob, stage};

/// The ground of a level. It is placed again and again, side by side.
#[derive(Component)]
pub struct Ground {
    /// One tile: an object with a sprite.
    pub tile: SceneFile,
    /// Width and height of a tile, in units.
    #[default(32)]
    #[range(4..=64)]
    pub size: i32,
}

/// The upper and the lower end of a level that has one. Its pieces are placed side by side.
#[derive(Component)]
pub struct Wall {
    pub scene: SceneFile,
    /// The width of a piece, in units.
    #[default(6)]
    #[range(1..=64)]
    pub size: i32,
}

/// Something that stands around in a level, such as a tree. A level has several.
#[derive(Component)]
pub struct Decor {
    pub scene: SceneFile,
    /// How many there are on every 100 places.
    #[default(10)]
    #[range(0..=100)]
    pub chance: i32,
}

/// Rules add this to all that they placed, to find it again.
#[derive(Component)]
pub struct Placed {
    #[hidden]
    pub column: i32,
    #[hidden]
    pub row: i32,
    #[hidden]
    pub is_tile: bool,
}

/// One piece of a wall.
#[derive(Component)]
pub struct Piece {
    #[hidden]
    pub column: i32,
    #[hidden]
    pub is_upper: bool,
}

/// Nobody can walk through it, except for those that fly.
#[derive(Component)]
pub struct Solid {
    #[default(0.5)]
    #[range(0.1..=5)]
    pub radius: Fx,
    /// The middle of what is solid, seen from the middle of the object.
    pub at: Vec2,
}

/// Lanterns that stand somewhere in the way, again and again.
#[derive(Component)]
pub struct Lanterns {
    pub scene: SceneFile,
    /// Seconds between two of them.
    #[default(14)]
    #[range(1..=100)]
    pub every: Fx,
    #[hidden]
    pub next: Timer,
}

/// The side of a place for something that stands around, in units.
const PLACE: i32 = 5;

pub fn lay(world: &mut World) {
    let view = stage::view(world);
    for ground in world.ground.ids() {
        let Ground { tile, size } = world.ground[ground].clone();
        let there = places(world, true, view, vec2!(40, 32) + half(size));
        for (column, row) in around(view, size, vec2!(27, 14)) {
            if there.contains(&(column, row)) {
                continue;
            }
            let position = Vec2::new(Fx::int(column * size), Fx::int(row * size)) + half(size);
            let id = world.add_scene(tile.clone(), position);
            world.sprite[id].order = layers::GROUND;
            world.placed.set(id, Placed { column, row, is_tile: true });
        }
    }
    let decor: Vec<Decor> = world.decor.iter().map(|(_, decor)| decor.clone()).collect();
    if decor.is_empty() {
        return;
    }
    let there = places(world, false, view, vec2!(36, 24));
    for (column, row) in around(view, PLACE, vec2!(29, 17)) {
        if !there.contains(&(column, row)) {
            plant(world, &decor, column, row);
        }
    }
}

/// Adds the pieces of the walls that can be seen, and removes the others.
pub fn wall(world: &mut World) {
    let view = stage::view(world);
    let room = stage::room(world).y;
    for wall in world.wall.ids() {
        let Wall { scene, size } = world.wall[wall].clone();
        let mut there = Vec::new();
        for (id, piece) in world.piece.iter() {
            if (world.place[id].position.x - view.x).abs() > fx!(34) {
                world.objects.remove(id);
            } else {
                there.push((piece.column, piece.is_upper));
            }
        }
        let first = (view.x - fx!(26)).floor().div_euclid(size);
        let last = (view.x + fx!(26)).floor().div_euclid(size);
        for (column, is_upper) in (first..=last).flat_map(|it| [(it, true), (it, false)]) {
            if there.contains(&(column, is_upper)) {
                continue;
            }
            let id = world.add_scene(scene.clone(), Vec2::ZERO);
            let half = world.sprite[id].size.y * fx!(0.5);
            // The feet of whoever stands at the lower one can still be seen.
            let y = if is_upper { room + half - fx!(0.6) } else { -room - half - fx!(0.7) };
            let x = Fx::int(column * size) + Fx::ratio(size, 2);
            world.place[id].position = Vec2::new(x, y);
            world.sprite[id].order = if is_upper { layers::FLOOR + 50 } else { 450 };
            world.piece.set(id, Piece { column, is_upper });
        }
    }
}

fn half(size: i32) -> Vec2 {
    Vec2::new(Fx::ratio(size, 2), Fx::ratio(size, 2))
}

/// The columns and rows that are at most `reach` away from the view.
fn around(view: Vec2, size: i32, reach: Vec2) -> Vec<(i32, i32)> {
    let number = |value: Fx| value.floor().div_euclid(size);
    let columns = number(view.x - reach.x)..=number(view.x + reach.x);
    let rows = number(view.y - reach.y)..=number(view.y + reach.y);
    columns.flat_map(|column| rows.clone().map(move |row| (column, row))).collect()
}

/// Removes what is further away than `most`, and returns the places of the rest.
fn places(world: &mut World, is_tile: bool, view: Vec2, most: Vec2) -> Vec<(i32, i32)> {
    let mut there = Vec::new();
    for (id, placed) in world.placed.iter().filter(|(_, placed)| placed.is_tile == is_tile) {
        let way = world.place[id].position - view;
        if way.x.abs() > most.x || way.y.abs() > most.y {
            world.objects.remove(id);
        } else {
            there.push((placed.column, placed.row));
        }
    }
    there
}

/// A number that only depends on the place.
fn chance(column: i32, row: i32, salt: u32) -> u32 {
    let mut value = (column as u32).wrapping_mul(0x9E37_79B1);
    value ^= (row as u32).wrapping_mul(0x85EB_CA77);
    value ^= salt.wrapping_mul(0xC2B2_AE3D);
    value ^= value >> 15;
    value = value.wrapping_mul(0x2C1B_3C6D);
    value ^= value >> 12;
    value = value.wrapping_mul(0x297A_2D39);
    value ^ (value >> 15)
}

fn plant(world: &mut World, decor: &[Decor], column: i32, row: i32) {
    let mut wanted = (chance(column, row, 1) % 100) as i32;
    let mut scene = None;
    for decor in decor {
        if wanted < decor.chance {
            scene = Some(&decor.scene);
            break;
        }
        wanted -= decor.chance;
    }
    // The hero needs room to begin.
    let is_start = column.abs() <= 1 && row.abs() <= 1;
    let Some(scene) = scene.filter(|_| !is_start) else { return };
    let offset = |salt: u32| Fx::ratio((chance(column, row, salt) % 100) as i32, 25);
    let corner = Vec2::new(Fx::int(column * PLACE), Fx::int(row * PLACE));
    let position = corner + Vec2::new(offset(2), offset(3)) + vec2!(0.5, 0.5);
    if stage::keep_inside(world, position, fx!(1)) != position {
        return;
    }
    let id = world.add_scene(scene.clone(), position);
    let is_flipped = chance(column, row, 4).is_multiple_of(2);
    if let Some(sprite) = world.sprite.get_mut(id) {
        sprite.flip = is_flipped;
        // One that has an order of its own lies flat on the ground.
        if sprite.order == 0 {
            let feet = position.y - sprite.size.y * fx!(0.42);
            // Set again in every tick, as the view moves.
            sprite.order = layers::standing(feet, position.y);
        }
    }
    world.placed.set(id, Placed { column, row, is_tile: false });
}

/// Whoever is lower in the view is in front. What hides the hero can be seen through.
pub fn show(world: &mut World) {
    let view = stage::view(world).y;
    let hero = hero::position(world);
    for (id, placed) in world.placed.iter() {
        let Some(sprite) = world.sprite.get_mut(id) else { continue };
        if !placed.is_tile && sprite.order > layers::FLOOR {
            let feet = world.place[id].position.y - sprite.size.y * fx!(0.42);
            sprite.order = layers::standing(feet, view);
            let hides = hero.is_some_and(|hero| {
                let way = hero - world.place[id].position;
                let half = sprite.size * fx!(0.5);
                way.x.abs() < half.x && way.y < half.y && hero.y > feet + fx!(0.4)
            });
            let wanted = if hides && sprite.size.y > fx!(3) { fx!(0.45) } else { Fx::ONE };
            sprite.color = Color::WHITE.with_opacity(wanted);
        }
    }
}

/// The middle and the size of everything solid.
pub fn solids(world: &World) -> Vec<(Vec2, Fx)> {
    let place =
        |(id, solid): (EntityId, &Solid)| (world.place[id].position + solid.at, solid.radius);
    world.solid.iter().map(place).collect()
}

/// The closest place at which a circle does not touch anything solid.
pub fn push_out(solids: &[(Vec2, Fx)], position: Vec2, radius: Fx) -> Vec2 {
    let mut position = position;
    for (middle, size) in solids {
        let way = position - *middle;
        let least = *size + radius;
        // Most are far away, and this is the quickest way to know.
        if way.x.abs() < least && way.y.abs() < least && way.is_within(least, Vec2::ZERO) {
            position = *middle + way.normalized_or(vec2!(0, 1)) * least;
        }
    }
    position
}

pub fn light(world: &mut World) {
    for id in world.lanterns.ids() {
        let lanterns = &mut world.lanterns[id];
        let is_time = lanterns.next.run_every(lanterns.every);
        let scene = lanterns.scene.clone();
        let there = world.mob.iter().filter(|(_, mob)| mob.is_harmless()).count();
        if !is_time || there >= 5 || stage::is_won(world) {
            continue;
        }
        let view = stage::view(world);
        let position = stage::around_view(world, view);
        if stage::keep_inside(world, position, fx!(1)) == position {
            mob::add(world, &scene, position, Fx::ONE);
        }
    }
}
