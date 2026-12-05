use std::collections::HashSet;

use itertools::Itertools;
use radix_fmt::radix;

#[derive(Debug, PartialEq, Hash, PartialOrd, Ord, Eq)]
enum Op {
    Append(u32),
    Mul(u32),
    Div(u32),
    Replace(char, char),
    Oct,
    Bksp,
}

pub fn part1() {
    let puz = vec![
        Op::Oct,
        Op::Bksp,
        Op::Replace('0', '2'),
        Op::Mul(7),
        Op::Append(9),
        Op::Div(2),
        Op::Append(8),
        Op::Replace('1', '9'),
        Op::Mul(5),
    ];
    let items = puz;

    let mut nums = HashSet::new();
    for perm in std::iter::repeat(items.iter())
        .take(3)
        .multi_cartesian_product()
    {
        let mut num = "0".to_string();

        for op in &perm {
            match op {
                Op::Append(n) => {
                    if num == "0" {
                        num = n.to_string();
                    } else {
                        num += &n.to_string();
                    }
                }
                Op::Mul(n) => {
                    num = (num.parse::<u32>().unwrap() * *n).to_string();
                }
                Op::Div(n) => {
                    num = (num.parse::<u32>().unwrap() / *n).to_string();
                }
                Op::Replace(l, r) => {
                    num = num.chars().map(|c| if c == *l { *r } else { c }).collect()
                }
                Op::Oct => {
                    num = format!("{}", radix(num.parse::<u32>().unwrap(), 8));
                }
                Op::Bksp => {
                    num.remove(num.len() - 1);
                    if num.is_empty() {
                        num = "0".to_string();
                    }
                }
            }
        }

        nums.insert(num.parse::<u32>().unwrap());
    }

    dbg!(nums.into_iter().sum::<u32>());
}
