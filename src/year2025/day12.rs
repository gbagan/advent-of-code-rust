use crate::util::{iter::*, parser::*};

pub fn solve(input: &str) -> (usize, u32) {
    let p1 = input.as_bytes()[16*6..]
        .iter_unsigned::<u32>()
        .tuples()
        .filter(|&(w, h, q1, q2, q3, q4, q5, q6)|
            (w / 3) * (h / 3) >= q1 + q2 + q3 + q4 + q5 + q6
        ).count();
    (p1, 0)
}