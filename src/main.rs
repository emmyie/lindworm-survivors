//! Everything this game is made of. The editor adds new components here.
//!
//! What can be seen is in `scenes`. `main` stays for the whole game, with the camera and
//! [`game::Game`]. One level at a time is open inside of it: `title`, or one of those in
//! `levels`. Menus and the display of a run lie over it, inside of the camera.
//! `docs/DESIGN.md` says what the game is about, and why it is built like this.

mod arsenal;
mod bolt;
mod boss;
mod bots;
mod chest;
mod deeds;
mod effects;
mod game;
mod geyser;
mod gifts;
mod grid;
mod hero;
mod hud;
mod items;
mod layers;
mod level_up;
mod menu;
mod mob;
mod pickup;
mod prop;
mod rage;
mod relics;
mod results;
mod save;
mod screens;
mod settings;
mod shot;
mod stage;
mod stats;
#[cfg(test)]
mod tests;
mod ui;
mod weapons;
mod weather;
mod worm;

lindworm::project! {
    components {
        game: game::Game,
        title: game::Title,
        curtain: game::Curtain,
        stage: stage::Stage,
        wave: stage::Wave,
        ground: prop::Ground,
        wall: prop::Wall,
        piece: prop::Piece,
        decor: prop::Decor,
        lanterns: prop::Lanterns,
        placed: prop::Placed,
        weather: weather::Weather,
        flake: weather::Flake,
        solid: prop::Solid,
        hero: hero::Hero,
        weapon: arsenal::Weapon,
        charm: arsenal::Charm,
        mob: mob::Mob,
        boss: boss::Boss,
        worm: worm::Worm,
        bolt: bolt::Bolt,
        shot: shot::Shot,
        blast: shot::Blast,
        patch: shot::Patch,
        stone: shot::Stone,
        bird: shot::Bird,
        aura: shot::Aura,
        geysers: geyser::Geysers,
        geyser: geyser::Geyser,
        pickup: pickup::Pickup,
        fading: effects::Fading,
        hud: hud::Hud,
        menu: menu::Menu,
        row: menu::Row,
        screen: screens::Screen,
        teller: screens::Teller,
        pips: screens::Pips,
        offer: level_up::Offer,
        prizes: chest::Prizes,
        results: results::Results,
        result: results::Outcome,
    }
    // These also run while the game is paused, before all others.
    always {
        menu::update,
        chest::update,
        game::raise_curtain,
    }
    // They run one after the other, 60 times per second. There is no `lindworm::physics`:
    // `mob.rs` keeps mobs apart in a simpler way, which is enough for hundreds of them.
    systems {
        game::begin,
        game::show_title,
        stage::begin,
        prop::lay,
        prop::wall,
        prop::light,
        hero::walk,
        stage::update,
        mob::walk,
        worm::update,
        mob::shoot,
        weapons::fight,
        shot::fly,
        shot::grow,
        shot::burn,
        shot::circle,
        shot::hunt,
        mob::bite,
        bolt::fly,
        geyser::update,
        pickup::update,
        rage::update,
        level_up::check,
        relics::check,
        deeds::update,
        pickup::show,
        prop::show,
        mob::show,
        boss::update,
        effects::fade,
        weather::drift,
        hud::update,
    }
    bots {
        bots::survivor,
    }
}

fn main() -> std::io::Result<()> {
    lindworm::run!(World, "../scenes/main.scene")
}
