//! Menus: which row is chosen, and what it does. They work with keys, a controller and
//! the mouse, and go on while the game is paused.

use lindworm::prelude::*;

use crate::{
    World, chest, game, gifts, hero, layers, level_up, relics, screens, settings, stage, ui,
};

/// Has rows inside, one of which is chosen.
#[derive(Component)]
pub struct Menu {
    /// Only the menu with the highest number is used. It lies over the others.
    pub layer: i32,
    /// Escape closes it.
    pub can_close: bool,
    #[hidden]
    pub chosen: Option<EntityId>,
    /// Whether a direction is held, and when it counts again.
    #[hidden]
    pub is_held: bool,
    #[hidden]
    pub again: Timer,
    /// The mouse went down on the bar of the chosen row, and is still down.
    #[hidden]
    pub drags: bool,
    /// Runs until it can be used, so that nobody takes a card by accident.
    #[default(0.25)]
    pub wakes: Timer,
}

/// Something in a menu that can be chosen. Its shape is where the mouse can click it.
#[derive(Component)]
pub struct Row {
    pub label: String,
    pub does: Does,
    /// Which hero, card and so on it is about.
    pub number: i32,
    /// The text for the label.
    pub label_text: Option<EntityId>,
    /// The text for what is set right now.
    pub value_text: Option<EntityId>,
    /// A bar for numbers, and the part of it that is full.
    pub bar: Option<EntityId>,
    pub fill: Option<EntityId>,
}

impl Row {
    pub fn new(does: Does, number: i32) -> Row {
        Row { does, number, ..Row::default() }
    }
}

#[derive(Choice, Default, Debug)]
pub enum Does {
    #[default]
    Nothing,
    Play,
    PickHero,
    PickStage,
    Shop,
    BuyGift,
    Refund,
    Deeds,
    PickTier,
    Book,
    Settings,
    Back,
    Quit,
    GiveUp,
    TakeCard,
    TakeRelic,
    Reroll,
    Skip,
    CloseChest,
    Again,
    Title,
    FullScreen,
    Resolution,
    Vsync,
    Volume,
    Music,
    Effects,
    Shake,
    DamageNumbers,
    KeysToWalk,
    KeyToPause,
    FirstKeys,
}

pub fn update(world: &mut World) {
    let Some(menu) = top(world) else {
        if world.keys.pressed("pause") && hero::find(world).is_some() && !stage::is_won(world) {
            ui::open(world, "menus/pause");
            world.pause();
        }
        return;
    };
    let rows = rows_of(world, menu);
    let chosen = world.menu[menu].chosen.filter(|row| rows.contains(row));
    let Some(chosen) = chosen.or(rows.first().copied()) else { return };
    world.menu[menu].chosen = Some(chosen);
    world.menu[menu].wakes.run();
    let goes_back = world.keys.pressed("pause") || world.keys.pressed("back");
    if goes_back && world.menu[menu].can_close {
        world.sounds.play(quiet("move.wav"));
        close(world, menu);
        return;
    }

    let (across, down) = steps(world, menu);
    let does = world.row[chosen].does;
    if across != 0 && settings::is_setting(does) {
        settings::change(world, does, across);
    } else if (across, down) != (0, 0) {
        let next = neighbor(world, &rows, chosen, across, down);
        world.menu[menu].chosen = Some(next);
        world.sounds.play(quiet("move.wav"));
    }
    let is_clicked = use_mouse(world, menu, &rows);
    let is_awake = !world.menu[menu].wakes.is_running();
    let is_card = is_awake && use_numbers(world, menu, &rows);
    if is_awake && (is_clicked || is_card || world.keys.pressed("start")) {
        press(world, menu);
    }
    let chosen = world.menu[menu].chosen;
    for id in rows {
        show(world, id, Some(id) == chosen);
    }
    screens::tell(world, menu);
}

fn quiet(file: &str) -> Sound {
    Sound { volume: fx!(0.5), ..Sound::of(file) }
}

/// The menu that is used now.
pub fn top(world: &World) -> Option<EntityId> {
    world.menu.iter().max_by_key(|(_, menu)| menu.layer).map(|(id, _)| id)
}

/// Goes back to what is below the menu.
pub fn close(world: &mut World, menu: EntityId) {
    world.objects.remove(menu);
    if world.menu.ids().len() == 1 {
        world.resume();
    }
}

fn press(world: &mut World, menu: EntityId) {
    let Some(row) = world.menu[menu].chosen else { return };
    let (does, number) = (world.row[row].does, world.row[row].number);
    let mut has_worked = true;
    match does {
        Does::Nothing => return,
        Does::Play => open(world, "menus/heroes"),
        Does::PickHero => {
            if game::has_hero(world, number) {
                for (_, game) in world.game.iter_mut() {
                    game.hero = number;
                }
                open(world, "menus/stages");
            } else {
                has_worked = game::buy_hero(world, number);
                if has_worked {
                    world.sounds.play("buy.wav");
                }
            }
        }
        Does::PickStage => {
            has_worked = game::has_stage(world, number);
            if has_worked {
                for (_, game) in world.game.iter_mut() {
                    (game.stage, game.tier) = (number, 0);
                }
                // There is nothing to choose before the level is won.
                if game::open_tiers(world, number) > 0 {
                    open(world, "menus/tiers");
                } else {
                    game::start(world);
                }
            }
        }
        Does::PickTier => {
            has_worked = number <= game::open_tiers(world, game::chosen_stage(world));
            if has_worked {
                for (_, game) in world.game.iter_mut() {
                    game.tier = number;
                }
                game::start(world);
            }
        }
        Does::Shop => open(world, "menus/shop"),
        Does::BuyGift => {
            has_worked = gifts::buy(world, number as usize);
            if has_worked {
                world.sounds.play("buy.wav");
            }
        }
        Does::Refund => gifts::refund(world),
        Does::Deeds => open(world, "menus/deeds"),
        Does::Book => open(world, "menus/book"),
        Does::Settings => open(world, "menus/settings"),
        Does::Back => close(world, menu),
        Does::Quit => world.quit(),
        Does::GiveUp => {
            game::keep(world);
            game::open_title(world);
        }
        Does::TakeCard => {
            level_up::take(world, number);
            close(world, menu);
        }
        Does::TakeRelic => {
            relics::take(world, number);
            close(world, menu);
        }
        Does::Reroll => has_worked = level_up::reroll(world, menu),
        Does::Skip => close(world, menu),
        Does::CloseChest => {
            if chest::is_done(world, menu) {
                close(world, menu);
            }
        }
        Does::Again => {
            let number = game::stage_number(world);
            for (_, game) in world.game.iter_mut() {
                game.stage = number;
            }
            game::start(world);
        }
        Does::Title => game::open_title(world),
        Does::FullScreen | Does::Resolution | Does::Vsync | Does::DamageNumbers => {
            settings::change(world, does, 1);
        }
        Does::KeysToWalk => world.keys.ask_for_key("move"),
        Does::KeyToPause => world.keys.ask_for_key("pause"),
        Does::FirstKeys => world.keys.use_first_keys(),
        // Only the bar and the directions change numbers.
        Does::Volume | Does::Music | Does::Effects | Does::Shake => return,
    }
    world.sounds.play(quiet(if has_worked { "press.wav" } else { "deny.wav" }));
}

fn open(world: &mut World, scene: &str) {
    let menu = ui::open(world, scene);
    screens::fill(world, menu);
}

/// The rows of a menu, from the top to the bottom, and from left to right.
pub fn rows_of(world: &World, menu: EntityId) -> Vec<EntityId> {
    let is_inside = |id: &EntityId| world.objects.parents(*id).next() == Some(menu);
    let mut rows: Vec<EntityId> = world.row.ids().into_iter().filter(is_inside).collect();
    rows.sort_by_key(|id| {
        let position = world.place[*id].position;
        (-position.y, position.x)
    });
    rows
}

/// The closest row in a direction. From the last one, it goes on with the first.
fn neighbor(
    world: &World,
    rows: &[EntityId],
    chosen: EntityId,
    across: i32,
    down: i32,
) -> EntityId {
    let from = world.place[chosen].position;
    let is_across = across != 0;
    let sign = Fx::int(if is_across { across } else { -down });
    // How far a row is in the direction, and how far to the side of it.
    let way = |id: &EntityId| {
        let way = world.place[*id].position - from;
        let (along, side) = if is_across { (way.x, way.y) } else { (way.y, way.x) };
        (along * sign, side.abs())
    };
    let others = || rows.iter().filter(|id| **id != chosen);
    let ahead = others().filter(|id| way(id).0 > fx!(0.2));
    let closest = ahead.min_by_key(|id| {
        let (along, side) = way(id);
        along + side * fx!(2.5)
    });
    // The furthest one on the other side, in the same column or row if there is one.
    let last = others().max_by_key(|id| {
        let (along, side) = way(id);
        -along - side * fx!(2.5)
    });
    closest.or(last).copied().unwrap_or(chosen)
}

/// How many steps to go to the right and down. A direction that is held counts again
/// and again.
fn steps(world: &mut World, menu: EntityId) -> (i32, i32) {
    let way = world.keys.direction_of("move");
    let step = |part: Fx| i32::from(part > fx!(0.5)) - i32::from(part < fx!(-0.5));
    let steps = (step(way.x), step(-way.y));
    let menu = &mut world.menu[menu];
    let was_held = std::mem::replace(&mut menu.is_held, steps != (0, 0));
    if !was_held {
        menu.again.start(fx!(0.4));
        // Someone who still walks when a menu opens does not mean the menu.
        return if menu.wakes.is_running() { (0, 0) } else { steps };
    }
    if menu.again.run() {
        menu.again.start(fx!(0.1));
        return steps;
    }
    (0, 0)
}

/// Chooses the row under the mouse, and drags its bar. Returns whether the row was
/// clicked somewhere else.
fn use_mouse(world: &mut World, menu: EntityId, rows: &[EntityId]) -> bool {
    let is_new = world.keys.pressed(Button::MouseLeft);
    if world.menu[menu].drags && world.keys.held(Button::MouseLeft) {
        if let Some(chosen) = world.menu[menu].chosen {
            drag(world, chosen);
        }
        return false;
    }
    world.menu[menu].drags = false;
    if !is_new && !world.keys.has_mouse_moved() {
        return false;
    }
    let under = rows.iter().copied().find(|id| is_mouse_over(world, *id, Fx::ZERO));
    let Some(row) = under else { return false };
    // Around the bar, so that both of its ends are easy to reach.
    let bar = world.row[row].bar;
    let is_on_bar = bar.is_some_and(|bar| is_mouse_over(world, bar, fx!(0.4)));
    if world.menu[menu].chosen != Some(row) {
        world.sounds.play(quiet("move.wav"));
    }
    let menu = &mut world.menu[menu];
    menu.chosen = Some(row);
    menu.drags = is_new && is_on_bar;
    if menu.drags {
        drag(world, row);
    }
    is_new && !is_on_bar
}

/// Chooses a card by its number. Returns whether one was.
fn use_numbers(world: &mut World, menu: EntityId, rows: &[EntityId]) -> bool {
    let keys = [Button::Digit1, Button::Digit2, Button::Digit3, Button::Digit4];
    let Some(number) = keys.into_iter().position(|key| world.keys.pressed(key)) else {
        return false;
    };
    let mut cards =
        rows.iter().filter(|row| matches!(world.row[**row].does, Does::TakeCard | Does::TakeRelic));
    let card = cards.nth(number).copied();
    if card.is_some() {
        world.menu[menu].chosen = card;
    }
    card.is_some()
}

/// Whether the mouse is on a shape, or not further from it than `around`.
fn is_mouse_over(world: &World, id: EntityId, around: Fx) -> bool {
    let way = world.mouse() - world.objects.place(&world.place, id).position;
    let half = world.shape[id].size / fx!(2);
    way.x.abs() < half.x + around && way.y.abs() < half.y + around
}

/// Fills the bar of a row up to the mouse.
fn drag(world: &mut World, row: EntityId) {
    let does = world.row[row].does;
    let (Some(bar), Some((least, most))) = (world.row[row].bar, settings::range(does)) else {
        return;
    };
    let way = world.mouse().x - world.objects.place(&world.place, bar).position.x;
    let part = way / world.shape[bar].size.x + fx!(0.5);
    let steps = (part * Fx::int(most - least) + fx!(0.5)).floor();
    settings::set_tenths(world, does, least + steps);
}

/// Shows all rows of a new menu, which would only happen in the next tick otherwise.
pub fn refresh(world: &mut World, menu: EntityId) {
    for id in rows_of(world, menu) {
        show(world, id, false);
    }
}

/// Shows what is set, and whether the row is chosen.
fn show(world: &mut World, id: EntityId, is_chosen: bool) {
    let row = &world.row[id];
    let (does, label_text, value_text) = (row.does, row.label_text, row.value_text);
    let (bar, fill, label) = (row.bar, row.fill, row.label.clone());
    let color = if is_chosen { ui::GOLD } else { ui::TEXT };
    let value = settings::words(world, does);
    // A button has no room for a value at its end.
    let is_joined = value_text.is_none() && !value.is_empty();
    let label = if is_joined { format!("{label}: {value}") } else { label };
    for (text, words) in [(label_text, label), (value_text, value)] {
        if let Some(text) = text.and_then(|text| world.text.get_mut(text)) {
            text.text = words;
            text.color = color;
        }
    }
    let shape = &mut world.shape[id];
    shape.color = if is_chosen { ui::CHOSEN } else { ui::PANEL };
    shape.border_color = if is_chosen { ui::GOLD } else { ui::LINE };
    if let (Some(bar), Some(fill), Some((least, most))) = (bar, fill, settings::range(does)) {
        let part = Fx::ratio(settings::tenths(world, does) - least, most - least);
        let width = world.shape[bar].size.x;
        world.shape[fill].size.x = width * part;
        world.shape[fill].color = color;
        world.place[fill].position.x = width * (part - Fx::ONE) / fx!(2);
    }
}

/// Where what is drawn in a menu begins.
pub fn order(world: &World, menu: EntityId) -> i32 {
    layers::MENU + 50 * world.menu[menu].layer
}
