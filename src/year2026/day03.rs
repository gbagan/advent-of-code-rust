use crate::util::parallel::*;

pub fn solve(input: &str) -> (u32, u32) {
    let grid: Vec<_> = input.lines().map(str::as_bytes).collect();
    let mut points = Vec::with_capacity(1500);
    for (y, &line) in grid.iter().enumerate() {
        for (x, &c) in line.iter().enumerate() {
            if c == b'#' {
                points.push((x, y));
            }
        }
    }

    let width = grid[0].len();

    (0..points.len())
        .par_iter()
        .map(|i| worker(i, width, &grid, &points))
        .reduce(|| (0, 0), |&(a, b), &(c, d)| (a + c, b + d))
}

fn worker(i: usize, width: usize, grid: &[&[u8]], points: &[(usize, usize)]) -> (u32, u32) {
    let (x, y) = points[i];
    let mut p1 = 0;
    let mut p2 = 0;
    for &(x2, y2) in points.iter().skip(i+1) {
        if x2 <= x {
            continue;
        }
        let dx = x2 - x; // never negative
        let dy = y2 - y; // never negative
        let x3 = x as isize - dy as isize;
        let y3 = y + dx;
        let x4 = x2 as isize - dy as isize;
        let y4 = y2 + dx;
        // some tests are avoidable
        if x3 < 0 || x4 >= width as isize || y3 >= grid.len() || y4 >= grid.len() {
            continue;
        }
        if grid[y3][x3 as usize] == b'#' && grid[y4][x4 as usize] == b'#' {
            p2 += 1;
            if dy == 0 {
                p1 += 1;
            }
        }
    }
    (p1, p2)
}