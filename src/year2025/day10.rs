// todo min_joltage a besoin de prendre en compte la permutation des colonnes

use std::collections::VecDeque;
use crate::util::{grid::*, math::*, matrix::*, parallel::*, parser::*};

struct Input {
    size: usize,
    goal: u32,
    buttons: Vec<u32>,
    matrix: Matrix<i16>,
    joltage: Vec<i16>,
}

fn parse_line(line: &str) -> Input {
    let tokens: Vec<_> = line.split_ascii_whitespace().collect();
    let lights = tokens[0].as_bytes();
    let lights = &lights[1..lights.len()-1];
    let mut goal = 0;
    for (i, &light) in lights.iter().enumerate() {
        if light == b'#' {
            goal |= 1 << i;
        }
    }
    let size = lights.len();
    let buttons: Vec<u32> = tokens[1..tokens.len()-1]
        .iter()
        .map(|token| token.iter_unsigned::<u32>().fold(0, |acc, i| acc | 1 << i))
        .collect();
    
    /*
    let matrix = Grid::generate(buttons.len(), size, |c, r| {
        ((buttons[c] & 1 << r) != 0) as i32
    });
    */
    let matrix = Matrix::from_fn(size, buttons.len(), |r, c| {
        ((buttons[c] & 1 << r) != 0) as i16
    });


    let joltage: Vec<_> = tokens[tokens.len()-1].iter_unsigned().collect();

    Input { goal, size, buttons, matrix, joltage }
}

fn part1(input: &Input) -> u32 {
    let mut seen = vec![false; 1 << input.size];
    seen[input.goal as usize] = true;
    let mut queue = VecDeque::new();
    queue.push_back((input.goal, 0, 0));

    while let Some((current, index, steps)) = queue.pop_front() {
        if current == 0 {
            return steps
        }
        for j in index..input.buttons.len() {
            let next = current ^ input.buttons[j];
            if !seen[next as usize] {
                seen[next as usize] = true;
                queue.push_back((next, index+1, steps+1));
            }
        }
    }

    unreachable!();
}


fn part2(input: &Input) -> i16 {
    /*
    for row in 0..input.matrix.rows {
        for col in 0..input.matrix.columns {
            print!("{} ", input.matrix[(row, col)]);
        }
        println!("{}", input.joltage[row]);
    }
    println!("");
    */
    
    let (solution, nullspace) = integer_solutions(&input.matrix, &input.joltage);
    //let (mat, rank) = gauss(&input.matrix, &input.joltage);

    match nullspace.len() {
        0 => solution.iter().sum(),
        _ => 0
    }

    // println!("solution: {:?}", solution);
    
    /* 
    let min_joltage: Vec<_> = (0..input.matrix.width).map(|i| 
        (0..input.matrix.height).map(|j| {
            if input.matrix[(i, j)] == 1 { input.joltage[j] } else { i32::MAX }
        }).min().unwrap()
    ).collect();

    let mut start_row = mat.height - 1;
    while (0..mat.width-1).all(|i| mat[(i, start_row)] == 0) {
        start_row -= 1;
    }

    let mut solution = vec![0; mat.width-1];
    let mut res: Vec<_> = (0..mat.height)
        .map(|i| mat[(mat.width-1, i)])
        .collect();

    //let limit = if non_pivot_count <= 2 { 200 } else { 30 };

    
    for row in 0..input.matrix.height {
        for col in 0..input.matrix.width {
            print!("{} ", input.matrix[(col, row)]);
        }
        println!("{}", input.joltage[row]);
    }
    //let non_pivot_count = is_pivot.iter().filter(|&&b| !b).count();
    println!("rank {rank}");


    for row in 0..mat.height {
        for col in 0..mat.width {
            print!("{} ", mat[(col, row)]);
        }
        println!("");
    }
    let a = explore(&mat, rank, &min_joltage, &mut solution, &mut res, start_row, mat.width-2);
    
    println!("sol {a}");
    a
    */
}

pub fn solve(input: &str) -> (u32, i16) {
    let lines: Vec<_> = input.lines().collect();
    lines
        .iter()
        .map(|line| {
            let inp = parse_line(line);
            let p1 = part1(&inp);
            let p2 = part2(&inp);
            (p1, p2)
        }).fold((0, 0), |(a, b), (c, d)| (a+c, b+d))
}

fn gauss(matrix: &Grid<i32>, joltage: &[i32]) -> (Grid<i32>, usize) {
    let rows = matrix.height;
    let cols = matrix.width;

    let mut mat = Grid::generate(cols+1, rows, |c, r|
        if c == cols { joltage[r] } else { matrix[(c, r)] }
    );

    let mut rank = 0;
    for i in 0..cols.min(rows) {
        let mut pivot_col = usize::MAX;
        let mut pivot_row = usize::MAX;
        'outer: 
        for c in i..cols {
            for r in i..rows {
                if mat[(c, r)] != 0 {
                    pivot_col = c;
                    pivot_row = r;
                    break 'outer;
                }
            }
        }
        if pivot_col == usize::MAX {
            break;
        }
        rank = i+1;

        if pivot_col != i {
            for k in 0..rows {
                mat.swap(i, k, pivot_col, k);
            }
        }

        if pivot_row != i {
            for k in 0..cols+1 {
                mat.swap(k, i, k, pivot_row);
            }
        }

        let pivot = mat[(i, i)];

        for row in 0..rows {
            if row != i {
                let mut factor = mat[(i, row)];
                let gcd = factor.gcd(pivot);
                let pivot = pivot / gcd;
                factor /= gcd; 
                for col in 0..cols+1 {
                    mat[(col, row)] = pivot * mat[(col, row)] - factor * mat[(col, i)];
                }
            }
        }
    }
    
    (mat, rank)
}

fn explore(mat: &Grid<i32>, rank: usize, min_joltage: &[i32], solution: &mut [i32], b: &mut [i32],
                mut row: usize, mut col: usize) -> i32
{
    loop {    
        if col == usize::MAX {
            return solution.iter().sum()
        }
        if col >= rank {
            break;
        }

        let v = mat[(col, row)];
        let u = b[row];
        if u % v != 0 {
            return i32::MAX;
        }
        let w = u / v;
        if w < 0 {
            return i32::MAX;
        }
        //let mut solution = solution.to_vec();
        //let mut res = res.to_vec();
        solution[col] = w;
        for row2 in 0..row {
            b[row2] -= w * mat[(col, row2)];
        }
        row -= 1;
        col -= 1;
    }

    let mut best_solution = i32::MAX;
    let mut b2 = b.to_vec();

    for w in 0..min_joltage[col]+1 {
        b2.copy_from_slice(&b);
        solution[col] = w;
        for row2 in 0..row+1 {
            b2[row2] -= w * mat[(col, row2)];
        }
        best_solution = best_solution.min(
            explore(mat, rank, min_joltage, solution, &mut b2, row, col-1)
        );
    }
    best_solution
}

fn integer_solutions(a: &Matrix<i16>, rhs: &[i16]) -> (Vec<i16>, Vec<Vec<i16>>) {
    let m = a.rows;
    let n = a.columns;
   
    let mut solution = vec![0; a.columns];
    let mut nullspace = Vec::new();

    let mut u = Matrix::identity(n);
    let mut h = a.transpose();

    // 2. Compute Hermite Normal Form
    let mut rank = 0;
    let mut pivot_cols = [0; 16];
    for col in 0..m {
        if rank >= n {
            break;
        }
        let Some(pivot_row) = (rank..n).find(|&row| h[(row, col)] != 0) else {
            continue;
        };
        
        pivot_cols[rank] = col;

        if rank != pivot_row {
            h.swap_lines(rank, pivot_row);
            u.swap_lines(rank, pivot_row);
        }
        
        for i in rank+1..n {
            if h[(i, col)] == 0 {
                continue;
            }
            let mut a = h[(rank, col)];
            let mut b = h[(i, col)];
            let (gcd, x, y) = extgcd(a, b);
            a /= gcd;
            b /= gcd;
            combine_rows(&mut h, rank, i, x, y, -b, a);
            combine_rows(&mut u, rank, i, x, y, -b, a);
        }

        rank += 1;
    }

    /*
    println!("matrix H");
    for row in 0..h.rows {
        for col in 0..h.columns {
            print!("{} ", h[(row, col)]);
        }
        println!("");
    }
    */

    // 3. Null Space Extraction
    let nullity = n - rank;
    for i in 0..nullity {
        let mut ns = vec![0; n];
        ns.copy_from_slice(u.line(rank + i));
        nullspace.push(ns);
    }

    /*
    println!("nullspace:");
    for ns in &nullspace {
        println!("{:?}", ns);
    }
    println!("");
    */

    let mut y_p = [0; 16];
    for r in 0..rank {
        let col_idx = pivot_cols[r];
        let mut sum = rhs[col_idx];
        for k in 0..r {
            sum -= h[(k, col_idx)] * y_p[k];
        }

        let y_r = sum / h[(r, col_idx)];
        y_p[r] = y_r;

        for i in 0..solution.len() {
            solution[i] += y_r * u[(r, i)];
        }
    }

    (solution, nullspace)
}

fn combine_rows(mat: &mut Matrix<i16>, row1: usize, row2: usize, a: i16, b: i16, c: i16, d: i16) {
    //println!("rc {} {} {} {}", mat.rows, mat.columns, row1, row2);
    for i in 0..mat.columns {
        let v1 = mat[(row1, i)];
        let v2 = mat[(row2, i)];
        mat[(row1, i)] = a * v1 + b * v2;
        mat[(row2, i)] = c * v1 + d * v2;
    }
}