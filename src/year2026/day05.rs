#[derive(Copy, Clone)]
enum Button {
    Append(u32),
    Mult(u32),
    Div(u32),
    Replace(u32, u32),
    Oct,
    Bksp,
}
use Button::*;

fn parse_button(token: &[u8]) -> Button {
    match token[1] {
        b'o' => Oct,
        b'b' => Bksp,
        b'*' => Mult((token[2] - b'0') as u32),
        b'/' => Div((token[2] - b'0') as u32),
        b'r' => Replace(1, 9),
        c if token.len() == 3 => Append((c - b'0') as u32),
        c if token.len() == 6 => Replace((c - b'0') as u32, (token[4] - b'0') as u32),
        _ => panic!("Unknown button: {:?}", token),
    }
}

fn push_button(button: Button, val: u32) -> u32 {
    match button {
        Button::Append(d) => val * 10 + d,
        Button::Mult(d) => val * d,
        Button::Div(d) => val / d,
        Button::Replace(a, b) => {
            if a == 0 && val == 0 {
                b
            } else if val < 10 {
                if val == a { b } else { val }
            } else if val < 100 {
                let d1 = val / 10;
                let d2 = val % 10;
                let new_d1 = if d1 == a { b } else { d1 };
                let new_d2 = if d2 == a { b } else { d2 };
                new_d1 * 10 + new_d2
            } else if val < 1000 {
                let d1 = val / 100;
                let d2 = (val / 10) % 10;
                let d3 = val % 10;
                let new_d1 = if d1 == a { b } else { d1 };
                let new_d2 = if d2 == a { b } else { d2 };
                let new_d3 = if d3 == a { b } else { d3 };
                new_d1 * 100 + new_d2 * 10 + new_d3
             } else {
                let d1 = val / 1000;
                let d2 = (val / 100) % 10;
                let d3 = (val / 10) % 10;
                let d4 = val % 10;
                let new_d1 = if d1 == a { b } else { d1 };
                let new_d2 = if d2 == a { b } else { d2 };
                let new_d3 = if d3 == a { b } else { d3 };
                let new_d4 = if d4 == a { b } else { d4 };
                new_d1 * 1000 + new_d2 * 100 + new_d3 * 10 + new_d4
            }
        },
        Button::Oct => {
            let mut octal = 0;
            let mut multiplier = 1;
            let mut v = val;
            while v > 0 {
                octal += (v % 8) * multiplier;
                multiplier *= 10;
                v /= 8;
            }
            octal
        },
        Button::Bksp => val / 10,
    }
}

fn part1(buttons: &[Button]) -> usize {
    let mut table = [false; 1000];

    for &i1 in buttons {
        for &i2 in buttons {
            for &i3 in buttons {
                let res = push_button(i3, push_button(i2, push_button(i1, 0))); 
                table[res as usize] = true;
            }
        }
    }

    (0..1000).filter(|&i| table[i]).sum()
}

fn part2(buttons: &[Button]) -> usize {
    let mut table = [false; 10000];

    let mut stack = Vec::with_capacity(100);
    stack.push(0);
    while let Some(val) = stack.pop() {
        table[val as usize] = true;
        for &button in buttons {
            let val2 = push_button(button, val);
            if val2 <= 9999 && !table[val2 as usize] {
                stack.push(val2);
            }
        }
    }

    (0..10000).filter(|&i| table[i as usize]).sum()
} 


pub fn solve(input: &str) -> (usize, usize) {
    let buttons: Vec<_> = input
        .trim()
        .as_bytes()
        .split(|&c| c == b' ')
        .map(parse_button)
        .collect();
    
    let p1 = part1(&buttons);
    let p2 = part2(&buttons);
    (p1, p2)
}