use std::collections::HashMap;

fn generate(pattern: &Vec<u32>, length: usize) -> Vec<u32> {
    if pattern.len() > length {
        panic!("{:?}", pattern);
    }
    let mut out = Vec::with_capacity(length);
    let mut index = 0;
    loop {
        out.push(pattern[index]);
        index += 1;
        if index >= pattern.len() {
            index = 0;
        }
        if out.len() == length {
            break;
        }
    }
    out
}

fn compare(l: &Vec<u32>, r: &Vec<u32>) -> bool {
    for (l, r) in l.iter().zip(r) {
        if l != r && *l != 0 && *r != 0 {
            return false;
        }
    }
    true
}

fn extrapolate(codes: &Vec<u32>, mut index: u32, length: u32) -> u32 {
    loop {
        if index as usize >= codes.len() {
            return 1;
        }
        let code = codes[index as usize];
        if code != 0 {
            return code;
        }
        index += length;
    }
}

pub fn part2() {
    let colors = HashMap::from([
        ('?', 0),
        ('r', 1),
        ('o', 2),
        ('y', 3),
        ('g', 4),
        ('b', 5),
        ('v', 6),
    ]);

    let codes = include_str!("input")
        .chars()
        .filter(|&c| c != '\n')
        .map(|c| colors[&c])
        .collect::<Vec<_>>();

    let mut length = 0;
    loop {
        length += 1;

        let mut test = Vec::new();
        for i in 0..length {
            test.push(extrapolate(&codes, i, length));
        }

        if compare(&codes, &generate(&test, codes.len())) {
            break;
        }
    }

    println!("{length}");
}
