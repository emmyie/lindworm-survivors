//! How strong the hero is right now: the hero, the gifts from the shop and the charms
//! together.

use lindworm::prelude::*;

use crate::gifts::{self, percent};
use crate::items::{Item, Numbers};
use crate::{World, arsenal};

/// 1 is normal for everything that multiplies.
#[derive(Clone, Copy)]
pub struct Stats {
    pub might: Fx,
    /// Multiplies the time between two uses of a weapon.
    pub cooldown: Fx,
    pub area: Fx,
    /// Of what flies.
    pub flight: Fx,
    /// More arrows, axes and so on.
    pub amount: i32,
    pub pierce: i32,
    pub health: i32,
    /// Health per second.
    pub regen: Fx,
    pub armor: i32,
    /// Units per second.
    pub walk: Fx,
    /// Units.
    pub magnet: Fx,
    pub luck: Fx,
    pub growth: Fx,
    pub greed: Fx,
}

pub fn of(world: &World, hero: EntityId) -> Stats {
    let hero = &world.hero[hero];
    let gift = |gift: usize| hero.gifts.get(gift).copied().unwrap_or(0);
    let charm = |item: Item| arsenal::level(world, item);
    let one = Fx::ONE;
    let health = Fx::int(hero.max_health + 10 * gift(gifts::HEALTH));
    Stats {
        might: hero.might
            * (one + percent(5, gift(gifts::MIGHT)) + percent(10, charm(Item::Whetstone))),
        cooldown: hero.cooldown
            * (one - percent(3, gift(gifts::HASTE)) - percent(7, charm(Item::MoonDial))),
        area: hero.area * (one + percent(5, gift(gifts::AREA)) + percent(10, charm(Item::Amber))),
        flight: hero.flight * (one + percent(12, charm(Item::Feather))),
        amount: gift(gifts::AMOUNT) + charm(Item::TwinKnot),
        pierce: (charm(Item::Feather) + 1) / 2,
        health: (health * (one + percent(15, charm(Item::MeadHorn)))).floor(),
        regen: hero.regen
            + Fx::ratio(gift(gifts::REGEN), 10)
            + fx!(0.4) * Fx::int(charm(Item::Herbs)),
        armor: hero.armor + gift(gifts::ARMOR) + charm(Item::IronMail),
        walk: hero.speed * (one + percent(4, gift(gifts::WALK)) + percent(8, charm(Item::Boots))),
        magnet: fx!(1.7)
            * (one + percent(20, gift(gifts::MAGNET)) + percent(35, charm(Item::MagpiesEye))),
        luck: one + percent(10, gift(gifts::LUCK)) + percent(10, charm(Item::Clover)),
        growth: hero.growth
            * (one + percent(4, gift(gifts::GROWTH)) + percent(8, charm(Item::SkaldsTale))),
        greed: one + percent(10, gift(gifts::GREED)),
    }
}

impl Stats {
    /// The numbers of a weapon in the hands of this hero.
    pub fn apply(&self, item: Item, level: i32) -> Numbers {
        let numbers = item.numbers(level);
        // One that is always around has no more of anything.
        let has_count = !matches!(item, Item::Nettle | Item::WreathOfHel | Item::Tyrfing);
        Numbers {
            damage: numbers.damage * self.might,
            cooldown: numbers.cooldown * self.cooldown,
            count: numbers.count + if has_count { self.amount } else { 0 },
            area: numbers.area * self.area,
            speed: numbers.speed * self.flight,
            pierce: numbers.pierce + self.pierce,
            ..numbers
        }
    }
}
