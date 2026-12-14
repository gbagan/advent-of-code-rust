use crate::util::{iter::*, parser::*};

const ADD_X: usize = 200;
const ADD_Y: usize = 200;

pub fn solve(input: &str) -> (usize, usize) {
    let (depth, target_x, target_y) = input.iter_unsigned::<usize>().next_tuple().unwrap();

    let cols = target_x + ADD_X;
    let rows = target_y + ADD_Y;

    let mut table = vec![0; cols * rows];
    for i in 1..cols {
        table[i] = (i * 16807 + depth) % 20183;
    }
    for i in 1..rows {
        table[i * cols] = (i * 48271 + depth) % 20183;
    }

    for y in 1..rows {
        for x in 1..cols {
            let index = y * cols + x;
            table[index] = (table[index - 1] * table[index - cols] + depth) % 20183;
        }
    }

    let mut p1 = 0;
    for y in 0..=target_y {
        for x in 0..=target_x {
            p1 += table[y * cols + x] % 3;
        }
    }

    // todo

    (p1, 0)
}