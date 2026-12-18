use crate::util::{grid::*, unionfind::*};
use std::collections::VecDeque;

const SOUTH: u8 = 1;
const NORTH: u8 = 2;
const WEST: u8 = 4;
const EAST: u8 = 8;
const NORTHSOUTH: u8 = NORTH | SOUTH;
const WESTEAST: u8 = WEST | EAST;
const SOUTHEAST: u8 = SOUTH | EAST;
const SOUTHWEST: u8 = SOUTH | WEST;
const NORTHEAST: u8 = NORTH | EAST;
const NORTHWEST: u8 = NORTH | WEST;

const TABLE: [u8; 128] = {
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

const COST: [u64; 16] = {
    let mut t = [0; _];
    t[(NORTH | SOUTH) as usize] = 2;
    t[(WEST | EAST) as usize] =  3;
    t[(SOUTH | EAST) as usize] = 5;
    t[(SOUTH | WEST) as usize] = 7;
    t[(NORTH | EAST) as usize] = 11;
    t[(NORTH | WEST) as usize] = 13;
    t
};

pub fn solve(input: &str) -> (u64, u64) {
    let grid = Grid::parse_with_padding(input, b'#');
    let mut grid = grid.map(|&c| TABLE[c as usize]);

    let mut uf = UnionFind::new(grid.vec.len());
    let mut extremities = vec![[usize::MAX, usize::MAX]; grid.vec.len()];

    resolve_grid::<false>(&mut grid, &mut uf, &mut extremities);
    let p1 = microseconds(&grid);

    precompute_extremities(&grid, &mut uf, &mut extremities);
    resolve_grid::<true>(&mut grid, &mut uf, &mut extremities);
    let p2 = microseconds(&grid);
    
    (p1, p2)
}

fn microseconds(grid: &Grid<u8>) -> u64 {
    grid
        .indices()
        .map(|(x, y)| COST[grid[(x, y)] as usize] * (1000*(x-1) + y) as u64)
        .sum()
}

fn resolve_grid<const PART2: bool>(
    grid: &mut Grid<u8>,
    uf: &mut UnionFind,
    extremities: &mut Vec<[usize; 2]>)
{
    let mut queue = VecDeque::new();
    for (index, trace) in grid.values().enumerate() {
        if trace.count_ones() > 2 {
            queue.push_back(index);
        }
    }

    while let Some(index) = queue.pop_front() {
        let trace = grid[index];
        if trace.count_ones() <= 2 {
            continue;
        }
     
        let new_trace = resolve_trace::<PART2>(grid, uf, index, trace);
        if new_trace != trace {
            grid[index] = new_trace;
            if PART2 && new_trace.count_ones() == 2 {
                update_extremities(grid, uf, extremities, index, new_trace);
            }
            if grid[index-1].count_ones() > 2 {
                queue.push_back(index-1);
            }
            if grid[index+1].count_ones() > 2 {
                queue.push_back(index+1);
            }
            if grid[index-grid.width].count_ones() > 2 {
                queue.push_back(index-grid.width);
            }
            if grid[index+grid.width].count_ones() > 2 {
                queue.push_back(index+grid.width);
            }
            if PART2 {
                let idx = uf.find(index);
                let [ext1, ext2] = extremities[idx];
                //println!("pushback {},{}  {},{}", ext1%grid.width, ext1/grid.width, ext2%grid.width, ext2/grid.width);
                queue.push_back(ext1);
                queue.push_back(ext2);
            }
        }
    }
}

fn resolve_trace<const PART2: bool>(
    grid: &Grid<u8>,
    uf: &mut UnionFind,
    index: usize,
    trace: u8)
    -> u8
{    
    let left = grid[index - 1];
    let right = grid[index + 1];
    let above = grid[index - grid.width];
    let below = grid[index + grid.width];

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

fn precompute_extremities(grid: &Grid<u8>, uf: &mut UnionFind, extremities: &mut Vec<[usize; 2]>) {
    for (index, trace) in grid.values().enumerate() {
        if trace.count_ones() == 2 {
            let [x, y] = neighbors(grid, index, trace);
            uf.union(index, x);
            uf.union(index, y);
            //println!("join {index} {x} {y}");
        }
    }
    
    for (index, trace) in grid.values().enumerate() {
        if trace.count_ones() > 2 {
            let idx = uf.find(index);
            let exts = &mut extremities[idx];
            if exts[0] == usize::MAX {
                exts[0] = index;
            } else {
                exts[1] = index;
            }
            if uf.count(idx) == 1 {
                exts[1] = idx;
            }
        }
    }
}

fn neighbors(grid: &Grid<u8>, index: usize, trace: u8) -> [usize; 2] {
    match trace {
        NORTHSOUTH => [index - grid.width, index + grid.width],
        WESTEAST => [index - 1, index + 1],
        SOUTHEAST => [index + grid.width, index + 1],
        SOUTHWEST => [index + grid.width, index - 1],
        NORTHEAST => [index - grid.width, index + 1],
        NORTHWEST => [index - grid.width, index - 1],
        _ => panic!(),
    }
}

fn update_extremities(
    grid: &Grid<u8>,
    uf: &mut UnionFind,
    extremities: &mut Vec<[usize; 2]>,
    index: usize,
    trace: u8)
{
    let [first, second] = neighbors(grid, index, trace);
    let idx1 = uf.find(first);
    let idx2 = uf.find(second);
    if idx1 == idx2 {
        return;
    }
    let [a, b] = extremities[idx1];
    let [c, d] = extremities[idx2];
    let ext1 = if a == first || a == index { b } else { a };
    let ext2 = if c == second || c == index { d } else { c }; 
    uf.union(first, second);
    extremities[idx1] = [ext1, ext2];
    extremities[idx2] = [ext1, ext2];
}



/*
            println!("{}", grid.map(|&c| {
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
    }).draw());
*/

/* 
const NEG_OPPOSITE: [u8; 16] = {
    let mut t = [0; _];
    t[NORTH as usize] = !SOUTH;
    t[SOUTH as usize] = !NORTH;
    t[WEST as usize] = !EAST;
    t[EAST as usize] = !WEST;
    t
};

fn follow_path(
    grid: &Grid<u8>,
    extremity_indices: &mut [usize],
    mut index: usize,
    mut direction: u8,
    ext_index: usize) 
    -> usize
{
    while grid[index].count_ones() == 2 {
        extremity_indices[index] = ext_index;
        direction = grid[index] & NEG_OPPOSITE[direction as usize];
        match direction {
            NORTH => index -= grid.width,
            SOUTH => index += grid.width,
            WEST => index -= 1,
            EAST => index += 1,
            _ => panic!("follow path")
        }
    }
    index
}
    */