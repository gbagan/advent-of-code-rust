// assumptions: there is a missing color in the sequence

pub fn solve(input: &str) -> (usize, usize) {
    let mut table = [0usize; 256];
    table[b'o' as usize] = 1;
    table[b'y' as usize] = 2;
    table[b'g' as usize] = 3;
    table[b'b' as usize] = 4;
    table[b'v' as usize] = 5;

    let mut current = table[b'0' as usize];
    let mut p1 = 0;

    for c in input.trim().bytes() {
        let next = table[c as usize];
        if next <= current {
            p1 += 6;
        }
        current = next;
    }

    p1 += input.trim().bytes().last().map(|c| table[c as usize]).unwrap_or(0);
    
    let n = input.trim().len();
    let p2 = 6 * n - 5;
    // todo: check if 'o' is present, if not, p2 -= 1

    (p1, p2)
}