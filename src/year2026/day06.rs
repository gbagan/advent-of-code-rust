use arrayvec::ArrayVec;

use crate::util::{coord::*, grid::*, parser::*};

const SIZE: usize = 2027;

type Point = Coord<i32>;
type Mat = ((i32, i32), (i32, i32));

const MATS: [Mat; 8] = [
    ((1, 0), (0, 1)),     // rotation 0°
    ((0, -1), (1, 0)),    // rotation 90°
    ((-1, 0), (0, -1)),   // rotation 180°
    ((0, 1), (-1, 0)),    // rotation 270°
    ((1, 0), (0, -1)),    // flip + rotation 0°
    ((0, 1), (1, 0)),     // flip + rotation 90°
    ((-1, 0), (0, 1)),    // flip + rotation 180°
    ((0, -1), (-1, 0)),   // flip + rotation 270°
];

fn apply_mat(m: Mat, p: Point) -> Point {
    Coord::new(m.0.0 * p.x + m.0.1 * p.y, m.1.0 * p.x + m.1.1 * p.y)
}

fn find_position(grid: &Grid<u32>, light: u32) -> Point {
    let p = grid.vec.iter().position(|&l| l == light).unwrap() as i32;
    Coord::new(p % grid.width as i32, p / grid.width as i32)
}

pub fn solve(input: &str) -> (u32, String) {
    let mut graph = std::array::from_fn(|_| ArrayVec::new());

    for line in input.lines() {
        let mut it = line.iter_unsigned();
        let id = it.next().unwrap();
        for nbor in it {
            graph[id as usize].push(nbor);
            graph[nbor as usize].push(id);
        }
    }

    let size = graph.iter().filter(|&nbor| nbor.len() > 0).count().isqrt();
    let grid = compute_grid(&graph, size);
    let center = Coord::new(size as i32 / 2, size as i32 / 2);

    let p1 = grid[center];

    let v1 = find_position(&grid, 1);
    let v2 = find_position(&grid, 2);
    let v3 = find_position(&grid, 3);
    let v2026 = find_position(&grid, 2026);
    let p2 = part2(v1, v2, v3, v2026);

    (p1, format!("{},{}", p2.x, p2.y))
}


fn compute_grid(graph: &[ArrayVec<u32, 4>; SIZE], size: usize) -> Grid<u32> {
    let mut visited = [false; SIZE];
    let mut grid = Grid::new(size, size, u32::MAX);

    let corner = (0..graph.len()).find(|&i| graph[i].len() == 2).unwrap();
    grid[Point::new(0, 0)] = corner as u32;
    visited[corner] = true;

    let mut current = corner;
    for x in 1..size {
        let next = *graph[current].iter().find(|&&nbor|
            graph[nbor as usize].len() <= 3 && !visited[nbor as usize] 
        ).unwrap() as usize;
        grid[Coord::new(x, 0)] = next as u32;
        current = next;
        visited[current] = true;
    }

    for y in 1..size as i32 {
        for x in 0..size as i32 {
            let point = Point::new(x, y);
            let above = grid[point.above()];
            let light = *graph[above as usize].iter().find(|&&l| !visited[l as usize]).unwrap();
            grid[point] = light;
            visited[light as usize] = true;
        }
    }

    grid
}

fn part2(u1: Point, u2: Point, u3: Point, u2026: Point) -> Point {
    let v1 = Point::new(47, 30);
    let v2 = Point::new(29, 59);
    let v3 = Point::new(56, 35);
    for mat in MATS {
        let mu1 = apply_mat(mat, u1);
        let t = v1 - mu1;
        let ok = apply_mat(mat, u2) + t == v2 && apply_mat(mat, u3) + t == v3;
        if ok {
            return apply_mat(mat, u2026) + t
        }
    }
    unreachable!();
}


/*
fn part1(grid: &[ArrayVec<u16, 4>]) -> usize {
    let corner = (0..grid.len()).find(|&i| grid[i].len() == 2).unwrap();
    let mut queue1 = Vec::with_capacity(100);
    let mut queue2 = Vec::with_capacity(100);
    let mut table = [u16::MAX; SIZE];
    queue1.push(corner);
    table[corner] = 0;
    let mut dist = 0;

    while !queue1.is_empty() {
        dist += 1;
        for &node in &queue1 {
            for &nbor in &grid[node] {
                if table[nbor as usize] != u16::MAX {
                    continue;
                }
                table[nbor as usize] = dist;
                queue2.push(nbor as usize);
            }
        }
        std::mem::swap(&mut queue1, &mut queue2);
        queue2.clear();
    }

    let eccentricity = dist / 2;
    let corner2 = (0..grid.len()).find(|&i| grid[i].len() == 2 && table[i] == eccentricity).unwrap();

    queue1.clear();
    let mut table2 = [u16::MAX; SIZE];
    let mut dist = 0;
    queue1.push(corner2);
    table2[corner2] = 0;
    
    while !queue1.is_empty() {
        dist += 1;
        for &node in &queue1 {
            if dist-1 == eccentricity && table[node] == eccentricity {
                return node;
            }

            for &nbor in &grid[node] {
                if table2[nbor as usize] != u16::MAX {
                    continue;
                }
                table2[nbor as usize] = dist;
                queue2.push(nbor as usize);
            }
        }
        std::mem::swap(&mut queue1, &mut queue2);
        queue2.clear();
        
    }

    unreachable!();
}
*/