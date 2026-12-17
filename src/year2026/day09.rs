use crate::util::{grid::*, unionfind::*};
use std::collections::VecDeque;

const SOUTH: u32 = 1;
const NORTH: u32 = 2;
const WEST: u32 = 4;
const EAST: u32 = 8;

const TABLE: [u32; 128] = {
    let mut t = [0; _];
    t[b'.' as usize] = 15;
    t[b'-' as usize] = WEST | EAST;
    t[b'|' as usize] = NORTH | SOUTH;
    t[b'L' as usize] = NORTH | EAST;
    t[b'F' as usize] = SOUTH | EAST;
    t[b'J' as usize] = NORTH | WEST;
    t[b'7' as usize] = SOUTH | WEST;
    t
};

const COST: [usize; 16] = {
    let mut t = [0; _];
    t[(NORTH | SOUTH) as usize] = 2;
    t[(WEST | EAST) as usize] =  3;
    t[(SOUTH | EAST) as usize] = 5;
    t[(SOUTH | WEST) as usize] = 7;
    t[(NORTH | EAST) as usize] = 11;
    t[(NORTH | WEST) as usize] = 13;
    t
};

pub fn solve(input: &str) -> (usize, usize) {
    let grid = Grid::parse_with_padding(input, b'#');
    let mut grid = grid.map(|&c| TABLE[c as usize]);
    let mut uf = UnionFind::new(grid.vec.len());

    resolve_grid::<false>(&mut grid, &mut uf);
    let p1 = microseconds(&grid);
    resolve_grid::<true>(&mut grid, &mut uf);
    let p2 = microseconds(&grid);

    /* 
    let grid3 = grid.map(|&c| {
        if c == 0 {
            '#'
        } else if c == WEST | EAST {
            '-'
        } else if c == NORTH | SOUTH {
            '|'
        } else if c == NORTH | EAST {
            'L'
        } else if c == SOUTH | EAST {
            'F'
        } else if c == NORTH | WEST {
            'J'
        } else if c == SOUTH | WEST {
            '7'
        } else {
            '.'
        }
    });
    println!("{}", grid3.draw());
    */

    (p1, p2)
}

fn microseconds(grid: &Grid<u32>) -> usize {
    grid
        .indices()
        .map(|(x, y)| COST[grid[(x, y)] as usize] * (1000*(x-1) + y))
        .sum()
}

fn resolve_grid<const PART2: bool>(grid: &mut Grid<u32>, uf: &mut UnionFind) {
    for y in 1..grid.height - 1 {
        for x in 1..grid.width - 1 {
            let trace = grid[(x, y)];
            if trace.count_ones() == 2 {
                update_uf(uf, grid, x, y, trace);
            } 
        }
    }

    let mut changed = true;
    while changed {
        changed = false;
        for y in 1..grid.height - 1 {
            for x in 1..grid.width - 1 {
                let trace = grid[(x, y)];
                if trace.count_ones() <= 2 {
                    continue;
                }
     
                let new_trace = resolve_trace::<PART2>(grid, x, y, trace, uf);
                if new_trace != trace {
                    grid[(x, y)] = new_trace;
                    if new_trace.count_ones() == 2 {
                        update_uf(uf, grid, x, y, new_trace);
                    }
                    changed = true;
                }
            }
        }
    }
}

/*
fn resolve_grid<const PART2: bool>(grid: &mut Grid<u32>, uf: &mut UnionFind) {
    let mut queue = VecDeque::new();
    for y in 1..grid.height - 1 {
        for x in 1..grid.width - 1 {
            let trace = grid[(x, y)];
            if trace.count_ones() > 2 {
                queue.push_back((x, y));
            } else if /* !PART2 &&*/ trace.count_ones() == 2 {
                update_uf(uf, grid, x, y, trace);
            } 
        }
    }

    while let Some((x, y)) = queue.pop_front() {
        let trace = grid[(x, y)];
        if trace.count_ones() <= 2 {
            continue;
        }
     
        let new_trace = resolve_trace::<PART2>(grid, x, y, trace, uf);
        if new_trace != trace {
            grid[(x, y)] = new_trace;
            if new_trace.count_ones() == 2 {
                update_uf(uf, grid, x, y, new_trace);
            }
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
}
*/

#[inline]
fn update_uf(uf: &mut UnionFind, grid: &mut Grid<u32>, x: usize, y: usize, trace: u32) {
    let index = y * grid.width + x;
    if trace & SOUTH != 0 {
        uf.union(index, index+grid.width);
    }
    if trace & NORTH != 0 {
        uf.union(index, index-grid.width);
    }
    if trace & WEST != 0 {
        uf.union(index, index-1);
    }
    if trace & EAST != 0 {
        uf.union(index, index+1);
    }
}

fn resolve_trace<const PART2: bool>(grid: &Grid<u32>, x: usize, y: usize, trace: u32, uf: &mut UnionFind) -> u32 {
    let left = grid[(x-1, y)];
    let right = grid[(x+1, y)];
    let above = grid[(x, y-1)];
    let below = grid[(x, y+1)];

    let mut possible = trace;
    if left & EAST == 0 {
        possible &= !WEST;
    }
    if right & WEST == 0 {
        possible &= !EAST;
    }
    if below & NORTH == 0 {
        possible &= !SOUTH;
    }
    if above & SOUTH == 0 {
        possible &= !NORTH;
    }

    if possible.count_ones() == 2 { 
        return possible;
    }

    // check if the trace is adjacent to two resolved traces
    let mut mandatory = possible;
    if left.count_ones() != 2 {
        mandatory &= !WEST;
    }
    if right.count_ones() != 2 {
        mandatory &= !EAST;
    }
    if below.count_ones() != 2 {
        mandatory &= !SOUTH;
    }
    if above.count_ones() != 2 {
        mandatory &= !NORTH;
    }

    if mandatory.count_ones() == 2 { 
        return mandatory;
    }

    if PART2 {
        let index = y * grid.width + x;
        let root = uf.find(index);
        if possible & SOUTH != 0 && mandatory & SOUTH == 0 && root == uf.find(index+grid.width) {
            possible &= !SOUTH;
        }
        if possible & NORTH != 0 && mandatory & NORTH == 0 && root == uf.find(index-grid.width) {
            possible &= !NORTH;
        }
        if possible & EAST != 0 && mandatory & EAST == 0 && root == uf.find(index+1) {
            possible &= !EAST;
        }
        if possible & WEST != 0 && mandatory & WEST == 0 && root == uf.find(index-1) {
            possible &= !WEST;
        }
    }

    possible
}

// 8693075682
// 8688629521 without part 1