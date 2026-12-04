use std::collections::HashMap;

use radix_fmt::radix;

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

pub fn part1() {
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
        .split('\n')
        .map(|c| c.chars().map(|c| colors[&c]).collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let mut out = 0;
    let mut i = 0;
    let length = codes.len();
    for code in codes {
        i += 1;

        let mut num = 0;

        loop {
            num += 1;
            let str = format!("{}", radix(num, 7));
            let trial = str
                .chars()
                .map(|c| c.to_digit(10).unwrap())
                .collect::<Vec<_>>();
            if trial.contains(&0) {
                continue;
            }
            let extended = &generate(&trial, code.len());
            if compare(&code, &extended) {
                out += trial.len();
                break;
            }
        }
    }

    println!("{out}");
}
