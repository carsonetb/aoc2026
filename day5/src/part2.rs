use std::collections::HashSet;

use radix_fmt::radix;

#[derive(Copy, Clone, Debug, PartialEq, Hash, PartialOrd, Ord, Eq)]
enum Op {
    Append(u32),
    Mul(u32),
    Div(u32),
    Replace(char, char),
    Oct,
    Bksp,
}

fn modify(mut num: String, op: Op) -> String {
    match op {
        Op::Append(n) => {
            if num == "0" {
                num = n.to_string();
            } else {
                num += &n.to_string();
            }
        }
        Op::Mul(n) => {
            num = (num.parse::<u32>().unwrap() * n).to_string();
        }
        Op::Div(n) => {
            num = (num.parse::<u32>().unwrap() / n).to_string();
        }
        Op::Replace(l, r) => num = num.chars().map(|c| if c == l { r } else { c }).collect(),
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
    num
}

fn search(searched: &mut HashSet<u32>, ops: &Vec<Op>, num: String) {
    for op in ops {
        let num = modify(num.clone(), *op);
        let int = num.parse().unwrap();
        if num.len() <= 4 && searched.insert(int) {
            search(searched, ops, num);
        }
    }
}

pub fn part2() {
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

    let mut searched = HashSet::new();
    search(&mut searched, &items, "0".into());

    dbg!(searched.into_iter().sum::<u32>());
}
