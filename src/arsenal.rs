//! What the hero carries. Each weapon and charm is an object inside of the hero, so that
//! the editor shows its values.

use lindworm::prelude::*;

use crate::items::{Item, SLOTS};
use crate::{World, deeds, hero};

/// A weapon that the hero carries. Rules add it.
#[derive(Component)]
pub struct Weapon {
    #[hidden]
    pub item: Item,
    #[hidden]
    pub level: i32,
    /// Where it is in the row of weapons, from 0.
    #[hidden]
    pub slot: i32,
    /// Runs until it is ready again.
    #[hidden]
    pub loading: Timer,
    /// How many arrows, axes and so on are still to come from this use, and when.
    #[hidden]
    pub to_come: i32,
    #[hidden]
    pub next: Timer,
    /// How many arrows, axes and so on there were so far.
    #[hidden]
    pub turn: i32,
    /// The damage that it did in this run.
    #[hidden]
    pub done: i32,
}

/// A charm that the hero carries. Rules add it.
#[derive(Component)]
pub struct Charm {
    #[hidden]
    pub item: Item,
    #[hidden]
    pub level: i32,
    #[hidden]
    pub slot: i32,
}

/// All weapons, in the order they were found.
pub fn weapons(world: &World) -> Vec<EntityId> {
    let mut all = world.weapon.ids();
    all.sort_by_key(|id| world.weapon[*id].slot);
    all
}

pub fn charms(world: &World) -> Vec<EntityId> {
    let mut all = world.charm.ids();
    all.sort_by_key(|id| world.charm[*id].slot);
    all
}

/// The level of a weapon or charm, or 0 if the hero does not have it.
pub fn level(world: &World, item: Item) -> i32 {
    if item.is_weapon() {
        world.weapon.iter().find(|(_, weapon)| weapon.item == item).map_or(0, |(_, it)| it.level)
    } else {
        world.charm.iter().find(|(_, charm)| charm.item == item).map_or(0, |(_, it)| it.level)
    }
}

/// Adds an item, or raises its level.
pub fn give(world: &mut World, item: Item) {
    let Some(hero) = hero::find(world) else { return };
    let before = hero::most_health(world);
    let weapon = world.weapon.iter().find(|(_, weapon)| weapon.item == item).map(|(id, _)| id);
    let charm = world.charm.iter().find(|(_, charm)| charm.item == item).map(|(id, _)| id);
    if let Some(id) = weapon {
        let weapon = &mut world.weapon[id];
        weapon.level = (weapon.level + 1).min(item.most());
    } else if let Some(id) = charm {
        let charm = &mut world.charm[id];
        charm.level = (charm.level + 1).min(item.most());
    } else {
        let id = add_inside(world, hero, item);
        if item.is_weapon() {
            let slot = world.weapon.iter().count() as i32;
            world.weapon.set(id, Weapon { item, level: 1, slot, ..Weapon::default() });
        } else {
            let slot = world.charm.iter().count() as i32;
            world.charm.set(id, Charm { item, level: 1, slot });
        }
    }
    // More health is there at once.
    let more = hero::most_health(world) - before;
    hero::heal(world, Fx::int(more.max(0)));
    world.log.write(format!("{} is level {}", item.name(), level(world, item)));
}

fn add_inside(world: &mut World, hero: EntityId, item: Item) -> EntityId {
    let id = world.objects.add(item.name());
    if let Some(object) = world.objects.get_mut(id) {
        object.parent = Some(hero);
    }
    id
}

/// A weapon that can become its evolution now, because it is full and its charm is there.
pub fn ready_to_evolve(world: &World) -> Option<EntityId> {
    weapons(world).into_iter().find(|id| {
        let weapon = &world.weapon[*id];
        let has_pair = weapon.item.pair().is_some_and(|charm| level(world, charm) > 0);
        weapon.level >= weapon.item.most() && has_pair
    })
}

/// Turns a weapon into its evolution, and returns that.
pub fn evolve(world: &mut World, id: EntityId) -> Option<Item> {
    let weapon = &mut world.weapon[id];
    let evolved = weapon.item.evolution()?;
    let old = std::mem::take(weapon);
    *weapon = Weapon { item: evolved, level: 1, slot: old.slot, done: old.done, ..old };
    weapon.loading.stop();
    weapon.to_come = 0;
    // Stones, ravens and rings of the old one go. The evolution makes its own.
    let of_weapon = |owner: Option<EntityId>| owner == Some(id);
    let stones = world.stone.iter().filter(|(_, it)| of_weapon(it.weapon)).map(|(id, _)| id);
    let birds = world.bird.iter().filter(|(_, it)| of_weapon(it.weapon)).map(|(id, _)| id);
    let auras = world.aura.iter().filter(|(_, it)| of_weapon(it.weapon)).map(|(id, _)| id);
    let old: Vec<EntityId> = stones.chain(birds).chain(auras).collect();
    for id in old {
        world.objects.remove(id);
    }
    world.log.write(format!("Evolution: {}", evolved.name()));
    Some(evolved)
}

/// Whether the hero could take this item now, or its next level.
pub fn can_take(world: &World, item: Item) -> bool {
    let level = level(world, item);
    if level > 0 {
        return level < item.most();
    }
    if deeds::key_to(world, item).is_some() {
        return false;
    }
    if item.is_weapon() {
        let is_evolved = item.evolution().is_some_and(|evolved| self::level(world, evolved) > 0);
        !is_evolved && world.weapon.iter().count() < SLOTS
    } else {
        world.charm.iter().count() < SLOTS
    }
}
