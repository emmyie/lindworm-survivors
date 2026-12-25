//! No tests, but tools to look at the game and to balance it. They only run if you ask.

use std::fmt::Write;
use std::time::Instant;

use lindworm::prelude::*;
use lindworm::{Align, Look};

use super::{Run, SECOND, scenes, scenes_at};
use crate::bots::steer;
use crate::items::{Item, WEAPONS};
use crate::menu::Does;
use crate::{World, arsenal, chest, gifts, hero, relics, save, stage, ui};

/// Writes what can be seen at some moments of a run, so that `tools/look.py` can draw it
/// without a window. Set `LOOK` to a level, a seed, and the seconds, such as
/// `levels/fell 1 30 90`.
#[test]
#[ignore = "only writes files to look at"]
fn look() {
    let wanted = std::env::var("LOOK").expect("set LOOK, such as `levels/fell 1 30 90`");
    let mut words = wanted.split_whitespace();
    let level = words.next().unwrap();
    let seed = words.next().unwrap().parse().unwrap();
    let mut run = Run::new(seed, &scenes_at(level));
    // With `UP`, the hero walks to the upper end instead of fighting.
    let way = std::env::var("UP").is_ok().then_some(vec2!(0, 1));
    if std::env::var("SHOP").is_ok() {
        spend(&mut run.world, 20_000);
    }
    for second in words.map(|word| word.parse::<i32>().unwrap()) {
        while stage::seconds(&run.world) < second && run.world.results.ids().is_empty() {
            let pad = match way {
                Some(way) if run.world.menu.ids().is_empty() => {
                    run.world.act(&[], &[("move", way)], Vec2::ZERO)
                }
                _ => steer(&run.world),
            };
            run.step(pad);
        }
        store(&run.world, &format!("{}-{second}", level.replace('/', "-")));
    }
}

/// Like `look`, for every menu.
#[test]
#[ignore = "only writes files to look at"]
fn look_at_menus() {
    let mut run = Run::new(1, &scenes());
    run.wait(60);
    save::set_number(&mut run.world, save::GOLD, 1234);
    run.wait(1);
    store(&run.world, "menu-title");
    let menus = [
        (Does::Shop, "shop"),
        (Does::Deeds, "deeds"),
        (Does::Book, "book"),
        (Does::Settings, "settings"),
    ];
    for (does, name) in menus {
        run.click(does, 0);
        store(&run.world, &format!("menu-{name}"));
        run.press("pause");
    }
    run.click(Does::Play, 0);
    store(&run.world, "menu-heroes");
    run.click(Does::PickHero, 0);
    store(&run.world, "menu-stages");
    save::set_number(&mut run.world, &save::wins(0), 1);
    save::set_number(&mut run.world, &save::tiers(0), 3);
    run.click(Does::PickStage, 0);
    store(&run.world, "menu-tiers");
    run.click(Does::PickTier, 0);
    run.play_until(60, |world| !world.offer.ids().is_empty());
    run.wait(30);
    store(&run.world, "menu-level-up");
    run.click(Does::Skip, 0);
    run.press("pause");
    store(&run.world, "menu-pause");
    run.press("pause");
    for item in [Item::Bow, Item::Feather, Item::Sword, Item::Horn] {
        for _ in 0..7 {
            arsenal::give(&mut run.world, item);
        }
    }
    chest::open(&mut run.world);
    run.wait(200);
    store(&run.world, "menu-chest");
    run.click(Does::CloseChest, 0);
    store(&run.world, "menu-relic");
    run.press("start");
    run.wait(60);
    hero::hurt(&mut run.world, 9999);
    run.wait(200);
    store(&run.world, "menu-results");
}

/// One line for each item: its look, place, half size, angle, color, and what it shows.
fn store(world: &World, name: &str) {
    let picture = world.picture();
    let mut lines = format!("view {} {}\n", place(picture.center), picture.height);
    for item in picture.items {
        let base = format!("{} {} {}", place(item.center), place(item.half), item.angle.raw());
        let color = item.color;
        let what = match item.look {
            Look::Shape { form, corner, border, border_color, .. } => {
                format!("shape {base} {color:?} {form:?} {corner} {border} {border_color:?}")
            }
            Look::Sprite(it) => format!(
                "sprite {base} {color:?} {} {} {} {} {}",
                it.picture, it.columns, it.rows, it.number, it.flip
            ),
            Look::Text(it) => {
                let side = match it.align {
                    Align::Left => -1,
                    Align::Center => 0,
                    Align::Right => 1,
                };
                format!("text {base} {color:?} {side} {}", it.text)
            }
            Look::Tiles(..) => unreachable!("this game has no maps"),
        };
        writeln!(lines, "{}", what.replace('\n', " ")).unwrap();
    }
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/target/look");
    std::fs::create_dir_all(folder).unwrap();
    std::fs::write(format!("{folder}/{name}.txt"), lines).unwrap();
}

fn place(place: Vec2) -> String {
    format!("{} {}", place.x, place.y)
}

/// Spends this much gold in the shop, always on what is cheapest. Returns what is left.
fn spend(world: &mut World, mut gold: i32) -> i32 {
    loop {
        let offers = (0..gifts::GIFTS.len())
            .filter_map(|gift| gifts::price(world, gift).map(|price| (price, gift)));
        let Some((price, gift)) = offers.min().filter(|(price, _)| *price <= gold) else {
            return gold;
        };
        gold -= price;
        let level = gifts::level(world, gift) + 1;
        save::set_number(world, &format!("gift {}", gifts::GIFTS[gift].key), level);
    }
}

/// How whole runs of the bot go. Set `BALANCE` to a level, the number of runs, how much
/// gold was spent in the shop before, the number of the hero, and the tier, such as
/// `levels/barrows 8 1500 0 1`.
#[test]
#[ignore = "only prints"]
fn balance() {
    let wanted = std::env::var("BALANCE").expect("set BALANCE, such as `levels/barrows 8 1500 0`");
    let words: Vec<&str> = wanted.split_whitespace().collect();
    let number = |index: usize| words.get(index).map_or(0, |word| word.parse().unwrap());
    let (level, part, hero, tier) = (words[0], number(2), number(3), number(4));
    std::thread::scope(|scope| {
        let play = |seed| move || whole_run(level, seed, part, (hero, tier));
        let runs: Vec<_> = (1..=number(1) as u64).map(|seed| scope.spawn(play(seed))).collect();
        let mut won = 0;
        for run in runs {
            let words = run.join().unwrap();
            won += i32::from(words.contains("WON"));
            println!("{words}");
        }
        println!("won {won}");
    });
}

fn whole_run(level: &str, seed: u64, part: i32, (hero, tier): (i32, i32)) -> String {
    let mut run = Run::new(seed, &scenes_at(level));
    spend(&mut run.world, part);
    for (_, game) in run.world.game.iter_mut() {
        (game.hero, game.tier) = (hero, tier);
    }
    let (mut minutes, mut last, mut slowest) = (Vec::new(), String::new(), 0);
    let (mut boss, mut second) = (0, -1);
    while run.world.results.ids().is_empty() && run.tick < 20 * 60 * SECOND {
        let before = Instant::now();
        for _ in 0..SECOND {
            // The bot would press a button there, and start over.
            if run.world.results.ids().is_empty() {
                run.step(steer(&run.world));
            }
        }
        slowest = slowest.max(before.elapsed().as_micros() / u128::from(SECOND));
        let world = &run.world;
        boss += i32::from(!world.boss.ids().is_empty());
        let Some(id) = hero::find(world) else { continue };
        let it = &world.hero[id];
        let now = stage::seconds(world);
        if now / 60 != second / 60 || second < 0 {
            let mobs = world.mob.ids().len();
            minutes.push(format!("L{} {}hp {mobs}m", it.level, it.health.floor()));
        }
        second = now;
        let weapons = arsenal::weapons(world).into_iter().map(|id| &world.weapon[id]);
        let mut items: Vec<String> =
            weapons.map(|it| format!("{:?}{}:{}k", it.item, it.level, it.done / 1000)).collect();
        let charms = arsenal::charms(world).into_iter().map(|id| &world.charm[id]);
        items.extend(charms.map(|charm| format!("{:?}{}", charm.item, charm.level)));
        let relics = it.relics.iter().map(|relic| relics::RELICS[*relic as usize].name);
        items.extend(relics.map(str::to_owned));
        let (gold, rages) = (it.gold.floor(), it.rages);
        last = format!("{} kills, {gold} gold, {rages} rages: {}", it.kills, items.join(" "));
    }
    let end = if stage::is_won(&run.world) { "WON" } else { "lost" };
    let time = ui::time(stage::seconds(&run.world));
    let minutes = minutes.join(" | ");
    format!("{seed}: {end} at {time}, boss {boss} s, slowest {slowest} us\n   {minutes}\n   {last}")
}

/// How much every weapon does alone, against the mobs of some minute. The hero stands in
/// the middle, and cannot fall.
#[test]
#[ignore = "only prints"]
fn weapons() {
    let test = |item: Item, level: i32, minute: i32| {
        let mut run = Run::new(3, &scenes_at("levels/trollwood"));
        run.wait(1);
        let old = arsenal::weapons(&run.world);
        old.into_iter().for_each(|id| run.world.objects.remove(id));
        run.wait(1);
        for _ in 0..level.min(item.most()) {
            arsenal::give(&mut run.world, item);
        }
        if level > item.most() {
            for _ in 0..5 {
                arsenal::give(&mut run.world, item.pair().unwrap());
            }
            let ready = arsenal::ready_to_evolve(&run.world).unwrap();
            arsenal::evolve(&mut run.world, ready);
        }
        for (_, stage) in run.world.stage.iter_mut() {
            stage.ticks = minute * 60 * 60;
        }
        // The same crowd for every weapon.
        for (_, wave) in run.world.wave.iter_mut() {
            wave.is_done = true;
        }
        let mut done = 0;
        for tick in 0..40 * SECOND {
            if tick % 6 == 0 && run.world.mob.ids().len() < 120 {
                let position = stage::around_view(&mut run.world, Vec2::ZERO);
                // Enough that some are left, or else all weapons look the same.
                let health = stage::health(&run.world) * fx!(6);
                let scene = if tick % 60 == 0 { "mobs/wolf" } else { "mobs/vatte" };
                crate::mob::add(&mut run.world, &scene.into(), position, health);
            }
            for (_, hero) in run.world.hero.iter_mut() {
                (hero.health, hero.xp) = (fx!(90), Fx::ZERO);
            }
            run.step(Pad::default());
            done = arsenal::weapons(&run.world).first().map_or(0, |id| run.world.weapon[*id].done);
        }
        done / 40
    };
    println!("{:<10} {:>6} {:>6} {:>6} {:>8}", "", "1 @1", "4 @4", "7 @7", "evolved @9");
    for item in WEAPONS {
        let numbers = [(1, 1), (4, 4), (7, 7), (8, 9)].map(|(level, at)| test(item, level, at));
        let [a, b, c, d] = numbers;
        println!("{:<10} {a:>6} {b:>6} {c:>6} {d:>8}", format!("{item:?}"));
    }
}
