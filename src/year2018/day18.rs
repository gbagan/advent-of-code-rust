use std::simd::prelude::*;
use std::hash::{Hash, Hasher};

use ahash::{HashMap, HashMapExt};

#[derive(PartialEq, Eq)]
pub struct Area {
    cells: [u8x64; 52]
}

impl Hash for Area {
    fn hash<H: Hasher>(&self, state: &mut H) {
        let c = self.cells[25];
        let n = c.simd_eq(u8x64::splat(1)).to_bitmask();
        let m = c.simd_eq(u8x64::splat(16)).to_bitmask();
        n.hash(state);
        m.hash(state);
    }
}



pub fn solve(input: &str) -> (u32, u32) {
    let cells = parse(input);
    let p1 = part1(&cells);
    let p2 = part2(&cells);
    (p1, p2)
}


fn parse(input: &str) -> [u8x64; 52] {
    let mut field = [u8x64::splat(0); 52];
    for (line, cells) in input.lines().zip(&mut field[1..51]) {
        let mut t= [0; 64];
        for (i, b) in line.bytes().enumerate() {
            t[i] = match b {
                b'#' => 16,
                b'|' => 1,
                _ => 0,
            };
            *cells = u8x64::from_array(t);
        }
    }
    field
}

fn part1(cells: &[u8x64; 52]) -> u32 {
    let mut cells = *cells;

    for _ in 0..10 {
        step(&mut cells);
    }

    resource_value(&cells)
}

pub fn part2(cells: &[u8x64; 52]) -> u32 {
    let mut cells = *cells;
    let mut seen = HashMap::with_capacity(1_000);

    for time in 1.. {
        step(&mut cells);

        if let Some(previous) = seen.insert(Area { cells }, time) {
            let offset = 1_000_000_000 - previous;
            let period = time - previous;
            let remainder = offset % period;
            let target = previous + remainder;

            let (area, _) = seen.iter().find(|&(_, &i)| i == target).unwrap();
            return resource_value(&area.cells);
        }
    }

    unreachable!()
}


fn step(cells: &mut[u8x64; 52]) {
    let edge = u8x64::from_array([
        255, 255, 255, 255, 255, 255, 255, 255,
        255, 255, 255, 255, 255, 255, 255, 255,
        255, 255, 255, 255, 255, 255, 255, 255,
        255, 255, 255, 255, 255, 255, 255, 255,
        255, 255, 255, 255, 255, 255, 255, 255,
        255, 255, 255, 255, 255, 255, 255, 255,
        255, 255, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0
    ]);
    
    let hsum = cells.map(|c| 
            (c
            + c.rotate_elements_left::<1>()
            + c.rotate_elements_right::<1>()
            ) & edge
        );
    let mut up = u8x64::splat(0);
    let mut total = hsum[1];
    
    let thirteens = u8x64::splat(13);
    let fifteens = u8x64::splat(15);
    let upper = u8x64::splat(240);

    for i in 1..51 {
        let current = hsum[i];
        total +=  hsum[i+1];
        let acre = cells[i];

        let sum = total - acre;
        let tree = (((sum & fifteens) + thirteens) & !(acre | acre << 4)) >> 4;
        let mut lumberyard = ((sum >> 4) + thirteens) & upper & acre << 4;
        lumberyard |= lumberyard >> 4;
        let mut open =
            (acre & upper) 
            & ((sum & fifteens) + fifteens)
            & (((sum >> 4) & fifteens) + fifteens);
        open ^= acre & upper;

        cells[i] = acre ^ (tree | lumberyard | open);

        total -= up;
        up = current;
    }
    // todo
}

fn count_values(cells: &[u8x64; 52], val: u8) -> u32 {
    let v = u8x64::splat(val);
    cells
        .iter()
        .map(|c| c.simd_eq(v).to_bitmask().count_ones())
        .sum()
}

fn resource_value(cells: &[u8x64; 52]) -> u32 {
    count_values(cells, 1) * count_values(cells, 16)
}
