use crate::util::parser::*;

#[derive(Clone, Copy)]
enum Instruction {
    Add(i64),
    AddLess(i64, i64),
    AddGreater(i64, i64),
    Sub(i64),
    SubLess(i64, i64),
    SubGreater(i64, i64),
}

pub fn solve(input: &str) -> (i64, i64) {
    let to_int = |w: &str| w.iter_signed::<i64>().next().unwrap();
    let mut tokens = Vec::new();
    let instructions: Vec<_> = input.lines().map(|line| {
        tokens.clear();
        tokens.extend(line.split_ascii_whitespace().skip(2));
        match tokens[..] {
            [_, "+", x] => Instruction::Add(to_int(x)),
            [_, "+", x, .., "<", y] => Instruction::AddLess(to_int(x), to_int(y)),
            [_, "+", x, .., ">", y] => Instruction::AddGreater(to_int(x), to_int(y)),
            [x, "-", _] => Instruction::Sub(to_int(x)),
            [x, "-", .., "<", y] => Instruction::SubLess(to_int(x), to_int(y)),
            [x, "-", .., ">", y] => Instruction::SubGreater(to_int(x), to_int(y)),
            _ => panic!(),
        }
    }).collect();
    
    let p1 = part1(&instructions, 2026);
    let p2 = part2(&instructions, 2026);

    (p1, p2)
}

fn part1(instructions: &[Instruction], mut val: i64) -> i64 {
    for &instr in instructions {
        match instr {
            Instruction::Add(n) => val += n,
            Instruction::AddLess(n, m) => if val < m { val += n },
            Instruction::AddGreater(n, m) => if val > m { val += n },
            Instruction::Sub(n) => val = n - val,
            Instruction::SubLess(n, m) => if val < m { val = n - val },
            Instruction::SubGreater(n, m) => if val > m { val = n - val },
        }
    }
    val
}

fn part2(instructions: &[Instruction], val: i64) -> i64 {
    let sum = |ranges: &[(i64, i64)], x: i64|
        ranges.iter().filter_map(|&(k, v)| (k <= x).then_some(v)).sum::<i64>();
    
    let mut ranges = vec![(-1 << 60, 1), (1 << 60, -1)];

    for &instruction in instructions {
        match instruction {
            Instruction::Add(n) => {
                ranges.iter_mut().for_each(|(k, _)| *k += n);
            },
            Instruction::AddLess(n, m) => {
                let s = sum(&ranges, m - 1);
                for (k, _) in &mut ranges {
                    if *k < m { *k += n }
                };
                ranges.push((m, s));
                ranges.push((m + n, -s));
            },
           Instruction::AddGreater(n, m) => {
                let s = sum(&ranges, m);
                for (k, _) in &mut ranges {
                    if *k > m { *k += n }
                };
                ranges.push((m + 1, -s));
                ranges.push((m + n + 1, s));
            },
            Instruction::Sub(n) => {
                for (k, v) in &mut ranges {
                    *k = n + 1 - *k;
                    *v = -*v;
                }
            },
            Instruction::SubLess(n, m) => {
                let s = sum(&ranges, m - 1);
                for (k, v) in &mut ranges {
                    if *k < m {
                        *k = n + 1 - *k;
                        *v = -*v;
                    }
                }
                ranges.push((m, s));
                ranges.push((n + 1 - m, s));
            },
            Instruction::SubGreater(n, m) => {
                let s = sum(&ranges, m);
                for (k, v) in &mut ranges {
                    if *k > m {
                        *k = n + 1 - *k;
                        *v = -*v;
                    }
                }
                ranges.push((m + 1, -s));
                ranges.push((n - m, -s));
            },

        }
    }
    sum(&ranges, val)
}
