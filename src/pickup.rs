//! What lies on the ground: experience, gold, food, runes and chests.

use lindworm::prelude::*;

use crate::{World, chest, effects, hero, layers, mob, prop, settings, stage, stats};

#[derive(Choice, Default, Debug)]
pub enum Kind {
    #[default]
    Gem,
    Gold,
    /// Heals.
    Food,
    /// Pulls in all gems.
    Magnet,
    /// Freezes all mobs.
    Frost,
    /// Hurts all mobs in view.
    Thunder,
    Chest,
}

/// Lies there until the hero comes close.
#[derive(Component)]
pub struct Pickup {
    pub kind: Kind,
    /// Experience, gold or health.
    #[default(1)]
    pub worth: i32,
    /// It flies to the hero.
    #[hidden]
    pub is_pulled: bool,
    /// Units per second.
    #[hidden]
    pub speed: Fx,
}

/// With more gems than this, a new one takes over what the furthest one is worth.
const MOST_GEMS: usize = 220;
/// Closer than this, the hero has it.
const REACH: Fx = fx!(0.6);

pub fn leave(world: &mut World, scene: &str, position: Vec2, worth: i32) -> EntityId {
    // Whoever flies can fall above a stone, and nobody could reach into it.
    let position = prop::push_out(&prop::solids(world), position, fx!(0.3));
    let position = stage::keep_inside(world, position, fx!(0.5));
    let id = world.add_scene(scene, position);
    world.pickup[id].worth = worth;
    id
}

pub fn leave_gem(world: &mut World, position: Vec2, xp: i32) {
    if xp <= 0 {
        return;
    }
    let (more, is_pulled) = make_room(world);
    let worth = xp + more;
    let id = leave(world, "pickups/gem", position, worth);
    world.pickup[id].is_pulled = is_pulled;
    world.sprite[id].frame = gem_frame(worth);
    if world.random.below(100) < 5 {
        let near = position + vec2!(0.5, 0.2);
        leave(world, "pickups/coin", near, 1);
    }
}

/// With too many gems, the one furthest away goes. Returns what it was worth, for the new
/// one, and whether it was flying to the hero: whoever is defeated always leaves something,
/// and nothing is lost far behind.
fn make_room(world: &mut World) -> (i32, bool) {
    // One without worth is gone already, but still there until the end of the system.
    let is_gem = |(_, it): &(EntityId, &Pickup)| it.kind == Kind::Gem && it.worth > 0;
    if world.pickup.iter().filter(is_gem).count() < MOST_GEMS {
        return (0, false);
    }
    let goal = hero::position(world).unwrap_or_default();
    let gems = world.pickup.iter().filter(is_gem).map(|(id, _)| id);
    let far = gems.max_by_key(|id| (world.place[*id].position - goal).length_squared());
    let Some(far) = far else { return (0, false) };
    world.objects.remove(far);
    let far = &mut world.pickup[far];
    (std::mem::take(&mut far.worth), far.is_pulled)
}

fn gem_frame(worth: i32) -> i32 {
    match worth {
        ..=2 => 0,
        3..=9 => 1,
        10..=49 => 2,
        _ => 3,
    }
}

pub fn leave_chest(world: &mut World, position: Vec2, xp: i32) {
    leave(world, "pickups/chest", position, 1);
    leave_gem(world, position + vec2!(0.8, 0), xp);
}

/// What a lantern holds.
pub fn leave_treasure(world: &mut World, position: Vec2) {
    let (scene, worth) = match world.random.below(100) {
        0..38 => ("pickups/coin", 5),
        38..56 => ("pickups/purse", 25),
        56..78 => ("pickups/food", 35),
        78..87 => ("pickups/magnet", 1),
        87..94 => ("pickups/frost", 1),
        _ => ("pickups/thunder", 1),
    };
    leave(world, scene, position, worth);
}

/// All experience and gold comes to the hero.
pub fn pull_all(world: &mut World) {
    for (_, pickup) in world.pickup.iter_mut() {
        pickup.is_pulled |= matches!(pickup.kind, Kind::Gem | Kind::Gold);
    }
}

pub fn update(world: &mut World) {
    let Some(hero) = hero::find(world) else { return };
    let goal = world.place[hero].position;
    let magnet = stats::of(world, hero).magnet;
    for id in world.pickup.ids() {
        let position = world.place[id].position;
        let pickup = &mut world.pickup[id];
        let kind = pickup.kind;
        if kind == Kind::Chest {
            if position.is_within(fx!(1), goal) {
                world.objects.remove(id);
                chest::open(world);
            }
            continue;
        }
        pickup.is_pulled |= position.is_within(magnet, goal);
        if !pickup.is_pulled {
            continue;
        }
        pickup.speed = (pickup.speed + fx!(34) * STEP).min(fx!(24));
        let way = goal - position;
        if way.is_within(REACH, Vec2::ZERO) {
            let worth = pickup.worth;
            world.objects.remove(id);
            take(world, hero, kind, worth);
        } else {
            let step = (pickup.speed * STEP).min(way.length());
            world.place[id].position += way.normalized_or(Vec2::ZERO) * step;
        }
    }
}

fn take(world: &mut World, hero: EntityId, kind: Kind, worth: i32) {
    let position = world.place[hero].position;
    let quiet = |file: &str| Sound { volume: fx!(0.4), vary: fx!(0.08), ..Sound::of(file) };
    match kind {
        Kind::Gem => {
            hero::learn(world, worth);
            world.sounds.play(quiet("gem.wav"));
        }
        Kind::Gold => {
            hero::earn(world, worth);
            world.sounds.play(quiet("coin.wav"));
        }
        Kind::Food if hero::eat(world, worth) => {
            effects::ring(world, position, fx!(1.5), Color::hex(0x9BE08A));
            world.sounds.play("eat.wav");
        }
        Kind::Food => world.sounds.play(quiet("deny.wav")),
        Kind::Magnet => {
            pull_all(world);
            world.sounds.play("magnet.wav");
        }
        Kind::Frost => {
            for (_, mob) in world.mob.iter_mut() {
                if !mob.is_harmless() && mob.weight > Fx::ZERO {
                    mob.frozen.start(fx!(6));
                }
            }
            effects::ring(world, position, fx!(18), Color::hex(0x8FC4FF));
            world.sounds.play("freeze.wav");
        }
        Kind::Thunder => {
            let damage = Fx::int(200 + 12 * (stage::seconds(world) / 10));
            mob::clear(world, position, fx!(20), damage);
            effects::ring(world, position, fx!(20), Color::hex(0xFFE27A));
            world.shake_camera(fx!(0.5) * settings::shake(world));
            world.sounds.play("blast.wav");
        }
        Kind::Chest => {}
    }
}

/// Things on the ground are below everyone, except for those that fly to the hero.
pub fn show(world: &mut World) {
    for (id, pickup) in world.pickup.iter() {
        let order = if pickup.is_pulled { layers::FLYING } else { layers::PICKUP };
        world.sprite[id].order = order;
    }
}
