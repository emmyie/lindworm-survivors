//! Bots play the game, and every run must give the same result on every computer.

use std::fmt::Write;

use lindworm::prelude::*;
use lindworm::{Align, Look, Scene, Sim};

use crate::bots::steer;
use crate::{World, hero, stage};

const SECOND: u32 = 60;

fn scenes() -> Scene {
    lindworm::start_scene!("../scenes/main.scene").unwrap()
}

fn scenes_at(level: &str) -> Scene {
    Scene { level: Some(level.to_owned()), ..scenes() }
}

#[test]
fn the_scenes_fit_the_game() {
    assert_eq!(lindworm::check::<World>(&scenes()), []);
}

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
    let mut sim = Sim::<World>::new(seed, &scenes_at(level));
    for second in words.map(|word| word.parse::<u32>().unwrap()) {
        while sim.tick() < second * SECOND {
            let pad = steer(sim.game());
            sim.step(&[pad]);
        }
        store(sim.game(), &format!("{}-{second}", level.replace('/', "-")));
    }
}

/// One line for each item: its look, place, half size, angle, color, and what it shows.
fn store(world: &World, name: &str) {
    let picture = world.picture();
    let mut lines = format!("view {} {}\n", place(picture.center), picture.height);
    for item in picture.items {
        let base = format!("{} {} {}", place(item.center), place(item.half), item.angle.raw());
        let color = item.color;
        let what = match item.look {
            Look::Shape { form, corner, border, border_color } => {
                format!("shape {base} {color:?} {form:?} {corner} {border} {border_color:?}")
            }
            Look::Sprite(it) => format!(
                "sprite {base} {color:?} {} {} {} {} {}",
                it.picture, it.columns, it.rows, it.number, it.flip
            ),
            Look::Text(words, align) => {
                let side = match align {
                    Align::Left => -1,
                    Align::Center => 0,
                    Align::Right => 1,
                };
                format!("text {base} {color:?} {side} {words}")
            }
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

/// How whole runs of the bot go. Set `BALANCE` to a level, the number of runs, and
/// whether everything in the shop was bought, such as `levels/barrows 8 0.5`.
#[test]
#[ignore = "takes minutes, and only prints"]
fn balance() {
    let wanted = std::env::var("BALANCE").expect("set BALANCE, such as `levels/barrows 8`");
    let mut words = wanted.split_whitespace();
    let level = words.next().unwrap().to_owned();
    let runs: u64 = words.next().unwrap().parse().unwrap();
    let threads: Vec<_> = (1..=runs)
        .map(|seed| {
            let level = level.clone();
            std::thread::spawn(move || whole_run(&level, seed))
        })
        .collect();
    for thread in threads {
        println!("{}", thread.join().unwrap());
    }
}

fn whole_run(level: &str, seed: u64) -> String {
    let mut sim = Sim::<World>::new(seed, &scenes_at(level));
    let mut levels = Vec::new();
    let mut last = String::new();
    let mut slowest = 0;
    while sim.game().results.iter().next().is_none() && sim.tick() < 25 * 60 * SECOND {
        let before = std::time::Instant::now();
        for _ in 0..SECOND {
            let pad = steer(sim.game());
            sim.step(&[pad]);
        }
        slowest = slowest.max(before.elapsed().as_micros() / u128::from(SECOND));
        let world = sim.game();
        let Some(id) = hero::find(world) else { continue };
        let it = &world.hero[id];
        let seconds = stage::seconds(world);
        if seconds / 60 >= levels.len() as i32 {
            let mobs = world.mob.iter().count();
            levels.push(format!("{}/{}hp/{mobs}m", it.level, it.health.floor()));
        }
        let mut items: Vec<String> = Vec::new();
        for id in crate::arsenal::weapons(world) {
            let weapon = &world.weapon[id];
            items.push(format!("{:?}{}:{}", weapon.item, weapon.level, weapon.done));
        }
        for id in crate::arsenal::charms(world) {
            items.push(format!("{:?}{}", world.charm[id].item, world.charm[id].level));
        }
        let gold = it.gold.floor();
        last = format!("{} kills {} gold  {}", it.kills, gold, items.join(" "));
    }
    let world = sim.game();
    let end = if stage::is_won(world) { "WON" } else { "lost" };
    let time = crate::ui::time(stage::seconds(world));
    format!("{seed}: {end} at {time}, slowest {slowest} us/tick\n   {}\n   {last}", levels.join(" "))
}
