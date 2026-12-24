//! Bots play the game, and every run must give the same result on every computer.

use lindworm::prelude::*;
use lindworm::{Game, Scene, Sim, Tick};

use crate::World;
use crate::bots::steer;
use crate::menu::{self, Does};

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

#[test]
fn the_scenes_fit_the_game() {
    assert_eq!(lindworm::check::<World>(&scenes()), []);
}

#[test]
fn a_level_begins() {
    let mut sim = Sim::<World>::new(1, &scenes_at("levels/trollwood"));
    sim.step(&[Pad::default()]);
    assert_eq!(sim.game().hero.ids().len(), 1);
}
