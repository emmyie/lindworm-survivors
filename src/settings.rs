//! What every row of the settings shows and changes. The volumes and the window belong to
//! the engine. `shake` and `damage numbers` are our own.

use lindworm::prelude::*;

use crate::menu::Does;
use crate::{World, deeds};

/// Rows of pixels. With 0, the picture is as sharp as the window.
const RESOLUTIONS: [i32; 5] = [0, 720, 900, 1080, 1440];
const NUMBERS: &str = "damage numbers";

/// How much the camera shakes, from 0 to 1.
pub fn shake(world: &World) -> Fx {
    world.settings.get("shake").unwrap_or(Fx::ONE)
}

pub fn shows_numbers(world: &World) -> bool {
    world.settings.get(NUMBERS) != Some(Fx::ZERO)
}

/// Whether left and right change it.
pub fn is_setting(does: Does) -> bool {
    let is_switch =
        matches!(does, Does::FullScreen | Does::Resolution | Does::Vsync | Does::DamageNumbers);
    is_switch || range(does).is_some()
}

/// The least and the most of a setting that is a number, in tenths.
pub fn range(does: Does) -> Option<(i32, i32)> {
    let is_number = matches!(does, Does::Volume | Does::Music | Does::Effects | Does::Shake);
    is_number.then_some((0, 10))
}

/// A setting that is a number, in tenths.
pub fn tenths(world: &World, does: Does) -> i32 {
    let number = match does {
        Does::Volume => world.sounds.volume("all"),
        Does::Music => world.sounds.volume("music"),
        Does::Effects => world.sounds.volume("effects"),
        Does::Shake => shake(world),
        _ => Fx::ZERO,
    };
    (number * fx!(10) + fx!(0.5)).floor()
}

pub fn set_tenths(world: &mut World, does: Does, wanted: i32) {
    let Some((least, most)) = range(does) else { return };
    let wanted = wanted.clamp(least, most);
    if wanted == tenths(world, does) {
        return;
    }
    let number = Fx::ratio(wanted, 10);
    match does {
        Does::Volume => world.sounds.set_volume("all", number),
        Does::Music => world.sounds.set_volume("music", number),
        Does::Effects => world.sounds.set_volume("effects", number),
        Does::Shake => world.settings.set("shake", number),
        _ => {}
    }
    if matches!(does, Does::Volume | Does::Effects) {
        // The player hears how loud it is now.
        world.sounds.play("coin.wav");
    }
}

/// Goes to the next choice or back to the last one, or one step up or down.
pub fn change(world: &mut World, does: Does, step: i32) {
    match does {
        Does::FullScreen => world.settings.full_screen = !world.settings.full_screen,
        Does::Vsync => world.settings.vsync = !world.settings.vsync,
        Does::DamageNumbers => {
            let is_on = shows_numbers(world);
            world.settings.set(NUMBERS, if is_on { Fx::ZERO } else { Fx::ONE });
        }
        Does::Resolution => {
            let now = RESOLUTIONS.iter().position(|rows| *rows == world.settings.resolution);
            let next = now.unwrap_or(0) as i32 + step;
            world.settings.resolution =
                RESOLUTIONS[next.rem_euclid(RESOLUTIONS.len() as i32) as usize];
        }
        _ => {
            let now = tenths(world, does);
            set_tenths(world, does, now + step);
        }
    }
}

/// What a row shows at its end. The game puts the keys into the braces.
pub fn words(world: &World, does: Does) -> String {
    let settings = &world.settings;
    let switch = |is_on: bool| if is_on { "< On >" } else { "< Off >" }.to_owned();
    match does {
        Does::FullScreen if settings.full_screen => "< Full screen >".to_owned(),
        Does::FullScreen => "< Window >".to_owned(),
        Does::Resolution if settings.resolution == 0 => "< Automatic >".to_owned(),
        Does::Resolution => {
            let rows = settings.resolution;
            format!("< {} x {rows} >", rows * 16 / 9)
        }
        Does::Vsync => switch(settings.vsync),
        Does::DamageNumbers => switch(shows_numbers(world)),
        Does::Deeds => format!("{} of {}", deeds::count_done(world), deeds::DEEDS.len()),
        Does::KeysToWalk => "{move}".to_owned(),
        Does::KeyToPause => "{pause}".to_owned(),
        Does::Reroll => {
            let left = world.hero.iter().next().map_or(0, |(_, hero)| hero.rerolls);
            format!("{left} left")
        }
        _ if range(does).is_some() => tenths(world, does).to_string(),
        _ => String::new(),
    }
}
