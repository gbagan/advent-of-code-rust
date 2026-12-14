use crate::util::iter::*;

fn check_validity(input: &[u8], size: usize) -> bool {
    (0..size).all(|start|
        input[start..].iter().step_by(size).filter(|&&c| c != b'?').all_equal()
    )
}

fn instructions(input: &[u8]) -> usize {
    (1..input.len()).find(|&size| check_validity(input, size)).unwrap_or(input.len())
}

pub fn solve(input: &str) -> (usize, usize) {
    let p1 = input
        .lines()
        .map(|line| instructions(line.as_bytes()))
        .sum();

    let one_barecode: Vec<_> = input.bytes().filter(|&c| c != b'\n').collect(); 
    let p2 =  instructions(&one_barecode);

    (p1, p2)
}