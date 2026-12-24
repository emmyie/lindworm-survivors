//! Finds the mobs around a place without looking at all of them.

use lindworm::prelude::*;

use crate::World;

/// The side of a cell, in units.
const CELL: i32 = 2;
const COLUMNS: i32 = 44;
const ROWS: i32 = 32;

#[derive(Clone, Copy)]
pub struct Near {
    pub id: EntityId,
    pub position: Vec2,
    pub radius: Fx,
    pub flies: bool,
    /// A lantern can be hit, but nothing aims at it.
    pub is_enemy: bool,
}

/// All mobs at one moment, sorted by where they are.
pub struct Grid {
    /// The lower left corner, in cells.
    corner: [i32; 2],
    /// Where the mobs of each cell begin in `all`, and where the last cell ends.
    starts: Vec<usize>,
    all: Vec<Near>,
    largest: Fx,
}

impl Grid {
    /// Mobs that are far away from `center` count as if they were at the edge.
    pub fn new(world: &World, center: Vec2) -> Grid {
        let cell_of = |value: Fx| value.floor().div_euclid(CELL);
        let corner = [cell_of(center.x) - COLUMNS / 2, cell_of(center.y) - ROWS / 2];
        let mut grid = Grid { corner, starts: Vec::new(), all: Vec::new(), largest: Fx::ZERO };
        let mut found: Vec<(usize, Near)> = Vec::new();
        for (id, mob) in world.mob.iter() {
            if mob.left <= 0 {
                continue;
            }
            let position = world.place[id].position;
            let radius = mob.radius;
            let is_enemy = !mob.is_harmless();
            grid.largest = grid.largest.max(radius);
            let near = Near { id, position, radius, flies: mob.flies, is_enemy };
            found.push((grid.cell(position), near));
        }
        // A stable sort, so that mobs in the same cell keep the order of their IDs.
        found.sort_by_key(|(cell, _)| *cell);
        grid.starts = vec![0; (COLUMNS * ROWS) as usize + 1];
        for (cell, _) in &found {
            grid.starts[cell + 1] += 1;
        }
        for cell in 1..grid.starts.len() {
            grid.starts[cell] += grid.starts[cell - 1];
        }
        grid.all = found.into_iter().map(|(_, near)| near).collect();
        grid
    }

    fn column_and_row(&self, position: Vec2) -> [i32; 2] {
        let column = position.x.floor().div_euclid(CELL) - self.corner[0];
        let row = position.y.floor().div_euclid(CELL) - self.corner[1];
        [column.clamp(0, COLUMNS - 1), row.clamp(0, ROWS - 1)]
    }

    fn cell(&self, position: Vec2) -> usize {
        let [column, row] = self.column_and_row(position);
        (row * COLUMNS + column) as usize
    }

    /// Every mob that a circle touches.
    pub fn touching(&self, center: Vec2, radius: Fx) -> Vec<Near> {
        let reach = radius + self.largest;
        let reach = Vec2::new(reach, reach);
        let [left, bottom] = self.column_and_row(center - reach);
        let [right, top] = self.column_and_row(center + reach);
        let mut found = Vec::new();
        for row in bottom..=top {
            let first = (row * COLUMNS + left) as usize;
            let last = (row * COLUMNS + right) as usize;
            let mobs = &self.all[self.starts[first]..self.starts[last + 1]];
            let is_close = |near: &&Near| near.position.is_within(radius + near.radius, center);
            found.extend(mobs.iter().filter(is_close).copied());
        }
        found
    }

    pub fn all(&self) -> &[Near] {
        &self.all
    }

    /// The enemies that the player can see, from the closest to the furthest.
    pub fn in_view(&self, center: Vec2) -> Vec<Near> {
        let is_seen = |near: &&Near| {
            let way = near.position - center;
            near.is_enemy && way.x.abs() < fx!(20) && way.y.abs() < fx!(11.4)
        };
        let mut seen: Vec<Near> = self.all.iter().filter(is_seen).copied().collect();
        seen.sort_by_key(|near| ((near.position - center).length_squared(), near.id));
        seen
    }
}
