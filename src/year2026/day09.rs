use crate::util::grid::*;
use std::collections::VecDeque;

const SOUTH: u8 = 1;
const NORTH: u8 = 2;
const WEST: u8 = 4;
const EAST: u8 = 8;

const TABLE: [u8; 256] = {
    let mut t = [0; 256];
    t[b'.' as usize] = 15;
    t[b'-' as usize] = WEST | EAST;
    t[b'|' as usize] = NORTH | SOUTH;
    t[b'L' as usize] = NORTH | EAST;
    t[b'F' as usize] = SOUTH | EAST;
    t[b'J' as usize] = NORTH | WEST;
    t[b'7' as usize] = SOUTH | WEST;
    t
};

const COST: [usize; 256] = {
    let mut t = [0; 256];
    t[(NORTH | SOUTH) as usize] = 2;
    t[(WEST | EAST) as usize] =  3;
    t[(SOUTH | EAST) as usize] = 5;
    t[(SOUTH | WEST) as usize] = 7;
    t[(NORTH | EAST) as usize] = 11;
    t[(NORTH | WEST) as usize] = 13;
    t
};


pub fn solve(input: &str) -> (usize, u32) {
    let mut grid = Grid::parse_with_padding(input, b'#');
    for c in &mut grid.vec {
        *c = TABLE[*c as usize];
    }

    while step(&mut grid) {};

    /*     
    let mut queue = VecDeque::new();
    for y in 1..grid.height - 1 {
        for x in 1..grid.width - 1 {
            if grid[(x, y)].count_ones() > 2 {
                queue.push_back((x, y));
            }
        }
    }

    while let Some((x, y)) = queue.pop_front() {
        let tile = grid[(x, y)];
        let new_tile = replace_tile(&grid, x, y);
        if new_tile != tile {
            grid[(x, y)] = new_tile;
            if grid[(x-1, y)].count_ones() > 2 {
                queue.push_back((x-1, y));
            }
            if grid[(x+1, y)].count_ones() > 2 {
                queue.push_back((x+1, y));
            }
            if grid[(x, y-1)].count_ones() > 2 {
                queue.push_back((x, y-1));
            }
            if grid[(x, y+1)].count_ones() > 2 {
                queue.push_back((x, y+1));
            }
        }
    }
    */

    let mut score = 0;
    for y in 1..grid.height - 1 {
        for x in 1..grid.width - 1 {
            let cost = COST[grid[(x, y)] as usize];
            score += cost * (1000*(x-1) + y);
        }
    }

    (score, 0)
}

fn replace_tile(grid: &Grid<u8>, x: usize, y: usize) -> u8 {
    let tile = grid[(x, y)];
    if tile.count_ones() <= 2 {
        return tile;
    }
        
    let left = grid[(x-1, y)];
    let right = grid[(x+1, y)];
    let above = grid[(x, y-1)];
    let below = grid[(x, y+1)];

    let mut tile2 = tile;
    if left & EAST == 0 {
        tile2 &= !WEST;
    }
    if right & WEST == 0 {
        tile2 &= !EAST;
    }
    if below & NORTH == 0 {
        tile2 &= !SOUTH;
    }
    if above & SOUTH == 0 {
        tile2 &= !NORTH;
    }

    let mut tile3 = tile2;
    if left.count_ones() != 2 {
        tile3 &= !WEST;
    }
    if right.count_ones() != 2 {
        tile3 &= !EAST;
    }
    if below.count_ones() != 2 {
        tile3 &= !SOUTH;
    }
    if above.count_ones() != 2 {
        tile3 &= !NORTH;
    }

    if tile3.count_ones() == 2 { tile3 } else { tile2 }
}

    
fn step(grid: &mut Grid<u8>) -> bool {
    let mut changed = false;
    for y in 1..grid.height - 1 {
        for x in 1..grid.width - 1 {
            let new_tile = replace_tile(grid, x, y);
            if new_tile != grid[(x, y)] {
                grid[(x, y)] = new_tile;
                changed = true;
            }
        }
    }
    changed
}