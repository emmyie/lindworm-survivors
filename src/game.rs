//! What goes on from level to level: who is played, and where.

use lindworm::prelude::*;

use crate::{World, deeds, hero, layers, save, stage, ui};

/// It is in the main scene, which stays for the whole game.
#[derive(Component)]
pub struct Game {
    /// The level with the title.
    pub title: SceneFile,
    /// To try things in the editor, which forgets all progress when a run ends: starts
    /// with this much gold. Leave it at 0 before you export.
    pub test_gold: i32,
    /// The same for heroes and levels: all of them are open.
    pub test_opens_all: bool,
    /// The number of the hero, from 0.
    #[hidden]
    pub hero: i32,
    /// The number of the level, from 0.
    #[hidden]
    pub stage: i32,
    /// How much harder than usual it is, from 0 to [`MOST_TIER`].
    #[hidden]
    pub tier: i32,
    #[hidden]
    pub has_begun: bool,
}

/// Darkness over everything that goes away.
#[derive(Component)]
pub struct Curtain {
    #[hidden]
    pub left: Timer,
}

const CURTAIN: Fx = fx!(0.5);
/// The hardest tier.
pub const MOST_TIER: i32 = 5;

/// Opens the title, unless a level is open already, as with "Play this scene".
pub fn begin(world: &mut World) {
    for id in world.game.ids() {
        let game = &mut world.game[id];
        if game.has_begun {
            continue;
        }
        game.has_begun = true;
        let gold = game.test_gold;
        if gold > 0 && save::number(world, save::GOLD) == 0 {
            save::set_number(world, save::GOLD, gold);
        }
        if world.level().is_none() {
            open_title(world);
        }
    }
}

/// Belongs to the level with the title, and opens its menu.
#[derive(Component)]
pub struct Title {
    #[hidden]
    pub has_begun: bool,
}

pub fn show_title(world: &mut World) {
    for id in world.title.ids() {
        if !world.title[id].has_begun {
            world.title[id].has_begun = true;
            ui::open(world, "menus/title");
            world.sounds.play_music(Sound { volume: fx!(0.55), ..Sound::of("title.ogg") });
        }
    }
}

pub fn open_title(world: &mut World) {
    let Some(title) = world.game.iter().next().map(|(_, game)| game.title.clone()) else {
        return;
    };
    change_level(world, title);
}

/// Starts a run with the hero and the level that were chosen.
pub fn start(world: &mut World) {
    let scene = stage::STAGES[chosen_stage(world) as usize].scene;
    world.sounds.play("press.wav");
    change_level(world, scene.into());
}

fn change_level(world: &mut World, scene: SceneFile) {
    ui::clear(world);
    for (id, camera) in world.camera.iter_mut() {
        camera.follow = None;
        camera.shaking = Fx::ZERO;
        world.place[id].position = Vec2::ZERO;
    }
    world.open_level(scene);
    let Some(camera) = ui::camera(world) else { return };
    let middle = (Vec2::ZERO, vec2!(80, 40));
    let id = ui::panel(world, camera, middle, Color::BLACK, layers::MENU + 900);
    world.curtain.set(id, Curtain { left: Timer::of(CURTAIN) });
}

pub fn raise_curtain(world: &mut World) {
    for (id, curtain) in world.curtain.iter_mut() {
        if curtain.left.run() {
            world.objects.remove(id);
        }
        let part = curtain.left.left() / CURTAIN;
        if let Some(shape) = world.shape.get_mut(id) {
            shape.color = shape.color.with_opacity(part);
            shape.border = Fx::ZERO;
        }
    }
}

pub fn chosen_hero(world: &World) -> usize {
    let chosen = world.game.iter().next().map_or(0, |(_, game)| game.hero);
    chosen.clamp(0, hero::HEROES.len() as i32 - 1) as usize
}

/// The number of the level that was chosen in the menu.
pub fn chosen_stage(world: &World) -> i32 {
    let chosen = world.game.iter().next().map_or(0, |(_, game)| game.stage);
    chosen.clamp(0, stage::STAGES.len() as i32 - 1)
}

/// The number of the level that is played. "Play this scene" can open any of them.
pub fn stage_number(world: &World) -> i32 {
    let open = world.level().unwrap_or_default();
    let number = stage::STAGES.iter().position(|stage| stage.scene == open);
    number.unwrap_or(0) as i32
}

fn opens_all(world: &World) -> bool {
    world.game.iter().any(|(_, game)| game.test_opens_all)
}

pub fn has_hero(world: &World, number: i32) -> bool {
    number == 0 || opens_all(world) || save::number(world, &format!("hero {number}")) > 0
}

/// Unlocks a hero for gold. Returns whether there was enough.
pub fn buy_hero(world: &mut World, number: i32) -> bool {
    let price = hero::HEROES[number as usize].price;
    let is_bought = save::pay(world, price);
    if is_bought {
        save::set_number(world, &format!("hero {number}"), 1);
    }
    is_bought
}

/// A level opens when the one before is won.
pub fn has_stage(world: &World, number: i32) -> bool {
    number == 0 || opens_all(world) || save::number(world, &save::wins(number - 1)) > 0
}

/// How much harder the run is than usual, from 0.
pub fn tier(world: &World) -> i32 {
    world.game.iter().next().map_or(0, |(_, game)| game.tier)
}

/// Multiplies all gold at a tier.
pub fn pay(tier: i32) -> Fx {
    Fx::ONE + Fx::ratio(3 * tier, 10)
}

/// The hardest tier of a level that can be played. Whoever wins one opens the next.
pub fn open_tiers(world: &World, stage: i32) -> i32 {
    if opens_all(world) {
        return MOST_TIER;
    }
    if save::number(world, &save::wins(stage)) == 0 {
        return 0;
    }
    save::number(world, &save::tiers(stage)).clamp(1, MOST_TIER)
}

/// Writes down what a run brought. Called once, when it ends.
pub fn keep(world: &mut World) {
    let Some(id) = hero::find(world) else { return };
    deeds::settle(world);
    let (gold, kills) = (world.hero[id].gold.floor(), world.hero[id].kills);
    let stage = stage_number(world);
    let (seconds, is_won) = (stage::seconds(world), stage::is_won(world));
    save::add(world, save::GOLD, gold);
    save::add(world, save::KILLS, kills);
    let best = save::best(stage);
    if seconds > save::number(world, &best) {
        save::set_number(world, &best, seconds);
    }
    if is_won {
        save::add(world, &save::wins(stage), 1);
        save::add(world, &save::hero_wins(chosen_hero(world) as i32), 1);
        let open = open_tiers(world, stage).max(tier(world) + 1).min(MOST_TIER);
        save::set_number(world, &save::tiers(stage), open);
    }
    remember(world, id, gold);
}

/// The results are shown when the hero may be gone already.
fn remember(world: &mut World, hero: EntityId, gold: i32) {
    let Some(stage) = stage::find(world) else { return };
    let weapons = crate::arsenal::weapons(world);
    let result = crate::results::Outcome {
        level: world.hero[hero].level,
        kills: world.hero[hero].kills,
        gold,
        weapons: weapons.iter().map(|id| world.weapon[*id].item.frame()).collect(),
        done: weapons.iter().map(|id| world.weapon[*id].done).collect(),
    };
    world.result.set(stage, result);
}
