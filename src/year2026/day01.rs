// assumptions: the numbers are all in the range 100..999.

pub fn solve(input: &str) -> (usize, usize) {
    let mut frequencies = [0u16; 1000];
    
    for &[a, b, c, _] in input.as_bytes().as_chunks().0 {
        let n = 100 * a as usize + 10 * b as usize + c as usize - (48 * 111);
        frequencies[n] += 1;
    }

    let mut first = 0;
    let mut second = 0;
    let mut third = 0;
    let mut ifirst = 0;
    let mut isecond = 0;
    let mut ithird = 0;

    let mut first2 = u16::MAX;
    let mut second2 = u16::MAX;
    let mut third2 = u16::MAX;
    let mut ifirst2 = 0;
    let mut isecond2 = 0;
    let mut ithird2 = 0;

    for (i, &n) in frequencies.iter().enumerate().skip(100) {
        if n <= third {
        } else if n <= second {
            third = n;
            ithird = i;
        } else if n <= first {
            third = second;
            ithird = isecond;
            second = n;
            isecond = i;
        } else {
            third = second;
            ithird = isecond;
            second = first;
            isecond = ifirst;
            first = n;
            ifirst = i;
        }
        if n == 0 || n >= third2 {
        } else if n >= second2 {
            third2 = n;
            ithird2 = i;
        } else if n >= first2 {
            third2 = second2;
            ithird2 = isecond2;
            second2 = n;
            isecond2 = i;
        } else {
            third2 = second2;
            ithird2 = isecond2;
            second2 = first2;
            isecond2 = ifirst2;
            first2 = n;
            ifirst2 = i;
        }
    }

    let p1 = ifirst * isecond * ithird;
    let p2 = ifirst2 * isecond2 * ithird2;
    
    (p1, p2)
}