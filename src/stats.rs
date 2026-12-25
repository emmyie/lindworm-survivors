//! How strong the hero is right now: the hero, the gifts from the shop, the charms, the
//! relics, rage and the tier together.

use lindworm::prelude::*;

use crate::gifts::{self, percent};
use crate::items::{Item, Numbers};
use crate::{World, arsenal, game, level_up, rage, relics};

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
    /// How likely a hit is a lucky one, and how much more it hurts.
    pub lucky_part: Fx,
    pub lucky_times: Fx,
    pub growth: Fx,
    pub greed: Fx,
}

pub fn of(world: &World, hero: EntityId) -> Stats {
    let hero = &world.hero[hero];
    let gift = |gift: usize| hero.gifts.get(gift).copied().unwrap_or(0);
    let charm = |item: Item| arsenal::level(world, item);
    // What a relic adds, or takes away with a number below 0, in percent.
    let relic = |relic: usize, count: i32| percent(count, i32::from(relics::has(hero, relic)));
    let raging = |times: Fx| if hero.raging.is_running() { times } else { Fx::ONE };
    let tier = game::tier(world);
    let one = Fx::ONE;
    let luck = one
        + percent(10, gift(gifts::LUCK))
        + percent(10, charm(Item::Clover))
        + relic(relics::LOKIS_DICE, 60);
    let regen =
        hero.regen + Fx::ratio(gift(gifts::REGEN), 10) + fx!(0.4) * Fx::int(charm(Item::Herbs));
    let health = Fx::int(hero.max_health + 10 * gift(gifts::HEALTH) + level_up::VIGOR * hero.vigor);
    Stats {
        might: hero.might
            * (one + percent(5, gift(gifts::MIGHT)) + percent(10, charm(Item::Whetstone)))
            * (one
                + relic(relics::GLASS_EYE, 30)
                + relic(relics::SLEIPNIRS_SHOE, -8)
                + relic(relics::GUNGNIRS_TIP, -10)
                + relic(relics::RAVEN_BANNER, -12))
            * (one + percent(level_up::STRENGTH, hero.strength))
            * raging(rage::MIGHT),
        cooldown: hero.cooldown
            * (one - percent(3, gift(gifts::HASTE)) - percent(7, charm(Item::MoonDial)))
            * (one + relic(relics::FROST_HEART, -18) + relic(relics::FENRIRS_CHAIN, 8))
            * raging(rage::COOLDOWN),
        area: hero.area
            * (one + percent(5, gift(gifts::AREA)) + percent(10, charm(Item::Amber)))
            * (one + relic(relics::ODINS_EYE, -10) + relic(relics::FENRIRS_CHAIN, 25)),
        flight: hero.flight * (one + percent(12, charm(Item::Feather))),
        amount: gift(gifts::AMOUNT)
            + charm(Item::TwinKnot)
            + i32::from(relics::has(hero, relics::RAVEN_BANNER)),
        pierce: (charm(Item::Feather) + 1) / 2
            + 2 * i32::from(relics::has(hero, relics::GUNGNIRS_TIP)),
        health: (health
            * (one + percent(15, charm(Item::MeadHorn)))
            * (one
                + relic(relics::GLASS_EYE, -20)
                + relic(relics::GIANTS_BELT, 40)
                + relic(relics::LOKIS_DICE, -15)))
        .floor(),
        regen: if relics::has(hero, relics::FROST_HEART) { Fx::ZERO } else { regen },
        armor: hero.armor + gift(gifts::ARMOR) + charm(Item::IronMail)
            - 2 * i32::from(relics::has(hero, relics::FAFNIRS_GOLD))
            - i32::from(relics::has(hero, relics::BEAR_SKIN)),
        walk: hero.speed
            * (one + percent(4, gift(gifts::WALK)) + percent(8, charm(Item::Boots)))
            * (one + relic(relics::GIANTS_BELT, -8) + relic(relics::SLEIPNIRS_SHOE, 18))
            * raging(rage::WALK),
        magnet: fx!(1.7)
            * (one + percent(20, gift(gifts::MAGNET)) + percent(35, charm(Item::MagpiesEye)))
            * raging(rage::MAGNET),
        luck,
        lucky_part: fx!(0.05) * luck + percent(4, charm(Item::WolfsTooth)),
        lucky_times: fx!(2) + percent(15, charm(Item::WolfsTooth)),
        growth: hero.growth
            * (one + percent(4, gift(gifts::GROWTH)) + percent(8, charm(Item::SkaldsTale)))
            * (one + relic(relics::ODINS_EYE, 25) + percent(10, tier)),
        greed: (one + percent(10, gift(gifts::GREED)))
            * (one + relic(relics::FAFNIRS_GOLD, 100))
            * game::pay(tier),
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
