use ahash::{HashSet, HashSetExt};

use crate::util::parser::*;

pub fn solve(input: &str) -> (u64, u64) {
    let seed = input.iter_unsigned::<u64>().nth(22).unwrap();

    let p1 = step(0, seed);

    let mut seen = HashSet::with_capacity(20_000);

    let mut current = p1;
    let p2 = loop {
        let next = step(current, seed);
        if !seen.insert(next) {
            break current;
        }
        current = next;
    };

    (p1, p2)
}


fn step(mut a: u64, seed: u64) -> u64 {
    a |= 0x10000;
    let mut b = seed;
    b += a&0xff;       b &= 0xffffff;
    b *= 65899;        b &= 0xffffff;
    b += (a>>8)&0xff;  b &= 0xffffff;
    b *= 65899;        b &= 0xffffff;
    b += (a>>16)&0xff; b &= 0xffffff;
    b *= 65899;        b &= 0xffffff;
    b
}