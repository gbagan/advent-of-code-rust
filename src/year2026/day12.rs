use crate::util::{grid::*, iter::*};
use std::collections::BinaryHeap;

const TOP: usize = 0;
const BOTTOM: usize = 1;
const LEFT: usize = 2;
const RIGHT: usize = 3;

pub fn solve(input: &str) -> (usize, usize) {
    let mut grids: [_; 128] =
        std::array::from_fn(|_| (Grid::new(0, 0, b' '), Grid::new(0, 0, b' ')));
    
    for section in input.split("\n\n\n") {
        let (s1, s2, s3) = section.split("\n\n").next_tuple().unwrap();
        let room = s1.as_bytes()[6];
        let grid1 = Grid::parse(s2);
        let grid2 = Grid::parse(s3);
        grids[room as usize] = (grid1, grid2);
    }

    (0, 0)
}

