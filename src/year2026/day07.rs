use ahash::{HashMap, HashMapExt};
use std::ops::BitOr;
use crate::util::{bits::*, iter::*, math::*, parser::*};

#[derive(Clone, Copy)]
enum Location {
    At(usize, i32, i32),
    From(usize, usize, i32, i32),
    Between(usize, usize, usize),
}

use Location::*;

const SHOVEL:  usize = 2;
const X: usize = 3;


pub fn solve(input: &str) -> (String, String) {
    let mut indices = HashMap::with_capacity(1000);
    indices.insert("PX", 0);
    indices.insert("PY", 1);    
    indices.insert("SHOVEL", SHOVEL);
    indices.insert("X", X);
    
    let locations: Vec<_> = input.lines().map(|line| {    
        let mut it = line.split_ascii_whitespace();
        let label = it.next().unwrap();
        it.next();
        let next = it.next().unwrap();
        let mut index_of = |value| {
            let size = indices.len();
            *indices.entry(value).or_insert(size)
        };

        let index = index_of(label);

        if next == "at" {
            let (x, y) = it.next().unwrap().iter_signed::<i32>().next_tuple().unwrap();
            At(index, x, y)
        } else if next == "between" {
            let label1 = it.next().unwrap();
            it.next(); // and
            let label2 = it.next().unwrap();
            Between(index_of(label1), index, index_of(label2))
        } else {
            let (x, y) = next.iter_signed::<i32>().next_tuple().unwrap();
            it.next(); // from
            let label2 = it.next().unwrap();
            From(index, index_of(label2), x, y)
        }
    }).collect();

    let width = indices.len();
    let mut matrix = vec![vec![0; width]; locations.len()];
    let mut cols_in_row = vec![BitSet::new(); locations.len()];
    let mut rows_in_col = vec![BitSet::new(); width];
    let mut todo = vec![true; locations.len()];

    let mut assign = |row: usize, col: usize, val: i32| {
        matrix[row][col] = val;
        cols_in_row[row].set(col, true);
        rows_in_col[col].set(row, true);
    };
    
    for (row, &location) in locations.iter().enumerate() {
        match location {
            At(index, x, y) => {
                assign(row, 0, x);
                assign(row, 1, y);
                assign(row, index, 1);
            }
            From(index1, index2, x, y) => {
                assign(row, 0, x);
                assign(row, 1, y);
                assign(row, index1, 1);
                assign(row, index2, -1);
            },
            Between(index1, index2, index3) => {
                assign(row, index1, -1);
                assign(row, index2, 2);
                assign(row, index3, -1);
            },
        }
    }

    for pivot_col in 4..width {
        let Some(pivot_row) = rows_in_col[pivot_col].bits().find(|&row| todo[row]) else {
            continue;
        };
        todo[pivot_row] = false;

        for row in rows_in_col[pivot_col].bits().filter(|&row| todo[row]) {
            let pivot = matrix[pivot_row][pivot_col];
            let v = matrix[row][pivot_col];
            let gcd = v.gcd(pivot);
            let pivot2 = pivot / gcd;
            let v2 = v / gcd;

            for col in (cols_in_row[pivot_row] | cols_in_row[row]).bits() {
                let value = pivot2 * matrix[row][col] - v2 * matrix[pivot_row][col];
                matrix[row][col] = value;
                rows_in_col[col].set(row, value != 0);
                cols_in_row[row].set(col, value != 0);
            }
        }
    }

    let solve = |col: usize| {
        let row = rows_in_col[col].bits().find(|&row| todo[row]).unwrap();
        let equation = &matrix[row];
        format!("{},{}", equation[0] / equation[col], equation[1] / equation[col])
    };

    let p1 = solve(SHOVEL);
    let p2 = solve(X);

    (p1, p2)
}

#[derive(Clone, Copy)]
struct BitSet {
    bits: [u64; 16]
} 

impl BitSet {
    fn new() -> Self {
        Self { bits: [0; 16] }
    }

    fn set(&mut self, offset: usize, bit: bool) {
        if bit {
            self.bits[offset/64] |= 1 << offset % 64 
        } else {
            self.bits[offset/64] &= !(1 << offset % 64)
        }
    }

    fn bits(self) -> impl Iterator<Item = usize> {
        self.bits.into_iter().enumerate().flat_map(|(i, v)| v.bits().map(move |j| i * 64 + j))
    }
}

impl BitOr for BitSet {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self { bits: std::array::from_fn(|i| self.bits[i] | rhs.bits[i]) }
    }
}