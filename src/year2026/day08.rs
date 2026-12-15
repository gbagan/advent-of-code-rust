use crate::util::{iter::*, parser::*};

pub fn solve(input: &str) -> (String, String) {
    let (_, seed, _, _, start, _, _, length) = input.split_ascii_whitespace().next_tuple().unwrap();
    let length: usize = length.to_unsigned();
    let start: usize = start.to_unsigned();
    let big_number: usize = 100_000_000_000_000;

    let p1 = password(seed.as_bytes(), start, length);
    let p2 = password(seed.as_bytes(), big_number + start, length);

    (p1, p2)
}

fn password(seed: &[u8], start: usize, length: usize) -> String { 
    (start..start+length).map(|i|
        seed[index_in_seed(seed.len(), i-1)] as char
    ).collect()
}

fn index_in_seed(seed_size: usize, mut index: usize) -> usize {
    while index >= seed_size {
        index -= seed_size;
        let step = ((8 * index + 1).isqrt() - 1) / 2;
        let end_index = step * (step + 1) / 2;
        index = end_index + 2 * step - index
    }
    index
}