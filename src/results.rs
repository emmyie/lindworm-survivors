//! How a run went, shown at its end.

use lindworm::prelude::*;

use crate::ui::{self, Pen};
use crate::{World, game, layers, save, stage};

/// What is left of a run when the hero is gone. It belongs to the level.
#[derive(Component)]
pub struct Outcome {
    #[hidden]
    pub level: i32,
    #[hidden]
    pub kills: i32,
    #[hidden]
    pub gold: i32,
    /// The frames of the weapons, and the damage that each of them did.
    #[hidden]
    pub weapons: Vec<i32>,
    #[hidden]
    pub done: Vec<i32>,
}

/// The top of the scene `menus/results`.
#[derive(Component)]
pub struct Results {
    pub title: Option<EntityId>,
    pub about: Option<EntityId>,
}

const FRAME: i32 = layers::MENU + 10;

pub fn open(world: &mut World) {
    if stage::is_won(world) {
        // The hero of a run that is lost was kept when it fell.
        game::keep(world);
    }
    let Some(stage) = stage::find(world) else { return };
    let result = world.result.get(stage).cloned().unwrap_or_default();
    let is_won = stage::is_won(world);
    let number = game::stage_number(world);
    let menu = ui::open(world, "menus/results");
    let Results { title, about } = world.results[menu].clone();
    let is_first = is_won && save::number(world, &save::wins(number)) == 1;
    let next = stage::STAGES.get(number as usize + 1);
    let words = match (is_won, next) {
        (true, Some(next)) if is_first => format!("The way to {} is open.", next.name),
        (true, None) => "Even Hel lets you go. They will sing about you.".to_owned(),
        (true, _) => "The land is quiet again.".to_owned(),
        (false, _) => "Your gold is safe. Spend it, and come back stronger.".to_owned(),
    };
    let heading = if is_won { "Victory" } else { "You fell" };
    for (text, words) in [(title, heading.to_owned()), (about, words)] {
        if let Some(text) = text.and_then(|text| world.text.get_mut(text)) {
            text.text = words;
        }
    }
    let mut rows = vec![
        ("Time", ui::time(stage::seconds(world))),
        ("Level", result.level.to_string()),
        ("Defeated", result.kills.to_string()),
        ("Gold", format!("+{}", result.gold)),
    ];
    let (tier, deeds) = (game::tier(world), world.stage[stage].deeds);
    if tier > 0 {
        rows.push(("Tier", tier.to_string()));
    }
    if deeds > 0 {
        rows.push(("Deeds done", deeds.to_string()));
    }
    let pen = Pen { size: fx!(0.625), color: ui::FAINT, side: -1, order: FRAME + 2 };
    for ((name, value), number) in rows.into_iter().zip(0..) {
        let y = fx!(3.6) - fx!(1.15) * Fx::int(number);
        ui::text(world, menu, Vec2::new(fx!(-11.5), y), pen, name);
        let pen = Pen { color: ui::TEXT, side: 1, ..pen };
        ui::text(world, menu, Vec2::new(fx!(-2), y), pen, &value);
    }
    show_weapons(world, menu, &result);
    world.pause();
}

fn show_weapons(world: &mut World, menu: EntityId, result: &Outcome) {
    let most = result.done.iter().copied().max().unwrap_or(1).max(1);
    for ((frame, done), number) in result.weapons.iter().zip(&result.done).zip(0..) {
        let y = fx!(3.6) - fx!(1.35) * Fx::int(number);
        let place = Vec2::new(fx!(1.6), y);
        ui::icon(world, menu, (place, vec2!(1.25, 1.25)), ("items.png", *frame), FRAME + 2);
        let part = Fx::ratio((i64::from(*done) * 1000 / i64::from(most)) as i32, 1000);
        let width = (fx!(5) * part).max(fx!(0.1));
        let place = Vec2::new(fx!(2.6) + width / fx!(2), y);
        let bar = ui::panel(world, menu, (place, Vec2::new(width, fx!(0.4))), ui::GOLD, FRAME + 2);
        world.shape[bar].border = Fx::ZERO;
        let pen = Pen { size: fx!(0.46875), color: ui::TEXT, side: 1, order: FRAME + 2 };
        ui::text(world, menu, Vec2::new(fx!(11.5), y), pen, &done.to_string());
    }
}
