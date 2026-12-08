use std::collections::{HashMap, HashSet};

use glam::IVec2;

#[derive(Debug, Clone)]
enum State {
    At(IVec2),
    Offset { from: String, by: IVec2 },
    Between { a: String, b: String },
}

pub fn part1() {
    let input = include_str!("input")
        .split('\n')
        .map(|line| {
            let split = line.split("is").collect::<Vec<_>>();
            let name = split[0].trim().to_string();
            (
                name,
                if split[1].trim().starts_with("at") {
                    let coords = split[1].split("at").collect::<Vec<_>>()[1]
                        .split(',')
                        .collect::<Vec<_>>();
                    let x = coords[0].trim().parse::<i32>().unwrap();
                    let y = coords[1].trim().parse::<i32>().unwrap();
                    State::At(IVec2::new(x, y))
                } else if split[1].trim().starts_with("between") {
                    let between = split[1].split("between").collect::<Vec<_>>()[1]
                        .split("and")
                        .collect::<Vec<_>>();
                    let a = between[0].trim().to_string();
                    let b = between[1].trim().to_string();
                    State::Between { a, b }
                } else {
                    let split = split[1].split("from").collect::<Vec<_>>();
                    let from = split[1].trim().to_string();
                    let split = split[0].split(',').collect::<Vec<_>>();
                    let x = split[0].trim().parse::<i32>().unwrap();
                    let y = split[1].trim().parse::<i32>().unwrap();
                    State::Offset {
                        from,
                        by: IVec2::new(x, y),
                    }
                },
            )
        })
        .collect::<Vec<_>>();
    let input_map = input
        .clone()
        .iter()
        .map(|(name, _)| name.clone())
        .enumerate()
        .map(|(a, b)| (b, a))
        .collect::<HashMap<_, _>>();

    let mut resolved = HashMap::new();

    let mut stack = vec![(0, input[0].0.clone())];
    let mut invalid = HashSet::new();
    'l: loop {
        let (index, _) = stack.last_mut().unwrap();
        let (name, state) = &input[*index];
        let name = name.clone();
        let state = state.clone();

        if resolved.contains_key(&name) || invalid.contains(&name) {
            *index += 1;
            continue;
        }

        match state {
            State::At(at) => {
                resolved.insert(name.clone(), at);
            }
            State::Offset { from, by } => 'arm: {
                if invalid.contains(&from) {
                    invalid.insert(name.clone());
                    break 'arm;
                }

                if input_map.get(&from).is_none() {
                    invalid.insert(from);
                    break 'arm;
                }

                if let Some(from) = resolved.get(&from) {
                    resolved.insert(name.clone(), *from + by);
                } else {
                    stack.push((input_map[&from], name.clone()));
                    continue 'l;
                }
            }
            State::Between { a, b } => 'arm: {
                if invalid.contains(&a) || invalid.contains(&b) {
                    invalid.insert(name.clone());
                    break 'arm;
                }

                if input_map.get(&a).is_none() {
                    invalid.insert(a);
                    break 'arm;
                }
                if input_map.get(&b).is_none() {
                    invalid.insert(b);
                    break 'arm;
                }

                if let Some(a) = resolved.get(&a) {
                    if let Some(b) = resolved.get(&b) {
                        resolved.insert(name.clone(), (*a + *b) / 2);
                    } else {
                        stack.push((input_map[&b], name.clone()));
                        continue 'l;
                    }
                } else {
                    stack.push((input_map[&a], name.clone()));
                    continue 'l;
                }
            }
        };

        if name == "SHOVEL" {
            println!("{}", resolved["SHOVEL"]);
            break;
        }

        if stack.len() == 1 {
            stack[0].0 += 1;
        } else {
            stack.pop();
        }
    }
}
