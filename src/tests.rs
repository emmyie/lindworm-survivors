//! Bots play the game, and every run must give the same result on every computer.

use lindworm::prelude::*;
use lindworm::testing::{Recording, check_independent, check_rollback};
use lindworm::{Game, Rng, Scene, Sim, Tick};

use crate::bots::steer;
use crate::items::{CHARMS, Item, WEAPONS};
use crate::menu::{self, Does};
use crate::{World, arsenal, game, gifts, hero, mob, save, settings, stage};

mod tools;

const SECOND: u32 = 60;

fn scenes() -> Scene {
    lindworm::start_scene!("../scenes/main.scene").unwrap()
}

/// The game without its title, as with "Play this scene" in the editor.
fn scenes_at(level: &str) -> Scene {
    Scene { level: Some(level.to_owned()), ..scenes() }
}

/// A run whose world can be changed in between, unlike that of a [`Sim`].
struct Run {
    world: World,
    tick: u32,
}

impl Run {
    fn new(seed: u64, scenes: &Scene) -> Run {
        Run { world: <World as Game>::new(seed, scenes), tick: 0 }
    }

    fn step(&mut self, pad: Pad) {
        let tick = Tick { number: self.tick, inputs: &[pad] };
        for system in World::SYSTEMS {
            (system.run)(&mut self.world, &tick);
        }
        self.tick += 1;
    }

    /// Does nothing for a while.
    fn wait(&mut self, ticks: u32) {
        for _ in 0..ticks {
            self.step(Pad::default());
        }
    }

    /// Lets the bot play until something is true.
    fn play_until(&mut self, most_seconds: u32, is_there: fn(&World) -> bool) {
        for _ in 0..most_seconds * SECOND {
            if is_there(&self.world) {
                return;
            }
            self.step(steer(&self.world));
        }
        let level = self.world.level();
        panic!("nothing after {most_seconds} seconds in {level:?}, {:?}", self.chosen());
    }

    /// Presses an action once, and waits until menus are ready.
    fn press(&mut self, action: &str) {
        let pad = self.world.act(&[action], &[], Vec2::ZERO);
        self.step(pad);
        self.wait(45);
    }

    /// Pushes a direction once.
    fn go(&mut self, way: Vec2) {
        let pad = self.world.act(&[], &[("move", way)], Vec2::ZERO);
        self.step(pad);
        self.wait(1);
    }

    /// Clicks the row of the open menu that does this, with this number.
    fn click(&mut self, does: Does, number: i32) {
        let world = &self.world;
        let menu = menu::top(world).expect("a menu is open");
        let is_it = |id: &EntityId| {
            let row = &world.row[*id];
            (row.does, row.number) == (does, number)
        };
        let row = menu::rows_of(world, menu).into_iter().find(is_it);
        let row = row.unwrap_or_else(|| panic!("no row does {does:?} {number}"));
        let place = world.objects.place(&world.place, row).position;
        let pad = world.press(&[Button::MouseLeft], place);
        self.step(pad);
        self.wait(45);
    }

    /// What the chosen row of the open menu does, and its number.
    fn chosen(&self) -> Option<(Does, i32)> {
        let menu = menu::top(&self.world)?;
        let row = &self.world.row[self.world.menu[menu].chosen?];
        Some((row.does, row.number))
    }
}

const LEVELS: [&str; 3] = ["levels/trollwood", "levels/barrows", "levels/fell"];

#[test]
fn the_scenes_fit_the_game() {
    assert_eq!(lindworm::check::<World>(&scenes()), []);
    for level in LEVELS {
        let run = Run::new(0, &scenes_at(level));
        let world = &run.world;
        assert_eq!(world.stage.ids().len(), 1, "{level}");
        assert!(world.wave.ids().len() > 20, "{level}");
        for (_, wave) in world.wave.iter() {
            assert!(!wave.mob.0.is_empty() && wave.from < 3000, "{level}");
            assert!(wave.shape != stage::Shape::Around || wave.to > wave.from, "{level}");
        }
    }
}

/// Rules name files in texts, which nothing else checks.
#[test]
fn everything_that_the_rules_name_is_there() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut found = 0;
    for file in std::fs::read_dir(root.join("src")).unwrap() {
        let path = file.unwrap().path();
        let Ok(code) = std::fs::read_to_string(&path) else { continue };
        for word in code.split('"').skip(1).step_by(2) {
            let is_scene = ["shots/", "pickups/", "menus/", "levels/", "heroes/", "bolts/"]
                .iter()
                .any(|start| word.starts_with(start) && word.len() > start.len());
            let file = match word.rsplit_once('.') {
                Some((_, "wav" | "ogg")) => root.join("sounds").join(word),
                Some((_, "png")) => root.join("pictures").join(word),
                None if is_scene => root.join("scenes").join(format!("{word}.scene")),
                _ => continue,
            };
            found += 1;
            assert!(file.exists(), "{} names {word}", path.display());
        }
    }
    assert!(found > 80, "only {found} names were found");
}

/// The font has few signs, and a card has little room.
#[test]
fn all_texts_can_be_read() {
    let fits = |words: &str, most: usize| {
        let is_drawn = |letter: char| {
            letter.is_ascii_alphanumeric() || " /.,:!'()[]-+=_<>#\"?{}".contains(letter)
        };
        assert!(words.chars().all(is_drawn), "the font cannot draw `{words}`");
        assert!(words.len() <= most, "`{words}` is too long");
        assert!(!words.is_empty());
    };
    for weapon in WEAPONS {
        for level in 1..=weapon.most() {
            fits(&weapon.gain(level), 56);
        }
        let evolved = weapon.evolution().unwrap();
        fits(evolved.name(), 24);
        fits(evolved.about(), 76);
    }
    for item in WEAPONS.iter().chain(&CHARMS) {
        fits(item.name(), 24);
        fits(item.about(), 56);
    }
    for gift in &gifts::GIFTS {
        fits(gift.name, 24);
        fits(gift.about, 76);
    }
    for person in &hero::HEROES {
        fits(person.name, 13);
        fits(person.about, 76);
    }
    for level in &stage::STAGES {
        fits(level.name, 20);
        fits(level.about, 76);
    }
}

#[test]
fn every_weapon_has_an_evolution_of_its_own() {
    let mut pairs: Vec<Item> = WEAPONS.iter().map(|weapon| weapon.pair().unwrap()).collect();
    let mut evolved: Vec<Item> = WEAPONS.iter().map(|it| it.evolution().unwrap()).collect();
    for list in [&mut pairs, &mut evolved] {
        list.sort_by_key(|item| item.frame());
        list.dedup();
        assert_eq!(list.len(), WEAPONS.len());
    }
    assert!(pairs.iter().all(|pair| CHARMS.contains(pair)));
    assert!(evolved.iter().all(|item| item.is_evolved()));
}

/// The bot plays for a while in every level. Going back and repeating changes
/// nothing, and neither does another game at the same time.
#[test]
fn runs_can_be_repeated() {
    std::thread::scope(|scope| {
        for level in LEVELS {
            scope.spawn(move || {
                let scenes = scenes_at(level);
                let mut sim = Sim::<World>::new(5, &scenes);
                let mut recording = Recording::<World>::new(5, &scenes);
                let mut most = 0;
                for _ in 0..100 * SECOND {
                    let pad = steer(sim.game());
                    recording.push(&[pad]);
                    sim.step(&[pad]);
                    // The bot may fall and start over.
                    let kills = sim.game().hero.iter().map(|(_, hero)| hero.kills);
                    most = most.max(kills.sum());
                }
                assert!(most > 50, "{level}: only {most} are defeated");
                check_rollback(&recording, 2).unwrap();
                check_independent(&recording).unwrap();
            });
        }
    });
}

/// Every weapon at every level, with everything that makes it larger, faster or more.
/// The numbers must not overflow, and it must hit someone.
#[test]
fn every_weapon_works_at_its_best() {
    std::thread::scope(|scope| {
        for weapon in WEAPONS {
            scope.spawn(move || {
                let mut run = Run::new(2, &scenes_at("levels/trollwood"));
                run.wait(1);
                for id in arsenal::weapons(&run.world) {
                    run.world.objects.remove(id);
                }
                for gift in &gifts::GIFTS {
                    let key = format!("gift {}", gift.key);
                    save::set_number(&mut run.world, &key, gift.most);
                }
                let gifts = gifts::levels(&run.world);
                for (_, hero) in run.world.hero.iter_mut() {
                    hero.gifts = gifts.clone();
                }
                run.wait(1);
                let helpful = [
                    Item::MeadHorn,
                    Item::TwinKnot,
                    Item::Amber,
                    Item::MoonDial,
                    weapon.pair().unwrap(),
                ];
                for charm in helpful {
                    for _ in 0..charm.most() {
                        arsenal::give(&mut run.world, charm);
                    }
                }
                let mut before = 0;
                for level in 1..=weapon.most() + 1 {
                    if level <= weapon.most() {
                        arsenal::give(&mut run.world, weapon);
                    } else {
                        let ready = arsenal::ready_to_evolve(&run.world).unwrap();
                        assert_eq!(arsenal::evolve(&mut run.world, ready), weapon.evolution());
                    }
                    for tick in 0..8 * SECOND {
                        if tick % 20 == 0 {
                            let place = stage::around_view(&mut run.world, Vec2::ZERO);
                            let scene = "mobs/vatte".into();
                            mob::add(&mut run.world, &scene, place * fx!(0.4), fx!(5));
                        }
                        for (_, hero) in run.world.hero.iter_mut() {
                            (hero.health, hero.xp) = (fx!(50), Fx::ZERO);
                        }
                        run.step(Pad::default());
                    }
                    let id = arsenal::weapons(&run.world)[0];
                    let done = run.world.weapon[id].done;
                    assert!(done > before, "{weapon:?} hits nobody at level {level}");
                    before = if level == weapon.most() { 0 } else { done };
                }
            });
        }
    });
}

/// Whoever comes with a new weapon must be able to learn quickly in every level. The
/// third one once began with mobs that took five arrows each.
#[test]
fn every_level_begins_with_weak_mobs() {
    let arrow = Item::Bow.numbers(1).damage;
    for level in LEVELS {
        let mut run = Run::new(3, &scenes_at(level));
        run.wait(30 * SECOND);
        assert!(run.world.mob.ids().len() > 5, "{level}");
        for (_, mob) in run.world.mob.iter() {
            let arrows = Fx::int(mob.health) / arrow;
            assert!(arrows < fx!(2.5), "{level}: {arrows} arrows for one mob");
        }
    }
}

/// The number keys take a card, and the run goes on.
#[test]
fn a_card_can_be_taken_by_its_number() {
    let mut run = Run::new(4, &scenes_at("levels/trollwood"));
    run.wait(SECOND);
    let id = hero::find(&run.world).unwrap();
    run.world.hero[id].xp = fx!(6);
    run.play_until(5, |world| menu::top(world).is_some());
    assert!(run.world.is_paused());
    run.wait(SECOND);
    let menu = menu::top(&run.world).unwrap();
    let cards = menu::rows_of(&run.world, menu).into_iter();
    let cards = cards.filter(|row| run.world.row[*row].does == Does::TakeCard);
    let wanted = run.world.row[cards.collect::<Vec<_>>()[1]].number;
    let item = WEAPONS.iter().chain(&CHARMS).find(|item| item.frame() == wanted).unwrap();
    let before = arsenal::level(&run.world, *item);
    run.step(run.world.press(&[Button::Digit2], Vec2::ZERO));
    run.wait(SECOND);
    assert_eq!(arsenal::level(&run.world, *item), before + 1);
    assert!(!run.world.is_paused());
}

/// Even a run that is lost early pays something.
#[test]
fn every_minute_pays() {
    let mut run = Run::new(3, &scenes_at("levels/fell"));
    run.wait(SECOND);
    let id = hero::find(&run.world).unwrap();
    for _ in 0..61 * SECOND {
        for (_, mob) in run.world.mob.iter_mut() {
            mob.left = 0;
        }
        run.world.hero[id].health = fx!(100);
        run.world.hero[id].xp = Fx::ZERO;
        run.step(Pad::default());
    }
    assert!(run.world.hero[id].gold >= fx!(25));
}

/// Someone with only keys or a controller goes from the title into a run, pauses it, and
/// gives up.
#[test]
fn the_menus_lead_into_a_run_and_out_of_it() {
    let mut run = Run::new(1, &scenes());
    run.wait(45);
    assert_eq!(run.chosen(), Some((Does::Play, 0)));
    run.press("start");
    assert_eq!(run.chosen(), Some((Does::PickHero, 0)));
    // The second hero costs more than there is.
    run.go(vec2!(1, 0));
    assert_eq!(run.chosen(), Some((Does::PickHero, 1)));
    run.press("start");
    assert_eq!(run.chosen(), Some((Does::PickHero, 1)));
    run.go(vec2!(-1, 0));
    run.press("start");
    assert_eq!(run.chosen(), Some((Does::PickStage, 0)));
    run.go(vec2!(1, 0));
    run.press("start");
    assert_eq!(run.world.level(), Some("title"), "the second level is still closed");
    run.go(vec2!(-1, 0));
    run.press("start");
    assert_eq!(run.world.level(), Some("levels/trollwood"));
    assert_eq!(run.world.menu.ids().len(), 0);
    assert_eq!(run.world.hero.ids().len(), 1);

    run.press("pause");
    assert!(run.world.is_paused());
    let ticks = stage::seconds(&run.world);
    run.wait(3 * SECOND);
    assert_eq!(stage::seconds(&run.world), ticks);
    run.press("pause");
    assert!(!run.world.is_paused());
    run.press("pause");
    run.click(Does::GiveUp, 0);
    assert_eq!(run.world.level(), Some("title"));
    assert!(!run.world.is_paused());
    assert_eq!(run.world.hud.ids().len(), 0);
    assert_eq!(run.world.menu.ids().len(), 1);
}

#[test]
fn settings_can_be_changed_and_stay() {
    let mut run = Run::new(1, &scenes());
    run.wait(45);
    run.click(Does::Settings, 0);
    run.click(Does::FullScreen, 0);
    assert!(run.world.settings.full_screen);
    run.click(Does::DamageNumbers, 0);
    assert!(!settings::shows_numbers(&run.world));
    // Down to the music, and to the left.
    while run.chosen() != Some((Does::Music, 0)) {
        run.go(vec2!(0, -1));
    }
    for _ in 0..3 {
        run.go(vec2!(-1, 0));
    }
    assert_eq!(settings::tenths(&run.world, Does::Music), 7);
    run.press("back");
    run.click(Does::Settings, 0);
    assert_eq!(settings::tenths(&run.world, Does::Music), 7);
}

#[test]
fn gold_buys_upgrades_and_heroes() {
    let mut run = Run::new(1, &scenes());
    run.wait(45);
    save::set_number(&mut run.world, save::GOLD, 40_000);
    run.click(Does::Shop, 0);
    for gift in 0..gifts::GIFTS.len() {
        for level in 0..gifts::GIFTS[gift].most {
            assert_eq!(gifts::level(&run.world, gift), level);
            run.click(Does::BuyGift, gift as i32);
        }
        let left = save::number(&run.world, save::GOLD);
        run.click(Does::BuyGift, gift as i32);
        assert_eq!(save::number(&run.world, save::GOLD), left, "a full upgrade costs nothing");
    }
    assert!(save::number(&run.world, save::GOLD) < 30_000);
    run.click(Does::Refund, 0);
    assert_eq!(save::number(&run.world, save::GOLD), 40_000);
    assert_eq!(gifts::levels(&run.world).iter().sum::<i32>(), 0);
    run.press("back");

    run.click(Does::Play, 0);
    run.click(Does::PickHero, 5);
    assert!(game::has_hero(&run.world, 5));
    assert_eq!(save::number(&run.world, save::GOLD), 40_000 - hero::HEROES[5].price);
    run.click(Does::PickHero, 5);
    run.click(Does::PickStage, 0);
    assert!(arsenal::level(&run.world, hero::HEROES[5].weapon) == 1);
}

/// Every level is won when its boss falls, which opens the next one.
#[test]
fn bosses_can_be_defeated() {
    let mut run = Run::new(1, &scenes());
    run.wait(45);
    for level in 0..3 {
        run.click(Does::Play, 0);
        run.click(Does::PickHero, 0);
        assert!(game::has_stage(&run.world, level));
        assert!(level == 2 || !game::has_stage(&run.world, level + 1));
        run.click(Does::PickStage, level);
        for (_, stage) in run.world.stage.iter_mut() {
            stage.ticks = stage.length * 60 - 30;
        }
        // The boss does what it can for a while, and the hero stays alive.
        for _ in 0..25 * SECOND {
            for (_, hero) in run.world.hero.iter_mut() {
                (hero.health, hero.xp) = (fx!(90), Fx::ZERO);
            }
            for (_, mob) in run.world.mob.iter_mut() {
                mob.left = mob.left.max(mob.health / 3);
            }
            run.step(steer(&run.world));
        }
        let boss = run.world.boss.ids();
        assert_eq!(boss.len(), 1, "level {level}");
        let gold = save::number(&run.world, save::GOLD);
        let strike = mob::Strike { damage: fx!(9000), ..mob::Strike::default() };
        for _ in 0..200 {
            mob::hit(&mut run.world, boss[0], strike);
        }
        assert!(stage::is_won(&run.world), "level {level}");
        for _ in 0..10 * SECOND {
            if run.world.results.ids().is_empty() {
                run.step(Pad::default());
            }
        }
        run.wait(60);
        assert!(save::number(&run.world, save::GOLD) > gold);
        assert_eq!(run.world.mob.iter().filter(|(_, mob)| !mob.is_harmless()).count(), 0);
        run.click(Does::Title, 0);
        assert_eq!(run.world.level(), Some("title"));
    }
}

#[test]
fn a_fallen_hero_keeps_the_gold_and_can_go_again() {
    let mut run = Run::new(1, &scenes_at("levels/barrows"));
    run.wait(SECOND);
    let id = hero::find(&run.world).unwrap();
    run.world.hero[id].gold = fx!(77);
    hero::hurt(&mut run.world, 9999);
    run.wait(4 * SECOND);
    assert_eq!(save::number(&run.world, save::GOLD), 77);
    run.click(Does::Again, 0);
    assert_eq!(run.world.level(), Some("levels/barrows"));
    assert_eq!(run.world.hero.ids().len(), 1);
    assert_eq!(run.world.hud.ids().len(), 1);
    assert!(!run.world.is_paused());
    assert!(stage::seconds(&run.world) < 3);
}

/// Everything at once, by chance, in menus and in fights. Nothing may break, and the
/// number of objects must stay small enough for the snapshots of the editor.
#[test]
fn random_input_never_breaks_the_rules() {
    std::thread::scope(|scope| {
        for seed in 0..6 {
            scope.spawn(move || {
                let mut random = Rng::new(seed, 0);
                let mut run = Run::new(seed, &scenes());
                for tick in 0..240 * SECOND {
                    // Fights are more interesting late.
                    if tick % (40 * SECOND) == 0 {
                        for (_, stage) in run.world.stage.iter_mut() {
                            stage.ticks += 100 * 60;
                        }
                    }
                    let keys = ["start", "pause", "back"];
                    let key = keys[random.below(3) as usize];
                    let held: &[&str] = if random.below(9) == 0 { &[key] } else { &[] };
                    let mut part = || random.between(fx!(-1), fx!(1));
                    let way = Vec2::new(part(), part());
                    let place = Vec2::new(part() * fx!(20), part() * fx!(11));
                    let pad =
                        run.world.act(held, &[("move", way)], stage::view(&run.world) + place);
                    run.step(pad);
                    let count = run.world.place.ids().len();
                    assert!(count < 1200, "{count} objects in tick {tick}");
                }
            });
        }
    });
}
