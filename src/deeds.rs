//! Deeds: goals over all runs. Each pays gold once, and some open a charm.

use crate::hero::{HEROES, Hero};
use crate::items::{Item, SLOTS};
use crate::{World, game, hero, save, stage};

/// What has to be done.
pub enum Goal {
    /// Defeat this many in one run.
    Kills(i32),
    /// Defeat this many in all runs together.
    AllKills(i32),
    Level(i32),
    /// Evolve this many weapons in one run.
    Evolved(i32),
    /// Every slot for weapons and charms is in use.
    Full,
    Rages(i32),
    Relics(i32),
    /// Seconds without being hurt.
    Unhurt(i32),
    /// Gold in one run.
    Gold(i32),
    /// Win a level, by its number.
    Win(i32),
    /// Win any level at this tier, or a harder one.
    Tier(i32),
    AllHeroes,
}
use Goal::{
    AllHeroes, AllKills, Evolved, Full, Gold, Kills, Level, Rages, Relics, Tier, Unhurt, Win,
};

pub struct Deed {
    /// It is saved under this name, so never change it.
    pub key: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    pub gold: i32,
    pub goal: Goal,
    /// The charm that can be found from then on.
    pub opens: Option<Item>,
    pub picture: (&'static str, i32),
}

/// In the order of the menu, which has ten in a row.
pub static DEEDS: [Deed; 20] = [
    deed("kills 1", "Wolf Hunter", "Defeat 500 in one run.", 50, Kills(500), item(Item::Bow))
        .opening(Item::IdunsApple),
    deed("kills 2", "Shield Wall", "Defeat 2000 in one run.", 120, Kills(2000), item(Item::Axe)),
    deed(
        "kills 3",
        "Storm of Swords",
        "Defeat 6000 in one run.",
        300,
        Kills(6000),
        item(Item::Sword),
    ),
    deed("all 1", "Known by Name", "Defeat 10000 in all.", 150, AllKills(10_000), item(Item::Horn))
        .opening(Item::WarDrum),
    deed(
        "all 2",
        "A Saga of Your Own",
        "Defeat 100000 in all.",
        1000,
        AllKills(100_000),
        item(Item::SkaldsTale),
    ),
    deed("level 1", "Quick Learner", "Reach level 25.", 80, Level(25), item(Item::Runes)),
    deed("level 2", "Wise as Mimir", "Reach level 50.", 300, Level(50), item(Item::MagpiesEye)),
    deed("evolve 1", "Something New", "Evolve a weapon.", 100, Evolved(1), item(Item::UllrsBow))
        .opening(Item::WolfsTooth),
    deed(
        "evolve 3",
        "Master Smith",
        "Evolve three weapons in one run.",
        300,
        Evolved(3),
        item(Item::Mjolnir),
    ),
    deed(
        "full",
        "Both Hands Full",
        "Carry five weapons and five charms.",
        100,
        Full,
        item(Item::TwinKnot),
    ),
    deed(
        "rages",
        "Berserker",
        "Fall into rage 8 times in one run.",
        150,
        Rages(8),
        item(Item::Oath),
    ),
    deed("relics", "Relic Hunter", "Carry five relics at once.", 150, Relics(5), ("relics.png", 0)),
    deed(
        "unhurt",
        "Untouched",
        "Nothing hurts you for two minutes.",
        200,
        Unhurt(120),
        item(Item::IronMail),
    ),
    deed("gold", "Dragon's Greed", "Find 400 gold in one run.", 120, Gold(400), ("coin.png", 0)),
    deed("win 1", "Out of the Woods", "Win Trollwood.", 100, Win(0), ("troll_king.png", 0))
        .opening(Item::LokisSpark),
    deed("win 2", "Let Them Sleep", "Win The Barrows.", 200, Win(1), ("barrow_king.png", 0)),
    deed("win 3", "Dragon Slayer", "Win Worm's Fell.", 400, Win(2), ("worm_head.png", 0)),
    deed("win 4", "Back from the Dead", "Win Helheim.", 800, Win(3), ("hel_queen.png", 0)),
    deed(
        "tier 3",
        "Hard as Iron",
        "Win any level at tier 3 or above.",
        500,
        Tier(3),
        item(Item::Tyrfing),
    ),
    deed("heroes", "One of Each", "Win with all six heroes.", 800, AllHeroes, item(Item::Clover)),
];

const fn item(item: Item) -> (&'static str, i32) {
    ("items.png", item as i32)
}

impl Deed {
    const fn opening(self, item: Item) -> Deed {
        Deed { opens: Some(item), ..self }
    }
}

const fn deed(
    key: &'static str,
    name: &'static str,
    about: &'static str,
    gold: i32,
    goal: Goal,
    picture: (&'static str, i32),
) -> Deed {
    Deed { key, name, about, gold, goal, opens: None, picture }
}

fn saved_as(deed: &Deed) -> String {
    format!("deed {}", deed.key)
}

pub fn is_done(world: &World, deed: &Deed) -> bool {
    save::number(world, &saved_as(deed)) > 0
}

pub fn count_done(world: &World) -> i32 {
    DEEDS.iter().filter(|deed| is_done(world, deed)).count() as i32
}

/// The deed that opens an item, if one has to be done first.
pub fn key_to(world: &World, item: Item) -> Option<&'static Deed> {
    DEEDS.iter().find(|deed| deed.opens == Some(item) && !is_done(world, deed))
}

/// How far the player is, and how far it goes.
pub fn progress(world: &World, goal: &Goal) -> (i32, i32) {
    let hero = world.hero.iter().next().map(|(_, hero)| hero);
    let of = |value: fn(&Hero) -> i32| hero.map_or(0, value);
    let has_won = |stage: i32| {
        let wins_now = stage::is_won(world) && game::stage_number(world) == stage;
        save::number(world, &save::wins(stage)) > 0 || wins_now
    };
    match *goal {
        Kills(most) => (of(|hero| hero.kills), most),
        AllKills(most) => (save::number(world, save::KILLS) + of(|hero| hero.kills), most),
        Level(most) => (of(|hero| hero.level), most),
        Evolved(most) => {
            let evolved = world.weapon.iter().filter(|(_, weapon)| weapon.item.is_evolved());
            (evolved.count() as i32, most)
        }
        Full => {
            let count = world.weapon.iter().count() + world.charm.iter().count();
            (count as i32, 2 * SLOTS as i32)
        }
        Rages(most) => (of(|hero| hero.rages), most),
        Relics(most) => (of(|hero| hero.relics.len() as i32), most),
        Unhurt(most) => (of(|hero| hero.unhurt / 60), most),
        Gold(most) => (of(|hero| hero.gold.floor()), most),
        Win(stage) => (i32::from(has_won(stage)), 1),
        Tier(most) => {
            let now = if stage::is_won(world) { game::tier(world) } else { 0 };
            (now, most)
        }
        AllHeroes => {
            let heroes = 0..HEROES.len() as i32;
            let wins_now =
                |hero: i32| stage::is_won(world) && game::chosen_hero(world) as i32 == hero;
            let has_won =
                |hero: &i32| save::number(world, &save::hero_wins(*hero)) > 0 || wins_now(*hero);
            let won = heroes.filter(has_won);
            (won.count() as i32, HEROES.len() as i32)
        }
    }
}

/// Pays the next deed that is done but not paid yet.
fn pay_next(world: &mut World) -> Option<&'static Deed> {
    let is_new = |deed: &&Deed| {
        let (now, most) = progress(world, &deed.goal);
        now >= most && !is_done(world, deed)
    };
    let deed = DEEDS.iter().find(is_new)?;
    save::set_number(world, &saved_as(deed), 1);
    save::add(world, save::GOLD, deed.gold);
    for (_, stage) in world.stage.iter_mut() {
        stage.deeds += 1;
    }
    Some(deed)
}

/// Pays all that are left at the end of a run, before the hero is gone.
pub fn settle(world: &mut World) {
    while pay_next(world).is_some() {}
}

/// Once per second, and only one at a time, so that each can be read.
pub fn update(world: &mut World) {
    // At the end of a run, all of them were paid, and its numbers are saved already.
    if !world.tick.is_multiple_of(60) || world.result.iter().next().is_some() {
        return;
    }
    let Some(deed) = pay_next(world) else { return };
    if hero::find(world).is_some() {
        stage::announce(world, &format!("{}: +{} gold", deed.name, deed.gold));
        world.sounds.play("deed.wav");
    }
}
