use std::collections::VecDeque;
use ahash::{HashMap, HashMapExt};
use crate::util::parallel::*;

use crate::util::{grid::*};

pub fn solve(input: &str) -> (u64, u64) {
    let grids: Vec<_> = input.split("\n\n").collect();
    grids
        .par_iter()
        .map(|&g| solve_grid(g))
        .reduce(|| (1, 1), |(a, b), (c, d)| (a * c, b * d))
}

fn solve_grid(input: &str) -> (u64, u64) {
    let grid = Grid::parse(input);
    let ends: Vec<_> =
        grid.values()
            .enumerate()
            .filter(|&(_, tile)| tile == b'S')
            .map(|(i, _)| i)
            .collect();
    let mut distance = vec![u32::MAX; grid.vec.len()]; 
    let starts: Vec<_> = ends.iter().map(|&end| bfs(&grid, &mut distance, end)).collect();
    let p1 = starts.iter().map(|&idx| distance[idx] as u64).sum();
    let p2 = 
        match starts.len() {
            2 => astar_2(&distance, grid.width, &starts, &ends),
            3 => astar::<3>(&distance, grid.width, &starts, &ends),
            4 => astar::<4>(&distance, grid.width, &starts, &ends),
            5 => astar::<5>(&distance, grid.width, &starts, &ends),
            6 => astar::<6>(&distance, grid.width, &starts, &ends),
            7 => astar::<7>(&distance, grid.width, &starts, &ends),
            8 => astar::<8>(&distance, grid.width, &starts, &ends),
            9 => astar::<9>(&distance, grid.width, &starts, &ends),
            10 => astar::<10>(&distance, grid.width, &starts, &ends),
            11 => astar::<11>(&distance, grid.width, &starts, &ends),
            12 => astar::<12>(&distance, grid.width, &starts, &ends),
            _ => panic!(),
        };
    (p1, p2)
}

fn bfs(grid: &Grid<u8>, distance: &mut[u32], start: usize) -> usize {
    let mut s = usize::MAX;
    let width = grid.width;
    let mut queue = VecDeque::new();
    queue.push_back((start, 0));

    while let Some((current, dist)) = queue.pop_front() {
        if grid[current] == b'@' {
            s = current;
        }
        distance[current] = dist;
        if distance[current-1] == u32::MAX && grid[current-1] != b'#' {
            queue.push_back((current-1, dist+1));
        }
        if distance[current+1] == u32::MAX && grid[current+1] != b'#' {
            queue.push_back((current+1, dist+1));
        }
        if distance[current-width] == u32::MAX && grid[current-width] != b'#' {
            queue.push_back((current-width, dist+1));
        }
        if distance[current+width] == u32::MAX && grid[current+width] != b'#' {
            queue.push_back((current+width, dist+1));
        }
    }
    s
}

const BUCKETS: usize = 4;

fn astar<const ROBOTS: usize>(distance: &[u32], width: usize, starts: &[usize], ends: &[usize]) -> u64 {
    let size = starts.len();
    let mut robots = [0u16; ROBOTS];
    let mut goal = [0u16; ROBOTS];
    for (i, &start) in starts.iter().enumerate() {
        robots[i] = start as u16;
        goal[i] = ends[i] as u16;
    }

    let mut best = HashMap::with_capacity(1000);
    best.insert(robots, 0);

    let next_positions: [Vec<_>; _] = [1, width, usize::MAX, 0 - width].map(|dir|
        distance
            .iter()
            .enumerate()
            .map(|(idx, &dist)|
                (if dist != u32::MAX && distance[idx+dir] != u32::MAX { idx + dir } else { idx }) as u16
            ).collect()
    );

    let mut queue: [_; BUCKETS] = std::array::from_fn(|_| Vec::with_capacity(1_024));
    queue[0].push((robots, 0));

    for index in 0.. {
        while let Some((current, dist)) = queue[index % BUCKETS].pop() {
            if current == goal {
                return dist as u64;
            }
            for nexts in &next_positions {
                let next = current.map(|idx| nexts[idx as usize]);
                let heuristic = next.iter().map(|&idx| distance[idx as usize]).max().unwrap();

                if best.get(&next).is_none_or(|&b| dist + 1 < b) {
                    best.insert(next, dist + 1);
                    queue[(heuristic as usize + dist + 1) % BUCKETS].push((next, dist + 1));
                }
            }
        }
    }
    unreachable!();
}


fn astar_2(distance: &[u32], width: usize, starts: &[usize], ends: &[usize]) -> u64 {
    let robots = (starts[0], starts[1]);
    let goal = (ends[0], ends[1]);
    
    let mut index_table = vec![u16::MAX; distance.len()];
    let mut dfs = |start| {
        let mut stack: Vec<usize> = Vec::with_capacity(distance.len() / 2);
        let mut counter = 0;
        stack.push(start);
        while let Some(current) = stack.pop() {
            index_table[current] = counter;
            counter += 1;
            if index_table[current-1] == u16::MAX && distance[current-1] != u32::MAX {
                stack.push(current-1);
            }
            if index_table[current+1] == u16::MAX && distance[current+1] != u32::MAX {
                stack.push(current+1);
            }
            if index_table[current-width] == u16::MAX && distance[current-width] != u32::MAX {
                stack.push(current-width);
            }
            if index_table[current+width] == u16::MAX && distance[current+width] != u32::MAX {
                stack.push(current+width);
            }
        }
        counter as usize
    };

    let size1 = dfs(robots.0);
    let size2 = dfs(robots.1);

    let index_of = |robot: (usize, usize)|
        index_table[robot.0] as usize + size1 * index_table[robot.1] as usize;

    let mut best = vec![u16::MAX; size1 * size2];
    best[index_of(robots)] = 0;

    let next_positions: [Vec<_>; _] = [1, width, usize::MAX, 0 - width].map(|dir|
        distance
            .iter()
            .enumerate()
            .map(|(idx, &dist)|
                if dist != u32::MAX && distance[idx+dir] != u32::MAX { idx + dir } else { idx }
            ).collect()
    );

    let mut queue: [_; BUCKETS] = std::array::from_fn(|_| Vec::with_capacity(1_024));
    queue[0].push((robots, 0));

    for index in 0.. {
        while let Some((current, dist)) = queue[index % BUCKETS].pop() {
            if current == goal {
                return dist as u64;
            }
            for nexts in &next_positions {
                let next = (nexts[current.0], nexts[current.1]);
                let heuristic = distance[next.0].max(distance[next.1]);
                let idx = index_of(next);
                if dist + 1 < best[idx] {
                    best[idx] = dist + 1;
                    queue[(heuristic as usize + dist as usize + 1) % BUCKETS].push((next, dist + 1));
                }
            }
        }
    }
    unreachable!();
}