//! What is drawn on top of what. Whatever has a higher number is on top.

use lindworm::prelude::*;

pub const GROUND: i32 = -1000;
/// Burning ground, and circles on the floor.
pub const FLOOR: i32 = -800;
pub const PICKUP: i32 = -600;
/// What flies above everyone.
pub const FLYING: i32 = 500;
pub const EFFECT: i32 = 600;
pub const NUMBER: i32 = 700;
pub const HUD: i32 = 1000;
/// Where menus begin. Each of them has 50 numbers for itself.
pub const MENU: i32 = 1100;

/// For what stands on the ground: whoever is closer to the lower edge of the view is
/// in front. `y` is where the feet are.
pub fn standing(y: Fx, view: Fx) -> i32 {
    ((view - y) * fx!(16)).floor().clamp(-400, 400)
}
