//! The menus whose rows come from a list: heroes, levels, tiers, the shop, deeds and the
//! book. Their scenes hold the frame, and the rest is added here.

use lindworm::prelude::*;

use crate::deeds::{self, DEEDS};
use crate::gifts::{self, GIFTS};
use crate::hero::HEROES;
use crate::items::{Item, WEAPONS};
use crate::menu::{self, Does, Row};
use crate::stage::STAGES;
use crate::ui::{self, Pen};
use crate::{World, game, save};

#[derive(Choice, Default, Debug)]
pub enum List {
    #[default]
    Heroes,
    Levels,
    Tiers,
    Shop,
    Deeds,
    Book,
}

/// The top of a menu with such a list.
#[derive(Component)]
pub struct Screen {
    pub shows: List,
}

#[derive(Choice, Default, Debug)]
pub enum Tells {
    /// The gold that the player has.
    #[default]
    Gold,
    /// The name of what is chosen, and lines about it.
    Name,
    Line1,
    Line2,
    Line3,
}

/// A text that follows what is chosen in its menu.
#[derive(Component)]
pub struct Teller {
    pub tells: Tells,
}

pub fn fill(world: &mut World, menu: EntityId) {
    let Some(screen) = world.screen.get(menu) else { return };
    let order = menu::order(world, menu) + 10;
    match screen.shows {
        List::Heroes => heroes(world, menu, order),
        List::Levels => levels(world, menu, order),
        List::Tiers => tiers(world, menu, order),
        List::Shop => shop(world, menu, order),
        List::Deeds => deeds(world, menu, order),
        List::Book => book(world, menu, order),
    }
}

/// Adds a row that is a card with a picture.
fn card(
    world: &mut World,
    menu: EntityId,
    (position, size): (Vec2, Vec2),
    row: Row,
    order: i32,
) -> EntityId {
    let id = ui::panel(world, menu, (position, size), ui::PANEL, order);
    world.row.set(id, row);
    id
}

fn heroes(world: &mut World, menu: EntityId, order: i32) {
    let last = game::chosen_hero(world);
    for (person, number) in HEROES.iter().zip(0..) {
        let x = fx!(6) * Fx::int(number) - fx!(15);
        let place = (Vec2::new(x, fx!(2)), vec2!(5.5, 8));
        let id = card(world, menu, place, Row::new(Does::PickHero, number), order);
        let is_open = game::has_hero(world, number);
        let portrait = (vec2!(0, 0.9), vec2!(4, 4));
        let picture = ui::icon(world, id, portrait, (person.picture, 0), order + 2);
        if !is_open {
            world.sprite[picture].color = Color::hex(0x303040);
        }
        let pen = Pen { size: fx!(0.46875), color: ui::TEXT, side: 0, order: order + 2 };
        ui::text(world, id, vec2!(0, -2.1), pen, person.name);
        let icon = (vec2!(0, -3.1), vec2!(1.25, 1.25));
        ui::icon(world, id, icon, ("items.png", person.weapon.frame()), order + 2);
        if number as usize == last {
            world.menu[menu].chosen = Some(id);
        }
    }
}

fn levels(world: &mut World, menu: EntityId, order: i32) {
    for (level, number) in STAGES.iter().zip(0..) {
        let x = fx!(9.8) * Fx::int(number) - fx!(14.7);
        let place = (Vec2::new(x, fx!(1.6)), vec2!(9.4, 8));
        let id = card(world, menu, place, Row::new(Does::PickStage, number), order);
        let is_open = game::has_stage(world, number);
        let view = (vec2!(0, 1.1), vec2!(8.75, 5));
        let picture = ui::icon(world, id, view, (level.picture, 0), order + 2);
        if !is_open {
            world.sprite[picture].color = Color::hex(0x282838);
        }
        let pen = Pen { size: fx!(0.625), color: ui::TEXT, side: 0, order: order + 3 };
        ui::text(world, id, vec2!(0, -2.3), pen, level.name);
        if save::number(world, &save::wins(number)) > 0 {
            let pen = Pen { color: ui::GOOD, size: fx!(0.46875), ..pen };
            ui::text(world, id, vec2!(0, -3.2), pen, "Won");
        }
        // The last one that is open is what most players want.
        if is_open {
            world.menu[menu].chosen = Some(id);
        }
    }
}

fn tiers(world: &mut World, menu: EntityId, order: i32) {
    let open = game::open_tiers(world, game::chosen_stage(world));
    for number in 0..=game::MOST_TIER {
        let x = fx!(6) * Fx::int(number) - fx!(15);
        let place = (Vec2::new(x, fx!(2)), vec2!(5.5, 6));
        let id = card(world, menu, place, Row::new(Does::PickTier, number), order);
        let is_open = number <= open;
        // One more skull for each of them.
        for skull in 0..number {
            let across = fx!(1.6) * (Fx::int(skull % 2) - fx!(0.5));
            let is_alone = skull == number - 1 && skull % 2 == 0;
            let x = if is_alone { Fx::ZERO } else { across };
            let at = Vec2::new(x, fx!(1.9) - fx!(1.2) * Fx::int(skull / 2));
            let picture = ui::icon(world, id, (at, vec2!(1.6, 1.15)), ("skulls.png", 0), order + 2);
            if !is_open {
                world.sprite[picture].color = Color::hex(0x303040);
            }
        }
        let color = if is_open { ui::TEXT } else { ui::FAINT };
        let pen = Pen { size: fx!(0.625), color, side: 0, order: order + 2 };
        let name = if number == 0 { "Normal".to_owned() } else { format!("Tier {number}") };
        ui::text(world, id, vec2!(0, -2.2), pen, &name);
        // The hardest one that is open is what most players want.
        if is_open {
            world.menu[menu].chosen = Some(id);
        }
    }
}

/// Two rows with ten each.
fn deeds(world: &mut World, menu: EntityId, order: i32) {
    for (deed, number) in DEEDS.iter().zip(0..) {
        let x = fx!(3.6) * Fx::int(number % 10) - fx!(16.2);
        let y = fx!(4.6) - fx!(4.4) * Fx::int(number / 10);
        let place = (Vec2::new(x, y), vec2!(3.2, 3.8));
        let id = card(world, menu, place, Row::new(Does::Nothing, DEED + number), order);
        let size = match deed.picture.0 {
            "coin.png" => vec2!(1.75, 1.75),
            "barrow_king.png" | "hel_queen.png" => vec2!(2.5, 3),
            "worm_head.png" => vec2!(2.75, 2.25),
            _ => vec2!(2.5, 2.5),
        };
        let is_done = deeds::is_done(world, deed);
        let picture = ui::icon(world, id, (vec2!(0, 0.2), size), deed.picture, order + 2);
        if is_done {
            let pen = Pen { size: fx!(0.3125), color: ui::GOLD, side: 0, order: order + 3 };
            ui::text(world, id, vec2!(0, -1.55), pen, "Done");
        } else {
            world.sprite[picture].color = Color::hex(0x404050);
        }
    }
}

fn shop(world: &mut World, menu: EntityId, order: i32) {
    for number in 0..GIFTS.len() as i32 {
        let x = fx!(5.1) * Fx::int(number % 7) - fx!(15.3);
        let y = fx!(4.3) - fx!(5) * Fx::int(number / 7);
        let place = (Vec2::new(x, y), vec2!(4.7, 4.6));
        let id = card(world, menu, place, Row::new(Does::BuyGift, number), order);
        ui::icon(world, id, (vec2!(0, 0.55), vec2!(2.5, 2.5)), ("gifts.png", number), order + 2);
        // The text at the end says how many levels were bought.
        let pen = Pen { size: fx!(0.46875), color: ui::FAINT, side: 0, order: order + 2 };
        let level = ui::text(world, id, vec2!(0, -1.6), pen, "");
        world.pips.set(level, Pips { gift: number });
    }
}

/// Shows how many levels of a gift were bought.
#[derive(Component)]
pub struct Pips {
    #[hidden]
    pub gift: i32,
}

/// Each column is one recipe: a weapon, its charm, and what they become.
fn book(world: &mut World, menu: EntityId, order: i32) {
    for (weapon, column) in WEAPONS.into_iter().zip(0..) {
        let recipe = [Some(weapon), weapon.pair(), weapon.evolution()];
        for (item, row) in recipe.into_iter().flatten().zip(0..) {
            entry(world, menu, item, (column, row), order);
        }
    }
    for (item, place) in SINGLE.into_iter().zip(0..) {
        entry(world, menu, item, (10 + place / 3, place % 3), order);
    }
}

/// The charms that no evolution needs.
const SINGLE: [Item; 6] = [
    Item::IronMail,
    Item::Clover,
    Item::WolfsTooth,
    Item::LokisSpark,
    Item::IdunsApple,
    Item::WarDrum,
];
/// Rows that do nothing tell about an item, or about a deed from this number on.
const DEED: i32 = 1000;

fn entry(world: &mut World, menu: EntityId, item: Item, (column, row): (i32, i32), order: i32) {
    let x = fx!(3.1) * Fx::int(column) - fx!(17.05);
    let y = fx!(5.2) - fx!(3.3) * Fx::int(row);
    let place = (Vec2::new(x, y), vec2!(2.8, 2.8));
    let id = card(world, menu, place, Row::new(Does::Nothing, item.frame()), order);
    let icon = (Vec2::ZERO, vec2!(2.5, 2.5));
    let picture = ui::icon(world, id, icon, ("items.png", item.frame()), order + 2);
    if deeds::key_to(world, item).is_some() {
        world.sprite[picture].color = Color::hex(0x303040);
    }
}

/// What there is to say about a row.
struct About {
    name: String,
    lines: [String; 3],
}

fn about(world: &World, does: Does, number: i32) -> About {
    let index = number.max(0) as usize;
    let none = String::new;
    match does {
        Does::PickHero => {
            let person = &HEROES[index];
            let last = if game::has_hero(world, number) {
                "Choose with {start}".to_owned()
            } else {
                format!("Unlock for {} gold", person.price)
            };
            let weapon = format!("Begins with: {}", person.weapon.name());
            About { name: person.name.to_owned(), lines: [person.about.to_owned(), weapon, last] }
        }
        Does::PickStage => {
            let level = &STAGES[index];
            let best = save::number(world, &save::best(number));
            let second = if best > 0 { format!("Longest run: {}", ui::time(best)) } else { none() };
            let third = if game::has_stage(world, number) {
                "Survive ten minutes, and defeat what comes then.".to_owned()
            } else {
                format!("Win {} first.", STAGES[index.max(1) - 1].name)
            };
            About { name: level.name.to_owned(), lines: [level.about.to_owned(), second, third] }
        }
        Does::BuyGift => {
            let gift = &GIFTS[index];
            let price = match gifts::price(world, index) {
                Some(price) => format!("Price: {price} gold"),
                None => "You have all of it.".to_owned(),
            };
            About { name: gift.name.to_owned(), lines: [gift.about.to_owned(), price, none()] }
        }
        Does::Refund => About {
            name: "Refund".to_owned(),
            lines: ["Gives all gold back that you spent here.".to_owned(), none(), none()],
        },
        Does::PickTier => {
            let name = if number == 0 { "Normal".to_owned() } else { format!("Tier {number}") };
            let (first, second) = if number == 0 {
                ("As you know it.".to_owned(), none())
            } else {
                let mobs = format!(
                    "Mobs have {} percent more health, and hurt {} percent more.",
                    35 * number,
                    12 * number
                );
                let pay = format!("Gold +{} percent, experience +{}.", 30 * number, 10 * number);
                (mobs, pay)
            };
            let third = if number <= game::open_tiers(world, game::chosen_stage(world)) {
                "Choose with {start}".to_owned()
            } else {
                format!("Win tier {} first.", number - 1)
            };
            About { name, lines: [first, second, third] }
        }
        Does::Nothing if number >= DEED => about_deed(world, &DEEDS[(number - DEED) as usize]),
        Does::Nothing => {
            let Some(item) = item_of(number) else {
                return About { name: none(), lines: [none(), none(), none()] };
            };
            let recipe = match (item.pair(), item.evolution()) {
                (Some(pair), Some(evolved)) => {
                    format!("Full, and with {}: {}", pair.name(), evolved.name())
                }
                _ if item.is_evolved() => "Comes from a chest, when the weapon is full.".to_owned(),
                _ => none(),
            };
            let key = deeds::key_to(world, item);
            let key = key.map_or_else(none, |deed| format!("Not found yet: {}", deed.about));
            About { name: item.name().to_owned(), lines: [item.about().to_owned(), recipe, key] }
        }
        _ => About { name: none(), lines: [none(), none(), none()] },
    }
}

fn about_deed(world: &World, deed: &deeds::Deed) -> About {
    let mut pays = format!("Pays {} gold.", deed.gold);
    if let Some(item) = deed.opens {
        pays = format!("Pays {} gold, and opens the charm {}.", deed.gold, item.name());
    }
    let (now, most) = deeds::progress(world, &deed.goal);
    let state = if deeds::is_done(world, deed) {
        "Done".to_owned()
    } else if now > 0 {
        format!("{} of {most}", now.min(most))
    } else {
        String::new()
    };
    About { name: deed.name.to_owned(), lines: [deed.about.to_owned(), pays, state] }
}

fn item_of(frame: i32) -> Option<Item> {
    let recipes = WEAPONS.into_iter().flat_map(|it| [Some(it), it.pair(), it.evolution()]);
    let all = recipes.flatten().chain(SINGLE);
    all.into_iter().find(|item| item.frame() == frame)
}

/// Writes the texts that follow what is chosen.
pub fn tell(world: &mut World, menu: EntityId) {
    let chosen = world.menu[menu].chosen.and_then(|row| world.row.get(row));
    let Some((does, number)) = chosen.map(|row| (row.does, row.number)) else { return };
    let About { name, lines: [first, second, third] } = about(world, does, number);
    let gold = save::number(world, save::GOLD).to_string();
    for (id, teller) in world.teller.iter() {
        let is_inside = world.objects.parents(id).any(|parent| parent == menu);
        let Some(text) = world.text.get_mut(id).filter(|_| is_inside) else { continue };
        text.text = match teller.tells {
            Tells::Gold => gold.clone(),
            Tells::Name => name.clone(),
            Tells::Line1 => first.clone(),
            Tells::Line2 => second.clone(),
            Tells::Line3 => third.clone(),
        };
    }
    for (id, pips) in world.pips.iter() {
        let gift = pips.gift as usize;
        let level = gifts::level(world, gift);
        let most = GIFTS[gift].most;
        if let Some(text) = world.text.get_mut(id) {
            text.text = format!("{level}/{most}");
            text.color = if level == most { ui::GOLD } else { ui::FAINT };
        }
    }
    uncover(world, menu);
}

/// A hero that was just bought is not dark any more.
fn uncover(world: &mut World, menu: EntityId) {
    for row in menu::rows_of(world, menu) {
        let (does, number) = (world.row[row].does, world.row[row].number);
        if does != Does::PickHero || !game::has_hero(world, number) {
            continue;
        }
        for (id, sprite) in world.sprite.iter_mut() {
            if world.objects.parents(id).next() == Some(row) {
                sprite.color = Color::WHITE;
            }
        }
    }
}
